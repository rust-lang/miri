use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom};

use rand::RngExt;

use crate::helpers::Flags;
use crate::shims::FileDescription;
use crate::shims::files::{BIG_ACCESS, DirHandle, DynFileDescriptionRef, FileHandle};
use crate::shims::unix::fs::{EvalContextExt as _, FileMetadata, maybe_sync_file, same_host_file};
use crate::*;

impl<'tcx> EvalContextExt<'tcx> for crate::MiriInterpCx<'tcx> {}
pub trait EvalContextExt<'tcx>: crate::MiriInterpCxExt<'tcx> {
    declare_shim! {
        name: sync_file_range,
        sig: extern "C" fn(i32, libc::off64_t, libc::off64_t, u32) -> i32,
        available_on: |tcx| matches!(tcx.sess.target.os, Os::Linux),
    }
    fn sync_file_range(
        &mut self,
        [fd_op, offset_op, nbytes_op, flags_op]: [&OpTy<'tcx>; 4],
        dest: &MPlaceTy<'tcx>,
    ) -> InterpResult<'tcx> {
        let ecx = self.eval_context_mut();

        let fd = ecx.read_scalar(fd_op)?.to_i32()?;
        let offset = ecx.read_scalar(offset_op)?.to_i64()?;
        let nbytes = ecx.read_scalar(nbytes_op)?.to_i64()?;
        let flags = ecx.read_scalar(flags_op)?.to_i32()?;

        if offset < 0 || nbytes < 0 {
            return ecx.set_errno_and_return_neg1(LibcError("EINVAL"), dest);
        }
        // We ignore these flags and always do a full sync anyway.
        let allowed_flags = ecx.eval_libc_i32("SYNC_FILE_RANGE_WAIT_BEFORE")
            | ecx.eval_libc_i32("SYNC_FILE_RANGE_WRITE")
            | ecx.eval_libc_i32("SYNC_FILE_RANGE_WAIT_AFTER");
        if flags & allowed_flags != flags {
            return ecx.set_errno_and_return_neg1(LibcError("EINVAL"), dest);
        }

        let Some(fd) = ecx.machine.fds.get(fd) else {
            return ecx.set_errno_and_return_neg1(LibcError("EBADF"), dest);
        };
        // Only regular files support synchronization.
        let file = fd.downcast::<FileHandle>().ok_or_else(|| {
            err_unsup_format!("`sync_data_range` is only supported on file-backed file descriptors")
        })?;
        assert!(ecx.machine.communicate(), "isolation should have prevented even opening a file");

        let io_result = maybe_sync_file(&file, File::sync_data);
        let result = ecx.try_unwrap_io_result(io_result)?;
        ecx.write_int(result, dest)
    }

    declare_shim! {
        name: copy_file_range,
        sig: extern "C" fn(i32, *libc::off_t, i32, *libc::off_t, libc::size_t, u32) -> libc::ssize_t,
        available_on: |tcx| matches!(tcx.sess.target.os, Os::Linux),
    }
    /// Only supports null offset pointers, i.e. copying from and advancing the file positions.
    fn copy_file_range(
        &mut self,
        [fd_in_op, off_in_op, fd_out_op, off_out_op, len_op, flags_op]: [&OpTy<'tcx>; 6],
        dest: &MPlaceTy<'tcx>,
    ) -> InterpResult<'tcx> {
        let ecx = self.eval_context_mut();

        let fd_in = ecx.read_scalar(fd_in_op)?.to_i32()?;
        let off_in = ecx.read_pointer(off_in_op)?;
        let fd_out = ecx.read_scalar(fd_out_op)?.to_i32()?;
        let off_out = ecx.read_pointer(off_out_op)?;
        let len = ecx.read_target_usize(len_op)?;
        let flags = ecx.read_scalar(flags_op)?.to_u32()?;

        let (Some(fd_in), Some(fd_out)) = (ecx.machine.fds.get(fd_in), ecx.machine.fds.get(fd_out))
        else {
            return ecx.set_errno_and_return_neg1(LibcError("EBADF"), dest);
        };
        if flags != 0 {
            throw_unsup_format!("`copy_file_range` with non-zero flags is not supported");
        }
        if !ecx.ptr_is_null(off_in)? || !ecx.ptr_is_null(off_out)? {
            throw_unsup_format!("`copy_file_range` with non-null offset pointers is not supported");
        }
        // Like Linux, check for directories (EISDIR), then other non-regular files (EINVAL),
        // then the access modes (EBADF).
        let is_dir = |fd: &DynFileDescriptionRef| fd.clone().downcast::<DirHandle>().is_some();
        let as_regular_file = |fd: DynFileDescriptionRef| {
            let file = fd.downcast::<FileHandle>()?;
            // Ensure we catch on-disk FIFOs and unix domain sockets.
            file.file_type.is_file().then_some(file)
        };
        if is_dir(&fd_in) || is_dir(&fd_out) {
            return ecx.set_errno_and_return_neg1(LibcError("EISDIR"), dest);
        }
        let (Some(file_in), Some(file_out)) = (as_regular_file(fd_in), as_regular_file(fd_out))
        else {
            return ecx.set_errno_and_return_neg1(LibcError("EINVAL"), dest);
        };
        if !file_in.readable || !file_out.writable || file_out.append {
            // The docs explicitly say that O_APPEND on the output file is forbidden.
            return ecx.set_errno_and_return_neg1(LibcError("EBADF"), dest);
        }
        assert!(ecx.machine.communicate(), "isolation should have prevented even opening a file");

        // Non-deterministically decide to further reduce the length, simulating a partial copy (but
        // never to 0, that would indicate EOF).
        let len = if ecx.machine.short_fd_operations
            && (file_in.short_fd_operations() || file_out.short_fd_operations())
            && len >= 2
            && let rng = ecx.machine.rng.get_mut()
            // Big accesses are shortened with a chance of 75%.
            && (rng.random() || (len >= BIG_ACCESS && rng.random()))
        {
            // Also cap length to remaining input length as otherwise halving it does nothing.
            let mut input = &file_in.file;
            let remaining_bytes =
                try { input.stream_len()?.saturating_sub(input.stream_position()?).clamp_to(2..) };
            let len = len.clamp_to(..=remaining_bytes.unwrap_or(u64::MAX));
            len / 2 // since `len` is at least 2, the result is still at least 1
        } else {
            len
        };

        let copy = || -> io::Result<u64> {
            let (mut input, mut output) = (&file_in.file, &file_out.file);
            let (pos_in, pos_out) = (input.stream_position()?, output.stream_position()?);

            // Error if both FDs refer to the same file and the ranges overlap.
            let (meta_in, meta_out) = (input.metadata()?, output.metadata()?);
            if same_host_file(&meta_in, &meta_out)
                && (pos_in.checked_add(len).is_none_or(|end_in| end_in > pos_out)
                    && pos_out.checked_add(len).is_none_or(|end_out| end_out > pos_in))
            {
                return Err(io::ErrorKind::InvalidInput.into());
            }

            io::copy(&mut input.take(len), &mut output).inspect_err(|_| {
                // Like Linux, leave the file positions unchanged on error. See
                // <https://github.com/torvalds/linux/blob/81dfa035891f0502674332ee97db348a16486de0/fs/read_write.c#L1686-L1703>.
                let _ = input.seek(SeekFrom::Start(pos_in));
                let _ = output.seek(SeekFrom::Start(pos_out));
            })
        };
        ecx.return_io_result_via_errno(copy(), dest)
    }

    declare_shim! {
        name: statx,
        sig: extern "C" fn(i32, *_, i32, u32, *libc::statx) -> i32,
    }
    fn statx(
        &mut self,
        [dirfd_op, pathname_op, flags_op, mask_op, statxbuf_op]: [&OpTy<'tcx>; 5],
        dest: &MPlaceTy<'tcx>,
    ) -> InterpResult<'tcx> {
        let ecx = self.eval_context_mut();

        let dirfd = ecx.read_scalar(dirfd_op)?.to_i32()?;
        let pathname_ptr = ecx.read_pointer(pathname_op)?;
        let flags = ecx.read_scalar(flags_op)?.to_i32()?;
        let _mask = ecx.read_scalar(mask_op)?.to_u32()?;
        let statxbuf = ecx.deref_pointer(statxbuf_op)?;

        // If pathname pointer is null, the function fails with `EFAULT`.
        if ecx.ptr_is_null(pathname_ptr)? {
            return ecx.set_errno_and_return_neg1(LibcError("EFAULT"), dest);
        }

        let path = ecx.read_path_from_c_str(pathname_ptr)?.into_owned();

        // Parse flags.
        let mut flags = Flags(flags);
        let empty_path_flag = flags.take(ecx.eval_libc_i32("AT_EMPTY_PATH"));
        let symlink_nofollow_flag = flags.take(ecx.eval_libc_i32("AT_SYMLINK_NOFOLLOW"));
        flags.check_empty("`statx`")?;

        // Reject if isolation is enabled.
        if let IsolatedOp::Reject(reject_with) = ecx.machine.isolated_op {
            ecx.reject_in_isolation("`statx`", reject_with)?;
            return ecx.set_errno_and_return_neg1(LibcError("EACCES"), dest);
        }

        // Resolve dirfd + path to metadata.
        let metadata = FileMetadata::at(ecx, dirfd, &path, symlink_nofollow_flag, empty_path_flag)?;

        let metadata = match metadata {
            Ok(metadata) => metadata,
            Err(err) => return ecx.set_errno_and_return_neg1(err, dest),
        };

        // The `_mask_op` parameter specifies the file information that the caller requested.
        // However, `statx` is allowed to return information that was not requested or to not
        // return information that was requested.
        // This `mask` represents the information we can actually provide for any target.
        let mut mask = ecx.eval_libc_u32("STATX_TYPE")
            | ecx.eval_libc_u32("STATX_MODE")
            | ecx.eval_libc_u32("STATX_SIZE");

        // Check which pieces of metadata we acquired, and set the appropriate flags in the mask.
        if metadata.ino.is_some() {
            mask |= ecx.eval_libc_u32("STATX_INO");
        }
        if metadata.nlink.is_some() {
            mask |= ecx.eval_libc_u32("STATX_NLINK");
        }
        if metadata.uid.is_some() {
            mask |= ecx.eval_libc_u32("STATX_UID");
        }
        if metadata.gid.is_some() {
            mask |= ecx.eval_libc_u32("STATX_GID");
        }
        if metadata.blocks.is_some() {
            mask |= ecx.eval_libc_u32("STATX_BLOCKS");
        }

        // We need to set the corresponding bits of `mask` if the access, creation and modification
        // times were available. Otherwise we let them be zero.
        let (access_sec, access_nsec) = metadata
            .accessed
            .map(|tup| {
                mask |= ecx.eval_libc_u32("STATX_ATIME");
                interp_ok(tup)
            })
            .unwrap_or_else(|| interp_ok((0, 0)))?;

        let (created_sec, created_nsec) = metadata
            .created
            .map(|tup| {
                mask |= ecx.eval_libc_u32("STATX_BTIME");
                interp_ok(tup)
            })
            .unwrap_or_else(|| interp_ok((0, 0)))?;

        let (modified_sec, modified_nsec) = metadata
            .modified
            .map(|tup| {
                mask |= ecx.eval_libc_u32("STATX_MTIME");
                interp_ok(tup)
            })
            .unwrap_or_else(|| interp_ok((0, 0)))?;

        // Now we write everything to `statxbuf`. We write a zero for the unavailable fields.
        ecx.write_int_fields_named(
            &[
                ("stx_mask", mask.into()),
                ("stx_mode", metadata.mode.into()),
                ("stx_blksize", metadata.blksize.unwrap_or(0).into()),
                ("stx_nlink", metadata.nlink.unwrap_or(0).into()),
                ("stx_uid", metadata.uid.unwrap_or(0).into()),
                ("stx_gid", metadata.gid.unwrap_or(0).into()),
                ("stx_ino", metadata.ino.unwrap_or(0).into()),
                ("stx_size", metadata.size.into()),
                ("stx_blocks", metadata.blocks.unwrap_or(0).into()),
                // These fields do not seem to have a bit in `mask`, they are "always present",
                // so we make sure they get initialized.
                ("stx_attributes_mask", 0),
                ("stx_attributes", 0),
                ("stx_rdev_major", 0),
                ("stx_rdev_minor", 0),
                ("stx_dev_major", 0),
                ("stx_dev_minor", 0),
            ],
            &statxbuf,
        )?;
        #[rustfmt::skip]
        ecx.write_int_fields_named(
            &[
                ("tv_sec", access_sec.into()),
                ("tv_nsec", access_nsec.into()),
            ],
            &ecx.project_field_named(&statxbuf, "stx_atime")?,
        )?;
        #[rustfmt::skip]
        ecx.write_int_fields_named(
            &[
                ("tv_sec", created_sec.into()),
                ("tv_nsec", created_nsec.into()),
            ],
            &ecx.project_field_named(&statxbuf, "stx_btime")?,
        )?;
        #[rustfmt::skip]
        ecx.write_int_fields_named(
            &[
                ("tv_sec", 0.into()),
                ("tv_nsec", 0.into()),
            ],
            &ecx.project_field_named(&statxbuf, "stx_ctime")?,
        )?;
        #[rustfmt::skip]
        ecx.write_int_fields_named(
            &[
                ("tv_sec", modified_sec.into()),
                ("tv_nsec", modified_nsec.into()),
            ],
            &ecx.project_field_named(&statxbuf, "stx_mtime")?,
        )?;

        // The remaining fields have a mask bit associated with them, a bit that we do not
        // set. Therefore we also do not initialize them.

        ecx.write_int(0, dest)
    }

    declare_shim! {
        name: fallocate,
        sig: extern "C" fn(i32, i32, libc::off_t, libc::off_t) -> i32,
    }
    declare_shim! {
        name: fallocate64,
        sig: extern "C" fn(i32, i32, libc::off64_t, libc::off64_t) -> i32,
        call: |ecx, args, dest| ecx.fallocate(args, dest),
    }
    fn fallocate(
        &mut self,
        [fd, mode, offset, len]: [&OpTy<'tcx>; 4],
        dest: &MPlaceTy<'tcx>,
    ) -> InterpResult<'tcx> {
        // This is mostly a copy of `posix_fallocate` except that errors are returned via errno.
        let ecx = self.eval_context_mut();

        let fd = ecx.read_scalar(fd)?.to_i32()?;
        let mode = ecx.read_scalar(mode)?.to_i32()?;
        // We don't support platforms which have libc::off_t bigger than 64 bits.
        let offset = ecx.read_int::<i64>(offset)?;
        let len = ecx.read_int::<i64>(len)?;

        // Reject if isolation is enabled.
        if let IsolatedOp::Reject(reject_with) = ecx.machine.isolated_op {
            ecx.reject_in_isolation("`fallocate`", reject_with)?;
            // Set error code "EBADF" (bad fd).
            return ecx.set_errno_and_return_neg1(LibcError("EBADF"), dest);
        }

        // We only support `fallocate` as a replacement for `posix_fallocate` on linux,
        // so a non-default `mode` is not supported.
        if mode != 0 {
            throw_unsup_format!("unsupported flags for `fallocate` in `mode` argument: {mode:#x}")
        }

        match ecx.fallocate_impl(fd, offset, len)? {
            Ok(()) => ecx.write_int(0, dest),
            Err(e) => ecx.set_errno_and_return_neg1(e, dest),
        }
    }

    declare_shim! {
        name: sendfile,
        sig: extern "C" fn(i32, i32, *libc::off_t, usize) -> isize,
        only_in_std: true,
    }
    declare_shim! {
        name: sendfile64,
        sig: extern "C" fn(i32, i32, *libc::off64_t, usize) -> isize,
        only_in_std: true,
        call: |ecx, args, dest| ecx.sendfile(args, dest),
    }
    fn sendfile(
        &mut self,
        [_out_fd, _in_fd, _offset, _count]: [&OpTy<'tcx>; 4],
        dest: &MPlaceTy<'tcx>,
    ) -> InterpResult<'tcx> {
        let ecx = self.eval_context_mut();

        // Force std to use a fallback path.
        ecx.set_errno_and_return_neg1(LibcError("ENOSYS"), dest)
    }

    declare_shim! {
        name: splice,
        sig: extern "C" fn(i32, *libc::off_t, i32, *libc::off_t, usize, u32) -> isize,
    }
    fn splice(
        &mut self,
        [_src_fd, _src_offset, _dst_fd, _dst_offset, _len, _flags]: [&OpTy<'tcx>; 6],
        dest: &MPlaceTy<'tcx>,
    ) -> InterpResult<'tcx> {
        let ecx = self.eval_context_mut();

        // Force std to use a fallback path.
        ecx.set_errno_and_return_neg1(LibcError("ENOSYS"), dest)
    }
}

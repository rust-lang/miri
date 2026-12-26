use rustc_middle::ty::Ty;
use rustc_span::Symbol;
use rustc_target::callconv::FnAbi;

use crate::shims::unix::foreign_items::EvalContextExt as _;
use crate::*;

impl<'tcx> EvalContextExt<'tcx> for crate::MiriInterpCx<'tcx> {}
pub trait EvalContextExt<'tcx>: crate::MiriInterpCxExt<'tcx> {
    fn emulate_foreign_item_inner(
        &mut self,
        link_name: Symbol,
        abi: &FnAbi<'tcx, Ty<'tcx>>,
        args: &[OpTy<'tcx>],
        dest: &MPlaceTy<'tcx>,
    ) -> InterpResult<'tcx, EmulateItemResult> {
        let ecx = self.eval_context_mut();
        match link_name.as_str() {
            // Miscellaneous
            "___errno" => {
                let [] =
                    &ecx.check_shim_sig(shim_sig!(extern "C" fn() -> *_), (link_name, abi, args))?;
                let errno_place = ecx.last_error_place()?;
                ecx.write_scalar(errno_place.to_ref(ecx).to_scalar(), dest)?;
            }

            "stack_getbounds" => {
                let [stack] = &ecx.check_shim_sig(
                    shim_sig!(extern "C" fn(*libc::stack_t) -> i32),
                    (link_name, abi, args),
                )?;
                let stack = ecx.deref_pointer(stack)?;

                ecx.write_int_fields_named(
                    &[
                        ("ss_sp", ecx.machine.stack_addr.into()),
                        ("ss_size", ecx.machine.stack_size.into()),
                        // field set to 0 means not in an alternate signal stack
                        // https://docs.oracle.com/cd/E86824_01/html/E54766/stack-getbounds-3c.html
                        ("ss_flags", 0),
                    ],
                    &stack,
                )?;

                ecx.write_int(0, dest)?;
            }

            "pset_info" => {
                let [pset, tpe, cpus, list] = &ecx.check_shim_sig(
                    shim_sig!(extern "C" fn(i32, *_, *u32, *_) -> i32),
                    (link_name, abi, args),
                )?;
                // We do not need to handle the current process cpu mask, available_parallelism
                // implementation pass null anyway. We only care for the number of
                // cpus.
                // https://docs.oracle.com/cd/E88353_01/html/E37841/pset-info-2.html

                let pset = ecx.read_scalar(pset)?.to_i32()?;
                let tpe = ecx.read_pointer(tpe)?;
                let list = ecx.read_pointer(list)?;

                let ps_myid = ecx.eval_libc_i32("PS_MYID");
                if ps_myid != pset {
                    throw_unsup_format!("pset_info is only supported with pset==PS_MYID");
                }

                if !ecx.ptr_is_null(tpe)? {
                    throw_unsup_format!("pset_info is only supported with type==NULL");
                }

                if !ecx.ptr_is_null(list)? {
                    throw_unsup_format!("pset_info is only supported with list==NULL");
                }

                let cpus = ecx.deref_pointer(cpus)?;
                ecx.write_scalar(Scalar::from_u32(ecx.machine.num_cpus), &cpus)?;
                ecx.write_int(0, dest)?;
            }

            "__sysconf_xpg7" => {
                let [val] = &ecx.check_shim_sig(
                    shim_sig!(extern "C" fn(i32) -> isize),
                    (link_name, abi, args),
                )?;
                let result = ecx.sysconf(val)?;
                ecx.write_scalar(result, dest)?;
            }

            _ => return interp_ok(EmulateItemResult::NotSupported),
        }
        interp_ok(EmulateItemResult::NeedsReturn)
    }
}

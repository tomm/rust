//! C calling convention of the eZ80 LLVM backend in ADL mode (as used by clang for the
//! TI-84 Plus CE and Agon toolchains): every argument is passed on the stack, scalars
//! narrower than the 24-bit `int` are sign- or zero-extended to it, and aggregates are
//! passed and returned by reference (clang's `DefaultABIInfo`).

use rustc_abi::{CanonAbi, TyAbiInterface};

use crate::callconv::{ArgAbi, ComputeCallConv};

pub(crate) struct Z80CallConv;

impl<'a, Ty, C> ComputeCallConv<'a, Ty, C> for Z80CallConv
where
    Ty: TyAbiInterface<'a, C> + Copy,
{
    fn new(_cx: &C, _conv: CanonAbi, _c_variadic: bool) -> Self {
        Self
    }

    fn compute_ret_abi(&mut self, _cx: &C, ret: &mut ArgAbi<'a, Ty>) {
        if ret.is_ignore() {
            return;
        }
        if ret.layout.is_aggregate() {
            ret.make_indirect();
        } else {
            ret.extend_integer_width_to(24);
        }
    }

    fn compute_arg_abi(&mut self, cx: &C, arg: &mut ArgAbi<'a, Ty>, _is_vararg: bool) {
        if arg.is_ignore() {
            return;
        }
        if arg.layout.is_aggregate() || arg.layout.pass_indirectly_in_non_rustic_abis(cx) {
            arg.make_indirect();
        } else {
            arg.extend_integer_width_to(24);
        }
    }
}

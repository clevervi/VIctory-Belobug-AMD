//! The GPU-driven prototype, Hito 0: the title's indirect records as one
//! argument stream the card runs, with a root constant a record carries.
//!
//! The record: the root constant `id` of one dword, then `Dispatch(1, 1, 1)`.
//! The signature: `CONSTANT` (root parameter 0, one dword), then `DISPATCH`.
//! Sixteen bytes a record; a worker shader reads its `id` and writes itself
//! in an output buffer, so N records run by one `ExecuteIndirect` can be
//! compared against N direct dispatches.

use windows::Win32::Graphics::Direct3D12::{
    D3D12_INDIRECT_ARGUMENT_DESC, D3D12_INDIRECT_ARGUMENT_TYPE_CONSTANT,
    D3D12_INDIRECT_ARGUMENT_TYPE_DISPATCH,
};

/// The dwords of one record: the constant, then the three group counts.
pub(crate) const RECORD_WORDS: usize = 4;

/// One record: `id` in the root constant and one group of one thread.
pub(crate) fn record(id: u32) -> [u32; RECORD_WORDS] {
    [id, 1, 1, 1]
}

/// The command signature: a root constant of one dword, then a dispatch.
pub(crate) fn signature() -> [D3D12_INDIRECT_ARGUMENT_DESC; 2] {
    let mut constant = D3D12_INDIRECT_ARGUMENT_DESC::default();
    constant.Type = D3D12_INDIRECT_ARGUMENT_TYPE_CONSTANT;
    constant.Anonymous.Constant.RootParameterIndex = 0;
    constant.Anonymous.Constant.DestOffsetIn32BitValues = 0;
    constant.Anonymous.Constant.Num32BitValuesToSet = 1;
    let mut dispatch = D3D12_INDIRECT_ARGUMENT_DESC::default();
    dispatch.Type = D3D12_INDIRECT_ARGUMENT_TYPE_DISPATCH;
    [constant, dispatch]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The record the producer writes is the one the signature reads.
    #[test]
    fn a_record_carries_its_constant_and_one_group() {
        assert_eq!(record(0), [0, 1, 1, 1]);
        assert_eq!(record(9), [9, 1, 1, 1]);
        assert_eq!(std::mem::size_of::<[u32; RECORD_WORDS]>(), 16);
        let signature = signature();
        assert_eq!(signature[0].Type, D3D12_INDIRECT_ARGUMENT_TYPE_CONSTANT);
        assert_eq!(signature[1].Type, D3D12_INDIRECT_ARGUMENT_TYPE_DISPATCH);
    }
}

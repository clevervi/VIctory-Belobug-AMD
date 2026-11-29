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
    D3D12_INDIRECT_ARGUMENT_TYPE_DISPATCH, D3D12_DESCRIPTOR_RANGE,
    D3D12_DESCRIPTOR_RANGE_TYPE_SRV, D3D12_ROOT_DESCRIPTOR_TABLE, D3D12_ROOT_CONSTANTS,
    D3D12_ROOT_DESCRIPTOR, D3D12_ROOT_PARAMETER, D3D12_ROOT_PARAMETER_0,
    D3D12_ROOT_PARAMETER_TYPE_32BIT_CONSTANTS, D3D12_ROOT_PARAMETER_TYPE_DESCRIPTOR_TABLE,
    D3D12_ROOT_PARAMETER_TYPE_UAV, D3D12_ROOT_SIGNATURE_DESC, D3D12_ROOT_SIGNATURE_FLAG_NONE,
    D3D12_SHADER_VISIBILITY_ALL,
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

/// The command signature's description: sixteen bytes a record, two
/// arguments. The caller keeps `args` alive until the device has made it.
pub(crate) fn signature_desc(
    args: &[D3D12_INDIRECT_ARGUMENT_DESC; 2],
) -> windows::Win32::Graphics::Direct3D12::D3D12_COMMAND_SIGNATURE_DESC {
    windows::Win32::Graphics::Direct3D12::D3D12_COMMAND_SIGNATURE_DESC {
        ByteStride: (RECORD_WORDS * std::mem::size_of::<u32>()) as u32,
        NumArgumentDescs: 2,
        pArgumentDescs: args.as_ptr(),
        ..Default::default()
    }
}

/// The producer: `count` records of `[id, 1, 1, 1]` (16 bytes) at once.
pub(crate) const PRODUCER: &str = r#"
#define RS "RootConstants(b0, num32BitConstants = 1), UAV(u0)"
RWByteAddressBuffer records : register(u0);
cbuffer Count : register(b0) { uint count; };
[RootSignature(RS)]
[numthreads(64, 1, 1)]
void produce(uint3 at : SV_DispatchThreadID) {
    if (at.x < count) {
        records.Store(at.x * 16, at.x);
        records.Store(at.x * 16 + 4, 1);
        records.Store(at.x * 16 + 8, 1);
        records.Store(at.x * 16 + 12, 1);
    }
}
"#;

/// The worker: writes its root constant and bumps a counter.
pub(crate) const WORKER: &str = r#"
#define RS "RootConstants(b0, num32BitConstants = 1), UAV(u0)"
RWByteAddressBuffer output : register(u0);
cbuffer Id : register(b0) { uint id; };
[RootSignature(RS)]
[numthreads(1, 1, 1)]
void work() {
    uint at;
    output.InterlockedAdd(0, 1, at);
    output.Store((at + 1) * 4, id);
}
"#;

/// Whether `output` is the worker's: the count first, then the ids 0..count,
/// each once, in the order the card ran them.
pub(crate) fn ids_written(output: &[u32], count: u32) -> bool {
    let n = count as usize;
    if output.len() < n + 1 || output[0] != count {
        return false;
    }
    if n == 0 {
        return true;
    }
    let mut ids = output[1..=n].to_vec();
    ids.sort_unstable();
    ids == (0..count).collect::<Vec<_>>()
}

/// The root signature's parameters: the record's constant first, then the
/// output UAV, the order the shaders' root signatures name.
pub(crate) fn root_parameters() -> [D3D12_ROOT_PARAMETER; 2] {
    [
        D3D12_ROOT_PARAMETER {
            ParameterType: D3D12_ROOT_PARAMETER_TYPE_32BIT_CONSTANTS,
            Anonymous: D3D12_ROOT_PARAMETER_0 {
                Constants: D3D12_ROOT_CONSTANTS {
                    ShaderRegister: 0,
                    RegisterSpace: 0,
                    Num32BitValues: 1,
                },
            },
            ShaderVisibility: D3D12_SHADER_VISIBILITY_ALL,
        },
        D3D12_ROOT_PARAMETER {
            ParameterType: D3D12_ROOT_PARAMETER_TYPE_UAV,
            Anonymous: D3D12_ROOT_PARAMETER_0 {
                Descriptor: D3D12_ROOT_DESCRIPTOR {
                    ShaderRegister: 0,
                    RegisterSpace: 0,
                },
            },
            ShaderVisibility: D3D12_SHADER_VISIBILITY_ALL,
        },
    ]
}

/// The root signature's description: no samplers, no flags. The parameters
/// must live through the serializer's call.
pub(crate) fn root_signature_desc(
    params: &[D3D12_ROOT_PARAMETER; 2],
) -> D3D12_ROOT_SIGNATURE_DESC {
    D3D12_ROOT_SIGNATURE_DESC {
        NumParameters: 2,
        pParameters: params.as_ptr(),
        NumStaticSamplers: 0,
        pStaticSamplers: std::ptr::null(),
        Flags: D3D12_ROOT_SIGNATURE_FLAG_NONE,
    }
}

/// The bindless worker: picks the texture its `id` names from an unbounded
/// descriptor array and writes the first texel's red, one byte.
pub(crate) const BINDLESS: &str = r#"
#define RS "RootConstants(b0, num32BitConstants = 1), UAV(u0), DescriptorTable(SRV(t0, numDescriptors = unbounded))"
Texture2D<float4> textures[] : register(t0);
RWByteAddressBuffer output : register(u0);
cbuffer Id : register(b0) { uint id; };
[RootSignature(RS)]
[numthreads(1, 1, 1)]
void work() {
    uint at;
    output.InterlockedAdd(0, 1, at);
    float4 color = textures[id].Load(int3(0, 0, 0));
    output.Store((at + 1) * 4, (uint)(color.x * 255.0 + 0.5));
}
"#;

/// The bindless root signature's parameters: the record's constant, the
/// output UAV, and the unbounded texture table `ranges` backs. The ranges
/// must outlive the parameters and the serializer's call.
pub(crate) fn bindless_root_parameters(
    ranges: &mut [D3D12_DESCRIPTOR_RANGE; 1],
) -> [D3D12_ROOT_PARAMETER; 3] {
    ranges[0] = D3D12_DESCRIPTOR_RANGE {
        RangeType: D3D12_DESCRIPTOR_RANGE_TYPE_SRV,
        NumDescriptors: u32::MAX,
        BaseShaderRegister: 0,
        RegisterSpace: 0,
        OffsetInDescriptorsFromTableStart: 0,
    };
    let [constant, uav] = root_parameters();
    [
        constant,
        uav,
        D3D12_ROOT_PARAMETER {
            ParameterType: D3D12_ROOT_PARAMETER_TYPE_DESCRIPTOR_TABLE,
            Anonymous: D3D12_ROOT_PARAMETER_0 {
                DescriptorTable: D3D12_ROOT_DESCRIPTOR_TABLE {
                    NumDescriptorRanges: 1,
                    pDescriptorRanges: ranges.as_ptr(),
                },
            },
            ShaderVisibility: D3D12_SHADER_VISIBILITY_ALL,
        },
    ]
}

/// The bindless root signature's description: no samplers, no flags.
pub(crate) fn bindless_desc(params: &[D3D12_ROOT_PARAMETER; 3]) -> D3D12_ROOT_SIGNATURE_DESC {
    D3D12_ROOT_SIGNATURE_DESC {
        NumParameters: 3,
        pParameters: params.as_ptr(),
        NumStaticSamplers: 0,
        pStaticSamplers: std::ptr::null(),
        Flags: D3D12_ROOT_SIGNATURE_FLAG_NONE,
    }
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
        let desc = signature_desc(&signature);
        assert_eq!(desc.ByteStride, 16);
        assert_eq!(desc.NumArgumentDescs, 2);
        assert_eq!(desc.pArgumentDescs, signature.as_ptr());
    }

    /// The shaders the next step compiles: their entry points, their output
    /// buffers and the root constants the records carry.
    #[test]
    fn the_shaders_name_their_entries_and_bindings() {
        for (source, entry) in [(PRODUCER, "void produce("), (WORKER, "void work(")] {
            assert!(source.contains(entry));
            assert!(source.contains("RWByteAddressBuffer"));
            assert!(source.contains("register(u0)"));
            assert!(source.contains("RootConstants(b0, num32BitConstants = 1)"));
        }
    }

    /// The root signature the serializer will take: the constant first, the
    /// UAV second, no samplers.
    #[test]
    fn the_root_signature_names_the_constant_then_the_uav() {
        let params = root_parameters();
        assert_eq!(params[0].ParameterType, D3D12_ROOT_PARAMETER_TYPE_32BIT_CONSTANTS);
        assert_eq!(params[1].ParameterType, D3D12_ROOT_PARAMETER_TYPE_UAV);
        let desc = root_signature_desc(&params);
        assert_eq!(desc.NumParameters, 2);
        assert_eq!(desc.pParameters, params.as_ptr());
        assert_eq!(desc.NumStaticSamplers, 0);
    }

    /// The comparison the GPU test makes: the count, then each id once.
    #[test]
    fn the_written_ids_are_the_count_then_each_once() {
        assert!(ids_written(&[3, 2, 0, 1], 3));
        assert!(ids_written(&[1, 0], 1));
        assert!(ids_written(&[0], 0));
        assert!(!ids_written(&[2, 0, 0], 2), "an id twice");
        assert!(!ids_written(&[3, 2, 0], 3), "an id missing");
        assert!(!ids_written(&[2, 0, 1], 3), "the count differs");
        assert!(!ids_written(&[], 0), "no count");
    }

    /// The bindless signature adds the unbounded texture table the worker's
    /// `id` indexes.
    #[test]
    fn the_bindless_root_signature_adds_the_texture_table() {
        let mut ranges = [D3D12_DESCRIPTOR_RANGE::default()];
        let params = bindless_root_parameters(&mut ranges);
        assert_eq!(params.len(), 3);
        assert_eq!(params[2].ParameterType, D3D12_ROOT_PARAMETER_TYPE_DESCRIPTOR_TABLE);
        assert_eq!(ranges[0].RangeType, D3D12_DESCRIPTOR_RANGE_TYPE_SRV);
        assert_eq!(ranges[0].NumDescriptors, u32::MAX);
        let desc = bindless_desc(&params);
        assert_eq!(desc.NumParameters, 3);
        assert_eq!(desc.pParameters, params.as_ptr());
    }

    /// The bindless worker names the descriptor array and the table.
    #[test]
    fn the_bindless_worker_names_the_array_and_the_table() {
        assert!(BINDLESS.contains("Texture2D<float4> textures[] : register(t0)"));
        assert!(BINDLESS.contains("DescriptorTable(SRV(t0, numDescriptors = unbounded))"));
        assert!(BINDLESS.contains("void work("));
    }
}

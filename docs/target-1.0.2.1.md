# The 1.0.2.1 dump and its executable

This is a map of the retail 1.0.2.1 Xbox Series (Scarlett) dump used for this
fork, and of what its executable asks of the console. It is a record of
measurements, not a copy of anything from the dump: the rules are in
[asset-policy.md](asset-policy.md), and the dump itself stays outside the
repository, behind `[paths].game_dir` in `victory.toml`.

Measured on 2026-11-28 against the user's own files. The build is the one the
tree's hooks were written for: all 17 byte signatures in
`victory-loader/src/descriptor_sites.rs`, `frame_rate.rs` and `resolution.rs`
match at the offsets recorded there.

## Build identity

| | |
|---|---|
| executable | `game_scarlett_master.exe` |
| size | 120,181,760 bytes (114.6 MiB) |
| SHA-256 | `e95020b2fa4a721db3df59fdecf75621730ac559d8835252f6c3b658d5a08993` |
| BLAKE3 | `b99f876b74d4a77f03af5f878223b27bd647b5c35a79d5decd9f716504239e93` |
| CodeView key | `2A6912BAEB4F427F4C4C44205044422E1`; the build tree names `Gaming.Xbox.Scarlett.x64`, `Build/master` |
| package identity | `RockstarGamesInc.28872443D20A7`, version `1.0.2.1` |
| title / store id | `7952987A` / `9NL3WWNZLZZN` |
| executable id | `GTAO`, target device family `Scarlett` |
| GDK build | `.xbld`: April 2025 GRDK Update 2 (10.0.26100.4061) and October 2025 GRDK (10.0.26100.6151) |
| display name | Grand Theft Auto VI |

The two `.xbld` sections carry those GDK edition strings; the loader maps the
sections but does not interpret them.

The BLAKE3 is the value `victory run` looks up in `KnownBuild`; the table in
`crates/victory-game/src/lib.rs` now carries this build as `1.0.2.1 retail`.
`victory inspect <exe>` prints both the BLAKE3 and the CodeView key. The
loader's prepared copy is named after the first 16 hex digits of the BLAKE3:
`%LOCALAPPDATA%\victory\cache\images\victory-image-b99f876b74d4a77f.dll`
(120,181,760 bytes, a patched copy of this image, not a second build).

## The PE in one screen

`victory inspect` reports a PE32+ x86-64 Windows GUI image:

| | |
|---|---|
| image base | `0x140000000` |
| image size | `0xb06d000` (176.4 MiB) |
| entry RVA | `0x56a1ec8` |
| stack | reserve `0x100000`, commit `0x1000` |
| DLL characteristics | high-entropy VA, dynamic base, NX |
| directories | relocations, exception table, load config, TLS |
| TLS | 2 callbacks |
| imports | 587 functions from 68 DLLs |
| exports | 1: `__XMemAllocationHooks__` at RVA `0x6844380` |

The export is two routine pointers, not code: `xmem.rs` reads it as
`[usize; 2]` and uses the title's own allocator and free routines for
`XMemAlloc` and `XMemFree`, as the title itself does.

Sections, from the original headers:

| section | RVA | virtual size | raw size | role |
|---|---:|---:|---:|---|
| `.text` | `0x1000` | `0x5f3f966` | `0x5f3fa00` | title code |
| `.rdata` | `0x5f41000` | `0x8a0c0c` | `0x8a0e00` | read-only data |
| `.data` | `0x67e2000` | `0x43ec398` | `0x622e00` | writable data |
| `.pdata` | `0xabcf000` | `0x36cbac` | `0x36cc00` | exception unwind data |
| `.retplne` | `0xaf3c000` | `0xe4` | `0x200` | return/retpoline metadata |
| `.tls` | `0xaf3d000` | `0x1481` | `0x1600` | static TLS |
| `.voltbl` | `0xaf3f000` | `0x724` | `0x800` | volatile metadata |
| `.xbld` | `0xaf40000` | `0x6b9` | `0x800` | Xbox build metadata |
| `.reloc` | `0xaf41000` | `0x12a350` | `0x12a400` | base relocations |
| `.xbld` | `0xb06c000` | `0xdc` | `0x200` | Xbox build metadata |

Two `.xbld` sections are Xbox build metadata. The loader maps them like any
other section; nothing in this tree interprets them. The two TLS callbacks are
why `prepare.rs` clears the callback pointer and its relocation and calls the
callbacks only after imports are bound.

In `.text` the file offset is `RVA - 0x1000`; the hook offsets below are image
offsets (RVAs), so a reader of the file must subtract `0x1000` there. The
signature checks in the last section did exactly that through the PE section
table.

## What the title asks of the console

The exe's 68 DLLs fall into three groups: console APIs the port implements
(HLE), host Windows APIs the port passes through, and DLLs shipped beside the
title that the loader maps as title images.

Console-only imports of the exe, as `victory inspect --imports` reports them:

| DLL | functions | examples |
|---|---:|---|
| `xmem.dll` | 12 | `XMemAlloc`, `XMemVirtualAlloc`, `XMemAllocatePhysicalPages`, `XMemMapPhysicalPages`, `XMemTransferMemory` |
| `d3d12_xs.dll` | 3 | `D3D12XboxCreateDevice`, `D3D12ConfigureVirtualMemoryX`, `D3D12SerializeVersionedRootSignature` |
| `xg_xs.dll` | 2 | `XGCreateTextureComputer`, `XGSuggestSwizzleMode` |
| `chad.dll` | 5 | `XDspActivate`, `XDspConnectWithMaximumStreamLimit`, `XDspSubmitCommand` |
| `XCRDAPI.dll` | 1 | `DStorageGetFactory` |
| `xapu.dll` | 5 | `XApuConnect`, `XApuEnqueueCommand`, `XApuDequeueResult` |
| `AcpHal.dll` | 9 | `AcpHalCreate`, `ApuAlloc`, `ApuMapVirtualAddress` |
| `GameInput.dll` | 1 | ordinal 1 |
| `XboxBvhBuilder.dll` | 7 | BVH build/copy/rehydrate for ray tracing |
| `amd_fidelityfx_loader_xbox.dll` | 4 | `ffxCreateContext`, `ffxQuery`, `ffxDispatch` |
| `libHttpClient.GDK.dll` | 38 | `HCHttpCallCreate`, `HCHttpCallPerformAsync` |
| `Bink2Scarlett.dll` | 23 | `BinkOpenWithOptions`, `BinkDoFrameAsyncMulti` |

`victory census` over the dump reports 962 imported functions across 18
PE-shaped files: 125 HLE, 765 host, 72 missing. The 18 files are the title,
the 16 shipped DLLs and `Catalog000.bin` (PE subsystem 17, Xbox code catalog,
with no entry point, imports or exports; not a loaded module). The
console-only modules are fully covered by HLE:

| DLL | functions | HLE |
|---|---:|---:|
| `xmem.dll` | 13 across 4 images | 13 |
| `d3d12_xs.dll` | 4 across 3 images | 4 |
| `xg_xs.dll` | 2 | 2 |
| `xapu.dll` | 5 | 5 |
| `AcpHal.dll` | 9 | 9 |
| `chad.dll` | 5 | 5 |
| `GameInput.dll` | 1 | 1 |
| `XCRDAPI.dll` | 1 | 1 |

The 72 "missing" are not a runtime hole by themselves. `census` does not map
title DLLs; the loader does, and all 72 are imports of four shipped DLLs:
`Bink2Scarlett.dll` (23), `libHttpClient.GDK.dll` (38),
`XboxBvhBuilder.dll` (7) and `amd_fidelityfx_loader_xbox.dll` (4). The two
`OLEAUT32.dll` imports of `vccorlib140.dll` (ordinals 4 and 6, the C++/CX
string allocation pair) are host 2 after `oleaut32.dll` was added to
`HostPolicy`.

What each console area becomes on the host is described in
[architecture.md](architecture.md) and in the module headers:

* `xmem` — the title's memory model; `victory-gpu/port.rs` maps the 32-bit
  graphics heap in place, and `xmem.rs` reads the title's
  `__XMemAllocationHooks__` export.
* `d3d12_xs` — `victory-gpu` translates D3D12.X device, memory and root
  signature calls to host D3D12.
* `xg_xs` — `victory-formats` owns texture tiling and swizzles; `.ttpf`
  textures without a mode of their own use the 4 KiB standard mode
  (`victory-hle/src/modules/xg.rs`).
* `chad`, `xapu`, `AcpHal` — the audio DSP/APU command surface; all HLE.
* `XCRDAPI!DStorageGetFactory` — `victory-hle/src/modules/dstorage.rs`
  implements the DirectStorage factory, file, queue and status objects, the
  staging buffer and zlib/BCPack decompression; the title streams RPF chunks
  through it.
* `GameInput` — one HLE entry point; `mfplat`/`mfreadwrite`/`winhttp`/`ws2_32`
  stay on the host under `HostPolicy`.

## The dump on disk

109 files, 208.62 GB:

| type | files | size |
|---|---:|---:|
| `.rpf` | 22 | 150.23 GB |
| `.ttpf` | 57 | 57.94 GB |
| `.xvd` | 1 | 0.32 GB |
| `.exe` | 1 | 0.11 GB |
| `.dll` | 16 | about 5 MB |
| `.png` | 5 | about 3 MB |
| package metadata | 7 | about 0.84 MB |

The root holds 12 RPF archives (121.58 GB): `anim.rpf` 4.10 GB, `audio.rpf`
26.58 GB, `levels.rpf` 70.92 GB, `movies.rpf` 8.23 GB, `navmeshes.rpf`
6.25 GB, `packs.rpf` 4.47 GB, `data.rpf` 0.45 GB, `common.rpf` 0.006 GB,
`script.rpf` 0.004 GB, `shaders.rpf` 0.38 GB, `textures.rpf` 0.18 GB and
`appdata0.rpf` 8,880 bytes. `pack/` holds 10 more (28.65 GB): `core_bvh4.rpf`
7.73 GB, `core_licenses_data.rpf` 13,536 bytes, `core_restofworld.rpf`
1.21 GB, `core_restofworld001.rpf` 791,984 bytes, `shared_minigame000.rpf`
0.75 GB, `shared_minigame000_bvh4.rpf` 62 MB, `story000.rpf` 18.65 GB,
`story000_script.rpf` 78 MB, `story000_bvh4.rpf` 5,632 bytes and
`story000_restofworld.rpf` 198 MB.

`appdata0.rpf` is the title's own initial app data; `victory-hle`'s file layer
maps the console's `G:\appdata0.rpf` to `<game_dir>\appdata0.rpf`. The title's
settings (`settings.xml`) live in its persistent storage, not in a top-level
`settings.xml` in the dump; the `overlay\persistent`, `persistentcloudcache`,
`persistentcloudpers` and `persistentsettings` directories are the empty
initial state of that storage.

`gameos.xvd` is 348,069,888 bytes, SHA-256
`d02ff50ae9164e540ce55b60b2f128b5c78bab6bace6e5eee46e584438d9af36`. Its
first MiB has entropy 7.648 and no `XVD`/`XVC`/`MSFT`/`Xbox`/`XBE`/`XSF`
ASCII signature: it is compressed, encrypted or a raw virtual-disk stream, not
a header this document can read. Nothing in this tree references it, and the
port does not need it.

Package metadata: `appxmanifest.xml` (identity above), `MicrosoftGame.Config`
(TitleId `7952987A`, StoreId `9NL3WWNZLZZN`, executable `game_scarlett_master.exe`
with id `GTAO`, target device family `Scarlett`, 2048 MB persistent local
storage, SMT enabled, `Advanced` memory on both Lockhart and Anaconda),
`Catalog000.bin` (815,104 bytes; PE subsystem 17, Xbox code catalog, with no
entry point, imports or exports), `microsoft_gameconfig.bin`
(8,192 bytes), `resources.pri` (1,152 bytes),
`layout_3202719e-b4b4-421c-9f8f-70d1c4a7d60b_xs.xml` (13,698 bytes) and
`Update.alignmentchunk` (1 byte). They belong to the Xbox package; the port
does not read them to run the title.

The 16 shipped DLLs are the VC++ runtime (14.29.30157), `concrt140.dll`,
`vccorlib140.dll`, `vcomp140.dll`, AMD's FidelityFX loader 1.0.2.0 and
upscaler 3.1.5.0, `Bink2Scarlett.dll` (255,488 bytes), `libHttpClient.GDK.dll`
2.0.2608.31002, `XboxBvhBuilder.dll` (884,224 bytes) and `XCurl.dll` 2604.5.0.
Bink2 and XboxBvhBuilder carry no version resource. The four DLLs that supply
the 72 `census` "missing" imports export more than the title uses: Bink2 74
exports (the title imports 23), `libHttpClient.GDK` 129 (38), `XboxBvhBuilder`
12 (7) and the FidelityFX loader 5 (4). The loader maps them as title images;
no HLE implementation is needed for those 72.

### Texture packs (`.ttpf`)

57 files, 57.94 GB, all starting with the four bytes `RDS5` (`52 44 53 35`).
The extension is `.ttpf`; the files live in `data\ttdb` (44 files) and under
`pack\*\data\ttdb` (13 files). Grouped by directory:

| group | files | size |
|---|---:|---:|
| `data\ttdb\terrain` | 10 | 24.01 GB |
| `data\ttdb\maps` | 8 | 13.27 GB |
| `data\ttdb\props` | 5 | 5.69 GB |
| `data\ttdb\peds` | 9 | 5.53 GB |
| `data\ttdb\interiors` | 4 | 3.32 GB |
| `data\ttdb\weapons` | 2 | 2.01 GB |
| `data\ttdb\vehicles` | 3 | 1.79 GB |
| `data\ttdb\ui` | 2 | 0.79 GB |
| `data\ttdb\vfx` | 1 | 0.22 GB |
| `data\ttdb\lighting` | 1 | 0.14 GB |
| `data\ttdb\graphics` | 1 | 0.03 GB |
| `pack\core_restofworld` | 5 | 0.08 GB |
| `pack\shared_minigame000` | 2 | 0.18 GB |
| `pack\story000` | 3 | 0.86 GB |
| `pack\core_restofworld001` | 1 | under 0.01 GB |

The reader (RVA `0xf435f0`) checks the first 0x10 bytes, reads the magic at
+0, a 32-bit chunk count at +4, a 40-bit unpacked size at +8, and copies
`count` 8-byte chunk entries from **+0x10**; the 16 bytes that follow the table
are copied to the object. The chunk model, tested against the runtime and all
57 packs, resolves to:

| bits | field | meaning |
|---:|---|---|
| 0..25 | `file_end` | end of the chunk in the file, times 0x100 |
| 26..29 | `codec` | storage of the **next** chunk: 0 raw, 1..7 BCPack BC1..BC7, 8 zlib |
| 30..51 | `unpacked_end` | end of the chunk in the unpacked stream, times 0x1000 |
| 52..63 | unknown | likely a checksum; not used here |

Chunk 0 covers the RDS5 header/table itself and ends where the ETPF block
starts; the ETPF magic is at chunk 0's `file_end`; chunk 1 is the ETPF block
and the later chunks are surfaces. The last chunk's `file_end` equals the file
size and its `unpacked_end` equals the declared unpacked size, for every one of
the 57 packs. Example `pack\core_restofworld\data\ttdb\peds\ttdb_peds.ttpf`:
24,529,408 bytes on disk, 59,908,096 unpacked, 549 chunks, codecs 482 zlib,
63 BCPack BC1, 3 BCPack BC7 and 1 raw; chunk 0 ends at 0x1200 where `ETPF`
starts, and the last chunk ends at 24,529,408 / 59,908,096. The public
`ttpf-spec` (Kaitai and SPEC.md, MIT; merged from 0x52504639 and ttpf-viewer)
gets the header fields and the chunk bit layout right but starts the table at
+0x18; the runtime and all 57 files put it at +0x10, so the spec is off by one
chunk.

The reader's caller at `0x28c9cd0` loads a list of paths, calls the reader for
each and stores the objects; the single-file loader `0x28c8be0` sits in a
small function table at RVA `0x62fdaa8` (a destructor at -0x8 and a size getter
at +0x18 that returns `[object+8]`). None of those parses the chunk entries;
the later loader stage consumes the tables. The title reads the packs; the
port sees the textures the title creates from them, and `victory-formats` owns
the GPU layouts and BCPack streams.

### RPF archives

All 22 start with the little-endian 32-bit word `0x52504639`, which is the
bytes `39 46 50 52` on disk: `RPF9` read as a little-endian integer. The
64-byte plaintext header is now decoded: `payload_start` at +0x04 (end of the
TOC and start of the data), `split` at +0x08 (unknown), `trailer_size` at
+0x0C, `archive_id` at +0x10, generation words at +0x18/+0x1C, version at
+0x20/+0x22, `entry_count` at +0x24, `key_id` at +0x28, flags at +0x2C and
alignment at +0x30. We parsed all 22: every magic is right, every
`payload_start` and trailer is inside its file, the entry counts run from 2
(`appdata0.rpf`, `script.rpf`) to 2,078 (`levels.rpf`), the versions from 1.3
to 1.7, the flags are `0x90f01`/`0x90f02` and the alignment is 16. The TOC
from 0x40 to `payload_start` is encrypted with a table-based 128-bit block
cipher in CBC with a fixed IV; it decrypts to a column store. The records are
24 bytes (`offset/16`, flags, `stored/16`, decoded) or 20-byte compact records;
names are 32-bit joaat hashes in a separate column; payloads are raw or zlib
chains and may be nested RPF9s. The public `forge9` RPF9 spec
(`docs/rpf9_format.md`) and the GTAMods RPF page describe this; the reader's
`key_id` does not select the key (tools try the key material extracted from the
user's own executable), and this document reproduces neither the keys nor the
decrypted entries.

The opener (RVA `0xfc21c0`) checks the magic and creates a 0x60-byte object;
its constructor (RVA `0xfc2240`) reads the 0x100-byte header block through the
title's virtual file system. The vtable methods we traced (`+0x3b8` is
`GetFileAttributesW`, `+0x2a8` a read wrapper) are file utilities, not the TOC
parser. The opener's caller at `0x22372c0` opens a path, calls the object's
`+0x8` and `+0x3b8` methods and registers the archive in two arrays; it does
not read the table. The port does not parse RPF for rendering. The title reads
it through its file and DirectStorage paths, and `victory shader-info`/
`translate` only scan an uncompressed archive when asked to warm shaders.

### Shaders in `shaders.rpf`

`victory shader-info shaders.rpf` over the 411,695,600-byte archive:

```
containers found       26503 (in 1 files)
  with DXIL part       26503
  with LLVM bitcode    0
  PC-standard layout   0
  XDAT prefix          0
  xbop trailer         0
  with native code     26503
    Es                 195
    Gs                 195
    Vs                 2236
    Ps                 12101
    Ms                 9282
    Cs                 2689
  decoded programs     26698 (44386798 instructions)
```

`shader-info` over `data.rpf` and `common.rpf` found 0 containers; the shader
containers are in `shaders.rpf`. All containers carry a DXIL part and native
code; none is a PC-standard or LLVM-bitcode container, and none uses the
XDAT/xbop wrappers. The run's own
translation census is the authority for the used set: `findings.md` records
25,790 of 25,985 used shaders translated, the rest unused geometry shaders.
The archive scan counts 26,503 containers and 26,698 programs, so it includes
unused/duplicate containers that the run never asks for; the two numbers are
not a regression.

## Hook sites verified against this build

The table's RVAs are the image offsets recorded in the source files. A
PowerShell reader built the section map, converted each RVA to a file offset
and compared the expected bytes; all 17 matched exactly. The function entries
also resolve inside `.text` and begin with ordinary prologues (the copy sites'
`TITLE_MEMCPY` at `0x5f40560` is the CRT `memcpy` thunk the calls land on).

| area | source | sites (RVA) | result |
|---|---|---|---|
| descriptor record stores | `victory-loader/src/descriptor_sites.rs` | `0x4d9f04f`, `0x4d9f10d`, `0x4d9f19c`, `0x4eec95d`, `0x4eeca08`, `0x4eeca82` | 6/6 |
| descriptor table copies | same | `0x4d9f37d`, `0x4d9f540`, `0x4d9f25f` | 3/3 |
| frame-rate loads | `victory-loader/src/frame_rate.rs` | `0x1e0fc62`, `0x224359a` | 2/2 |
| simulation rate | same | `0x2241fdb` | 1/1 |
| output size | `victory-loader/src/resolution.rs` | `0x224352b` | 1/1 |
| back-buffer pool check | same | `0x247af25` | 1/1 |
| own upscaler scale | same | `0x28f1e78` | 1/1 |
| FidelityFX scale | same | `0x28ef680` | 1/1 |
| upscaler picker | same | `0x7e93f0` | 1/1 |

Function entries checked at `0x4d9efd0` and `0x4eec8e0` (the two descriptor
fillers), `0x5f40560` (the `memcpy` thunk), `0x1e0fb30` and `0x22434a0` (the
settings/device blocks), `0x247ab10` (the frame interval), `0x2478130` (the
screen-size setter), `0x7e93f0` and `0x28ef680` (the upscalers) and
`0x1e86440` (the graphics heap setup used by `port.rs`). All are present and
file-backed; most begin with ordinary prologues, and `0x5f40560` is the CRT
`memcpy` thunk the copy-site hooks call.

What that means for a future build: if the four bytes at one of these windows
change, the corresponding hook reports `Differs` and leaves the title alone
(`descriptor_sites.rs`, `frame_rate.rs` and `resolution.rs` all compare before
writing). This dump is not one of those: every window is the expected one.

## How the port consumes the dump

`victory run --execute` reads the exe, computes BLAKE3, prepares a DLL copy
(`IMAGE_FILE_DLL`, entry point cleared, import directory moved to its
terminator, TLS callback pointer cleared with its relocation made a no-op,
`FORCE_INTEGRITY` cleared, checksum zeroed), maps it and binds imports through
`victory-hle`. The title's static TLS is handled by `victory-loader::tls`; its
crash reporter names faults as `module+rva` (`victory-loader::crash`).
`victory-game::identify` now prints `1.0.2.1 retail` for this hash instead of
`unknown`.

The data path is the same picture from the other side: the title's file and
DirectStorage calls name paths on its console drive; `victory-hle::files`
rewrites the ones on the virtual drive to `game_dir`, persistent storage to
`VICTORY_DATA_DIR`; `dstorage.rs` serves the streaming reads; `xg.rs` and
`victory-formats` own the texture modes and layouts; `victory-gpu` owns
D3D12.X objects and command lists. The RPF/RDS5 containers themselves are
opaque to this layer: they are the title's format, read by the title, and only
the shader warm-up reads an uncompressed archive.

## Method, evidence and limits

REA was pointed at the exe first. `open_binary` bound the target as PE
`x86_64` with Ghidra 12.1.4 (profile digest
`ab1af6a0e002de5d4940f7e3d2cfd844cfe45f918fcd3678b343002640413374`; target
SHA-256 `e95020b2fa4a721db3df59fdecf75621730ac559d8835252f6c3b658d5a08993`).
The full Ghidra analysis of the 120 MB image did not finish inside REA's
900,000 ms provider budget: `binary_overview`/`list_documents` returned
`provider_timeout` and the session was closed with `close_binary`. A targeted
`rea decompile --file-offset 0x1e0ef30` hit the same `procedure_pseudo_code`
timeout at 900,000 ms; the import/auto-analysis is the cost, not the function.
The portable PE-resource tool refused the same file at its 64 MiB limit, and
the Rizin CLI profile is not runnable on this Windows host
(`ERR_REA_WINDOWS_NATIVE`).

A direct Ghidra 12.1.4 headless run with `-noanalysis` and a small decompile
script then decompiled the five key functions, the RPF object's vtable methods
and the RDS5 batch loader without the full auto-analysis:
`0x1e0fb30` (the frame settings block), `0x4d9efd0` (a descriptor filler),
`0xfc21c0` and `0xfc2240` (the RPF opener and constructor) and `0xf435f0`
(the RDS5 reader). It confirms the behaviour recorded above: the frame rate is
read from `[+0x210]`, clamped to 1000 and `1e6 / clamp(rate)` stored at
`0x98f84ac`; the descriptor filler copies 32-byte records to
`table + (word >> 11 & 0x7fe0)`; the RPF opener checks `0x52504639` and builds
a 0x60-byte object; the RDS5 header is as recorded. No pseudocode is stored in
this document.

The structural evidence therefore comes from the repository's own readers and
from direct PE work:

* `victory inspect <exe>` (the `victory-pe` parser): headers, sections,
  imports, export, TLS, BLAKE3 and CodeView key.
* `victory census` (the HLE resolver): the 18 images, 962 imports, 125 HLE,
  765 host, 72 missing, and the per-DLL table.
* `victory shader-info shaders.rpf`: the 26,503 containers and 26,698
  programs.
* `victory inspect --exports` on the four shipped DLLs: 74/129/12/5 exports;
  the 72 census "missing" are their exports, mapped by the loader.
* `pefile` and capstone over the exe: the RPF opener at `0xfc21c0`, the RDS5
  reader at `0xf435f0`, and the header fields recorded above.
* Ghidra 12.1.4 headless with `-noanalysis`, decompiling the five key
  functions, the RPF object's vtable methods at `0x1462fd890` and the RDS5
  batch loader at `0x28c9cd0`; it confirmed the behaviour and the object/vtable
  layout without a full auto-analysis.
* Frida, read-only, on a running `victory.exe` (prepared image
  `victory-image-b99f876b74d4a77f.dll`): RPF/RDS5 hooks; the RDS5 tables read
  at +0x10 matched the files for the sampled packs, and the RPF objects carried
  the archive size at +0x28. No game bytes or code are reproduced from the
  trace.
* A byte scan and entropy over `gameos.xvd`, and a read of the `.xbld`
  sections: the high-entropy/no-ASCII result and the GDK build strings above.
* A PE reader that maps RVAs through the section table and compares the
  expected bytes of the 17 hook sites.
* `Get-FileHash` for the SHA-256 values of the exe and the small package
  files; BLAKE3 from the `blake3` crate used by the loader itself.

What remains open:

* The RPF entry list: the container layout and encryption are described by the
  public spec and our header parse matches it, but the decrypted entries are
  not reproduced here. A tool that wants them can use the public decryptor with
  key material from the user's own executable; the port does not need them.
* `gameos.xvd` contents; the first MiB is high-entropy and has no ASCII
  signature, so it is compressed/encrypted or a raw virtual-disk stream.
* The exact used/unused split of the 26,503 shader containers; the run's
  translation census (25,985 used, 25,790 translated) is the current answer.

## Reproduce

```powershell
target\release\victory.exe inspect <game_dir>\game_scarlett_master.exe
target\release\victory.exe census --missing
target\release\victory.exe shader-info <game_dir>\shaders.rpf
Get-FileHash <game_dir>\game_scarlett_master.exe -Algorithm SHA256
scripts\verify-target.ps1 -Exe <game_dir>\game_scarlett_master.exe
```

`scripts\verify-target.ps1` reads the executable from `-Exe`, `-GameDir`, or
`[paths].game_dir` in `victory.toml`, sets `VICTORY_TEST_EXE`, and runs
`verify_target`. That test checks the known BLAKE3 and the 17 byte signatures;
without `VICTORY_TEST_EXE` it skips, so no game file is needed by the
repository.

The signature check is a PE section-table walk plus the expected bytes already
in `descriptor_sites.rs`, `frame_rate.rs` and `resolution.rs`; it needs no
Ghidra session. The 17 sites and their source files are in the table above.

## Community format references

- RPF9: [forge9's `docs/rpf9_format.md`](https://github.com/nineforge0/forge9/blob/main/docs/rpf9_format.md), [GTAMods RPF archive](https://gtamods.com/wiki/RPF_archive), [SentinelInteractive/0x52504639](https://github.com/SentinelInteractive/0x52504639).
- TTPF/RDS5: [BaptistSec/ttpf-spec](https://github.com/BaptistSec/ttpf-spec) (Kaitai and SPEC.md), [paryzius/ttpf-viewer](https://github.com/paryzius/ttpf-viewer).

These are public community notes, not code shipped here; the header parses and
RVAs above are ours. No RPF key material or decrypted entry list is included.

## What this document does not contain

No game assets, archives, textures, shaders, audio, video, text, tables or
executable code. No strings from the executable beyond public API names and
the package metadata needed to identify the build. No decompiled or
disassembled code. Hashes, offsets, section names, small magic numbers and
counts are the build identities and interoperability constants that
[asset-policy.md](asset-policy.md) allows. The dump stays outside the
repository.

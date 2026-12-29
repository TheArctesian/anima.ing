use super::{FitError, FitRequest, FitVerdict, KvShape, OverheadTable, estimate_fit};

const GIB: u64 = 1024 * 1024 * 1024;
const F16: u32 = 2;

fn shape(layers: u32, kv_heads: u32, head_dim: u32) -> KvShape {
    KvShape {
        layers,
        kv_heads,
        head_dim,
        bytes_per_element: F16,
    }
}

// meta-llama/Llama-3.1-8B-Instruct: 32 layers, 8 KV heads, head dim 128; Q4_K_M GGUF about 4.92 GB.
const LLAMA_8B_Q4: u64 = 4_920_000_000;
// meta-llama/Llama-3.1-70B-Instruct: 80 layers, 8 KV heads, head dim 128; Q4_K_M GGUF about 42.52 GB.
const LLAMA_70B_Q4: u64 = 42_520_000_000;

fn overhead() -> u64 {
    OverheadTable::default().bytes_for("llama.cpp", "metal")
}

fn request(weights: u64, kv: KvShape, context: u64, usable: u64) -> FitRequest {
    FitRequest {
        weight_bytes: weights,
        kv,
        context_tokens: context,
        overhead_bytes: overhead(),
        usable_bytes: usable,
    }
}

fn round_down(tokens: u64) -> u64 {
    tokens / 256 * 256
}

#[test]
fn kv_bytes_per_token_follow_the_formula() {
    assert_eq!(
        shape(32, 8, 128).bytes_per_token(),
        Ok(2 * 32 * 8 * 128 * 2)
    );
    assert_eq!(shape(28, 4, 128).bytes_per_token(), Ok(57_344));
}

#[test]
fn llama_70b_on_32_48_and_128_gib() {
    let kv = shape(80, 8, 128);
    let per_token = 2 * 80 * 8 * 128 * 2;
    let missing = LLAMA_70B_Q4 + overhead() + per_token * 256 - 32 * GIB;
    let small = request(LLAMA_70B_Q4, kv, 8192, 32 * GIB);
    assert_eq!(
        estimate_fit(&small),
        Ok(FitVerdict::NoContext {
            missing_bytes: missing
        })
    );

    let medium = request(LLAMA_70B_Q4, kv, 131_072, 48 * GIB);
    let largest = round_down((48 * GIB - LLAMA_70B_Q4 - overhead()) / per_token);
    let used = LLAMA_70B_Q4 + overhead() + per_token * largest;
    assert_eq!(
        estimate_fit(&medium),
        Ok(FitVerdict::ReducedContext {
            largest_context: largest,
            used_bytes: used
        })
    );

    let large = request(LLAMA_70B_Q4, kv, 131_072, 128 * GIB);
    let used = LLAMA_70B_Q4 + overhead() + per_token * 131_072;
    assert_eq!(
        estimate_fit(&large),
        Ok(FitVerdict::Fits { used_bytes: used })
    );
}

#[test]
fn context_below_one_step_is_no_context() {
    let per_token = 131_072;
    let usable = LLAMA_8B_Q4 + overhead() + per_token * 255;
    let r = request(LLAMA_8B_Q4, shape(32, 8, 128), 4096, usable);
    assert_eq!(
        estimate_fit(&r),
        Ok(FitVerdict::NoContext {
            missing_bytes: per_token
        })
    );
}

#[test]
fn huge_sizes_give_an_overflow_error() {
    let r = request(u64::MAX, shape(32, 8, 128), 1, 16 * GIB);
    assert_eq!(estimate_fit(&r), Err(FitError::Overflow));
    let kv = KvShape {
        layers: u32::MAX,
        kv_heads: u32::MAX,
        head_dim: u32::MAX,
        bytes_per_element: 2,
    };
    assert_eq!(kv.bytes_per_token(), Err(FitError::Overflow));
}

#[test]
fn fit_003_an_unlisted_runtime_and_backend_get_the_fallback_overhead() {
    let table = OverheadTable::default();
    assert_eq!(table.bytes_for("vllm", "cuda"), table.fallback_bytes);
    assert_eq!(table.bytes_for("mlx", "cpu"), table.fallback_bytes);
}

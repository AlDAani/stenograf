use crate::core::types::ModelInfo;

/// Hears Russian and English without a hint and switches between them inside
/// one recording, so it takes no language choice.
pub const SELF_SWITCHING_MODEL: &str = "gigaam-v4";

// Sizes and checksums match the files on Hugging Face as of 2026-12-21.
pub fn catalog() -> Vec<ModelInfo> {
    vec![
        ModelInfo {
            id: SELF_SWITCHING_MODEL.into(),
            name: "GigaAM-v4".into(),
            languages: vec!["ru".into(), "en".into()],
            file_name: "gigaam-v4-e2e-rnnt-Q8_0.gguf".into(),
            url: "https://huggingface.co/handy-computer/gigaam-v4-e2e-rnnt-gguf/resolve/main/gigaam-v4-e2e-rnnt-Q8_0.gguf".into(),
            sha256: "debd6179b9948beba5c60c0944285e577f732610dd50dee1233884e4b46e3e29".into(),
            size_bytes: 255_076_352,
            recommended: true,
        },
        ModelInfo {
            id: "gigaam-multilingual-v2".into(),
            name: "GigaAM Multilingual-v2".into(),
            languages: vec![],
            file_name: "gigaam-multilingual-v2-e2e-rnnt-Q8_0.gguf".into(),
            url: "https://huggingface.co/handy-computer/gigaam-multilingual-v2-e2e-rnnt-gguf/resolve/main/gigaam-multilingual-v2-e2e-rnnt-Q8_0.gguf".into(),
            sha256: "7918692c4479aef98a73df426df7d0487919676880f5ce667d8c484413cfaf03".into(),
            size_bytes: 827_548_800,
            recommended: false,
        },
        ModelInfo {
            id: "whisper-large-v3-turbo".into(),
            name: "Whisper large-v3 turbo".into(),
            languages: vec![],
            file_name: "whisper-large-v3-turbo-Q8_0.gguf".into(),
            url: "https://huggingface.co/handy-computer/whisper-large-v3-turbo-gguf/resolve/main/whisper-large-v3-turbo-Q8_0.gguf".into(),
            sha256: "257aa7ec9121c22c167d5e2c49e3e76b4ba0e6e27ebc13074eba0a80f8190220".into(),
            size_bytes: 886_381_728,
            recommended: false,
        },
    ]
}

pub fn find(id: &str) -> Option<ModelInfo> {
    catalog().into_iter().find(|m| m.id == id)
}

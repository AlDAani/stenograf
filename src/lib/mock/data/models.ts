import type { ModelInfo } from "../../types";

export const MODELS: ModelInfo[] = [
  {
    id: "gigaam-v4",
    name: "GigaAM-v4",
    languages: ["ru", "en"],
    fileName: "gigaam-v4-e2e-rnnt-Q8_0.gguf",
    url: "https://huggingface.co/handy-computer/gigaam-v4-e2e-rnnt-gguf/resolve/main/gigaam-v4-e2e-rnnt-Q8_0.gguf",
    sha256: "debd6179b9948beba5c60c0944285e577f732610dd50dee1233884e4b46e3e29",
    sizeBytes: 255_076_352,
    recommended: true,
  },
  {
    id: "gigaam-multilingual-v2",
    name: "GigaAM Multilingual-v2",
    languages: [],
    fileName: "gigaam-multilingual-v2-e2e-rnnt-Q8_0.gguf",
    url: "https://huggingface.co/handy-computer/gigaam-multilingual-v2-e2e-rnnt-gguf/resolve/main/gigaam-multilingual-v2-e2e-rnnt-Q8_0.gguf",
    sha256: "7918692c4479aef98a73df426df7d0487919676880f5ce667d8c484413cfaf03",
    sizeBytes: 827_548_800,
    recommended: false,
  },
  {
    id: "whisper-large-v3-turbo",
    name: "Whisper large-v3 turbo",
    languages: [],
    fileName: "whisper-large-v3-turbo-Q8_0.gguf",
    url: "https://huggingface.co/handy-computer/whisper-large-v3-turbo-gguf/resolve/main/whisper-large-v3-turbo-Q8_0.gguf",
    sha256: "257aa7ec9121c22c167d5e2c49e3e76b4ba0e6e27ebc13074eba0a80f8190220",
    sizeBytes: 886_381_728,
    recommended: false,
  },
];

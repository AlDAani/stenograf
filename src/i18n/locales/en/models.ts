const models = {
  title: "Models",
  loading: "Loading",
  retry: "Retry",
  recommended: "Recommended",
  active: "Active",
  downloaded: "Downloaded",
  anyLanguage: "many languages",
  download: "Download",
  downloadNamed: (name: string) => `Download ${name}`,
  cancel: "Cancel",
  makeActive: "Make active",
  delete: "Delete",
  deleteNamed: (name: string) => `Delete ${name}`,
  deleteQuestion: "Delete the model?",
  verifying: "Checking the file…",
  received: (done: string, total: string) => `${done} of ${total}`,
  timeLeft: (duration: string) => `${duration} left`,
  firstModel: "First model",
  otherModels: "Other models",
  descriptions: {
    "gigaam-v4": "Russian and English. More accurate than Whisper on Russian speech and 8 times faster.",
    "gigaam-multilingual-v2": "21 languages, including Russian, English, Kazakh and Ukrainian. Three times larger than GigaAM-v4.",
    "whisper-large-v3-turbo": "About 100 languages. Better with code and English phrases, slower than GigaAM.",
  },
};

export default models;

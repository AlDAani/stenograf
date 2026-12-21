const shell = {
  appName: "Stenograf",
  sections: "Sections",
  nav: {
    queue: "Queue",
    library: "Library",
    models: "Models",
    settings: "Settings",
  },
  withShortcut: (label: string, shortcut: string) => `${label} (${shortcut})`,
  inProgress: (count: string) => `${count} in progress`,
  status: {
    working: "Transcribing",
    paused: "Paused",
    idle: "Idle",
  },
  dropToAdd: "Add to queue",
};

export default shell;

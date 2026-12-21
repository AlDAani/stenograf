const updates = {
  title: "Updates",
  check: "Check for updates",
  checking: "Checking…",
  upToDate: "Up to date",
  available: (version: string) => `Version ${version} is available`,
  currentVersion: "Current version",
  newVersion: "New version",
  notes: "What’s new",
  install: "Install and restart",
  downloading: "Downloading…",
  percent: (n: number) => `${n}%`,
  restarting: "Restarting…",
  waiting: "Installs when the queue is done",
  checkFailed: "Couldn’t check for updates",
  installFailed: "Couldn’t install the update",
  auto: "Update automatically",
  chip: {
    available: (version: string) => `Update to ${version}`,
    downloading: "Updating…",
    waiting: "Update after the queue",
    restarting: "Restarting…",
  },
};

export default updates;

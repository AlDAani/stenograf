import type { AppInfo, Settings } from "../../types";
import { HOME } from "../data/samples";
import { settings } from "../state";
import { clone, type Command } from "../util";

function appInfo(): AppInfo {
  const ua = typeof navigator !== "undefined" ? navigator.userAgent : "";
  const os: AppInfo["os"] = /Windows/i.test(ua) ? "windows" : /Mac/i.test(ua) ? "macos" : "linux";
  return {
    version: "0.1.0",
    dataDir:
      os === "windows"
        ? "C:\\Users\\demo\\AppData\\Roaming\\app.stenograf.desktop"
        : `${HOME}/Library/Application Support/app.stenograf.desktop`,
    backend: os === "macos" ? "Metal" : "Vulkan",
    os,
  };
}

export const appCommands: Record<string, Command> = {
  app_info: () => appInfo(),
  get_settings: () => settings,
  save_settings: (a) => Object.assign(settings, clone(a.settings as Settings)),
};

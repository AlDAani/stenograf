/**
 * Browser stand-in for the Tauri backend: api.ts routes every command and
 * event here outside Tauri, so screens can be built and screenshotted
 * without the native app. Dev-only; never part of the native build's backend.
 */
import { appCommands } from "./handlers/app";
import { exportCommands } from "./handlers/export";
import { libraryCommands } from "./handlers/library";
import { modelCommands } from "./handlers/models";
import { queueCommands } from "./handlers/queue";
import { recordingCommands } from "./handlers/recording";
import { startWorker } from "./handlers/worker";
import { clone, delay, fail, type Args, type Command } from "./util";

export { listen } from "./events";
export { mediaUrl } from "./handlers/media";
export { droppedPaths, pickFiles, pickFolder } from "./handlers/queue";

const commands: Record<string, Command> = {
  ...appCommands,
  ...modelCommands,
  ...queueCommands,
  ...libraryCommands,
  ...exportCommands,
  ...recordingCommands,
};

startWorker();

/** Same contract as Tauri's invoke: resolves with a copy of the result, rejects with ErrorInfo. */
export async function invoke<T>(cmd: string, args?: Args): Promise<T> {
  await delay(20 + Math.random() * 40);
  const command = commands[cmd];
  if (!command) throw fail("other", `unknown command: ${cmd}`);
  return clone(await command(args ?? {})) as T;
}

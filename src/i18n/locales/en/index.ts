import common from "./common";
import errors from "./errors";
import library from "./library";
import models from "./models";
import queue from "./queue";
import settings from "./settings";
import shell from "./shell";
import transcript from "./transcript";
import updates from "./updates";
import recording from "./recording";

const en = { common, shell, errors, queue, library, transcript, models, settings, updates, recording };

export default en;
export type Dict = typeof en;

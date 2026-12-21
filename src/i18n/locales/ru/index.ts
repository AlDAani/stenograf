import type { Dict } from "../en";
import type { Widen } from "../../types";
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

const ru: Widen<Dict> = { common, shell, errors, queue, library, transcript, models, settings, updates, recording };

export default ru;

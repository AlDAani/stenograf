import type en from "../en/recording";
import type { Widen } from "../../types";

const recording: Widen<typeof en> = {
  record: "Записать встречу",
  stop: "Стоп",
  recording: "Идёт запись",
  processing: "Расшифровка…",
  me: "Я",
  them: "Собеседники",
  failed: "Запись не удалась",
  dismiss: "Закрыть",
};

export default recording;

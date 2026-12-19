import type { LogFileType } from "../bindings/LogFileType";
import type { LogFilesResponseType } from "../bindings/LogFilesResponseType";
import { RoutesApi } from "../bindings/RoutesApi";
import { DEMO_MODE } from "../demo/demo.constants";
import { basePath, http } from "./http";

// ! The server's log files, for a browser that cannot open its folder: the demo has none.
export const fetchLogFiles = async (): Promise<LogFileType[]> =>
  DEMO_MODE ? [] : (await http<LogFilesResponseType>(RoutesApi.LOGS_FILES)).data.files;

// ! Streamed by the browser itself from the server, never read into the page first.
export const downloadLogFile = (name: string): void => {
  const anchor = document.createElement("a");

  anchor.href = `${basePath}${RoutesApi.LOGS_FILE.slice(1)}?name=${encodeURIComponent(name)}`;
  anchor.download = name;
  anchor.click();
};

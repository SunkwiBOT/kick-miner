import type { AppInfoType } from "../bindings/AppInfoType";
import { APP_TITLE } from "../../platform/platform.constants";

const DEMO_DATA_DIR = "/data";

// ! The Docker image's folders: the demo runs in a browser, like a server's dashboard.
export const demoAppInfo = (version: string): AppInfoType => ({
  name: APP_TITLE,
  version,
  platform: "linux",
  data_dir: DEMO_DATA_DIR,
  logs_dir: `${DEMO_DATA_DIR}/logs`,
});

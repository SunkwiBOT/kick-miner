import { BASE_PATH } from "./state/routes.utils";

// ! The same absolute sub-path the router found (`routes.utils.ts`): a file of `ui/public/`
// keeps resolving under it however deep the current SPA route is, wherever the build is served
// from, unlike a path built straight from `import.meta.env.BASE_URL` (relative, `./`, outside
// the demo).
export const publicAsset = (path: string): string => `${BASE_PATH}${path}`;

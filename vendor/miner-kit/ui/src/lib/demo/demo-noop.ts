// ! Resolved here only outside demo mode (`vite.config.js`'s `$demo-runtime` alias): `client.ts`
// only ever calls these behind `if (DEMO_MODE)`, which is never true here, so the real
// `demo-backend.ts` (fixtures, live-API mapping) never enters this build's module graph at all.
import type { AuthStatusType } from "../bindings/AuthStatusType";
import type { StartupProblemType } from "../bindings/StartupProblemType";

const unreachable = (): never => {
  throw new Error("the demo backend was called outside demo mode");
};

export const demoTransport = async (): Promise<unknown> => unreachable();

export const demoSubscribe = (): (() => void) => unreachable();

export const demoAuthStatus = (): AuthStatusType => unreachable();

export const demoStartupProblem = (): StartupProblemType | null => unreachable();

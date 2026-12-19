// ! The shared dashboard is one tree laid over the app's own: a file of the app's
// `ui/src` wins over the kit's file at the same path, and every `$lib/…` or
// relative import, from either tree, is looked up in the app first, then in the
// kit. A shared component thus reaches the app's own icons, texts and API.

import { existsSync, statSync } from "node:fs";
import nodePath from "node:path";

const EXTENSIONS = ["", ".ts", ".js", ".svelte", ".svelte.ts", "/index.ts", "/index.js"];
const LIB = "$lib";
const ROOT_SRC = "/src/";

const fileExists = (file) => existsSync(file) && statSync(file).isFile();

// ! `roots`: the app's `ui/src` first, then the kit's. `path` is the system's path module (a
// Windows one joins with `\`); every id handed back to Vite is `/`-separated, as Vite and its
// plugins key modules: a Svelte component resolved to a `\` id never finds its own styles.
export const overlay = (roots, { path = nodePath, isFile = fileExists } = {}) => {
  const { dirname, join, relative, sep } = path;
  const viteId = (file) => file.split(sep).join("/");

  const inside = (root, file) => {
    const rest = relative(root, file);

    return rest !== "" && !rest.startsWith("..") && !path.isAbsolute(rest) ? rest : null;
  };

  const logical = (spec, importer) => {
    if (spec === LIB || spec.startsWith(`${LIB}/`)) {
      return join("lib", spec.slice(LIB.length));
    }

    // ! The page's own entry (`index.html`'s `/src/main.ts`), named from the app's `ui/` root.
    if (spec.startsWith(ROOT_SRC)) {
      return spec.slice(ROOT_SRC.length);
    }

    if (!importer || !(spec.startsWith("./") || spec.startsWith("../"))) {
      return null;
    }

    // ! From either tree, or from outside both (a test naming the app's file).
    const target = join(dirname(importer), spec);

    return roots.map((root) => inside(root, target)).find((rest) => rest !== null) ?? null;
  };

  const resolve = (spec, importer) => {
    const [file, query] = spec.split("?", 2);
    const wanted = logical(file, importer?.split("?", 1)[0]);

    if (wanted === null) {
      return null;
    }

    // ! `./utils.js` names the `./utils.ts` source, as TypeScript lets it.
    const stems = wanted.endsWith(".js") ? [wanted, wanted.slice(0, -".js".length)] : [wanted];

    for (const root of roots) {
      for (const stem of stems) {
        for (const extension of EXTENSIONS) {
          const candidate = join(root, stem + extension);

          if (isFile(candidate)) {
            const id = viteId(candidate);

            return query === undefined ? id : `${id}?${query}`;
          }
        }
      }
    }

    return null;
  };

  return { resolve };
};

export const uiOverlay = (roots) => {
  const { resolve } = overlay(roots);

  return {
    name: "miner-kit-ui-overlay",
    enforce: "pre",
    resolveId(spec, importer) {
      return resolve(spec, importer);
    },
  };
};

import type { Plugin } from "vite";

const STYLE_REQUEST = /\.svelte\?(?:.*&)?svelte&type=style&lang\.css$/;

export function compileBeforeStyles(): Plugin {
  return {
    name: "typserif:compile-before-styles",
    apply: "serve",
    enforce: "pre",
    load: {
      filter: { id: STYLE_REQUEST },
      async handler(id) {
        const componentPath = id.slice(0, id.indexOf("?"));
        const isCompiled = this.getModuleInfo(componentPath)?.meta.svelte !== undefined;
        if (!isCompiled && this.environment.mode === "dev") await this.environment.transformRequest(componentPath);
        return null;
      },
    },
  };
}

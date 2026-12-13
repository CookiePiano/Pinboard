export type Platform = "windows" | "linux";

export const platform: Platform =
  typeof navigator !== "undefined" && /Windows/.test(navigator.userAgent) ? "windows" : "linux";

export const isLinux = platform === "linux";

export const superKeyLabel = isLinux ? "Super" : "Windows";

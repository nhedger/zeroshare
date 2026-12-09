import { defineConfig } from "blume";

export default defineConfig({
  title: "zeroshare",
  description:
    "Self-hosted, end-to-end encrypted file sharing and dropboxes on top of any S3-compatible bucket.",
  logo: {
    image: { light: "/logo.svg", dark: "/logo-dark.svg", alt: "zeroshare" },
  },
  theme: {
    accent: "teal",
  },
  github: {
    owner: "nhedger",
    repo: "zeroshare",
    dir: "website",
  },
});

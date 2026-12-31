import type { Metadata } from "next";
import "@fontsource/inter/latin-400.css";
import "@fontsource/inter/latin-500.css";
import "@fontsource/inter/latin-600.css";
import "@fontsource/inter/latin-700.css";
import "@fontsource/barlow-condensed/latin-400.css";
import "@fontsource/barlow-condensed/latin-500.css";
import "@fontsource/barlow-condensed/latin-600.css";
import "@fontsource/barlow-condensed/latin-700.css";
import { AppDataProvider } from "@/presentation/components/app-data-provider";
import { AppShell } from "@/presentation/components/app-shell";
import "./styles.css";

export const metadata: Metadata = {
  title: "teteloso — Dashboard",
  description: "Painel local de produtividade teteloso",
  icons: {
    icon: [{ url: "/assets/brand/brand-lockup-teteloso.svg", type: "image/svg+xml" }],
  },
};

export default function RootLayout({ children }: Readonly<{ children: React.ReactNode }>) {
  return (
    <html lang="pt-BR" data-scroll-behavior="smooth">
      <head>
        <link rel="preload" as="image" href="/assets/brand/brand-lockup-teteloso.webp" type="image/webp" />
        <link rel="preload" as="image" href="/assets/brand/brand-mascot-genie.webp" type="image/webp" />
      </head>
      <body>
        <AppDataProvider>
          <AppShell>{children}</AppShell>
        </AppDataProvider>
      </body>
    </html>
  );
}

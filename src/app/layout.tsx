import type { Metadata } from "next";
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
    <html lang="pt-BR">
      <body>{children}</body>
    </html>
  );
}

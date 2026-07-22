import type { Metadata } from "next";
import { Inter } from "next/font/google";
import { AuthProvider } from "@/shared/providers";
import "./globals.css";

const inter = Inter({ subsets: ["latin"] });

export const metadata: Metadata = {
  title: "Distributed Coordination Platform System",
  description: "Autonomous drone network fleet command and peer-to-peer gossip protocol control station.",
};

export default function RootLayout({
  children,
}: Readonly<{
  children: React.ReactNode;
}>) {
  return (
    <html lang="en">
      <body className={`${inter.className} antialiased bg-gray-50 dark:bg-slate-950 text-gray-900 dark:text-white`}>
        <AuthProvider>{children}</AuthProvider>
      </body>
    </html>
  );
}

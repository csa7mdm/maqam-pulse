class ZenPulse < Formula
  desc "Ultra-lightweight pure-Rust system health instrument & <10ms local MCP server"
  homepage "https://github.com/maqam-dev/zen-pulse"
  version "0.5.0"
  license "AGPL-3.0-or-later"

  on_macos do
    url "https://github.com/maqam-dev/zen-pulse/releases/download/v0.5.0/zen-pulse-v0.5.0-macos-arm64.tar.gz"
    sha256 "REPLACE_WITH_MACOS_SHA256"
  end

  on_linux do
    url "https://github.com/maqam-dev/zen-pulse/releases/download/v0.5.0/zen-pulse-v0.5.0-linux-x64.tar.gz"
    sha256 "REPLACE_WITH_LINUX_SHA256"
  end

  def install
    bin.install "zen-pulse"
    bin.install "zen-pulse-mcp"
    pkgshare.install "packs", "studio"
  end
end

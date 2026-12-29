// Written by tools/site.sh from catalog/. Do not edit.
const KATALOG = [
  {
    "aciklama": "Birçok yapay zeka sağlayıcısıyla terminalden konuşur",
    "dagitimlar": [
      "debian",
      "ubuntu",
      "fedora",
      "arch"
    ],
    "dil": "Rust",
    "etiketler": [
      "cli",
      "sohbet"
    ],
    "id": "aichat",
    "kategori": "yapay-zeka-araclari",
    "komutlar": {
      "cargo": "aichat",
      "pacman": "aichat"
    },
    "kurulum": {
      "cargo": "aichat",
      "pacman": "aichat"
    },
    "surum": "0.30.0"
  },
  {
    "aciklama": "Ollama modelleri için sade sohbet penceresi",
    "dagitimlar": [
      "debian",
      "ubuntu",
      "fedora",
      "arch"
    ],
    "dil": "Python",
    "etiketler": [
      "yerel",
      "sohbet"
    ],
    "id": "alpaca",
    "kategori": "yapay-zeka-araclari",
    "komutlar": null,
    "kurulum": {
      "flatpak": "com.jeffser.Alpaca"
    },
    "surum": null
  },
  {
    "aciklama": "AMD işlemciler için güvenlik ve hata düzeltmeleri. Debian'da non-free-firmware deposu ister",
    "dagitimlar": [
      "debian",
      "ubuntu",
      "fedora",
      "arch"
    ],
    "dil": "Veri",
    "etiketler": [
      "işlemci",
      "amd"
    ],
    "id": "amd-microcode",
    "kategori": "suruculer",
    "komutlar": null,
    "kurulum": {
      "apt": "amd64-microcode",
      "dnf": "amd-ucode-firmware",
      "pacman": "amd-ucode"
    },
    "surum": null
  },
  {
    "aciklama": "GNOME üst çubuğunda uygulama simgelerini gösterir",
    "dagitimlar": [
      "debian",
      "ubuntu",
      "fedora",
      "arch"
    ],
    "dil": "JavaScript",
    "etiketler": [
      "gnome",
      "panel"
    ],
    "id": "appindicator",
    "kategori": "eklentiler",
    "komutlar": null,
    "kurulum": {
      "apt": "gnome-shell-extension-appindicator",
      "dnf": "gnome-shell-extension-appindicator",
      "pacman": "gnome-shell-extension-appindicator"
    },
    "surum": null
  },
  {
    "aciklama": "Ses kaydeder ve düzenler",
    "dagitimlar": [
      "debian",
      "ubuntu",
      "fedora",
      "arch"
    ],
    "dil": "C++",
    "etiketler": [
      "ses",
      "kayıt"
    ],
    "id": "audacity",
    "kategori": "uygulamalar",
    "komutlar": null,
    "kurulum": {
      "flatpak": "org.audacityteam.Audacity"
    },
    "surum": null
  },
  {
    "aciklama": "Dosyaları renkli ve satır numaralı gösterir",
    "dagitimlar": [
      "debian",
      "ubuntu",
      "fedora",
      "arch"
    ],
    "dil": "Rust",
    "etiketler": [
      "dosya",
      "görüntüleme"
    ],
    "id": "bat",
    "kategori": "gelistirici-araclari",
    "komutlar": {
      "apt": "batcat",
      "cargo": "bat",
      "dnf": "bat",
      "pacman": "bat"
    },
    "kurulum": {
      "apt": "bat",
      "cargo": "bat",
      "dnf": "bat",
      "pacman": "bat"
    },
    "surum": "0.27.0"
  },
  {
    "aciklama": "Python kodunu tek bir biçime sokar",
    "dagitimlar": [
      "debian",
      "ubuntu",
      "fedora",
      "arch"
    ],
    "dil": "Python",
    "etiketler": [
      "python",
      "biçimlendirme"
    ],
    "id": "black",
    "kategori": "gelistirici-araclari",
    "komutlar": {
      "apt": "black",
      "dnf": "black",
      "pacman": "black"
    },
    "kurulum": {
      "apt": "black",
      "dnf": "black",
      "pacman": "python-black"
    },
    "surum": null
  },
  {
    "aciklama": "3B modelleme, animasyon ve kurgu yapar",
    "dagitimlar": [
      "debian",
      "ubuntu",
      "fedora",
      "arch"
    ],
    "dil": "C++",
    "etiketler": [
      "3b",
      "animasyon"
    ],
    "id": "blender",
    "kategori": "uygulamalar",
    "komutlar": null,
    "kurulum": {
      "flatpak": "org.blender.Blender"
    },
    "surum": null
  },
  {
    "aciklama": "Windows programlarını ayrı ortamlarda çalıştırır",
    "dagitimlar": [
      "debian",
      "ubuntu",
      "fedora",
      "arch"
    ],
    "dil": "Python",
    "etiketler": [
      "windows",
      "wine"
    ],
    "id": "bottles",
    "kategori": "uygulamalar",
    "komutlar": null,
    "kurulum": {
      "flatpak": "com.usebottles.bottles"
    },
    "surum": null
  },
  {
    "aciklama": "İşlemci, bellek ve ağ kullanımını grafikle izler",
    "dagitimlar": [
      "debian",
      "ubuntu",
      "fedora",
      "arch"
    ],
    "dil": "Rust",
    "etiketler": [
      "sistem",
      "izleme"
    ],
    "id": "bottom",
    "kategori": "gelistirici-araclari",
    "komutlar": {
      "apt": "btm",
      "cargo": "btm",
      "pacman": "btm"
    },
    "kurulum": {
      "apt": "btm",
      "cargo": "bottom",
      "pacman": "bottom"
    },
    "surum": "0.16.1"
  },
  {
    "aciklama": "Broadcom kablosuz kartları için sürücü. Debian'da non-free deposu ister",
    "dagitimlar": [
      "debian",
      "ubuntu",
      "arch"
    ],
    "dil": "C",
    "etiketler": [
      "kablosuz",
      "broadcom"
    ],
    "id": "broadcom-wl",
    "kategori": "suruculer",
    "komutlar": null,
    "kurulum": {
      "apt": "broadcom-sta-dkms",
      "pacman": "broadcom-wl-dkms"
    },
    "surum": null
  },
  {
    "aciklama": "Terminalde çalışan kodlama ajanı, Anthropic hesabı ister",
    "dagitimlar": [
      "debian",
      "ubuntu",
      "fedora",
      "arch"
    ],
    "dil": "TypeScript",
    "etiketler": [
      "kod",
      "ajan"
    ],
    "id": "claude-code",
    "kategori": "yapay-zeka-araclari",
    "komutlar": {
      "npm": "claude"
    },
    "kurulum": {
      "npm": "@anthropic-ai/claude-code"
    },
    "surum": "2.1.358"
  },
  {
    "aciklama": "OpenAI'nin terminalde çalışan kodlama ajanı",
    "dagitimlar": [
      "debian",
      "ubuntu",
      "fedora",
      "arch"
    ],
    "dil": "Rust",
    "etiketler": [
      "kod",
      "ajan"
    ],
    "id": "codex",
    "kategori": "yapay-zeka-araclari",
    "komutlar": {
      "npm": "codex",
      "pacman": "codex"
    },
    "kurulum": {
      "npm": "@openai/codex",
      "pacman": "openai-codex"
    },
    "surum": "0.180.0"
  },
  {
    "aciklama": "Bütün sitelere koyu görünüm verir",
    "dagitimlar": [
      "arch"
    ],
    "dil": "TypeScript",
    "etiketler": [
      "firefox",
      "görünüm"
    ],
    "id": "dark-reader",
    "kategori": "eklentiler",
    "komutlar": null,
    "kurulum": {
      "pacman": "firefox-dark-reader"
    },
    "surum": null
  },
  {
    "aciklama": "GNOME uygulama çubuğunu sürekli görünen bir rıhtım yapar",
    "dagitimlar": [
      "debian",
      "ubuntu",
      "fedora"
    ],
    "dil": "JavaScript",
    "etiketler": [
      "gnome",
      "rıhtım"
    ],
    "id": "dash-to-dock",
    "kategori": "eklentiler",
    "komutlar": null,
    "kurulum": {
      "apt": "gnome-shell-extension-dashtodock",
      "dnf": "gnome-shell-extension-dash-to-dock"
    },
    "surum": null
  },
  {
    "aciklama": "Git farklarını sözdizimi renkleriyle gösterir",
    "dagitimlar": [
      "debian",
      "ubuntu",
      "fedora",
      "arch"
    ],
    "dil": "Rust",
    "etiketler": [
      "git",
      "görüntüleme"
    ],
    "id": "delta",
    "kategori": "gelistirici-araclari",
    "komutlar": {
      "apt": "delta",
      "cargo": "delta",
      "dnf": "delta",
      "pacman": "delta"
    },
    "kurulum": {
      "apt": "git-delta",
      "cargo": "git-delta",
      "dnf": "git-delta",
      "pacman": "git-delta"
    },
    "surum": "0.26.1"
  },
  {
    "aciklama": "Kod farklarını satıra göre değil, sözdizimine göre gösterir",
    "dagitimlar": [
      "debian",
      "ubuntu",
      "fedora",
      "arch"
    ],
    "dil": "Rust",
    "etiketler": [
      "kod",
      "git"
    ],
    "id": "difftastic",
    "kategori": "gelistirici-araclari",
    "komutlar": {
      "cargo": "difft",
      "dnf": "difft",
      "pacman": "difft"
    },
    "kurulum": {
      "cargo": "difftastic",
      "dnf": "difftastic",
      "pacman": "difftastic"
    },
    "surum": "0.72.0"
  },
  {
    "aciklama": "Klasöre girince ortam değişkenlerini yükler",
    "dagitimlar": [
      "debian",
      "ubuntu",
      "fedora",
      "arch"
    ],
    "dil": "Go",
    "etiketler": [
      "kabuk",
      "ortam"
    ],
    "id": "direnv",
    "kategori": "gelistirici-araclari",
    "komutlar": {
      "apt": "direnv",
      "dnf": "direnv",
      "pacman": "direnv"
    },
    "kurulum": {
      "apt": "direnv",
      "dnf": "direnv",
      "pacman": "direnv"
    },
    "surum": null
  },
  {
    "aciklama": "Uygulamaları kapsayıcılarda çalıştırır",
    "dagitimlar": [
      "debian",
      "ubuntu",
      "fedora",
      "arch"
    ],
    "dil": "Go",
    "etiketler": [
      "kapsayıcı",
      "sunucu"
    ],
    "id": "docker",
    "kategori": "gelistirici-araclari",
    "komutlar": {
      "apt": "docker",
      "dnf": "docker",
      "pacman": "docker"
    },
    "kurulum": {
      "apt": "docker.io",
      "dnf": "moby-engine",
      "pacman": "docker"
    },
    "surum": null
  },
  {
    "aciklama": "Diskte en çok yer kaplayan klasörleri gösterir",
    "dagitimlar": [
      "debian",
      "ubuntu",
      "fedora",
      "arch"
    ],
    "dil": "Rust",
    "etiketler": [
      "disk",
      "cli"
    ],
    "id": "dust",
    "kategori": "gelistirici-araclari",
    "komutlar": {
      "apt": "dust",
      "cargo": "dust",
      "dnf": "dust",
      "pacman": "dust"
    },
    "kurulum": {
      "apt": "du-dust",
      "cargo": "du-dust",
      "dnf": "du-dust",
      "pacman": "dust"
    },
    "surum": "1.2.8"
  },
  {
    "aciklama": "Klasör içeriğini renk ve git durumuyla listeler",
    "dagitimlar": [
      "debian",
      "ubuntu",
      "fedora",
      "arch"
    ],
    "dil": "Rust",
    "etiketler": [
      "dosya",
      "listeleme"
    ],
    "id": "eza",
    "kategori": "gelistirici-araclari",
    "komutlar": {
      "apt": "eza",
      "cargo": "eza",
      "dnf": "eza",
      "pacman": "eza"
    },
    "kurulum": {
      "apt": "eza",
      "cargo": "eza",
      "dnf": "eza",
      "pacman": "eza"
    },
    "surum": "0.23.5"
  },
  {
    "aciklama": "Dosya bulur, find komutunun daha kolay hali",
    "dagitimlar": [
      "debian",
      "ubuntu",
      "fedora",
      "arch"
    ],
    "dil": "Rust",
    "etiketler": [
      "arama",
      "dosya"
    ],
    "id": "fd",
    "kategori": "gelistirici-araclari",
    "komutlar": {
      "apt": "fdfind",
      "cargo": "fd",
      "dnf": "fd",
      "pacman": "fd"
    },
    "kurulum": {
      "apt": "fd-find",
      "cargo": "fd-find",
      "dnf": "fd-find",
      "pacman": "fd"
    },
    "surum": "10.5.2"
  },
  {
    "aciklama": "Mozilla'nın özgür web tarayıcısı",
    "dagitimlar": [
      "debian",
      "ubuntu",
      "fedora",
      "arch"
    ],
    "dil": "JavaScript",
    "etiketler": [
      "web",
      "tarayıcı"
    ],
    "id": "firefox",
    "kategori": "uygulamalar",
    "komutlar": null,
    "kurulum": {
      "flatpak": "org.mozilla.firefox"
    },
    "surum": null
  },
  {
    "aciklama": "Flatpak uygulamalarının izinlerini gösterir ve değiştirir",
    "dagitimlar": [
      "debian",
      "ubuntu",
      "fedora",
      "arch"
    ],
    "dil": "JavaScript",
    "etiketler": [
      "flatpak",
      "izin"
    ],
    "id": "flatseal",
    "kategori": "uygulamalar",
    "komutlar": null,
    "kurulum": {
      "flatpak": "com.github.tchx84.Flatseal"
    },
    "surum": null
  },
  {
    "aciklama": "Node.js sürümlerini hızla değiştirir",
    "dagitimlar": [
      "debian",
      "ubuntu",
      "fedora",
      "arch"
    ],
    "dil": "Rust",
    "etiketler": [
      "node",
      "sürüm"
    ],
    "id": "fnm",
    "kategori": "gelistirici-araclari",
    "komutlar": {
      "cargo": "fnm",
      "pacman": "fnm"
    },
    "kurulum": {
      "cargo": "fnm",
      "pacman": "fnm"
    },
    "surum": "1.39.0"
  },
  {
    "aciklama": "BIOS ve aygıt yazılımlarını üreticinin imzalı dosyalarıyla günceller",
    "dagitimlar": [
      "debian",
      "ubuntu",
      "fedora",
      "arch"
    ],
    "dil": "C",
    "etiketler": [
      "donanım yazılımı",
      "bios"
    ],
    "id": "fwupd",
    "kategori": "suruculer",
    "komutlar": {
      "apt": "fwupdmgr",
      "dnf": "fwupdmgr",
      "pacman": "fwupdmgr"
    },
    "kurulum": {
      "apt": "fwupd",
      "dnf": "fwupd",
      "pacman": "fwupd"
    },
    "surum": null
  },
  {
    "aciklama": "Her listede yazarken bulanık arama yapar",
    "dagitimlar": [
      "debian",
      "ubuntu",
      "fedora",
      "arch"
    ],
    "dil": "Go",
    "etiketler": [
      "arama",
      "kabuk"
    ],
    "id": "fzf",
    "kategori": "gelistirici-araclari",
    "komutlar": {
      "apt": "fzf",
      "dnf": "fzf",
      "pacman": "fzf"
    },
    "kurulum": {
      "apt": "fzf",
      "dnf": "fzf",
      "pacman": "fzf"
    },
    "surum": null
  },
  {
    "aciklama": "Gemini modellerini terminale getiren ajan",
    "dagitimlar": [
      "debian",
      "ubuntu",
      "fedora",
      "arch"
    ],
    "dil": "TypeScript",
    "etiketler": [
      "kod",
      "ajan"
    ],
    "id": "gemini-cli",
    "kategori": "yapay-zeka-araclari",
    "komutlar": {
      "npm": "gemini",
      "pacman": "gemini"
    },
    "kurulum": {
      "npm": "@google/gemini-cli",
      "pacman": "gemini-cli"
    },
    "surum": "0.74.1"
  },
  {
    "aciklama": "GitHub işlerini terminalden yürütür",
    "dagitimlar": [
      "debian",
      "ubuntu",
      "fedora",
      "arch"
    ],
    "dil": "Go",
    "etiketler": [
      "git",
      "github"
    ],
    "id": "gh",
    "kategori": "gelistirici-araclari",
    "komutlar": {
      "apt": "gh",
      "dnf": "gh",
      "pacman": "gh"
    },
    "kurulum": {
      "apt": "gh",
      "dnf": "gh",
      "pacman": "github-cli"
    },
    "surum": null
  },
  {
    "aciklama": "Fotoğraf ve görsel düzenler",
    "dagitimlar": [
      "debian",
      "ubuntu",
      "fedora",
      "arch"
    ],
    "dil": "C",
    "etiketler": [
      "görsel",
      "fotoğraf"
    ],
    "id": "gimp",
    "kategori": "uygulamalar",
    "komutlar": null,
    "kurulum": {
      "flatpak": "org.gimp.GIMP"
    },
    "surum": null
  },
  {
    "aciklama": "Dosyaların sürümlerini tutar, ekip çalışmasının temeli",
    "dagitimlar": [
      "debian",
      "ubuntu",
      "fedora",
      "arch"
    ],
    "dil": "C",
    "etiketler": [
      "git",
      "sürüm"
    ],
    "id": "git",
    "kategori": "gelistirici-araclari",
    "komutlar": {
      "apt": "git",
      "dnf": "git",
      "pacman": "git"
    },
    "kurulum": {
      "apt": "git",
      "dnf": "git",
      "pacman": "git"
    },
    "surum": null
  },
  {
    "aciklama": "Terminalde hızlı git arayüzü",
    "dagitimlar": [
      "debian",
      "ubuntu",
      "fedora",
      "arch"
    ],
    "dil": "Rust",
    "etiketler": [
      "git",
      "arayüz"
    ],
    "id": "gitui",
    "kategori": "gelistirici-araclari",
    "komutlar": {
      "cargo": "gitui",
      "dnf": "gitui",
      "pacman": "gitui"
    },
    "kurulum": {
      "cargo": "gitui",
      "dnf": "gitui",
      "pacman": "gitui"
    },
    "surum": "0.28.1"
  },
  {
    "aciklama": "Dosyaları renkli onaltılık biçimde gösterir",
    "dagitimlar": [
      "debian",
      "ubuntu",
      "fedora",
      "arch"
    ],
    "dil": "Rust",
    "etiketler": [
      "dosya",
      "ikili"
    ],
    "id": "hexyl",
    "kategori": "gelistirici-araclari",
    "komutlar": {
      "apt": "hexyl",
      "cargo": "hexyl",
      "dnf": "hexyl",
      "pacman": "hexyl"
    },
    "kurulum": {
      "apt": "hexyl",
      "cargo": "hexyl",
      "dnf": "hexyl",
      "pacman": "hexyl"
    },
    "surum": "0.17.0"
  },
  {
    "aciklama": "API denemek için okunaklı HTTP istemcisi",
    "dagitimlar": [
      "debian",
      "ubuntu",
      "fedora",
      "arch"
    ],
    "dil": "Python",
    "etiketler": [
      "web",
      "api"
    ],
    "id": "httpie",
    "kategori": "gelistirici-araclari",
    "komutlar": {
      "apt": "http",
      "dnf": "http",
      "pacman": "http"
    },
    "kurulum": {
      "apt": "httpie",
      "dnf": "httpie",
      "pacman": "httpie"
    },
    "surum": null
  },
  {
    "aciklama": "Markdown dosyalarından hızlı statik site üretir",
    "dagitimlar": [
      "debian",
      "ubuntu",
      "fedora",
      "arch"
    ],
    "dil": "Go",
    "etiketler": [
      "web",
      "site"
    ],
    "id": "hugo",
    "kategori": "gelistirici-araclari",
    "komutlar": {
      "apt": "hugo",
      "dnf": "hugo",
      "pacman": "hugo"
    },
    "kurulum": {
      "apt": "hugo",
      "dnf": "hugo",
      "pacman": "hugo"
    },
    "surum": null
  },
  {
    "aciklama": "Komutların çalışma süresini ölçer ve karşılaştırır",
    "dagitimlar": [
      "debian",
      "ubuntu",
      "fedora",
      "arch"
    ],
    "dil": "Rust",
    "etiketler": [
      "ölçüm",
      "cli"
    ],
    "id": "hyperfine",
    "kategori": "gelistirici-araclari",
    "komutlar": {
      "apt": "hyperfine",
      "cargo": "hyperfine",
      "dnf": "hyperfine",
      "pacman": "hyperfine"
    },
    "kurulum": {
      "apt": "hyperfine",
      "cargo": "hyperfine",
      "dnf": "hyperfine",
      "pacman": "hyperfine"
    },
    "surum": "2.0.0"
  },
  {
    "aciklama": "Vektörel çizim yapar, SVG düzenler",
    "dagitimlar": [
      "debian",
      "ubuntu",
      "fedora",
      "arch"
    ],
    "dil": "C++",
    "etiketler": [
      "görsel",
      "vektör"
    ],
    "id": "inkscape",
    "kategori": "uygulamalar",
    "komutlar": null,
    "kurulum": {
      "flatpak": "org.inkscape.Inkscape"
    },
    "surum": null
  },
  {
    "aciklama": "Intel işlemciler için güvenlik ve hata düzeltmeleri. Debian'da non-free-firmware deposu ister",
    "dagitimlar": [
      "debian",
      "ubuntu",
      "fedora",
      "arch"
    ],
    "dil": "Veri",
    "etiketler": [
      "işlemci",
      "intel"
    ],
    "id": "intel-microcode",
    "kategori": "suruculer",
    "komutlar": null,
    "kurulum": {
      "apt": "intel-microcode",
      "dnf": "microcode_ctl",
      "pacman": "intel-ucode"
    },
    "surum": null
  },
  {
    "aciklama": "Intel ekran kartlarında videoyu donanımla çözer",
    "dagitimlar": [
      "debian",
      "ubuntu",
      "fedora",
      "arch"
    ],
    "dil": "C",
    "etiketler": [
      "video",
      "intel"
    ],
    "id": "intel-video",
    "kategori": "suruculer",
    "komutlar": null,
    "kurulum": {
      "apt": "intel-media-va-driver",
      "dnf": "libva-intel-media-driver",
      "pacman": "intel-media-driver"
    },
    "surum": null
  },
  {
    "aciklama": "Modelleri çevrimdışı çalıştıran sohbet uygulaması",
    "dagitimlar": [
      "debian",
      "ubuntu",
      "fedora",
      "arch"
    ],
    "dil": "Rust",
    "etiketler": [
      "yerel",
      "sohbet"
    ],
    "id": "jan",
    "kategori": "yapay-zeka-araclari",
    "komutlar": null,
    "kurulum": {
      "flatpak": "ai.jan.Jan"
    },
    "surum": null
  },
  {
    "aciklama": "JSON verisini süzer ve dönüştürür",
    "dagitimlar": [
      "debian",
      "ubuntu",
      "fedora",
      "arch"
    ],
    "dil": "C",
    "etiketler": [
      "json",
      "cli"
    ],
    "id": "jq",
    "kategori": "gelistirici-araclari",
    "komutlar": {
      "apt": "jq",
      "dnf": "jq",
      "pacman": "jq"
    },
    "kurulum": {
      "apt": "jq",
      "dnf": "jq",
      "pacman": "jq"
    },
    "surum": null
  },
  {
    "aciklama": "Projeye özel komutları tek dosyada toplar ve çalıştırır",
    "dagitimlar": [
      "debian",
      "ubuntu",
      "fedora",
      "arch"
    ],
    "dil": "Rust",
    "etiketler": [
      "otomasyon",
      "proje"
    ],
    "id": "just",
    "kategori": "gelistirici-araclari",
    "komutlar": {
      "apt": "just",
      "cargo": "just",
      "dnf": "just",
      "pacman": "just"
    },
    "kurulum": {
      "apt": "just",
      "cargo": "just",
      "dnf": "just",
      "pacman": "just"
    },
    "surum": "1.60.0"
  },
  {
    "aciklama": "Video kurgular",
    "dagitimlar": [
      "debian",
      "ubuntu",
      "fedora",
      "arch"
    ],
    "dil": "C++",
    "etiketler": [
      "video",
      "kurgu"
    ],
    "id": "kdenlive",
    "kategori": "uygulamalar",
    "komutlar": null,
    "kurulum": {
      "flatpak": "org.kde.kdenlive"
    },
    "surum": null
  },
  {
    "aciklama": "Parolaları şifreli yerel dosyada saklar",
    "dagitimlar": [
      "debian",
      "ubuntu",
      "fedora",
      "arch"
    ],
    "dil": "C++",
    "etiketler": [
      "parola",
      "güvenlik"
    ],
    "id": "keepassxc",
    "kategori": "uygulamalar",
    "komutlar": null,
    "kurulum": {
      "flatpak": "org.keepassxc.KeePassXC"
    },
    "surum": null
  },
  {
    "aciklama": "KeePassXC parolalarını tarayıcıda doldurur",
    "dagitimlar": [
      "debian",
      "ubuntu"
    ],
    "dil": "JavaScript",
    "etiketler": [
      "tarayıcı",
      "parola"
    ],
    "id": "keepassxc-browser",
    "kategori": "eklentiler",
    "komutlar": null,
    "kurulum": {
      "apt": "webext-keepassxc-browser"
    },
    "surum": null
  },
  {
    "aciklama": "Dijital resim ve çizim için",
    "dagitimlar": [
      "debian",
      "ubuntu",
      "fedora",
      "arch"
    ],
    "dil": "C++",
    "etiketler": [
      "görsel",
      "çizim"
    ],
    "id": "krita",
    "kategori": "uygulamalar",
    "komutlar": null,
    "kurulum": {
      "flatpak": "org.kde.krita"
    },
    "surum": null
  },
  {
    "aciklama": "Terminalde tuşlarla kullanılan git arayüzü",
    "dagitimlar": [
      "debian",
      "ubuntu",
      "fedora",
      "arch"
    ],
    "dil": "Go",
    "etiketler": [
      "git",
      "arayüz"
    ],
    "id": "lazygit",
    "kategori": "gelistirici-araclari",
    "komutlar": {
      "apt": "lazygit",
      "dnf": "lazygit",
      "pacman": "lazygit"
    },
    "kurulum": {
      "apt": "lazygit",
      "dnf": "lazygit",
      "pacman": "lazygit"
    },
    "surum": null
  },
  {
    "aciklama": "Yazı, tablo ve sunu için ofis paketi",
    "dagitimlar": [
      "debian",
      "ubuntu",
      "fedora",
      "arch"
    ],
    "dil": "C++",
    "etiketler": [
      "ofis",
      "belge"
    ],
    "id": "libreoffice",
    "kategori": "uygulamalar",
    "komutlar": null,
    "kurulum": {
      "flatpak": "org.libreoffice.LibreOffice"
    },
    "surum": null
  },
  {
    "aciklama": "GGUF biçimindeki modelleri yerelde çalıştırır",
    "dagitimlar": [
      "ubuntu",
      "fedora",
      "arch"
    ],
    "dil": "C++",
    "etiketler": [
      "yerel",
      "model"
    ],
    "id": "llama-cpp",
    "kategori": "yapay-zeka-araclari",
    "komutlar": {
      "apt": "llama-cli",
      "dnf": "llama-cli",
      "pacman": "llama-cli"
    },
    "kurulum": {
      "apt": "llama.cpp",
      "dnf": "llama-cpp",
      "pacman": "llama-cpp"
    },
    "surum": null
  },
  {
    "aciklama": "Dil modellerini komut satırından ve boru hattında kullanır",
    "dagitimlar": [
      "debian",
      "ubuntu",
      "fedora",
      "arch"
    ],
    "dil": "Python",
    "etiketler": [
      "cli",
      "model"
    ],
    "id": "llm",
    "kategori": "yapay-zeka-araclari",
    "komutlar": {
      "pipx": "llm"
    },
    "kurulum": {
      "pipx": "llm"
    },
    "surum": "0.38"
  },
  {
    "aciklama": "Emacs içinde eksiksiz git arayüzü",
    "dagitimlar": [
      "debian",
      "ubuntu",
      "fedora"
    ],
    "dil": "Emacs Lisp",
    "etiketler": [
      "emacs",
      "git"
    ],
    "id": "magit",
    "kategori": "eklentiler",
    "komutlar": null,
    "kurulum": {
      "apt": "elpa-magit",
      "dnf": "emacs-magit"
    },
    "surum": null
  },
  {
    "aciklama": "Chrome geliştirici araçlarını yapay zekaya açar",
    "dagitimlar": [
      "debian",
      "ubuntu",
      "fedora",
      "arch"
    ],
    "dil": "TypeScript",
    "etiketler": [
      "tarayıcı",
      "hata ayıklama"
    ],
    "id": "mcp-chrome-devtools",
    "kategori": "mcp-sunuculari",
    "komutlar": {
      "npm": "chrome-devtools-mcp"
    },
    "kurulum": {
      "npm": "chrome-devtools-mcp"
    },
    "surum": "1.17.0"
  },
  {
    "aciklama": "Kitaplıkların güncel belgelerini getirir",
    "dagitimlar": [
      "debian",
      "ubuntu",
      "fedora",
      "arch"
    ],
    "dil": "TypeScript",
    "etiketler": [
      "belge",
      "kod"
    ],
    "id": "mcp-context7",
    "kategori": "mcp-sunuculari",
    "komutlar": {
      "npm": "context7-mcp"
    },
    "kurulum": {
      "npm": "@upstash/context7-mcp"
    },
    "surum": "4.9.21"
  },
  {
    "aciklama": "Web sayfasını okuyup metne çevirir",
    "dagitimlar": [
      "debian",
      "ubuntu",
      "fedora",
      "arch"
    ],
    "dil": "Python",
    "etiketler": [
      "web",
      "resmi"
    ],
    "id": "mcp-fetch",
    "kategori": "mcp-sunuculari",
    "komutlar": {
      "pipx": "mcp-server-fetch"
    },
    "kurulum": {
      "pipx": "mcp-server-fetch"
    },
    "surum": "2026.12.25"
  },
  {
    "aciklama": "Yapay zekaya yalnızca seçtiğiniz klasörlerde dosya erişimi verir",
    "dagitimlar": [
      "debian",
      "ubuntu",
      "fedora",
      "arch"
    ],
    "dil": "TypeScript",
    "etiketler": [
      "dosya",
      "resmi"
    ],
    "id": "mcp-filesystem",
    "kategori": "mcp-sunuculari",
    "komutlar": {
      "npm": "mcp-server-filesystem"
    },
    "kurulum": {
      "npm": "@modelcontextprotocol/server-filesystem"
    },
    "surum": "2.6.0"
  },
  {
    "aciklama": "Git depolarını okur, arar ve işlem yapar",
    "dagitimlar": [
      "debian",
      "ubuntu",
      "fedora",
      "arch"
    ],
    "dil": "Python",
    "etiketler": [
      "git",
      "resmi"
    ],
    "id": "mcp-git",
    "kategori": "mcp-sunuculari",
    "komutlar": {
      "pipx": "mcp-server-git"
    },
    "kurulum": {
      "pipx": "mcp-server-git"
    },
    "surum": "2026.12.25"
  },
  {
    "aciklama": "MCP sunucularını tarayıcıda dener ve inceler",
    "dagitimlar": [
      "debian",
      "ubuntu",
      "fedora",
      "arch"
    ],
    "dil": "TypeScript",
    "etiketler": [
      "geliştirme",
      "resmi"
    ],
    "id": "mcp-inspector",
    "kategori": "mcp-sunuculari",
    "komutlar": {
      "npm": "mcp-inspector"
    },
    "kurulum": {
      "npm": "@modelcontextprotocol/inspector"
    },
    "surum": "2.21.0"
  },
  {
    "aciklama": "Konuşmalar arasında bilgiyi yerel bir grafikte tutar",
    "dagitimlar": [
      "debian",
      "ubuntu",
      "fedora",
      "arch"
    ],
    "dil": "TypeScript",
    "etiketler": [
      "bellek",
      "resmi"
    ],
    "id": "mcp-memory",
    "kategori": "mcp-sunuculari",
    "komutlar": {
      "npm": "mcp-server-memory"
    },
    "kurulum": {
      "npm": "@modelcontextprotocol/server-memory"
    },
    "surum": "2.2.4"
  },
  {
    "aciklama": "Notion sayfalarını okur ve düzenler, API anahtarı ister",
    "dagitimlar": [
      "debian",
      "ubuntu",
      "fedora",
      "arch"
    ],
    "dil": "TypeScript",
    "etiketler": [
      "not",
      "notion"
    ],
    "id": "mcp-notion",
    "kategori": "mcp-sunuculari",
    "komutlar": {
      "npm": "notion-mcp-server"
    },
    "kurulum": {
      "npm": "@notionhq/notion-mcp-server"
    },
    "surum": "2.7.0"
  },
  {
    "aciklama": "Yapay zekanın tarayıcı kullanmasını sağlar",
    "dagitimlar": [
      "debian",
      "ubuntu",
      "fedora",
      "arch"
    ],
    "dil": "TypeScript",
    "etiketler": [
      "tarayıcı",
      "test"
    ],
    "id": "mcp-playwright",
    "kategori": "mcp-sunuculari",
    "komutlar": {
      "npm": "playwright-mcp"
    },
    "kurulum": {
      "npm": "@playwright/mcp"
    },
    "surum": "0.0.88"
  },
  {
    "aciklama": "Sorunları adım adım çözmek için düşünme aracı",
    "dagitimlar": [
      "debian",
      "ubuntu",
      "fedora",
      "arch"
    ],
    "dil": "TypeScript",
    "etiketler": [
      "düşünme",
      "resmi"
    ],
    "id": "mcp-sequential-thinking",
    "kategori": "mcp-sunuculari",
    "komutlar": {
      "npm": "mcp-server-sequential-thinking"
    },
    "kurulum": {
      "npm": "@modelcontextprotocol/server-sequential-thinking"
    },
    "surum": "2.2.2"
  },
  {
    "aciklama": "Supabase projelerini yönetir, erişim anahtarı ister",
    "dagitimlar": [
      "debian",
      "ubuntu",
      "fedora",
      "arch"
    ],
    "dil": "TypeScript",
    "etiketler": [
      "veritabanı",
      "supabase"
    ],
    "id": "mcp-supabase",
    "kategori": "mcp-sunuculari",
    "komutlar": {
      "npm": "mcp-server-supabase"
    },
    "kurulum": {
      "npm": "@supabase/mcp-server-supabase"
    },
    "surum": "0.23.0"
  },
  {
    "aciklama": "Saat ve saat dilimi dönüşümü sağlar",
    "dagitimlar": [
      "debian",
      "ubuntu",
      "fedora",
      "arch"
    ],
    "dil": "Python",
    "etiketler": [
      "zaman",
      "resmi"
    ],
    "id": "mcp-time",
    "kategori": "mcp-sunuculari",
    "komutlar": {
      "pipx": "mcp-server-time"
    },
    "kurulum": {
      "pipx": "mcp-server-time"
    },
    "surum": "2026.12.25"
  },
  {
    "aciklama": "AMD ekran kartları için Vulkan sürücüsü",
    "dagitimlar": [
      "debian",
      "ubuntu",
      "fedora",
      "arch"
    ],
    "dil": "C",
    "etiketler": [
      "ekran kartı",
      "amd"
    ],
    "id": "mesa-amd",
    "kategori": "suruculer",
    "komutlar": null,
    "kurulum": {
      "apt": "mesa-vulkan-drivers",
      "dnf": "mesa-vulkan-drivers",
      "pacman": "vulkan-radeon"
    },
    "surum": null
  },
  {
    "aciklama": "Intel ekran kartları için Vulkan sürücüsü",
    "dagitimlar": [
      "debian",
      "ubuntu",
      "fedora",
      "arch"
    ],
    "dil": "C",
    "etiketler": [
      "ekran kartı",
      "intel"
    ],
    "id": "mesa-intel",
    "kategori": "suruculer",
    "komutlar": null,
    "kurulum": {
      "apt": "mesa-vulkan-drivers",
      "dnf": "mesa-vulkan-drivers",
      "pacman": "vulkan-intel"
    },
    "surum": null
  },
  {
    "aciklama": "Eklentilerle genişleyen, klavyeyle kullanılan metin editörü",
    "dagitimlar": [
      "debian",
      "ubuntu",
      "fedora",
      "arch"
    ],
    "dil": "Vim Script",
    "etiketler": [
      "editör",
      "terminal"
    ],
    "id": "neovim",
    "kategori": "gelistirici-araclari",
    "komutlar": {
      "apt": "nvim",
      "dnf": "nvim",
      "pacman": "nvim"
    },
    "kurulum": {
      "apt": "neovim",
      "dnf": "neovim",
      "pacman": "neovim"
    },
    "surum": null
  },
  {
    "aciklama": "GNOME için yapay zeka yardımcısı",
    "dagitimlar": [
      "debian",
      "ubuntu",
      "fedora",
      "arch"
    ],
    "dil": "Python",
    "etiketler": [
      "sohbet",
      "masaüstü"
    ],
    "id": "newelle",
    "kategori": "yapay-zeka-araclari",
    "komutlar": null,
    "kurulum": {
      "flatpak": "io.github.qwersyk.Newelle"
    },
    "surum": null
  },
  {
    "aciklama": "NVIDIA ekran kartı sürücüsü. Debian'da non-free deposu açık olmalı",
    "dagitimlar": [
      "debian",
      "arch"
    ],
    "dil": "C",
    "etiketler": [
      "ekran kartı",
      "nvidia"
    ],
    "id": "nvidia",
    "kategori": "suruculer",
    "komutlar": null,
    "kurulum": {
      "apt": "nvidia-driver",
      "pacman": "nvidia-open"
    },
    "surum": null
  },
  {
    "aciklama": "Node.js sürümlerini kabuktan yönetir",
    "dagitimlar": [
      "arch"
    ],
    "dil": "Shell",
    "etiketler": [
      "node",
      "sürüm"
    ],
    "id": "nvm",
    "kategori": "gelistirici-araclari",
    "komutlar": null,
    "kurulum": {
      "pacman": "nvm"
    },
    "surum": null
  },
  {
    "aciklama": "Ekranı kaydeder ve canlı yayın yapar",
    "dagitimlar": [
      "debian",
      "ubuntu",
      "fedora",
      "arch"
    ],
    "dil": "C",
    "etiketler": [
      "video",
      "yayın"
    ],
    "id": "obs-studio",
    "kategori": "uygulamalar",
    "komutlar": null,
    "kurulum": {
      "flatpak": "com.obsproject.Studio"
    },
    "surum": null
  },
  {
    "aciklama": "Dil modellerini kendi bilgisayarınızda çalıştırır",
    "dagitimlar": [
      "fedora",
      "arch"
    ],
    "dil": "Go",
    "etiketler": [
      "yerel",
      "model"
    ],
    "id": "ollama",
    "kategori": "yapay-zeka-araclari",
    "komutlar": {
      "dnf": "ollama",
      "pacman": "ollama"
    },
    "kurulum": {
      "dnf": "ollama",
      "pacman": "ollama"
    },
    "surum": null
  },
  {
    "aciklama": "Sağlayıcı seçebildiğiniz açık kaynak kodlama ajanı",
    "dagitimlar": [
      "debian",
      "ubuntu",
      "fedora",
      "arch"
    ],
    "dil": "Rust",
    "etiketler": [
      "kod",
      "ajan"
    ],
    "id": "opencode",
    "kategori": "yapay-zeka-araclari",
    "komutlar": {
      "npm": "opencode",
      "pacman": "opencode"
    },
    "kurulum": {
      "npm": "opencode-ai",
      "pacman": "opencode"
    },
    "surum": "1.19.6"
  },
  {
    "aciklama": "Python uygulamalarını ayrı ortamlarda kurar",
    "dagitimlar": [
      "debian",
      "ubuntu",
      "fedora",
      "arch"
    ],
    "dil": "Python",
    "etiketler": [
      "python",
      "paket"
    ],
    "id": "pipx",
    "kategori": "gelistirici-araclari",
    "komutlar": {
      "apt": "pipx",
      "dnf": "pipx",
      "pacman": "pipx"
    },
    "kurulum": {
      "apt": "pipx",
      "dnf": "pipx",
      "pacman": "python-pipx"
    },
    "surum": null
  },
  {
    "aciklama": "Kapsayıcıları root ve arka plan hizmeti olmadan çalıştırır",
    "dagitimlar": [
      "debian",
      "ubuntu",
      "fedora",
      "arch"
    ],
    "dil": "Go",
    "etiketler": [
      "kapsayıcı",
      "cli"
    ],
    "id": "podman",
    "kategori": "gelistirici-araclari",
    "komutlar": {
      "apt": "podman",
      "dnf": "podman",
      "pacman": "podman"
    },
    "kurulum": {
      "apt": "podman",
      "dnf": "podman",
      "pacman": "podman"
    },
    "surum": null
  },
  {
    "aciklama": "Python projesinin bağımlılıklarını yönetir",
    "dagitimlar": [
      "debian",
      "ubuntu",
      "fedora",
      "arch"
    ],
    "dil": "Python",
    "etiketler": [
      "python",
      "paket"
    ],
    "id": "poetry",
    "kategori": "gelistirici-araclari",
    "komutlar": {
      "apt": "poetry",
      "dnf": "poetry",
      "pacman": "poetry"
    },
    "kurulum": {
      "apt": "python3-poetry",
      "dnf": "poetry",
      "pacman": "python-poetry"
    },
    "surum": null
  },
  {
    "aciklama": "Sizi siteler arasında izleyenleri öğrenip engeller",
    "dagitimlar": [
      "debian",
      "ubuntu",
      "fedora"
    ],
    "dil": "JavaScript",
    "etiketler": [
      "firefox",
      "gizlilik"
    ],
    "id": "privacy-badger",
    "kategori": "eklentiler",
    "komutlar": null,
    "kurulum": {
      "apt": "webext-privacy-badger",
      "dnf": "mozilla-privacy-badger"
    },
    "surum": null
  },
  {
    "aciklama": "Çalışan süreçleri renkli ve aranabilir listeler",
    "dagitimlar": [
      "debian",
      "ubuntu",
      "fedora",
      "arch"
    ],
    "dil": "Rust",
    "etiketler": [
      "sistem",
      "süreç"
    ],
    "id": "procs",
    "kategori": "gelistirici-araclari",
    "komutlar": {
      "apt": "procs",
      "cargo": "procs",
      "pacman": "procs"
    },
    "kurulum": {
      "apt": "procs",
      "cargo": "procs",
      "pacman": "procs"
    },
    "surum": "0.14.12"
  },
  {
    "aciklama": "Birden çok Python sürümünü yan yana yönetir",
    "dagitimlar": [
      "debian",
      "ubuntu",
      "arch"
    ],
    "dil": "Shell",
    "etiketler": [
      "python",
      "sürüm"
    ],
    "id": "pyenv",
    "kategori": "gelistirici-araclari",
    "komutlar": {
      "apt": "pyenv",
      "pacman": "pyenv"
    },
    "kurulum": {
      "apt": "pyenv",
      "pacman": "pyenv"
    },
    "surum": null
  },
  {
    "aciklama": "Klasörlerde hızlı metin araması yapar, .gitignore kurallarına uyar",
    "dagitimlar": [
      "debian",
      "ubuntu",
      "fedora",
      "arch"
    ],
    "dil": "Rust",
    "etiketler": [
      "arama",
      "cli"
    ],
    "id": "ripgrep",
    "kategori": "gelistirici-araclari",
    "komutlar": {
      "apt": "rg",
      "cargo": "rg",
      "dnf": "rg",
      "pacman": "rg"
    },
    "kurulum": {
      "apt": "ripgrep",
      "cargo": "ripgrep",
      "dnf": "ripgrep",
      "pacman": "ripgrep"
    },
    "surum": "16.0.0"
  },
  {
    "aciklama": "Rust derleyicisini kurar ve sürümlerini yönetir",
    "dagitimlar": [
      "debian",
      "ubuntu",
      "fedora",
      "arch"
    ],
    "dil": "Rust",
    "etiketler": [
      "rust",
      "sürüm"
    ],
    "id": "rustup",
    "kategori": "gelistirici-araclari",
    "komutlar": {
      "apt": "rustup",
      "dnf": "rustup-init",
      "pacman": "rustup"
    },
    "kurulum": {
      "apt": "rustup",
      "dnf": "rustup",
      "pacman": "rustup"
    },
    "surum": null
  },
  {
    "aciklama": "Metinde bul ve değiştir, sed komutunun sade hali",
    "dagitimlar": [
      "debian",
      "ubuntu",
      "fedora",
      "arch"
    ],
    "dil": "Rust",
    "etiketler": [
      "metin",
      "cli"
    ],
    "id": "sd",
    "kategori": "gelistirici-araclari",
    "komutlar": {
      "apt": "sd",
      "cargo": "sd",
      "pacman": "sd"
    },
    "kurulum": {
      "apt": "sd",
      "cargo": "sd",
      "pacman": "sd"
    },
    "surum": "1.0.0"
  },
  {
    "aciklama": "Kabuk betiklerindeki hataları bulur",
    "dagitimlar": [
      "debian",
      "ubuntu",
      "fedora",
      "arch"
    ],
    "dil": "Haskell",
    "etiketler": [
      "kabuk",
      "denetim"
    ],
    "id": "shellcheck",
    "kategori": "gelistirici-araclari",
    "komutlar": {
      "apt": "shellcheck",
      "dnf": "shellcheck",
      "pacman": "shellcheck"
    },
    "kurulum": {
      "apt": "shellcheck",
      "dnf": "ShellCheck",
      "pacman": "shellcheck"
    },
    "surum": null
  },
  {
    "aciklama": "Kabuk betiklerini düzenli biçime sokar",
    "dagitimlar": [
      "debian",
      "ubuntu",
      "fedora",
      "arch"
    ],
    "dil": "Go",
    "etiketler": [
      "kabuk",
      "biçimlendirme"
    ],
    "id": "shfmt",
    "kategori": "gelistirici-araclari",
    "komutlar": {
      "apt": "shfmt",
      "dnf": "shfmt",
      "pacman": "shfmt"
    },
    "kurulum": {
      "apt": "shfmt",
      "dnf": "shfmt",
      "pacman": "shfmt"
    },
    "surum": null
  },
  {
    "aciklama": "Uçtan uca şifreli mesajlaşma",
    "dagitimlar": [
      "debian",
      "ubuntu",
      "fedora",
      "arch"
    ],
    "dil": "TypeScript",
    "etiketler": [
      "mesaj",
      "gizlilik"
    ],
    "id": "signal",
    "kategori": "uygulamalar",
    "komutlar": null,
    "kurulum": {
      "flatpak": "org.signal.Signal"
    },
    "surum": null
  },
  {
    "aciklama": "Her kabukta çalışan, bilgi veren komut satırı istemi",
    "dagitimlar": [
      "debian",
      "ubuntu",
      "fedora",
      "arch"
    ],
    "dil": "Rust",
    "etiketler": [
      "kabuk",
      "görünüm"
    ],
    "id": "starship",
    "kategori": "gelistirici-araclari",
    "komutlar": {
      "apt": "starship",
      "cargo": "starship",
      "pacman": "starship"
    },
    "kurulum": {
      "apt": "starship",
      "cargo": "starship",
      "pacman": "starship"
    },
    "surum": "1.28.1"
  },
  {
    "aciklama": "Telegram masaüstü istemcisi",
    "dagitimlar": [
      "debian",
      "ubuntu",
      "fedora",
      "arch"
    ],
    "dil": "C++",
    "etiketler": [
      "mesaj",
      "sohbet"
    ],
    "id": "telegram",
    "kategori": "uygulamalar",
    "komutlar": null,
    "kurulum": {
      "flatpak": "org.telegram.desktop"
    },
    "surum": null
  },
  {
    "aciklama": "Tek terminalde birden çok oturum ve bölme açar",
    "dagitimlar": [
      "debian",
      "ubuntu",
      "fedora",
      "arch"
    ],
    "dil": "C",
    "etiketler": [
      "terminal",
      "oturum"
    ],
    "id": "tmux",
    "kategori": "gelistirici-araclari",
    "komutlar": {
      "apt": "tmux",
      "dnf": "tmux",
      "pacman": "tmux"
    },
    "kurulum": {
      "apt": "tmux",
      "dnf": "tmux",
      "pacman": "tmux"
    },
    "surum": null
  },
  {
    "aciklama": "Projedeki kod satırlarını dile göre sayar",
    "dagitimlar": [
      "debian",
      "ubuntu",
      "fedora",
      "arch"
    ],
    "dil": "Rust",
    "etiketler": [
      "kod",
      "istatistik"
    ],
    "id": "tokei",
    "kategori": "gelistirici-araclari",
    "komutlar": {
      "apt": "tokei",
      "cargo": "tokei",
      "dnf": "tokei",
      "pacman": "tokei"
    },
    "kurulum": {
      "apt": "tokei",
      "cargo": "tokei",
      "dnf": "tokei",
      "pacman": "tokei"
    },
    "surum": "15.0.0"
  },
  {
    "aciklama": "Firefox'ta reklam ve izleyicileri engeller",
    "dagitimlar": [
      "debian",
      "ubuntu",
      "fedora",
      "arch"
    ],
    "dil": "JavaScript",
    "etiketler": [
      "firefox",
      "reklam"
    ],
    "id": "ublock-origin",
    "kategori": "eklentiler",
    "komutlar": null,
    "kurulum": {
      "apt": "webext-ublock-origin-firefox",
      "dnf": "mozilla-ublock-origin",
      "pacman": "firefox-ublock-origin"
    },
    "surum": null
  },
  {
    "aciklama": "Ubuntu'nun sürücü seçicisi. Kurunca: sudo ubuntu-drivers install",
    "dagitimlar": [
      "ubuntu"
    ],
    "dil": "Python",
    "etiketler": [
      "ekran kartı",
      "nvidia"
    ],
    "id": "ubuntu-drivers",
    "kategori": "suruculer",
    "komutlar": {
      "apt": "ubuntu-drivers"
    },
    "kurulum": {
      "apt": "ubuntu-drivers-common"
    },
    "surum": null
  },
  {
    "aciklama": "Python sürümlerini, ortamlarını ve paketlerini hızla yönetir",
    "dagitimlar": [
      "debian",
      "ubuntu",
      "fedora",
      "arch"
    ],
    "dil": "Rust",
    "etiketler": [
      "python",
      "paket"
    ],
    "id": "uv",
    "kategori": "gelistirici-araclari",
    "komutlar": {
      "dnf": "uv",
      "pacman": "uv",
      "pipx": "uv"
    },
    "kurulum": {
      "dnf": "uv",
      "pacman": "uv",
      "pipx": "uv"
    },
    "surum": "0.14.0"
  },
  {
    "aciklama": "Vim'e bilgi veren bir durum çubuğu ekler",
    "dagitimlar": [
      "debian",
      "ubuntu"
    ],
    "dil": "Vim Script",
    "etiketler": [
      "vim",
      "görünüm"
    ],
    "id": "vim-airline",
    "kategori": "eklentiler",
    "komutlar": null,
    "kurulum": {
      "apt": "vim-airline"
    },
    "surum": null
  },
  {
    "aciklama": "Yazarken kod hatalarını Vim'de gösterir",
    "dagitimlar": [
      "debian",
      "ubuntu",
      "fedora",
      "arch"
    ],
    "dil": "Vim Script",
    "etiketler": [
      "vim",
      "denetim"
    ],
    "id": "vim-ale",
    "kategori": "eklentiler",
    "komutlar": null,
    "kurulum": {
      "apt": "vim-ale",
      "dnf": "vim-ale",
      "pacman": "vim-ale"
    },
    "surum": null
  },
  {
    "aciklama": "Git komutlarını Vim içinden çalıştırır",
    "dagitimlar": [
      "debian",
      "ubuntu",
      "fedora"
    ],
    "dil": "Vim Script",
    "etiketler": [
      "vim",
      "git"
    ],
    "id": "vim-fugitive",
    "kategori": "eklentiler",
    "komutlar": null,
    "kurulum": {
      "apt": "vim-fugitive",
      "dnf": "vim-fugitive"
    },
    "surum": null
  },
  {
    "aciklama": "Değişen satırları Vim'in kenarında işaretler",
    "dagitimlar": [
      "debian",
      "ubuntu",
      "fedora"
    ],
    "dil": "Vim Script",
    "etiketler": [
      "vim",
      "git"
    ],
    "id": "vim-gitgutter",
    "kategori": "eklentiler",
    "komutlar": null,
    "kurulum": {
      "apt": "vim-gitgutter",
      "dnf": "vim-gitgutter"
    },
    "surum": null
  },
  {
    "aciklama": "Neredeyse her video ve ses dosyasını açar",
    "dagitimlar": [
      "debian",
      "ubuntu",
      "fedora",
      "arch"
    ],
    "dil": "C",
    "etiketler": [
      "video",
      "müzik"
    ],
    "id": "vlc",
    "kategori": "uygulamalar",
    "komutlar": null,
    "kurulum": {
      "flatpak": "org.videolan.VLC"
    },
    "surum": null
  },
  {
    "aciklama": "VS Code'un telemetrisiz derlemesi",
    "dagitimlar": [
      "debian",
      "ubuntu",
      "fedora",
      "arch"
    ],
    "dil": "Shell",
    "etiketler": [
      "editör",
      "kod"
    ],
    "id": "vscodium",
    "kategori": "uygulamalar",
    "komutlar": null,
    "kurulum": {
      "flatpak": "com.vscodium.codium"
    },
    "surum": null
  },
  {
    "aciklama": "Konuşmayı yerelde yazıya döker",
    "dagitimlar": [
      "arch"
    ],
    "dil": "C++",
    "etiketler": [
      "yerel",
      "ses"
    ],
    "id": "whisper-cpp",
    "kategori": "yapay-zeka-araclari",
    "komutlar": {
      "pacman": "whisper-cli"
    },
    "kurulum": {
      "pacman": "whisper-cpp"
    },
    "surum": null
  },
  {
    "aciklama": "Hızlı ve ortak çalışmaya uygun kod editörü",
    "dagitimlar": [
      "debian",
      "ubuntu",
      "fedora",
      "arch"
    ],
    "dil": "Rust",
    "etiketler": [
      "editör",
      "kod"
    ],
    "id": "zed",
    "kategori": "uygulamalar",
    "komutlar": null,
    "kurulum": {
      "flatpak": "dev.zed.Zed"
    },
    "surum": null
  },
  {
    "aciklama": "Sık girilen klasörleri öğrenir, kısa adla oraya geçer",
    "dagitimlar": [
      "debian",
      "ubuntu",
      "fedora",
      "arch"
    ],
    "dil": "Rust",
    "etiketler": [
      "kabuk",
      "gezinme"
    ],
    "id": "zoxide",
    "kategori": "gelistirici-araclari",
    "komutlar": {
      "apt": "zoxide",
      "cargo": "zoxide",
      "dnf": "zoxide",
      "pacman": "zoxide"
    },
    "kurulum": {
      "apt": "zoxide",
      "cargo": "zoxide",
      "dnf": "zoxide",
      "pacman": "zoxide"
    },
    "surum": "0.11.0"
  }
]
;

# FoxCenter

Linux için bir araç mağazası: hem pencere hem terminal programı. Araçları yazıldıkları dile göre süzer, komutu önce gösterir, onayınızla kurar ve kurduğunu geri alır.

Site: <https://can-5.github.io/foxcenter/>

![FoxCenter penceresi, bir kurulum planını gösteriyor](docs/pencere-kucuk.webp)

## Kurulum

[Sürümler sayfasından](https://github.com/Can-5/foxcenter/releases) indirin (x86_64):

| Sistem | Pencere | Yalnızca terminal |
| --- | --- | --- |
| Debian 13, Ubuntu 24.04 ve sonrası | `sudo apt install ./foxcenter-gui_0.3.0_amd64.deb` | `sudo apt install ./foxcenter_0.3.0_amd64.deb` (Debian 12'de de çalışır) |
| Fedora | `sudo dnf install ./foxcenter-gui-0.3.0-1.x86_64.rpm` | `sudo dnf install ./foxcenter-0.3.0-1.x86_64.rpm` |
| Arch Linux | `sudo pacman -U ./foxcenter-gui-0.3.0-1-x86_64.pkg.tar.zst` | `sudo pacman -U ./foxcenter-0.3.0-1-x86_64.pkg.tar.zst` |
| Flatpak | `flatpak install --user ./foxcenter-gui-0.3.0-x86_64.flatpak` | |

Pencere paketi tek başına yeter; terminal programını da isterseniz ikisi birlikte kurulabilir.

Paketlerin kendisi imzalı değildir; `SHA256SUMS` listesi imzalıdır:

```sh
minisign -Vm SHA256SUMS -P RWSFe1GTbJEtxm4RMyW6qE1/NamUZr/C1gd+5JeuDAJr5Ci9zCTUro63 && sha256sum -c --ignore-missing SHA256SUMS
```

Terminal programını kaynaktan derlemek için `cargo build --release`, pencere için GTK 4.14 ve libadwaita 1.5 geliştirme paketleriyle `cargo build --release -p foxcenter-gui`.

## Komutlar

```sh
foxcenter                              # menü
foxcenter mağaza                       # tüm liste ("magaza" da olur)
foxcenter mağaza --dil rust,go         # birincil dile göre
foxcenter mağaza arama --kategori mcp-sunuculari
foxcenter kur ripgrep                  # planı gösterir, sorar, kurar
foxcenter kur ripgrep --kaynak cargo   # yöntemi siz seçin
foxcenter geri-al ripgrep              # kaldırır
foxcenter geri-al                      # FoxCenter'ın yaptıkları
foxcenter modul gizlilik               # gelistirici, suruculer, uygulamalar
foxcenter modul dotfiles --depo https://github.com/siz/dotfiles
foxcenter katalog güncelle             # imzalı yeni listeyi indirir
foxcenter-gui                          # pencere
```

Süzgeç GitHub'daki **birincil dile** bakar. "Rust" seçmek "içinde Rust da var" demek değildir.

Yöntem belirtmezseniz ilk uygun olan seçilir: önce dağıtımınızın deposu (apt, dnf, pacman), sonra flatpak, cargo, npm, pipx.

## Dry-run

`--dry-run` her komutla çalışır ve hiçbir şeyi değiştirmez. `--dagitim debian|ubuntu|fedora|arch` eklerseniz başka bir dağıtımın planını görürsünüz:

```console
$ foxcenter kur fd --dry-run --dagitim ubuntu
Kurulum planı: fd
  Komut:   sudo apt-get install --yes --no-remove -- fd-find
  Kaynak:  Ubuntu paket deposu, imzayı apt denetler
  Etki:    Deneme başka bir dağıtım içindir; gerçek paket listesine bakılmadı.
  Yetki:   yönetici (sudo), ayrıca sorulur

Deneme (--dry-run): hiçbir şey değiştirilmedi.
```

Pencerede aynısı Tercihler'deki deneme modudur.

## Modüller

Modüller yalnızca önerir; seçtiğiniz her adım ayrı gösterilir, ayrı onaylanır ve geri alınabilir.

- **gizlilik**: güvenlik duvarı, Quad9 ile güvenli DNS, paket sayımını ve GNOME bildirimlerini kapatma
- **gelistirici**: temel araçlar
- **suruculer**: donanıma göre paket önerisi. Kendiliğinden sürücü kurmaz.
- **uygulamalar**: listeden seçerek toplu kurulum
- **dotfiles**: ayar dosyalarını bir git deposundan aktarır. Değişen dosyaların eskisi saklanır. Kabuk ayarları kod çalıştırabilir; yalnızca güvendiğiniz depoyu kullanın.

## Güvenlik

- İndirilen betik çalıştırılmaz, kabuk kullanılmaz. Yalnızca bilinen paket yöneticileri çağrılır.
- Her komut önce gösterilir. Yönetici yetkisi ayrıca sorulur. Root olarak kurulum yapılmaz; pencerede parolayı sistemin kendi penceresi (pkexec) sorar.
- `geri-al` yalnızca FoxCenter'ın yaptığına dokunur. Kayıt: `~/.local/state/foxcenter/kurulumlar.json`
- cargo, npm ve pipx sürümleri sabittir. Ancak bu paketler kurulurken kendi kodlarını sizin yetkinizle çalıştırabilir. Plan bunu yazar.
- İndirilen katalog minisign ile imzalıdır. İmza tutmazsa veya liste eskiyse kullanılmaz.
- Telemetri yoktur. Ağa yalnızca onayladığınız kurulum, dotfiles deposu veya katalog güncellemesi çıkar.
- Flatpak sürümü sisteminizin paket yöneticisini çağırabilmek için kutunun dışına çıkma izni ister. Yani kutu, FoxCenter'a karşı koruma sağlamaz.

`NO_COLOR` ayarlıysa çıktı renksizdir. Çıkış kodları: 0 tamam, 1 hata, 2 yanlış kullanım, 3 onay verilmedi.

## Geliştirme

Katalog katkısı: `CONTRIBUTING.md`. Yapı ve kararlar: `ARCHITECTURE.md`. Testler: `cargo test` ve pencere için `tools/gui.sh test`. Paketler: `tools/package.sh`. Kapsayıcılarda gerçek kurulum testleri: `tools/container-test.sh` ve `tools/system-test.sh`.

## Lisans

GPL-3.0-or-later. `docs/yazi/` içindeki yazı tipleri SIL Open Font License 1.1 ile gelir.

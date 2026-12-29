# FoxCenter

Linux için bir araç mağazası. Geliştirici araçlarını yazıldıkları dile göre süzer, komutu önce gösterir, onayınızla apt veya cargo ile kurar ve kurduğunu geri alır.

Site: <https://can-5.github.io/foxcenter/>

## Kurulum

[Sürümler sayfasından](https://github.com/Can-5/foxcenter/releases) paketi indirin (x86_64):

```sh
sudo apt install ./foxcenter_0.1.0_amd64.deb        # Debian, Ubuntu
sudo dnf install ./foxcenter-0.1.0-1.x86_64.rpm     # Fedora
```

Fedora'da bu sürüm yalnızca cargo ile kurulan Rust araçlarını kurabilir; dnf desteği yoktur. Paketler imzalı değildir, `SHA256SUMS` ile karşılaştırabilirsiniz. Fedora'da `rpm -i` imzasız paketi reddeder; `dnf install` kullanın.

Kaynaktan: `cargo build --release`, program `target/release/foxcenter` olur.

## Komutlar

```sh
foxcenter                              # menü
foxcenter mağaza                       # tüm liste ("magaza" da olur)
foxcenter mağaza --dil rust,go         # birincil dile göre
foxcenter kur ripgrep                  # planı gösterir, sorar, kurar
foxcenter kur ripgrep --kaynak cargo   # yöntemi siz seçin
foxcenter geri-al ripgrep              # kaldırır
foxcenter geri-al                      # FoxCenter'ın kurdukları
foxcenter doğrula catalog              # katalog dosyalarını denetler
```

Süzgeç GitHub'daki **birincil dile** bakar. "Rust" seçmek "içinde Rust da var" demek değildir.

Yöntem belirtmezseniz sistemdeki ilk uygun yöntem seçilir: önce apt, paket dağıtımınızda yoksa cargo.

## Dry-run

`--dry-run` her komutla çalışır ve hiçbir şeyi değiştirmez. `--dagitim debian` veya `--dagitim ubuntu` eklerseniz başka bir sistemde de deneyebilirsiniz:

```console
$ foxcenter kur fd --dry-run --dagitim ubuntu
Kurulum planı: fd
  Komut:   sudo apt-get install --yes --no-remove -- fd-find
  Kaynak:  Ubuntu paket deposu, imzayı apt denetler
  Etki:    Deneme başka bir dağıtım içindir; gerçek paket listesine bakılmadı.
  Yetki:   yönetici (sudo), ayrıca sorulur

Deneme (--dry-run): hiçbir şey değiştirilmedi.
```

## Güvenlik

- İndirilen betik çalıştırılmaz, kabuk kullanılmaz. Yalnızca apt ve cargo çağrılır.
- Her komut önce gösterilir. sudo için ayrıca sorulur. Root olarak kurulum yapılmaz.
- `geri-al` yalnızca FoxCenter'ın kurduğuna dokunur. Kayıt: `~/.local/state/foxcenter/kurulumlar.json`
- cargo sürümleri sabittir. Ancak cargo paketi bilgisayarınızda derler; paketin derleme kodu sizin yetkinizle çalışır. Plan bunu yazar.
- Telemetri yoktur. Ağa yalnızca onayladığınız kurulum çıkar.

`NO_COLOR` ayarlıysa çıktı renksizdir. Çıkış kodları: 0 tamam, 1 hata, 2 yanlış kullanım, 3 onay verilmedi.

## Kataloğa katkı

Her araç `catalog/` içinde bir JSON dosyasıdır; `catalog/ripgrep.json` örnektir. cargo paketi olan öğede `dogrulama.surum_sabit` zorunludur. Göndermeden önce `foxcenter doğrula catalog` ve `tools/site.sh` çalıştırın.

## Geliştirme

`ARCHITECTURE.md` yapıyı ve kararları anlatır. Testler: `cargo test`. Paketler: `tools/package.sh`. Kapsayıcılarda gerçek kurulum testi: `tools/container-test.sh`.

## Lisans

GPL-3.0-or-later. `docs/yazi/` içindeki yazı tipleri SIL Open Font License 1.1 ile gelir.

# Katkı

## Kataloğa öğe eklemek

Her öğe `catalog/<id>.json` dosyasıdır. `catalog/ripgrep.json` iyi bir örnektir.

1. Dosyayı kopyalayıp doldurun:
   - `kategori`: `gelistirici-araclari`, `yapay-zeka-araclari`, `mcp-sunuculari`, `uygulamalar`, `eklentiler`, `suruculer`
   - `dil`: GitHub'ın gösterdiği birincil dil. Yanıltıcıysa elle düzeltebilirsiniz; nedenini istekte yazın.
   - `kurulum`: `apt`, `dnf`, `pacman`, `flatpak`, `cargo`, `npm`, `pipx` için paket adı. Komut yazılmaz; komutu FoxCenter oluşturur.
   - `komutlar`: her yöntemde kurulan programın adı
   - `dogrulama.surum_sabit`: cargo, npm ve pipx için zorunlu
2. Denetleyin:
   ```sh
   cargo run -- doğrula catalog
   tools/check-sources.sh catalog/<id>.json     # depo, dil ve sabit sürüm
   cargo run -- kur <id> --dry-run --dagitim fedora
   tools/site.sh                                # sitedeki liste
   ```
3. Çekme isteği açın. CI aynı denetimleri yapar.

Kabul edilmeyenler: betik indirip çalıştıran kurulumlar, sabit sürümü olmayan cargo, npm veya pipx paketleri, kaynağı herkese açık olmayan veya lisansı belirsiz projeler.

Birleştirilen öğeler bir sonraki imzalı katalogla dağıtılır. Kataloğu yalnızca projenin sahibi imzalar.

## Kod

Önce `ARCHITECTURE.md` dosyasını okuyun. Kullanıcının gördüğü metin Türkçe, kod ve yorumlar İngilizcedir. Her özellik için test yazın; testler gerçek sistemi değiştirmemelidir.

# Apple Silicon geliştirme kaydı

Başlangıç commit'i `fe9d1cc5dc48a6c27f559feec20573d569028894`.
Yerel `macos-native-mcp` dalı `origin/main` dalını izler.

## Başlangıç gözlemleri

ARM64 upstream nightly arşivinin SHA-256 özeti yayımlanan sağlama
listesiyle eşleşti. Cihazda çalışan GUI ve daemon ikililerinin SHA-256
özetleri de arşivdeki karşılıklarıyla eşleşti. İki saniye arayla sekiz
örnekte GUI 68,8–72,0 MiB, daemon 27,7–31,1 MiB RSS gösterdi. Aynı
örneklerde toplam RSS 97,0–103,2 MiB idi. GUI CPU değeri %0–18,4,
daemon CPU değeri %0–1,4 aralığındaydı. Bunlar mevcut çalışan süreçlerden
pasif örneklerdi. Kullanım koşulları sabitlenmedi ve enerji ölçülmedi. Paketli nightly’nin üç boş profil açılışında
süreç başlatmadan daemon soketinin oluşmasına kadar 525, 1.042 ve 1.344 ms
ölçüldü. Bu süreler pencerenin ilk çizimini ölçmez.

Karşılaştırma için aynı hesap, veri kümesi ve pencere durumu altında
açılış, QR, ilk senkronizasyon, boşta çalışma, aktif ve yoğun sohbet,
fotoğraf/video, bireysel aramalar ve MCP açık/kapalı koşulları ölçülmeli.
Gerçek hesapla mesajlaşma ve arama testi kullanıcı onayı bekler.

## Daemon ve güvenlik

Daemon WhatsApp oturumuna ve hesap başına SQLite deposuna sahip. GPUI
penceresi ve CLI daemon'a bağlanıyor. Varsayılan macOS veritabanı
`~/Library/Application Support/oxidezap/whatsapp.db` yolunda. Adlandırılmış
hesaplar ayrı dizin kullanıyor. SQLite WAL ve SHM dosyaları da aynı konumda.
Unix soketi, daemon'ın sahibini
doğruladığı özel bir dizinde. Mevcut soket aynı kullanıcının gönderim,
arama ve okundu gibi komutlara erişmesine de izin veriyor. MCP için
daemon tarafında ayrı bir istek türü ve dar yetkili bir kabul yolu
gerekiyor. MCP'ye genel IPC isteği veya komut çalıştırma sağlamamak ve
MCP ile sohbet açıldığında GUI'nin otomatik okundu davranışını
engellemek güvenlik testlerine dahil edilmeli.

Resmi Rust SDK'sı `rmcp`, yerel stdio istemcisi için aday.
Taslak kimliği hem hesap hem sohbeti kapsamalı. Aynı hedefe ait
kaydedilmemiş metin varsa GUI açıkça çakışma göstermeli. Mesaj metni
güvenilmeyen veri olarak taşınmalı. Denetim kaydı araç adı, zaman ve
sonuçla sınırlı tutulmalı. Yerel dosya izinleri aynı kullanıcı olarak
çalışan kötü niyetli süreçlere karşı bir yalıtım sınırı sağlamaz.

Oturum ve geçmiş aynı SQLite dosyasında. Veritabanı şifrelemesi
uygulanırsa mevcut dosyayı yerinde değiştirmeden doğrulanmış bir kopya
üzerinde geçiş denenmeli. Anahtar için Keychain ve kilitli Keychain
durumunun ele alınması değerlendirilmeli. WebSocket/HTTP yolu, eklenti
izinleri, dosya ve log erişimleri ile güncelleme mekanizmasının incelemesi
tamamlanmadı. Resmi olmayan WhatsApp istemcileri
hesap kısıtlaması riski taşır. Upstream grup aramalarını desteklemiyor.

## Paketleme

Paketleme betiği GUI, daemon ve CLI ikililerini birlikte yerleştirir,
ARM64 mimarisini denetler, simgeyi ve kullanım izin açıklamalarını
ekler. Geçerli bir Developer ID varsa `OXIDEZAP_SIGN_IDENTITY` ile
seçilebilir. Bu makinede kod imzalama kimliği bulunamadı. Ad hoc paket
notarize edilmez. Dağıtım öncesinde Developer ID ile imzalanmış sürümde
kamera, mikrofon ve arka plan bileşenleri sınanmalı, ardından Apple
notarization uygulanmalı.

MCP için sohbet geçmişi izni Ayarlar bölümünden yönetilebilir. Daemon’un genel açma/kapama ayarı başlangıç yapılandırmasında kalır. Türkçe arayüz ve tam performans karşılaştırması açık işlerdir.

## Doğrulama

- Yamalanmış kilit dosyasıyla `oxidezap-wire` için 7 birim ve 10
  entegrasyon testi geçti. Dört performans testi varsayılan olarak
  atlandı. Aynı bileşende Clippy, `-D warnings` ile geçti.
- `cargo fmt --all -- --check`, plist ve Bash sözdizimi kontrolleri geçti.
- Upstream nightly'den paketlenen GUI, daemon ve CLI ARM64. Uygulama
  paketinin ad hoc imzası `codesign --verify --deep --strict` ile
  doğrulandı. Disk kalıbı `hdiutil verify` denetimini geçti.
- Yalıtılmış geçici ev ve soket dizininde paketli GUI daemon'ı başlattı.
  Paketli CLI aynı daemon'a bağlanıp `connecting` durumunu döndürdü.
  Hesap eşleştirmesi, mesaj gönderimi ve arama yapılmadı.

### Bağımlılık güvenlik taraması

RustSec `cargo-audit 0.23.0` 1.117 bağımlılığı inceledi. Upstream kilit
dosyasında dört güvenlik açığı ve 28 uyarı bulundu. `serde_json` 1.0.157,
`url` 2.5.9 ve `heapless` 0.9.4 sürümlerine yükseltildi. `url`
güncellemesi `form_urlencoded` 1.2.3 sürümünü de getirdi.
Güncellenen kilit dosyasında tarama sıfır güvenlik açığı ve 19 uyarı
bildirdi. Kalan uyarılardan dokuzu geçişli `heapless` 0.7.17 sürümüne ait.

İlk bulgular [RUSTSEC-2026-0650](https://rustsec.org/advisories/RUSTSEC-2026-0650),
[RUSTSEC-2026-0649](https://rustsec.org/advisories/RUSTSEC-2026-0649),
[RUSTSEC-2026-0659](https://rustsec.org/advisories/RUSTSEC-2026-0659) ve
[RUSTSEC-2026-0592](https://rustsec.org/advisories/RUSTSEC-2026-0592)
kayıtlarında açıklanıyor. Upstream nightly paketi bu yerel bağımlılık
güncellemelerinden önce yayımlanan ikilileri içeriyor.

### Yerel ARM64 derlemesi ve Draftline adı

Rust 1.100.0 ve çalışma alanına kurulan CMake ile başlangıç kilit
dosyasından üç ARM64 release ikilisi derlendi. Hesapsız geçici profilde
GUI daemon'ı başlattı ve CLI bağlantı durumunu `connecting` olarak
okudu. Derleyici `block` 0.1.6 için gelecekteki Rust sürümlerine
uyumluluk uyarısı verdi.

Draftline adı macOS paketine, pencere ve menülere, ayarlardaki sürüm
etiketine ve README'ye uygulandı. Mevcut yapılandırma ve hesap verilerine
erişim için depo, ikili, IPC ve veri yolu tanımlayıcıları bu aşamada
upstream adlarını kullanıyor. Yeni ad, kilit dosyası ve MCP bileşeniyle ARM64 release derlemesi tamamlandı.

### MCP paket doğrulaması

Dört paketli ikilinin ARM64 mimarisi, ad hoc imza ve disk kalıbı doğrulandı.
Yalıtılmış profilde GUI daemon’ı başlattı ve CLI bağlantı durumunu okudu.
Paketli MCP ile stdio el sıkışması, sekiz aracın listelenmesi, taslak
isteğinin yerel sokete iletilmesi ve gönderim çağrısının reddedilmesi
sınandı. Paketli daemon varsayılan olarak MCP soketi açmadı. Açık
durumda bağlantı özel dizinde kuruldu. Eşleşmemiş hesap ve doğrudan
gönderim isteği reddedildi.

Daemon testleri yanlış hesap ve sohbeti, eski revizyonu ve hesap sıfırlaması
sonrasında önceki taslağın yüklenmesini reddetti. Testler sentetik veri
kullandı. Gerçek hesapla GUI üzerinden mesaj gönderimi denenmedi.
Kurulum ve desteklenen araçlar [MCP kılavuzunda](draftline-mcp.md).

### Mesaj araması ve kalıcı taslaklar

MCP, yalnızca yapılandırılan hesap ve sohbet ile Ayarlar → MCP üzerinden
verilen geçmiş izni eşleştiğinde SQLite FTS araması yapar. Arama en fazla
20 sonuç döndürür. Alıntı yüklenirken orijinal mesaj yerel konuşma
zaman çizelgesinden çözülür. Kullanıcı metni Edit → Load MCP Draft
ile alır ve gönderimi mevcut native arayüz üzerinden yapar.

Taslaklar, hesabın veritabanının yanındaki özel dizinde kullanıcıya
özel izinlerle yerel JSON olarak saklanır. Dosya şifrelenmez. Güncellemeler
geçici dosya üzerinden atomik yazılır. Tekrar açılışta taslaklar aynı
hesap kimliği ve sohbet eşleşmesiyle geri gelir. Bir taslak arayüze
yüklenmek üzere yeniden işaretlenmelidir.

Güncel ARM64 paketinde dört ikilinin mimarisi, ad hoc imza ve disk
kalıbı doğrulandı. Geçici profilde GUI ve daemon açıldı. Paketli
stdio sunucusu on aracı listeledi. Arama ve alıntı araçları yerel
sokete doğru istekleri gönderdi. Paketli daemon izin yokken aramayı
reddetti, izin kaydı verildiğinde eşleşmemiş hesabı reddetti ve
izin kaldırıldığında aramayı yeniden kapattı. Gönderim isteği hem
stdio hem daemon üzerinden reddedildi.

### Türkçe ve sistem görünümü

Türkçe, Görünüm ayarlarında seçilip kaydedilebilir. Uygulama kataloğu,
biçimlendirilmiş iletiler, tarih etiketleri, MCP izinleri ve macOS menü
komutları Türkçeye çevrildi. GPUI Kit’in kendi yerleşik denetim metinleri
Türkçe paket sunmadığı yerlerde İngilizce kalır.

Yeni Draftline renk paletleri ve sohbet yazma alanının daha belirgin
yüzeyi birlikte kullanılıyor. Yeni ayarlarda uygulama görünümü sistem
açık/koyu seçimini izler. Mevcut elle seçilmiş temalar korunur ve
Görünüm ekranından sistemle eşleştirme seçilebilir. Sistem değişiminde
tema yeniden uygulanır. Ek izleme döngüsü veya yeni bağımlılık eklenmedi.

Güncel paketin dört ikilisi ARM64. Ad hoc imza ve disk kalıbı doğrulandı.
Türkçe ayarlı yalıtılmış profillerde sistem, açık ve koyu ön ayarlarla
uygulama açıldı ve daemon bağlantı komutuna yanıt verdi. Altı dil ve on
bir palet testi geçti. macOS’un genel görünümü test sırasında
değiştirilmedi.

### MCP denetimleri ve sohbet etkileşimi

Güncel sürümde **Ayarlar → MCP** bölümündeki anahtar, ayarın
etkinleştirildiği bağlı hesap için geçerlidir. Sohbet başına izin
kaldırıldı. Açıkken yerel geçmiş araması kullanılabilir. Kapatıldığında
daemon hesap verisi sunmayı durdurur. Codex durumu son stdio oturum
sinyaline dayanır. Yapılandırma metni panelden kopyalanabilir.

Grup yazma alanına `@` girildiğinde üye önerileri görünür. Bir öneri,
WhatsApp’ın alıcı tanımlayıcısını taslağa ekler. Yerel grup listesinde
doğrulanabilen tanımlayıcılar mevcut native gönderim yolunda etiket
olarak kodlanır. Bir mesaj satırına çift tıklamak alıntılı yanıtı açar.

Zaman çizelgesi ve video oynatıcı önbelleklerinin üst sınırı dört
girdiye indirildi. MCP hesap doğrulaması, tüm sohbetlerin anlık
görüntüsünü oluşturmak yerine hesap kimliğini doğrudan alır.
Bu değişiklikler için gerçek hesapla RSS kıyaslaması yapılmadı.

MCP anahtarının yerel ayar döngüsü, Codex oturum sinyali, etiket
ayrıştırması ve paketli MCP’de gönderim çağrısının reddi sentetik veriyle
doğrulandı. Güncel paketin dört ikilisi ARM64. Ad hoc imza ve disk
kalıbı doğrulandı.

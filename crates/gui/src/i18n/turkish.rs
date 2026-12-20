const fn turkish(message: TextKey) -> &'static str {
    use TextKey::*;
    match message {
        McpEnabled => "MCP’yi aç",
        McpClients => "MCP istemcileri",
        McpCodexConnected => "Codex bağlı",
        McpCodexDisconnected => "Codex bağlı değil",
        McpCheckConnection => "Bağlantıyı kontrol et",
        McpConnectionUnknown => "Bağlantı henüz doğrulanmadı",
        McpCopyCodexConfig => "Codex yapılandırmasını kopyala",
        McpPermissionUpdateFailed => "MCP ayarı güncellenemedi.",

        MenuCut => "Kes",
        MenuCopy => "Kopyala",
        MenuPaste => "Yapıştır",
        MenuSelectAll => "Tümünü seç",
        MenuSettings => "Ayarlar…",
        MenuQuit => "Draftline’dan çık",
        NoMcpDraftReady => "Bu sohbet için yüklenebilir MCP taslağı yok.",
        McpComposerBusy => "MCP taslağını yüklemeden önce yazma alanındaki işlemi bitirin.",
        McpQuoteMissing => "Alıntıyı yüklemek için önce özgün mesajı bu sohbette açın.",

        FollowSystemAppearance => "Sistemle eşleştir",
        LightAppearance => "Açık",
        DarkAppearance => "Koyu",
        LoadMcpDraft => "MCP taslağını yükle",
        BackToChats => "Sohbetlere dön",
        SearchInConversation | SearchInThisConversation => "Bu sohbette ara",
        VoiceCall => "Sesli arama",
        VideoCall => "Görüntülü arama",
        More => "Daha fazla",
        You => "Siz",
        TypeAMessage => "Mesaj yazın",
        SavingEdit => "Değişiklik kaydediliyor…",
        EditingMessage => "Mesaj düzenleniyor",
        Cancel => "İptal",
        AttachAPhotoAVideoOrADocument => "Fotoğraf, video veya belge ekle",
        Document => "Belge",
        PhotosAndVideos => "Fotoğraflar ve videolar",
        Emoji => "Emoji",
        ChooseEmoji => "Emoji seç",
        SearchEmoji => "İngilizce ad veya :kısa_kod: ile emoji ara",
        NoEmojiFound => "Emoji bulunamadı",
        EmojiSkinTone => "Ten rengi",
        EmojiStickersAndGifs => "Emoji, çıkartma ve GIF",
        StickerFavorites => "Favoriler",
        RecentStickers => "Son çıkartmalar",
        RecentGifs => "Son GIF’ler",
        Stickers => "Çıkartmalar",
        AddStatus => "Durum ekle",
        WriteAStatus => "Durum yazın",
        StatusPublished => "Durum yayınlandı",
        StatusPosting => "Yayınlanıyor…",
        SaveEdit => "Değişikliği kaydet",
        Send => "Gönder",
        HoldToRecordAVoiceMessage => "Sesli mesaj kaydetmek için basılı tutun",
        DiscardRecording => "Kaydı sil",
        Recording => "Kaydediliyor",
        SendVoiceMessage => "Sesli mesaj gönder",
        CancelReply => "Yanıtı iptal et",
        Muted => "Sessize alındı",
        Pinned => "Sabitlendi",
        NoMessages => "Mesaj yok",
        Draft => "Taslak:",
        Previous => "Önceki",
        Next => "Sonraki",
        SaveToDownloads => "İndirilenler’e kaydet",
        Close => "Kapat",
        LoadingImage => "Görsel yükleniyor…",
        NoMessagesYet => "Henüz mesaj yok",
        SaySomethingToStartThisConversation => "Sohbeti başlatmak için bir mesaj yazın.",
        PreviousMatch => "Önceki sonuç",
        NextMatch => "Sonraki sonuç",
        CloseSearch => "Aramayı kapat",
        SendThisImage => "Bu görsel gönderilsin mi?",
        SendThisVideo => "Bu video gönderilsin mi?",
        SendThisFile => "Bu dosya gönderilsin mi?",
        Save => "Kaydet",
        Running => "Çalışıyor",
        Stopped => "Durdu",
        NotLoaded => "Yüklenmedi",
        OpeningYourMessageStore => "Mesaj deposu açılıyor",
        ConnectingToWhatsapp => "WhatsApp’a bağlanılıyor",
        SyncingRecentChats => "Son sohbetler eşitleniyor",
        StartingUp => "Başlatılıyor",
        Connecting | ConnectingText => "Bağlanılıyor…",
        AlmostThere => "Biraz kaldı",
        PickAConversation => "Bir sohbet seçin",
        ChooseAChatOnTheLeftOrSearchForOneByNameOrMessage => {
            "Soldan bir sohbet seçin ya da ad veya mesajla arayın."
        }
        Search => "Ara",
        MoveBetweenChats => "Sohbetler arasında gezin",
        SessionOptions => "Oturum seçenekleri",
        Reconnect => "Yeniden bağlan",
        ReturnToCall => "Aramaya dön",
        BackToRetainedHistory => "Saklanan geçmişe dön",
        LinkYourPhone => "Telefonunuzu bağlayın",
        ThisDeviceStaysLinkedUntilYouUnlinkIt => "Bağlantıyı kaldırana kadar bu cihaz bağlı kalır.",
        CodeRefreshesIn => "Kodun yenilenmesine kalan süre",
        CodeExpiresIn => "Kodun geçerlilik süresi",
        OpenWhatsappOnYourPhone => "Telefonunuzda WhatsApp’ı açın",
        GoToSettingsLinkedDevices => "Ayarlar → Bağlı cihazlar’a gidin",
        TapLinkADeviceAndScanThisCode => "Cihaz bağla’ya dokunun ve bu kodu okutun",
        WaitingForACode => "Kod bekleniyor",
        OrEnterThisCodeOnYourPhone => "Ya da bu kodu telefonunuzda girin",
        Refreshing => "Yenileniyor",
        SessionEnded => "Oturum sona erdi",
        ReadLocalHistoryOffline => "Yerel geçmişi çevrimdışı oku",
        PairAgain => "Yeniden eşleştir",
        RetryNow | TryAgain => "Yeniden dene",
        WorkOffline => "Çevrimdışı çalış",
        TechnicalDetail => "Teknik ayrıntı",
        CameraOff => "Kamera kapalı",
        NoCamera => "Kamera yok",
        TurnTheCameraOff => "Kamerayı kapat",
        TurnTheCameraOn => "Kamerayı aç",
        Unmute => "Sesi aç",
        Mute => "Sessize al",
        EndCall => "Aramayı bitir",
        IncomingCall => "Gelen arama",
        Accept => "Kabul et",
        Decline => "Reddet",
        Calling | OutgoingCalling => "Aranıyor…",
        Ringing | OutgoingRinging => "Çalıyor…",
        NoAnswer => "Yanıt yok",
        IncomingVideoCall | IncomingVideoCallNotice => "Gelen görüntülü arama",
        IncomingVoiceCall | IncomingVoiceCallNotice => "Gelen sesli arama",
        CallDeclined => "Arama reddedildi",
        OnCall | OutgoingConnected => "Arama sürüyor",
        Output => "Çıkış",
        Video | VideoText => "Video",
        Add => "Ekle",
        End => "Bitir",
        CallBack => "Geri ara",
        React => "Tepki ver",
        ReplyPrivately => "Özelden yanıtla",
        Reply => "Yanıtla",
        Image => "Görsel",
        Sticker | StickerText => "Çıkartma",
        Downloading => "İndiriliyor",
        Saving => "Kaydediliyor",
        Open => "Aç",
        ShowInFolder => "Klasörde göster",
        SelectOne => "Birini seçin",
        Download => "İndir",
        Preparing => "Hazırlanıyor",
        Unavailable => "Kullanılamıyor",
        Pause => "Duraklat",
        Play => "Oynat",
        DownloadAudio => "Sesi indir",
        DownloadingAudio => "Ses indiriliyor",
        AudioUnavailable => "Ses kullanılamıyor",
        PlaybackSpeed => "Oynatma hızı",
        NotSentRetry => "Gönderilemedi · yeniden dene",
        SendThisMessageAgain | SendAgain => "Yeniden gönder",
        Edit => "Düzenle",
        Accounts => "Hesaplar",
        AddAccount => "Başka hesap bağla",
        ActiveAccount => "Etkin",
        SwitchAccount => "Geç",
        AccountSwitchFailed => "Hesap değiştirilemedi.",
        CopyText => "Metni kopyala",
        DeleteForEveryone => "Herkesten sil",
        DeleteForMe => "Benden sil",
        ConfirmDeletionOfThisMessage => "Bu mesaj silinsin mi?",
        Message => "Mesaj",
        Settings => "Ayarlar",
        Loading => "Yükleniyor",
        FetchingMoreConversations => "Diğer sohbetler getiriliyor",
        NoMatches | NoMatchesInTheLoadedMessages => "Sonuç bulunamadı",
        NoConversationOrMessageMatchesYourSearch => {
            "Aramanızla eşleşen sohbet veya mesaj bulunamadı."
        }
        ClearSearch => "Aramayı temizle",
        NothingUnread => "Okunmamış sohbet yok",
        NoGroups => "Grup yok",
        NoArchivedChats => "Arşivlenmiş sohbet yok",
        NoChats | NoChatsYet => "Henüz sohbet yok",
        NothingHereUnderTheCurrentFilter => "Bu filtreye uyan sohbet yok.",
        ShowAllChats => "Tüm sohbetleri göster",
        NoChannelsYet => "Henüz kanal yok",
        NoCommunitiesYet => "Henüz topluluk yok",
        ConversationsAppearHereOnceYourPhoneFinishesSyncing => {
            "Telefonunuz eşitlemeyi tamamladığında sohbetler burada görünür."
        }
        Status => "Durum",
        Recent => "Son kullanılanlar",
        PostStatus => "Durum paylaş",
        Forward => "İlet",
        ForwardTo => "Şuraya ilet",
        SelectMessages => "Mesajları seç",
        SelectedCount => "Seçilenler",
        Forwarded => "İletildi",
        AddPhotoOrVideo => "Fotoğraf veya video ekle",
        NoStatusUpdates => "Durum güncellemesi yok",
        Plugins | PluginsText => "Eklentiler",
        Removed => "Kaldırıldı",
        Remove => "Kaldır",
        ReloadPlugins => "Eklentileri yeniden yükle",
        AddAPlugin => "Eklenti ekle",
        Name => "Ad",
        Number => "Numara",
        NotLinked => "Bağlı değil",
        LinkedDevice => "Bağlı cihaz",
        OpenRetainedHistory => "Saklanan geçmişi aç",
        Notifications | NotificationsText => "Bildirimler",
        Encryption => "Şifreleme",
        StartOver => "Baştan başla",
        ClearDataAndPairAgain => "Verileri temizle ve yeniden eşleştir",
        OnDisk => "Diskte",
        Measuring => "Ölçülüyor",
        DownloadedMedia => "İndirilen medya",
        MediaCache => "Medya önbelleği",
        ClearCachedMedia => "Medya önbelleğini temizle",
        OneFile => "Tek dosya",
        Diagnostics => "Tanılama",
        Background => "Arka plan",
        KeepRunningInBackground => "Arka planda çalışmaya devam et",
        LogLevel => "Günlük düzeyi",
        Renderer => "Görüntü oluşturucu",
        CloseSettings => "Ayarları kapat",
        ThemePreset => "Tema",
        EditedByHand => "Elle düzenlendi",
        Custom => "Özel",
        Density => "Arayüz yoğunluğu",
        BaseFontSize => "Temel yazı boyutu",
        Smaller => "Küçült",
        Larger => "Büyüt",
        ThemeFile => "Tema dosyası",
        Revert => "Geri al",
        Reload => "Yeniden yükle",
        ReReadTheFileFromDisk => "Dosyayı diskten yeniden oku",
        SystemDefault => "Sistem varsayılanı",
        RefreshDevices => "Cihazları yenile",
        Microphone => "Mikrofon",
        TestMicrophone => "Mikrofonu test et",
        Speaker => "Hoparlör",
        TestSpeaker => "Hoparlörü test et",
        RingtoneOutput => "Zil sesi çıkışı",
        Ringtone => "Zil sesi",
        Silent => "Sessiz",
        Classic => "Klasik",
        Gentle => "Yumuşak",
        TestRingtone => "Zil sesini test et",
        Camera => "Kamera",
        ResolutionAndFrameRate => "Çözünürlük ve kare hızı",
        StopCameraPreview => "Kamera önizlemesini durdur",
        PreviewCamera => "Kamerayı önizle",
        StartCall => "Aramayı başlat",
        Account => "Hesap",
        Appearance => "Görünüm",
        AudioVideo => "Ses ve görüntü",
        PrivacyKeys => "Gizlilik ve anahtarlar",
        StorageMedia => "Depolama ve medya",
        Advanced => "Gelişmiş",
        Group => "Grup",
        Channel => "Kanal",
        Photo => "Fotoğraf",
        VoiceMessage => "Sesli mesaj",
        Announcement => "Duyuru",
        General => "Genel",
        Subgroup => "Alt grup",
        Community => "Topluluk",
        Chats => "Sohbetler",
        Channels => "Kanallar",
        Communities => "Topluluklar",
        Archived => "Arşiv",
        All => "Tümü",
        Unread => "Okunmamış",
        Groups => "Gruplar",
        Compact => "Kompakt",
        Comfortable => "Rahat",
        Yesterday | YesterdayText => "Dün",
        Today => "Bugün",
        TodayAtHM => "Bugün %H:%M",
        YesterdayAtHM => "Dün %H:%M",
        DMYAtHM => "%d.%m.%Y %H:%M",
        Online => "Çevrimiçi",
        Language => "Dil",
        LanguageChangesApplyImmediatelySaveToKeepThisChoice => {
            "Dil hemen değişir. Seçimi korumak için kaydedin."
        }
        SearchChats => "Sohbetlerde ara…",
        UnknownContact => "Bilinmeyen kişi",
        Monday => "Pazartesi",
        Tuesday => "Salı",
        Wednesday => "Çarşamba",
        Thursday => "Perşembe",
        Friday => "Cuma",
        Saturday => "Cumartesi",
        Sunday => "Pazar",
        Mon => "Pzt",
        Tue => "Sal",
        Wed => "Çar",
        Thu => "Per",
        Fri => "Cum",
        Sat => "Cmt",
        Sun => "Paz",
        January => "Ocak",
        February => "Şubat",
        March => "Mart",
        April => "Nisan",
        May => "Mayıs",
        June => "Haziran",
        July => "Temmuz",
        August => "Ağustos",
        September => "Eylül",
        October => "Ekim",
        November => "Kasım",
        December => "Aralık",
        ThisDevice => "Bu cihaz",
        LinkedSynced => "Bağlı · eşitlendi",
        LocalOffline => "Yerel · çevrimdışı",
        LinkedReconnecting => "Bağlı · yeniden bağlanıyor",
        MessageDeleted => "Mesaj silindi",
        Preset15m => "15 dk",
        Preset1h => "1 sa",
        Tomorrow0900 => "Yarın 09:00",
        SendTime => "Gönderim zamanı",
        SelectFutureDateTime => "İleri bir tarih ve saat seçin",
        SyncingStickerFavorites => "WhatsApp favorileri eşitleniyor…",
        NoStickerFavorites => "WhatsApp’tan favori alınmadı.",
        NoRecentStickers => "Eşitlenen geçmişte gönderdiğiniz çıkartma bulunamadı.",
        LoadingRecentStickers => "Gönderdiğiniz çıkartmalar yükleniyor…",
        NoRecentGifs => "Yüklü sohbetlerde son kullanılan GIF bulunamadı.",
        Gif => "GIF",
        Gifs => "GIF’ler",
        ChooseStatusAudience => {
            "Durum, WhatsApp gizlilik ayarlarının izin verdiği kişilerle paylaşılır. Yalnızca belirli kişilerle paylaşmak için onları seçin."
        }
        NoStatusRecipientsFound => "Eşleşen sohbet yok",
        OriginalStatusUnavailable => "Bu durum artık burada görünmüyor.",
        VoiceMessagesCannotBeRecordedInThisBrowser => "Bu tarayıcıda sesli mesaj kaydedilemiyor",
        NothingToSaveThisFileCouldNotBeRead => "Bu dosya okunamadığı için kaydedilemedi",
        ThisFileCannotBeShownHere => "Bu dosya burada gösterilemiyor.",
        NotSavedYetPressEnterOrClickSave => {
            "Henüz kaydedilmedi. Enter’a basın veya Kaydet’i seçin."
        }
        ItIsInThePluginsFolderButTheHostWouldNotRunIt => {
            "Eklenti klasörde bulunuyor ancak çalıştırılamadı."
        }
        WatchesOnlyItCannotActOnYourAccount => "Yalnızca izler. Hesabınızda işlem yapamaz.",
        LetItActOnYourAccount => "Hesabınızda işlem yapmasına izin ver",
        LoggedOutOnlyMessagesAndMediaStoredLocallyAreAvailable => {
            "Oturum kapatıldı. Cihazda saklanan mesaj ve medyayı açabilirsiniz."
        }
        OfflineYourMessagesStayReadableReconnectToSend => {
            "Çevrimdışısınız. Mesajları okuyabilirsiniz. Göndermek için yeniden bağlanın."
        }
        HideTechnicalDetail => "Teknik ayrıntıyı gizle",
        ThisWindowWonTOpenTheAccount => "Bu pencere hesabı açmayacak",
        TheyAskedForVideoTurnTheCameraOn => "Karşı taraf görüntü istedi. Kamerayı açın.",
        GroupCallsAreNotSupportedYet => "Grup aramaları henüz desteklenmiyor",
        DeclineTheWaitingCall => "Bekleyen aramayı reddet",
        EnterAcceptsEscDeclines => "Enter kabul eder · Esc reddeder",
        EscCancels => "Esc iptal eder",
        RestoreCallView => "Arama görünümünü geri yükle",
        MaximizeCallView => "Arama görünümünü büyüt",
        Minimise => "Küçült",
        YourMicrophoneIsMuted => "Mikrofonunuz kapalı",
        YourMicrophoneIsOn => "Mikrofonunuz açık",
        ChoosingAnOutputDeviceIsNotSupportedYet => "Çıkış cihazı seçimi henüz desteklenmiyor",
        TurningTheCameraOn => "Kamera açılıyor…",
        MessagesAreEndToEndEncryptedNobodyOutsideThisChatCanReadThem => {
            "Mesajlar uçtan uca şifrelenir. Bu sohbetin dışındaki kişiler mesajları okuyamaz."
        }
        ImageTapToDownload => "[Görsel] İndirmek için dokunun",
        StickerTapToDownload => "[Çıkartma] İndirmek için dokunun",
        MultipleChoicesVotingUnavailableHere => "Çoklu seçenek · burada oy kullanılamıyor",
        VoteRequestedNotConfirmedTapToRetry => {
            "Oy isteği onaylanmadı. Yeniden denemek için dokunun."
        }
        MultipleChoiceVotingRequiresSynchronizedBallots => {
            "Çoklu oy için oyların eşitlenmesi gerekir"
        }
        Requested => "İstendi",
        PauseWhenAudioIsReady => "Ses hazır olduğunda duraklat",
        PlayWhenAudioIsReady => "Ses hazır olduğunda oynat",
        StartingANewConversationIsNotAvailableYet => "Yeni sohbet başlatma henüz kullanılamıyor",
        PickSomeoneOnTheLeftToSeeWhatTheyPosted => {
            "Paylaşımlarını görmek için soldan bir kişi seçin."
        }
        PreviousUpdate => "Önceki durum",
        NextUpdate => "Sonraki durum",
        LoadingThisUpdate => "Durum yükleniyor…",
        ThisUpdateCannotBeShownHere => "Bu durum burada gösterilemiyor.",
        LoadMoreUpdates => "Daha fazla durum yükle",
        RemoveStatusMedia => "Kaldır",
        StatusCaption => "Açıklama ekle",
        UpdatesFromYourContactsShowUpHereFor24Hours => {
            "Kişilerinizin durumları burada 24 saat görünür."
        }
        ReloadingStopsEveryPluginAndStartsWhatIsInTheFolderNow => {
            "Yeniden yükleme tüm eklentileri durdurup klasörde bulunanları başlatır."
        }
        MessageStoreShared => "Mesaj deposu (ortak)",
        KeepRunningNote => {
            "Kapalıyken pencereyi kapatmak Draftline’ı durdurur. Açıkken bildirimler gelmeye devam eder. Uygulamadan menü çubuğu veya sistem tepsisi simgesini kullanarak çıkabilirsiniz."
        }
        KeptIn => "Saklandığı yer",
        NowhereItLastsForThisRun => "Yalnızca bu oturumda geçerli",
        PresetsWriteToTheSameThemeJsonYouCanEditByHand => {
            "Tema seçimi elle de düzenleyebileceğiniz theme.json dosyasına kaydedilir."
        }
        ThisDeviceSIdentityAndHowToStartOver => "Bu cihazın kimliği ve yeniden eşleştirme.",
        WhatThisClientKeepsOnDisk => "Bu uygulamanın diskte sakladığı veriler.",
        LoadedFromThePluginsFolderEachOneSaysWhatItMayDo => {
            "Eklentiler klasörden yüklenir. Yetkilerini kendi ayrıntılarında görebilirsiniz."
        }
        KeptInThisBrowserEachOneSaysWhatItMayDo => {
            "Eklentiler bu tarayıcıda saklanır. Yetkilerini kendi ayrıntılarında görebilirsiniz."
        }
        KeptInThisBrowserAndLoadedByTheTabHoldingThisAccount => {
            "Bu tarayıcıda saklanır ve hesabı tutan sekme tarafından yüklenir."
        }
        SpacingControlsAndIconsScaleWithThisNotJustText => {
            "Metinle birlikte boşluklar, denetimler ve simgeler de ölçeklenir."
        }
        NowhereToKeepAThemeOnThisPlatform => "Bu platformda tema kaydedilemiyor",
        SavedDeviceUnavailableRefreshOrChooseAnotherDevice => {
            "Kayıtlı cihaz kullanılamıyor. Listeyi yenileyin veya başka bir cihaz seçin."
        }
        PreferencesApplyToYourNextCallTestEachDeviceBeforeCallingDeviceTestsAccessOnlyTheDeviceYou => {
            "Tercihler sonraki aramanızda geçerli olur. Aramadan önce cihazları test edin. Test yalnızca seçtiğiniz cihaza erişir."
        }
        ComposerPluginFormUnavailable => "Bu eklenti formu kullanılamıyor veya çok büyük",
        ComposerPlugins => "Sohbet araçları",
        CameraModesUnavailable => "Bu kamera için mod bilgisi yok",
        ThisMessageCanNoLongerBeDeleted => "Bu mesaj artık silinemez.",
        ThisMessageCanNoLongerBeEdited => "Bu mesaj artık düzenlenemez.",
        TheDaemonDisconnectedBeforeConfirmingTheEdit => {
            "Arka plan hizmeti düzenlemeyi onaylamadan bağlantı kesildi."
        }
        TheDaemonSControlConnectionIsUnavailableReopenTheAppToPairAgain => {
            "Arka plan hizmetine ulaşılamıyor. Yeniden eşleştirmek için uygulamayı tekrar açın."
        }
        PairingCouldNotStartLocalHistoryHasBeenKeptTryAgain => {
            "Eşleştirme başlatılamadı. Yerel geçmiş korundu. Yeniden deneyin."
        }
        CameraPreviewIsStillStoppingAnswerAgainWhenItCloses => {
            "Kamera önizlemesi kapanıyor. Kapandıktan sonra aramayı yeniden yanıtlayın."
        }
        ThisBrowserCannotShowVideoSoYouWillHearThisCallButNotSeeIt => {
            "Bu tarayıcı video gösteremiyor. Aramayı duyabilirsiniz."
        }
        ThisBrowserCannotShowVideoSoThisIsAVoiceCall => {
            "Bu tarayıcı video gösteremediği için arama sesli yapılacak."
        }
        ThereIsNoDaemonToInstallIntoRightNow => {
            "Eklentiyi kurmak için arka plan hizmetine ulaşılamıyor."
        }
        VoiceMessagesCannotBeRecordedInThisBrowserNotice => {
            "Bu tarayıcıda sesli mesaj kaydedilemiyor."
        }
        TheMicrophoneCouldNotBeOpened => "Mikrofon açılamadı.",
        RecordingCouldNotBeStarted => "Kayıt başlatılamadı.",
        TheRecordingCouldNotBeStopped => "Kayıt durdurulamadı.",
        ThatRecordingCouldNotBeSentNotConnected => "Bağlantı olmadığı için kayıt gönderilemedi.",
        TheRecordingEndedBeforeItWasEncoded => "Kodlama tamamlanmadan kayıt sona erdi",
        ThatRecordingWasTooShortToSend => "Kayıt gönderilemeyecek kadar kısa",
        LoggingAtThatLevelNowButTheChoiceWillNotSurviveARestart => {
            "Günlük düzeyi güncellendi. Seçim yeniden başlatıldığında sıfırlanır."
        }
        SomeCachedProfilePhotosCouldNotBeClearedFreeBrowserStorageAndTryAgain => {
            "Bazı profil fotoğrafları önbellekten silinemedi. Tarayıcıda yer açıp yeniden deneyin."
        }
        CannotDownloadAudioWhileDisconnected => "Bağlantı yokken ses indirilemez",
        CouldNotDownloadThatAudio => "Ses indirilemedi",
        CouldNotDownloadThatImage => "Görsel indirilemedi",
        CouldNotDownloadThatFile => "Dosya indirilemedi",
        ThatFileIsNoLongerInDownloadsSaveItAgainToOpenIt => {
            "Dosya artık İndirilenler’de yok. Açmak için yeniden kaydedin."
        }
        ThatFileIsNoLongerInDownloadsSaveItAgainToShowIt => {
            "Dosya artık İndirilenler’de yok. Göstermek için yeniden kaydedin."
        }
        CouldNotDownloadThatVideo => "Video indirilemedi",
        FinishEditingTheMessageBeforeAddingAFile => {
            "Dosya eklemeden önce mesaj düzenlemesini bitirin."
        }
        FinishOrCancelThePendingFileFirstThenDropAgain => {
            "Bekleyen dosya işlemini bitirin veya iptal edin. Ardından dosyayı yeniden bırakın."
        }
        FilesCannotBeSentRightNowNotConnected => "Bağlantı olmadığı için dosya gönderilemiyor.",
        AddACaption => "Açıklama ekle",
        PreviewEnded => "Önizleme sona erdi.",
        CameraHasNotFinishedStoppingTryAgainBeforePlacingTheCall => {
            "Kamera henüz durmadı. Aramadan önce yeniden deneyin."
        }
        RefreshSavedDeviceSettingsBeforeMakingChanges => {
            "Değişiklik yapmadan önce kayıtlı cihaz ayarlarını yenileyin."
        }
        ConnectToTheDaemonToConfigureDevices => {
            "Cihazları yapılandırmak için arka plan hizmetine bağlanın"
        }
        DeviceRequestDidNotFinishRefreshDevicesAndTryAgain => {
            "Cihaz isteği tamamlanamadı. Cihazları yenileyip yeniden deneyin."
        }
        CameraIsStillStoppingPressStopCameraPreviewToRetryBeforeCalling => {
            "Kamera kapanıyor. Aramadan önce Kamera önizlemesini durdur’a basın."
        }
        EndTheCurrentCallBeforeOpeningACameraPreview => {
            "Kamera önizlemesini açmak için mevcut aramayı bitirin."
        }
        OpeningCameraPreview => "Kamera önizlemesi açılıyor…",
        CameraPreviewDidNotStart => "Kamera önizlemesi başlatılamadı",
        PreviewOnlyYourCameraIsNotBeingSentToAnyone => {
            "Bu bir önizlemedir. Kamera görüntünüz paylaşılmıyor."
        }
        CameraPreviewStoppedResponding => "Kamera önizlemesi yanıt vermiyor",
        PreviewDecoderIsUnavailable => "Önizleme kod çözücüsü kullanılamıyor",
        PreviewDimensionsExceedTheSupportedLimit => "Önizleme boyutları desteklenen sınırı aşıyor",
        InvalidPreviewImage => "Geçersiz önizleme görseli",
        CameraPreviewDisplayIsUnavailableFromThisBrowserConnection => {
            "Bu tarayıcı bağlantısında kamera önizlemesi gösterilemiyor"
        }
        NotificationsGuidance => {
            "Sistem izin verdiğinde bu pencere açıkken gelen mesajlar bildirim gösterebilir. Sessize alınmış, arşivlenmiş, kısıtlanmış, kendi gönderdiğiniz veya ekranda açık olan mesajlar için bildirim gösterilmez. Grupta doğrudan bahsedilirseniz bildirim gelebilir. Bildirime tıklamak sohbeti açar."
        }
        PrivacyGuidance => "Mesajlar uçtan uca şifrelenir. Anahtarlar bu cihazdaki depoda kalır.",
        UnlinkGuidance => {
            "Bağlantıyı kaldırmak bu cihazdaki mesajları, kişileri, anahtarları ve indirilen medyayı siler. Yeni bağlantı QR koduyla başlar."
        }
        CacheGuidance => {
            "Önbelleği temizlemek mesajları korur. Yeniden açılan medya tekrar indirilir."
        }
        ThemeWarning => "Dosyadaki bazı ayarlar uygulanamadı. Temanın diğer ayarları korundu.",
        OfflineHistoryGuidance => {
            "Saklanan mesajları ve önbellekteki medyayı yerel olarak okuyabilirsiniz. Çevrimdışı modda WhatsApp istekleri engellenir. Yeniden eşleştirme ayrı bir yerel hesap kullanır ve bu geçmişi korur."
        }
        PluginNotRunGuidance => {
            "Eklenti klasörde ancak çalıştırılamadı. Nedeni arka plan hizmetinin günlüğünde bulunur. Başka bir kullanıcının yazabildiği dosyalar açılmaz."
        }
        AddPluginHere => "Aşağıdan bir .wasm dosyası ekleyin. Eklenti eklenir eklenmez başlar.",
        AddPluginOtherTab => {
            "Aşağıdan bir .wasm dosyası ekleyin. Eklenti, hesabı tutan sekmede başlar."
        }
        OnePluginAtATime => "Her seferinde bir .wasm dosyası seçin.",
        VideosNotSupported => "Bu tarayıcıda video oynatılamıyor.",
        DeleteUnavailable => "Arka plan hizmeti kullanılamadığı için mesaj silinemedi.",
        DeleteFailed => "Mesaj silinemedi",
        DeleteDisconnected => "Arka plan hizmetinin bağlantısı kesildiği için mesaj silinemedi.",
        NoPeerConnection => {
            "Bu tarayıcı, arama medyasını taşıyan RTCPeerConnection özelliğini desteklemiyor."
        }
        CallInOtherTab => {
            "Bu hesabı başka bir sekme çalıştırıyor. Arama için o sekmenin mikrofonu ve hoparlörleri kullanılır. Aramayı o sekmeden başlatın."
        }
        FaultUnreachableTitle => "WhatsApp’a ulaşılamıyor",
        FaultUnreachableBody => "Mesajlar bu cihazda saklanıyor. Yeniden bağlanma denenecek.",
        FaultFellBehindTitle => "Arka plan hizmetine yeniden bağlanılıyor",
        FaultFellBehindBody => {
            "Bu pencere güncellemeleri kaçırdı ve yeniden bağlanıyor. Veriler korundu."
        }
        FaultOversizedTitle => "Arka plan hizmetinden gelen veri okunamadı",
        FaultOversizedBody => {
            "Bir veri parçası pencerenin kabul ettiği sınırı aşıyor. Yeniden bağlanmak sorunu çözmez. Mesajlar bu cihazda saklanıyor."
        }
        FaultMismatchedTitle => "Pencere ve arka plan hizmeti uyumsuz",
        FaultMismatchedBody => {
            "Bileşenler farklı sürümlerde. Draftline’dan tamamen çıkıp yeniden açın."
        }
        LogOffNote => "Günlük kaydı tutulmaz.",
        LogErrorNote => "Yalnızca hatalar.",
        LogWarnNote => "Hatalar ve şüpheli durumlar.",
        LogInfoNote => "Varsayılan düzey. Bağlantılar, gönderimler ve hatalar.",
        LogDebugNote => "Kitaplığın okuduğu her protokol iletisi ve eşleştirmenin her adımı.",
        LogTraceNote => "Protokolün iç işlemleri dahil tüm ayrıntılar.",
    }
}

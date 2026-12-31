journal.setup.installer.cleanup.failed = pembersihan admisi penginstal gagal: { $error }

journal.setup.installer.control.timed.out = kontrol penginstal melewati batas waktu

journal.setup.installer.control.unavailable = kontrol penginstal tidak tersedia

journal.setup.installer.directory.unavailable = direktori penginstal tidak tersedia

journal.setup.installer.exited = penginstal keluar sebelum admisi ({ $code })

journal.setup.installer.identity.unavailable = identitas penginstal tidak tersedia

journal.setup.installer.job.authority = otoritas Job penginstal tidak tersedia

journal.setup.installer.job.cleanup = pembersihan Job penginstal gagal: { $error }

journal.setup.installer.lease.busy = kunci instalasi penginstal sedang sibuk

journal.setup.installer.process.identity.invalid = identitas proses penginstal tidak valid

journal.setup.installer.process.identity.unavailable = identitas proses penginstal tidak tersedia

journal.setup.installer.process.observation.unavailable = observasi proses penginstal tidak tersedia

journal.setup.installer.registry.unavailable = registri penginstal tidak tersedia

journal.setup.installer.still.running = penginstal masih berjalan

journal.setup.installer.stopped = penginstal dihentikan

journal.setup.installer.timed.out = admisi penginstal melewati batas waktu

journal.setup.installer.tree.not.reaped = pohon proses tidak dibersihkan: { $reason }; survivors={ $survivors }

journal.setup.service.failed = pengaktifan layanan gagal (kode keluar { $status })

journal.setup.step.exit = langkah { $step } keluar dengan kode { $status }

journal.setup.step.failed = langkah gagal

journal.setup.step.timeout = langkah { $step } melewati batas waktu setelah { $seconds } dtk

journal.setup.step.warning = peringatan langkah

journal.setup.welcome.body = aplikasi { $platform_name } menerima apa yang Anda bagikan dengannya, dan semuanya masuk ke jurnal Anda.

journal.setup.welcome.title = selamat datang di { $platform_name }.

journal.window.describe.notification.blocked.chatgpt.not.eligible = akun ChatGPT ini tidak dapat digunakan untuk pemikiran. pilih penyedia lain di halaman pemikiran

journal.window.describe.notification.blocked.chatgpt.sign.in.required = sudah keluar dari ChatGPT. masuk lagi di halaman pemikiran

journal.window.describe.notification.blocked.confidential.access.ended = pemrosesan rahasia tidak aktif untuk jurnal ini. buka halaman pemikiran untuk melihat alasannya

journal.window.describe.notification.blocked.provider.key.invalid = penyedia AI Anda menolak kunci Anda. periksa kunci itu di halaman pemikiran

journal.window.describe.notification.blocked.provider.key.missing = penyedia AI Anda memerlukan kunci. tambahkan kunci di halaman pemikiran

journal.window.describe.notification.blocked.title = deskripsi layar dijeda

journal.window.location.day.area.unnamed = tanpa kota bernama di dekatnya ({ $area })

journal.window.location.day.checkin = check-in { $location }, diposting { $time }.

journal.window.location.day.empty = lokasi disimpan, tetapi tidak ada pembacaan lokasi yang dapat diberi nama.

journal.window.location.day.heading = lokasi { $date }

journal.window.location.day.instant = pukul { $time }

journal.window.location.day.moment = { $date } pukul { $clock }

journal.window.location.day.nearby.list = dekat { $leading } dan { $last }

journal.window.location.day.place.context = { $specific }; { $broader }

journal.window.location.day.place.inside = di { $place } di { $inside }

journal.window.location.day.place.named = di { $owner_name } (tempat yang Anda beri nama); { $location }

journal.window.location.day.readings.area = { $quantity ->
       *[other] pembacaan lokasi { $area }, { $when }: { $count } pembacaan lokasi dari { $device }.
    }

journal.window.location.day.readings.area.approximate = { $quantity ->
       *[other] pembacaan lokasi { $area }, { $when }: { $count } posisi perkiraan dari { $device }.
    }

journal.window.location.day.readings.unlocated = { $quantity ->
       *[other] pembacaan lokasi, { $when }: { $count } pembacaan lokasi dari { $device }.
    }

journal.window.location.day.readings.unlocated.approximate = { $quantity ->
       *[other] pembacaan lokasi, { $when }: { $count } posisi perkiraan dari { $device }.
    }

journal.window.location.day.stay = persinggahan yang dihitung jurnal Anda dari { $count } pembacaan lokasi dari { $device } { $location }: pembacaan pertama { $first }, terakhir { $last }.

journal.window.location.day.visit = kunjungan yang dilaporkan { $device } { $location }: { $arrival }, { $departure }.

journal.window.mcp.owner.diagnostic.activity.path = tidak dapat membaca log aktivitas: { $error }

journal.window.mcp.owner.diagnostic.facet.id = faset { $name } tidak memiliki ID tetap; jalankan { $command_solstone_journal_backfill_facet_ids }

journal.window.mcp.owner.diagnostic.facet.read = tidak dapat membaca faset { $name }: { $error }

journal.window.mcp.owner.diagnostic.facet.unknown = faset { $name } tidak dikenal

journal.window.mcp.owner.diagnostic.facets.list = tidak dapat menampilkan daftar faset yang dideklarasikan: { $error }

journal.window.mcp.owner.diagnostic.label.ascii.control = byte kontrol { $literal_ascii } tidak diizinkan

journal.window.mcp.owner.diagnostic.label.boundary = label harus dimulai dan diakhiri dengan karakter alfanumerik

journal.window.mcp.owner.diagnostic.label.disallowed.byte = hanya huruf { $literal_ascii }, angka, spasi, '.', '_', dan '-' yang diizinkan

journal.window.mcp.owner.diagnostic.label.empty = label tidak boleh kosong

journal.window.mcp.owner.diagnostic.label.too.long = panjang label maksimal 64 byte

journal.window.mcp.owner.diagnostic.oauth.binding.mismatch = permintaan { $literal_oauth } tidak cocok dengan transaksi terkait

journal.window.mcp.owner.diagnostic.oauth.client.not.found = klien { $literal_oauth } tidak ditemukan

journal.window.mcp.owner.diagnostic.oauth.code.expired = kode otorisasi { $literal_oauth } kedaluwarsa

journal.window.mcp.owner.diagnostic.oauth.directory = tidak dapat menyiapkan direktori { $literal_mcp } { $literal_oauth }

journal.window.mcp.owner.diagnostic.oauth.entry.too.large = entri penyimpanan { $literal_oauth } melebihi batas ukurannya

journal.window.mcp.owner.diagnostic.oauth.invalid.grant = izin akses { $literal_oauth } tidak valid

journal.window.mcp.owner.diagnostic.oauth.invalid.token = token { $literal_oauth } tidak valid

journal.window.mcp.owner.diagnostic.oauth.lock = tidak dapat mengunci penyimpanan { $literal_mcp } { $literal_oauth }

journal.window.mcp.owner.diagnostic.oauth.malformed = penyimpanan { $literal_mcp } { $literal_oauth } memiliki format salah

journal.window.mcp.owner.diagnostic.oauth.no.active.pairing = tidak ada kode pemasangan yang aktif

journal.window.mcp.owner.diagnostic.oauth.pairing.locked = kode pemasangan terkunci

journal.window.mcp.owner.diagnostic.oauth.pairing.mismatch = kode pemasangan tidak valid

journal.window.mcp.owner.diagnostic.oauth.permission = izin yang dipilih tidak dapat disimpan

journal.window.mcp.owner.diagnostic.oauth.quota = kuota penyimpanan { $literal_oauth } tercapai

journal.window.mcp.owner.diagnostic.oauth.randomness = tidak dapat memperoleh nilai acak { $literal_oauth } yang lengkap

journal.window.mcp.owner.diagnostic.oauth.read = tidak dapat membaca penyimpanan { $literal_mcp } { $literal_oauth }

journal.window.mcp.owner.diagnostic.oauth.refresh.reused = token refresh { $literal_oauth } digunakan kembali

journal.window.mcp.owner.diagnostic.oauth.state.too.large = penyimpanan { $literal_oauth } melebihi batas ukurannya

journal.window.mcp.owner.diagnostic.oauth.transaction.exhausted = transaksi otorisasi { $literal_oauth } sudah habis

journal.window.mcp.owner.diagnostic.oauth.transaction.expired = transaksi otorisasi { $literal_oauth } kedaluwarsa

journal.window.mcp.owner.diagnostic.oauth.transaction.not.found = transaksi otorisasi { $literal_oauth } tidak ditemukan

journal.window.mcp.owner.diagnostic.oauth.unsupported.schema = penyimpanan { $literal_mcp } { $literal_oauth } memiliki skema yang tidak didukung

journal.window.mcp.owner.diagnostic.oauth.write = tidak dapat menulis penyimpanan { $literal_mcp } { $literal_oauth }

journal.window.mcp.owner.diagnostic.permission.agent.state.fault = tidak dapat menentukan status jeda keadaan agen

journal.window.mcp.owner.diagnostic.permission.connection.not.found = koneksi tidak ditemukan: { $key }

journal.window.mcp.owner.diagnostic.permission.directory = tidak dapat menyiapkan direktori izin: { $error }

journal.window.mcp.owner.diagnostic.permission.invalid.connection.key = format kunci koneksi tidak valid: { $key }

journal.window.mcp.owner.diagnostic.permission.lock = tidak dapat mengunci penyimpanan izin: { $error }

journal.window.mcp.owner.diagnostic.permission.malformed = format izin salah di { $path }: { $reason }

journal.window.mcp.owner.diagnostic.permission.read = tidak dapat membaca izin di { $path }: { $error }

journal.window.mcp.owner.diagnostic.permission.unsupported.schema = versi skema tidak didukung { $schema } di { $path }

journal.window.mcp.owner.diagnostic.permission.write = tidak dapat menulis izin: { $error }

journal.window.mcp.owner.diagnostic.token.directory = tidak dapat menyiapkan direktori token { $literal_mcp }: { $error }

journal.window.mcp.owner.diagnostic.token.duplicate.label = token Bearer sudah ada untuk label { $label }

journal.window.mcp.owner.diagnostic.token.invalid.label = label token tidak valid: { $error }

journal.window.mcp.owner.diagnostic.token.invalid.token = token Bearer tidak valid

journal.window.mcp.owner.diagnostic.token.lock = tidak dapat mengunci penyimpanan token { $literal_mcp }: { $error }

journal.window.mcp.owner.diagnostic.token.malformed = format penyimpanan token { $literal_mcp } salah: { $path }

journal.window.mcp.owner.diagnostic.token.not.found = tidak ada token Bearer untuk label { $label }

journal.window.mcp.owner.diagnostic.token.randomness = tidak dapat memperoleh nilai acak token Bearer yang lengkap

journal.window.mcp.owner.diagnostic.token.read = tidak dapat membaca { $path }: { $error }

journal.window.mcp.owner.diagnostic.token.unsupported.schema = penyimpanan token { $literal_mcp } memiliki skema yang tidak didukung { $schema }: { $path }

journal.window.mcp.owner.diagnostic.token.write = tidak dapat menulis penyimpanan token { $literal_mcp }: { $error }

journal.window.more.agents.count = { $quantity ->
       *[other] { $count } terhubung
    }

journal.window.more.coverage.start = sejak { $date }

journal.window.more.dock.pins = bilah bawah menampilkan dua tampilan yang pertama disematkan.

journal.window.more.entities.count = { $quantity ->
       *[other] { $count } disimpan
    }

journal.window.more.field.label.filter.views = filter tampilan

journal.window.more.field.placeholder.type.to.filter.views = ketik untuk memfilter tampilan

journal.window.more.group.runs = pengoperasian

journal.window.more.group.shape = penataan

journal.window.more.imports.count = { $quantity ->
       *[other] { $count } impor
    }

journal.window.more.items.count = { $quantity ->
       *[other] { $count } item
    }

journal.window.more.page.heading.more = lainnya

journal.window.more.pin.status.action.pin = { $view ->
        [agents] sematkan agen ke bilah samping
        [activities] sematkan aktivitas ke bilah samping
        [backup] sematkan cadangan ke bilah samping
        [body] sematkan tampilan data tubuh ke bilah samping
        [curation] sematkan saran ke bilah samping
        [entities] sematkan entitas ke bilah samping
        [health] sematkan status ke bilah samping
        [home] sematkan hari ini ke bilah samping
        [import] sematkan impor ke bilah samping
        [map] sematkan peta ke bilah samping
        [more] sematkan lainnya ke bilah samping
        [network] sematkan jaringan ke bilah samping
        [search] sematkan pencarian ke bilah samping
        [settings] sematkan pengaturan ke bilah samping
        [sources] sematkan sumber ke bilah samping
        [speakers] sematkan pembicara ke bilah samping
        [stats] sematkan statistik ke bilah samping
        [support] sematkan dukungan ke bilah samping
        [thinking] sematkan pemikiran ke bilah samping
        [transcripts] sematkan transkrip ke bilah samping
        [year] sematkan tahun ke bilah samping
       *[other] sematkan { $view_name } ke bilah samping
    }

journal.window.more.pin.status.action.unpin = { $view ->
        [agents] lepas sematan agen dari bilah samping
        [activities] lepas sematan aktivitas dari bilah samping
        [backup] lepas sematan cadangan dari bilah samping
        [body] lepas sematan tampilan data tubuh dari bilah samping
        [curation] lepas sematan saran dari bilah samping
        [entities] lepas sematan entitas dari bilah samping
        [health] lepas sematan status dari bilah samping
        [home] lepas sematan hari ini dari bilah samping
        [import] lepas sematan impor dari bilah samping
        [map] lepas sematan peta dari bilah samping
        [more] lepas sematan lainnya dari bilah samping
        [network] lepas sematan jaringan dari bilah samping
        [search] lepas sematan pencarian dari bilah samping
        [settings] lepas sematan pengaturan dari bilah samping
        [sources] lepas sematan sumber dari bilah samping
        [speakers] lepas sematan pembicara dari bilah samping
        [stats] lepas sematan statistik dari bilah samping
        [support] lepas sematan dukungan dari bilah samping
        [thinking] lepas sematan pemikiran dari bilah samping
        [transcripts] lepas sematan transkrip dari bilah samping
        [year] lepas sematan tahun dari bilah samping
       *[other] lepas sematan { $view_name } dari bilah samping
    }

journal.window.more.review.count = { $quantity ->
       *[other] { $count } untuk ditinjau
    }

journal.window.more.suggestions.pending = { $count }{ $slot1 }untuk ditinjau

journal.window.more.text.no.devices.yet = belum ada perangkat

journal.window.more.text.none.yet = belum ada

journal.window.more.text.not.set.up.yet = belum disiapkan

journal.window.more.text.nothing.to.review = tidak ada yang perlu ditinjau

journal.window.more.text.nothing.yet = belum ada

journal.window.more.tiles.state.counts = { $quantity ->
       *[other] { $count } petak
    }

journal.window.more.tiles.state.empty = belum ada

journal.window.more.tiles.state.suggested = { $quantity ->
       *[other] { $count } menunggu
    }

journal.window.more.tiles.state.updates = { $quantity ->
       *[other] { $count } pembaruan
    }

journal.window.more.tooltip.always.in.the.side.rail = selalu di bilah samping

journal.window.more.unfinished.heading = lanjutkan dari tempat Anda berhenti

journal.window.more.unfinished.position = { $at } dari { $of }

journal.window.more.visible.text.couldn.t.save.that.try.again = tidak dapat menyimpannya. coba lagi.

journal.window.more.visible.text.every.view.your.journal.has.what = setiap tampilan di jurnal Anda: apa yang ditampilkan masing-masing, dan dari mana isinya berasal.

journal.window.more.visible.text.no.views.match.that = tidak ada tampilan yang cocok.

journal.window.more.window.explanation.fix.and.tidy.what.it.keeps = perbaiki dan rapikan apa yang disimpannya

journal.window.more.window.explanation.set.it.up.and.keep.it = siapkan dan jaga agar tetap berjalan

journal.window.more.window.explanation.what.your.journal.keeps = apa yang disimpan jurnal Anda

journal.window.more.window.explanation.your.days.as.your.journal.holds = hari-hari Anda, sebagaimana disimpan jurnal Anda

journal.window.speakers.accessible.name.apply.assignment = terapkan penetapan

journal.window.speakers.accessible.name.apply.correction = terapkan koreksi

journal.window.speakers.accessible.name.assign.speaker = tetapkan pembicara

journal.window.speakers.accessible.name.correct.attribution = koreksi atribusi

journal.window.speakers.accessible.name.dismiss = tutup

journal.window.speakers.accessible.name.find.a.voice.by.name = cari suara berdasarkan nama

journal.window.speakers.accessible.name.segments = segmen

journal.window.speakers.accessible.name.sort.voices = urutkan suara

journal.window.speakers.attribution.attribution.response.a.required.field.is.missing = ada kolom wajib yang belum diisi.

journal.window.speakers.attribution.attribution.response.detail.attribution.is.not.medium.confidence = tingkat keyakinan atribusi bukan sedang

journal.window.speakers.attribution.attribution.response.detail.choose.two.different.speakers = Pilih dua pembicara yang berbeda.

journal.window.speakers.attribution.attribution.response.detail.entity.speaker.is.hidden = Entitas '{ $speaker }' disembunyikan

journal.window.speakers.attribution.attribution.response.detail.entity.speaker.is.not.a.person = Entitas '{ $speaker }' bukan Orang. Pilih Orang yang sudah ada dan tidak disembunyikan.

journal.window.speakers.attribution.attribution.response.detail.entity.speaker.not.found = Entitas '{ $speaker }' tidak ditemukan

journal.window.speakers.attribution.attribution.response.detail.invalid.day.format = Format tanggal tidak valid

journal.window.speakers.attribution.attribution.response.detail.invalid.segment.key.or.stream = Kunci segmen atau aliran tidak valid

journal.window.speakers.attribution.attribution.response.detail.invalid.stream = Aliran tidak valid

journal.window.speakers.attribution.attribution.response.detail.invalid.stream.layout = Tata letak aliran tidak valid

journal.window.speakers.attribution.attribution.response.detail.missing.required.fields = Kolom wajib belum diisi

journal.window.speakers.attribution.attribution.response.detail.no.data.provided = Tidak ada data yang diberikan

journal.window.speakers.attribution.attribution.response.detail.no.speaker.labels.found = Label pembicara tidak ditemukan

journal.window.speakers.attribution.attribution.response.detail.pick.a.different.sentence.with.an = Pilih kalimat lain yang memiliki representasi vektor.

journal.window.speakers.attribution.attribution.response.detail.pick.a.sentence.without.a.speaker = Pilih kalimat tanpa pembicara.

journal.window.speakers.attribution.attribution.response.detail.regex.input.was.not.a.string = input regex bukan string

journal.window.speakers.attribution.attribution.response.detail.request.body.must.be.a.json = isi permintaan harus berupa objek JSON

journal.window.speakers.attribution.attribution.response.detail.sentence.embedding.not.found = Representasi vektor kalimat tidak ditemukan

journal.window.speakers.attribution.attribution.response.detail.sentence.has.no.speaker.assignment.yet = kalimat belum memiliki penetapan pembicara

journal.window.speakers.attribution.attribution.response.detail.sentence.not.found.in.labels = Kalimat tidak ditemukan di label

journal.window.speakers.attribution.attribution.response.detail.source.was.not.a.string = source bukan string

journal.window.speakers.attribution.attribution.response.detail.unknown.owner.contamination.reason.reason = alasan suara Anda tercampur tidak dikenal:{ $slot1 }{ $reason }

journal.window.speakers.attribution.attribution.response.detail.use.a.valid.day.stream.and = Gunakan tanggal, aliran, dan segmen yang valid, lalu pilih satu kalimat.

journal.window.speakers.attribution.attribution.response.detail.use.one.file.name.without.a = gunakan satu nama file, tanpa jalur

journal.window.speakers.attribution.attribution.response.one.of.those.values.couldn.t = salah satu nilai itu tidak dapat dipakai.

journal.window.speakers.attribution.attribution.response.source.name.is.invalid = nama sumber tidak valid.

journal.window.speakers.attribution.attribution.response.that.change.couldn.t.be.applied = perubahan itu tidak dapat diterapkan karena kalimat tidak berada pada status yang tepat.

journal.window.speakers.attribution.attribution.response.that.day.couldn.t.be.used = hari itu tidak dapat dipakai.

journal.window.speakers.attribution.attribution.response.that.json.request.couldn.t.be = permintaan JSON itu tidak dapat dibaca.

journal.window.speakers.attribution.attribution.response.that.request.didn.t.finish = permintaan itu tidak selesai.

journal.window.speakers.attribution.attribution.response.that.request.had.no.data.in = permintaan itu tidak berisi data.

journal.window.speakers.attribution.attribution.response.that.segment.or.stream.couldn.t = segmen atau aliran itu tidak dapat dipakai.

journal.window.speakers.attribution.attribution.response.that.sentence.couldn.t.be.found = kalimat itu tidak dapat ditemukan. coba segarkan halaman.

journal.window.speakers.attribution.attribution.response.that.speaker.command.can.t.run = perintah pembicara itu tidak dapat berjalan sampai suara Anda sebagai pemilik disiapkan.

journal.window.speakers.attribution.attribution.response.that.speaker.command.couldn.t.run = perintah pembicara itu tidak dapat berjalan karena identitas pemilik yang dikonfigurasi perlu perhatian.

journal.window.speakers.attribution.attribution.response.that.speaker.command.didn.t.finish = perintah pembicara itu tidak selesai.

journal.window.speakers.attribution.attribution.response.that.speaker.couldn.t.be.found = pembicara itu tidak dapat ditemukan.

journal.window.speakers.attribution.attribution.response.that.speaker.couldn.t.be.used = pembicara itu tidak dapat dipakai karena disembunyikan.

journal.window.speakers.attribution.attribution.response.that.speaker.couldn.t.be.used.variant2 = pembicara itu tidak dapat dipakai karena bukan orang.

journal.window.speakers.attribution.attribution.response.that.speaker.review.couldn.t.be = tinjauan pembicara itu tidak dapat dimuat.

journal.window.speakers.attribution.attribution.response.that.voice.couldn.t.be.saved = suara itu tidak dapat disimpan karena terdengar terlalu mirip dengan suara Anda.

journal.window.speakers.attribution.attribution.response.that.voice.couldn.t.be.saved.variant2 = suara itu tidak dapat disimpan karena referensi suara Anda sebagai pemilik perlu perhatian.

journal.window.speakers.attribution.attribution.response.that.voice.couldn.t.be.updated = suara itu tidak dapat diperbarui saat ini karena sedang sibuk. coba lagi sebentar lagi.

journal.window.speakers.attribution.attribution.response.those.speaker.attributions.couldn.t.be = atribusi pembicara tersebut tidak dapat diperbarui saat ini karena sedang sibuk. coba lagi sebentar lagi.

journal.window.speakers.button.label.all = semua

journal.window.speakers.button.label.confirm = konfirmasi ✓

journal.window.speakers.button.label.corrections = koreksi

journal.window.speakers.button.label.load.more.segments = muat lebih banyak segmen

journal.window.speakers.button.label.look.for.new.voices = cari suara tanpa nama

journal.window.speakers.button.label.needs.review = perlu ditinjau

journal.window.speakers.button.label.show.sentences.and.details = tampilkan kalimat dan detail

journal.window.speakers.cli.owner.candidate.guidance = Konfirmasikan kandidat ini jika ini adalah suara Anda.

journal.window.speakers.cli.suggest.candidate.pair = Pasangan kandidat pembicara: kemiripan { $similarity } ({ $source_intervals } vs { $target_intervals } interval)

journal.window.speakers.cli.suggest.empty = Tidak ada saran kurasi pembicara yang ditemukan.

journal.window.speakers.cli.suggest.import.linkable = { $meetings_quantity ->
   *[other]
        siap dikaitkan: { $name } ({ $entity_id }), disebutkan dalam { $meetings } rapat
          hari: { $days }
}

journal.window.speakers.cli.suggest.low.confidence = Tinjauan keyakinan rendah: { $day }/{ $segment_key } — { $medium } dari { $total } label dengan keyakinan sedang/belum terselesaikan

journal.window.speakers.confidence.accessible = { $confidence ->
    [high] keyakinan tinggi
   *[medium] keyakinan sedang
}

journal.window.speakers.confidence.label = { $confidence ->
    [high] tinggi
   *[medium] sedang
}

journal.window.speakers.copy.action.not.now = jangan sekarang

journal.window.speakers.copy.action.retry = coba lagi

journal.window.speakers.copy.action.set.aside = sisihkan

journal.window.speakers.copy.action.who.is.this = siapa ini?

journal.window.speakers.copy.anchor = di jurnal Anda

journal.window.speakers.copy.anchor.has.voice = di jurnal Anda · suara orang itu sudah ada di sana

journal.window.speakers.copy.check.name.error = tidak dapat memeriksa nama ini. coba lagi.

journal.window.speakers.copy.correct.scope = baris ini sudah diperbaiki.

journal.window.speakers.copy.discovery.error = tidak dapat mencari suara tanpa nama saat ini.

journal.window.speakers.copy.exit.not.person = bukan orang

journal.window.speakers.copy.exit.off.list = keluarkan suara ini dari daftar

journal.window.speakers.copy.filter.by.prefix = memfilter berdasarkan:

journal.window.speakers.copy.filter.no.segments.today = tidak ada segmen untuk pembicara ini pada tanggal ini

journal.window.speakers.copy.grid.activity.one = segmen, tidak ada yang perlu ditinjau

journal.window.speakers.copy.grid.activity.other = segmen, tidak ada yang perlu ditinjau

journal.window.speakers.copy.grid.body = hari ketika beberapa baris masih perlu diberi nama atau diperiksa

journal.window.speakers.copy.grid.title = segmen untuk ditinjau

journal.window.speakers.copy.grid.unit.none = hari tenang

journal.window.speakers.copy.grid.unit.one = segmen untuk ditinjau

journal.window.speakers.copy.grid.unit.other = segmen untuk ditinjau

journal.window.speakers.copy.keep.separate.confirm = ya, orang baru

journal.window.speakers.copy.load.error = tidak dapat memuat suara ini. coba lagi.

journal.window.speakers.copy.near.match.band = sudah ada di jurnal Anda?

journal.window.speakers.copy.not.person.off.list.done = baik, bukan orang. suara ini sudah dikeluarkan dari daftar, dan akan kembali jika muncul jauh lebih sering.

journal.window.speakers.copy.off.list.done = suara ini sudah dikeluarkan dari daftar, dan akan kembali jika muncul jauh lebih sering.

journal.window.speakers.copy.overview.card.last.heard.prefix = terakhir di jurnal Anda

journal.window.speakers.copy.overview.card.samples.label = sampel

journal.window.speakers.copy.overview.card.segments.label = segmen

journal.window.speakers.copy.overview.card.streams.prefix = aliran

journal.window.speakers.copy.overview.cohesion.labels.item1 = belajar

journal.window.speakers.copy.overview.cohesion.labels.item2 = awal

journal.window.speakers.copy.overview.cohesion.labels.item3 = membaik

journal.window.speakers.copy.overview.cohesion.labels.item4 = bagus

journal.window.speakers.copy.overview.cohesion.labels.item5 = kuat

journal.window.speakers.copy.overview.cohesion.labels.item6 = stabil

journal.window.speakers.copy.overview.cohesion.unmeasured = belum diukur

journal.window.speakers.copy.overview.known.voices.empty = belum ada suara orang lain yang dipelajari. setelah suara yang sama muncul di beberapa segmen, orang itu akan muncul di sini. Anda juga dapat memberi tag suara secara manual di segmen mana pun.

journal.window.speakers.copy.overview.known.voices.header = suara yang dikenal

journal.window.speakers.copy.overview.known.voices.quality.hint = titik-titik menunjukkan seberapa mirip bunyi sampel yang disimpan.

journal.window.speakers.copy.overview.known.voices.sorts.item1 = terbaru

journal.window.speakers.copy.overview.known.voices.sorts.item2 = sampel terbanyak

journal.window.speakers.copy.overview.known.voices.sorts.item3 = alfabetis

journal.window.speakers.copy.overview.new.voices.header = suara tanpa nama

journal.window.speakers.copy.overview.owner.build.from.tags.label = simpan suara saya

journal.window.speakers.copy.overview.owner.built.prefix = dibuat

journal.window.speakers.copy.overview.owner.built.unknown = tidak diketahui

journal.window.speakers.copy.overview.owner.cohesion.label = konsistensi

journal.window.speakers.copy.overview.owner.help.label = ajarkan jurnal mengenali suara saya

journal.window.speakers.copy.overview.owner.progress.unknown = progres belajar tidak tersedia

journal.window.speakers.copy.overview.owner.refreshed.prefix = disegarkan

journal.window.speakers.copy.overview.owner.samples.cap.suffix = (batas sampel)

journal.window.speakers.copy.overview.owner.samples.label = sampel suara

journal.window.speakers.copy.overview.owner.status.error = tidak dapat memuat status suara

journal.window.speakers.copy.overview.owner.streams.label = tempat suara ini muncul

journal.window.speakers.copy.overview.owner.streams.unknown = belum diketahui

journal.window.speakers.copy.overview.quality.error.heading = tidak dapat memuat kualitas suara

journal.window.speakers.copy.overview.quality.header = kualitas suara

journal.window.speakers.copy.overview.quality.high.label = bernama

journal.window.speakers.copy.overview.quality.medium.label = nama disarankan, perlu diperiksa

journal.window.speakers.copy.overview.quality.prebootstrap = suara Anda masih dipelajari

journal.window.speakers.copy.overview.quality.unlabeled.label = belum ada nama

journal.window.speakers.copy.overview.quality.unreadable.warning = beberapa file pembicara lokal tidak dapat dibaca

journal.window.speakers.copy.overview.today.link.label = tinjauan hari ini →

journal.window.speakers.copy.overview.your.voice.confirmed = terkonfirmasi

journal.window.speakers.copy.overview.your.voice.header = suara Anda

journal.window.speakers.copy.overview.your.voice.learning = belum dikonfirmasi

journal.window.speakers.copy.owner.build.failed = tidak dapat menyimpan suara Anda. coba lagi sebentar lagi.

journal.window.speakers.copy.owner.candidate.effect = jika itu Anda, percakapan lama menampilkan baris Anda sebagai "Anda". orang dan cerita pada aktivitas dari hari ini dan 7 hari terakhir akan ditulis ulang agar cocok, sementara aktivitas yang lebih lama tetap seperti tertulis.

journal.window.speakers.copy.owner.candidate.title = apakah ini suara Anda?

journal.window.speakers.copy.owner.choose.heading = ada yang kurang tepat dengan suara tersimpan Anda?

journal.window.speakers.copy.owner.confirm.label = ya, itu saya

journal.window.speakers.copy.owner.confirmed.summary = jurnal Anda menggunakan suara tersimpan Anda untuk memberi label pada baris Anda di percakapan lama maupun baru.

journal.window.speakers.copy.owner.identity.needed = tambahkan nama Anda di Pengaturan agar jurnal Anda dapat mengetahui suara mana yang milik Anda.

journal.window.speakers.copy.owner.identity.needed.label = tambahkan nama saya

journal.window.speakers.copy.owner.not.ready.needs.more = jurnal Anda mencari suara Anda setiap hari dan menanyakannya kepada Anda saat menemukannya. Anda juga dapat mengajarkan jurnal mengenalinya sekarang.

journal.window.speakers.copy.owner.not.ready.short.or.mixed = sejauh ini ucapan Anda sebagian besar pendek atau tercampur dengan suara lain, sehingga mengajarkan jurnal mengenali suara Anda paling membantu.

journal.window.speakers.copy.owner.redo.body = tandai ucapan lebih panjang yang Anda katakan, lalu pilih "perbarui suara saya". suara tersimpan Anda hanya berubah jika baris baru cukup cocok dan lolos pemeriksaan kualitas.

journal.window.speakers.copy.owner.redo.done = suara Anda telah diperbarui

journal.window.speakers.copy.owner.redo.label = ajarkan jurnal mengenali suara saya lagi

journal.window.speakers.copy.owner.redo.not.enough = ajarkan beberapa ucapan yang lebih panjang lagi, lalu perbarui suara Anda.

journal.window.speakers.copy.owner.redo.refused = ucapan yang Anda ajarkan tidak cukup cocok dengan suara tersimpan, sehingga jurnal Anda tetap menyimpannya. jika suara orang lain yang tersimpan, atau suara Anda berubah, hapus suara tersimpan terlebih dahulu lalu ajarkan jurnal mengenali suara Anda lagi.

journal.window.speakers.copy.owner.redo.refused.quality = ucapan yang Anda ajarkan tidak lolos pemeriksaan kualitas untuk menggantikan suara tersimpan Anda, sehingga jurnal Anda tetap menyimpannya. coba lagi dengan lebih banyak baris yang lebih panjang saat hanya Anda yang berbicara.

journal.window.speakers.copy.owner.redo.refused.title = suara tersimpan Anda tidak diubah

journal.window.speakers.copy.owner.redo.save.label = perbarui suara saya

journal.window.speakers.copy.owner.redo.title = ajarkan jurnal mengenali suara Anda lagi

journal.window.speakers.copy.owner.redo.unchanged = suara Anda sudah cocok dengan yang Anda ajarkan, jadi tidak ada yang berubah.

journal.window.speakers.copy.owner.refine.desc = mengajarkan ulang akan mempertajamnya. suara tersimpan Anda hanya berubah jika yang Anda ajarkan cukup cocok dan lolos pemeriksaan kualitas.

journal.window.speakers.copy.owner.refine.title = suara tersimpan memang Anda, hanya sering terlewat

journal.window.speakers.copy.owner.reject.label = bukan, itu bukan saya

journal.window.speakers.copy.owner.relabel.done = percakapan lama kini menampilkan baris mana yang milik Anda.

journal.window.speakers.copy.owner.relabel.scope = orang dan cerita pada aktivitas dari hari ini dan 7 hari terakhir akan ditulis ulang agar cocok, sementara aktivitas yang lebih lama tetap seperti tertulis. percakapan baru menampilkan baris Anda sebagai "Anda" mulai sekarang.

journal.window.speakers.copy.owner.relabel.started = suara Anda disimpan. jurnal Anda sedang melabeli ulang percakapan lama di semua bulan sekarang, dan Anda dapat meninggalkan halaman ini.

journal.window.speakers.copy.owner.relabel.waiting = percakapan lama akan diperbarui dalam satu hari.

journal.window.speakers.copy.owner.replace.desc = hapus suara tersimpan terlebih dahulu, lalu ajarkan jurnal mengenali suara Anda. label pembicara otomatis dikosongkan sampai Anda mengajarkan jurnal mengenali suara baru.

journal.window.speakers.copy.owner.replace.title = suara orang lain tersimpan, atau Anda ingin memulai dari awal

journal.window.speakers.copy.owner.reveal.close.label = lanjutkan

journal.window.speakers.copy.owner.reveal.title = suara Anda dikonfirmasi

journal.window.speakers.copy.owner.teach.body = beri tag pada ucapan lebih panjang yang Anda katakan. setelah lolos pemeriksaan kualitas, suara Anda disimpan secara otomatis dan mulai melabeli ulang percakapan lama di semua bulan.

journal.window.speakers.copy.owner.teach.busy = pembaruan suara sedang sibuk; coba ucapan berikutnya sebentar lagi

journal.window.speakers.copy.owner.teach.empty = belum ada apa pun dari dua minggu terakhir yang siap diajarkan

journal.window.speakers.copy.owner.teach.exhausted.title = itu saja untuk saat ini

journal.window.speakers.copy.owner.teach.failed = pembaruan suara tidak selesai; coba ucapan lain sebentar lagi

journal.window.speakers.copy.owner.teach.instead.label = ajarkan jurnal mengenali suara saya saja

journal.window.speakers.copy.owner.teach.loading = mencari ucapan yang dapat diajarkan...

journal.window.speakers.copy.owner.teach.mine.label = itu saya

journal.window.speakers.copy.owner.teach.not.me.label = bukan saya

journal.window.speakers.copy.owner.teach.not.me.response = baik, lanjut

journal.window.speakers.copy.owner.teach.partial = beberapa rekaman terbaru tidak dapat disertakan

journal.window.speakers.copy.owner.teach.pause.label = jeda

journal.window.speakers.copy.owner.teach.paused = pengajaran dijeda

journal.window.speakers.copy.owner.teach.refused.title = belum siap

journal.window.speakers.copy.owner.teach.skip.label = lewati untuk saat ini

journal.window.speakers.copy.owner.teach.start.label = mulai mengajar

journal.window.speakers.copy.owner.teach.title = ajarkan jurnal mengenali suara Anda

journal.window.speakers.copy.owner.undo.cancel.label = pertahankan suara tersimpan

journal.window.speakers.copy.owner.undo.confirm.body = ini menghapus suara tersimpan untuk selamanya dan mengosongkan label pembicara otomatis di percakapan lama, termasuk milik orang lain, sampai Anda mengajarkan jurnal mengenali suara baru.

journal.window.speakers.copy.owner.undo.confirm.label = hapus suara tersimpan

journal.window.speakers.copy.owner.undo.confirm.safe = rekaman Anda, label yang Anda atur secara manual, dan suara tersimpan milik orang lain tetap utuh. begitu Anda mengajarkan jurnal mengenali suara Anda setelah ini, baris yang suaranya cocok di semua bulan akan dilabeli ulang secara otomatis.

journal.window.speakers.copy.owner.undo.confirm.title = hapus suara tersimpan Anda?

journal.window.speakers.copy.owner.undo.done = suara tersimpan sudah dihapus. ajarkan jurnal mengenali suara Anda sekarang, dan jurnal Anda akan melabeli ulang baris yang suaranya cocok di semua bulan secara otomatis.

journal.window.speakers.copy.owner.undo.failed = tidak dapat menghapus suara Anda. coba lagi sebentar lagi.

journal.window.speakers.copy.owner.undo.fold.item1 = jurnal Anda tidak akan menawarkan suara yang sudah dihapus itu secara otomatis lagi.

journal.window.speakers.copy.owner.undo.fold.item2 = nama yang ditebak dari apa yang diucapkan, tanpa suara tersimpan, tetap kosong kecuali Anda memproses ulang hari-hari itu.

journal.window.speakers.copy.owner.undo.fold.item3 = tulisan aktivitas dari hari ini dan 7 hari terakhir diperbarui sendiri; yang lebih lama tetap seperti tertulis kecuali Anda memproses ulang hari-hari itu.

journal.window.speakers.copy.owner.undo.fold.item4 = Anda tidak perlu mengekspor terlebih dahulu: tidak ada apa pun di sini yang menghapus rekaman atau transkrip, dan mengimpor ekspor akan menambah isi jurnal Anda, bukan mengembalikannya ke versi sebelumnya.

journal.window.speakers.copy.owner.undo.fold.summary = tulisan lama, nama tebakan, dan ekspor

journal.window.speakers.copy.owner.undo.hold.note = "ajarkan jurnal mengenali suara saya" siap kembali setelah proses ini selesai, dan Anda dapat meninggalkan halaman ini saat pengosongan berlangsung.

journal.window.speakers.copy.owner.undo.label = hapus suara tersimpan

journal.window.speakers.copy.owner.undo.running.heading = mengosongkan label pembicara otomatis

journal.window.speakers.copy.play.from.here.label = putar dari sini

journal.window.speakers.copy.preview.back = kembali

journal.window.speakers.copy.preview.body.fresh = di mana pun suara ini muncul, di setiap percakapan, sekarang dan seterusnya.

journal.window.speakers.copy.receipt.undo = urungkan

journal.window.speakers.copy.sample.unavailable = sampel ini tidak tersedia

journal.window.speakers.copy.sample.unverified.evidence = bukti belum terverifikasi

journal.window.speakers.copy.search.error = tidak dapat mencari orang di jurnal Anda. coba lagi.

journal.window.speakers.copy.search.label = orang lain

journal.window.speakers.copy.search.placeholder = cari orang di jurnal Anda

journal.window.speakers.copy.sheet.title = seseorang terus muncul

journal.window.speakers.copy.shelf.candidates = orang-orang ini ada di sekitar saat suara ini terdengar:

journal.window.speakers.copy.shelf.mentions = juga ada di dekatnya, dari nama yang muncul di percakapan dengan suara ini:

journal.window.speakers.copy.shelf.no.evidence = tidak ada orang lain di sekitar saat suara ini terdengar. cari orang di jurnal Anda:

journal.window.speakers.copy.this.is.me = ini saya

journal.window.speakers.copy.this.is.me.guidance = jurnal diajari mengenali suara Anda di kartu "suara Anda" pada halaman ini, terpisah dari suara orang lain.

journal.window.speakers.copy.this.is.me.jump = buka kartu suara Anda

journal.window.speakers.copy.tr.not.in.new.voices = suara ini belum ada di bawah "suara tanpa nama". suara ini perlu muncul beberapa kali lagi.

journal.window.speakers.copy.undo.done = diurungkan. suara ini kembali di bawah "suara tanpa nama".

journal.window.speakers.copy.view.voice.samples = lihat sampel suara

journal.window.speakers.day.discovery.more = { $count_quantity ->
       *[other] tampilkan { $count } lagi
    }

journal.window.speakers.day.discovery.pattern.count = { $count_quantity ->
       *[other] { $count } pola suara berulang tidak cocok dengan siapa pun yang sudah Anda beri nama. dengarkan beberapa sampel lalu beri nama.
    }

journal.window.speakers.day.discovery.unnamed.count = { $count_quantity ->
       *[other] suara tanpa nama di seluruh jurnal Anda ({ $count })
    }

journal.window.speakers.day.up = kembali ke halaman pembicara

journal.window.speakers.disclosure.label.why.not.yet = mengapa belum?

journal.window.speakers.discovery.invalid.embeddings = beberapa sampel suara dilewati karena tidak dapat dipakai.

journal.window.speakers.discovery.labels.busy = label pembicara tidak dapat diperbarui karena pembaruan lain sedang berjalan.

journal.window.speakers.discovery.not.ran = belum ada yang mencari suara tanpa nama. gunakan "cari suara tanpa nama" di atas untuk memulai.

journal.window.speakers.discovery.owner.identity.invalid = pencarian suara tanpa nama tidak dapat dimulai karena identitas pemilik yang dikonfigurasi perlu perhatian.

journal.window.speakers.discovery.owner.voice.unavailable = suara Anda perlu disiapkan sebelum pencarian suara tanpa nama dapat dimulai.

journal.window.speakers.discovery.sample.count = { $count_quantity ->
       *[other] { $count } sampel
    }

journal.window.speakers.discovery.segment.count = { $count_quantity ->
       *[other] { $count } segmen
    }

journal.window.speakers.discovery.unlabeled.count = { $count_quantity ->
       *[other] { $count } suara
    }

journal.window.speakers.discovery.unused.samples = { $samples_quantity ->
       *[other] ada sampel suara yang tidak dapat dipakai ({ $samples })
    }

journal.window.speakers.discovery.voice.changed = suara itu telah berubah sejak halaman ini dimuat. coba segarkan halaman.

journal.window.speakers.discovery.voice.not.found = suara itu tidak dapat ditemukan. coba segarkan halaman.

journal.window.speakers.discovery.voice.owner.unavailable = suara Anda sendiri perlu disiapkan terlebih dahulu, agar tidak diberi nama sebagai orang lain.

journal.window.speakers.discovery.voice.principal = suara Anda sendiri disiapkan secara terpisah, bukan di sini.

journal.window.speakers.discovery.voiceprint.busy = suara itu tidak dapat diperbarui karena pembaruan lain sedang berjalan.

journal.window.speakers.error.attribution.owner.identity.invalid = atribusi pembicara itu tidak dapat diubah karena identitas pemilik yang dikonfigurasi perlu perhatian.

journal.window.speakers.error.change.conflict = perubahan pembicara itu tidak dapat berjalan saat ini.

journal.window.speakers.error.change.not.found = perubahan pembicara itu tidak dapat ditemukan.

journal.window.speakers.error.change.one.way = memberi nama pada suara tidak dapat diurungkan.

journal.window.speakers.error.change.recoverable = perubahan pembicara itu tidak selesai. coba lagi sebentar lagi.

journal.window.speakers.error.change.repair.required = perubahan pembicara itu berhenti di tengah jalan dan belum dapat selesai.

journal.window.speakers.error.configured.owner.identity.is.not.admitted = identitas pemilik yang dikonfigurasi tidak lolos admisi

journal.window.speakers.error.embedding.too.similar.to.owner.voice.cannot.save = Representasi vektor terlalu mirip dengan suara pemilik; tidak dapat disimpan

journal.window.speakers.error.files.busy = file pembicara sedang sibuk. coba lagi sebentar lagi.

journal.window.speakers.error.invalid.day.format = Format tanggal tidak valid

journal.window.speakers.error.invalid.limit.offset.parameter = Parameter limit/offset tidak valid

journal.window.speakers.error.invalid.month.format.expected.yyyymm = Format bulan tidak valid, diharapkan YYYYMM

journal.window.speakers.error.invalid.sort.parameter = Parameter urutan tidak valid

journal.window.speakers.error.invalid.speaker.parameter = Parameter pembicara tidak valid

journal.window.speakers.error.naming.needs.request.id = ini memerlukan versi solstone yang lebih baru di komputer tempat Anda menjalankannya. perbarui solstone di sana, atau jalankan perintah lagi dengan --request-id dan nilai yang belum pernah Anda gunakan.

journal.window.speakers.error.no.transcript.found = Transkrip tidak ditemukan

journal.window.speakers.error.one.of.those.values.couldn.t.be.used = salah satu nilai itu tidak dapat dipakai.

journal.window.speakers.error.owner.confirm.identity.invalid = suara pemilik itu tidak dapat dikonfirmasi karena identitas pemilik yang dikonfigurasi perlu perhatian.

journal.window.speakers.error.owner.confirm.review.required = Konfirmasikan kandidat ini di halaman Pembicara pada browser.

journal.window.speakers.error.speaker.quality.couldn.t.be.loaded.because.your.configured.owner.identity = kualitas pembicara tidak dapat dimuat karena identitas pemilik yang dikonfigurasi perlu perhatian.

journal.window.speakers.error.status.owner.identity.invalid = status pembicara tidak dapat dimuat karena identitas pemilik yang dikonfigurasi perlu perhatian.

journal.window.speakers.error.task.conflict = tugas pembicara itu sudah berjalan dengan opsi berbeda.

journal.window.speakers.error.task.not.found = tugas pembicara itu tidak dapat ditemukan.

journal.window.speakers.error.that.day.couldn.t.be.used = hari itu tidak dapat dipakai.

journal.window.speakers.error.that.month.couldn.t.be.used = bulan itu tidak dapat dipakai.

journal.window.speakers.error.that.request.couldn.t.be.used = permintaan itu tidak dapat dipakai.

journal.window.speakers.error.that.request.didn.t.finish = permintaan itu tidak selesai.

journal.window.speakers.error.that.speaker.command.didn.t.finish = perintah pembicara itu tidak selesai.

journal.window.speakers.error.that.speaker.review.couldn.t.be.loaded = tinjauan pembicara itu tidak dapat dimuat.

journal.window.speakers.error.voice.sentence.id.must.be.an.integer = voice_sentence_id harus berupa bilangan bulat

journal.window.speakers.error.wipe.busy = jurnal Anda sedang sibuk dengan rekaman saat ini; coba lagi sebentar lagi.

journal.window.speakers.error.wipe.held = suara Anda tidak dapat dihapus permanen saat ini, jadi tidak ada yang dihapus permanen.

journal.window.speakers.error.your.owner.voice.couldn.t.be.loaded.because.your.configured.owner.identity = suara Anda sebagai pemilik tidak dapat dimuat karena identitas pemilik yang dikonfigurasi perlu perhatian.

journal.window.speakers.field.placeholder.find.a.voice.by.name = cari suara berdasarkan nama

journal.window.speakers.filter.clear = tampilkan semua pembicara

journal.window.speakers.grid.all.named.count = { $quantity ->
       *[other] { $count } segmen, tidak ada yang perlu ditinjau
    }

journal.window.speakers.grid.to.name.count = { $quantity ->
       *[other] { $count } segmen untuk ditinjau
    }

journal.window.speakers.heading.couldn.t.load.review = tidak dapat memuat tinjauan

journal.window.speakers.heading.couldn.t.load.segments = tidak dapat memuat segmen

journal.window.speakers.heading.couldn.t.load.speakers = tidak dapat memuat pembicara

journal.window.speakers.heading.named.here = diberi nama di sini

journal.window.speakers.heading.no.audio.sources = tidak ada sumber audio

journal.window.speakers.heading.no.sentences.to.review = tidak ada kalimat untuk ditinjau

journal.window.speakers.known.all.samples = { $samples_quantity ->
   *[other] semua sampel ({ $samples })
}

journal.window.speakers.known.close.player = tutup pemutar

journal.window.speakers.known.count.sample.one = { $count }{ $slot1 }sampel

journal.window.speakers.known.count.sample.other = { $count }{ $slot1 }sampel

journal.window.speakers.known.count.segment.one = { $count }{ $slot1 }segmen

journal.window.speakers.known.count.segment.other = { $count }{ $slot1 }segmen

journal.window.speakers.known.fix.lines = perbaiki siapa yang mengatakan apa

journal.window.speakers.known.inactive = tidak digunakan untuk pencocokan suara

journal.window.speakers.known.listen = dengarkan

journal.window.speakers.known.not.them.remove = bukan { $name }, keluarkan

journal.window.speakers.known.not.them.remove.unnamed = bukan orang ini, keluarkan

journal.window.speakers.known.open.recording = buka rekaman

journal.window.speakers.known.placeholder.count = { $count_quantity ->
       *[other] suara yang masih memakai nama placeholder ({ $count })
    }

journal.window.speakers.known.sample.counter = sampel { $current } dari { $total }

journal.window.speakers.known.sample.counter.capped = sampel { $current } dari { $shown } ({ $total } disimpan)

journal.window.speakers.known.sample.next = berikutnya

journal.window.speakers.known.sample.prev = sebelumnya

journal.window.speakers.known.samples.empty = tidak ada sampel suara tersimpan yang ditemukan.

journal.window.speakers.known.samples.error = tidak dapat memuat sampel suara.

journal.window.speakers.known.samples.loading = memuat sampel suara…

journal.window.speakers.known.search.empty = tidak ada suara dikenal yang cocok dengan "{ $query }"

journal.window.speakers.known.show.all.count = { $count_quantity ->
       *[other] tampilkan semua suara ({ $count })
    }

journal.window.speakers.line.picked = { $name }, belum disimpan

journal.window.speakers.line.search.hint = ketik nama untuk menemukan orang lain

journal.window.speakers.line.search.more = { $count_quantity ->
       *[other] { $count } nama lain juga cocok. terus ketik untuk mempersempit hasilnya.
    }

journal.window.speakers.media.error.file.not.found = file itu tidak tersedia.

journal.window.speakers.media.error.invalid.path = jalur itu tidak dapat dipakai.

journal.window.speakers.named.line.count = { $count_quantity ->
       *[other] { $count } baris
    }

journal.window.speakers.notice.couldn.t.load.voice.samples = tidak dapat memuat sampel suara.

journal.window.speakers.option.label.assign = tetapkan…

journal.window.speakers.option.label.correct = koreksi…

journal.window.speakers.owner.cooldown.until.day = suara itu tidak akan ditawarkan lagi. jurnal Anda akan mencari suara Anda lagi setelah { $retry_day }, atau Anda dapat mengajarkan jurnal mengenalinya sekarang.

journal.window.speakers.owner.line.labels.error.entity.store.unreadable = entitas jurnal tidak dapat dibaca: { $detail }

journal.window.speakers.owner.line.labels.error.file.unreadable = label baris pemilik segmen tidak dapat dibaca: { $detail }

journal.window.speakers.owner.line.labels.error.line.id.mismatch = baris { $sentence_id } dari { $audio_source } disimpan dengan ID kalimat { $stored }, bukan nomor barisnya

journal.window.speakers.owner.line.labels.error.line.not.found = baris { $sentence_id } bukan baris dari { $audio_source }

journal.window.speakers.owner.line.labels.error.lock = label baris pemilik sedang sibuk: { $detail }

journal.window.speakers.owner.line.labels.error.merge.recovery.pending = penggabungan entitas yang terputus sedang menunggu dipulihkan

journal.window.speakers.owner.line.labels.error.no.lines = tidak ada baris yang disebutkan

journal.window.speakers.owner.line.labels.error.not.a.person = { $id } bukan orang

journal.window.speakers.owner.line.labels.error.owner.not.admitted = identitas pemilik jurnal belum dipastikan

journal.window.speakers.owner.line.labels.error.person.hidden = orang { $id } disembunyikan

journal.window.speakers.owner.line.labels.error.person.merged = { $id } digabung ke dalam { $successor }

journal.window.speakers.owner.line.labels.error.person.not.found = orang { $id } tidak ditemukan

journal.window.speakers.owner.line.labels.error.segment.unavailable = segmen tidak dapat menerima label baris pemilik: { $detail }

journal.window.speakers.owner.line.labels.error.source.unsupported = tampilan transkrip segmen tidak sepakat mengenai satu sumber audio (label: { $labelled }, halaman transkrip: { $transcript_page })

journal.window.speakers.owner.line.labels.error.write = label baris pemilik tidak dapat ditulis: { $detail }

journal.window.speakers.owner.line.labels.error.wrong.source = baris dari { $requested } tidak dapat diberi label; sumber berlabel segmen adalah { $labelled }

journal.window.speakers.owner.recordings.audio.count = { $recordings_quantity ->
       *[other] { $recordings } rekaman beraudio sejauh ini
    }

journal.window.speakers.owner.redo.progress.note = { $required_quantity ->
       *[other] setelah ada { $required } ucapan yang lebih panjang, pilih "perbarui suara saya". suara tersimpan Anda hanya berubah jika baris baru cukup cocok dan lolos pemeriksaan kualitas.
    }

journal.window.speakers.owner.relabel.incomplete = { $count_quantity ->
       *[other] percakapan lama sudah diperbarui, kecuali { $count } rekaman yang tidak dapat diperbarui.
    }

journal.window.speakers.owner.relabel.progress = { $completed_quantity ->
       *[other] memperbarui percakapan lama: { $completed } dari { $total_quantity ->
           *[other] { $total } rekaman
        }
    }

journal.window.speakers.owner.relabel.undo.progress = { $completed_quantity ->
       *[other] mengosongkan label pembicara otomatis: { $completed } dari { $total_quantity ->
           *[other] { $total } rekaman diperbarui
        }
    }

journal.window.speakers.owner.reveal.evidence.standard = bukti standar

journal.window.speakers.owner.reveal.evidence.strong = bukti kuat

journal.window.speakers.owner.reveal.stream.count = { $streams_quantity ->
       *[other] muncul di { $streams } tempat
    }

journal.window.speakers.owner.status.error = tidak dapat memuat status pemilik: { $detail }

journal.window.speakers.owner.teach.progress.note = { $required_quantity ->
       *[other] beri tag pada { $required } ucapan lebih panjang yang Anda katakan. setelah lolos pemeriksaan kualitas, suara Anda disimpan secara otomatis dan mulai melabeli ulang percakapan lama di semua bulan.
    }

journal.window.speakers.owner.teaching.exhausted.progress = { $statements_quantity ->
       *[other] { $statements } dari { $required_quantity ->
           *[other] { $required } ucapan yang lebih panjang
        } diajarkan
    }

journal.window.speakers.owner.teaching.progress = { $statements_quantity ->
       *[other] { $statements } dari { $required_quantity ->
           *[other] { $required } ucapan yang lebih panjang
        }
    }

journal.window.speakers.owner.teaching.statements = { $statements_quantity ->
       *[other] { $statements } ucapan diajarkan
    }

journal.window.speakers.owner.voice.sample.count = { $statements_quantity ->
       *[other] suara ini ada di { $statements } ucapan di jurnal Anda. putar sampelnya sebelum Anda memutuskan.
    }

journal.window.speakers.owner.write.owner.voice.error.detail.audio.sha256.must.be.a.non = audio_sha256 harus berupa hash heksadesimal yang tidak kosong

journal.window.speakers.owner.write.owner.voice.error.detail.awareness.state.is.not.candidate = Status kesadaran konteks bukan kandidat

journal.window.speakers.owner.write.owner.voice.error.detail.candidate.version.mismatch.or.stale.generation = Versi kandidat tidak cocok atau generasi usang

journal.window.speakers.owner.write.owner.voice.error.detail.configured.owner.identity.is.not.admitted = identitas pemilik yang dikonfigurasi tidak lolos admisi

journal.window.speakers.owner.write.owner.voice.error.detail.invalid.day.format = Format tanggal tidak valid

journal.window.speakers.owner.write.owner.voice.error.detail.invalid.segment.key = Kunci segmen tidak valid

journal.window.speakers.owner.write.owner.voice.error.detail.missing.required.fields = Kolom wajib belum diisi

journal.window.speakers.owner.write.owner.voice.error.detail.no.candidate.available = Tidak ada kandidat yang tersedia

journal.window.speakers.owner.write.owner.voice.error.detail.no.data.provided = Tidak ada data yang diberikan

journal.window.speakers.owner.write.owner.voice.error.detail.no.owner.voice.is.saved = Tidak ada suara pemilik yang tersimpan

journal.window.speakers.owner.write.owner.voice.error.detail.owner.build.failed = pembuatan suara pemilik gagal

journal.window.speakers.owner.write.owner.voice.error.detail.request.body.must.be.a.json = isi permintaan harus berupa objek JSON

journal.window.speakers.owner.write.owner.voice.error.detail.sample.hash.verification.failed = Verifikasi hash sampel gagal

journal.window.speakers.owner.write.owner.voice.error.detail.sample.not.found.in.active.candidate = Sampel tidak ditemukan di sampel kandidat yang aktif

journal.window.speakers.owner.write.owner.voice.error.detail.use.one.file.name.without.a = gunakan satu nama file, tanpa jalur

journal.window.speakers.owner.write.owner.voice.guidance.owner.centroid.already.exists.run.solstone = Sentroid pemilik sudah ada. Jalankan { $slot1 } untuk menyegarkannya dari tag manual saat ini.

journal.window.speakers.owner.write.owner.voice.response.a.required.field.is.missing = ada kolom wajib yang belum diisi.

journal.window.speakers.owner.write.owner.voice.response.source.name.is.invalid = nama sumber tidak valid.

journal.window.speakers.owner.write.owner.voice.response.that.day.couldn.t.be.used = hari itu tidak dapat dipakai.

journal.window.speakers.owner.write.owner.voice.response.that.json.request.couldn.t.be = permintaan JSON itu tidak dapat dibaca.

journal.window.speakers.owner.write.owner.voice.response.that.person.couldn.t.be.found = orang itu tidak dapat ditemukan.

journal.window.speakers.owner.write.owner.voice.response.that.request.had.no.data.in = permintaan itu tidak berisi data.

journal.window.speakers.owner.write.owner.voice.response.that.segment.or.stream.couldn.t = segmen atau aliran itu tidak dapat dipakai.

journal.window.speakers.owner.write.owner.voice.response.that.speaker.candidate.is.no.longer = saran pembicara itu sudah usang.

journal.window.speakers.owner.write.owner.voice.response.that.speaker.command.couldn.t.run = perintah pembicara itu tidak dapat berjalan karena identitas pemilik yang dikonfigurasi perlu perhatian.

journal.window.speakers.owner.write.owner.voice.response.that.speaker.command.didn.t.finish = perintah pembicara itu tidak selesai.

journal.window.speakers.owner.write.owner.voice.response.that.speaker.review.couldn.t.be = tinjauan pembicara itu tidak dapat dimuat.

journal.window.speakers.owner.write.owner.voice.response.that.speaker.sample.could.not.be = sampel pembicara itu tidak dapat diverifikasi terhadap bukti di disk.

journal.window.speakers.owner.write.owner.voice.response.that.speaker.sample.does.not.have = sampel pembicara itu tidak memiliki hash bukti yang valid.

journal.window.speakers.owner.write.owner.voice.response.that.speaker.sample.has.unverified.audio = sampel pembicara itu memiliki bukti audio yang belum terverifikasi.

journal.window.speakers.owner.write.owner.voice.response.that.speaker.sample.is.not.part = sampel pembicara itu bukan bagian dari kandidat yang aktif.

journal.window.speakers.owner.write.owner.voice.response.that.voice.couldn.t.be.updated = suara itu tidak dapat diperbarui saat ini karena sedang sibuk. coba lagi sebentar lagi.

journal.window.speakers.owner.write.owner.voice.response.there.s.no.saved.voice.to = tidak ada suara tersimpan untuk diurungkan.

journal.window.speakers.quality.details = detail

journal.window.speakers.quality.progress.statements = { $count_quantity ->
       *[other] { $count } ucapan yang lebih panjang
    }

journal.window.speakers.quality.segments.aside = { $count_quantity ->
       *[other] { $count } segmen disisihkan untuk saat ini.
    }

journal.window.speakers.quality.segments.unchecked = { $count_quantity ->
       *[other] { $count } segmen belum diperiksa namanya.
    }

journal.window.speakers.quality.sentence.named = { $named_quantity ->
       *[other] dalam { $days_quantity ->
           *[other] { $days } hari
        } terakhir, { $named } dari { $total_quantity ->
           *[other] { $total } baris
        } memiliki nama. tidak ada saran nama yang perlu diperiksa.
    }

journal.window.speakers.quality.sentence.none = { $days_quantity ->
       *[other] tidak ada baris untuk diberi nama dalam { $days } hari terakhir.
    }

journal.window.speakers.quality.sentence.review = { $named_quantity ->
       *[other] dalam { $days_quantity ->
           *[other] { $days } hari
        } terakhir, { $named } dari { $total_quantity ->
           *[other] { $total } baris
        } memiliki nama dan { $review_quantity ->
           *[other] { $review } perlu diperiksa
        }.
    }

journal.window.speakers.sample.ordinal = sampel { $sample_number }

journal.window.speakers.section.heading.ready.to.review = siap ditinjau

journal.window.speakers.segment.lines.named = { $total_quantity ->
       *[other] { $named } dari { $total } baris diberi nama
    }

journal.window.speakers.segment.meeting.matching.prompt = { $count_quantity ->
       *[other] rapat ini memiliki { $count } pembicara bernama, tetapi suaranya belum dapat dicocokkan. menetapkan beberapa kalimat saja akan meningkatkan pencocokan suara untuk rapat mendatang.
    }

journal.window.speakers.segment.review.badge = { $quantity ->
       *[other] { $count } untuk ditinjau
    }

journal.window.speakers.segment.speaker.count = { $count_quantity ->
       *[other] { $count } pembicara
    }

journal.window.speakers.segment.speakers = { $speakers_quantity ->
       *[other] { $start_time } sampai { $end_time }, { $speakers } pembicara
    }

journal.window.speakers.segment.speakers.and.review = { $speakers_quantity ->
       *[other] { $start_time } sampai { $end_time }, { $speakers } pembicara, { $review_quantity ->
           *[other] { $needs_review } untuk ditinjau
        }
    }

journal.window.speakers.segment.times = { $start_time } – { $end_time }

journal.window.speakers.segment.visible.total = { $visible_quantity ->
       *[other] { $visible } dari { $total_quantity ->
           *[other] { $total }
        }
    }

journal.window.speakers.segments.show.more = { $shown_quantity ->
       *[other] muat lebih banyak segmen ({ $shown } dari { $total_quantity ->
           *[other] { $total }
        })
    }

journal.window.speakers.sentences.visible.range = { $shown_quantity ->
       *[other] kalimat ({ $shown } dari { $total_quantity ->
           *[other] { $total }
        })
    }

journal.window.speakers.status.text.no.name.yet = belum ada nama

journal.window.speakers.status.text.no.transcript = (tidak ada transkrip)

journal.window.speakers.status.text.not.yet.named = suara tanpa nama

journal.window.speakers.status.text.play.from.here = putar dari sini

journal.window.speakers.status.text.set.aside = sisihkan

journal.window.speakers.status.text.this.sample.isn.t.available = sampel ini tidak tersedia

journal.window.speakers.status.text.try.again = coba lagi

journal.window.speakers.status.text.unverified.evidence = bukti belum terverifikasi

journal.window.speakers.text.loading.known.voices = memuat suara yang dikenal…

journal.window.speakers.text.loading.voice.quality = memuat kualitas suara…

journal.window.speakers.text.loading.your.voice = memuat suara Anda…

journal.window.speakers.tooltip.back.s = mundur 5 dtk

journal.window.speakers.tooltip.playback.speed = kecepatan pemutaran

journal.window.speakers.visible.text.couldn.t.load.audio.the.file = tidak dapat memuat audio. file mungkin hilang atau dalam format yang tidak didukung

journal.window.speakers.visible.text.couldn.t.load.this.audio = tidak dapat memuat audio ini

journal.window.speakers.visible.text.loading = memuat…

journal.window.speakers.visible.text.loading.new.voices = memuat suara tanpa nama…

journal.window.speakers.visible.text.needs.review = perlu ditinjau

journal.window.speakers.visible.text.no.audio.file.available = tidak ada file audio yang tersedia

journal.window.speakers.visible.text.no.sentences.match.this.filter = tidak ada kalimat yang cocok dengan filter ini

journal.window.speakers.visible.text.not.yet.identified = belum diidentifikasi

journal.window.speakers.visible.text.owner.voiceprint = Sidik suara pemilik

journal.window.speakers.visible.text.select.a.segment.from.the.list = pilih segmen dari daftar untuk meninjau penetapan pembicara

journal.window.speakers.visible.text.speakers.haven.t.been.identified.yet = pembicara belum diidentifikasi. tetapkan beberapa kalimat untuk meningkatkan pencocokan suara.

journal.window.speakers.visible.text.unassigned = belum ditetapkan

journal.window.speakers.visible.text.unknown.speaker = suara tanpa nama

journal.window.speakers.voice.analysis.error = tidak dapat menganalisis pola suara: { $detail }

journal.window.speakers.who.conversations = { $count_quantity ->
   *[other] suara ini muncul di { $count } percakapan. memberi nama pada suara ini membantu jurnal Anda mengenalinya lagi.
}

journal.window.speakers.who.create.named.person = tambahkan "{ $person_name }" sebagai orang baru

journal.window.speakers.who.evidence.meeting.notes = { $count_quantity ->
       *[other] di catatan rapat Anda pada { $count } dari hari-hari itu
    }

journal.window.speakers.who.evidence.on.screen = { $count_quantity ->
       *[other] di layar dalam { $count } dari percakapan ini
    }

journal.window.speakers.who.identify.confirm.first.name = ya, ini { $first_name }

journal.window.speakers.who.identify.preview.existing.voice = { $person_name } sudah memiliki suara di jurnal Anda. suara ini akan disimpan sebagai variasi lain suaranya.

journal.window.speakers.who.identify.preview.heading = suara ini menjadi { $person_name }

journal.window.speakers.who.identify.receipt.conversations = setiap percakapan dengan suara ini kini menampilkan { $person_name }.

journal.window.speakers.who.identify.receipt.heading = suara { $person_name } kini ada di jurnal Anda

journal.window.speakers.who.keep.separate.decline = bukan, itu { $person_name }

journal.window.speakers.who.keep.separate.heading = berbeda dari { $person_name }?

journal.window.speakers.who.keep.separate.reason = { $person_name } sudah ada di jurnal Anda. jika ini orang lain, keduanya akan tetap terpisah dan tidak pernah digabung.

journal.window.speakers.who.preview.fact.count = { $statements_quantity ->
       *[other] { $statements } ucapan di { $conversations_quantity ->
           *[other] { $conversations } percakapan
        }, semuanya di jurnal Anda. Anda dapat mengurungkannya.
    }

journal.window.speakers.who.search.no.person = tidak ada seorang pun di jurnal Anda yang cocok dengan "{ $query }"

journal.window.speakers.who.undo.partial.count = { $restored_quantity ->
       *[other] hanya sebagian suara ini yang berhasil dipulihkan. { $restored } diubah kembali; { $skipped_quantity ->
           *[other] { $skipped }
        } tidak berubah. coba lagi.
    }

journal.window.speakers.who.voice.changed = daftar suara berubah sejak Anda membuka suara ini. periksa apakah suara itu ada di bagian "suara tanpa nama".

journal.window.speakers.window.explanation.couldn.t.load.known.voices = tidak dapat memuat suara yang dikenal

journal.window.speakers.window.explanation.couldn.t.load.more.segments = tidak dapat memuat lebih banyak segmen

journal.window.speakers.window.explanation.couldn.t.load.new.voices.right = tidak dapat memuat suara tanpa nama saat ini.

journal.window.speakers.window.explanation.couldn.t.refresh.review.showing.last = tidak dapat menyegarkan tinjauan. menampilkan status terakhir yang diketahui.

journal.window.speakers.window.explanation.couldn.t.reload.segments.showing.the = tidak dapat memuat ulang segmen. menampilkan segmen terakhir yang dimuat.

journal.window.speakers.window.explanation.look.for.new.voices = cari suara tanpa nama

journal.window.speakers.window.explanation.looking.for.new.voices.waits.until = pencarian suara tanpa nama baru berjalan setelah Anda selesai dengan suara yang sedang Anda buka.

journal.window.speakers.window.explanation.no.new.voices.are.waiting = tidak ada suara tanpa nama yang menunggu.

journal.window.speakers.window.explanation.no.new.voices.are.waiting.check = tidak ada suara tanpa nama yang menunggu. periksa lagi kapan saja.

journal.window.speakers.window.explanation.no.speaker.segments.found.for.this = belum ada segmen pembicara yang ditemukan untuk tanggal ini

journal.window.speakers.window.explanation.no.speakers.discovered.today = tidak ada pembicara yang ditemukan pada tanggal ini

journal.window.speakers.window.explanation.nothing.has.looked.for.new.voices = belum ada yang mencari suara tanpa nama.

journal.window.speakers.window.explanation.something.went.wrong.try.again = terjadi kesalahan. coba lagi

journal.window.speakers.window.explanation.that.speaker.review.couldn.t.be = tinjauan pembicara itu tidak dapat dimuat.

journal.window.speakers.window.explanation.this.segment.doesn.t.have.any = segmen ini tidak memiliki audio

journal.window.speakers.window.explanation.this.segment.doesn.t.have.any.variant2 = segmen ini belum memiliki kalimat yang dapat diolah

journal.window.speakers.window.state.text.attribution.confirmed = pembicara dikonfirmasi

journal.window.speakers.window.state.text.context.match = kecocokan konteks

journal.window.speakers.window.state.text.just.now = baru saja

journal.window.speakers.window.state.text.looking.for.new.voices = mencari suara tanpa nama…

journal.window.speakers.window.state.text.only.speaker = satu-satunya pembicara

journal.window.speakers.window.state.text.setting.match = kecocokan latar

journal.window.speakers.window.state.text.voice.match = kecocokan suara

journal.window.speakers.window.state.text.voice.profile.match = kecocokan profil suara

journal.window.speakers.window.state.text.you.assigned = Anda tetapkan

journal.window.speakers.window.state.text.you.confirmed = Anda konfirmasi

journal.window.speakers.window.state.text.you.corrected = Anda koreksi

journal.window.speakers.window.state.text.you.identified = Anda identifikasi

journal.window.speakers.wipe.error.not.utf8 = sebuah nama di jurnal Anda tidak dapat dibaca: { $path }

journal.window.speakers.wipe.error.path = jalur artefak gagal: { $error }

journal.window.speakers.wipe.error.read = pembacaan direktori artefak gagal di { $path }: { $source }

journal.window.stats.accessible.name.day.token.activity.rollup = rekap aktivitas token 30 hari

journal.window.stats.accessible.name.generate.and.cogitate.comparison = rincian aktivitas pemikiran

journal.window.stats.accessible.name.model.token.activity.table = tabel aktivitas token model

journal.window.stats.accessible.name.provider.token.activity.table = tabel aktivitas token penyedia

journal.window.stats.accessible.name.selected.token.day = tanggal token yang dipilih

journal.window.stats.activities.accessible = jumlah aktivitas menurut jenis untuk 30 hari terakhir yang memiliki aktivitas

journal.window.stats.activities.empty = belum ada data aktivitas

journal.window.stats.backlog.action.contrast = "proses sekarang" menyelesaikan pekerjaan yang masih menunggu; "buat ulang tulisan" menulis ulang ringkasan hari itu.

journal.window.stats.backlog.automatic = pemrosesan berlanjut secara otomatis, dimulai dari hari terbaru.

journal.window.stats.backlog.catching.up = mengejar ketertinggalan

journal.window.stats.backlog.caught.up = semua di jurnal Anda sudah terkini.

journal.window.stats.backlog.details = detail pemrosesan

journal.window.stats.backlog.older.audio.count = { $quantity ->
       *[other] { $count } segmen audio lama dari sebelum 30 hari terakhir masih menunggu ditranskripsi.
    }

journal.window.stats.backlog.older.waiting.count = { $quantity ->
       *[other] { $count } item dari sebelum 30 hari terakhir masih menunggu dibuatkan tulisan.
    }

journal.window.stats.backlog.process.now = proses sekarang

journal.window.stats.backlog.queued = dalam antrean, sedang dikerjakan

journal.window.stats.backlog.reason.context.window = ringkasan terlalu panjang untuk dibaca model sekaligus

journal.window.stats.backlog.reason.retry = tidak dapat selesai, akan dicoba lagi

journal.window.stats.backlog.reason.sensed = diterima, belum dipikirkan

journal.window.stats.backlog.reason.unattempted = belum diperiksa

journal.window.stats.backlog.redo.cancel = biarkan seperti semula

journal.window.stats.backlog.redo.confirm = buat ulang tulisan untuk tanggal ini? rekaman, transkrip, label pembicara, dan suntingan tersimpan Anda tetap tidak tersentuh. ini menulis ulang aktivitas, pengalaman, ringkasan lainnya, dan ringkasan harian untuk hari itu menggunakan model pilihan Anda.

journal.window.stats.backlog.redo.confirm.day = buat ulang tulisan untuk { $day }? rekaman, transkrip, label pembicara, dan suntingan tersimpan Anda tetap tidak tersentuh. ini menulis ulang aktivitas, pengalaman, ringkasan lainnya, dan ringkasan harian untuk tanggal itu menggunakan model pilihan Anda.

journal.window.stats.backlog.redo.confirm.day.own.key = buat ulang tulisan untuk { $day }? rekaman, transkrip, label pembicara, dan suntingan tersimpan Anda tetap tidak tersentuh. ini menulis ulang aktivitas, pengalaman, ringkasan lainnya, dan ringkasan harian untuk tanggal itu menggunakan model pilihan Anda, yang dapat menambah biaya dari penyedia Anda.

journal.window.stats.backlog.remaining.count = { $quantity ->
       *[other] { $count } langkah tersisa
    }

journal.window.stats.backlog.repair.fallback = ada langkah pemrosesan yang terus gagal. coba lagi

journal.window.stats.backlog.scope = 30 hari terakhir

journal.window.stats.backlog.stuck.badge = macet

journal.window.stats.backlog.stuck.description = hari-hari ini tidak dapat selesai dengan sendirinya. setiap hari menampilkan statusnya saat ini.

journal.window.stats.backlog.stuck.heading = hari yang perlu bantuan

journal.window.stats.backlog.unfinished.multiple.days = { $quantity ->
       *[other] { $count } aktivitas tidak dapat selesai diproses. terlama: { $oldest_day } →
    }

journal.window.stats.backlog.unfinished.one.day = { $quantity ->
       *[other] { $count } aktivitas dari { $oldest_day } tidak dapat selesai diproses →
    }

journal.window.stats.backlog.unknown = tidak jelas apakah jurnal Anda sudah terkini saat ini.

journal.window.stats.backlog.waiting.count = { $quantity ->
       *[other] { $count } item di jurnal Anda masih menunggu dibuatkan tulisan.
    }

journal.window.stats.backlog.work.remaining = pekerjaan tersisa

journal.window.stats.button.label.cached = di-cache

journal.window.stats.button.label.model = model

journal.window.stats.button.label.provider = penyedia

journal.window.stats.button.label.requests = permintaan

journal.window.stats.button.label.token.share = bagian token

journal.window.stats.button.label.tokens = token

journal.window.stats.chart.categories.caption = { $day }: { $total } ({ $categories })

journal.window.stats.chart.category.value = { $name }: { $count }

journal.window.stats.chart.date = { $day } { $month }

journal.window.stats.chart.empty = Tidak ada data yang tersedia

journal.window.stats.chart.hours.accessible = grafik batang jam observasi yang menampilkan waktu audio dan layar per hari

journal.window.stats.chart.hours.audio = audio

journal.window.stats.chart.hours.caption = { $day }: { $total } j (audio: { $audio } j, layar: { $screen } j)

journal.window.stats.chart.hours.caption.disk = { $day }: { $total } j (audio: { $audio } j, layar: { $screen } j), disk: { $storage }

journal.window.stats.chart.hours.empty.detail = belum ada aktivitas audio atau layar

journal.window.stats.chart.hours.empty.heading = belum ada aktivitas

journal.window.stats.chart.hours.screen = layar

journal.window.stats.chart.hours.tip = { $day } - Audio: { $audio } j, Layar: { $screen } j

journal.window.stats.chart.hours.tip.disk = { $day } - Audio: { $audio } j, Layar: { $screen } j, Disk: { $storage }

journal.window.stats.chart.hours.value = { $hours } j

journal.window.stats.chart.inspection.caption = hari{ $slot1 }

journal.window.stats.chart.inspection.empty = { $day }: 0

journal.window.stats.chart.inspection.label = hari

journal.window.stats.chart.other = lainnya

journal.window.stats.day.state.unknown = status tidak tersedia

journal.window.stats.empty.processing.link = { $heading_start }belum ada statistik. { $heading_end }periksa status pemrosesan di { $health_start }Status{ $health_end }.

journal.window.stats.empty.processing.status.link = { $heading_start }belum ada statistik. { $heading_end }periksa pemrosesan di { $health_start }status{ $health_end }.

journal.window.stats.facets.accessible = jumlah aktivitas menurut faset untuk 30 hari terakhir yang memiliki aktivitas

journal.window.stats.facets.empty = belum ada data faset

journal.window.stats.facets.unassigned = belum ditetapkan

journal.window.stats.heatmap.accessible = peta panas aktivitas yang menampilkan aktivitas menurut hari dan jam

journal.window.stats.heatmap.cell = { $day }{ $slot1 }{ $hour }{ $slot2 }·{ $slot3 }{ $activity }

journal.window.stats.heatmap.cell.inactive = { $day } { $hour } · tidak ada aktivitas

journal.window.stats.heatmap.hour.am = { $hour }{ $slot1 }AM

journal.window.stats.heatmap.hour.pm = { $hour }{ $slot1 }PM

journal.window.stats.heatmap.midnight = 12 AM

journal.window.stats.heatmap.narrow.empty = belum ada aktivitas untuk ditampilkan dalam grafik.

journal.window.stats.heatmap.narrow.peak.both = jam tersibuk Anda sekitar pukul { $weekday_hour } pada hari kerja dan sekitar pukul { $weekend_hour } pada akhir pekan. kisi jam demi jam memerlukan layar yang lebih lebar.

journal.window.stats.heatmap.narrow.peak.weekday = jam tersibuk Anda sekitar pukul { $weekday_hour } pada hari kerja. kisi jam demi jam memerlukan layar yang lebih lebar.

journal.window.stats.heatmap.narrow.peak.weekend = jam tersibuk Anda sekitar pukul { $weekend_hour } pada akhir pekan. kisi jam demi jam memerlukan layar yang lebih lebar.

journal.window.stats.heatmap.noon = 12 PM

journal.window.stats.heatmap.six.am = 6 AM

journal.window.stats.heatmap.six.pm = 6 PM

journal.window.stats.page.heading.stats = statistik

journal.window.stats.pending.stats = statistik Anda belum siap. periksa lagi sebentar lagi.

journal.window.stats.progress.audio = pemrosesan audio

journal.window.stats.progress.count.pending = { $quantity ->
       *[other] { $count } menunggu
    }

journal.window.stats.progress.count.processed = { $quantity ->
       *[other] { $count } diproses
    }

journal.window.stats.read.failure.retry = tidak dapat memuat statistik. coba lagi untuk menyegarkan tampilan ini. { $retry_start }coba lagi{ $retry_end }

journal.window.stats.refresh = segarkan

journal.window.stats.refresh.checked = baru saja diperiksa

journal.window.stats.reprocess.saved = permintaan disimpan.

journal.window.stats.reprocess.unconfirmed = tidak dapat mengonfirmasi permintaan itu. coba lagi.

journal.window.stats.response.invalid.day.detail = Format tanggal tidak valid

journal.window.stats.response.invalid.day.error = hari itu tidak dapat dipakai.

journal.window.stats.response.invalid.month.detail = Format bulan tidak valid, diharapkan { $slot1 }

journal.window.stats.response.invalid.month.error = bulan itu tidak dapat dipakai.

journal.window.stats.response.read.failed.error = file itu tidak dapat dibaca.

journal.window.stats.response.read.stats.detail = Gagal membaca data statistik

journal.window.stats.response.read.token.detail = Gagal membaca data token

journal.window.stats.schema.regeneration.admin = statistik ini dibuat dengan format lama. buka terminal admin dari menu journal di aplikasi jurnal pada mac tempat jurnal Anda berjalan, lalu jalankan { $command } untuk membuatnya ulang.

journal.window.stats.schema.regeneration.terminal = statistik ini dibuat dengan format lama. jalankan { $command } untuk membuatnya ulang.

journal.window.stats.section.heading.activities = aktivitas

journal.window.stats.section.heading.activity.heatmap.since.your.journal.began = peta panas aktivitas (sejak jurnal Anda dimulai)

journal.window.stats.section.heading.audio.and.screen.hours.in.your = jam audio dan layar per hari, keduanya dihitung saat tumpang tindih

journal.window.stats.section.heading.facets = faset

journal.window.stats.section.heading.selected.day = hari yang dipilih

journal.window.stats.section.heading.token.activity.last.days = aktivitas token (30 hari terakhir)

journal.window.stats.tokens.cached.count = { $quantity ->
       *[other] { $count } di-cache
    }

journal.window.stats.tokens.day.error = aktivitas token tidak tersedia untuk tanggal ini.

journal.window.stats.tokens.empty = tidak ada aktivitas token pada tanggal ini.

journal.window.stats.tokens.exact.ids = ID model persis

journal.window.stats.tokens.index.error = riwayat 30 hari tidak tersedia. hari yang dipilih tetap tersedia.

journal.window.stats.tokens.kind.cogitate = proses pemikiran (format lama)

journal.window.stats.tokens.kind.generate = proses pemikiran

journal.window.stats.tokens.model.single = satu model pada tanggal ini:{ $slot1 }{ $model }.

journal.window.stats.tokens.model.single.unnamed = satu model pada tanggal ini, tanpa nama.

journal.window.stats.tokens.model.single.with.provider = satu model pada tanggal ini:{ $slot1 }{ $model }, melalui{ $slot2 }{ $provider }.

journal.window.stats.tokens.models.empty = tidak ada model pada tanggal ini.

journal.window.stats.tokens.provider.single = satu penyedia pada tanggal ini:{ $slot1 }{ $provider }.

journal.window.stats.tokens.provider.single.unnamed = satu penyedia pada tanggal ini, tanpa nama.

journal.window.stats.tokens.provider.unnamed = tidak ada penyedia yang disebutkan

journal.window.stats.tokens.providers.empty = tidak ada penyedia pada tanggal ini.

journal.window.stats.tokens.request.count = { $quantity ->
       *[other] { $count } permintaan
    }

journal.window.stats.tokens.rollup.count = { $quantity ->
       *[other] { $day }: { $count } token
    }

journal.window.stats.tokens.rollup.peak = { $quantity ->
       *[other] puncak: { $count } token
    }

journal.window.stats.tokens.share = { $percent }% dari token hari itu

journal.window.stats.tokens.token.count = { $quantity ->
       *[other] { $count } token
    }

journal.window.stats.totals.audio = jam audio

journal.window.stats.totals.days = total hari

journal.window.stats.totals.days.unit = hari

journal.window.stats.totals.disk = ukuran hari-hari Anda

journal.window.stats.totals.disk.unit = di disk

journal.window.stats.totals.hours.unit = jam

journal.window.stats.totals.screen = jam layar

journal.window.stats.totals.tokens = total token

journal.window.stats.totals.tokens.unit = token

journal.window.stats.try.again = coba lagi

journal.window.stats.visible.text.loading.dashboard.data = memuat data dasbor…

journal.window.stats.visible.text.loading.token.activity = memuat aktivitas token…

journal.window.stats.visible.text.models = model

journal.window.stats.visible.text.providers = penyedia

journal.window.stats.visible.text.since.your.journal.began = sejak jurnal Anda dimulai

journal.window.stats.visible.text.the.chart.shows.the.daily.summary = grafik menampilkan ringkasan harian. angka total untuk hari yang dipilih mencakup entri terbaru, sehingga untuk sementara dapat berbeda dari grafik.

journal.window.stats.visible.text.the.last.days.split.two.ways = jumlah aktivitas untuk 30 hari terakhir yang memiliki aktivitas, menurut faset lalu menurut jenis

journal.window.thinking.accessible.name.provider = penyedia

journal.window.thinking.accessible.name.provider.choices = pilihan penyedia

journal.window.thinking.accessible.name.show.the.last = rentang waktu terakhir

journal.window.thinking.accessible.name.thinking.options = opsi pemikiran

journal.window.thinking.accessible.name.thoughts.per.hour.chart.use.the = grafik pemikiran per jam. gunakan tombol panah untuk membaca setiap batang.

journal.window.thinking.brain.action.local.setup = buka penyiapan lokal

journal.window.thinking.brain.action.open.thinking = buka pemikiran

journal.window.thinking.brain.age.d = { $age } hr

journal.window.thinking.brain.age.h = { $age } j

journal.window.thinking.brain.age.m = { $age } mnt

journal.window.thinking.brain.age.s = { $age } dtk

journal.window.thinking.brain.cant.run.local = komputer jurnal Anda tidak dapat menjalankan pemikiran lokal

journal.window.thinking.brain.register.mismatch = pengukuran layanan{ $slot1 }{ $register }{ $slot2 }tidak cocok dengan nilai yang dipublikasikan

journal.window.thinking.brain.unsupported = pemrosesan rahasia belum tersedia di windows

journal.window.thinking.budget.choice.tokens = { $token_budget } token

journal.window.thinking.budget.endpoint.current = ruang berpikir { $token_budget }

journal.window.thinking.budget.key.current = batas pemikiran { $token_budget }

journal.window.thinking.button.label.cancel = batal

journal.window.thinking.button.label.check.again = periksa lagi

journal.window.thinking.button.label.check.setup = periksa penyiapan →

journal.window.thinking.button.label.check.this.key = periksa kunci ini →

journal.window.thinking.button.label.choose.claude = pilih Claude

journal.window.thinking.button.label.choose.gemini = pilih Gemini

journal.window.thinking.button.label.choose.gpt = pilih GPT

journal.window.thinking.button.label.clear.endpoint = hapus endpoint

journal.window.thinking.button.label.clear.key = hapus kunci

journal.window.thinking.button.label.close = tutup

journal.window.thinking.button.label.days = 7 hari

journal.window.thinking.button.label.days.variant2 = 30 hari

journal.window.thinking.button.label.hours = 24 jam

journal.window.thinking.button.label.instructions = instruksi

journal.window.thinking.button.label.output = output

journal.window.thinking.button.label.run.log = log proses

journal.window.thinking.button.label.runs = proses

journal.window.thinking.button.label.save.endpoint = simpan endpoint

journal.window.thinking.button.label.setup = penyiapan

journal.window.thinking.button.label.thinking = ‹ pemikiran

journal.window.thinking.button.label.thoughts.per.hour = pemikiran per jam

journal.window.thinking.button.label.try.again = coba lagi

journal.window.thinking.button.label.try.starting.local.again = coba mulai lokal lagi

journal.window.thinking.button.label.turn.on.local = aktifkan lokal

journal.window.thinking.byo.clear.key.confirm.action = hapus kunci

journal.window.thinking.byo.clear.key.confirm.body = tindakan ini menghapus permanen kunci { $provider } tersimpan dari jurnal Anda dan menjeda pemikiran baru sampai Anda menambahkan kunci atau memilih penyiapan lain. semua yang sudah ada di jurnal Anda tetap tidak tersentuh, dan tindakan ini tidak mencabut kunci di { $provider }.

journal.window.thinking.byo.clear.key.confirm.cancel = pertahankan kunci

journal.window.thinking.byo.clear.key.confirm.title = hapus kunci { $provider } Anda?

journal.window.thinking.chatgpt.account.signed.in = sudah masuk ke ChatGPT sebagai { $account_email }

journal.window.thinking.chatgpt.model.lightness = model yang lebih kecil dan lebih cepat bekerja dengan baik untuk ringkasan jurnal harian dan membuat jatah penggunaan Anda lebih awet. opsi penyetelan agar model berpikir lebih lama nonaktif secara default.

journal.window.thinking.chatgpt.signout.confirm.action = keluar

journal.window.thinking.chatgpt.signout.confirm.body = tindakan ini menjeda pemikiran sampai Anda masuk kembali atau memilih penyiapan lain. tautan ChatGPT Anda tetap siap untuk masuk kembali, dan semua yang sudah ada di jurnal Anda tetap tidak tersentuh.

journal.window.thinking.chatgpt.signout.confirm.cancel = tetap masuk

journal.window.thinking.chatgpt.signout.confirm.title = keluar dari ChatGPT?

journal.window.thinking.chatgpt.store.unavailable = jurnal Anda tidak dapat membuka akses masuk ChatGPT saat ini. muat ulang halaman ini untuk mencoba lagi. jika terus terjadi, periksa apakah penyimpanan kunci di komputer jurnal Anda, seperti keyring di linux, sedang berjalan dan tidak terkunci.

journal.window.thinking.chatgpt.training = pada paket ChatGPT pribadi, OpenAI mungkin menggunakan apa yang dikirim jurnal Anda untuk melatih AI-nya. Anda dapat menonaktifkan "Improve the model for everyone" di { $controls_start }kontrol data ChatGPT{ $controls_end }, meskipun OpenAI tidak menyatakan apakah pengaturan itu mencakup aplikasi seperti ini.

journal.window.thinking.chatgpt.unlink.confirm.action = lepaskan kaitan akun

journal.window.thinking.chatgpt.unlink.confirm.body = tindakan ini menjeda pemikiran dan melepaskan kaitan akun ChatGPT Anda segera, meskipun Anda berhenti sebelum masuk kembali. gunakan "keluar" untuk menjaga tautan tetap siap untuk masuk kembali.

journal.window.thinking.chatgpt.unlink.confirm.body.inactive = tindakan ini melepaskan kaitan akun ChatGPT Anda segera, meskipun Anda berhenti sebelum masuk kembali. gunakan "keluar" untuk menjaga tautan tetap siap untuk masuk kembali.

journal.window.thinking.chatgpt.unlink.confirm.body.signed.out = tindakan ini melepaskan kaitan akun ChatGPT Anda segera, meskipun Anda berhenti sebelum masuk kembali.

journal.window.thinking.chatgpt.unlink.confirm.cancel = tetap tertaut

journal.window.thinking.chatgpt.unlink.confirm.title = lepaskan kaitan akun ChatGPT ini?

journal.window.thinking.column.heading.hour = jam

journal.window.thinking.column.heading.older.days = hari-hari sebelumnya

journal.window.thinking.column.heading.recent.days = hari-hari terakhir

journal.window.thinking.column.heading.thoughts = pemikiran

journal.window.thinking.confidential.attestation.checked = pemrosesan rahasia siap · dapat dijangkau { $checked_at }

journal.window.thinking.confidential.attestation.failed.detail.legacy = { $attestation_detail }

journal.window.thinking.confidential.off.body.chatgpt.local.speech = pemikiran baru kembali ke akun ChatGPT Anda, dan transkripsi audio kembali ke komputer jurnal Anda saat pengenalan ucapan lokal tersedia. semua yang sudah ada di jurnal Anda tetap seperti semula. menonaktifkan opsi ini di sini tidak mengubah apa pun di portal layanan.

journal.window.thinking.confidential.off.body.chatgpt.no.speech = pemikiran baru kembali ke akun ChatGPT Anda. semua yang sudah ada di jurnal Anda tetap seperti semula. menonaktifkan opsi ini di sini tidak mengubah apa pun di portal layanan.

journal.window.thinking.confidential.off.body.chatgpt.pause.speech = pemikiran baru kembali ke akun ChatGPT Anda, dan transkripsi audio dijeda sampai pemrosesan rahasia aktif kembali atau pengenalan ucapan lokal tersedia. semua yang sudah ada di jurnal Anda tetap seperti semula. menonaktifkan opsi ini di sini tidak mengubah apa pun di portal layanan.

journal.window.thinking.confidential.off.body.dynamic.chatgpt = pemikiran baru kembali ke akun ChatGPT Anda. { $speech_clause } semua yang sudah ada di jurnal Anda tetap seperti semula. menonaktifkan opsi ini di sini tidak mengubah apa pun di portal layanan.

journal.window.thinking.confidential.off.body.dynamic.endpoint = pemikiran baru kembali ke endpoint kustom Anda. { $speech_clause } semua yang sudah ada di jurnal Anda tetap seperti semula. menonaktifkan opsi ini di sini tidak mengubah apa pun di portal layanan.

journal.window.thinking.confidential.off.body.dynamic.key = pemikiran baru kembali ke kunci { $provider } Anda. { $speech_clause } semua yang sudah ada di jurnal Anda tetap seperti semula. menonaktifkan opsi ini di sini tidak mengubah apa pun di portal layanan.

journal.window.thinking.confidential.off.body.dynamic.local = pemikiran baru kembali ke model lokal Anda. { $speech_clause } semua yang sudah ada di jurnal Anda tetap seperti semula. menonaktifkan opsi ini di sini tidak mengubah apa pun di portal layanan.

journal.window.thinking.confidential.off.body.dynamic.pause = pemikiran baru dijeda sampai Anda memilih cara berpikir lain. { $speech_clause } semua yang sudah ada di jurnal Anda tetap seperti semula. menonaktifkan opsi ini di sini tidak mengubah apa pun di portal layanan.

journal.window.thinking.confidential.off.body.endpoint.local.speech = pemikiran baru kembali ke endpoint kustom Anda, dan transkripsi audio kembali ke komputer jurnal Anda saat pengenalan ucapan lokal tersedia. semua yang sudah ada di jurnal Anda tetap seperti semula. menonaktifkan opsi ini di sini tidak mengubah apa pun di portal layanan.

journal.window.thinking.confidential.off.body.endpoint.no.speech = pemikiran baru kembali ke endpoint kustom Anda. semua yang sudah ada di jurnal Anda tetap seperti semula. menonaktifkan opsi ini di sini tidak mengubah apa pun di portal layanan.

journal.window.thinking.confidential.off.body.endpoint.pause.speech = pemikiran baru kembali ke endpoint kustom Anda, dan transkripsi audio dijeda sampai pemrosesan rahasia aktif kembali atau pengenalan ucapan lokal tersedia. semua yang sudah ada di jurnal Anda tetap seperti semula. menonaktifkan opsi ini di sini tidak mengubah apa pun di portal layanan.

journal.window.thinking.confidential.off.body.key.local.speech = pemikiran baru kembali ke kunci { $provider } Anda, dan transkripsi audio kembali ke komputer jurnal Anda saat pengenalan ucapan lokal tersedia. semua yang sudah ada di jurnal Anda tetap seperti semula. menonaktifkan opsi ini di sini tidak mengubah apa pun di portal layanan.

journal.window.thinking.confidential.off.body.key.no.speech = pemikiran baru kembali ke kunci { $provider } Anda. semua yang sudah ada di jurnal Anda tetap seperti semula. menonaktifkan opsi ini di sini tidak mengubah apa pun di portal layanan.

journal.window.thinking.confidential.off.body.key.pause.speech = pemikiran baru kembali ke kunci { $provider } Anda, dan transkripsi audio dijeda sampai pemrosesan rahasia aktif kembali atau pengenalan ucapan lokal tersedia. semua yang sudah ada di jurnal Anda tetap seperti semula. menonaktifkan opsi ini di sini tidak mengubah apa pun di portal layanan.

journal.window.thinking.confidential.off.body.local.local.speech = pemikiran baru kembali ke model lokal Anda, dan transkripsi audio kembali ke komputer jurnal Anda saat pengenalan ucapan lokal tersedia. semua yang sudah ada di jurnal Anda tetap seperti semula. menonaktifkan opsi ini di sini tidak mengubah apa pun di portal layanan.

journal.window.thinking.confidential.off.body.local.no.speech = pemikiran baru kembali ke model lokal Anda. semua yang sudah ada di jurnal Anda tetap seperti semula. menonaktifkan opsi ini di sini tidak mengubah apa pun di portal layanan.

journal.window.thinking.confidential.off.body.local.pause.speech = pemikiran baru kembali ke model lokal Anda, dan transkripsi audio dijeda sampai pemrosesan rahasia aktif kembali atau pengenalan ucapan lokal tersedia. semua yang sudah ada di jurnal Anda tetap seperti semula. menonaktifkan opsi ini di sini tidak mengubah apa pun di portal layanan.

journal.window.thinking.confidential.off.body.pause.local.speech = pemikiran baru dijeda sampai Anda memilih cara berpikir lain, dan transkripsi audio kembali ke komputer jurnal Anda saat pengenalan ucapan lokal tersedia. semua yang sudah ada di jurnal Anda tetap seperti semula. menonaktifkan opsi ini di sini tidak mengubah apa pun di portal layanan.

journal.window.thinking.confidential.off.body.pause.no.speech = pemikiran baru dijeda sampai Anda memilih cara berpikir lain. semua yang sudah ada di jurnal Anda tetap seperti semula. menonaktifkan opsi ini di sini tidak mengubah apa pun di portal layanan.

journal.window.thinking.confidential.off.body.pause.pause.speech = pemikiran baru dijeda sampai Anda memilih model atau mengaktifkan kembali pemrosesan rahasia, dan transkripsi audio dijeda sampai pemrosesan rahasia aktif kembali atau pengenalan ucapan lokal tersedia. semua yang sudah ada di jurnal Anda tetap seperti semula. menonaktifkan opsi ini di sini tidak mengubah apa pun di portal layanan.

journal.window.thinking.confidential.off.confirm.action.endpoint = nonaktifkan dan gunakan endpoint kustom

journal.window.thinking.confidential.off.confirm.action.local = nonaktifkan dan gunakan model lokal

journal.window.thinking.confidential.off.confirm.action.pause = nonaktifkan dan jeda pemikiran

journal.window.thinking.confidential.off.confirm.action.provider = nonaktifkan dan gunakan { $provider }

journal.window.thinking.confidential.off.confirm.keep = biarkan tetap aktif

journal.window.thinking.confidential.off.confirm.title = nonaktifkan pemrosesan rahasia?

journal.window.thinking.confidential.off.receipt.chatgpt = pemrosesan rahasia nonaktif. pemikiran baru menggunakan akun ChatGPT Anda.

journal.window.thinking.confidential.off.receipt.endpoint = pemrosesan rahasia nonaktif. pemikiran baru menggunakan endpoint kustom Anda.

journal.window.thinking.confidential.off.receipt.key = pemrosesan rahasia nonaktif. pemikiran baru menggunakan kunci { $provider } Anda.

journal.window.thinking.confidential.off.receipt.local = pemrosesan rahasia nonaktif. pemikiran baru menggunakan model lokal Anda.

journal.window.thinking.confidential.off.receipt.pause = pemrosesan rahasia nonaktif. pemikiran dijeda sampai Anda memilih model.

journal.window.thinking.confidential.off.speech.clause.manual = transkripsi { $language } akan menunggu sampai Anda menginstal file ucapan { $language } di pengaturan transkripsi.

journal.window.thinking.confidential.off.speech.clause.metered = transkripsi { $language } akan menunggu selama komputer jurnal Anda berada di koneksi terukur, atau Anda dapat memulai unduhan di pengaturan transkripsi.

journal.window.thinking.confidential.off.speech.clause.needs.setup = rekaman yang disetel ke { $language } akan menunggu sampai Anda menyelesaikan penyiapan ucapan { $language } di pengaturan transkripsi.

journal.window.thinking.confidential.off.speech.clause.ready = transkripsi audio kembali ke komputer jurnal Anda.

journal.window.thinking.confidential.off.speech.clause.ready.predecessor = transkripsi audio kembali ke komputer jurnal Anda menggunakan file ucapan { $language } yang diinstal.

journal.window.thinking.confidential.off.speech.clause.ready.predecessor.update.failed = transkripsi audio kembali ke komputer jurnal Anda menggunakan file ucapan { $language } yang diinstal. pembaruan tidak dapat selesai; buka pengaturan transkripsi untuk mencoba pembaruan lagi.

journal.window.thinking.confidential.off.speech.clause.suppressed = rekaman yang disetel ke { $language } akan menunggu karena file ucapan itu dinonaktifkan untuk jurnal ini.

journal.window.thinking.confidential.off.speech.clause.unknown = tidak dapat memastikan apakah file ucapan { $language } lokal siap di komputer jurnal Anda, jadi rekaman yang disetel ke { $language } mungkin menunggu sampai hal itu diperiksa.

journal.window.thinking.confidential.off.speech.clause.unknown.generic = tidak dapat memastikan apakah file ucapan lokal siap di komputer jurnal Anda, jadi rekaman mungkin menunggu sampai hal itu diperiksa.

journal.window.thinking.confidential.off.speech.clause.unsupported.host = rekaman yang disetel ke { $language } akan menunggu karena komputer jurnal Anda tidak dapat mentranskripsi { $language } secara lokal.

journal.window.thinking.confidential.off.speech.clause.unsupported.language = transkripsi { $language } tidak tersedia, jadi rekaman yang disetel ke { $language } akan menunggu.

journal.window.thinking.confidential.off.speech.clause.will.download.model.only = transkripsi audio kembali ke komputer jurnal Anda, yang akan mengunduh sekitar { $model_size } file model { $language } plus helper ucapan lokal untuk rekaman menunggu atau baru yang disetel ke { $language }.

journal.window.thinking.confidential.off.speech.clause.will.download.total = transkripsi audio kembali ke komputer jurnal Anda, yang akan mengunduh sekitar { $total_size } file ucapan { $language } untuk rekaman menunggu atau baru yang disetel ke { $language }.

journal.window.thinking.confidential.off.speech.clause.will.use.installed = transkripsi audio kembali ke komputer jurnal Anda, dan { $language } akan menggunakan file ucapan yang sudah ada di sana, tanpa unduhan tambahan.

journal.window.thinking.confidential.open.portal = buka portal layanan

journal.window.thinking.confidential.setup.status.heading = status

journal.window.thinking.confidential.setup.trust.heading = cara data Anda ditangani

journal.window.thinking.confidential.status.unreachable = tidak dapat dijangkau

journal.window.thinking.copy.a.chatgpt.usage.limit.was.reached = batas penggunaan ChatGPT tercapai. periksa penggunaan dan batas aplikasi di pengaturan ChatGPT.

journal.window.thinking.copy.a.model.is.running.on.your = sebuah model sedang berjalan di komputer jurnal Anda.

journal.window.thinking.copy.a.model.on.your.device = model di perangkat Anda

journal.window.thinking.copy.a.provider = penyedia

journal.window.thinking.copy.a.saved.key = kunci tersimpan

journal.window.thinking.copy.active = aktif

journal.window.thinking.copy.another.sign.in.finished.first = proses masuk lain selesai lebih dulu.

journal.window.thinking.copy.any.openai.compatible.url.your.server = URL apa pun yang kompatibel dengan OpenAI. server Anda, aturan Anda.

journal.window.thinking.copy.available = tersedia

journal.window.thinking.copy.bring.your.own.model.sol.pbc = bawa model Anda sendiri. { $slot1 } tidak pernah ada di jalurnya. kunci atau akses masuk Anda tetap di jurnal Anda.

journal.window.thinking.copy.can.t.reach.confidential.processing.right = tidak dapat menjangkau pemrosesan rahasia saat ini. tidak ada yang sedang dikirim.

journal.window.thinking.copy.can.t.verify = tidak dapat memverifikasi

journal.window.thinking.copy.cancel = batal

journal.window.thinking.copy.changing = sedang berubah

journal.window.thinking.copy.chatgpt.no.longer.accepts.this.journal = ChatGPT tidak lagi menerima akses masuk jurnal ini. mulai ulang dengan ChatGPT.

journal.window.thinking.copy.chatgpt.opened.in.a.new.tab = masuk dengan ChatGPT. halaman ini berlanjut sendiri setelah Anda masuk.

journal.window.thinking.copy.check = Periksa

journal.window.thinking.copy.check.again = periksa lagi

journal.window.thinking.copy.check.again.before.changing.local.setup = periksa lagi sebelum mengubah penyiapan lokal.

journal.window.thinking.copy.check.this.key = periksa kunci ini →

journal.window.thinking.copy.checking = memeriksa

journal.window.thinking.copy.checking.local.setup = memeriksa penyiapan lokal

journal.window.thinking.copy.checking.the.hardware = memeriksa perangkat keras…

journal.window.thinking.copy.checking.the.model.before.using.it = memeriksa model sebelum menggunakannya.

journal.window.thinking.copy.checking.the.selected.model.and.your = memeriksa model yang dipilih dan komputer jurnal Anda.

journal.window.thinking.copy.claude.key = kunci Claude

journal.window.thinking.copy.clear.key = Hapus Kunci

journal.window.thinking.copy.confidential.processing = pemrosesan rahasia

journal.window.thinking.copy.confidential.processing.is.available = pemrosesan rahasia tersedia.

journal.window.thinking.copy.confidential.processing.isn.t.active.for = pemrosesan rahasia tidak lagi aktif untuk akses masuk Anda, jadi jurnal Anda tidak mengirim pemikiran Anda ke sana. portal layanan menunjukkan cara mendapatkannya kembali, dan jurnal Anda akan melanjutkannya lagi sendiri.

journal.window.thinking.copy.confidential.processing.isn.t.on.yet = pemrosesan rahasia belum aktif. selesaikan pengaktifannya di portal layanan, dan jurnal Anda akan menyelesaikannya sendiri selama masih menunggu.

journal.window.thinking.copy.continue.with.chatgpt = Lanjutkan dengan ChatGPT

journal.window.thinking.copy.correct.the.local.file.access.problem = perbaiki masalah akses file lokal, lalu periksa lagi.

journal.window.thinking.copy.couldn.t.check = tidak dapat memeriksa

journal.window.thinking.copy.couldn.t.check.gpu.memory = tidak dapat memeriksa memori GPU

journal.window.thinking.copy.couldn.t.check.gpu.memory.on = tidak dapat memeriksa memori GPU di komputer jurnal Anda.

journal.window.thinking.copy.couldn.t.check.local.setup = tidak dapat memeriksa penyiapan lokal

journal.window.thinking.copy.couldn.t.check.your.chatgpt.sign = tidak dapat memeriksa akses masuk ChatGPT Anda. muat ulang halaman ini untuk memeriksa lagi.

journal.window.thinking.copy.couldn.t.confirm.that.local.processing = tidak dapat memastikan bahwa pemrosesan lokal berhenti. pemeriksaan akan dilanjutkan dengan aman.

journal.window.thinking.copy.couldn.t.find.a.supported.gpu = tidak dapat menemukan GPU yang didukung untuk pemikiran lokal.

journal.window.thinking.copy.couldn.t.finish = tidak dapat selesai

journal.window.thinking.copy.couldn.t.finish.the.download.for = tidak dapat menyelesaikan unduhan untuk pemikiran lokal. coba lagi.

journal.window.thinking.copy.couldn.t.load.your.chatgpt.models = tidak dapat memuat model ChatGPT Anda. muat ulang halaman ini untuk mencoba lagi.

journal.window.thinking.copy.couldn.t.reach.the.endpoint = tidak dapat menjangkau endpoint

journal.window.thinking.copy.couldn.t.reach.your.journal.just = tidak dapat menjangkau jurnal Anda saat ini. masih memeriksa…

journal.window.thinking.copy.couldn.t.read.gpu.memory.on = tidak dapat membaca memori GPU di komputer jurnal Anda. coba periksa lagi sebentar lagi.

journal.window.thinking.copy.couldn.t.refresh.the.local.status = tidak dapat menyegarkan pemeriksaan status lokal. pemeriksaan pengganti tidak akan dimulai sampai pemeriksaan itu selesai.

journal.window.thinking.copy.couldn.t.save.that.choice.try = tidak dapat menyimpan pilihan itu. coba lagi sebentar lagi.

journal.window.thinking.copy.couldn.t.sign.out.of.chatgpt = tidak dapat keluar dari ChatGPT. coba lagi sebentar lagi.

journal.window.thinking.copy.couldn.t.start.signing.in.try = tidak dapat memulai proses masuk. coba lagi sebentar lagi.

journal.window.thinking.copy.couldn.t.tell.why.local.setup = tidak dapat mengetahui mengapa penyiapan lokal berhenti. periksa konsol diagnostik untuk detailnya.

journal.window.thinking.copy.couldn.t.verify.the.service.nothing = tidak dapat memverifikasi layanan. tidak ada yang sedang dikirim.

journal.window.thinking.copy.default = default

journal.window.thinking.copy.downloading = mengunduh

journal.window.thinking.copy.finish.signing.in = selesaikan proses masuk

journal.window.thinking.copy.finish.signing.in.with.chatgpt = selesaikan proses masuk dengan ChatGPT

journal.window.thinking.copy.finish.turning.it.on.in.your = selesaikan pengaktifannya di browser Anda

journal.window.thinking.copy.finishing.the.local.change = menyelesaikan perubahan lokal

journal.window.thinking.copy.gemini.key = kunci Gemini

journal.window.thinking.copy.get.a.key = dapatkan kunci ↗

journal.window.thinking.copy.gpt.key = kunci GPT

journal.window.thinking.copy.holding = ditahan

journal.window.thinking.copy.how.it.works = cara kerjanya

journal.window.thinking.copy.if.it.keeps.failing.start.over = jika terus gagal, mulai ulang dengan ChatGPT.

journal.window.thinking.copy.install = Instal

journal.window.thinking.copy.install.local.model = instal model lokal

journal.window.thinking.copy.installation.cancelled = instalasi dibatalkan

journal.window.thinking.copy.installation.stopped = instalasi dihentikan

journal.window.thinking.copy.installing = menginstal

journal.window.thinking.copy.it.didn.t.accept.the.key = kunci tidak diterima

journal.window.thinking.copy.it.didn.t.answer.in.time = tidak menjawab tepat waktu

journal.window.thinking.copy.it.rejected.the.request = permintaan ditolak

journal.window.thinking.copy.it.sent.back.nothing.usable = tidak mengembalikan hasil yang dapat dipakai

journal.window.thinking.copy.it.will.start.when.your.journal = akan dimulai saat komputer jurnal Anda siap.

journal.window.thinking.copy.leave.room.for.the.model.to = beri ruang agar model dapat berpikir

journal.window.thinking.copy.let.the.model.think.longer.before = biarkan model berpikir lebih lama sebelum menjawab

journal.window.thinking.copy.loading = memuat...

journal.window.thinking.copy.local = lokal

journal.window.thinking.copy.local.couldn.t.finish.changing.state = pemrosesan lokal tidak dapat menyelesaikan perubahan status

journal.window.thinking.copy.local.setup.didn.t.finish = penyiapan lokal tidak selesai

journal.window.thinking.copy.local.setup.stopped.before.it.finished = penyiapan lokal berhenti sebelum selesai.

journal.window.thinking.copy.local.status.can.t.be.confirmed = status lokal tidak dapat dipastikan

journal.window.thinking.copy.local.status.can.t.be.read = status lokal tidak dapat dibaca

journal.window.thinking.copy.local.status.couldn.t.be.refreshed = status lokal tidak dapat disegarkan

journal.window.thinking.copy.local.thinking.couldn.t.start = pemikiran lokal tidak dapat dimulai

journal.window.thinking.copy.local.thinking.is.ready = pemikiran lokal siap

journal.window.thinking.copy.local.thinking.is.recovering = pemikiran lokal sedang memulihkan diri

journal.window.thinking.copy.local.thinking.is.still.running = pemikiran lokal masih berjalan

journal.window.thinking.copy.local.thinking.is.waiting = pemikiran lokal sedang menunggu

journal.window.thinking.copy.local.thinking.needs.a.compatible.gpu = pemikiran lokal memerlukan GPU yang kompatibel dengan minimal 6 GB memori GPU.

journal.window.thinking.copy.local.thinking.needs.supported.hardware.where = pemikiran lokal memerlukan perangkat keras yang didukung di tempat jurnal Anda berada.

journal.window.thinking.copy.local.thinking.ran.out.of.memory = pemikiran lokal kehabisan memori

journal.window.thinking.copy.local.thinking.will.stay.in.your = pemikiran lokal akan tetap di jurnal Anda setelah penyiapan selesai.

journal.window.thinking.copy.local.variant2 = Lokal

journal.window.thinking.copy.manage.chatgpt = kelola ChatGPT

journal.window.thinking.copy.manage.usage = Kelola penggunaan

journal.window.thinking.copy.manage.usage.variant2 = Kelola penggunaan ↗

journal.window.thinking.copy.model.id = ID model

journal.window.thinking.copy.needs.attention = perlu perhatian

journal.window.thinking.copy.no.content.is.retained.no.human = tidak ada konten yang disimpan · tidak ada manusia yang meninjaunya · tidak ada yang digunakan untuk pelatihan

journal.window.thinking.copy.not.on.your.journal.s.computer = tidak berada di komputer jurnal Anda?

journal.window.thinking.copy.not.ready = belum siap

journal.window.thinking.copy.not.thinking.yet = belum berpikir

journal.window.thinking.copy.now = sekarang

journal.window.thinking.copy.on = aktif

journal.window.thinking.copy.on.needs.a.check = aktif, perlu diperiksa

journal.window.thinking.copy.open.the.chatgpt.tab.again = buka ChatGPT lagi

journal.window.thinking.copy.open.the.services.portal = buka portal layanan

journal.window.thinking.copy.openai.will.see.the.parts.of = OpenAI akan melihat bagian jurnal Anda yang digunakan oleh pemrosesan.

journal.window.thinking.copy.opening.your.browser.to.confirm = membuka browser Anda untuk mengonfirmasi…

journal.window.thinking.copy.operated.by.sol.pbc = dioperasikan oleh { $slot1 }

journal.window.thinking.copy.pair.a.device = pasangkan perangkat

journal.window.thinking.copy.pick.a.model.first = pilih model terlebih dahulu.

journal.window.thinking.copy.pick.another.provider = pilih penyedia lain

journal.window.thinking.copy.pick.your.provider = pilih penyedia Anda

journal.window.thinking.copy.point.processing.at.your.own.endpoint = arahkan pemrosesan ke endpoint Anda sendiri

journal.window.thinking.copy.processing.checks.the.endpoint.works.before = pemrosesan memeriksa apakah endpoint berfungsi sebelum mengandalkannya. jika tidak dapat dijangkau, Anda akan melihatnya. pemrosesan tidak pernah beralih diam-diam ke pihak lain.

journal.window.thinking.copy.processing.runs.at.the.endpoint.you = pemrosesan berjalan di endpoint yang Anda atur. server Anda, aturan Anda

journal.window.thinking.copy.processing.with = pemrosesan dengan

journal.window.thinking.copy.recovering = sedang pulih

journal.window.thinking.copy.refresh = Segarkan

journal.window.thinking.copy.remember.this.model = ingat model ini

journal.window.thinking.copy.resolving = me-resolve

journal.window.thinking.copy.retrying = mencoba lagi

journal.window.thinking.copy.runs.right.on.your.journal.s = berjalan langsung di komputer jurnal Anda. tidak ada yang keluar darinya untuk diproses

journal.window.thinking.copy.save.key = Simpan Kunci

journal.window.thinking.copy.saved = tersimpan

journal.window.thinking.copy.setting.up = menyiapkan

journal.window.thinking.copy.sign.in.didn.t.finish.continue = proses masuk tidak selesai. lanjutkan dengan ChatGPT untuk mencoba lagi.

journal.window.thinking.copy.sign.in.didn.t.finish.in = proses masuk tidak selesai tepat waktu. lanjutkan dengan ChatGPT untuk mencoba lagi.

journal.window.thinking.copy.sign.in.finished.but.chatgpt.usage = proses masuk selesai, tetapi penggunaan ChatGPT tidak diizinkan untuk solstone. lanjutkan dengan ChatGPT lagi dan izinkan saat ChatGPT meminta.

journal.window.thinking.copy.sign.in.was.stopped.in.chatgpt = proses masuk dihentikan di ChatGPT. lanjutkan dengan ChatGPT untuk mencoba lagi.

journal.window.thinking.copy.sign.out = keluar

journal.window.thinking.copy.signed.in = sudah masuk

journal.window.thinking.copy.signed.in.to.chatgpt = sudah masuk ke ChatGPT

journal.window.thinking.copy.signed.out.of.chatgpt.continue.with = sudah keluar dari ChatGPT. lanjutkan dengan ChatGPT untuk masuk lagi.

journal.window.thinking.copy.signed.out.of.chatgpt.sign.in = sudah keluar dari ChatGPT · masuk →

journal.window.thinking.copy.signed.out.on.this.journal.to = sudah keluar di jurnal ini. untuk menyelesaikan, putuskan koneksi solstone di pengaturan ChatGPT Anda.

journal.window.thinking.copy.sol.pbc.runs.the.model.itself = { $slot1 } menjalankan sendiri modelnya pada GPU untuk komputasi rahasia di Microsoft Azure. batas perangkat keras mengecualikan host cloud dari apa yang diproses. tidak ada penyedia AI pihak ketiga di jalurnya.

journal.window.thinking.copy.some.files.needed.for.local.thinking = beberapa file yang diperlukan untuk pemikiran lokal hilang. perbarui jurnal dan coba penyiapan lagi.

journal.window.thinking.copy.some.files.needed.for.local.thinking.variant2 = beberapa file yang diperlukan untuk pemikiran lokal tidak dapat diverifikasi. perbarui jurnal dan coba penyiapan lagi.

journal.window.thinking.copy.something.went.wrong = terjadi kesalahan

journal.window.thinking.copy.speech.becomes.text.on.your.device = ucapan menjadi teks di perangkat Anda. audio Anda tidak meninggalkan perangkat.

journal.window.thinking.copy.start.over.with.chatgpt = mulai ulang dengan ChatGPT

journal.window.thinking.copy.starting = memulai

journal.window.thinking.copy.starting.a.new.recovery.attempt = memulai upaya pemulihan baru.

journal.window.thinking.copy.starting.it.again.shortly = akan segera memulainya lagi.

journal.window.thinking.copy.starting.local.thinking = memulai pemikiran lokal

journal.window.thinking.copy.switch = beralih

journal.window.thinking.copy.switch.how.processing.runs = ganti cara pemrosesan berjalan?

journal.window.thinking.copy.switch.to = beralih ke

journal.window.thinking.copy.terms = ketentuan ↗

journal.window.thinking.copy.that.address.isn.t.from.this = alamat itu bukan dari proses masuk ini, atau terpotong. tempel seluruh alamat halaman terakhir.

journal.window.thinking.copy.that.page.s.address = alamat halaman itu

journal.window.thinking.copy.that.s.a.different.chatgpt.account = itu akun ChatGPT yang berbeda dari yang masuk sebelumnya. untuk mengganti akun, mulai ulang dengan ChatGPT.

journal.window.thinking.copy.the.downloaded.files.couldn.t.be = file yang diunduh tidak dapat diverifikasi. coba penyiapan lagi.

journal.window.thinking.copy.the.gpu.didn.t.have.enough = GPU tidak memiliki cukup memori yang tersedia untuk memulai model lokal.

journal.window.thinking.copy.the.key.stays.in.your.journal = kunci tetap di jurnal Anda. { $slot1 } tidak pernah menyiapkannya atau melihatnya. tempel sekali; pemrosesan menggunakannya dari sini.

journal.window.thinking.copy.the.local.model.stopped.before.it = model lokal berhenti sebelum siap.

journal.window.thinking.copy.the.selected.gpu.has.less.than = GPU yang dipilih memiliki kurang dari 6 GB memori GPU yang diperlukan untuk pemikiran lokal.

journal.window.thinking.copy.the.selected.gpu.needs.more.memory = GPU yang dipilih memerlukan lebih banyak memori

journal.window.thinking.copy.the.services.portal.no.longer.recognizes = portal layanan tidak lagi mengenali jurnal ini untuk pemrosesan rahasia. nonaktifkan lalu aktifkan lagi.

journal.window.thinking.copy.there.isn.t.enough.free.disk = ruang disk kosong tidak cukup untuk pemikiran lokal. kosongkan sebagian ruang lalu coba lagi.

journal.window.thinking.copy.these.are.the.models.your.chatgpt = ini adalah model yang ditawarkan akun ChatGPT Anda. Anda dapat mengubah pilihan kapan saja.

journal.window.thinking.copy.they.all.work.the.same.in = semuanya bekerja dengan cara yang sama di solstone. pilih yang kuncinya Anda miliki, atau masuk dengan ChatGPT.

journal.window.thinking.copy.thinking = pemikiran

journal.window.thinking.copy.thinking.budget = batas pemikiran

journal.window.thinking.copy.thinking.may.improve.results.and.it = pemikiran dapat meningkatkan hasil, dan dapat menghabiskan jatah penggunaan ChatGPT Anda lebih cepat. pemrosesan disetel agar bekerja dengan baik tanpanya.

journal.window.thinking.copy.thinking.may.improve.results.and.it.variant2 = pemikiran dapat meningkatkan hasil, dan lebih mahal di penyedia Anda. pemrosesan disetel agar bekerja dengan baik tanpanya.

journal.window.thinking.copy.thinking.room = ruang berpikir

journal.window.thinking.copy.thinking.works.on.what.goes.into = pemikiran memproses apa yang masuk ke jurnal Anda, dan belum ada perangkat yang dipasangkan untuk menambah isinya.

journal.window.thinking.copy.this.chatgpt.account.can.t.be = akun ChatGPT ini tidak dapat digunakan untuk pemrosesan. mulai ulang dengan ChatGPT untuk menggunakan akun lain, atau pilih penyedia lain.

journal.window.thinking.copy.this.local.model.isn.t.supported = model lokal ini tidak didukung di komputer jurnal Anda.

journal.window.thinking.copy.transcribe.audio.on.the.service = transkripsi audio di layanan

journal.window.thinking.copy.transcription.is.waiting.nothing.is.sent = transkripsi sedang menunggu. tidak ada yang dikirim sampai jurnal Anda memverifikasi layanan. audio Anda tetap di perangkat Anda dan ditranskripsi nanti, setelah pemeriksaan lolos.

journal.window.thinking.copy.try.checking.again.in.a.moment = coba periksa lagi sebentar lagi.

journal.window.thinking.copy.try.setup.again = coba penyiapan lagi

journal.window.thinking.copy.try.starting.local.again = coba mulai lokal lagi

journal.window.thinking.copy.trying.local.thinking.again = mencoba pemikiran lokal lagi

journal.window.thinking.copy.tuning = penyetelan

journal.window.thinking.copy.turn.it.off.any.time.it = nonaktifkan kapan saja. berlaku untuk hal berikutnya yang Anda ucapkan.

journal.window.thinking.copy.turn.off = nonaktifkan

journal.window.thinking.copy.turn.on.confidential.processing = aktifkan pemrosesan rahasia →

journal.window.thinking.copy.turning.it.on.didn.t.finish = pengaktifan tidak selesai, jadi pemrosesan rahasia belum aktif. aktifkan lagi untuk memulai ulang.

journal.window.thinking.copy.unavailable = tidak tersedia

journal.window.thinking.copy.usage.limit.reached = batas penggunaan tercapai

journal.window.thinking.copy.use.a.different.key = gunakan kunci lain

journal.window.thinking.copy.use.this.lane = Gunakan Opsi Ini

journal.window.thinking.copy.use.this.model = gunakan model ini

journal.window.thinking.copy.use.your.chatgpt.plan.you.sign = gunakan paket ChatGPT Anda. Anda masuk dengan ChatGPT, jadi tidak ada kunci untuk ditempel.

journal.window.thinking.copy.using.chatgpt.manage = memakai ChatGPT · kelola →

journal.window.thinking.copy.using.chatgpt.plan = Memakai paket ChatGPT

journal.window.thinking.copy.validating = memvalidasi...

journal.window.thinking.copy.verifying = memverifikasi

journal.window.thinking.copy.waiting = menunggu

journal.window.thinking.copy.waiting.for.chatgpt = menunggu ChatGPT…

journal.window.thinking.copy.waiting.for.current.local.work.to = menunggu pekerjaan lokal yang sedang berjalan selesai.

journal.window.thinking.copy.waiting.on = menunggu

journal.window.thinking.copy.what.leaves.your.device.the.text = yang keluar dari komputer jurnal Anda: teks dan gambar yang diperlukan model untuk diproses, dan audio Anda untuk transkripsi. jurnal Anda sendiri tidak pernah keluar.

journal.window.thinking.copy.what.leaves.your.device.the.text.variant2 = yang keluar dari komputer jurnal Anda: teks dan gambar yang diperlukan model untuk diproses. audio Anda tetap di komputer jurnal Anda; ucapan menjadi teks di sana.

journal.window.thinking.copy.when.you.finish.there.the.last = saat selesai di sana, halaman terakhir menyatakan tidak dapat dijangkau. itu wajar. salin seluruh alamat halaman itu lalu tempel di sini.

journal.window.thinking.copy.which.model.should.processing.use = model mana yang harus digunakan pemrosesan?

journal.window.thinking.copy.which.model.should.your.key.use = model mana yang harus digunakan kunci Anda?

journal.window.thinking.copy.while.this.is.off.processing.asks = selama opsi ini nonaktif, pemrosesan meminta model Anda untuk tidak berpikir, meskipun beberapa model tetap berpikir. aktifkan agar model Anda dapat berpikir, dengan ruang untuk menyelesaikannya. pemrosesan disetel agar bekerja dengan baik tanpa berpikir.

journal.window.thinking.copy.you.can.try.setup.again.when = Anda dapat mencoba penyiapan lagi saat Anda siap.

journal.window.thinking.copy.your.audio.is.transcribed.on.the = audio Anda ditranskripsi di layanan: dikirim melalui saluran terverifikasi, diproses, dan tidak disimpan. aktif selama pemrosesan rahasia digunakan.

journal.window.thinking.copy.your.browser.blocked.the.chatgpt.tab = browser Anda memblokir halaman masuk ChatGPT. izinkan jendela pop-up untuk halaman ini, lalu coba lagi.

journal.window.thinking.copy.your.chatgpt.account.no.longer.offers = akun ChatGPT Anda tidak lagi menawarkan model yang Anda pilih. pilih yang lain.

journal.window.thinking.copy.your.endpoint = endpoint Anda

journal.window.thinking.copy.your.journal.can.t.read.its = jurnal Anda tidak dapat membaca akses masuk ChatGPT miliknya. mulai ulang dengan ChatGPT.

journal.window.thinking.copy.your.journal.is.here.choose.how = jurnal Anda sudah ada di sini. pilih di bawah ini cara menjalankan pemrosesan.

journal.window.thinking.copy.your.journal.must.verify.the.service = jurnal Anda harus memverifikasi layanan sebelum apa pun dikirim. jika tidak dapat memverifikasi, jurnal tidak mengirimnya.

journal.window.thinking.copy.your.journal.needs.to.re.check = jurnal Anda perlu memeriksa ulang layanan sebelum mengirim.

journal.window.thinking.copy.your.journal.s.computer.can.t = komputer jurnal Anda tidak dapat menjalankan model lokal ini

journal.window.thinking.copy.your.journal.s.computer.doesn.t = komputer jurnal Anda tidak memiliki cukup memori untuk pemikiran lokal.

journal.window.thinking.copy.your.journal.was.busy.try.again = jurnal Anda sedang sibuk. coba lagi sebentar lagi.

journal.window.thinking.copy.your.journal.was.busy.with.other = jurnal Anda sedang sibuk dengan pekerjaan lain

journal.window.thinking.copy.your.own.endpoint = endpoint Anda sendiri

journal.window.thinking.copy.your.own.model = model Anda sendiri

journal.window.thinking.copy.your.sign.in.doesn.t.have = akses masuk Anda tidak memiliki pemrosesan rahasia. portal layanan menunjukkan cara mendapatkannya.

journal.window.thinking.copy.your.sign.in.s.confidential.processing = pemrosesan rahasia pada akses masuk Anda sudah mencakup jurnal lain, dan hanya mencakup satu. untuk menggunakannya di sini, lepaskan jurnal lain tersebut di portal layanan, lalu aktifkan di sini lagi.

journal.window.thinking.disclosure.label.current.template = templat saat ini

journal.window.thinking.disclosure.label.exact.ids = ID persis

journal.window.thinking.disclosure.label.processing.details = detail pemrosesan

journal.window.thinking.disclosure.label.show.the.numbers = tampilkan angkanya

journal.window.thinking.endpoint.clear.confirm.action = hapus endpoint

journal.window.thinking.endpoint.clear.confirm.body = tindakan ini menghapus pengaturan endpoint Anda dan mengalihkan pemikiran kembali ke model lokal Anda, atau menjeda pemikiran jika lokal belum disiapkan. semua yang sudah ada di jurnal Anda tetap tidak tersentuh.

journal.window.thinking.endpoint.clear.confirm.cancel = pertahankan endpoint

journal.window.thinking.endpoint.clear.confirm.title = hapus endpoint kustom Anda?

journal.window.thinking.endpoint.model.image.checking = memeriksa apakah { $model_name } membaca gambar…

journal.window.thinking.endpoint.model.image.not.read = endpoint disimpan, tetapi { $model_name } tidak menyebutkan warna gambar uji, sehingga deskripsi layar dan foto mungkin gagal atau salah. jika model memang dimaksudkan untuk membaca gambar, coba model lain, lalu simpan lagi.

journal.window.thinking.endpoint.model.image.unchecked = { $reason ->
        [unreachable] endpoint disimpan. tidak dapat memeriksa apakah { $model_name } membaca gambar: tidak dapat menjangkau endpoint.
        [timeout] endpoint disimpan. tidak dapat memeriksa apakah { $model_name } membaca gambar: tidak menjawab tepat waktu.
        [busy] endpoint disimpan. tidak dapat memeriksa apakah { $model_name } membaca gambar: jurnal Anda sedang sibuk dengan pekerjaan lain.
        [key] endpoint disimpan. tidak dapat memeriksa apakah { $model_name } membaca gambar: tidak menerima kunci.
        [rejected] endpoint disimpan. tidak dapat memeriksa apakah { $model_name } membaca gambar: permintaan ditolak.
        [unusable] endpoint disimpan. tidak dapat memeriksa apakah { $model_name } membaca gambar: tidak mengembalikan hasil yang dapat dipakai.
       *[other] endpoint disimpan. tidak dapat memeriksa apakah { $model_name } membaca gambar: terjadi kesalahan.
    }

journal.window.thinking.endpoint.model.image.unchecked.legacy = endpoint disimpan. tidak dapat memeriksa apakah { $model_name } membaca gambar: { $failure_reason }.

journal.window.thinking.endpoint.model.schema.not.followed = endpoint disimpan, tetapi { $model_name } tidak menjawab dalam bentuk terstruktur yang diminta pemrosesan, sehingga sebagian besar pemrosesan akan gagal. beberapa server tidak dapat melakukannya pada setiap model: coba model atau server lain, lalu simpan lagi.

journal.window.thinking.error.confidential.platform = pemrosesan rahasia belum tersedia di tempat jurnal Anda berada.

journal.window.thinking.error.generic = terjadi kesalahan. coba lagi, dan jika terus terjadi, periksa status jurnal.

journal.window.thinking.error.save = pengaturan itu tidak dapat disimpan. coba lagi, dan jika terus terjadi, periksa status jurnal.

journal.window.thinking.error.status.generic = terjadi kesalahan. coba lagi, dan jika terus terjadi, periksa status jurnal.

journal.window.thinking.error.status.save = pengaturan itu tidak dapat disimpan. coba lagi, dan jika terus terjadi, periksa status jurnal.

journal.window.thinking.error.the.pace.read.stopped.before.it.finished = pembacaan laju berhenti sebelum selesai

journal.window.thinking.error.thoughts.per.hour.couldn.t.be.read = pemikiran per jam tidak dapat dibaca.

journal.window.thinking.field.label.credential = kredensial

journal.window.thinking.field.label.endpoint.url = URL endpoint

journal.window.thinking.field.label.facet = faset

journal.window.thinking.field.label.journal.day = hari jurnal

journal.window.thinking.field.label.key = kunci

journal.window.thinking.field.label.model = model

journal.window.thinking.field.label.provider = penyedia

journal.window.thinking.field.label.served.model = model yang disajikan

journal.window.thinking.glance.byo.model = memakai { $model_name }. kunci yang Anda tambahkan, tetap di jurnal Anda, tidak pernah dibagikan

journal.window.thinking.glance.byo.provider = kunci Anda sendiri · { $provider_name }

journal.window.thinking.glance.lane.confirmed.elapsed = { $lane_label } · kesiapan diperiksa { $elapsed } lalu

journal.window.thinking.glance.lane.details = { $lane_label }: { $failure_detail }

journal.window.thinking.heading.couldn.t.load.thinking.settings = Tidak dapat memuat pengaturan pemikiran

journal.window.thinking.keys.checking.provider = memeriksa kunci Anda dengan { $provider_name }…

journal.window.thinking.keys.failed.by.reason.v2 = { $reason ->
        [rejected] kunci ini tidak berfungsi: { $provider_name } tidak menerimanya. tempel kunci lain, atau perbaiki di { $provider_name } lalu periksa lagi.
        [quota] kunci ini tidak berfungsi: { $provider_name } menyatakan kuotanya sedang habis. tempel kunci lain, atau perbaiki di { $provider_name } lalu periksa lagi.
        [network] kunci ini tidak berfungsi: tidak dapat menjangkau { $provider_name }. periksa koneksi Anda. tempel kunci lain, atau perbaiki di { $provider_name } lalu periksa lagi.
       *[other] kunci ini tidak berfungsi: { $provider_name } tidak dapat diperiksa. tempel kunci lain, atau perbaiki di { $provider_name } lalu periksa lagi.
    }

journal.window.thinking.keys.failed.legacy = kunci ini tidak berfungsi: { $failure_reason }. tempel kunci lain, atau perbaiki di { $provider_name } lalu periksa lagi.

journal.window.thinking.keys.google.free.use = dengan kunci Google gratis (tanpa penagihan API aktif), Google mungkin menggunakan apa yang dikirim jurnal Anda untuk meningkatkan produknya dan melatih AI-nya, dan manusia mungkin membacanya. ketentuan Google melarang penggunaan kunci gratis untuk informasi pribadi, rahasia, atau sensitif, dan jurnal Anda dapat berisi ketiganya. kami menyarankan mengaktifkan penagihan API: Google menyatakan setelah itu tidak menggunakan apa yang dikirim jurnal Anda untuk meningkatkan produknya. di EEA, Swiss, dan Inggris, Google menerapkan hal itu pada kunci gratis juga.

journal.window.thinking.keys.in.use.manage = memakai kunci { $provider_name } · kelola →

journal.window.thinking.keys.label.provider = kunci { $provider_name } Anda

journal.window.thinking.keys.manage.provider = kelola kunci { $provider_name } →

journal.window.thinking.keys.model.absent = { $provider_name } tidak menawarkan "{ $model_name }" untuk kunci ini. periksa ejaannya, atau coba ID model lain.

journal.window.thinking.keys.model.checking = memeriksa { $model_name } dengan kunci Anda…

journal.window.thinking.keys.model.failed.by.reason.v2 = { $reason ->
        [rejected] kunci Anda berfungsi, tetapi { $model_name } tidak menjawab: { $provider_name } tidak menerimanya.
        [quota] kunci Anda berfungsi, tetapi { $model_name } tidak menjawab: { $provider_name } menyatakan kuotanya sedang habis.
        [network] kunci Anda berfungsi, tetapi { $model_name } tidak menjawab: tidak dapat menjangkau { $provider_name }. periksa koneksi Anda.
       *[other] kunci Anda berfungsi, tetapi { $model_name } tidak menjawab: { $provider_name } tidak dapat diperiksa.
    }

journal.window.thinking.keys.model.provider.instructions = ketik ID model persis seperti yang dicantumkan { $provider_name }. jurnal Anda memeriksanya ke { $provider_name } sebelum menyimpan, dan Anda dapat mengubahnya kapan saja.

journal.window.thinking.keys.model.restored = { $model_name } sudah diingat. pemrosesan rahasia tetap aktif.

journal.window.thinking.keys.model.unresponsive.legacy = kunci Anda berfungsi, tetapi { $model_name } tidak menjawab: { $failure_reason }.

journal.window.thinking.keys.openai.endpoint.option = gunakan kunci API OpenAI. ini terhubung ke OpenAI sendiri. untuk penyedia lain yang kompatibel dengan OpenAI, gunakan { $endpoint_button }.

journal.window.thinking.keys.paste.provider = tempel kunci { $provider_name } Anda

journal.window.thinking.keys.provider.processing.terms = { $provider_name } akan melihat bagian jurnal Anda yang digunakan oleh pemrosesan, sesuai perjanjian Anda sendiri dengannya. { $terms_link }

journal.window.thinking.keys.provider.processing.terms.legacy = { $provider_name } akan melihat bagian jurnal Anda yang digunakan oleh pemrosesan, sesuai perjanjian Anda sendiri dengannya.

journal.window.thinking.keys.reason.network = tidak dapat menjangkau { $provider_name }. periksa koneksi Anda

journal.window.thinking.keys.reason.quota = { $provider_name } menyatakan kuotanya sedang habis

journal.window.thinking.keys.reason.rejected = { $provider_name } tidak menerimanya

journal.window.thinking.keys.reason.unknown = { $provider_name } tidak dapat diperiksa

journal.window.thinking.keys.verified.provider = kunci { $provider_name } Anda berfungsi, diperiksa { $checked_at }

journal.window.thinking.keys.worked.date = kunci { $provider_name } Anda berfungsi pada { $checked_at }

journal.window.thinking.keys.worked.undated = kunci { $provider_name } Anda berfungsi pada pemeriksaan terakhir. tanggalnya tidak diketahui.

journal.window.thinking.label.thinking.events = peristiwa pemikiran

journal.window.thinking.label.tool.calls = panggilan alat

journal.window.thinking.lane.attestation.your.journal.must.verify.the.service = jurnal Anda harus memverifikasi layanan sebelum apa pun dikirim. jika tidak dapat memverifikasi, jurnal tidak mengirimnya.

journal.window.thinking.lane.check.failed.keep.active = tidak dapat memeriksa penyiapan lokal. Anda masih dapat menggunakan { $active_lane }.

journal.window.thinking.lane.claims.no.content.is.retained.no.human = tidak ada konten yang disimpan · tidak ada manusia yang meninjaunya · tidak ada yang digunakan untuk pelatihan

journal.window.thinking.lane.current.can.continue = Anda masih dapat menggunakan { $active_lane }.

journal.window.thinking.lane.description.model.requests.stay.on.your.journal = permintaan model tetap di komputer jurnal Anda.

journal.window.thinking.lane.description.sol.pbc.runs.the.model.on = { $slot1 } menjalankan model pada GPU untuk komputasi rahasia.

journal.window.thinking.lane.description.your.journal.sends.model.requests.to = jurnal Anda mengirim permintaan model ke penyedia atau endpoint yang Anda pilih. kunci penyedia tetap di jurnal Anda.

journal.window.thinking.lane.early.access.the.services.portal.shows.how.to = portal layanan menunjukkan cara mendapatkannya.

journal.window.thinking.lane.egress.when.it.s.on.the.thinking = saat aktif, pemikiran keluar dari perangkat Anda. jurnal Anda sendiri tidak pernah keluar.

journal.window.thinking.lane.endpoint.check = periksa endpoint di { $active_lane }, lalu coba lagi.

journal.window.thinking.lane.fact.byo.computer = tidak ada model pemikiran lokal · ucapan tetap lokal

journal.window.thinking.lane.fact.byo.where = penyedia atau endpoint yang Anda pilih

journal.window.thinking.lane.fact.computer.label = di komputer jurnal Anda

journal.window.thinking.lane.fact.confidential.computer = tidak ada model pemikiran lokal

journal.window.thinking.lane.fact.confidential.where = GPU untuk komputasi rahasia yang dioperasikan oleh sol pbc

journal.window.thinking.lane.fact.local.computer = memakai beberapa GB memori saat aktif · ucapan tetap lokal

journal.window.thinking.lane.fact.local.where = tetap di komputer jurnal Anda

journal.window.thinking.lane.fact.where.label = tempat pemikiran berjalan

journal.window.thinking.lane.heading.confidential.processing = pemrosesan rahasia

journal.window.thinking.lane.label.byo.short = model sendiri

journal.window.thinking.lane.label.confidential.processing = pemrosesan rahasia

journal.window.thinking.lane.label.local = lokal

journal.window.thinking.lane.label.your.own.model = model Anda sendiri

journal.window.thinking.lane.languages.confidential = pemrosesan rahasia menggunakan model yang sama, dengan kekuatan yang sama di setiap bahasa.

journal.window.thinking.lane.languages.local = model lokal menulis paling baik dalam bahasa Inggris, Spanyol, Prancis, Italia, dan Tionghoa. dalam bahasa lain model ini lebih sering membuat kesalahan, dan dalam bahasa Thai serta Myanmar model ini sering keliru. model Anda sendiri memiliki kekuatannya sendiri.

journal.window.thinking.lane.mechanism.sol.pbc.runs.the.model.itself = { $slot1 } menjalankan sendiri modelnya pada GPU untuk komputasi rahasia di Microsoft Azure. batas perangkat keras mengecualikan host cloud dari apa yang diproses. tidak ada penyedia AI pihak ketiga di jalurnya.

journal.window.thinking.lane.retry.or.use.active = coba lagi, atau gunakan { $active_lane }.

journal.window.thinking.lane.schedule.display = di luar jam aktif · saat layar tidur

journal.window.thinking.lane.schedule.paused = di luar jam aktif · dijeda

journal.window.thinking.lane.schedule.realtime = berjalan segera

journal.window.thinking.lane.schedule.window = di luar jam aktif · { $start } sampai { $end }

journal.window.thinking.lane.sub.on.your.journal.s.computer = di komputer jurnal Anda

journal.window.thinking.lane.sub.operated.by.sol.pbc = dioperasikan oleh { $slot1 }

journal.window.thinking.lane.sub.your.key.or.your.own.endpoint = paket ChatGPT, kunci penyedia, atau endpoint

journal.window.thinking.lane.switch.byo = pemrosesan akan menggunakan model Anda sendiri. { $saved_setup } masih ada di sini.

journal.window.thinking.lane.switch.keep.current = tetap gunakan { $current_setup }

journal.window.thinking.lane.switch.local = pemrosesan akan berjalan langsung di komputer jurnal Anda. penyiapan { $current_setup } Anda tetap tersimpan. beralih kembali kapan saja.

journal.window.thinking.lane.switch.local.from.endpoint = pemrosesan akan berjalan langsung di komputer jurnal Anda. endpoint Anda tetap tersimpan. beralih kembali kapan saja.

journal.window.thinking.lane.unsupported.keep.active = komputer jurnal Anda tidak memiliki GPU yang didukung, jadi model lokal akan terlalu lambat untuk dipakai. Anda masih dapat menggunakan { $active_lane }.

journal.window.thinking.link.label.minimum.requirements = persyaratan minimum ↗

journal.window.thinking.local.download.quantity = { $received }{ $slot1 }{ $slot2 } dari{ $slot3 }{ $total }{ $slot4 }{ $slot5 }

journal.window.thinking.local.hardware.gpu.required = komputer jurnal Anda belum dapat menjalankan model lokal. komputer ini memerlukan GPU yang didukung.

journal.window.thinking.local.install.button.sized = instal model lokal ({ $size })

journal.window.thinking.local.install.note.sized = sekitar { $size } akan diunduh ke komputer jurnal Anda. pemikiran tidak otomatis beralih ke model ini, dan model ini tidak dapat dihapus dari dalam jurnal Anda.

journal.window.thinking.local.install.note.unsized = model lokal akan diunduh ke komputer jurnal Anda. pemikiran tidak otomatis beralih ke model ini, dan model ini tidak dapat dihapus dari dalam jurnal Anda.

journal.window.thinking.local.requirements.or.own.model = { $requirements_link } atau gunakan { $own_model_button }

journal.window.thinking.local.standby.battery.pill = menggunakan baterai

journal.window.thinking.local.standby.battery.reason = model lokal dilepaskan dari memori sampai komputer jurnal Anda terhubung ke daya.

journal.window.thinking.local.standby.battery.verdict = dijeda saat menggunakan baterai

journal.window.thinking.local.standby.deferred.pill = di luar jam aktif

journal.window.thinking.local.standby.deferred.reason = model lokal dilepaskan dari memori agar memori tetap bebas. model akan dimuat otomatis saat waktu di luar jam aktif dimulai.

journal.window.thinking.local.standby.deferred.verdict = menunggu waktu di luar jam aktif

journal.window.thinking.local.standby.idle.pill = siaga

journal.window.thinking.local.standby.idle.reason = model lokal membebaskan memorinya saat sudah terkini. model akan dimuat otomatis saat pekerjaan baru masuk.

journal.window.thinking.local.standby.idle.verdict = dilepaskan saat tidak ada aktivitas

journal.window.thinking.local.standby.paused.pill = dijeda

journal.window.thinking.local.standby.paused.reason = aktifkan minimal satu aturan di luar jam aktif di bawah, atau pemrosesan akan tetap dijeda.

journal.window.thinking.local.standby.paused.verdict = pemrosesan di luar jam aktif dijeda

journal.window.thinking.local.status.endpoint = endpoint

journal.window.thinking.notice.check.again.after.the.local.service = periksa lagi setelah layanan lokal stabil.

journal.window.thinking.notice.choose.another.thinking.option = pilih opsi pemikiran lain.

journal.window.thinking.notice.finish.local.setup.before.turning.on = selesaikan penyiapan lokal sebelum mengaktifkan pemikiran lokal.

journal.window.thinking.notice.local.thinking.will.stay.in.your = pemikiran lokal akan tetap di jurnal Anda setelah model siap.

journal.window.thinking.notice.try.checking.again.in.a.moment = coba periksa lagi sebentar lagi.

journal.window.thinking.notice.you.re.pointed.at.your.own = pemikiran diarahkan ke endpoint Anda sendiri. hapus endpoint itu untuk menjalankan model yang disertakan

journal.window.thinking.option.label.all = semua

journal.window.thinking.option.label.claude = Claude

journal.window.thinking.option.label.gemini = Gemini

journal.window.thinking.option.label.gpt = GPT

journal.window.thinking.pace.counted.through = dihitung hingga { $through_time }.

journal.window.thinking.pace.counted.through.with.thoughts = { $thoughts_quantity ->
       *[other] dihitung hingga { $through_time }. jam ini sejauh ini: { $thoughts_count } pemikiran.
    }

journal.window.thinking.pace.day.summary = { $day_quantity ->
       *[other] { $period }: { $day_count } pemikiran dalam satu jam pada umumnya, { $thoughts_quantity ->
           *[other] { $thoughts_count } pemikiran
        } selama { $hours_quantity ->
           *[other] { $hours_count } jam
        } berpikir, { $older_share } tentang hari-hari sebelumnya
    }

journal.window.thinking.pace.first.hour.thoughts = { $thoughts_quantity ->
       *[other] jurnal Anda sedang berpikir: { $thoughts_count } pemikiran sejauh ini pada jam ini. lajunya tampil di sini setelah jam berakhir.
    }

journal.window.thinking.pace.glance.typical.thoughts = { $thoughts_quantity ->
       *[other] { $thoughts_count } pemikiran dalam satu jam berpikir pada umumnya selama 24 jam terakhir →
    }

journal.window.thinking.pace.hour.summary = { $thoughts_quantity ->
       *[other] { $period }: { $thoughts_count } pemikiran, { $older_quantity ->
           *[other] { $older_count }
        } tentang hari-hari sebelumnya
    }

journal.window.thinking.pace.none.finished.hours = { $hours_quantity ->
       *[other] tidak ada yang selesai dalam { $hours_count } jam terakhir.
    }

journal.window.thinking.pace.period.none.finished = { $period }: tidak ada yang selesai

journal.window.thinking.pace.thinking.hours = { $hours_quantity ->
       *[other] dalam satu jam berpikir pada umumnya. jurnal Anda menyelesaikan pemikiran dalam { $finished_quantity ->
           *[other] { $finished_count }
        } dari { $hours_count } jam terakhir.
    }

journal.window.thinking.pace.typical.level = umumnya { $level }

journal.window.thinking.pace.unfinished.share = { $share } dari yang dijalankan jurnal Anda

journal.window.thinking.pressure.dismiss = tutup

journal.window.thinking.pressure.local.body = beberapa proses pemikiran lokal baru-baru ini tidak selesai. Anda dapat memindahkan pemrosesan ke luar jam aktif, beralih ke opsi di luar komputer ini, atau menjalankan jurnal Anda di komputer cadangan.

journal.window.thinking.pressure.local.body.gpu = GPU tidak memiliki cukup memori yang tersedia untuk memulai model lokal. Anda dapat memindahkan pemrosesan ke luar jam aktif, beralih ke opsi di luar komputer ini, atau menjalankan jurnal Anda di komputer cadangan.

journal.window.thinking.pressure.local.heading = pemikiran lokal bekerja keras di komputer jurnal Anda

journal.window.thinking.pressure.local.primary = jadwalkan di luar jam aktif

journal.window.thinking.pressure.local.secondary = lihat opsi di luar komputer ini

journal.window.thinking.pressure.local.tertiary = gunakan komputer cadangan

journal.window.thinking.pressure.stt.body.fallback = transkripsi ucapan lokal dijeda saat menunggu memori kosong. rekaman Anda aman dan akan mengejar ketertinggalan saat memori kosong lagi, atau Anda dapat membuka pemrosesan rahasia untuk mentranskripsi di luar komputer ini.

journal.window.thinking.pressure.stt.body.measured = transkripsi ucapan lokal dijeda karena memori kosong turun di bawah { $floor } GB ({ $available } GB kosong). rekaman Anda aman dan akan mengejar ketertinggalan saat memori kosong lagi, atau Anda dapat membuka pemrosesan rahasia untuk mentranskripsi di luar komputer ini.

journal.window.thinking.pressure.stt.heading = transkripsi ucapan sedang menunggu memori

journal.window.thinking.pressure.stt.primary = buka pemrosesan rahasia

journal.window.thinking.pressure.stt.secondary = pindahkan jurnal Anda ke komputer cadangan

journal.window.thinking.provider.local = Lokal

journal.window.thinking.response.error.confidential.off.status = pemrosesan rahasia tidak dapat dinonaktifkan. coba lagi, dan jika terus terjadi, periksa status jurnal.

journal.window.thinking.response.error.confidential.on.status = pemrosesan rahasia tidak dapat diaktifkan. coba lagi, dan jika terus terjadi, periksa status jurnal.

journal.window.thinking.response.error.key.check.status = kunci Anda tidak dapat diperiksa. coba lagi, dan jika terus terjadi, periksa status jurnal.

journal.window.thinking.response.error.log.unconfirmed.status = perubahan Anda disimpan, tetapi jurnal Anda tidak dapat mengonfirmasi entri log-nya. periksa status jurnal.

journal.window.thinking.run.read.activities = { $quantity ->
       *[other] proses ini membaca { $count } aktivitas dari { $day }.
    }

journal.window.thinking.run.read.activities.since = { $quantity ->
       *[other] proses ini membaca { $count } aktivitas dari { $day }, dan apa yang diproses jurnal Anda sejak { $start_time }.
    }

journal.window.thinking.run.read.activities.stories = { $quantity ->
       *[other] proses ini membaca { $count } aktivitas dari { $day }, dan cerita lengkap { $stories } di antaranya.
    }

journal.window.thinking.run.read.entries = { $quantity ->
       *[other] proses ini membaca { $count } entri dari { $day }.
    }

journal.window.thinking.run.read.incomplete = proses ini tidak dapat membaca semuanya dari hari itu.

journal.window.thinking.runs.all.completed = { $runs_quantity ->
       *[other] semua proses pada tanggal ini selesai ({ $runs_count }).
    }

journal.window.thinking.runs.answer.truncated = model mencapai batas sebelum menyelesaikan jawaban.

journal.window.thinking.runs.column.facet = faset

journal.window.thinking.runs.column.model = model

journal.window.thinking.runs.column.output = output

journal.window.thinking.runs.column.provider = penyedia

journal.window.thinking.runs.column.ran = dimulai

journal.window.thinking.runs.column.runtime = runtime

journal.window.thinking.runs.column.status = status

journal.window.thinking.runs.confirmation.time = terakhir dikonfirmasi { $confirmation_time }

journal.window.thinking.runs.day.none.in.facet = { $runs_quantity ->
       *[other] { $runs_count } proses pada tanggal ini, tidak ada di { $facet_name }.
    }

journal.window.thinking.runs.facet.all.completed = { $runs_quantity ->
       *[other] semua proses di { $facet_name } pada tanggal ini selesai ({ $runs_count }).
    }

journal.window.thinking.runs.failed.total = { $failed_quantity ->
       *[other] { $failed_count } gagal
    }

journal.window.thinking.runs.filter.failed.only = hanya proses yang gagal

journal.window.thinking.runs.group.completed = { $runs_quantity ->
   *[other] { $runs_count } proses { $talent_name } selesai.
}

journal.window.thinking.runs.group.completed.duration = { $runs_quantity ->
   *[other] { $runs_count } proses { $talent_name } selesai, masing-masing { $duration }.
}

journal.window.thinking.runs.group.completed.model = { $runs_quantity ->
   *[other] { $runs_count } proses { $talent_name } selesai pada { $model_name }.
}

journal.window.thinking.runs.group.completed.model.duration = { $runs_quantity ->
   *[other] { $runs_count } proses { $talent_name } selesai pada { $model_name }, masing-masing { $duration }.
}

journal.window.thinking.runs.group.failed = { $runs_quantity ->
   *[other] { $runs_count } proses { $talent_name } gagal.
}

journal.window.thinking.runs.group.failed.duration = { $runs_quantity ->
   *[other] { $runs_count } proses { $talent_name } gagal, masing-masing { $duration }.
}

journal.window.thinking.runs.group.failed.model = { $runs_quantity ->
   *[other] { $runs_count } proses { $talent_name } gagal pada { $model_name }.
}

journal.window.thinking.runs.group.failed.model.duration = { $runs_quantity ->
   *[other] { $runs_count } proses { $talent_name } gagal pada { $model_name }, masing-masing { $duration }.
}

journal.window.thinking.runs.group.model.line = dijalankan pada { $model_name }.

journal.window.thinking.runs.group.running = { $runs_quantity ->
   *[other] { $runs_count } proses { $talent_name } masih berjalan.
}

journal.window.thinking.runs.group.running.model = { $runs_quantity ->
   *[other] { $runs_count } proses { $talent_name } masih berjalan pada { $model_name }.
}

journal.window.thinking.runs.group.summary.model = { $runs_quantity ->
       *[other] { $runs_count } proses { $talent_name } pada { $model_name }.
    }

journal.window.thinking.runs.group.summary.model.duration = { $runs_quantity ->
       *[other] { $runs_count } proses { $talent_name } pada { $model_name }, masing-masing { $duration }.
    }

journal.window.thinking.runs.group.total.and.failed = { $runs_quantity ->
       *[other] { $runs_count } proses · { $failed_quantity ->
           *[other] { $failed_count }
        } gagal
    }

journal.window.thinking.runs.none.for.facet = tidak ada proses pada tanggal ini yang mencakup { $facet_name }.

journal.window.thinking.runs.show.more = { $next_quantity ->
       *[other] tampilkan { $next_count } proses lagi · { $remaining_quantity ->
           *[other] { $remaining_count }
        } tersisa
    }

journal.window.thinking.runs.status.completed = selesai

journal.window.thinking.runs.status.failed = gagal

journal.window.thinking.runs.status.running = berjalan

journal.window.thinking.runs.status.unknown = tidak diketahui

journal.window.thinking.runs.talent.exact.id = ID persis: { $talent_id }

journal.window.thinking.runs.total = { $runs_quantity ->
       *[other] { $runs_count } proses
    }

journal.window.thinking.runs.updated.days.reason = sesuatu ditambahkan atau diubah pada hari-hari ini setelah pemikiran harian terakhirnya, atau pemikirannya belum selesai.

journal.window.thinking.runs.updated.days.summary = { $quantity ->
       *[other] pemikiran belum mengejar ketertinggalan untuk { $count } hari
    }

journal.window.thinking.runs.updated.days.year = { $quantity ->
       *[other] { $year } · { $count } hari
    }

journal.window.thinking.schedule.awake.mac.desktop = jurnal Anda hanya melakukan pemrosesan selama rentang waktu ini saat mac Anda aktif. buka Pengaturan Sistem, pilih Energi, dan aktifkan "Cegah tidur otomatis saat layar mati". jurnal Anda menahan pekerjaan model saat mac terbangun sebentar di latar belakang.

journal.window.thinking.schedule.awake.mac.laptop = jurnal Anda hanya melakukan pemrosesan selama rentang waktu ini saat mac Anda aktif. buka Pengaturan Sistem, pilih Baterai, lalu Pilihan, dan aktifkan "Cegah tidur otomatis jika adaptor daya terhubung saat layar mati", yang berfungsi saat terhubung ke daya dengan penutup terbuka. jurnal Anda menahan pekerjaan model saat mac terbangun sebentar di latar belakang.

journal.window.thinking.schedule.awake.other = jurnal Anda hanya melakukan pemrosesan dalam rentang waktu ini selama komputer jurnal Anda tetap aktif.

journal.window.thinking.schedule.battery.label = jeda pemrosesan saat menggunakan baterai

journal.window.thinking.schedule.battery.note = pemikiran ditahan dan model lokal dilepaskan dari memori sampai komputer jurnal Anda terhubung ke daya.

journal.window.thinking.schedule.display.label = saat layar tidur

journal.window.thinking.schedule.display.sub = menunggu dua menit setelah layar mati sebelum memulai.

journal.window.thinking.schedule.display.windows = deteksi tidur layar belum tersedia di windows.

journal.window.thinking.schedule.heading = kapan jurnal Anda melakukan pemrosesan

journal.window.thinking.schedule.intro = jaga komputer jurnal Anda tetap tenang di siang hari dengan memindahkan pemrosesan ke luar jam aktif atau melepaskan model lokal dari memori saat sudah terkini.

journal.window.thinking.schedule.mode.deferred.label = hanya di luar jam aktif

journal.window.thinking.schedule.mode.deferred.sub = menahan pemrosesan sampai salah satu aturan di bawah terpenuhi.

journal.window.thinking.schedule.mode.realtime.label = segera

journal.window.thinking.schedule.mode.realtime.sub = memproses rekaman dan layar baru saat masuk.

journal.window.thinking.schedule.no.active.rule = aktifkan minimal satu aturan di luar jam aktif, atau pemrosesan akan tetap dijeda.

journal.window.thinking.schedule.save = simpan jadwal

journal.window.thinking.schedule.save.error = tidak dapat menyimpan jadwal. coba lagi.

journal.window.thinking.schedule.saved = jadwal disimpan.

journal.window.thinking.schedule.unload.label = lepaskan model lokal dari memori saat tidak berpikir

journal.window.thinking.schedule.unload.note = memori model lokal dibebaskan setelah 10 menit tanpa aktivitas atau selama jam aktif, dan model dimuat ulang secara otomatis saat diperlukan.

journal.window.thinking.schedule.window.from = dari

journal.window.thinking.schedule.window.label = selama rentang waktu harian

journal.window.thinking.schedule.window.same.time = waktu mulai dan selesai harus berbeda, atau rentang waktu tetap tertutup.

journal.window.thinking.schedule.window.to = sampai

journal.window.thinking.section.heading.claude = Claude

journal.window.thinking.section.heading.gemini = Gemini

journal.window.thinking.section.heading.gpt = GPT

journal.window.thinking.section.heading.local = lokal

journal.window.thinking.section.heading.run.instructions = instruksi proses

journal.window.thinking.section.heading.runs = proses

journal.window.thinking.section.heading.saved.request = permintaan tersimpan

journal.window.thinking.section.heading.thoughts.per.hour = pemikiran per jam

journal.window.thinking.section.heading.where.the.thinking.happens = tempat pemikiran berlangsung

journal.window.thinking.section.heading.your.journal.s.computer.can.t = komputer jurnal Anda tidak dapat menjalankan pemikiran lokal

journal.window.thinking.setup.spare.body = Anda juga dapat menjalankan jurnal Anda di komputer desktop cadangan atau komputer yang selalu menyala lalu terhubung ke sana dari komputer ini melalui jaringan Anda. selesaikan penyiapan di sini terlebih dahulu, atau instal solstone di komputer itu saja.

journal.window.thinking.setup.spare.summary = menggunakan komputer cadangan untuk jurnal Anda?

journal.window.thinking.spare.footer.link = jalankan jurnal Anda di komputer cadangan →

journal.window.thinking.spare.footer.prompt = ingin menjaga komputer harian Anda tetap ringan sepenuhnya?

journal.window.thinking.spare.heading = jalankan jurnal Anda di komputer cadangan

journal.window.thinking.spare.intro = jurnal Anda dapat berada di komputer desktop lama atau komputer yang selalu menyala di rumah sementara komputer harian Anda tetap ringan dan terhubung melalui jaringan Anda. jurnal Anda tetap pribadi dan hanya milik Anda.

journal.window.thinking.spare.step1.action = buka cadangan

journal.window.thinking.spare.step1.body = aktifkan cadangan terenkripsi dan simpan kunci pemulihan Anda agar riwayat Anda pindah dengan rapi.

journal.window.thinking.spare.step1.heading = 1. cadangkan jurnal ini

journal.window.thinking.spare.step2.action = buka panduan instalasi

journal.window.thinking.spare.step2.body = instal solstone di komputer cadangan lalu pilih "pulihkan dari cadangan" saat penyiapan.

journal.window.thinking.spare.step2.heading = 2. instal solstone di komputer cadangan

journal.window.thinking.spare.step3.body = setelah komputer cadangan berjalan, buka jaringan di komputer cadangan untuk memasangkan komputer harian Anda agar Anda dapat membaca, mencari, dan berbagi dengan jurnal Anda melalui jaringan Anda.

journal.window.thinking.spare.step3.heading = 3. pasangkan komputer harian Anda

journal.window.thinking.status.active = aktif

journal.window.thinking.status.off = nonaktif

journal.window.thinking.status.text.about.older.days = tentang hari-hari sebelumnya

journal.window.thinking.status.text.add.a.key.or.endpoint = atau gunakan kunci / endpoint →

journal.window.thinking.status.text.continue.in.browser = lanjutkan di browser →

journal.window.thinking.status.text.details = detail →

journal.window.thinking.status.text.downloading.the.local.model = mengunduh model lokal.

journal.window.thinking.status.text.manage = kelola →

journal.window.thinking.status.text.manage.endpoint = kelola endpoint →

journal.window.thinking.status.text.no.busy.hour.yet = belum ada jam sibuk

journal.window.thinking.status.text.not.available = tidak tersedia

journal.window.thinking.status.text.not.in.use.while.confidential.processing = tidak digunakan selama pemrosesan rahasia aktif.

journal.window.thinking.status.text.not.in.use.while.your.own = tidak digunakan selama endpoint Anda sendiri diatur.

journal.window.thinking.status.text.of.the.thinking.was.about.older = dari pemikiran tentang hari-hari sebelumnya

journal.window.thinking.status.text.older.days = hari-hari sebelumnya

journal.window.thinking.status.text.one.at.a.time.the.one = satu per satu. yang bertitik aktif saat ini.

journal.window.thinking.status.text.pick.a.different.provider = ‹ pilih penyedia lain

journal.window.thinking.status.text.pick.one.of.these.or.choose = pilih salah satu, atau pilih nanti.

journal.window.thinking.status.text.pick.one.use.local.when.it = pilih satu: jalankan lokal di komputer jurnal Anda, gunakan pemrosesan rahasia, atau hubungkan model Anda sendiri.

journal.window.thinking.status.text.recent.days = hari-hari terakhir

journal.window.thinking.status.text.right.now = sekarang

journal.window.thinking.status.text.run.a.thinking.model.right.in = jalankan model pemikiran langsung di jurnal Anda.

journal.window.thinking.status.text.set.up = siapkan →

journal.window.thinking.status.text.set.up.the.bundled.model = siapkan model yang disertakan →

journal.window.thinking.status.text.thinking = ‹ pemikiran

journal.window.thinking.status.text.thoughts.that.day = pemikiran hari itu

journal.window.thinking.status.text.turn.off.confidential.processing.first.then = nonaktifkan pemrosesan rahasia terlebih dahulu, lalu beralih ke model lokal yang disertakan.

journal.window.thinking.status.text.turn.on.local = aktifkan lokal →

journal.window.thinking.status.text.typical.hour = jam pada umumnya

journal.window.thinking.status.text.use.a.google.ai.studio.key = gunakan kunci Google AI Studio.

journal.window.thinking.status.text.using.endpoint.manage = memakai endpoint · kelola →

journal.window.thinking.status.text.you.can.switch.back.anytime = Anda dapat beralih kembali kapan saja.

journal.window.thinking.status.text.you.re.pointed.at.your.own = pemikiran diarahkan ke endpoint Anda sendiri. hapus endpoint itu untuk menjalankan model yang disertakan

journal.window.thinking.status.text.your.journal.hasn.t.finished.any = jurnal Anda belum menyelesaikan pemikiran apa pun dalam 30 hari terakhir. setelah selesai, lajunya tampil di sini.

journal.window.thinking.sub.bundled.local.thinking.isn.t.available = pemikiran lokal yang disertakan tidak tersedia di tempat jurnal Anda berada.

journal.window.thinking.sub.checking.local.readiness = memeriksa kesiapan lokal.

journal.window.thinking.sub.couldn.t.check.local.setup = tidak dapat memeriksa penyiapan lokal

journal.window.thinking.sub.couldn.t.get.local.thinking.ready = tidak dapat menyiapkan pemikiran lokal

journal.window.thinking.sub.local.setup.is.not.finished.yet = penyiapan lokal belum selesai

journal.window.thinking.sub.local.thinking.isn.t.ready.yet = pemikiran lokal belum siap

journal.window.thinking.sub.setting.up.a.local.model = menyiapkan model lokal…

journal.window.thinking.sub.starting.the.local.model = memulai model lokal…

journal.window.thinking.sub.you.re.pointed.at.your.own = pemikiran diarahkan ke endpoint Anda sendiri

journal.window.thinking.sub.your.journal.s.computer.can.run = komputer jurnal Anda dapat menjalankan model lokal

journal.window.thinking.sub.your.journal.s.computer.can.t = komputer jurnal Anda belum dapat menjalankannya

journal.window.thinking.sub.your.journal.s.computer.can.t.variant2 = komputer jurnal Anda tidak dapat menjalankan pemikiran lokal

journal.window.thinking.sub.your.journal.s.computer.needs.more = komputer jurnal Anda memerlukan lebih banyak memori untuk pemikiran lokal

journal.window.thinking.sub.your.own.endpoint.didn.t.answer = endpoint Anda sendiri tidak menjawab

journal.window.thinking.text.loading.thinking.settings = memuat pengaturan pemikiran…

journal.window.thinking.thinking.brain.headline.can.t.reach.confidential.processing.right = tidak dapat menjangkau pemrosesan rahasia saat ini

journal.window.thinking.thinking.brain.headline.checking.on.thinking = memeriksa pemikiran

journal.window.thinking.thinking.brain.headline.confidential.processing.isn.t.active.for = pemrosesan rahasia tidak aktif untuk akses masuk ini

journal.window.thinking.thinking.brain.headline.local.thinking.isn.t.running = pemikiran lokal tidak berjalan

journal.window.thinking.thinking.brain.headline.setting.up.local.thinking = menyiapkan pemikiran lokal

journal.window.thinking.thinking.brain.headline.thinking.is.ready = pemikiran siap

journal.window.thinking.thinking.brain.headline.thinking.isn.t.set.up.yet = pemikiran belum disiapkan

journal.window.thinking.thinking.brain.headline.thinking.needs.attention = pemikiran perlu perhatian

journal.window.thinking.thinking.brain.headline.thinking.status.unavailable = status pemikiran tidak tersedia

journal.window.thinking.thinking.brain.reason.a.check.is.already.running = pemeriksaan sudah berjalan

journal.window.thinking.thinking.brain.reason.chatgpt.usage.limit.reached = batas penggunaan ChatGPT tercapai

journal.window.thinking.thinking.brain.reason.checking.now = memeriksa sekarang

journal.window.thinking.thinking.brain.reason.confidential.processing.isn.t.active.for = pemrosesan rahasia tidak aktif untuk akses masuk ini

journal.window.thinking.thinking.brain.reason.couldn.t.connect.to.the.model = tidak dapat terhubung ke model

journal.window.thinking.thinking.brain.reason.couldn.t.connect.to.the.provider = tidak dapat terhubung ke penyedia

journal.window.thinking.thinking.brain.reason.couldn.t.reach.the.service.to = tidak dapat menjangkau layanan untuk memverifikasinya

journal.window.thinking.thinking.brain.reason.hardware.verification.is.unavailable = verifikasi perangkat keras tidak tersedia

journal.window.thinking.thinking.brain.reason.it.needs.supported.hardware = memerlukan perangkat keras yang didukung

journal.window.thinking.thinking.brain.reason.no.key.added.yet = belum ada kunci yang ditambahkan

journal.window.thinking.thinking.brain.reason.not.checked.yet = belum diperiksa

journal.window.thinking.thinking.brain.reason.nothing.chosen.yet = belum ada yang dipilih

journal.window.thinking.thinking.brain.reason.ok = ok

journal.window.thinking.thinking.brain.reason.signed.out.of.chatgpt = sudah keluar dari ChatGPT

journal.window.thinking.thinking.brain.reason.the.answer.couldn.t.be.read = jawaban tidak dapat dibaca

journal.window.thinking.thinking.brain.reason.the.check.couldn.t.finish = pemeriksaan tidak dapat selesai

journal.window.thinking.thinking.brain.reason.the.check.was.cut.short = pemeriksaan terpotong

journal.window.thinking.thinking.brain.reason.the.key.was.refused = kunci ditolak

journal.window.thinking.thinking.brain.reason.the.last.check.can.t.be = pemeriksaan terakhir tidak dapat dibaca

journal.window.thinking.thinking.brain.reason.the.last.check.didn.t.finish = pemeriksaan terakhir tidak selesai

journal.window.thinking.thinking.brain.reason.the.last.check.is.out.of = pemeriksaan terakhir sudah usang

journal.window.thinking.thinking.brain.reason.the.last.check.was.interrupted = pemeriksaan terakhir terputus

journal.window.thinking.thinking.brain.reason.the.local.model.changed.since.it = model lokal berubah sejak diperiksa

journal.window.thinking.thinking.brain.reason.the.local.model.isn.t.installed = model lokal belum diinstal

journal.window.thinking.thinking.brain.reason.the.local.model.isn.t.running = model lokal tidak berjalan

journal.window.thinking.thinking.brain.reason.the.local.model.s.status.can = status model lokal tidak dapat dibaca

journal.window.thinking.thinking.brain.reason.the.local.model.s.status.is = status model lokal sudah usang

journal.window.thinking.thinking.brain.reason.the.local.model.stopped.responding = model lokal berhenti merespons

journal.window.thinking.thinking.brain.reason.the.model.didn.t.answer.the = model tidak menjawab pemeriksaan

journal.window.thinking.thinking.brain.reason.the.model.didn.t.answer.the.variant2 = model tidak menjawab sebagaimana mestinya

journal.window.thinking.thinking.brain.reason.the.model.isn.t.available.right = model tidak tersedia saat ini

journal.window.thinking.thinking.brain.reason.the.model.wasn.t.found = model tidak ditemukan

journal.window.thinking.thinking.brain.reason.the.provider.s.usage.limit.was = batas penggunaan penyedia tercapai

journal.window.thinking.thinking.brain.reason.the.request.was.turned.down = permintaan ditolak

journal.window.thinking.thinking.brain.reason.the.service.didn.t.pass.verification = layanan tidak lolos verifikasi

journal.window.thinking.thinking.brain.reason.the.thinking.settings.need.fixing = pengaturan pemikiran perlu diperbaiki

journal.window.thinking.thinking.brain.reason.this.chatgpt.account.isn.t.eligible = akun ChatGPT ini tidak memenuhi syarat

journal.window.thinking.thinking.brain.reason.your.endpoint.isn.t.fully.set = endpoint Anda belum selesai disiapkan

journal.window.thinking.thinking.brain.reason.your.journal.needs.to.verify.the = jurnal Anda perlu memverifikasi layanan lagi

journal.window.thinking.thinking.component.status.unknown.unknown = tidak diketahui

journal.window.thinking.thinking.response.error.or.detail.a.required.field.is.missing = ada kolom wajib yang belum diisi.

journal.window.thinking.thinking.response.error.or.detail.attempt.id.is.required = attempt_id wajib diisi

journal.window.thinking.thinking.response.error.or.detail.byo.local.endpoint.is.active = endpoint lokal milik Anda sendiri aktif

journal.window.thinking.thinking.response.error.or.detail.choose.which.model.to.use.with = pilih terlebih dahulu model yang akan digunakan dengan kunci Anda.

journal.window.thinking.thinking.response.error.or.detail.confidential.processing.couldn.t.be.turned = pemrosesan rahasia tidak dapat dinonaktifkan. coba lagi, dan jika terus terjadi, periksa status jurnal.

journal.window.thinking.thinking.response.error.or.detail.confidential.processing.couldn.t.be.turned.variant2 = pemrosesan rahasia tidak dapat diaktifkan. coba lagi, dan jika terus terjadi, periksa status jurnal.

journal.window.thinking.thinking.response.error.or.detail.confidential.processing.is.already.being.turned = pemrosesan rahasia sedang diaktifkan. selesaikan pengaktifannya di portal layanan.

journal.window.thinking.thinking.response.error.or.detail.confidential.processing.is.already.set.up = pemrosesan rahasia sudah disiapkan.

journal.window.thinking.thinking.response.error.or.detail.confidential.processing.is.not.active = pemrosesan rahasia tidak aktif.

journal.window.thinking.thinking.response.error.or.detail.endpoint.url.must.be.an.http = endpoint_url harus berupa URL http atau https dengan host

journal.window.thinking.thinking.response.error.or.detail.local.status.can.t.be.changed = status lokal tidak dapat diubah saat ini; periksa lagi

journal.window.thinking.thinking.response.error.or.detail.local.status.changed.check.again = status lokal berubah; periksa lagi

journal.window.thinking.thinking.response.error.or.detail.local.thinking.can.t.start.on = pemikiran lokal tidak dapat dimulai di komputer jurnal Anda.

journal.window.thinking.thinking.response.error.or.detail.model.must.be.a.non.empty = model harus berupa string yang tidak kosong.

journal.window.thinking.thinking.response.error.or.detail.no.data.provided = Tidak ada data yang diberikan

journal.window.thinking.thinking.response.error.or.detail.one.of.those.values.couldn.t = salah satu nilai itu tidak dapat dipakai.

journal.window.thinking.thinking.response.error.or.detail.operation.already.running = operasi sudah berjalan

journal.window.thinking.thinking.response.error.or.detail.runtime.retry.requires.the.current.recovery = percobaan ulang runtime memerlukan status pemulihan saat ini

journal.window.thinking.thinking.response.error.or.detail.that.request.had.no.data.in = permintaan itu tidak berisi data.

journal.window.thinking.thinking.response.error.or.detail.that.setting.couldn.t.be.saved = pengaturan itu tidak dapat disimpan karena satu nilai tidak valid.

journal.window.thinking.thinking.response.error.or.detail.that.url.needs.to.start.with = URL itu harus dimulai dengan http:// atau https:// dan menyebutkan host.

journal.window.thinking.thinking.response.error.or.detail.those.settings.couldn.t.be.saved = pengaturan itu tidak dapat disimpan sekarang karena sedang sibuk. coba lagi sebentar lagi.

journal.window.thinking.thinking.response.error.or.detail.value.must.be.a.string = value harus berupa string

journal.window.thinking.thinking.response.error.or.detail.value.must.not.be.empty = value tidak boleh kosong

journal.window.thinking.thinking.response.error.or.detail.your.change.was.saved.but.your = perubahan Anda disimpan, tetapi jurnal Anda tidak dapat mengonfirmasi entri log-nya. periksa status jurnal.

journal.window.thinking.thinking.response.error.or.detail.your.key.couldn.t.be.checked = kunci Anda tidak dapat diperiksa. coba lagi, dan jika terus terjadi, periksa status jurnal.

journal.window.thinking.thinking.response.error.or.detail.your.settings.are.busy.try.again = pengaturan Anda sedang sibuk. coba lagi.

journal.window.thinking.tooltip.this.run.left.no.log = proses ini tidak meninggalkan log

journal.window.thinking.visible.text.active = aktif

journal.window.thinking.visible.text.all = semua

journal.window.thinking.visible.text.all.runs.for.this.day = semua proses untuk tanggal ini

journal.window.thinking.visible.text.busiest.hour = jam tersibuk

journal.window.thinking.visible.text.catching.up = mengejar ketertinggalan

journal.window.thinking.visible.text.check.back.soon = periksa lagi nanti.

journal.window.thinking.visible.text.checking = memeriksa

journal.window.thinking.visible.text.checking.local.readiness = memeriksa kesiapan lokal

journal.window.thinking.visible.text.couldn.t.load.runs = tidak dapat memuat proses

journal.window.thinking.visible.text.couldn.t.load.that.output = tidak dapat memuat output itu

journal.window.thinking.visible.text.couldn.t.load.that.run = tidak dapat memuat proses itu

journal.window.thinking.visible.text.couldn.t.load.the.current.template = tidak dapat memuat templat saat ini

journal.window.thinking.visible.text.didn.t.finish = tidak selesai

journal.window.thinking.visible.text.each.thought.is.one.run.your = setiap pemikiran adalah satu proses yang diselesaikan jurnal Anda, dihitung pada jam selesainya.

journal.window.thinking.visible.text.it.needs.supported.hardware = memerlukan perangkat keras yang didukung.

journal.window.thinking.visible.text.loading.current.template = memuat templat saat ini…

journal.window.thinking.visible.text.loading.output = memuat output…

journal.window.thinking.visible.text.loading.run.details = memuat detail proses…

journal.window.thinking.visible.text.loading.runs = memuat proses…

journal.window.thinking.visible.text.loading.thinking.settings = memuat pengaturan pemikiran…

journal.window.thinking.visible.text.loading.your.processing.setup = memuat penyiapan pemrosesan Anda…

journal.window.thinking.visible.text.minimum.requirements = persyaratan minimum ↗

journal.window.thinking.visible.text.no.failed.runs.match.this.view = tidak ada proses gagal yang cocok dengan tampilan ini

journal.window.thinking.visible.text.no.request.text.was.saved.for = tidak ada teks permintaan yang disimpan untuk proses ini.

journal.window.thinking.visible.text.no.runs.in.this.facet.on = tidak ada proses di faset ini pada tanggal ini

journal.window.thinking.visible.text.no.runs.of.this.kind.on = tidak ada proses jenis ini pada tanggal ini

journal.window.thinking.visible.text.no.runs.on.this.day = tidak ada proses pada tanggal ini

journal.window.thinking.visible.text.no.runs.on.this.day.match = tidak ada proses pada tanggal ini yang cocok dengan tampilan saat ini. coba semua proses atau hari lain.

journal.window.thinking.visible.text.off = nonaktif

journal.window.thinking.visible.text.older.days = hari-hari sebelumnya

journal.window.thinking.visible.text.one.at.a.time.the.one = satu per satu. yang bertitik aktif saat ini.

journal.window.thinking.visible.text.pick = pilih

journal.window.thinking.visible.text.reading.your.journal.s.thinking = membaca pemikiran jurnal Anda…

journal.window.thinking.visible.text.recent.days = hari-hari terakhir

journal.window.thinking.visible.text.run.a.thinking.model.right.in = jalankan model pemikiran langsung di jurnal Anda.

journal.window.thinking.visible.text.run.log = log proses

journal.window.thinking.visible.text.runs.appear.here.when.processing.takes = proses muncul di sini saat pemrosesan berlangsung.

journal.window.thinking.visible.text.show.all.facets = tampilkan semua faset

journal.window.thinking.visible.text.show.all.runs = tampilkan semua proses

journal.window.thinking.visible.text.still.working = masih diproses…

journal.window.thinking.visible.text.stored.text = teks tersimpan

journal.window.thinking.visible.text.thinking.hasn.t.caught.up.with = pemikiran belum mengejar ketertinggalan untuk hari-hari ini:

journal.window.thinking.visible.text.this.run.doesn.t.have.a = proses ini tidak memiliki output tersimpan.

journal.window.thinking.visible.text.this.run.is.still.in.progress = proses ini masih berlangsung.

journal.window.thinking.visible.text.this.uses.the.current.template.and = ini menggunakan templat dan pengaturan saat ini, bukan instruksi lengkap yang digunakan oleh proses ini. placeholder mungkin belum terisi.

journal.window.thinking.visible.text.thoughts.per.hour = pemikiran per jam

journal.window.thinking.visible.text.thoughts.per.hour.couldn.t.be = pemikiran per jam tidak dapat dibaca.

journal.window.thinking.visible.text.try.again = coba lagi

journal.window.thinking.visible.text.typical.hour = jam pada umumnya

journal.window.thinking.visible.text.use.a.google.ai.studio.key = gunakan kunci Google AI Studio.

journal.window.thinking.visible.text.use.an.anthropic.api.key = gunakan kunci API Anthropic.

journal.window.thinking.visible.text.use.an.openai.api.key = gunakan kunci API OpenAI.

journal.window.thinking.visible.text.you.re.pointed.at.your.own = pemikiran diarahkan ke endpoint Anda sendiri. hapus endpoint itu untuk menjalankan model yang disertakan

journal.window.thinking.window.explanation.checking.whether.your.journal.s.computer = memeriksa apakah komputer jurnal Anda dapat menjalankan model lokal.

journal.window.thinking.window.explanation.choose.another.thinking.option.your.journal = pilih opsi pemikiran lain. jurnal Anda menyimpan semuanya sampai Anda melakukannya.

journal.window.thinking.window.explanation.choose.or.check.your.model.in = pilih atau periksa model Anda di penyiapan.

journal.window.thinking.window.explanation.choose.where.the.thinking.happens.your = pilih tempat pemikiran berlangsung. jurnal Anda menyimpan semuanya sampai Anda melakukannya.

journal.window.thinking.window.explanation.couldn.t.check.local.setup = tidak dapat memeriksa penyiapan lokal.

journal.window.thinking.window.explanation.couldn.t.check.local.setup.check = tidak dapat memeriksa penyiapan lokal. periksa lagi sebentar lagi.

journal.window.thinking.window.explanation.couldn.t.finish.that.request = tidak dapat menyelesaikan permintaan itu.

journal.window.thinking.window.explanation.couldn.t.get.local.thinking.ready = tidak dapat menyiapkan pemikiran lokal.

journal.window.thinking.window.explanation.couldn.t.tell.whether.your.journal = tidak dapat memastikan apakah komputer jurnal Anda dapat menjalankan model lokal.

journal.window.thinking.window.explanation.each.day.of.the.last.by = setiap hari dari 30 hari terakhir, menurut jam pada umumnya di hari itu

journal.window.thinking.window.explanation.each.hour.of.the.last = setiap jam dari 24 jam terakhir

journal.window.thinking.window.explanation.each.hour.of.the.last.days = setiap jam dari 7 hari terakhir

journal.window.thinking.window.explanation.finish.setting.up.confidential.processing = selesaikan penyiapan pemrosesan rahasia

journal.window.thinking.window.explanation.finish.setting.up.confidential.processing.your = selesaikan penyiapan pemrosesan rahasia. jurnal Anda menyimpan semuanya sampai Anda melakukannya.

journal.window.thinking.window.explanation.finish.setting.up.local.thinking = selesaikan penyiapan pemikiran lokal

journal.window.thinking.window.explanation.finish.setting.up.local.thinking.your = selesaikan penyiapan pemikiran lokal. jurnal Anda menyimpan semuanya sampai Anda melakukannya.

journal.window.thinking.window.explanation.finish.setting.up.your.own.model = selesaikan penyiapan model Anda sendiri

journal.window.thinking.window.explanation.finish.setting.up.your.own.model.variant2 = selesaikan penyiapan model Anda sendiri. jurnal Anda menyimpan semuanya sampai Anda melakukannya.

journal.window.thinking.window.explanation.installed.but.it.won.t.start = diinstal, tetapi tidak mau berjalan di komputer jurnal Anda.

journal.window.thinking.window.explanation.installed.waiting.for.processing.to.confirm = diinstal. menunggu pemrosesan mengonfirmasi bahwa ini sudah siap.

journal.window.thinking.window.explanation.local.setup.couldn.t.be.cancelled = penyiapan lokal tidak dapat dibatalkan. periksa lagi sebentar lagi.

journal.window.thinking.window.explanation.local.setup.didn.t.start.check = penyiapan lokal tidak dimulai. periksa lagi sebentar lagi.

journal.window.thinking.window.explanation.local.setup.is.already.running.check = penyiapan lokal sudah berjalan. periksa lagi sebentar lagi.

journal.window.thinking.window.explanation.local.thinking.couldn.t.be.turned = pemikiran lokal tidak dapat diaktifkan. coba lagi sebentar lagi.

journal.window.thinking.window.explanation.local.thinking.is.getting.ready.your = pemikiran lokal sedang disiapkan. jurnal Anda menyimpan semuanya sampai pemikiran lokal siap.

journal.window.thinking.window.explanation.local.thinking.isn.t.available.where = pemikiran lokal tidak tersedia di tempat jurnal Anda berada

journal.window.thinking.window.explanation.local.thinking.isn.t.ready.yet = pemikiran lokal belum siap.

journal.window.thinking.window.explanation.no.detail.was.recorded.for.this = tidak ada detail yang tercatat untuk langkah ini

journal.window.thinking.window.explanation.not.set.up.on.your.journal = belum disiapkan di komputer jurnal Anda.

journal.window.thinking.window.explanation.point.at.a.bar.or.select = ketuk atau arahkan ke batang, atau pilih grafik dan gunakan tombol panah.

journal.window.thinking.window.explanation.qwen.b.local = Qwen 3.5 4B (lokal)

journal.window.thinking.window.explanation.some.run.details.aren.t.available = beberapa detail proses tidak tersedia saat ini.

journal.window.thinking.window.explanation.that.run.isn.t.available = proses itu tidak tersedia.

journal.window.thinking.window.explanation.tool.call.did.not.complete = panggilan alat tidak selesai

journal.window.thinking.window.explanation.your.journal.s.computer.can.t = komputer jurnal Anda tidak dapat menjalankan pemikiran lokal

journal.window.thinking.window.explanation.your.journal.s.computer.can.t.variant2 = komputer jurnal Anda tidak dapat menjalankan pemikiran lokal. pilih cara lain saat Anda siap. jurnal Anda menyimpan semuanya sampai saat itu.

journal.window.thinking.window.explanation.your.model.is.ready.you.can = model Anda sudah siap. Anda dapat mengubahnya di penyiapan.

journal.window.thinking.window.explanation.your.own.endpoint.couldn.t.be = endpoint Anda sendiri tidak dapat dihapus. coba lagi sebentar lagi.

journal.window.thinking.window.state.text.a.saved.key = kunci tersimpan

journal.window.thinking.window.state.text.confidential.processing = Pemrosesan rahasia

journal.window.thinking.window.state.text.continue.in.browser = lanjutkan di browser →

journal.window.thinking.window.state.text.couldn.t.check = tidak dapat memeriksa

journal.window.thinking.window.state.text.did.not.complete = tidak selesai

journal.window.thinking.window.state.text.endpoint.cleared = endpoint dihapus

journal.window.thinking.window.state.text.endpoint.saved = endpoint disimpan

journal.window.thinking.window.state.text.entity.detection = deteksi entitas

journal.window.thinking.window.state.text.entity.facts = fakta entitas

journal.window.thinking.window.state.text.just.now = baru saja

journal.window.thinking.window.state.text.not.active = tidak aktif

journal.window.thinking.window.state.text.not.ready = belum siap

journal.window.thinking.window.state.text.not.yet = belum

journal.window.thinking.window.state.text.possible.names = kemungkinan nama

journal.window.thinking.window.state.text.run.log = log proses

journal.window.thinking.window.state.text.screen.descriptions = deskripsi layar

journal.window.thinking.window.state.text.setup.needed = perlu penyiapan

journal.window.thinking.window.state.text.still.running = masih berjalan

journal.window.thinking.window.state.text.thinking.events = peristiwa pemikiran

journal.window.thinking.window.state.text.tool.calls = panggilan alat

journal.window.thinking.window.state.text.under = di bawah 1%

journal.window.thinking.window.state.text.your.endpoint = endpoint Anda

journal.setup.welcome.speech.waits = mengubah ucapan { $language } menjadi teks belum siap, sehingga rekaman audio Anda menunggu di jurnal Anda. rekaman tersebut ditranskripsi secara otomatis setelah fitur itu siap untuk jurnal Anda.

journal.window.thinking.runs.all.day = proses untuk { $day }

journal.window.thinking.runs.find.experiences = menemukan pengalaman dalam satu faset

journal.window.thinking.runs.quoted.task = "{ $task }"

journal.window.thinking.runs.review.experiences = memeriksa pengalaman yang tumpang tindih

journal.window.thinking.runs.suggest.facts = mengusulkan fakta tentang entitas

journal.window.speakers.source.system = audio sistem

journal.window.speakers.source.imported = diimpor

journal.window.speakers.error.voice.required = buka lagi suara ini. di terminal, jalankan `solstone call speakers presence CLUSTER_ID`. lalu coba lagi memberi nama atau mengabaikan suara ini dengan `--lines-digest CODE`.

journal.window.speakers.error.voice.update = perbarui solstone untuk memberi nama suara ini.

journal.window.speakers.line.confirm.refresh = pembicara dikonfirmasi. jurnal Anda akan memperbarui ringkasan.

journal.window.speakers.line.correct.refresh = baris dikoreksi. jurnal Anda akan memperbarui ringkasan.

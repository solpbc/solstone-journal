journal.cli.about.os.release.unavailable = about: { $release_file } tidak tersedia: { $error }

journal.cli.about.resource.unavailable = informasi tentang jurnal tidak dapat dibaca. periksa apakah jurnal Anda sedang berjalan, lalu coba lagi.

journal.cli.about.usage.journal = usage: { $syntax }

journal.cli.about.usage.remote = usage: { $syntax }

journal.cli.client.date.short = { $weekday } { $day } { $month }

journal.cli.client.date.short.year = { $weekday } { $day } { $month } '{ $year }

journal.cli.client.erase.backups.conflict = Kesalahan: pilih { $from_backups } atau { $skip_backups }, bukan keduanya.

journal.cli.client.erase.backups.missing = Kesalahan: pencadangan belum disiapkan, jadi tidak ada cadangan yang perlu dibersihkan dari item ini.

journal.cli.client.erase.backups.next = Selanjutnya, item akan dikeluarkan dari cadangan Anda.

journal.cli.client.erase.backups.resume = Item akan dikeluarkan dari cadangan Anda setelah Anda melanjutkan pencadangan.

journal.cli.client.erase.backups.unavailable.here = kesalahan: jurnal Anda tidak dapat menghapus item dari cadangan Anda. sertakan { $skip_backups } untuk menghapus permanen hanya dari jurnal Anda.

journal.cli.client.erase.backups.unchecked = Kesalahan: jurnal Anda tidak dapat memeriksa cadangan Anda saat ini. Coba lagi, atau berikan { $skip_backups } untuk menghapus permanen tanpa mengeluarkannya dari cadangan Anda.

journal.cli.client.error.detail = Kesalahan: { $detail }

journal.cli.client.error.malformed = respons jurnal tidak dapat dibaca.

journal.cli.client.error.not.set.up = jurnal Anda belum disiapkan. selesaikan penyiapan, lalu coba lagi.

journal.cli.client.error.port.closed = akses lokal melalui port ini ditutup. gunakan akun yang menjalankan jurnal Anda, pastikan jurnal yang tepat sudah dipilih, lalu coba lagi tanpa { $variable }.

journal.cli.client.error.target.unavailable = tidak dapat terhubung ke jurnal yang dipilih. periksa apakah jurnal sedang berjalan dan apakah socket atau port tersebut miliknya. untuk memilih port TCP, atur { $variable }.

journal.cli.client.error.target.unavailable.v2 = tidak dapat terhubung ke jurnal yang dipilih. pastikan jurnal Anda sedang berjalan (jalankan { $up_cmd }, buka aplikasi jurnal, atau periksa { $doctor_cmd }), atau atur { $variable } untuk memilih port TCP. untuk menghubungkan agen pemrograman, jalankan { $mcp_cmd }.

journal.cli.client.error.timeout = Jurnal tidak merespons tepat waktu.

journal.cli.client.error.unreachable = jurnal Anda tidak dapat dihubungi melalui { $http }.

journal.cli.client.error.unreachable.v2 = tidak dapat terhubung ke jurnal Anda melalui { $http }. pastikan jurnal Anda sedang berjalan (jalankan { $up_cmd }, buka aplikasi jurnal, atau periksa { $doctor_cmd }). untuk menghubungkan agen pemrograman, jalankan { $mcp_cmd }.

journal.cli.client.error.unreadable = Jurnal mengembalikan kesalahan yang tidak dapat dibaca.

journal.cli.client.lock.acquire = gagal mendapatkan kunci file pendamping: { $error }

journal.cli.client.lock.open = tidak dapat membuka lock file: { $error }

journal.cli.client.missing.argument = Kesalahan: argumen { $argument } belum diberikan

journal.cli.client.network.cli.pair.join.hint = tautkan perangkat ini dengan:

journal.cli.client.network.cli.pair.local.network.closed = tidak dapat memulai pemasangan. jurnal Anda tertutup bagi perangkat di jaringan Anda. jalankan `{ $call_open }` untuk memasangkan perangkat lain melalui jaringan Anda, atau aktifkan jaringan pribadi Anda untuk memasangkan melalui relai.

journal.cli.client.network.cli.pair.no.lan.address = tidak dapat memulai pemasangan. jurnal Anda belum dapat dijangkau di alamat jaringan. aktifkan jaringan pribadi Anda untuk memasangkan dari mana saja, atau hubungkan perangkat ini ke jaringan rumah Anda.

journal.cli.client.network.clients.empty = Tidak ada klien yang diizinkan.

journal.cli.client.network.clients.seen = { $fingerprint }  { $label }  terakhir terlihat { $when }

journal.cli.client.network.device.fingerprint.absent = Tidak ada perangkat yang dipasangkan dengan sidik jari { $fingerprint }

journal.cli.client.network.device.label.absent = Tidak ada perangkat yang dipasangkan dengan label { $label }

journal.cli.client.network.device.label.cleared = Label perangkat diatur ke: (dikosongkan)

journal.cli.client.network.device.label.set = Label perangkat diatur ke: { $label }

journal.cli.client.network.devices.empty = Belum ada perangkat yang ditautkan.

journal.cli.client.network.devices.seen = - { $label } · ditambahkan { $added } · terakhir terlihat { $seen } [{ $fingerprint }]

journal.cli.client.network.devices.total = Perangkat yang dipasangkan: { $total }

journal.cli.client.network.journal.id = ID jurnal:      { $id }

journal.cli.client.network.label.options = Kesalahan: tentukan salah satu dari { $label } atau { $clear }

journal.cli.client.network.linked.systems.heading = Sistem yang tertaut:

journal.cli.client.network.listen.state = status { $protocol }: (kueri { $convey } { $path } untuk status langsung)

journal.cli.client.network.local.network.open = jurnal Anda terbuka bagi perangkat di jaringan Anda. perangkat di jaringan yang sama dapat memasangkannya secara langsung.

journal.cli.client.network.local.network.this.pc = jurnal Anda tertutup bagi perangkat di jaringan Anda. aplikasi { $brand } di komputer ini tetap dapat dipasangkan, begitu juga perangkat melalui relai, setelah jaringan pribadi Anda aktif.

journal.cli.client.network.local.network.windows.asks = windows mungkin menanyakan apakah journal boleh menggunakan jaringan Anda. pada akun standar, administrator harus mengizinkannya. jika windows tidak bertanya dan perangkat tetap tidak dapat terhubung ke jurnal Anda, pilihan sebelumnya di windows mungkin memblokir journal. administrator dapat mengizinkannya di { $security }, di bawah { $firewall }.

journal.cli.client.network.mark.none = identitas jurnal Anda dibuat saat tandanya dikunci selama penyiapan.

journal.cli.client.network.mark.unavailable = tanda jurnal Anda: tidak tersedia saat ini

journal.cli.client.network.observer.pause = { $verb } belum tersedia.

journal.cli.client.network.operation = operasi: { $phase }

journal.cli.client.network.option.float = Kesalahan: opsi memerlukan nilai floating-point.

journal.cli.client.network.pair.complete = Permintaan pemasangan selesai; perangkat seharusnya muncul di `{ $command }`.

journal.cli.client.network.pair.device = Perangkat: { $device }

journal.cli.client.network.pair.expired = Waktu habis. Kode pemasangan kedaluwarsa.

journal.cli.client.network.pair.fingerprint = sidik jari { $ca }: { $algorithm }{ $fingerprint }

journal.cli.client.network.pair.link = { $token }: { $link }

journal.cli.client.network.pair.mark = Tanda: { $mark }

journal.cli.client.network.pair.paired = Dipasangkan: { $label }

journal.cli.client.network.pair.result.date = { $indent }paired_at:{ $indent } { $date }

journal.cli.client.network.pair.result.fingerprint = { $indent }sidik jari: { $fingerprint }

journal.cli.client.network.pair.wait = Menunggu sistem tertaut…

journal.cli.client.network.portal.approve = lanjutkan untuk menyetujui → { $url }

journal.cli.client.network.posture.direct = cara terhubung: langsung

journal.cli.client.network.posture.private = cara terhubung: jaringan pribadi

journal.cli.client.network.private.enrolled = terdaftar: ya

journal.cli.client.network.private.link.needs.subscription = jaringan pribadi Anda belum aktif. persetujuan Anda sudah disimpan. selesaikan pengaktifannya di portal layanan, lalu aktifkan lagi di sini:

journal.cli.client.network.private.link.setting.up = menyiapkan jaringan pribadi Anda...

journal.cli.client.network.private.link.subscribing = jaringan pribadi Anda belum aktif. persetujuan Anda sudah disimpan. selesaikan pengaktifannya di portal layanan dalam satu jam, dan jurnal Anda akan mengambilnya secara otomatis:

journal.cli.client.network.private.state.enabled = status: aktif

journal.cli.client.network.private.state.inconsistent = status: perlu perbaikan

journal.cli.client.network.private.state.not.enabled = status: tidak aktif

journal.cli.client.network.private.state.other = status: { $state }

journal.cli.client.network.private.state.unknown = status: tidak diketahui

journal.cli.client.network.private.unenrolled = terdaftar: tidak

journal.cli.client.network.reach.direct = Cara terhubung: langsung

journal.cli.client.network.reach.private = Cara terhubung: jaringan pribadi

journal.cli.client.network.relay.url = URL relai: { $url }

journal.cli.client.network.role.invalid = peran tidak valid; yang diharapkan salah satu dari: { $phone }, { $observer }

journal.cli.client.network.status.enrolled = Terdaftar:        ya

journal.cli.client.network.status.network.enabled = Jaringan pribadi: aktif

journal.cli.client.network.status.network.inconsistent = Jaringan pribadi: perlu perbaikan

journal.cli.client.network.status.network.not.enabled = Jaringan pribadi: tidak aktif

journal.cli.client.network.status.network.other = Jaringan pribadi: { $state }

journal.cli.client.network.status.network.unknown = Jaringan pribadi: tidak diketahui

journal.cli.client.network.status.relay = URL relai:        { $url }

journal.cli.client.network.status.relay.absent = URL relai:        Tidak ada

journal.cli.client.network.status.unenrolled = Terdaftar:        tidak

journal.cli.client.network.time.day = { $quantity ->
   *[other] { $quantity } hari yang lalu
    }

journal.cli.client.network.time.hour = { $quantity ->
   *[other] { $quantity } jam yang lalu
    }

journal.cli.client.network.time.minute = { $quantity ->
   *[other] { $quantity } menit yang lalu
    }

journal.cli.client.network.time.month = { $quantity ->
   *[other] { $quantity } bulan yang lalu
    }

journal.cli.client.network.time.second = { $quantity ->
   *[other] { $quantity } detik yang lalu
    }

journal.cli.client.network.time.week = { $quantity ->
   *[other] { $quantity } minggu yang lalu
    }

journal.cli.client.network.timeout.integer = Kesalahan: opsi { $flag } memerlukan bilangan bulat.

journal.cli.client.network.unpaired = Pemasangan dilepaskan.

journal.cli.client.option.required = Kesalahan: opsi { $option } wajib diisi.

journal.cli.client.option.unknown = Kesalahan: opsi { $option } tidak dikenal.

journal.cli.client.option.value = Kesalahan: opsi { $option } memerlukan argumen.

journal.cli.client.port.invalid = { $variable } harus berupa bilangan bulat dari 1 sampai 65535.

journal.cli.client.qr.too.large = tautan terlalu panjang untuk ditampilkan sebagai kode { $qr } di terminal; salin tautan di atas.

journal.cli.client.stdin.read = pembacaan { $input } native { $brand } gagal: { $error }

journal.cli.client.transport.timeout = { $method } { $path } melebihi batas waktu { $service } lokal (connect={ $connect }s, read={ $read }s, total={ $total }s)

journal.cli.client.transport.timeout.open = { $method } { $path } melebihi batas waktu { $service } lokal (connect={ $connect }s, read=none, total=none)

journal.cli.client.trash.moved = '{ $name }' dipindahkan ke tong sampah.

journal.cli.client.trash.moved.day = '{ $name }' dipindahkan ke tong sampah. Item ini akan dihapus permanen { $day } kecuali dipulihkan.

journal.cli.client.trash.moved.failed = '{ $name }' dipindahkan ke tong sampah. Item ini tidak dapat dihapus permanen sekarang.

journal.cli.client.trash.moved.failed.day = '{ $name }' dipindahkan ke tong sampah. Item ini tidak dapat dihapus permanen sekarang. Item ini akan dihapus permanen { $day } kecuali dipulihkan.

journal.cli.grab.alternatives.days = Hari yang tersedia (5 terdekat):

journal.cli.grab.alternatives.screens = Layar yang tersedia di { $day }/{ $stream }/{ $segment }:

journal.cli.grab.alternatives.segments = Segmen yang tersedia di { $day }/{ $stream }:

journal.cli.grab.alternatives.streams = Aliran yang tersedia di { $day }:

journal.cli.grab.error.captured.not.analyzed = layar { $screen } di { $segment } memiliki video, tetapi tidak ada analisis

journal.cli.grab.error.day.not.found = hari { $day } tidak ditemukan

journal.cli.grab.error.decode.failed.ids = gagal mendekode ID frame: { $ids }

journal.cli.grab.error.decode.invalid.rgb = gagal mendekode video: frame RGB tidak valid

journal.cli.grab.error.decode.no.video = gagal mendekode video: tidak ada aliran video

journal.cli.grab.error.decode.video = gagal mendekode video: { $error }

journal.cli.grab.error.decoder.init = gagal menginisialisasi dekoder video: { $error }

journal.cli.grab.error.force.requires.out = { $force_flag } memerlukan { $out_flag }

journal.cli.grab.error.frame.id.positive = ID frame harus berupa bilangan bulat positif: diterima '{ $token }'

journal.cli.grab.error.frame.id.unique = ID frame harus unik: { $frame_id }

journal.cli.grab.error.frame.not.found = ID frame { $frame_id } tidak ditemukan di { $screen } untuk { $segment }

journal.cli.grab.error.invalid.frame.id = ID frame tidak valid

journal.cli.grab.error.invalid.level4 = muatan level 4 tidak valid

journal.cli.grab.error.invalid.level5a = muatan level 5a tidak valid

journal.cli.grab.error.invalid.render.payload = muatan render tidak valid

journal.cli.grab.error.invalid.segment.key = segmen { $segment } bukan kunci { $format } yang valid

journal.cli.grab.error.io = gagal mengakses { $path }: { $error }

journal.cli.grab.error.legacy.schema = file layar menggunakan skema pra-frame_id; pemilihan frame tidak tersedia

journal.cli.grab.error.multiple.ids.require.out = beberapa ID frame memerlukan { $out_flag }

journal.cli.grab.error.out.exists = jalur output sudah ada (gunakan { $force_flag }): { $paths }

journal.cli.grab.error.out.extension = { $out_flag } harus berakhiran { $extensions }

journal.cli.grab.error.out.filename = jalur output tidak memiliki nama file yang valid

journal.cli.grab.error.out.requires.five.tokens = { $out_flag } memerlukan day stream segment screen dan frame-id

journal.cli.grab.error.save.image = gagal menyimpan gambar: { $error }

journal.cli.grab.error.screen.not.found = layar { $screen } tidak ditemukan di { $day }/{ $stream }/{ $segment }

journal.cli.grab.error.segment.not.found = segmen { $segment } tidak ditemukan di { $day }/{ $stream }

journal.cli.grab.error.segment.two.folders = segmen { $segment } memiliki dua folder di { $day }, dan keduanya berisi layar. grab tidak dapat mengetahui mana yang Anda inginkan, jadi buka salah satunya secara langsung:

journal.cli.grab.error.stream.not.found = aliran { $stream } tidak ditemukan di { $day }

journal.cli.grab.error.timestamp.finite = stempel waktu harus berupa angka berhingga

journal.cli.grab.error.timestamp.invalid = stempel waktu tidak valid

journal.cli.grab.error.timestamp.range = stempel waktu di luar rentang

journal.cli.grab.error.too.many.tokens = grab menerima maksimal 5 token posisi: day stream segment screen frame-id

journal.cli.grab.error.unsupported.level = level output tidak didukung

journal.cli.grab.error.unsupported.level.named = level output tidak didukung: { $level }

journal.cli.grab.error.video.missing = video mentah tidak ditemukan untuk layar { $screen } di { $segment }

journal.cli.grab.error.video.missing.with.reason = { $reason }; akses metadata saja tetap tersedia melalui: { $command }

journal.cli.grab.frame.note.error = kesalahan: { $text }

journal.cli.grab.header.abs.time = abs_time

journal.cli.grab.header.connector = konektor

journal.cli.grab.header.day = hari

journal.cli.grab.header.end = selesai

journal.cli.grab.header.frame.id = frame_id

journal.cli.grab.header.frames.analyzed = frames_analyzed

journal.cli.grab.header.notes = catatan

journal.cli.grab.header.position = posisi

journal.cli.grab.header.primary = utama

journal.cli.grab.header.screen = layar

journal.cli.grab.header.screens = layar

journal.cli.grab.header.segment = segmen

journal.cli.grab.header.segments = segmen

journal.cli.grab.header.start = mulai

journal.cli.grab.header.status = status

journal.cli.grab.header.stream = aliran

journal.cli.grab.header.streams = aliran

journal.cli.grab.header.timestamp = stempel waktu

journal.cli.grab.level4.empty = Tidak ada frame yang memenuhi syarat dalam analisis layar ini.

journal.cli.grab.level4.footer = periksa:       { $inspect_command }{ $line_break }simpan satu:   { $save_one_command }{ $line_break }simpan banyak: { $save_many_command }{ $line_break }{ $line_break }cara kerja ekstraksi:{ $line_break }  untuk menyimpan frame, grab mendekode video dari awal hingga frame_id{ $line_break }  tertinggi yang Anda minta. menyimpan 7,12,23 sekaligus mendekode sebanyak{ $line_break }  menyimpan 23 saja. minta frame dari layar yang sama secara bersamaan.{ $line_break }  gunakan nama file gambar untuk PATH, termasuk saat menyimpan beberapa frame.

journal.cli.grab.level4.legacy = 0 frame dianalisis: file menggunakan skema pra-frame_id

journal.cli.grab.level4.missing.video = Mode simpan tidak tersedia: { $reason }.{ $line_break }Metadata frame di atas tetap dapat dibaca.{ $line_break }{ $line_break }Periksa: { $command }

journal.cli.grab.level5a.footer = Simpan: { $save_command }{ $line_break }Batch: { $batch_command }

journal.cli.grab.level5a.frame = Frame: { $value }

journal.cli.grab.level5a.jsonl = JSONL: { $value }

journal.cli.grab.level5a.notes = Catatan: { $value }

journal.cli.grab.level5a.screen = Layar: { $value }

journal.cli.grab.level5a.time = Waktu: { $value }

journal.cli.grab.level5a.video = Video: { $value }

journal.cli.grab.missing.reason.offload = Anda menghapus video asli setelah disalin oleh cadangan Anda

journal.cli.grab.missing.reason.owner = Anda menghapus video asli

journal.cli.grab.missing.reason.policy = Anda menghapus video asli setelah ditandai oleh pengaturan retensi Anda

journal.cli.grab.missing.reason.trash = video asli ada di tong sampah; Anda dapat memulihkannya di pengaturan

journal.cli.grab.missing.reason.unknown = video asli tidak lagi berada di jurnal Anda

journal.cli.grab.next = Berikutnya: { $command }

journal.cli.grab.saved = disimpan { $path }

journal.cli.grab.status.analyzed = dianalisis

journal.cli.grab.status.captured = video tersimpan, analisis tidak tersedia

journal.cli.grab.status.missing.offload = dianalisis; Anda menghapus video asli setelah disalin oleh cadangan Anda

journal.cli.grab.status.missing.owner = dianalisis; Anda menghapus video asli

journal.cli.grab.status.missing.policy = dianalisis; Anda menghapus video asli setelah ditandai oleh pengaturan retensi Anda

journal.cli.grab.status.missing.trash = dianalisis; video asli ada di tong sampah

journal.cli.grab.status.missing.unknown = dianalisis; video asli tidak lagi berada di jurnal Anda

journal.cli.install.archive.binary = { $binary_name } tidak ada di dalam arsip

journal.cli.install.archive.digest = { $algorithm } tidak cocok: diharapkan { $expected }, diterima { $actual }

journal.cli.install.archive.download = pengunduhan gagal: { $message }

journal.cli.install.archive.host = host unduhan ditolak: { $host }

journal.cli.install.archive.origin = sumber unduhan tidak tersedia di { $host }: { $message }

journal.cli.install.archive.path = file di dalam arsip mengarah ke luar direktori tujuan: { $path }

journal.cli.install.archive.redirect = batas hop pengalihan unduhan terlampaui: { $limit }

journal.cli.install.archive.scheme = skema unduhan ditolak untuk { $host }: { $scheme }

journal.cli.install.archive.size = { $quantity ->
   *[other] ukuran unduhan tidak cocok: diharapkan { $expected } byte, diterima { $actual }
}

journal.cli.install.archive.userinfo = otoritas URL unduhan tidak boleh memuat userinfo: { $authority }

journal.cli.install.backend.metal = backend harus berupa "metal" jika diberikan

journal.cli.install.backend.unavailable = backend lokal yang diminta tidak tersedia di platform ini

journal.cli.install.component.packaged = cacat build: komponen ini disertakan di dalam paket, dan mencoba lagi tidak akan membantu

journal.cli.install.component.unfetched = cacat build: build ini tidak mengunduh komponen ini, dan mencoba lagi tidak akan membantu

journal.cli.install.coreml.asset.digest = hash aset { $coreml } parakeet tidak cocok untuk { $file }: diharapkan { $expected }, ditemukan { $found }

journal.cli.install.coreml.asset.incomplete = aset model ucapan tidak lengkap

journal.cli.install.coreml.asset.missing = aset { $coreml } parakeet tidak ditemukan: { $file }; instal dengan: { $install_command }

journal.cli.install.coreml.asset.read = gagal membaca { $file }: { $error }

journal.cli.install.coreml.asset.size = ukuran aset { $coreml } parakeet tidak cocok untuk { $file }: diharapkan { $expected }, ditemukan { $found }

journal.cli.install.coreml.attempt.changed = upaya instalasi ucapan berubah.

journal.cli.install.coreml.cache.directory = direktori cache sentinel { $coreml } parakeet ({ $installed }) tidak cocok dengan yang dikonfigurasi ({ $configured })

journal.cli.install.coreml.catalog.conflict = baris katalog { $artifact } memiliki versi yang bentrok

journal.cli.install.coreml.catalog.empty = tidak ada baris katalog { $artifact } yang ditemukan

journal.cli.install.coreml.catalog.mismatch = versi katalog { $coreml } parakeet tidak cocok: ditemukan { $found }, diharapkan { $expected }

journal.cli.install.coreml.platform = { $coreml } parakeet hanya didukung di { $host }, bukan { $os_name }/{ $arch }

journal.cli.install.coreml.publication.lock = gagal mendapatkan kunci publikasi: { $error }

journal.cli.install.coreml.publish.restore = { $error }; pemulihan gagal: { $restore }

journal.cli.install.coreml.sentinel.not.ready = sentinel { $coreml } parakeet belum siap: { $path }; instal dengan: { $install_command }

journal.cli.install.coreml.sentinel.removed = sentinel sebelumnya dihapus sebelum publikasi

journal.cli.install.cuda.integrity = kegagalan integritas runtime CUDA

journal.cli.install.disk.insufficient = ruang kosong tidak cukup untuk menyelesaikan pengunduhan model

journal.cli.install.fingerprint.artifact = { $field } tidak ada

journal.cli.install.fingerprint.backend = backend tidak ada

journal.cli.install.fingerprint.missing = sidik jari upaya tidak ada

journal.cli.install.fingerprint.runtime = kunci artefak runtime tidak ada

journal.cli.install.fit.artifact.local = artefak penyedia lokal

journal.cli.install.fit.artifact.parakeet = model ucapan parakeet.cpp

journal.cli.install.fit.artifact.rfdetr = artefak rf-detr.cpp

journal.cli.install.fit.check.disk = disk

journal.cli.install.fit.check.gpu = gpu

journal.cli.install.fit.check.platform = platform

journal.cli.install.fit.check.ram = ram

journal.cli.install.fit.disk.insufficient = ruang disk tidak cukup untuk { $requirement } (perlu { $required } GB, tersedia { $available } GB kosong)

journal.cli.install.fit.disk.insufficient.named = ruang disk tidak cukup untuk { $requirement } (perlu { $required } GB, tersedia { $available } GB kosong): { $known }

journal.cli.install.fit.disk.insufficient.named.unknown = ruang disk tidak cukup untuk { $requirement } (perlu { $required } GB, tersedia { $available } GB kosong): { $known }; ukuran unduhan untuk { $unknown } tidak diketahui

journal.cli.install.fit.disk.insufficient.unknown = ruang disk tidak cukup untuk { $requirement } (perlu { $required } GB, tersedia { $available } GB kosong); ukuran unduhan untuk { $unknown } tidak diketahui

journal.cli.install.fit.disk.item.cuda.tarball = tarball llama-server CUDA

journal.cli.install.fit.disk.item.gguf.model = model GGUF

journal.cli.install.fit.disk.item.llama.tarball = tarball llama-server

journal.cli.install.fit.disk.item.mlx.model = model MLX

journal.cli.install.fit.disk.item.mmproj = mmproj

journal.cli.install.fit.disk.item.parakeet.model = model GGUF parakeet

journal.cli.install.fit.disk.item.rfdetr.cli = biner rf-detr CLI

journal.cli.install.fit.disk.item.rfdetr.model = model GGUF rf-detr

journal.cli.install.fit.disk.ok = { $available } GB kosong untuk { $required } GB { $requirement }

journal.cli.install.fit.disk.ok.unknown = { $available } GB kosong; { $requirement } perlu { $required } GB; ukuran unduhan untuk { $unknown } tidak diketahui

journal.cli.install.fit.disk.overflow = overflow ruang disk yang tersedia

journal.cli.install.fit.disk.requirement.bundled = instalasi aset bawaan

journal.cli.install.fit.disk.requirement.downloads = unduhan yang diketahui

journal.cli.install.fit.disk.unavailable = ruang disk yang tersedia tidak dapat diverifikasi di { $path }: { $error }

journal.cli.install.fit.disk.unavailable.unknown = ruang disk yang tersedia tidak dapat diverifikasi di { $path }: { $error }; ukuran unduhan untuk { $unknown } tidak diketahui

journal.cli.install.fit.disk.unsupported = pemeriksaan ruang disk tidak didukung di platform ini

journal.cli.install.fit.gpu.cuda.memory.unknown = backend yang dipilih adalah { $backend }: { $reason }; memori GPU tidak diketahui

journal.cli.install.fit.gpu.cuda.ok = backend CUDA dipilih: { $reason }

journal.cli.install.fit.gpu.cuda.ok.cpu = backend CUDA dipilih: { $reason }; model berjalan di GPU Anda; transkripsi berjalan di CPU Anda di komputer ini

journal.cli.install.fit.gpu.cuda.ok.unified = backend CUDA dipilih: { $reason }; memori untuk penentuan tingkat GPU memakai MemAvailable sistem

journal.cli.install.fit.gpu.cuda.ok.unified.cpu = backend CUDA dipilih: { $reason }; memori untuk penentuan tingkat GPU memakai MemAvailable sistem; model berjalan di GPU Anda; transkripsi berjalan di CPU Anda di komputer ini

journal.cli.install.fit.gpu.cuda.probe.unavailable = probe GPU NVIDIA tidak tersedia; backend yang dipilih adalah { $backend }: { $reason }

journal.cli.install.fit.gpu.vulkan.below.bar = GPU { $name } memiliki { $available } GB; model lokal bawaan memerlukan minimal 6 GB; backend yang dipilih adalah { $backend }: { $reason }

journal.cli.install.fit.gpu.vulkan.below.bar.cpu = GPU { $name } memiliki { $available } GB; model lokal bawaan memerlukan minimal 6 GB; backend yang dipilih adalah { $backend }: { $reason }; model berjalan di GPU Anda; transkripsi berjalan di CPU Anda di komputer ini

journal.cli.install.fit.gpu.vulkan.eligible = GPU Vulkan dipilih: { $name }; backend yang dipilih adalah { $backend }: { $reason }

journal.cli.install.fit.gpu.vulkan.eligible.cpu = GPU Vulkan dipilih: { $name }; backend yang dipilih adalah { $backend }: { $reason }; model berjalan di GPU Anda; transkripsi berjalan di CPU Anda di komputer ini

journal.cli.install.fit.gpu.vulkan.memory.unknown = memori GPU tidak dapat dibaca; backend yang dipilih adalah { $backend }: { $reason }

journal.cli.install.fit.gpu.vulkan.no.hardware = tidak ada GPU Vulkan perangkat keras yang dipilih; backend yang dipilih adalah { $backend }: { $reason }

journal.cli.install.fit.gpu.vulkan.probe.incomplete = probe GPU Vulkan tidak selesai; backend yang dipilih adalah { $backend }: { $reason }

journal.cli.install.fit.header = pemeriksaan kecocokan { $artifact }: { $overall }

journal.cli.install.fit.platform.embedded.blocked = aplikasi jurnal tidak menyediakan runtime lokal ini

journal.cli.install.fit.platform.embedded.ok = runtime lokal sudah disertakan dalam aplikasi jurnal

journal.cli.install.fit.platform.llama.blocked = Tidak ada artefak llama-server yang disematkan untuk platform { $key }

journal.cli.install.fit.platform.llama.ok = artefak llama-server yang disematkan tersedia untuk { $key }

journal.cli.install.fit.platform.mlx.blocked = MLX memerlukan macos di Apple silicon; diterima { $os }/{ $arch }

journal.cli.install.fit.platform.mlx.ok = runtime MLX sudah disertakan bersama jurnal

journal.cli.install.fit.platform.parakeet.ok = model ucapan parakeet.cpp yang disematkan tersedia untuk { $key }

journal.cli.install.fit.platform.rfdetr.blocked = rf-detr.cpp memerlukan darwin/arm64, linux/x86_64, atau linux/arm64; diterima { $os }/{ $arch }

journal.cli.install.fit.platform.rfdetr.ok = artefak rf-detr.cpp yang disematkan tersedia untuk { $key }

journal.cli.install.fit.platform.rfdetr.windows.ok = muatan paket rf-detr.cpp yang ditandatangani didukung untuk { $os }/{ $arch }

journal.cli.install.fit.platform.windows.llama.blocked = llama-server memerlukan arsitektur windows yang didukung; diterima { $os }/{ $arch }

journal.cli.install.fit.platform.windows.llama.ok = muatan paket llama-server yang ditandatangani didukung untuk windows/{ $arch }

journal.cli.install.fit.ram.insufficient = RAM tidak cukup untuk { $model } (perlu { $required } GB tersedia, ada { $available } GB tersedia)

journal.cli.install.fit.ram.ok = { $available } GB memori tersedia memenuhi kebutuhan { $required } GB untuk { $model }

journal.cli.install.fit.ram.unknown = memori yang tersedia tidak dapat diverifikasi untuk { $model }

journal.cli.install.fit.row = [{ $severity }] { $name }: { $detail }

journal.cli.install.fit.severity.blocked = diblokir

journal.cli.install.fit.severity.ok = ok

journal.cli.install.fit.severity.unknown = tidak diketahui

journal.cli.install.fit.severity.warning = peringatan

journal.cli.install.hardware.apple.memory = pemikiran lokal memerlukan memori minimal { $minimum }

journal.cli.install.hardware.memory.minimum = { $available_bytes ->
   *[other] { $vram } lokal perangkat di bawah batas minimum { $minimum }: { $available_bytes } byte
}

journal.cli.install.hardware.memory.unknown = probe { $vulkan } gagal melaporkan memori

journal.cli.install.hardware.no.hardware = tidak ada GPU { $vulkan } perangkat keras yang ditemukan

journal.cli.install.hardware.probe.required = observasi GPU { $vulkan } diperlukan di Windows

journal.cli.install.lease.held = lease instalasi { $provider } sedang dipegang

journal.cli.install.lease.regular = lease instalasi bukan file biasa

journal.cli.install.member.cuda.arch = arsitektur cuda { $arch } tidak didukung

journal.cli.install.member.cuda.arch.key = kunci arsitektur cuda { $artifact_key } tidak didukung

journal.cli.install.member.cuda.missing = file cuda wajib tidak ditemukan: { $name }

journal.cli.install.member.cuda.regular = file cuda wajib bukan file biasa: { $name }

journal.cli.install.member.link.broken = tautan rusak dalam rantai untuk { $name }

journal.cli.install.member.link.cycle = siklus tautan terdeteksi untuk { $name }

journal.cli.install.member.link.missing = file tautan wajib tidak ditemukan: { $name }

journal.cli.install.member.link.read = tidak dapat membaca tautan { $name }: { $error }

journal.cli.install.member.link.regular = tautan { $name } tidak me-resolve ke file biasa

journal.cli.install.member.link.target = target tautan { $name } tidak cocok: diharapkan { $target }, diterima { $found }

journal.cli.install.member.link.type = file tautan wajib bukan tautan simbolis: { $name }

journal.cli.install.member.link.unreadable = tidak dapat membaca tautan dalam rantai untuk { $name }

journal.cli.install.member.regular.missing = file biasa wajib tidak ditemukan: { $name }

journal.cli.install.member.regular.type = file wajib bukan file biasa: { $name }

journal.cli.install.metal.platform = inferensi lokal { $metal } tidak didukung di { $key }

journal.cli.install.mlx.digest.read = { $function } gagal untuk { $file }: { $error }

journal.cli.install.mlx.directory.explicit = direktori model { $mlx } eksplisit tidak ada: { $path }

journal.cli.install.mlx.directory.invalid = direktori model bukan direktori: { $path }

journal.cli.install.mlx.directory.override = { $env } tidak ada: { $path }

journal.cli.install.mlx.directory.read = tidak dapat membaca direktori model: { $error }

journal.cli.install.mlx.directory.unset = { $env } tidak diatur atau bukan direktori

journal.cli.install.mlx.entry.read = gagal membaca entri: { $error }

journal.cli.install.mlx.file.digest = sha256 tidak cocok untuk { $file }: diharapkan { $expected } diterima { $actual }

journal.cli.install.mlx.file.missing = file wajib tidak ditemukan: { $file }

journal.cli.install.mlx.file.regular = bukan file biasa: { $file }

journal.cli.install.mlx.file.size = ukuran tidak cocok untuk { $file }: diharapkan { $expected } diterima { $actual }

journal.cli.install.mlx.helper.explicit = helper { $mlx } eksplisit tidak valid atau tidak memiliki { $library }: { $path }

journal.cli.install.mlx.helper.invalid = biner helper tidak valid: { $path }

journal.cli.install.mlx.helper.missing = file executable { $helper } dengan bundel sumber daya { $library } tidak ditemukan

journal.cli.install.mlx.helper.override = { $env } tidak valid atau tidak memiliki { $library }: { $path }

journal.cli.install.mlx.input.extra = input model tambahan yang tidak terverifikasi: { $file }

journal.cli.install.mlx.metadata.read = tidak dapat membaca metadata untuk { $file }: { $error }

journal.cli.install.mlx.override.failed = verifikasi penggantian { $mlx } gagal

journal.cli.install.mlx.pins.empty = daftar pin kosong

journal.cli.install.mlx.pins.missing = tidak ada pin yang diberikan

journal.cli.install.mlx.platform = { $mlx } memerlukan { $os }

journal.cli.install.mlx.type.read = gagal membaca jenis file: { $error }

journal.cli.install.pdfium.windows.executable.location = file executable journal yang berjalan tidak berada di direktori bin paket: { $path }

journal.cli.install.pdfium.windows.executable.parent = file executable journal yang berjalan tidak memiliki direktori induk: { $path }

journal.cli.install.pdfium.windows.executable.read = tidak dapat menentukan file executable journal yang berjalan: { $error }

journal.cli.install.pdfium.windows.package.root = direktori bin paket tidak memiliki direktori root paket: { $path }

journal.cli.install.pdfium.windows.payload.refuses = muatan aplikasi PDF yang ditandatangani menolak { $member }: { $error }

journal.cli.install.pdfium.windows.payload.verify = tidak dapat memverifikasi muatan aplikasi PDF yang ditandatangani: { $error }

journal.cli.install.pdfium.windows.runtime = verifikasi paket PDF Windows memerlukan runtime Windows

journal.cli.install.pin.missing = tidak ada pin untuk { $key }

journal.cli.install.registry.artifact.ambiguous = katalog memiliki beberapa artefak { $unit } yang cocok

journal.cli.install.registry.artifact.missing = katalog tidak memiliki artefak { $unit } yang cocok

journal.cli.install.registry.platform = tidak ada pemetaan platform katalog untuk { $key }

journal.cli.install.rfdetr.asset.missing = aset rf-detr tidak ditemukan: { $label }

journal.cli.install.rfdetr.binary.missing = Arsip yang diekstrak tidak berisi { $binary }

journal.cli.install.rfdetr.bundled.missing = aset rf-detr bawaan tidak ditemukan: { $filename }; instal ulang paket jurnal

journal.cli.install.rfdetr.contract.missing = kontrak pengiriman rf-detr yang dikompilasi tidak ditemukan

journal.cli.install.rfdetr.contract.slot = slot kontrak pengiriman rf-detr yang dikompilasi { $actual } tidak cocok dengan { $expected }

journal.cli.install.rfdetr.member.mismatch = file biner rf-detr { $actual } tidak cocok dengan { $expected }

journal.cli.install.rfdetr.member.outside = biner rf-detr berada di luar direktori root ekstraksi: { $error }

journal.cli.install.rfdetr.probe.failed = probe mesin rf-detr gagal: { $result }

journal.cli.install.rfdetr.sha256.mismatch = sha256 tidak cocok untuk { $label }

journal.cli.install.rfdetr.sidecar.invalid = file pendamping rf-detr tidak valid: { $path }: { $error }

journal.cli.install.rfdetr.sidecar.mismatch = file pendamping rf-detr tidak cocok dengan artefak yang disematkan

journal.cli.install.rfdetr.sidecar.missing = file pendamping rf-detr tidak ditemukan: { $path }

journal.cli.install.rfdetr.size.mismatch = ukuran tidak cocok untuk { $label }: diharapkan { $expected }, diterima { $actual }

journal.cli.install.rfdetr.windows.detect.failed = deteksi rfdetr-cli gagal

journal.cli.install.rfdetr.windows.executable.location = file executable journal yang berjalan tidak berada di direktori bin paket: { $path }

journal.cli.install.rfdetr.windows.executable.parent = file executable journal yang berjalan tidak memiliki direktori induk

journal.cli.install.rfdetr.windows.executable.read = tidak dapat menentukan file executable journal yang berjalan: { $error }

journal.cli.install.rfdetr.windows.package.root = direktori bin paket tidak memiliki direktori root paket

journal.cli.install.rfdetr.windows.result.limit = hasil RF-DETR melebihi batas byte

journal.cli.install.rfdetr.windows.runtime = verifikasi paket RF-DETR Windows memerlukan runtime Windows

journal.cli.install.rfdetr.windows.verify.failed = verifikasi paket RF-DETR Windows gagal: { $error }

journal.cli.install.runtime.unavailable = aplikasi jurnal tidak menyediakan runtime lokal ini

journal.cli.install.speech.platform = { $program } tidak didukung di { $os_name }/{ $arch }

journal.cli.install.staging.binary.parent = biner tidak memiliki direktori induk

journal.cli.install.staging.bundle.occupied = tujuan bundel sudah ada: { $path }

journal.cli.install.staging.target.name = target tidak memiliki nama file

journal.cli.install.staging.target.parent = target tidak memiliki direktori induk

journal.cli.install.status.conflict.different.attempt.while.install.in.flight = konflik status instalasi: upaya berbeda saat instalasi sedang berlangsung

journal.cli.install.status.conflict.illegal.install.status.transition = konflik status instalasi: transisi status instalasi tidak sah

journal.cli.install.status.conflict.install.attempt.id.changed = konflik status instalasi: ID upaya instalasi berubah

journal.cli.install.status.conflict.install.attempt.is.no.longer.in.flight = konflik status instalasi: upaya instalasi tidak lagi berlangsung

journal.cli.install.status.conflict.install.progress.can.only.be.bumped.for = konflik status instalasi: progres instalasi hanya dapat dinaikkan untuk status yang sedang berlangsung

journal.cli.install.status.conflict.install.target.fingerprint.changed = konflik status instalasi: sidik jari target instalasi berubah

journal.cli.install.status.conflict.interrupted.attempt.id.does.not.match = konflik status instalasi: ID upaya yang terputus tidak cocok

journal.cli.install.status.conflict.interrupted.target.fingerprint.does.not.match = konflik status instalasi: sidik jari target yang terputus tidak cocok

journal.cli.install.status.conflict.new.in.flight.attempt.reused.attempt.id = konflik status instalasi: upaya baru yang sedang berlangsung menggunakan kembali ID upaya

journal.cli.install.status.conflict.non.idle.install.status.requires.attempt.id = konflik status instalasi: status instalasi selain idle memerlukan ID upaya

journal.cli.install.status.conflict.only.in.flight.installs.can.be.interrupted = konflik status instalasi: hanya instalasi yang sedang berlangsung yang dapat diinterupsi

journal.cli.install.status.conflict.stale.install.status.revision = konflik status instalasi: revisi status instalasi usang

journal.cli.install.status.interrupted = pengunduhan terputus

journal.cli.install.status.lock = kesalahan kunci status: { $error }

journal.cli.install.status.malformed.file = status instalasi berformat salah: { $path }

journal.cli.install.status.malformed.initial.install.attempt.state.must.be.in = status instalasi berformat salah: status awal upaya instalasi harus sedang berlangsung

journal.cli.install.status.malformed.invalid.provider = status instalasi berformat salah: status tidak valid untuk { $provider }

journal.cli.install.status.malformed.owner.must.be.an.object.or.null = status instalasi berformat salah: owner harus berupa objek atau null

journal.cli.install.status.malformed.providers = status instalasi berformat salah: status instalasi penyedia harus salah satu dari: [{ $listed }]

journal.cli.install.status.malformed.state = status instalasi berformat salah: status instalasi tidak dikenal: { $state }

journal.cli.install.terminal.write = instalasi native gagal dan gagal menulis status

journal.cli.install.windows.digest.absent = manifes muatan yang ditandatangani tidak mendeklarasikan hash untuk { $path }

journal.cli.install.windows.executable.location = file executable journal yang berjalan tidak berada di direktori bin paket: { $path }

journal.cli.install.windows.executable.parent = file executable journal yang berjalan tidak memiliki direktori induk

journal.cli.install.windows.executable.read = tidak dapat menentukan file executable journal yang berjalan: { $error }

journal.cli.install.windows.package.root = direktori bin paket tidak memiliki direktori root paket

journal.cli.install.windows.package.runtime = verifikasi paket pemikiran lokal Windows memerlukan runtime Windows

journal.cli.install.windows.payload.bytes = bytes{ $line_break }  { $detail }

journal.cli.install.windows.payload.case.collision = case-collision{ $line_break }  { $detail }

journal.cli.install.windows.payload.digest = digest{ $line_break }  { $detail }

journal.cli.install.windows.payload.empty = empty{ $line_break }  { $detail }

journal.cli.install.windows.payload.lock.digest = cargo-lock-sha256{ $line_break }  { $detail }

journal.cli.install.windows.payload.manifest = manifest{ $line_break }  { $detail }

journal.cli.install.windows.payload.missing = missing{ $line_break }  { $detail }

journal.cli.install.windows.payload.missing.member = missing-member{ $line_break }  { $detail }

journal.cli.install.windows.payload.not.regular = not-regular{ $line_break }  { $detail }

journal.cli.install.windows.payload.reparse.or.symlink = reparse-or-symlink{ $line_break }  { $detail }

journal.cli.install.windows.payload.schema = schema{ $line_break }  { $detail }

journal.cli.install.windows.payload.signature = signature{ $line_break }  { $detail }

journal.cli.install.windows.payload.source.commit = source-commit{ $line_break }  { $detail }

journal.cli.install.windows.payload.target = target{ $line_break }  { $detail }

journal.cli.install.windows.payload.unexpected.member = unexpected-member{ $line_break }  { $detail }

journal.cli.install.windows.payload.unsafe.path = unsafe-path{ $line_break }  { $detail }

journal.cli.install.windows.payload.unsorted.or.duplicate = unsorted-or-duplicate{ $line_break }  { $detail }

journal.cli.install.windows.platform = platform Windows tidak didukung: { $key }

journal.cli.install.windows.target.different = target muatan yang ditandatangani berbeda dari { $key }

journal.cli.install.windows.target.unsupported = target muatan yang ditandatangani tidak didukung

journal.cli.journal.archive.argument = argumen tidak terduga

journal.cli.journal.archive.day.exclusive = { $day_flag } tidak dapat digabungkan dengan { $from_flag } atau { $to_flag }

journal.cli.journal.archive.day.invalid = { $token_day } harus berupa tanggal { $token_yyyymmdd } yang valid

journal.cli.journal.archive.day.required = { $day_flag } memerlukan { $token_yyyymmdd }

journal.cli.journal.archive.encode.finish.body = penyelesaian isi arsip: { $detail }

journal.cli.journal.archive.encode.finish.finalize = finalisasi saat penyelesaian arsip: { $detail }

journal.cli.journal.archive.encode.member = penulisan arsip { $member }: { $detail }

journal.cli.journal.archive.encode.metadata = metadata arsip { $field } { $value } tidak valid: { $reason }

journal.cli.journal.archive.encode.source = sumber arsip: { $detail }

journal.cli.journal.archive.encode.write = penulisan arsip: { $detail }

journal.cli.journal.archive.encode.writer = proses penulis arsip tidak valid: { $reason }

journal.cli.journal.archive.export.help = Penggunaan: { $syntax }{ $line_break }{ $line_break }buat { $token_zip } dari jurnal Anda, termasuk pengaturan dan kredensial.{ $line_break }log pemrosesan, indeks yang dapat dibangun ulang dan cache, lock file, serta file sementara tidak disertakan.{ $line_break }dengan filter tanggal, hanya hari yang dipilih yang disertakan.

journal.cli.journal.archive.export.help.v2 = Penggunaan: { $syntax }{ $line_break }{ $line_break }buat { $token_zip } portabel dari jurnal Anda, termasuk pengaturan dan kredensial.{ $line_break }log pemrosesan, indeks pencarian yang dapat dibangun ulang, cache, lock file, dan file sementara tidak disertakan.{ $line_break }dengan { $flag_without_processed_media }, audio dan video yang sudah diproses (termasuk audio impor) tidak disertakan, sedangkan transkrip, ringkasan, foto, impor non-media, file asli impor yang disimpan, serta media yang belum diproses atau gagal tetap disertakan.{ $line_break }dengan filter tanggal, hanya hari yang dipilih yang disertakan (tidak termasuk pengaturan, kredensial, entitas, faset, atau impor).

journal.cli.journal.archive.exports.unsafe = direktori ekspor tidak aman: { $path }

journal.cli.journal.archive.fact.archive.output.contains.a.null.byte = output arsip berisi byte null

journal.cli.journal.archive.fact.archive.output.ends.with.a.separator = output arsip diakhiri dengan pemisah

journal.cli.journal.archive.fact.archive.output.has.no.file.name = output arsip tidak memiliki nama file

journal.cli.journal.archive.fact.archive.output.has.no.parent = output arsip tidak memiliki direktori induk

journal.cli.journal.archive.fact.archive.output.must.be.one.file.name = output arsip harus berupa satu nama file

journal.cli.journal.archive.fact.archive.output.parent.is.missing.or.unsafe = direktori induk output arsip tidak ada atau tidak aman

journal.cli.journal.archive.fact.archive.output.path.is.not.valid.utf8 = jalur output arsip bukan { $token_utf_8 } yang valid

journal.cli.journal.archive.fact.archive.output.uses.an.unsupported.prefix = output arsip menggunakan awalan yang tidak didukung

journal.cli.journal.archive.fact.archive.parent.component.is.invalid = komponen induk arsip tidak valid

journal.cli.journal.archive.fact.block.device = perangkat blok

journal.cli.journal.archive.fact.character.device = perangkat karakter

journal.cli.journal.archive.fact.could.not.determine.writer.position = tidak dapat menentukan posisi proses penulis

journal.cli.journal.archive.fact.could.not.read.writer.flags = tidak dapat membaca flag proses penulis

journal.cli.journal.archive.fact.could.not.stat.writer = tidak dapat memeriksa status proses penulis

journal.cli.journal.archive.fact.directory = direktori

journal.cli.journal.archive.fact.fifo = fifo

journal.cli.journal.archive.fact.filesystem.root.is.not.a.directory = root sistem file bukan direktori

journal.cli.journal.archive.fact.has.no.parent.directory = tidak memiliki direktori induk

journal.cli.journal.archive.fact.must.be.a.regular.file = harus berupa file biasa

journal.cli.journal.archive.fact.must.be.empty = harus kosong

journal.cli.journal.archive.fact.must.be.opened.for.writing = harus dibuka untuk menulis

journal.cli.journal.archive.fact.must.be.positioned.at.the.start = harus diposisikan di awal

journal.cli.journal.archive.fact.must.be.valid.utf8 = harus berupa { $token_utf_8 } yang valid

journal.cli.journal.archive.fact.must.name.one.normal.file.leaf = harus menyebut satu nama file biasa

journal.cli.journal.archive.fact.must.not.be.opened.in.append.mode = tidak boleh dibuka dalam mode tambah

journal.cli.journal.archive.fact.must.resolve.to.an.absolute.path = harus di-resolve ke jalur absolut

journal.cli.journal.archive.fact.other = lainnya

journal.cli.journal.archive.fact.regular.file = file biasa

journal.cli.journal.archive.fact.relative.archive.output.requires.an.absolute.cwd = output arsip relatif memerlukan cwd absolut

journal.cli.journal.archive.fact.socket = socket

journal.cli.journal.archive.fact.symlink = tautan simbolis

journal.cli.journal.archive.fact.utf8.member.path.exceeds.zip.u16.byte.limit = jalur file { $token_utf_8 } melebihi batas byte { $token_u16 } { $token_zip }

journal.cli.journal.archive.from.invalid = { $token_from } harus berupa tanggal { $token_yyyymmdd } yang valid

journal.cli.journal.archive.from.required = { $from_flag } memerlukan { $token_yyyymmdd }

journal.cli.journal.archive.import.ambiguities = jenis tidak cocok di { $token_entities_ambiguities_jsonl }

journal.cli.journal.archive.import.appeared = { $relative } muncul saat impor berlangsung

journal.cli.journal.archive.import.busy = kunci penggabungan arsip sedang sibuk di { $path }: { $detail }

journal.cli.journal.archive.import.cleanup = gagal membersihkan ekstraksi { $path }: { $detail }

journal.cli.journal.archive.import.compressed = { $count ->
   *[other] arsip { $path } berukuran { $bytes } byte; maksimumnya adalah { $maximum }
    }

journal.cli.journal.archive.import.coordinate = koordinat segmen yang direncanakan tidak valid

journal.cli.journal.archive.import.directory.remains = direktori masih ada

journal.cli.journal.archive.import.encrypted.extraction = entri arsip terenkripsi selama ekstraksi: { $entry }

journal.cli.journal.archive.import.encrypted.validation = entri arsip terenkripsi selama validasi: { $entry }

journal.cli.journal.archive.import.entity = penggabungan entitas gagal untuk { $entity_id }: { $detail }

journal.cli.journal.archive.import.expanded = { $count ->
   *[other] arsip diekstrak menjadi { $bytes } byte; maksimumnya adalah { $maximum }
    }

journal.cli.journal.archive.import.extract = gagal mengekstrak { $archive } ke { $dir }: { $detail }

journal.cli.journal.archive.import.facet = penggabungan faset gagal untuk { $facet }: { $detail }

journal.cli.journal.archive.import.handling = saat menangani { $path }: { $detail }

journal.cli.journal.archive.import.hidden.archive = hari data tubuh yang disembunyikan di arsip ini tidak dapat dibaca, sehingga arsip ini tidak dapat diimpor

journal.cli.journal.archive.import.hidden.details = { $detail }; { $warning }

journal.cli.journal.archive.import.hidden.target = jurnal ini tidak dapat membaca hari data tubuh mana yang Anda sembunyikan, sehingga arsip ini tidak dapat diimpor

journal.cli.journal.archive.import.hidden.warning = { $days ->
   *[other] { $days } hari data tubuh disembunyikan di dalam arsip, sehingga disembunyikan di jurnal ini juga; Anda dapat menampilkannya lagi di halaman data tubuh.
    }

journal.cli.journal.archive.import.invalid = arsip { $path } tidak valid: { $detail }

journal.cli.journal.archive.import.kind = jenis tidak cocok di { $relative }

journal.cli.journal.archive.import.legacy = arsip { $token_tgz } atau { $token_tar_gz } tidak didukung. jika itu adalah arsip transfer lama, ekspor ulang hari itu sebagai { $token_zip } dari jurnal asalnya dan gabungkan file tersebut, atau gabungkan file ini ke jurnal baru yang kosong pada rilis { $token_2_x } sebelumnya, ekspor jurnal tersebut sebagai { $token_zip }, lalu gabungkan { $token_zip } itu ke jurnal Anda

journal.cli.journal.archive.import.lock = penguncian penggabungan arsip gagal di { $path }: { $detail }

journal.cli.journal.archive.import.log = penulisan log keputusan gagal di { $path }: { $detail }

journal.cli.journal.archive.import.magic = magic number arsip tidak dikenali

journal.cli.journal.archive.import.marker = isi arsip sudah ada di dalam jurnal, tetapi pembaruan pencatatan jurnal setelahnya gagal: { $detail }

journal.cli.journal.archive.import.marker.day = { $day }: { $detail }

journal.cli.journal.archive.import.merge = penggabungan arsip gagal di { $path }: { $detail }

journal.cli.journal.archive.import.missing = arsip tidak ditemukan: { $path }

journal.cli.journal.archive.import.name = nama jalur bukan { $token_utf_8 } atau tidak ada

journal.cli.journal.archive.import.owner = tunggu pemegang kunci atau periksa/hapus hanya metadata pemegang kunci yang sudah dipastikan usang di { $path }

journal.cli.journal.archive.import.path.encoding = { $path } bukan { $token_utf_8 }

journal.cli.journal.archive.import.path.outside = { $path } berada di luar jurnal

journal.cli.journal.archive.import.publish = penggabungan arsip tidak selesai: { $detail }

journal.cli.journal.archive.import.redirect.entity = jurnal ini menggabungkan '{ $source_id }' ke '{ $survivor }', dan penggabungan tidak dapat diurungkan, sehingga arsip ini tidak dapat diimpor

journal.cli.journal.archive.import.redirect.facet = jurnal ini pernah memiliki faset bernama '{ $facet }' yang digabungkan atau diganti namanya menjadi faset lain, dan nama itu mengarah ke sana sekarang, sehingga arsip ini tidak dapat diimpor

journal.cli.journal.archive.import.segment = penggabungan segmen gagal di { $path }: { $detail }

journal.cli.journal.archive.import.segment.appeared = ada segmen muncul di jurnal saat impor berlangsung

journal.cli.journal.archive.import.segment.changed = ada segmen yang berubah saat impor berlangsung

journal.cli.journal.archive.import.segment.symlink = tautan simbolis di dalam segmen

journal.cli.journal.archive.import.space = ruang kosong tidak cukup di { $path }: { $available } tersedia, { $required } diperlukan

journal.cli.journal.archive.import.stage = penulisan penyiapan gagal di { $path }: { $detail }

journal.cli.journal.archive.import.stage.changed = direktori induk penyiapan arsip berubah

journal.cli.journal.archive.import.stopped = impor dihentikan

journal.cli.journal.archive.import.symlink = tautan simbolis

journal.cli.journal.archive.import.traversal = jalur absolut atau traversal

journal.cli.journal.archive.import.unambiguous = arsip tidak memiliki direktori root jurnal yang tidak ambigu

journal.cli.journal.archive.import.undo = { $detail }; proses mengurungkan tidak tuntas: { $failures }

journal.cli.journal.archive.import.undo.coordinate = koordinat { $relative }: { $detail }

journal.cli.journal.archive.import.undo.restore = pemulihan { $relative }: { $detail }

journal.cli.journal.archive.import.undo.rewrite = penulisan ulang peta identitas: { $detail }

journal.cli.journal.archive.import.undo.unlink = penghapusan { $relative }: { $detail }

journal.cli.journal.archive.import.unimplemented = import-sources: belum diimplementasikan: { $module }

journal.cli.journal.archive.import.unsafe.extraction = entri arsip tidak aman selama ekstraksi: { $entry }: { $detail }

journal.cli.journal.archive.import.unsafe.validation = entri arsip tidak aman selama validasi: { $entry }: { $detail }

journal.cli.journal.archive.incomplete = { $committed } di-commit, { $skipped } dilewati, { $failed } gagal

journal.cli.journal.archive.ios = tidak tersedia di { $token_ios }

journal.cli.journal.archive.merge.help = Penggunaan: { $syntax }

journal.cli.journal.archive.metadata.reason.invalid.calendar.date.or.time = tanggal atau waktu kalender tidak valid

journal.cli.journal.archive.metadata.reason.invalid.day = hari tidak valid

journal.cli.journal.archive.metadata.reason.invalid.hour = jam tidak valid

journal.cli.journal.archive.metadata.reason.invalid.minute = menit tidak valid

journal.cli.journal.archive.metadata.reason.invalid.month = bulan tidak valid

journal.cli.journal.archive.metadata.reason.invalid.second = detik tidak valid

journal.cli.journal.archive.metadata.reason.must.contain.digits.in.numeric.positions = harus berisi angka di posisi numerik

journal.cli.journal.archive.metadata.reason.must.not.be.empty = tidak boleh kosong

journal.cli.journal.archive.metadata.reason.must.not.contain.ascii.control.characters = tidak boleh berisi karakter kontrol ASCII

journal.cli.journal.archive.metadata.reason.must.use.yyyy.mm.ddthh.mm.ssz = harus menggunakan YYYY-MM-DDTHH:MM:SSZ

journal.cli.journal.archive.metadata.reason.second.must.be.in.seconds = detik harus dalam rentang 0..=59

journal.cli.journal.archive.metadata.reason.year.must.be.in.years = tahun harus dalam rentang 1980..=2107

journal.cli.journal.archive.negative.identity = identitas sumber bernilai negatif

journal.cli.journal.archive.negative.size = ukuran file biasa bernilai negatif

journal.cli.journal.archive.offload.degraded = peringatan: catatan lengkap tentang media yang dipindahkan ke cadangan tidak dapat dibaca. beberapa rekaman lama mungkin hanya ada di cadangan Anda dan tidak ada dalam { $token_zip } ini. pertahankan cadangan Anda, dan minta bantuan sebelum Anda menghentikan pemakaian jurnal ini.

journal.cli.journal.archive.offload.note = { $days ->
   *[other] catatan: { $days } hari ({ $size }) rekaman lama sudah dipindahkan ke cadangan Anda dan tidak ada dalam { $token_zip } ini. buka cadangan di jurnal Anda untuk memeriksanya atau memulihkannya.
}

journal.cli.journal.archive.omitted.media = { $files ->
   *[other] { $size } audio dan video yang sudah diproses tidak disertakan ({ $files } file)
    }

journal.cli.journal.archive.out.required = { $out_flag } memerlukan { $token_path }

journal.cli.journal.archive.output.parent = output arsip tidak memiliki direktori induk

journal.cli.journal.archive.output.tree = output berada di dalam pohon direktori { $family } yang diekspor

journal.cli.journal.archive.preview = Penggabungan arsip (hari: { $days }): 0 di-commit, { $skipped } dilewati, 0 gagal.

journal.cli.journal.archive.publish.cleanup = pembersihan file sementara arsip: { $detail }

journal.cli.journal.archive.publish.createtemp = pembuatan file sementara arsip: { $detail }

journal.cli.journal.archive.publish.publish = penyimpanan arsip ke tujuannya: { $detail }

journal.cli.journal.archive.publish.syncdirectory = sinkronisasi direktori arsip: { $detail }

journal.cli.journal.archive.publish.synctemp = sinkronisasi file sementara arsip: { $detail }

journal.cli.journal.archive.range = { $from_flag } tidak boleh setelah { $to_flag }

journal.cli.journal.archive.root.name = direktori root jurnal tidak memiliki nama file

journal.cli.journal.archive.root.parent = direktori root jurnal tidak memiliki direktori induk

journal.cli.journal.archive.scratch.name = tidak dapat mengalokasikan file sementara arsip eksklusif

journal.cli.journal.archive.skipped = { $token_solstone_journal_archive_export }: entri tingkat teratas dilewati: { $skipped }

journal.cli.journal.archive.skipped.symlinks = { $count ->
   *[other] catatan: { $count } tautan simbolis dilewati ({ $paths }); ekspor tidak mengikuti tautan simbolis.
    }

journal.cli.journal.archive.skipped.symlinks.more = { $more ->
   *[other] catatan: { $count } tautan simbolis dilewati ({ $paths }, dan { $more } lainnya); ekspor tidak mengikuti tautan simbolis.
    }

journal.cli.journal.archive.source.budget = direktori root jurnal { $path } tidak didukung: sumber arsip melebihi batas inventaris yang didukung

journal.cli.journal.archive.source.changed = sumber jurnal berubah di { $member }

journal.cli.journal.archive.source.io.list.journal.directory = penyusunan daftar isi direktori jurnal: { $detail }

journal.cli.journal.archive.source.io.list.journal.directory.member = penyusunan daftar isi direktori jurnal { $member }: { $detail }

journal.cli.journal.archive.source.io.member = { $operation } { $member }: { $detail }

journal.cli.journal.archive.source.io.open.journal.directory.for.listing = pembukaan direktori jurnal untuk menyusun daftar: { $detail }

journal.cli.journal.archive.source.io.open.journal.directory.for.listing.member = pembukaan direktori jurnal untuk menyusun daftar { $member }: { $detail }

journal.cli.journal.archive.source.io.open.journal.directory.member = pembukaan direktori jurnal { $member }: { $detail }

journal.cli.journal.archive.source.io.open.journal.file = pembukaan file jurnal: { $detail }

journal.cli.journal.archive.source.io.open.journal.file.member = pembukaan file jurnal { $member }: { $detail }

journal.cli.journal.archive.source.io.open.retained.journal.root = pembukaan direktori root jurnal yang dipertahankan: { $detail }

journal.cli.journal.archive.source.io.open.retained.journal.root.member = pembukaan direktori root jurnal yang dipertahankan { $member }: { $detail }

journal.cli.journal.archive.source.io.read.inventoried.file = pembacaan file yang diinventarisasi: { $detail }

journal.cli.journal.archive.source.io.read.inventoried.file.member = pembacaan file yang diinventarisasi { $member }: { $detail }

journal.cli.journal.archive.source.io.read.regular.file.size = pembacaan ukuran file biasa: { $detail }

journal.cli.journal.archive.source.io.read.regular.file.size.member = pembacaan ukuran file biasa { $member }: { $detail }

journal.cli.journal.archive.source.io.read.source.file.identity.member = pembacaan identitas file sumber { $member }: { $detail }

journal.cli.journal.archive.source.io.stat.inventoried.directory = pemeriksaan status direktori yang diinventarisasi: { $detail }

journal.cli.journal.archive.source.io.stat.inventoried.directory.member = pemeriksaan status direktori yang diinventarisasi { $member }: { $detail }

journal.cli.journal.archive.source.io.stat.inventoried.file = pemeriksaan status file yang diinventarisasi: { $detail }

journal.cli.journal.archive.source.io.stat.inventoried.file.member = pemeriksaan status file yang diinventarisasi { $member }: { $detail }

journal.cli.journal.archive.source.io.stat.journal.entry = pemeriksaan status entri jurnal: { $detail }

journal.cli.journal.archive.source.io.stat.journal.entry.member = pemeriksaan status entri jurnal { $member }: { $detail }

journal.cli.journal.archive.source.io.stat.opened.inventoried.directory = pemeriksaan status direktori terinventarisasi yang dibuka: { $detail }

journal.cli.journal.archive.source.io.stat.opened.inventoried.directory.member = pemeriksaan status direktori terinventarisasi yang dibuka { $member }: { $detail }

journal.cli.journal.archive.source.io.stat.opened.inventoried.file = pemeriksaan status file terinventarisasi yang dibuka: { $detail }

journal.cli.journal.archive.source.io.stat.opened.inventoried.file.member = pemeriksaan status file terinventarisasi yang dibuka { $member }: { $detail }

journal.cli.journal.archive.source.io.stat.opened.journal.directory = pemeriksaan status direktori jurnal yang dibuka: { $detail }

journal.cli.journal.archive.source.io.stat.opened.journal.directory.member = pemeriksaan status direktori jurnal yang dibuka { $member }: { $detail }

journal.cli.journal.archive.source.io.stat.opened.journal.file = pemeriksaan status file jurnal yang dibuka: { $detail }

journal.cli.journal.archive.source.io.stat.opened.journal.file.member = pemeriksaan status file jurnal yang dibuka { $member }: { $detail }

journal.cli.journal.archive.source.missing = { $token_source } tidak ada: { $path }

journal.cli.journal.archive.source.regular = { $token_source } harus berupa file biasa

journal.cli.journal.archive.source.required = { $token_source } wajib diisi

journal.cli.journal.archive.source.unsafe = entri jurnal { $member } tidak aman: { $kind }

journal.cli.journal.archive.source.windows.arm.recursive.namespace.witness = pengaktifan saksi namespace rekursif: { $detail }

journal.cli.journal.archive.source.windows.arm.recursive.namespace.witness.member = pengaktifan saksi namespace rekursif { $member }: { $detail }

journal.cli.journal.archive.source.windows.borrow.admitted.journal.root = peminjaman direktori root jurnal yang lolos admisi: { $detail }

journal.cli.journal.archive.source.windows.borrow.admitted.journal.root.member = peminjaman direktori root jurnal yang lolos admisi { $member }: { $detail }

journal.cli.journal.archive.source.windows.borrow.admitted.journal.root.namespace.watch = peminjaman pemeriksaan namespace direktori root jurnal yang lolos admisi: { $detail }

journal.cli.journal.archive.source.windows.borrow.admitted.journal.root.namespace.watch.member = peminjaman pemeriksaan namespace direktori root jurnal yang lolos admisi { $member }: { $detail }

journal.cli.journal.archive.source.windows.cancel.recursive.namespace.witness = pembatalan saksi namespace rekursif: { $detail }

journal.cli.journal.archive.source.windows.cancel.recursive.namespace.witness.member = pembatalan saksi namespace rekursif { $member }: { $detail }

journal.cli.journal.archive.source.windows.check.recursive.namespace.witness = pemeriksaan saksi namespace rekursif: { $detail }

journal.cli.journal.archive.source.windows.check.recursive.namespace.witness.member = pemeriksaan saksi namespace rekursif { $member }: { $detail }

journal.cli.journal.archive.source.windows.create.recursive.namespace.witness.event = pembuatan peristiwa saksi namespace rekursif: { $detail }

journal.cli.journal.archive.source.windows.create.recursive.namespace.witness.event.member = pembuatan peristiwa saksi namespace rekursif { $member }: { $detail }

journal.cli.journal.archive.source.windows.drain.recursive.namespace.witness = pengosongan antrean saksi namespace rekursif: { $detail }

journal.cli.journal.archive.source.windows.drain.recursive.namespace.witness.member = pengosongan antrean saksi namespace rekursif { $member }: { $detail }

journal.cli.journal.archive.source.windows.list.retained.directory = penyusunan daftar isi direktori yang dipertahankan: { $detail }

journal.cli.journal.archive.source.windows.list.retained.directory.member = penyusunan daftar isi direktori yang dipertahankan { $member }: { $detail }

journal.cli.journal.archive.source.windows.open.retained.relative.entry = pembukaan entri relatif yang dipertahankan: { $detail }

journal.cli.journal.archive.source.windows.open.retained.relative.entry.member = pembukaan entri relatif yang dipertahankan { $member }: { $detail }

journal.cli.journal.archive.source.windows.parse.retained.directory.listing = penguraian daftar direktori yang dipertahankan: { $detail }

journal.cli.journal.archive.source.windows.parse.retained.directory.listing.member = penguraian daftar direktori yang dipertahankan { $member }: { $detail }

journal.cli.journal.archive.source.windows.query.retained.entry.attributes = kueri atribut entri yang dipertahankan: { $detail }

journal.cli.journal.archive.source.windows.query.retained.entry.attributes.member = kueri atribut entri yang dipertahankan { $member }: { $detail }

journal.cli.journal.archive.source.windows.query.retained.entry.identity = kueri identitas entri yang dipertahankan: { $detail }

journal.cli.journal.archive.source.windows.query.retained.entry.identity.member = kueri identitas entri yang dipertahankan { $member }: { $detail }

journal.cli.journal.archive.source.windows.query.retained.entry.metadata = kueri metadata entri yang dipertahankan: { $detail }

journal.cli.journal.archive.source.windows.query.retained.entry.metadata.member = kueri metadata entri yang dipertahankan { $member }: { $detail }

journal.cli.journal.archive.source.windows.query.retained.entry.type = kueri jenis entri yang dipertahankan: { $detail }

journal.cli.journal.archive.source.windows.query.retained.entry.type.member = kueri jenis entri yang dipertahankan { $member }: { $detail }

journal.cli.journal.archive.source.windows.read.observed.file = pembacaan file yang terdeteksi: { $detail }

journal.cli.journal.archive.source.windows.read.observed.file.member = pembacaan file yang terdeteksi { $member }: { $detail }

journal.cli.journal.archive.source.windows.reverify.retained.relative.directory.identity = verifikasi ulang identitas direktori relatif yang dipertahankan: { $detail }

journal.cli.journal.archive.source.windows.reverify.retained.relative.directory.identity.member = verifikasi ulang identitas direktori relatif yang dipertahankan { $member }: { $detail }

journal.cli.journal.archive.source.windows.size.checked.read.buffer = penetapan ukuran buffer pembacaan terverifikasi: { $detail }

journal.cli.journal.archive.source.windows.size.checked.read.buffer.member = penetapan ukuran buffer pembacaan terverifikasi { $member }: { $detail }

journal.cli.journal.archive.source.windows.trace.retained.relative.directory.listing.open = penelusuran pembukaan daftar direktori relatif yang dipertahankan: { $detail }

journal.cli.journal.archive.source.windows.trace.retained.relative.directory.listing.open.member = penelusuran pembukaan daftar direktori relatif yang dipertahankan { $member }: { $detail }

journal.cli.journal.archive.source.windows.unsupported.arm.recursive.namespace.witness = direktori root jurnal { $path } tidak didukung: pengaktifan saksi namespace rekursif

journal.cli.journal.archive.source.windows.unsupported.cancel.recursive.namespace.witness = direktori root jurnal { $path } tidak didukung: pembatalan saksi namespace rekursif

journal.cli.journal.archive.source.windows.unsupported.check.recursive.namespace.witness = direktori root jurnal { $path } tidak didukung: pemeriksaan saksi namespace rekursif

journal.cli.journal.archive.source.windows.unsupported.drain.recursive.namespace.witness = direktori root jurnal { $path } tidak didukung: pengosongan antrean saksi namespace rekursif

journal.cli.journal.archive.source.windows.unsupported.wait.for.recursive.namespace.witness = direktori root jurnal { $path } tidak didukung: penantian saksi namespace rekursif

journal.cli.journal.archive.source.windows.wait.for.recursive.namespace.witness = penantian saksi namespace rekursif: { $detail }

journal.cli.journal.archive.source.windows.wait.for.recursive.namespace.witness.member = penantian saksi namespace rekursif { $member }: { $detail }

journal.cli.journal.archive.space.overflow = overflow ruang disk yang tersedia

journal.cli.journal.archive.space.platform = pemeriksaan ruang disk tidak didukung di platform ini

journal.cli.journal.archive.stopped.try.again = coba lagi, dan jika berhenti lagi, minta bantuan.

journal.cli.journal.archive.summary = Penggabungan arsip: { $committed } di-commit, { $skipped } dilewati, { $failed } gagal.

journal.cli.journal.archive.target.changed = rute output arsip berubah selama ekspor: { $path }

journal.cli.journal.archive.target.collision = output arsip sudah ada: { $path }

journal.cli.journal.archive.target.invalid = output arsip { $path } tidak valid: { $reason }

journal.cli.journal.archive.target.io = { $operation } gagal untuk { $path }: { $detail }

journal.cli.journal.archive.target.io.open.archive.output.filesystem.root = pembukaan root sistem file output arsip gagal untuk { $path }: { $detail }

journal.cli.journal.archive.target.io.open.archive.output.parent = pembukaan direktori induk output arsip gagal untuk { $path }: { $detail }

journal.cli.journal.archive.target.io.retain.admitted.archive.output.parent = gagal mempertahankan direktori induk output arsip yang lolos admisi untuk { $path }: { $detail }

journal.cli.journal.archive.target.io.revalidate.admitted.archive.output.parent = validasi ulang direktori induk output arsip yang lolos admisi gagal untuk { $path }: { $detail }

journal.cli.journal.archive.target.io.stat.admitted.archive.output.parent = pemeriksaan status direktori induk output arsip yang lolos admisi gagal untuk { $path }: { $detail }

journal.cli.journal.archive.target.io.stat.archive.output.filesystem.root = pemeriksaan status root sistem file output arsip gagal untuk { $path }: { $detail }

journal.cli.journal.archive.target.io.stat.archive.output.final.name = pemeriksaan status nama akhir output arsip gagal untuk { $path }: { $detail }

journal.cli.journal.archive.target.io.stat.archive.output.parent = pemeriksaan status direktori induk output arsip gagal untuk { $path }: { $detail }

journal.cli.journal.archive.target.io.stat.opened.archive.output.parent = pemeriksaan status direktori induk output arsip yang dibuka gagal untuk { $path }: { $detail }

journal.cli.journal.archive.target.io.stat.retained.archive.output.parent = pemeriksaan status direktori induk output arsip yang dipertahankan gagal untuk { $path }: { $detail }

journal.cli.journal.archive.target.unsafe = output arsip adalah { $kind } yang tidak aman: { $path }

journal.cli.journal.archive.target.windows.changed = output arsip berubah: { $path }

journal.cli.journal.archive.target.windows.io = output arsip { $path }: { $detail }

journal.cli.journal.archive.target.windows.unsafe = output arsip { $path } tidak aman: { $reason }

journal.cli.journal.archive.temp.name = tidak dapat mengalokasikan nama sementara arsip yang unik

journal.cli.journal.archive.to.invalid = { $token_to } harus berupa tanggal { $token_yyyymmdd } yang valid

journal.cli.journal.archive.to.required = { $to_flag } memerlukan { $token_yyyymmdd }

journal.cli.journal.archive.zero.write = proses penulis arsip mengembalikan nol byte untuk penulisan yang tidak kosong

journal.cli.journal.facet.argument.ios = tidak tersedia di { $platform }

journal.cli.journal.facet.argument.unexpected = argumen tidak terduga

journal.cli.journal.facet.content.unsafe = konten faset tidak aman: { $path }

journal.cli.journal.facet.doctor.adopted.heading = Faset tanpa registrasi yang diadopsi

journal.cli.journal.facet.doctor.adoption.failed = { $destination } (adopsi gagal: { $error })

journal.cli.journal.facet.doctor.adoption.unmerged = { $folders_remaining ->
   *[other] { $destination } (adopsi gagal: { $error }; { $unmerged } tidak digabungkan)
    }

journal.cli.journal.facet.doctor.argument.merge = { $merge_flag } memerlukan { $adopt_flag }

journal.cli.journal.facet.doctor.collision.heading = Bentrok file biasa

journal.cli.journal.facet.doctor.empty = Tidak ada yang perlu dilaporkan.

journal.cli.journal.facet.doctor.failed.heading = Faset tanpa registrasi yang gagal

journal.cli.journal.facet.doctor.fix.ios = { $fix_flag } tidak tersedia di { $platform }

journal.cli.journal.facet.doctor.folders.hidden = Folder yang namanya diawali titik tidak pernah menjadi faset, jadi deklarasi faset ini diabaikan: { $folders }

journal.cli.journal.facet.doctor.group.ambiguous = { $members }: bernama seperti { $facets }; ganti nama folder agar cocok dengan salah satunya, lalu jalankan dengan { $adopt_flag } { $merge_flag }

journal.cli.journal.facet.doctor.group.damaged = { $members }: bernama seperti { $facets }, yang file { $declaration } miliknya perlu diperbaiki lebih dulu

journal.cli.journal.facet.doctor.help = Penggunaan: { $syntax }{ $line_break }{ $retire_syntax }

journal.cli.journal.facet.doctor.history.failed = pemindaian log tindakan gagal: { $error }

journal.cli.journal.facet.doctor.history.merged = { $name } digabungkan ke { $destination }

journal.cli.journal.facet.doctor.history.recorded = Nama faset nonaktif yang tercatat dari log tindakan:

journal.cli.journal.facet.doctor.history.renamed = { $name } diganti namanya menjadi { $destination }

journal.cli.journal.facet.doctor.history.reused = Faset ini sebelumnya diganti namanya atau digabungkan lalu namanya diberikan ke faset baru, sehingga materi lama yang menyebutnya tidak dapat dibedakan. Tidak ada yang diubah: { $names }

journal.cli.journal.facet.doctor.history.unknown = Log tindakan menyebut nama ini tetapi tidak menyebut ke mana perginya: { $names }. Jika masih ada materi yang menyebutnya, catat dengan { $retire_arguments } atau { $deleted_flag }.

journal.cli.journal.facet.doctor.history.unrecorded = Nama faset yang ditunjukkan log tindakan sudah dinonaktifkan tetapi belum tercatat (jalankan dengan { $fix_flag } untuk mencatatnya):

journal.cli.journal.facet.doctor.leftovers.failed = sisa file penggabungan tidak dapat dibaca: { $error }

journal.cli.journal.facet.doctor.leftovers.kept = Folder sisa dari penggabungan faset yang mungkin menyimpan satu-satunya salinan beberapa file. Jangan hapus folder tersebut; jalankan dengan { $fix_flag } untuk memindahkannya ke tong sampah: { $folders }

journal.cli.journal.facet.doctor.leftovers.moved = Folder sisa dari penggabungan faset dipindahkan ke tong sampah apa adanya: { $folders }

journal.cli.journal.facet.doctor.leftovers.safe = Folder sisa dari penggabungan faset yang terputus, aman dihapus setelah tidak ada penggabungan yang berjalan: { $folders }

journal.cli.journal.facet.doctor.link.duplicate.open = { $facet }: '{ $id }' dikaitkan dari lebih dari satu folder ({ $folders })

journal.cli.journal.facet.doctor.link.duplicate.repaired = { $facet }: '{ $id }' sebelumnya dikaitkan dari lebih dari satu folder ({ $folders })

journal.cli.journal.facet.doctor.link.merged.open = { $folder_count ->
   *[other] { $facet }: '{ $id }' digabungkan ke '{ $successor }', dan folder { $folders } masih mengaitkannya
    }

journal.cli.journal.facet.doctor.link.merged.repaired = { $folder_count ->
   *[other] { $facet }: '{ $id }' digabungkan ke '{ $successor }', dan folder { $folders } sebelumnya mengaitkannya
    }

journal.cli.journal.facet.doctor.link.misnamed.open = { $facet }: '{ $id }' dikaitkan dari folder { $folders }, bukan folder bernama '{ $id }'

journal.cli.journal.facet.doctor.link.misnamed.repaired = { $facet }: '{ $id }' sebelumnya dikaitkan dari folder { $folders }, bukan folder bernama '{ $id }'

journal.cli.journal.facet.doctor.link.unreadable = { $facet }: folder { $folders } memiliki kaitan yang tidak dapat dibaca atau digunakan

journal.cli.journal.facet.doctor.link.unreadable.check = { $facet }: folder { $folders } memiliki kaitan yang tidak dapat dibaca atau digunakan; { $fix_flag } membiarkannya apa adanya

journal.cli.journal.facet.doctor.link.unreadable.undecided = { $facet }: folder { $folders } memiliki kaitan yang tidak dapat dibaca atau digunakan ({ $fix_flag } tidak dapat mengetahui entitas mana yang dikaitkan, sehingga membiarkannya)

journal.cli.journal.facet.doctor.links.check = Kaitan entitas yang perlu diperbaiki (jalankan dengan { $fix_flag } untuk memperbaiki yang dapat diperbaiki):

journal.cli.journal.facet.doctor.links.check.failed = pemeriksaan kaitan entitas gagal: { $error }

journal.cli.journal.facet.doctor.links.left = Kaitan entitas dibiarkan apa adanya:

journal.cli.journal.facet.doctor.links.repair.failed = perbaikan kaitan entitas gagal: { $error }

journal.cli.journal.facet.doctor.links.repaired = Kaitan entitas diperbaiki:

journal.cli.journal.facet.doctor.links.rescan = Jalankan '{ $rescan_command }' untuk menyegarkan indeks.

journal.cli.journal.facet.doctor.lock.failed = kunci faset tidak diperoleh: { $error }

journal.cli.journal.facet.doctor.maintenance.heading = Kegagalan pemeliharaan penggabungan yang sudah di-commit

journal.cli.journal.facet.doctor.merge.collision = { $source } -> { $destination }: { $path } ({ $retained } dipertahankan)

journal.cli.journal.facet.doctor.merge.failed = { $source } -> { $destination } (penggabungan gagal sebelum di-commit: { $error })

journal.cli.journal.facet.doctor.merge.ios = penggabungan faset tidak tersedia di { $platform }

journal.cli.journal.facet.doctor.merged.heading = Faset tanpa registrasi yang digabungkan

journal.cli.journal.facet.doctor.merged.none = Tidak ada faset tanpa registrasi yang didaftarkan atau digabungkan.

journal.cli.journal.facet.doctor.merges.incomplete = satu atau beberapa penggabungan faset tanpa registrasi sudah di-commit dengan kegagalan pemeliharaan

journal.cli.journal.facet.doctor.orphans.count = { $count ->
   *[other] { $count } faset tanpa registrasi ditemukan. Jalankan dengan { $adopt_flag } untuk mendaftarkannya.
    }

journal.cli.journal.facet.doctor.orphans.heading = Faset tanpa registrasi:

journal.cli.journal.facet.doctor.orphans.held = Log tindakan menunjukkan nama faset ini sudah dinonaktifkan, sehingga foldernya tidak didaftarkan; jalankan dengan { $fix_flag } untuk mencatatnya: { $folders }

journal.cli.journal.facet.doctor.orphans.none = Tidak ada faset tanpa registrasi yang ditemukan.

journal.cli.journal.facet.doctor.orphans.retired = Folder ini berisi konten dengan nama faset yang sudah digabungkan atau diganti namanya menjadi faset lain, sehingga tidak didaftarkan sebagai faset; filenya dibiarkan di tempatnya: { $folders }

journal.cli.journal.facet.doctor.queue.failed = perbaikan selesai, tetapi pembaruan pencarian tidak dapat dimasukkan ke antrean: { $error }

journal.cli.journal.facet.doctor.reference = - { $name }: { $count } ({ $first } sampai { $last })

journal.cli.journal.facet.doctor.references.command = Agar dapat dijangkau lagi, jalankan: { $retire_command }

journal.cli.journal.facet.doctor.references.failed = pemindaian referensi gagal: { $error }

journal.cli.journal.facet.doctor.references.missing = Segmen menyebut faset ini, yang tidak ada dan tidak tercatat sebagai nonaktif. Agen yang dibatasi pada faset pilihan tidak dapat melihat materi tersebut; yang lainnya dapat melihatnya:

journal.cli.journal.facet.doctor.registered.none = Tidak ada faset tanpa registrasi yang didaftarkan.

journal.cli.journal.facet.doctor.registration.failed = { $slug } didaftarkan, tetapi catatannya tidak dapat ditulis: { $error }

journal.cli.journal.facet.doctor.repair.failed = nama faset nonaktif tidak dapat diperbaiki: { $error }

journal.cli.journal.facet.doctor.repaired.count = { $repaired ->
   *[other] { $repaired } faset tanpa registrasi diperbaiki. pencarian sedang memperbarui indeks.
    }

journal.cli.journal.facet.doctor.repaired.heading = Faset tanpa registrasi yang diperbaiki:

journal.cli.journal.facet.doctor.repairs.failed = satu atau beberapa perbaikan faset tanpa registrasi gagal

journal.cli.journal.facet.doctor.repairs.failed.count = { $repaired ->
   *[other] { $failed_orphans ->
       *[other] { $repaired } faset tanpa registrasi diperbaiki; { $failed_orphans } faset tanpa registrasi gagal. Jalankan '{ $rescan_command }' untuk menyegarkan indeks.
        }
    }

journal.cli.journal.facet.doctor.repairs.maintenance.count = { $repaired ->
   *[other] { $merges ->
       *[other] { $repaired } faset tanpa registrasi diperbaiki; { $merges } penggabungan sudah di-commit tetapi melaporkan kegagalan pemeliharaan setelah di-commit. Lihat 'Kegagalan pemeliharaan penggabungan yang sudah di-commit' di atas. Jalankan '{ $rescan_command }' untuk menyegarkan indeks.
        }
    }

journal.cli.journal.facet.doctor.retired.malformed = { $retired_path } tidak dapat diurai ({ $detail }). Jalankan dengan { $fix_flag } untuk membangunnya ulang; tidak ada satu pun nama reservasinya yang dibebaskan.

journal.cli.journal.facet.doctor.retired.rebuilt = { $retired_path } tidak dapat diurai ({ $detail }); file dipindahkan ke { $path } dan dibangun ulang.

journal.cli.journal.facet.doctor.retired.reserved = Nama ini tidak dapat ditelusuri dan dicatat sebagai dihapus: { $names }.

journal.cli.journal.facet.doctor.retired.unreadable = { $retired_path } tidak dapat dibaca ({ $detail }). Periksa izinnya; file dibiarkan apa adanya.

journal.cli.journal.facet.doctor.search.failed = pembaruan pencarian tidak dapat dimasukkan ke antrean: { $error }

journal.cli.journal.facet.doctor.search.queued = pencarian sedang memperbarui indeks dengan perubahan faset.

journal.cli.journal.facet.doctor.search.skipped = Pencarian tidak diperbarui karena { $retired_path } belum dapat digunakan.

journal.cli.journal.facet.doctor.twins.heading = Folder yang namanya sama seperti faset yang Anda miliki:

journal.cli.journal.facet.doctor.twins.merge = Folder ini tidak pernah didaftarkan di sampingnya. Jalankan dengan { $adopt_flag } { $merge_flag } untuk menggabungkannya ke dalamnya; penggabungan bersifat permanen, dan untuk file yang ada di keduanya, salinan milik faset yang dipertahankan.

journal.cli.journal.facet.doctor.twins.preview = Untuk melihat dulu apa yang akan dibawa: { $merge_command } { $source } { $into_flag } { $destination } { $dry_run_flag }

journal.cli.journal.facet.doctor.unclear.heading = Folder yang dibiarkan apa adanya

journal.cli.journal.facet.doctor.variants.heading = Grup varian nama:

journal.cli.journal.facet.doctor.variants.merge = Folder ini tidak didaftarkan. Jalankan dengan { $adopt_flag } { $merge_flag } untuk menyatukannya menjadi satu.

journal.cli.journal.facet.doctor.variants.register = Jalankan dengan { $adopt_flag } { $merge_flag } untuk menyatukan varian nama sebelum mendaftarkannya.

journal.cli.journal.facet.entry.unsafe = entri faset tidak aman: { $path }

journal.cli.journal.facet.hidden.damaged = nama tersembunyi di { $path } tidak dapat dibaca, sehingga tidak ada yang diubah: { $detail }

journal.cli.journal.facet.hidden.empty = tidak ada nama yang diberikan

journal.cli.journal.facet.hidden.field.text = { $key } bukan teks

journal.cli.journal.facet.hidden.field.unknown = kolom { $key } tidak dikenal

journal.cli.journal.facet.hidden.names.list = { $names_field } bukan daftar

journal.cli.journal.facet.hidden.row.empty = nama kosong

journal.cli.journal.facet.hidden.row.error = nama { $index }: { $detail }

journal.cli.journal.facet.hidden.row.object = bukan objek

journal.cli.journal.facet.json.object = { $path } bukan objek { $json_format }

journal.cli.journal.facet.link.conflict = { $path } memiliki isi berbeda di folder yang digabungkan, sehingga tidak ada yang digabungkan

journal.cli.journal.facet.link.file.encoding = { $path } bukan teks { $encoding }

journal.cli.journal.facet.link.ids.exhausted = nomor ID untuk catatan sudah habis

journal.cli.journal.facet.link.invalid.name = '{ $name }' tidak dapat digunakan sebagai ID entitas

journal.cli.journal.facet.link.not.file = { $path } adalah folder atau tautan, bukan file, sehingga tidak ada yang digabungkan

journal.cli.journal.facet.link.observation.corrupt = observasi rusak di { $source }: { $detail }

journal.cli.journal.facet.link.observation.malformed = observasi berformat salah di { $source } pada baris { $line }: { $reason }

journal.cli.journal.facet.link.occupied = folder '{ $id }' berisi entitas lain atau tidak dapat dibaca

journal.cli.journal.facet.link.repair.destination = folder untuk '{ $id }' di faset tujuan penggabungan berisi entitas lain atau tidak dapat dibaca, sehingga tidak ada yang diubah; jalankan '{ $doctor_command }' untuk melihat apa yang perlu diperbaiki

journal.cli.journal.facet.link.repair.named = folder untuk '{ $id }' di faset '{ $facet }' berisi entitas lain atau tidak dapat dibaca, sehingga tidak ada yang diubah; jalankan '{ $doctor_command }' untuk melihat apa yang perlu diperbaiki

journal.cli.journal.facet.link.successor.missing = entitas tujuannya tidak ditemukan

journal.cli.journal.facet.log.action.queue = pembaruan pencarian log tindakan tidak dapat dimasukkan ke antrean: { $error }

journal.cli.journal.facet.log.detections.queue = deteksi faset tidak dimasukkan ke antrean pencarian facet={ $facet } cause={ $error }

journal.cli.journal.facet.log.trash.unfinished = item tong sampah { $id }: dipindahkan, penyelesaiannya menyusul: { $error }

journal.cli.journal.facet.merge.argument.confirm = penggabungan bersifat permanen dan tidak dapat diurungkan; tinjau dengan { $dry_run_flag }, lalu jalankan lagi dengan { $yes_flag }

journal.cli.journal.facet.merge.argument.dest = { $into_flag } memerlukan { $destination_argument }

journal.cli.journal.facet.merge.argument.into = { $into_dest } wajib diisi

journal.cli.journal.facet.merge.argument.invalid = { $source_argument } atau { $destination_argument } tidak valid

journal.cli.journal.facet.merge.argument.source = { $source_argument } wajib diisi

journal.cli.journal.facet.merge.cleanup.failed = penggabungan selesai, tetapi folder sisanya tidak dapat dihapus: { $error }; jalankan '{ $repair_command }' untuk merapikannya

journal.cli.journal.facet.merge.collisions.kept = Kedua faset memiliki file ini. '{ $destination }' mempertahankan salinannya sendiri; salinan di '{ $source }' dipertahankan, dan '{ $repair_command }' memindahkannya ke tong sampah:

journal.cli.journal.facet.merge.collisions.trashed = Kedua faset memiliki file ini. '{ $destination }' mempertahankan salinannya sendiri; salinan di '{ $source }' ada di tong sampah:

journal.cli.journal.facet.merge.complete = '{ $source }' digabungkan ke '{ $destination }'. Pembangunan ulang indeks selesai.

journal.cli.journal.facet.merge.destination.absent = '{ $destination }' bukan faset

journal.cli.journal.facet.merge.destination.id = '{ $destination }' belum memiliki ID tetap; jalankan '{ $backfill_command }' lebih dulu

journal.cli.journal.facet.merge.destination.retired = '{ $destination }' tercatat sebagai nama faset nonaktif; jalankan '{ $doctor_command }' untuk detail

journal.cli.journal.facet.merge.detections.failed = deteksinya tidak dimasukkan ke antrean

journal.cli.journal.facet.merge.failed = penggabungan faset gagal

journal.cli.journal.facet.merge.help = Penggunaan: { $syntax }

journal.cli.journal.facet.merge.preview.empty = Tidak ada.

journal.cli.journal.facet.merge.preview.entities = { $count ->
   *[other] { $count } entitas dikaitkan di kedua faset; masing-masing akan memiliki satu kaitan dengan tetap menyimpan setiap catatan.
    }

journal.cli.journal.facet.merge.preview.fields = Kolom entitas tempat '{ $destination }' akan mempertahankan nilainya sendiri yang berbeda:

journal.cli.journal.facet.merge.preview.files = File yang dimiliki kedua faset dan tidak dapat digabungkan. '{ $destination }' akan mempertahankan salinannya sendiri, dan salinan di '{ $source }' akan dipindahkan ke tong sampah:

journal.cli.journal.facet.merge.preview.heading = Simulasi, tidak ada yang diubah. Menggabungkan '{ $source }' ke '{ $destination }' akan menghilangkan:

journal.cli.journal.facet.merge.preview.notes = { $count ->
   *[other] { $count } catatan akan mendapat nomor baru setelah catatan yang sudah ada.
    }

journal.cli.journal.facet.merge.preview.records = Item yang akan dibuang karena item berbeda dengan ID yang sama dipertahankan (item pertama untuk setiap ID dipertahankan, dengan membaca '{ $destination }' lebih dulu):

journal.cli.journal.facet.merge.preview.settings = Pengaturan di { $declaration } milik '{ $source }', yang tidak akan dibawa.

journal.cli.journal.facet.merge.queue.failed = perbaikan selesai, tetapi pembaruan pencarian tidak dapat dimasukkan ke antrean: { $error }

journal.cli.journal.facet.merge.scratch.failed = simulasi tidak dapat menghapus salinan sementara { $path }: { $error }; tidak ada hal lain yang diubah, dan folder tersebut boleh dihapus

journal.cli.journal.facet.merge.source.absent = '{ $source }' bukan faset

journal.cli.journal.facet.merge.source.declared = '{ $source }' adalah faset yang dideklarasikan, bukan folder tanpa registrasi

journal.cli.journal.facet.merge.source.only = '{ $source }' adalah satu-satunya faset yang tidak dijeda, dan jurnal harus mempertahankan setidaknya satu; aktifkan lagi '{ $destination }' lebih dulu

journal.cli.journal.facet.merge.source.retired = '{ $source }' adalah nama faset nonaktif

journal.cli.journal.facet.merge.trash.failed = penggabungan selesai, tetapi file yang digantikannya tidak dapat dipindahkan ke tong sampah: { $error }; file tersebut dipertahankan, dan '{ $repair_command }' memindahkannya ke sana

journal.cli.journal.facet.name.encoding = nama faset bukan { $encoding }

journal.cli.journal.facet.name.unsafe = deklarasi faset tidak aman untuk { $slug }

journal.cli.journal.facet.notify.queue = pembaruan pencarian tidak dapat dimasukkan ke antrean: { $error }

journal.cli.journal.facet.notify.search = pencarian tidak diperbarui: { $reason }

journal.cli.journal.facet.path.encoding = { $path } bukan { $encoding }

journal.cli.journal.facet.path.plain = { $path } bukan jalur biasa

journal.cli.journal.facet.record.declaration.damaged = deklarasi faset rusak: { $detail }

journal.cli.journal.facet.record.declaration.exists = deklarasi faset sudah ada: { $path }

journal.cli.journal.facet.record.declaration.invalid = deklarasi faset bukan objek: { $path }

journal.cli.journal.facet.record.declaration.missing = deklarasi faset tidak ditemukan: { $path }

journal.cli.journal.facet.record.declaration.unreadable = deklarasi faset tidak dapat dibaca: { $detail }

journal.cli.journal.facet.record.id.duplicate = pengenal faset berformat benar yang duplikat sudah ada di disk: { $id }

journal.cli.journal.facet.record.id.entropy = tidak dapat memperoleh byte acak untuk pengenal: { $error }

journal.cli.journal.facet.record.id.exhausted = percobaan ulang habis saat membuat pengenal faset unik

journal.cli.journal.facet.record.link.invalid = kaitan entitas faset bukan objek: { $path }

journal.cli.journal.facet.record.malformed.activity = tidak dapat membaca definisi aktivitas di { $path } baris { $line }: { $reason }

journal.cli.journal.facet.record.malformed.observation = observasi berformat salah { $source } baris { $line }: { $reason }

journal.cli.journal.facet.record.marker.invalid = penanda penyelesaian perbaikan kaitan entitas faset kosong atau berformat salah: { $path }

journal.cli.journal.facet.record.minimum = faset '{ $facet }' adalah satu-satunya faset yang aktif; jurnal harus mempertahankan setidaknya satu

journal.cli.journal.facet.record.missing.names = objek { $names_field } tidak ada

journal.cli.journal.facet.record.name.retired = nama faset '{ $name }' milik faset yang sudah digabungkan atau diganti namanya, dan sekarang mengarah ke sana

journal.cli.journal.facet.record.not.object = bukan objek { $json_format }

journal.cli.journal.facet.record.reason.content = diharapkan objek dengan konten string yang tidak kosong

journal.cli.journal.facet.record.reason.history = kolom { $history_field } tidak valid

journal.cli.journal.facet.record.reason.id = { $id_field } harus berupa bilangan bulat tak bertanda

journal.cli.journal.facet.record.reason.json = { $json_format } tidak valid

journal.cli.journal.facet.record.reason.object = diharapkan objek

journal.cli.journal.facet.record.reason.relation = diharapkan objek dengan string konten atau relasi yang tidak kosong

journal.cli.journal.facet.record.reason.retired = kolom { $retired_field } tidak valid

journal.cli.journal.facet.record.retired.conflict = nama faset '{ $name }' sudah tercatat sebagai nonaktif dengan hasil berbeda

journal.cli.journal.facet.record.retired.damaged = { $retired_path } tidak dapat dibaca ({ $detail }); jalankan '{ $repair_command }'

journal.cli.journal.facet.record.source.snapshot = snapshot

journal.cli.journal.facet.retire.argument = { $retire_flag } memerlukan { $name_argument } lalu { $into_facet } atau { $deleted_flag }

journal.cli.journal.facet.retire.deleted = '{ $name }' dicatat sebagai dihapus. pencarian sedang memperbarui indeks.

journal.cli.journal.facet.retire.encoding = nama harus berupa { $encoding }

journal.cli.journal.facet.retire.folder = '{ $name }' adalah folder di jurnal ini; hanya nama yang sudah tidak ada yang dapat dinonaktifkan

journal.cli.journal.facet.retire.merged = '{ $name }' dicatat sebagai digabungkan ke '{ $target }'. pencarian sedang memperbarui indeks.

journal.cli.journal.facet.retire.name = '{ $name }' bukan nama faset

journal.cli.journal.facet.retire.target = '{ $target }' bukan faset dengan ID tetap; jalankan '{ $backfill_command }' lebih dulu

journal.cli.journal.facet.transaction.exists = jalur transaksi sudah ada: { $path }

journal.cli.journal.facet.transaction.rollback = transaksi gagal dan dibatalkan (rollback): { $primary }

journal.cli.journal.facet.transaction.rollback.failed = transaksi gagal ({ $primary }); pembatalan (rollback) juga gagal ({ $rollback_error })

journal.cli.journal.facet.trash.absent = item itu sudah tidak ada lagi di tong sampah

journal.cli.journal.facet.trash.busy = item itu sedang dipulihkan atau dihapus permanen

journal.cli.journal.facet.trash.io = tong sampah Anda tidak dapat diubah: { $error }

journal.cli.journal.facet.trash.missing = { $item } tersebut tidak ada di jurnal Anda

journal.cli.journal.facet.trash.unfinished = item berada di tong sampah, yang akan menyelesaikan pemindahannya

journal.cli.journal.facet.trash.unknown = build ini tidak dapat memulihkan item tersebut

journal.cli.journal.help.desc.doctor = periksa status jurnal dan prasyarat lokal

journal.cli.journal.help.desc.down = hentikan jurnal Anda

journal.cli.journal.help.desc.mcp = hubungkan agen pemrograman dan periksa rute { $term } lokal atau jarak jauh

journal.cli.journal.help.desc.open = buka jurnal Anda di browser (contoh: { $example_cmd })

journal.cli.journal.help.desc.setup = siapkan jurnal Anda di komputer ini

journal.cli.journal.help.desc.status = tampilkan apakah jurnal Anda ada dan berapa hari yang disimpannya

journal.cli.journal.help.desc.up = mulai jurnal Anda dan tunggu sampai siap

journal.cli.journal.help.overview = { $invocation } - jurnal di komputer ini{ $line_break }{ $line_break }Penggunaan: { $syntax }{ $line_break }{ $line_break }{ $old_command } sudah dipindahkan ke '{ $invocation }'; gunakan perintah itu untuk operasi jurnal lokal.{ $line_break }{ $line_break }Perintah lokal:{ $line_break }{ $commands }{ $line_break }{ $line_break }Perintah proses:{ $line_break }{ $processes }{ $line_break }{ $line_break }Perintah lokal jurnal:{ $line_break }{ $local }{ $line_break }{ $line_break }Opsi:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_4 }Tampilkan bantuan ini{ $line_break }{ $syntax_continuation_17 }{ $line_break }{ $syntax_continuation_18 }


journal.cli.journal.help.path = usage: { $syntax }{ $line_break }{ $line_break }Cetak jalur jurnal yang di-resolve.

journal.cli.journal.help.root = usage: { $syntax }{ $line_break }{ $line_break }Cetak direktori root proyek.

journal.cli.journal.help.setup.copy = usage: { $syntax }

journal.cli.journal.help.status = usage: { $syntax }{ $line_break }{ $line_break }Cetak apakah jurnal ada dan berapa hari yang dimilikinya.

journal.cli.journal.help.usage = Penggunaan: { $syntax }

journal.cli.journal.helper.inspect = { $code }: tidak dapat memeriksa file executable journal native: { $error }

journal.cli.journal.helper.missing.mac = { $code }: { $path }. Instal ulang aplikasi jurnal.

journal.cli.journal.helper.missing.other = { $code }: { $path }. Instal ulang { $package }.

journal.cli.journal.helper.mode.mac = { $code }: { $path }. Instal ulang aplikasi jurnal.

journal.cli.journal.helper.mode.other = { $code }: { $path }. Instal ulang { $package }.

journal.cli.journal.host.path.utf8 = resolusi jalur jurnal native gagal: jalur jurnal yang di-resolve bukan UTF-8 yang valid

journal.cli.journal.host.status.absent = Jurnal: { $path }{ $line_break }Sumber: { $source }{ $line_break }Ada: tidak{ $line_break }Hari: { $days }

journal.cli.journal.host.status.directory = status jurnal native gagal: direktori root jurnal bukan direktori: { $path }

journal.cli.journal.host.status.exists = Jurnal: { $path }{ $line_break }Sumber: { $source }{ $line_break }Ada: ya{ $line_break }Hari: { $days }

journal.cli.journal.host.status.inspect = status jurnal native gagal: tidak dapat memeriksa { $path }: { $error }

journal.cli.journal.host.status.mark = Tanda: { $mark }

journal.cli.journal.host.status.mark.unavailable = tidak tersedia saat ini

journal.cli.journal.host.status.utf8 = status jurnal native gagal: jalur jurnal yang di-resolve bukan UTF-8 yang valid

journal.cli.journal.indexer.argument.argument = argumen tidak terduga

journal.cli.journal.indexer.argument.budget = { $budget_seconds_flag } memerlukan angka positif

journal.cli.journal.indexer.argument.drain = { $drain_flag } memerlukan { $apply_flag }

journal.cli.journal.indexer.argument.duplicate = argumen tidak terduga atau duplikat

journal.cli.journal.indexer.argument.file = { $rescan_file_flag } memerlukan { $path }

journal.cli.journal.indexer.argument.ios = tidak tersedia di { $ios }

journal.cli.journal.indexer.argument.missing.agent = { $agent_flag } memerlukan { $agent }

journal.cli.journal.indexer.argument.missing.day = { $day_flag } memerlukan { $day }

journal.cli.journal.indexer.argument.missing.day.from = { $day_from_flag } memerlukan { $day }

journal.cli.journal.indexer.argument.missing.day.to = { $day_to_flag } memerlukan { $day }

journal.cli.journal.indexer.argument.missing.facet = { $facet_flag } memerlukan { $facet }

journal.cli.journal.indexer.argument.missing.limit = { $limit_flag } memerlukan bilangan bulat non-negatif

journal.cli.journal.indexer.argument.missing.offset = { $offset_flag } memerlukan bilangan bulat non-negatif

journal.cli.journal.indexer.argument.missing.stream = { $stream_flag } memerlukan { $stream }

journal.cli.journal.indexer.argument.missing.top = { $top_flag } memerlukan bilangan bulat non-negatif

journal.cli.journal.indexer.argument.rescan.conflict = { $rescan_file_flag } tidak dapat digabungkan dengan { $rescan_flag } atau { $rescan_full_flag }

journal.cli.journal.indexer.argument.unsupported = file tidak didukung

journal.cli.journal.indexer.build.building = build: sedang dibangun

journal.cli.journal.indexer.build.complete = build: selesai

journal.cli.journal.indexer.build.unknown = build: tidak diketahui

journal.cli.journal.indexer.calendar.at = baris { $line }: { $reason }

journal.cli.journal.indexer.calendar.import = catatan kalender di { $rel } dilewati: { $error }

journal.cli.journal.indexer.calendar.line.repeat = baris catatan kalender { $line } mengulang suatu acara

journal.cli.journal.indexer.calendar.line.skip = baris catatan kalender { $line } dilewati: { $reason }

journal.cli.journal.indexer.calendar.segment = catatan kalender dilewati: { $rel } tidak berada di dalam segmen

journal.cli.journal.indexer.calendar.settings = acara kalender di { $path } dicantumkan setelah file pengaturan dapat dibaca: { $error }

journal.cli.journal.indexer.calendar.source = catatan kalender hanya dibaca dari aliran kalender dan impor kalender: { $rel }

journal.cli.journal.indexer.calendar.unlisted = catatan kalender di { $path } tidak dicantumkan: { $reason }

journal.cli.journal.indexer.calendar.validation.account.must.be.a.string.or.null = { $account_field } harus berupa string atau { $null_key }

journal.cli.journal.indexer.calendar.validation.all.day.must.be.true.or.false = { $all_day_field } harus berupa { $true_key } atau { $false_key }

journal.cli.journal.indexer.calendar.validation.attendee.status.must.be.a.string.or.null = { $status_field } peserta harus berupa string atau { $null_key }

journal.cli.journal.indexer.calendar.validation.attendee.you.must.be.true.or.false = { $you_field } peserta harus berupa { $true_key } atau { $false_key }

journal.cli.journal.indexer.calendar.validation.attendees.must.be.an.array = { $attendees_field } harus berupa array

journal.cli.journal.indexer.calendar.validation.change.must.be.added.changed.or.removed = { $change_field } harus berupa { $added_changed_or_removed_key }

journal.cli.journal.indexer.calendar.validation.changed.at.falls.outside.the.segment.window = { $changed_at_field } berada di luar rentang segmen

journal.cli.journal.indexer.calendar.validation.changed.at.must.be.a.time.with.an.offset = { $changed_at_field } harus berupa waktu dengan offset

journal.cli.journal.indexer.calendar.validation.each.attendee.must.be.an.object = setiap peserta harus berupa objek

journal.cli.journal.indexer.calendar.validation.end.cannot.be.read.as.a.date.or.time = { $end_field } tidak dapat dibaca sebagai tanggal atau waktu

journal.cli.journal.indexer.calendar.validation.end.is.before.start = { $end_field } mendahului waktu mulai

journal.cli.journal.indexer.calendar.validation.end.must.be.a.string.or.null = { $end_field } harus berupa string atau { $null_key }

journal.cli.journal.indexer.calendar.validation.event.and.occurrence.repeat.an.earlier.line = { $event_field } dan kejadian mengulang baris sebelumnya

journal.cli.journal.indexer.calendar.validation.event.must.be.a.non.empty.string = { $event_field } harus berupa string yang tidak kosong

journal.cli.journal.indexer.calendar.validation.expanded.must.be.true.when.present = { $expanded_field } harus berupa { $true_key } jika ada

journal.cli.journal.indexer.calendar.validation.field.missing = { $key } tidak ada

journal.cli.journal.indexer.calendar.validation.field.type = { $key } harus berupa string atau { $null_input }

journal.cli.journal.indexer.calendar.validation.file.encoding = file bukan { $encoding }

journal.cli.journal.indexer.calendar.validation.file.holds.no.notes = file tidak berisi catatan

journal.cli.journal.indexer.calendar.validation.file.lines = file berisi lebih dari 5.000 catatan

journal.cli.journal.indexer.calendar.validation.file.size = file berisi lebih dari 8 { $unit }

journal.cli.journal.indexer.calendar.validation.filename = nama file harus berupa { $prefix } diikuti 64 digit heksadesimal huruf kecil dan { $suffix }

journal.cli.journal.indexer.calendar.validation.import.must.be.a.non.empty.string = { $import_field } harus berupa string yang tidak kosong

journal.cli.journal.indexer.calendar.validation.imported.at.must.be.a.time.with.an.offset = { $imported_at_key } harus berupa waktu dengan offset

journal.cli.journal.indexer.calendar.validation.line.is.empty = baris kosong

journal.cli.journal.indexer.calendar.validation.line.is.not.a.json.object = baris bukan objek { $json_key }

journal.cli.journal.indexer.calendar.validation.occurrence.cannot.be.read.as.a.date.or.time = { $occurrence_field } tidak dapat dibaca sebagai tanggal atau waktu

journal.cli.journal.indexer.calendar.validation.occurrence.must.be.a.string.or.null = { $occurrence_field } harus berupa string atau { $null_key }

journal.cli.journal.indexer.calendar.validation.organizer.must.be.an.object.or.null = { $organizer_field } harus berupa objek atau { $null_key }

journal.cli.journal.indexer.calendar.validation.person.field = { $key } { $what } harus berupa string atau { $null_input }

journal.cli.journal.indexer.calendar.validation.segment.grid = segmen harus menunjuk satu jendela 300 detik pada kisi jurnal

journal.cli.journal.indexer.calendar.validation.segment.must.name.a.span.on.its.day = segmen harus menunjuk rentang pada harinya

journal.cli.journal.indexer.calendar.validation.start.and.end.must.be.dates.exactly.when.all.day.is.true = { $start_field } dan { $end_field } harus berupa tanggal jika, dan hanya jika, { $all_day_field } bernilai { $true_key }

journal.cli.journal.indexer.calendar.validation.start.and.end.must.both.carry.an.offset.or.both.have.none = { $start_field } dan { $end_field } harus sama-sama memiliki offset atau sama-sama tanpa offset

journal.cli.journal.indexer.calendar.validation.start.cannot.be.read.as.a.date.or.time = { $start_field } tidak dapat dibaca sebagai tanggal atau waktu

journal.cli.journal.indexer.calendar.validation.start.is.missing = { $start_field } tidak ada

journal.cli.journal.indexer.calendar.validation.version = { $v_field } harus bernilai 1

journal.cli.journal.indexer.chunker.activity = versi aktivitas desktop tidak didukung

journal.cli.journal.indexer.chunker.calendar = catatan kalender dilewati: { $reason }

journal.cli.journal.indexer.chunker.lines = { $collapsed ->
   *[other] Spasi kosong dirapikan pada { $collapsed } baris Markdown yang terlalu panjang selama pengindeksan
    }

journal.cli.journal.indexer.classification.absent = klasifikasi: basis data tidak ada

journal.cli.journal.indexer.classification.complete = klasifikasi: selesai (diproses { $processed }, belum diklasifikasikan { $unclassified })

journal.cli.journal.indexer.classification.incomplete = klasifikasi: file pendamping belum lengkap di kursor '{ $cursor }' (jalankan '{ $repair }')

journal.cli.journal.indexer.classification.mismatch = klasifikasi: cakupan tidak cocok di kursor '{ $cursor }' (diproses { $processed }, tersisa { $remaining }, tidak ada { $missing }, belum diklasifikasikan { $unclassified })

journal.cli.journal.indexer.classification.missing = { $missing ->
   *[other] ketidakcocokan cakupan klasifikasi potongan: { $missing } baris tidak ada
    }

journal.cli.journal.indexer.classification.progress = klasifikasi: sedang berlangsung di kursor '{ $cursor }' (diproses { $processed }, tersisa { $remaining }, tidak ada { $missing }, belum diklasifikasikan { $unclassified })

journal.cli.journal.indexer.classification.stall = pemrosesan yang tertinggal untuk klasifikasi potongan macet: { $err }

journal.cli.journal.indexer.classification.stalled = klasifikasi: macet di '{ $path }' (diproses { $processed }, tersisa { $remaining }, tidak ada { $missing }, belum diklasifikasikan { $unclassified })

journal.cli.journal.indexer.classification.unready = klasifikasi: belum siap di kursor '{ $cursor }' (jalankan '{ $repair_command }')

journal.cli.journal.indexer.database.absent = indeks: tidak ada

journal.cli.journal.indexer.database.files = file: { $discovered } di disk, { $indexed } diindeks, { $current } terkini, { $stale } usang, { $missing } tidak ada, { $failed } gagal, { $orphaned } tanpa entri, { $retained } dipertahankan sampai pemindaian penuh, { $ineligible_rows } tidak lagi dapat diindeks tetapi masih di pencarian, { $unreadable } tidak dapat dibaca, { $ineligible } tidak dapat diindeks

journal.cli.journal.indexer.database.present = indeks: ada

journal.cli.journal.indexer.database.sqlite = bukan basis data { $sqlite }

journal.cli.journal.indexer.database.unreadable = indeks: tidak dapat dibaca ({ $reason })

journal.cli.journal.indexer.discovery.listing = traversal glob gagal: mencoba membaca `{ $path }` menghasilkan kesalahan: { $error }

journal.cli.journal.indexer.discovery.pattern = pola glob tidak valid: { $error }

journal.cli.journal.indexer.discovery.prefix = jalur yang ditemukan { $path } tidak berada di bawah direktori root { $root }

journal.cli.journal.indexer.discovery.relative = jalur yang ditemukan bukan { $encoding } yang valid: { $path }

journal.cli.journal.indexer.discovery.root = direktori root glob bukan { $encoding } yang valid: { $path }

journal.cli.journal.indexer.drain.result = { $processed ->
   *[other] { $remaining ->
       *[other] { $processed } pembaruan pencarian diterapkan; { $failed } gagal; { $remaining } tersisa dalam antrean.
    }
    }

journal.cli.journal.indexer.edge.blob = baris sisi berisi nilai blob yang tidak didukung

journal.cli.journal.indexer.edge.day = Hari sisi tidak valid: { $day }

journal.cli.journal.indexer.edge.dst = baris sisi memerlukan string { $dst_field } yang tidak kosong

journal.cli.journal.indexer.edge.event = stempel waktu peristiwa di luar rentang { $integer }

journal.cli.journal.indexer.edge.integer = kolom bilangan bulat sisi { $field } di luar rentang { $integer }

journal.cli.journal.indexer.edge.json = penguraian { $json } sumber sisi gagal untuk { $path }: { $error }

journal.cli.journal.indexer.edge.kind = Jenis sisi tidak dikenal: { $kind }

journal.cli.journal.indexer.edge.path = jalur observasi tidak valid: { $path }

journal.cli.journal.indexer.edge.payload = muatan { $source } harus berupa objek { $json }, diterima { $value_type }

journal.cli.journal.indexer.edge.refresh = Melewati penyegaran sisi untuk { $rel }: { $error }

journal.cli.journal.indexer.edge.relation = relasi observasi tidak memiliki { $kind_field }

journal.cli.journal.indexer.edge.segment.day = Hari segmen tidak valid: { $day }

journal.cli.journal.indexer.edge.segment.key = Kunci segmen tidak valid: { $segment }

journal.cli.journal.indexer.edge.segment.time = stempel waktu segmen di luar rentang { $integer }

journal.cli.journal.indexer.edge.src = baris sisi memerlukan string { $src_field } yang tidak kosong

journal.cli.journal.indexer.edge.string = tidak dapat mereproduksi { $python } untuk nilai { $field } berjenis { $value_type }

journal.cli.journal.indexer.edge.target = { $target_field } pada relasi observasi harus berupa string yang tidak kosong

journal.cli.journal.indexer.edge.type = jenis sisi untuk { $source } harus berupa string, diterima { $value_type }

journal.cli.journal.indexer.edge.unsupported = kolom sisi { $field } tidak mendukung { $value_type }

journal.cli.journal.indexer.error.file = rescan-file gagal: { $detail }

journal.cli.journal.indexer.error.rebuild = pembangunan ulang sisi gagal: { $detail }

journal.cli.journal.indexer.error.reset = pengaturan ulang gagal: { $detail }

journal.cli.journal.indexer.error.scan = pemindaian gagal: { $detail }

journal.cli.journal.indexer.files.activity.membership.insert = penyisipan keanggotaan aktivitas gagal untuk { $rel }: { $error }

journal.cli.journal.indexer.files.activity.provenance.insert = penyisipan asal-usul aktivitas gagal untuk { $rel }: { $error }

journal.cli.journal.indexer.files.calendar.listing = pembuatan daftar kalender gagal untuk { $rel }: { $error }

journal.cli.journal.indexer.files.calendar.note.insert = penyisipan catatan kalender gagal untuk { $rel }: { $error }

journal.cli.journal.indexer.files.chunk.group.offset.insert = penyisipan offset grup potongan gagal untuk { $rel }: { $error }

journal.cli.journal.indexer.files.chunk.insert = penyisipan potongan gagal untuk { $rel }: { $error }

journal.cli.journal.indexer.files.chunk.source.mapping = pemetaan sumber potongan gagal untuk { $rel }: { $error }

journal.cli.journal.indexer.files.classification.insert = penyisipan klasifikasi gagal untuk { $rel }: { $error }

journal.cli.journal.indexer.files.content.read = pembacaan konten gagal untuk { $rel }: { $error }

journal.cli.journal.indexer.files.facet = pemindaian deklarasi faset gagal untuk { $rel }: { $error }

journal.cli.journal.indexer.files.hidden = { $rel } sementara tidak disertakan dalam pencarian: { $cause }

journal.cli.journal.indexer.files.memory.chain.serialization = serialisasi rantai kenangan gagal untuk { $rel }: { $error }

journal.cli.journal.indexer.files.memory.missing = file asli kenangan yang tervalidasi tidak ditemukan untuk { $rel }

journal.cli.journal.indexer.files.memory.origin.serialization = serialisasi asal kenangan gagal untuk { $rel }: { $error }

journal.cli.journal.indexer.files.memory.original.insert = penyisipan file asli kenangan gagal untuk { $rel }: { $error }

journal.cli.journal.indexer.files.memory.utf = file asli kenangan bukan { $utf } untuk { $rel }: { $error }

journal.cli.journal.indexer.files.partial = { $rel } sementara sebagian tidak disertakan dalam pencarian: { $cause }

journal.cli.journal.indexer.files.screen.text.source.insert = penyisipan sumber teks layar gagal untuk { $rel }: { $error }

journal.cli.journal.indexer.generation.locked = generasi: { $generation } (versi ini membaca hingga { $known }; dapat ditulis: tidak)

journal.cli.journal.indexer.generation.writable = generasi: { $generation } (versi ini membaca hingga { $known }; dapat ditulis: ya)

journal.cli.journal.indexer.help.drain = Penggunaan: { $syntax }{ $line_break }terapkan pembaruan pencarian dalam antrean. { $force_flag } menyertakan percobaan ulang yang tertunda.{ $line_break }{ $budget_seconds_flag } menghentikan proses setelah N detik. pembaruan seluruh jurnal tidak dimulai jika tersisa kurang dari 300 detik dan tetap dalam antrean.

journal.cli.journal.indexer.help.main = Penggunaan: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $syntax_continuation_3 }{ $line_break }{ $syntax_continuation_4 }

journal.cli.journal.indexer.help.path = Penggunaan: { $syntax }

journal.cli.journal.indexer.help.status = Penggunaan: { $syntax }

journal.cli.journal.indexer.hidden.activity = tidak dapat menentukan apakah aktivitas ini tersembunyi: { $rel } tidak dapat dibaca: { $error }

journal.cli.journal.indexer.hidden.damaged = tidak dapat menentukan apakah aktivitas ini tersembunyi: { $path } memiliki baris yang bukan item

journal.cli.journal.indexer.hidden.days = tidak dapat menentukan hari data tubuh mana yang tersembunyi: { $path } tidak dapat dibaca

journal.cli.journal.indexer.hidden.trash = tidak dapat menentukan apa yang sedang dibuat ulang jurnal: { $error }

journal.cli.journal.indexer.hidden.week = tidak dapat menentukan apa yang tidak disertakan dari halaman minggu tersebut: { $path } tidak dapat dibaca

journal.cli.journal.indexer.hidden.weeks = tidak dapat menentukan apa yang tidak disertakan dari halaman mingguan: { $path } tidak dapat dibaca

journal.cli.journal.indexer.merge.commit = indeks sudah benar dan hanya belum digabung: tidak dapat meng-commit penggabungan { $fts }: { $error }

journal.cli.journal.indexer.merge.failed = indeks sudah benar dan hanya belum digabung: penggabungan { $fts } gagal: { $error }

journal.cli.journal.indexer.merge.start = indeks sudah benar dan hanya belum digabung: tidak dapat memulai transaksi penggabungan { $fts }: { $error }

journal.cli.journal.indexer.migration.child = migrasi agregat segmen mempertahankan { $rel_segment }: file turunan tidak terkini: { $rel }

journal.cli.journal.indexer.migration.discovery = migrasi agregat segmen mempertahankan { $rel_segment }: penemuan modul pemrosesan gagal: { $error }

journal.cli.journal.indexer.migration.files = file indeks tersisa setelah migrasi: { $paths }

journal.cli.journal.indexer.migration.mtime = migrasi agregat segmen mempertahankan { $rel_segment }: pembacaan mtime gagal untuk { $rel }: { $error }

journal.cli.journal.indexer.migration.retained = migrasi agregat segmen mempertahankan { $rel }: { $error }

journal.cli.journal.indexer.migration.unclassified = migrasi agregat segmen mempertahankan { $rel_segment }: Markdown modul pemrosesan belum diklasifikasikan { $rel }

journal.cli.journal.indexer.original.incomplete = file asli kenangan belum lengkap untuk { $rel }: { $state }

journal.cli.journal.indexer.original.retained = file asli kenangan tidak dapat diperiksa untuk { $rel }; indeks cache dipertahankan: { $state }

journal.cli.journal.indexer.original.state.absent = tidak ada

journal.cli.journal.indexer.original.state.corrupt = rusak

journal.cli.journal.indexer.original.state.deleted = dihapus

journal.cli.journal.indexer.original.state.ready = siap

journal.cli.journal.indexer.original.state.staged = disiapkan

journal.cli.journal.indexer.original.state.unavailable = tidak tersedia ({ $detail })

journal.cli.journal.indexer.original.state.unready = belum siap

journal.cli.journal.indexer.path.ready = pencarian jalur: siap

journal.cli.journal.indexer.path.unready = pencarian jalur: belum siap

journal.cli.journal.indexer.progress.absent = klasifikasi: tidak ada

journal.cli.journal.indexer.progress.complete = klasifikasi: selesai

journal.cli.journal.indexer.progress.incomplete = klasifikasi: belum lengkap

journal.cli.journal.indexer.progress.stalled = klasifikasi: macet di { $path }

journal.cli.journal.indexer.progress.unknown = klasifikasi: macet di jalur yang tidak diketahui

journal.cli.journal.indexer.query.absent = indeks jurnal tidak ada: { $path }

journal.cli.journal.indexer.query.column.agent = Agen

journal.cli.journal.indexer.query.column.day = Hari

journal.cli.journal.indexer.query.column.facet = Faset

journal.cli.journal.indexer.query.empty = indeks jurnal kosong: { $path }

journal.cli.journal.indexer.query.error = { $command }: { $detail }

journal.cli.journal.indexer.query.input = pembacaan stdin gagal: { $error }

journal.cli.journal.indexer.query.locked = indeks jurnal terkunci ({ $path }): { $detail }

journal.cli.journal.indexer.query.more = ... +{ $remaining } lainnya

journal.cli.journal.indexer.query.none = Tidak ada hasil yang ditemukan

journal.cli.journal.indexer.query.output = penulisan stdout gagal: { $error }

journal.cli.journal.indexer.query.owner = kueri koneksi memerlukan pemilik

journal.cli.journal.indexer.query.prompt = cari>

journal.cli.journal.indexer.query.showing = { $total ->
   *[other] Menampilkan { $first }-{ $last } dari { $total } hasil
    }

journal.cli.journal.indexer.query.total = { $total ->
   *[other] Total: { $total } potongan
    }

journal.cli.journal.indexer.query.unreadable = indeks jurnal tidak dapat dibaca ({ $path }): { $detail }

journal.cli.journal.indexer.receipt.absent = pemindaian terakhir: tidak tercatat

journal.cli.journal.indexer.receipt.full.finished = pemindaian terakhir: penuh pada { $time }, { $indexed } diindeks, { $removed } dikeluarkan, { $failed } gagal

journal.cli.journal.indexer.receipt.full.stopped = pemindaian terakhir: penuh pada { $time } berhenti: { $error }

journal.cli.journal.indexer.receipt.light.finished = pemindaian terakhir: ringan pada { $time }, { $indexed } diindeks, { $removed } dikeluarkan, { $failed } gagal

journal.cli.journal.indexer.receipt.light.stopped = pemindaian terakhir: ringan pada { $time } berhenti: { $error }

journal.cli.journal.indexer.rel.absolute = { $rel } harus { $rel }atif terhadap jurnal

journal.cli.journal.indexer.rel.backslash = { $rel } harus menggunakan pemisah { $posix }

journal.cli.journal.indexer.rel.empty = { $rel } tidak boleh kosong

journal.cli.journal.indexer.rel.invalidcomponent = { $rel } tidak boleh berisi komponen kosong, { $current_component }, atau { $parent_component }

journal.cli.journal.indexer.rel.trash = { $rel } tidak boleh menunjuk ke tong sampah

journal.cli.journal.indexer.scan.calendar.invites = undangan kalender belum dikaitkan: { $error }

journal.cli.journal.indexer.scan.connections = Tidak ada keterkaitan baru yang ditambahkan dalam pemindaian ulang ini. Jalankan { $rebuild_command } untuk memperbarui yang masih menunggu sekarang.

journal.cli.journal.indexer.scan.connections.failed = keterkaitan tidak dicocokkan dengan perubahan entitas: { $error }

journal.cli.journal.indexer.scan.deferred = pemindaian pencarian penuh sedang memproses perubahan ini, jadi pemeriksaan ini membiarkannya ditangani di sana. jalankan { $status_command } untuk detail.

journal.cli.journal.indexer.scan.edge.skip = Melewati ekstraksi sisi untuk { $rel }: { $error }

journal.cli.journal.indexer.scan.failed = { $indexed ->
   *[other] { $indexed } file diindeks, { $removed } dikeluarkan, { $skipped } dilewati, { $failed } gagal
    }

journal.cli.journal.indexer.scan.failure = { $failed ->
   *[other] { $command }: { $failed } pembaruan tidak dapat diindeks; lihat peringatan di atas
    }

journal.cli.journal.indexer.scan.invalid.segment = Melewati ekstraksi sisi untuk { $rel }: kunci segmen { $segment } tidak valid

journal.cli.journal.indexer.scan.mtime = pembacaan mtime gagal untuk { $rel }: { $error }

journal.cli.journal.indexer.scan.retained = { $count ->
   *[other] pemindaian ringan mempertahankan { $count } baris usang untuk hari { $day }: penemuan tidak menghasilkan file untuk hari itu; jalankan ulang dengan { $full_flag } untuk mengeluarkannya
    }

journal.cli.journal.indexer.scan.summary = { $indexed ->
   *[other] { $indexed } file diindeks, { $removed } dikeluarkan, { $skipped } dilewati
    }

journal.cli.journal.indexer.speaker.duplicate = transkrip sisi pembicara: duplikat { $field } { $sentence } untuk { $composite_id }

journal.cli.journal.indexer.speaker.missing = transkrip sisi pembicara tidak ada untuk { $composite_id }

journal.cli.journal.indexer.speaker.unresolved = transkrip sisi pembicara belum terselesaikan untuk { $composite_id }

journal.cli.journal.indexer.status.check = pemeriksaan pencarian terakhir: pada { $time }, { $indexed } diindeks, { $removed } dikeluarkan

journal.cli.journal.indexer.status.check.absent = pemeriksaan pencarian terakhir: tidak tercatat

journal.cli.journal.indexer.status.check.overdue = pemeriksaan pencarian terakhir: terlambat, sudah berjalan sejak saat itu tanpa selesai

journal.cli.journal.indexer.status.failure = kegagalan: { $reason }

journal.cli.journal.indexer.status.health = status: { $state } ({ $description })

journal.cli.journal.indexer.status.queued = dalam antrean: { $queued }

journal.cli.journal.indexer.status.removals = penghapusan yang masih menunggu: { $removals }

journal.cli.journal.indexer.status.wait.days = antrean terlama: menunggu { $days } hari { $hours } j

journal.cli.journal.indexer.status.wait.hours = antrean terlama: menunggu { $hours } j { $minutes } mnt

journal.cli.journal.indexer.status.wait.minutes = antrean terlama: menunggu { $minutes } mnt

journal.cli.journal.indexer.status.wait.seconds = antrean terlama: menunggu { $seconds } dtk

journal.cli.journal.indexer.store.admission = admisi proses penulis indeks gagal untuk { $operation }: { $cause }

journal.cli.journal.indexer.store.busy = proses penulis indeks sibuk untuk { $operation }: { $cause }

journal.cli.journal.indexer.store.encoding = jalur bukan { $encoding } yang valid: { $path }

journal.cli.journal.indexer.store.generation = indeks pencarian ditulis oleh versi { $brand } yang lebih baru (generasi indeks { $found }; versi ini membaca hingga { $known }), jadi versi ini membiarkannya tidak berubah

journal.cli.journal.indexer.store.lookup.cause = { $lookup_command }: { $cause }

journal.cli.journal.indexer.store.missing = file tidak ditemukan: { $path }

journal.cli.journal.indexer.store.original = file asli kenangan tidak dapat diperiksa di { $path }; indeks cache dipertahankan; coba lagi saat sumber dapat dibaca: { $detail }

journal.cli.journal.indexer.store.outside = file berada di luar direktori jurnal: { $path }

journal.cli.journal.indexer.stream.json = { $syntax } penanda aliran gagal untuk { $path }: { $error }

journal.cli.journal.indexer.stream.path = jalur penanda aliran gagal untuk { $rel_segment }: { $error }

journal.cli.journal.indexer.stream.read = pembacaan penanda aliran gagal untuk { $path }: { $error }

journal.cli.journal.indexer.warning = peringatan: { $warning }

journal.cli.journal.init.already.done = jurnal Anda sudah disiapkan. jalankan { $cmd } untuk memeriksanya.

journal.cli.journal.init.cancelled = penyiapan dibatalkan.

journal.cli.journal.init.error.request = permintaan penyiapan gagal: { $message }

journal.cli.journal.init.error.utf8 = argumen untuk { $cmd } harus berupa UTF-8 yang valid.

journal.cli.journal.init.finalized = penyiapan selesai.

journal.cli.journal.init.help = usage: { $cmd_flow }{ $line_break }       { $cmd_sub }{ $line_break }{ $line_break }siapkan jurnal baru dari terminal tanpa membuka browser.{ $line_break }{ $line_break }subperintah:{ $line_break }  { $sub_status }    tampilkan progres penyiapan dan tanda saat ini{ $line_break }  { $sub_mark }      tampilkan atau buat ulang usulan tanda{ $line_break }  { $sub_lock }      kunci tanda yang diusulkan secara permanen{ $line_break }  { $sub_thinking }  simpan pilihan pemikiran ({ $choices }){ $line_break }  { $sub_finalize }  selesaikan penyiapan ({ $flag_tz } opsional){ $line_break }{ $line_break }pilihan pemikiran:{ $line_break }  { $tok_local }         jalankan model di komputer ini{ $line_break }  { $tok_byo }           gunakan model Anda sendiri{ $line_break }  { $tok_conf }  gunakan pemrosesan rahasia{ $line_break }  { $tok_later }         pilih nanti{ $line_break }{ $line_break }opsi:{ $line_break }  { $flag_accept }      kunci usulan tanda saat ini atau yang baru dibuat{ $line_break }  { $flag_prop }  kunci ID usulan tertentu{ $line_break }  { $flag_think }     pilih pemikiran ({ $choices }){ $line_break }  { $flag_tz }     atur nama zona waktu IANA{ $line_break }  { $flag_json }             cetak output yang dapat dibaca mesin

journal.cli.journal.init.help.v2 = usage: { $cmd_flow }{ $line_break }       { $cmd_sub }{ $line_break }{ $line_break }siapkan jurnal baru dari terminal tanpa membuka browser.{ $line_break }{ $line_break }subperintah:{ $line_break }  { $sub_status }    tampilkan progres penyiapan, nama, dan tanda saat ini{ $line_break }  { $sub_name }      simpan nama yang digunakan jurnal untuk Anda{ $line_break }  { $sub_mark }      tampilkan atau buat ulang usulan tanda{ $line_break }  { $sub_lock }      kunci tanda yang diusulkan secara permanen{ $line_break }  { $sub_thinking }  simpan pilihan pemikiran ({ $choices }){ $line_break }  { $sub_finalize }  selesaikan penyiapan ({ $flag_name }, { $flag_tz } opsional){ $line_break }{ $line_break }pilihan pemikiran:{ $line_break }  { $tok_local }         jalankan model di komputer ini{ $line_break }  { $tok_byo }           gunakan model Anda sendiri{ $line_break }  { $tok_conf }  gunakan pemrosesan rahasia{ $line_break }  { $tok_later }         pilih nanti{ $line_break }{ $line_break }opsi:{ $line_break }  { $flag_name }          atur nama yang digunakan jurnal untuk Anda{ $line_break }  { $flag_accept }      kunci usulan tanda saat ini atau yang baru dibuat{ $line_break }  { $flag_prop }  kunci ID usulan tertentu{ $line_break }  { $flag_think }     pilih pemikiran ({ $choices }){ $line_break }  { $flag_tz }     atur nama zona waktu IANA{ $line_break }  { $flag_json }             cetak output yang dapat dibaca mesin

journal.cli.journal.init.mark.already.locked = tanda jurnal Anda sudah dikunci dan tidak dapat dibuat ulang.

journal.cli.journal.init.mark.conflict = usulan tanda itu tidak lagi berlaku. jalankan { $cmd } untuk melihat ID usulan saat ini.

journal.cli.journal.init.mark.locked = Tanda terkunci: { $mark }

journal.cli.journal.init.mark.locked.mismatch = tanda jurnal Anda sudah dikunci ke ID berbeda ({ $current }).

journal.cli.journal.init.name.error.invalid = masukkan nama Anda sebagai teks biasa.

journal.cli.journal.init.name.error.path = masukkan nama, bukan jalur file.

journal.cli.journal.init.name.error.placeholder = masukkan nama yang biasa Anda gunakan, bukan label umum. jurnal Anda menggunakannya untuk membedakan Anda dari orang lain.

journal.cli.journal.init.name.error.required = masukkan nama yang ingin dipakai jurnal Anda.

journal.cli.journal.init.name.saved = nama disimpan: { $name }

journal.cli.journal.init.noninteractive.mark = tanda jurnal Anda belum dikunci. berikan { $flag_a } atau { $flag_b }, atau jalankan { $cmd } lebih dulu.

journal.cli.journal.init.noninteractive.name = belum ada nama yang dikonfirmasi. berikan { $flag } atau jalankan { $cmd } lebih dulu.

journal.cli.journal.init.noninteractive.thinking = belum ada opsi pemikiran yang disimpan. berikan { $flag }.

journal.cli.journal.init.partial.mark.locked = catatan: tanda jurnal Anda sudah dikunci secara permanen ({ $mark }).

journal.cli.journal.init.prompt.mark = kunci tanda ini, buat ulang tanda baru, atau keluar? { $keys }:

journal.cli.journal.init.prompt.mark.invalid = masukkan { $lock } untuk mengunci, { $regen } untuk membuat ulang, atau { $quit } untuk keluar.

journal.cli.journal.init.prompt.name.default = nama Anda [{ $default }] (tekan Enter untuk tetap menggunakannya):

journal.cli.journal.init.prompt.name.required = nama Anda (nama depan, atau nama panggilan Anda):

journal.cli.journal.init.prompt.thinking = pilih pemikiran ({ $tok_local }, { $tok_byo }, { $tok_conf }, { $tok_later }):

journal.cli.journal.init.prompt.timezone = zona waktu (nama IANA, tekan Enter untuk mempertahankan yang sekarang):

journal.cli.journal.init.recovery.paused = jurnal Anda dijeda dalam pemulihan. jalankan { $cmd } untuk memeriksanya.

journal.cli.journal.init.status.done = Penyiapan: selesai

journal.cli.journal.init.status.mark.locked = Tanda (terkunci): { $mark }

journal.cli.journal.init.status.mark.proposed = Tanda (diusulkan): { $mark }

journal.cli.journal.init.status.mark.unavailable = Tanda: tidak tersedia saat ini

journal.cli.journal.init.status.mark.uncommitted = Tanda: belum disiapkan

journal.cli.journal.init.status.name.confirmed = Nama: { $name }

journal.cli.journal.init.status.name.suggested = Nama: belum dikonfirmasi (disarankan: { $name })

journal.cli.journal.init.status.name.unset = Nama: belum diatur

journal.cli.journal.init.status.pending = Penyiapan: belum selesai

journal.cli.journal.init.status.proposal = ID usulan: { $id }

journal.cli.journal.init.status.recovery = Penyiapan: dijeda dalam pemulihan ({ $state })

journal.cli.journal.init.status.thinking.saved = Pemikiran: { $choice }

journal.cli.journal.init.status.thinking.unset = Pemikiran: belum dipilih

journal.cli.journal.init.thinking.download.failed = pilihan pemikiran { $local } disimpan, tetapi pengunduhan model tidak dimulai: { $detail }

journal.cli.journal.init.thinking.label.byo = model Anda sendiri

journal.cli.journal.init.thinking.label.confidential = pemrosesan rahasia

journal.cli.journal.init.thinking.local.unavailable = pemikiran lokal tidak tersedia di komputer ini. pilih salah satu: { $tok_byo } (model Anda sendiri), { $tok_conf } (pemrosesan rahasia), atau { $tok_later }.

journal.cli.journal.init.thinking.saved = pilihan pemikiran disimpan: { $choice }

journal.cli.journal.init.usage.flags.conflict = pilih salah satu dari { $flag_a } atau { $flag_b }, bukan keduanya.

journal.cli.journal.init.usage.invalid.thinking = opsi pemikiran '{ $choice }' tidak dikenal. opsi yang valid: { $tok_local }, { $tok_byo } (model Anda sendiri), { $tok_conf } (pemrosesan rahasia), atau { $tok_later }.

journal.cli.journal.init.usage.missing.name = berikan nama setelah { $cmd } (contoh: { $example }).

journal.cli.journal.init.usage.missing.proposal = berikan ID usulan dari { $cmd }.

journal.cli.journal.init.usage.missing.thinking = pilih opsi pemikiran: { $tok_local }, { $tok_byo } (model Anda sendiri), { $tok_conf } (pemrosesan rahasia), atau { $tok_later }.

journal.cli.journal.init.usage.missing.value = nilai tidak ada untuk { $flag }.

journal.cli.journal.init.usage.unknown = opsi atau argumen tidak dikenal untuk { $cmd }: { $arg }

journal.cli.journal.local.directory = bukan direktori asli: { $path }

journal.cli.journal.local.failure = { $invocation } { $token }: { $message }

journal.cli.journal.local.resolution.config = resolusi jurnal gagal: pendekodean konfigurasi gagal

journal.cli.journal.local.resolution.home = resolusi jurnal gagal: home tidak tersedia

journal.cli.journal.local.unknown = operasi lokal tidak dikenal

journal.cli.journal.lock.argument = argumen tidak terduga

journal.cli.journal.lock.failed = tidak dapat menghapus PIN dasbor. coba lagi.

journal.cli.journal.lock.help = Penggunaan: { $syntax }{ $line_break }{ $line_break }Hapus PIN dasbor untuk jurnal ini.

journal.cli.journal.lock.off = PIN dasbor nonaktif.

journal.cli.journal.notify.error.facet = { $invocation }: kesalahan: { $option } tidak lagi didukung. Letakkan pilihan faset di { $action_flag }; contohnya, { $action_flag } { $example }.

journal.cli.journal.notify.error.integer = { $invocation }: kesalahan: argumen { $auto_dismiss_flag }: nilai int tidak valid: '{ $value }'

journal.cli.journal.notify.error.message = { $invocation }: kesalahan: argumen berikut wajib diisi: { $positional }

journal.cli.journal.notify.error.unknown = { $invocation }: kesalahan: argumen tidak dikenali: { $token }

journal.cli.journal.notify.error.value = { $invocation }: kesalahan: argumen { $option }: diharapkan satu argumen

journal.cli.journal.notify.failed = Gagal mengirim notifikasi (apakah { $channel } berjalan?)

journal.cli.journal.notify.help = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }                  { $message_options }{ $line_break }{ $line_break }Kirim notifikasi melalui { $channel }{ $line_break }{ $line_break }argumen posisi:{ $line_break }{ $positional }teks pesan notifikasi{ $line_break }{ $line_break }opsi:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_12 }tampilkan pesan bantuan ini dan keluar{ $line_break }{ $indent_2 }{ $title_option }{ $gap_9 }judul notifikasi{ $line_break }{ $indent_2 }{ $icon_option }{ $gap_11 }nama ikon { $icon_set } (default: { $mailbox }){ $line_break }{ $indent_2 }{ $event_option }{ $gap_9 }nama peristiwa (default: { $default_show }{ $line_break }{ $indent_2 }{ $action_option }{ $gap_7 }jalur URL yang dibuka saat diklik{ $line_break }{ $indent_2 }{ $app_option }{ $gap_13 }nama aplikasi sumber{ $line_break }{ $indent_2 }{ $badge_option }{ $gap_9 }teks atau angka lencana{ $line_break }{ $syntax_continuation_18 }{ $line_break }                        tutup otomatis setelah N milidetik{ $line_break }{ $indent_2 }{ $no_dismiss_option }{ $gap_10 }buat notifikasi tidak dapat ditutup{ $line_break }{ $indent_2 }{ $verbose_option }{ $gap_9 }Aktifkan output mendetail{ $line_break }{ $indent_2 }{ $debug_option }{ $gap_11 }Aktifkan pencatatan debug

journal.cli.journal.notify.sent = Notifikasi terkirim

journal.cli.journal.notify.utf8 = notifikasi jurnal native gagal: argumen pemilik bukan UTF-8 yang valid

journal.cli.journal.process.admission = admisi proses jurnal gagal: { $detail }

journal.cli.journal.process.body = peluncuran proses jurnal native gagal: tidak ada isi native untuk { $token }

journal.cli.journal.process.launch = peluncuran proses jurnal native gagal: { $error }

journal.cli.journal.recovery.error.creds.field = kolom '{ $field }' di file kredensial penyimpanan tidak ada atau tidak valid.

journal.cli.journal.recovery.error.creds.json = file kredensial penyimpanan tidak dapat dibaca sebagai objek { $json }.

journal.cli.journal.recovery.error.creds.read = file kredensial penyimpanan tidak dapat dibaca ({ $reason }).

journal.cli.journal.recovery.error.key.cancelled = pengisian kunci pemulihan dibatalkan.

journal.cli.journal.recovery.error.key.empty = kunci pemulihan tidak boleh kosong.

journal.cli.journal.recovery.error.key.large = input kunci pemulihan terlalu besar.

journal.cli.journal.recovery.error.key.read = kunci pemulihan tidak dapat dibaca ({ $reason }).

journal.cli.journal.recovery.error.key.tty = tidak ada terminal interaktif yang tersedia untuk menanyakan kunci pemulihan secara tersembunyi. berikan { $flag_a } atau { $flag_b }.

journal.cli.journal.recovery.error.request = permintaan pemulihan gagal: { $message }

journal.cli.journal.recovery.error.utf8 = argumen untuk { $cmd } harus berupa UTF-8 yang valid.

journal.cli.journal.recovery.help = usage: { $cmd }{ $line_break }{ $line_break }periksa, coba lagi, atau hentikan pemulihan jurnal yang dijeda di komputer ini tanpa perangkat yang dipasangkan.{ $line_break }{ $line_break }subperintah:{ $line_break }  { $sub_status }  tampilkan apakah jurnal Anda dijeda dalam pemulihan{ $line_break }  { $sub_retry }   coba lagi pemulihan yang menunggu{ $line_break }  { $sub_stop }    hentikan pemulihan yang sedang berlangsung{ $line_break }{ $line_break }opsi percobaan ulang:{ $line_break }  { $flag_file }     baca kunci pemulihan dari file{ $line_break }  { $flag_stdin }           baca kunci pemulihan dari input standar{ $line_break }  { $flag_snap }              verifikasi ID snapshot yang diharapkan{ $line_break }  { $flag_sub }          verifikasi subtree yang diharapkan{ $line_break }  { $flag_byo }  baca kredensial penyimpanan Anda sendiri dari file{ $line_break }  { $flag_broker }       konfirmasi URL portal layanan untuk menyegarkan kredensial cadangan yang disimpan{ $line_break }  { $flag_json }                         cetak output yang dapat dibaca mesin

journal.cli.journal.recovery.not.paused = jurnal Anda tidak sedang dijeda dalam pemulihan.

journal.cli.journal.recovery.retry.accepted = pemulihan selesai.

journal.cli.journal.recovery.retry.prompt = kunci pemulihan:

journal.cli.journal.recovery.retry.storage.needed = pemulihan ini menyalin dari penyimpanan Anda sendiri, dan jurnal Anda tidak memiliki kredensial penyimpanan tersebut. buka jurnal Anda di browser dan masukkan di sana. atau tulis detail penyimpanan yang Anda pakai saat memulai ke dalam file JSON, dengan `repository`, `backend`, dan `credentials`, lalu jalankan lagi dengan `--byo-credentials-file` dan jalur file tersebut.

journal.cli.journal.recovery.status.active.no = Sedang berlangsung: tidak

journal.cli.journal.recovery.status.active.unknown = Sedang berlangsung: tidak diketahui

journal.cli.journal.recovery.status.active.yes = Sedang berlangsung: ya

journal.cli.journal.recovery.status.snapshot = Snapshot: { $snapshot }

journal.cli.journal.recovery.status.source.byo = Sumber: penyimpanan Anda sendiri ({ $backend }, { $repository })

journal.cli.journal.recovery.status.source.hosted = Sumber: cadangan terenkripsi (dioperasikan oleh { $company })

journal.cli.journal.recovery.status.state = Pemulihan: { $state }

journal.cli.journal.recovery.status.subtree = Subtree: { $subtree }

journal.cli.journal.recovery.stop.done = pemulihan dihentikan.

journal.cli.journal.recovery.usage.key.argv = berikan kunci pemulihan dengan { $flag_a }, { $flag_b }, atau pertanyaan tersembunyi, bukan di baris perintah.

journal.cli.journal.recovery.usage.key.conflict = pilih salah satu dari { $flag_a } atau { $flag_b }, bukan keduanya.

journal.cli.journal.recovery.usage.missing.value = nilai tidak ada untuk { $flag }.

journal.cli.journal.recovery.usage.unknown = opsi atau argumen tidak dikenal untuk { $cmd }: { $arg }

journal.cli.journal.resolution.config = resolusi jurnal native gagal: pendekodean konfigurasi gagal

journal.cli.journal.resolution.home = resolusi jurnal native gagal: home tidak tersedia

journal.cli.journal.root.inspect = resolusi direktori root proyek jurnal native gagal: tidak dapat memeriksa file executable saat ini: { $error }

journal.cli.journal.root.package = resolusi direktori root proyek jurnal native gagal: tidak dapat menemukan checkout sumber atau paket { $product } yang terinstal dari { $path }

journal.cli.oauth.callback.failure = proses masuk tidak selesai. kembali ke jurnal Anda dan coba lagi

journal.cli.oauth.callback.success = sudah masuk. Anda dapat menutup tab ini dan kembali ke jurnal Anda

journal.cli.oauth.oura.callback.allowed = Anda sudah mengizinkannya di Oura. Anda dapat menutup tab ini; terminal akan memberi tahu saat terhubung.

journal.cli.oauth.oura.callback.declined = Oura tidak terhubung. Anda dapat menutup tab ini.

journal.cli.oauth.oura.callback.rejected = Otorisasi Oura ditolak.

journal.cli.path.create = tidak dapat membuat direktori jurnal ({ $source }): { $path }: { $error }

journal.cli.path.home = journal-path gagal: direktori home tidak dapat ditentukan

journal.cli.path.utf8 = journal-path gagal: konfigurasi bukan { $encoding } yang valid

journal.cli.social.failed = tidak dapat menyelesaikan: { $detail }

journal.cli.social.follow.done = mengikuti ruang yang dibagikan { $sharer } kepada Anda.

journal.cli.social.receive.added = { $activity_quantity ->
   *[other] { $sharer } membagikan { $activities } aktivitas baru kepada Anda.
}

journal.cli.social.receive.failed = tidak dapat membaca ruang yang dibagikan { $sharer } kepada Anda: { $detail }

journal.cli.social.receive.none = tidak ada yang baru dari { $sharer }.

journal.cli.social.receive.nothing = Anda belum mengikuti ruang apa pun.

journal.cli.social.receive.removed = { $activity_quantity ->
   *[other] { $sharer } berhenti membagikan { $activities } aktivitas, sehingga aktivitas tersebut tidak lagi ada di jurnal Anda.
}

journal.cli.social.receive.updated = { $activity_quantity ->
   *[other] { $sharer } memperbarui { $activities } aktivitas yang dibagikan kepada Anda.
}

journal.cli.social.resolve.done = { $account } adalah { $did }, di-host di { $host }.

journal.cli.social.share.done = "{ $title }" sudah dibagikan. kirim alamat ruang ini kepada para penerimanya, agar jurnal mereka dapat mengikutinya:{ $line_break }{ $space }

journal.cli.social.signed.out = Anda belum masuk. mulai dengan { $sign_in }

journal.cli.social.signin.declined = proses masuk ditolak, jadi tidak ada yang berubah.

journal.cli.social.signin.done = masuk sebagai { $account }.

journal.cli.social.signin.expired = proses masuk tidak selesai tepat waktu. jalankan lagi untuk memulai ulang.

journal.cli.social.signin.open = untuk masuk, buka alamat ini di browser Anda:{ $line_break }{ $address }

journal.cli.social.status.account = masuk sebagai { $account } di { $host }.

journal.cli.social.status.memories = { $memory_quantity ->
   *[other] menyimpan { $memories } aktivitas yang dibagikan kepada Anda.
}

journal.cli.social.status.shares = { $share_quantity ->
   *[other] membagikan { $shares } aktivitas.
}

journal.cli.social.status.spaces = { $space_quantity ->
   *[other] mengikuti { $spaces } ruang.
}

journal.cli.social.sync.current = setiap aktivitas bersama sudah terkini.

journal.cli.social.sync.removed = { $activity_quantity ->
   *[other] { $activities } aktivitas bersama yang tidak lagi ada di jurnal Anda sudah dikeluarkan.
}

journal.cli.social.sync.updated = { $activity_quantity ->
   *[other] { $activities } aktivitas bersama diperbarui.
}

journal.cli.social.unshare.done = aktivitas itu tidak lagi dibagikan, dan sudah tidak ada di semua ruang tempat Anda membagikannya.

journal.cli.social.unshare.unknown = aktivitas itu tidak dibagikan.

journal.cli.social.usage = usage: { $syntax }{ $line_break }{ $line_break }bagikan aktivitas dari jurnal Anda kepada orang yang Anda pilih melalui ruang di akun Atmosphere Anda sendiri, dan ikuti ruang yang dibagikan orang lain kepada Anda. jurnal Anda memisahkan apa yang mereka bagikan dari kenangan Anda sendiri.

journal.cli.stats.arguments = usage: { $syntax }{ $line_break }{ $command }: kesalahan: argumen tidak dikenali: { $argument }

journal.cli.stats.cause.facet = kesalahan penyimpanan faset: { $detail }

journal.cli.stats.cause.invalid.day = tanggal { $day } tidak valid; diharapkan tanggal kalender { $date_format }

journal.cli.stats.cause.io = tidak dapat mengakses { $path }: { $detail }

journal.cli.stats.cause.path = kesalahan jalur jurnal: { $detail }

journal.cli.stats.cause.read = kesalahan pembacaan jurnal: { $detail }

journal.cli.stats.cause.schema = validasi statistik gagal: { $schema } bernilai { $actual }, diharapkan { $expected }

journal.cli.stats.cause.timestamp = validasi statistik gagal: { $timestamp } tidak boleh kosong

journal.cli.stats.cause.validation = validasi statistik gagal: { $detail }

journal.cli.stats.cause.write = kesalahan penulisan atomik jurnal: { $detail }

journal.cli.stats.configuration = Kesalahan saat memuat konfigurasi harian jurnal: { $error }

journal.cli.stats.day.cache = Penyimpanan cache hari gagal untuk { $day }: { $error }

journal.cli.stats.enumerate = Kesalahan saat menyusun daftar hari jurnal: { $error }

journal.cli.stats.help = usage: { $syntax }{ $line_break }{ $line_break }Pindai jurnal { $brand } dan buat statistik{ $line_break }{ $line_break }opsi:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_5 }tampilkan pesan bantuan ini dan keluar{ $line_break }{ $indent_2 }{ $no_cache_option }{ $gap_5 }Nonaktifkan cache per hari (paksa pemindaian ulang semua hari){ $line_break }{ $indent_2 }{ $verbose_option }{ $gap_2 }Aktifkan output mendetail{ $line_break }{ $indent_2 }{ $debug_option }{ $gap_4 }Aktifkan pencatatan debug

journal.cli.stats.overrides = validasi statistik gagal: gagal membaca pengaturan khusus modul pemrosesan dari { $path }

journal.cli.stats.publication.durable = dipublikasikan; ketahanan tidak pasti: { $source }

journal.cli.stats.publication.observed = dipublikasikan; observasi tidak pasti: { $source }

journal.cli.stats.roots = journal-stats gagal: { $error }

journal.cli.stats.saved = Statistik disimpan ke { $path }

journal.cli.stats.tokens.directory = Pembacaan direktori token gagal: { $path }

journal.cli.stats.tokens.json = { $json_format } token tidak valid di { $path }: { $error }

journal.cli.stats.tokens.load = Pemuatan cache token gagal untuk { $path }: { $error }

journal.cli.stats.tokens.read = Pembacaan token gagal untuk { $path }: { $error }

journal.cli.stats.tokens.save = Penyimpanan cache token gagal untuk { $path }: { $error }

journal.cli.stats.validate = Kesalahan saat memvalidasi { $filename }: { $error }

journal.cli.stats.write = Kesalahan saat menulis { $filename }: { $error }

journal.cli.stats.written = { $days ->
   *[other] Statistik untuk { $days } hari ditulis ke { $path }
}

journal.cli.transcribe.audio.directory = File audio harus berada di direktori segmen ({ $pattern }), tetapi direktori induknya adalah: { $parent }

journal.cli.transcribe.audio.format = Format audio tidak didukung: { $extension }. Format yang didukung: { $formats }

journal.cli.transcribe.audio.missing = File audio tidak ditemukan.{ $line_break }  Jalur absolut yang dicoba:        { $absolute }{ $line_break }  Jalur relatif jurnal yang dicoba: { $relative }

journal.cli.transcribe.backend.choice = argumen { $backend_flag }: pilihan tidak valid: '{ $backend }' (pilih dari { $choices })

journal.cli.transcribe.backend.duplicate = argumen { $backend_flag }: hanya boleh ditentukan satu kali

journal.cli.transcribe.batch.day = { $count ->
   *[other] { $verb }: { $count } hari tidak dapat dibaca
    }

journal.cli.transcribe.batch.day.record = { $verb }: { $count } hari tidak dapat dibaca

journal.cli.transcribe.batch.failed = transkripsi: { $failed } gagal

journal.cli.transcribe.claim.input.cancelled = verifikasi input pemrosesan dibatalkan

journal.cli.transcribe.claim.input.changed.commit = input pemrosesan berubah sebelum publikasi

journal.cli.transcribe.claim.input.changed.open = input pemrosesan berubah saat dibuka

journal.cli.transcribe.claim.input.changed.read = input pemrosesan berubah saat dibaca

journal.cli.transcribe.claim.input.no.attempt = input tidak memiliki upaya output

journal.cli.transcribe.claim.input.not.file = input pemrosesan bukan file biasa

journal.cli.transcribe.claim.lock.entry.wrong.kind = { $kind ->
    [directory] entri kunci persisten harus berupa file biasa, tetapi yang ada adalah direktori: { $path }
    [symlink] entri kunci persisten harus berupa file biasa, tetapi yang ada adalah tautan simbolis: { $path }
    [fifo] entri kunci persisten harus berupa file biasa, tetapi yang ada adalah named pipe: { $path }
    [socket] entri kunci persisten harus berupa file biasa, tetapi yang ada adalah socket: { $path }
    [reparse_point] entri kunci persisten harus berupa file biasa, tetapi yang ada adalah reparse point: { $path }
   *[other] entri kunci persisten bukan file biasa: { $path }
}

journal.cli.transcribe.claim.lock.invalid = entri kunci persisten { $name } tidak valid

journal.cli.transcribe.claim.lock.missing = direktori induk kunci persisten tidak ada: { $path }

journal.cli.transcribe.claim.lock.mode = entri kunci persisten memiliki mode { $mode }, diharapkan 600: { $path }

journal.cli.transcribe.claim.lock.namespace = entri kunci persisten berubah saat pengambilan kunci: { $path }

journal.cli.transcribe.claim.lock.parent.changed = direktori induk kunci persisten berubah saat pengambilan kunci: { $path }

journal.cli.transcribe.claim.lock.parent.wrong.kind = { $kind ->
    [regular_file] direktori induk kunci persisten harus berupa direktori, tetapi yang ada adalah file biasa: { $path }
    [symlink] direktori induk kunci persisten harus berupa direktori, tetapi yang ada adalah tautan simbolis: { $path }
    [fifo] direktori induk kunci persisten harus berupa direktori, tetapi yang ada adalah named pipe: { $path }
    [socket] direktori induk kunci persisten harus berupa direktori, tetapi yang ada adalah socket: { $path }
    [reparse_point] direktori induk kunci persisten harus berupa direktori, tetapi yang ada adalah reparse point: { $path }
   *[other] direktori induk kunci persisten bukan direktori: { $path }
}

journal.cli.transcribe.claim.parent.missing = direktori induk tidak ada

journal.cli.transcribe.claim.root.absent = direktori root jurnal tidak ada

journal.cli.transcribe.claim.root.absolute = direktori root jurnal harus absolut

journal.cli.transcribe.claim.root.ancestor = direktori root jurnal kanonis memiliki direktori di atasnya yang bukan UTF-8

journal.cli.transcribe.claim.root.canonical.absolute = direktori root jurnal kanonis tidak absolut

journal.cli.transcribe.claim.root.changed = sumber jurnal berubah saat pengambilan kunci

journal.cli.transcribe.claim.root.component = direktori root jurnal kanonis tidak memiliki komponen akhir

journal.cli.transcribe.claim.root.directory = direktori root jurnal bukan direktori

journal.cli.transcribe.claim.root.invalid = direktori root jurnal { $path } tidak valid: { $detail }

journal.cli.transcribe.claim.root.io = { $operation }: { $reason }

journal.cli.transcribe.claim.root.unsupported = direktori root jurnal { $path } tidak didukung: { $detail }

journal.cli.transcribe.claim.segment.not.covered = segmen tidak tercakup oleh upaya output ini

journal.cli.transcribe.claim.target.name = nama target kunci tidak ada

journal.cli.transcribe.config.backend = { $key } tidak valid di konfigurasi jurnal; pilih salah satu dari: { $backends }

journal.cli.transcribe.error.asset.absent = tidak dapat menemukan aset model tidak kosong { $asset }; sudah mencari di { $paths }

journal.cli.transcribe.error.asset.digest = aset model { $asset } di { $path } memiliki { $code_sha256 } { $actual }, diharapkan { $expected }

journal.cli.transcribe.error.asset.executable = tidak dapat menentukan file executable saat ini: { $error }

journal.cli.transcribe.error.asset.override = { $code_solstone_transcribe_model_assets_dir }={ $directory } tidak menyediakan aset model tidak kosong { $asset }

journal.cli.transcribe.error.audio.budget = batas sampel hasil dekode { $limit } terlampaui untuk { $path }

journal.cli.transcribe.error.audio.corrupt = input audio { $path } rusak: { $detail }

journal.cli.transcribe.error.audio.empty = input audio kosong: { $path }

journal.cli.transcribe.error.audio.ffmpeg = kesalahan { $code_ffmpeg } untuk { $path }: { $detail }

journal.cli.transcribe.error.audio.flush = { $iterations ->
   *[other] { $flushed ->
       *[other] pengosongan resampler tidak konvergen untuk { $path } setelah { $iterations } iterasi ({ $flushed } sampel dikosongkan; { $remaining } masih tertunda)
    }
    }

journal.cli.transcribe.error.audio.io = kesalahan { $code_i_o } untuk { $path }: { $error }

journal.cli.transcribe.error.audio.sample.rate = laju sampel { $code_wav } tidak valid: { $rate }

journal.cli.transcribe.error.audio.samples = tidak ada sampel audio yang didekode dari { $path }

journal.cli.transcribe.error.audio.sidecar.create = tidak dapat membuat file pendamping { $code_f32le } { $path }: { $error }

journal.cli.transcribe.error.audio.sidecar.sync = tidak dapat menyinkronkan file pendamping { $code_f32le } { $path }: { $error }

journal.cli.transcribe.error.audio.sidecar.write = tidak dapat menulis file pendamping { $code_f32le } { $path }: { $error }

journal.cli.transcribe.error.audio.stream = tidak ada aliran audio di { $path }

journal.cli.transcribe.error.audio.wav.size = { $samples ->
   *[other] data WAV terlalu besar untuk kolom { $riff_u32 }: { $samples } sampel
    }

journal.cli.transcribe.error.backend.memory = tidak ada backend { $code_stt } yang layak (memori tersedia: { $available }, batas minimum lokal: { $floor })

journal.cli.transcribe.error.backend.platform = backend { $code_stt } tidak tersedia di platform host ini: { $backend }

journal.cli.transcribe.error.cancelled = transkripsi tertanam dibatalkan sebelum publikasi

journal.cli.transcribe.error.claim = tidak dapat memperoleh kepemilikan transkripsi untuk { $path }: { $detail }

journal.cli.transcribe.error.confidential.confidential.audio.handling.is.disabled = penanganan audio rahasia dinonaktifkan

journal.cli.transcribe.error.confidential.confidential.lane.blocks.stt.backend.backend.raw.audio = opsi pemrosesan rahasia memblokir backend { $code_stt } { $backend }; audio mentah harus tetap lokal

journal.cli.transcribe.error.confidential.failure = transkripsi rahasia { $reason }: { $detail }

journal.cli.transcribe.error.confidential.hosted.stt.returned.http.status = { $code_stt } yang di-host mengembalikan { $code_http } { $status }

journal.cli.transcribe.error.confidential.hosted.stt.returned.http.unauthorized = { $code_stt } yang di-host mengembalikan { $code_http } 401

journal.cli.transcribe.error.confidential.the.confidential.admission.probe.failed = uji koneksi admisi rahasia gagal

journal.cli.transcribe.error.confidential.the.confidential.attestation.channel.is.not.ready = saluran atestasi rahasia belum siap

journal.cli.transcribe.error.confidential.the.confidential.endpoint.has.no.credential = endpoint rahasia tidak memiliki kredensial

journal.cli.transcribe.error.confidential.the.confidential.lane.has.no.confidential.byo.endpoint = opsi pemrosesan rahasia tidak memiliki endpoint { $code_byo } rahasia

journal.cli.transcribe.error.confidential.the.confidential.lane.is.no.longer.active = opsi pemrosesan rahasia tidak lagi aktif

journal.cli.transcribe.error.confidential.word.a.word.entry.was.blank = entri kata kosong

journal.cli.transcribe.error.confidential.word.a.word.entry.was.missing.a.required.key = entri kata tidak memiliki kunci wajib

journal.cli.transcribe.error.confidential.word.a.word.entry.was.missing.end = entri kata tidak memiliki `end`

journal.cli.transcribe.error.confidential.word.a.word.entry.was.missing.start = entri kata tidak memiliki `start`

journal.cli.transcribe.error.confidential.word.a.word.entry.was.missing.word = entri kata tidak memiliki `word`

journal.cli.transcribe.error.confidential.word.a.word.entry.was.not.an.object = entri kata bukan objek

journal.cli.transcribe.error.confidential.word.contract = respons { $code_stt } yang di-host melanggar kontrak { $code_json } verbose: { $detail }

journal.cli.transcribe.error.confidential.word.response.had.no.words.array = respons tidak memiliki array words

journal.cli.transcribe.error.confidential.word.response.had.text.but.no.word.timings = respons memiliki teks tetapi tanpa waktu kata

journal.cli.transcribe.error.confidential.word.response.was.not.an.object = respons bukan objek

journal.cli.transcribe.error.confidential.word.response.was.not.json = respons bukan { $code_json }

journal.cli.transcribe.error.confidential.word.word.key.was.not.a.finite.number.found = kata `{ $key }` bukan angka berhingga (ditemukan { $found })

journal.cli.transcribe.error.coreml.failure = { $code_parakeet } { $code_coreml } { $reason }: { $detail }

journal.cli.transcribe.error.coreml.helper.json.was.not.an.object = { $code_json } helper bukan objek

journal.cli.transcribe.error.coreml.helper.response.has.invalid.key = respons helper memiliki { $key } yang tidak valid

journal.cli.transcribe.error.coreml.helper.response.missing.key = respons helper tidak memiliki { $key }

journal.cli.transcribe.error.coreml.helper.response.missing.token.timings = respons helper tidak memiliki { $code_token_timings }

journal.cli.transcribe.error.coreml.helper.returned.transcript.text.without.token.timings = helper mengembalikan teks transkrip tanpa waktu token

journal.cli.transcribe.error.coreml.helper.token.timings.collapsed.to.no.words = waktu token helper tidak menghasilkan satu kata pun

journal.cli.transcribe.error.coreml.helper.version.json.was.not.an.object = { $code_json } versi helper bukan objek

journal.cli.transcribe.error.coreml.helper.version.response.missing.field = respons versi helper tidak memiliki { $field }

journal.cli.transcribe.error.coreml.missing.stderr.pipe = pipe { $code_stderr } tidak ada

journal.cli.transcribe.error.coreml.missing.stdout.pipe = pipe { $code_stdout } tidak ada

journal.cli.transcribe.error.coreml.name.reader.panicked = pembaca { $name } mengalami panic

journal.cli.transcribe.error.coreml.parakeet.coreml.model.is.not.installed.yet.path = model { $code_parakeet } { $code_coreml } belum diinstal: { $path }

journal.cli.transcribe.error.coreml.parakeet.helper.exited.with.status = helper { $code_parakeet } keluar dengan status { $status }

journal.cli.transcribe.error.coreml.parakeet.helper.is.missing.path = helper { $code_parakeet } tidak ditemukan: { $path }

journal.cli.transcribe.error.coreml.parakeet.helper.is.not.a.file.path = helper { $code_parakeet } bukan file: { $path }

journal.cli.transcribe.error.coreml.parakeet.helper.is.not.executable.path = helper { $code_parakeet } tidak dapat dijalankan: { $path }

journal.cli.transcribe.error.coreml.parakeet.helper.timed.out = batas waktu helper { $code_parakeet } habis

journal.cli.transcribe.error.coreml.parakeet.helper.timed.out.after.seconds.s = batas waktu helper { $code_parakeet } habis setelah { $seconds } dtk

journal.cli.transcribe.error.coreml.publication.busy = kunci publikasi { $code_parakeet } { $code_coreml } sibuk

journal.cli.transcribe.error.coreml.token.timing.must.be.an.object = waktu token harus berupa objek

journal.cli.transcribe.error.cpp.device.must.be.one.of.auto.cpu = perangkat harus salah satu dari: { $code_auto_cpu }

journal.cli.transcribe.error.cpp.failure = { $code_parakeet_cpp } { $reason }: { $detail }

journal.cli.transcribe.error.cpp.parakeet.cpp.is.only.supported.on.linux.and = { $code_parakeet_cpp } hanya didukung di linux dan windows

journal.cli.transcribe.error.cpp.parakeet.server.is.not.ready.yet = helper { $code_parakeet } belum siap.

journal.cli.transcribe.error.cpp.response.has.text.but.no.word.timings = respons memiliki teks tetapi tanpa waktu kata

journal.cli.transcribe.error.cpp.word.timing.contains.invalid.numeric.value = waktu kata berisi nilai numerik tidak valid

journal.cli.transcribe.error.cpp.word.timing.text.was.blank = teks waktu kata kosong

journal.cli.transcribe.error.input.inspect = tidak dapat memeriksa input { $path }: { $detail }

journal.cli.transcribe.error.orphan = tidak dapat menghapus { $code_npz } tanpa entri { $path }: { $detail }

journal.cli.transcribe.error.payload.parent = tujuan transkrip tidak memiliki direktori induk

journal.cli.transcribe.error.process.admission = admisi peluncuran yang di-host gagal: { $reason }

journal.cli.transcribe.error.process.capability = kemampuan host tidak tersedia: { $needed }

journal.cli.transcribe.error.process.command = tidak dapat menjalankan perintah kosong

journal.cli.transcribe.error.process.confirm = konfirmasi setelah peluncuran gagal untuk pid { $pid }: { $error }

journal.cli.transcribe.error.process.explicit = otoritas ini tidak dinyatakan secara eksplisit tanpa kepemilikan

journal.cli.transcribe.error.process.identity = gagal mendapatkan identitas yang terikat pada saat proses dibuat, untuk pid { $pid } yang dijalankan

journal.cli.transcribe.error.process.log = gagal menyiapkan log operasional: { $error }

journal.cli.transcribe.error.process.output = output proses anak tidak tersedia

journal.cli.transcribe.error.process.spawn = gagal menjalankan proses anak: { $error }

journal.cli.transcribe.error.process.terminate = gagal menghentikan proses anak: { $error }

journal.cli.transcribe.error.process.unowned.reason = alasan { $code_explicitlyunowned } tidak boleh kosong

journal.cli.transcribe.error.speaker.analysis = analisis pembicara gagal: { $stage }/{ $reason }

journal.cli.transcribe.error.statement.field = ucapan transkrip lengkap tidak memiliki { $field } yang valid

journal.cli.transcribe.error.terminal.payload = tidak dapat menyiapkan muatan transkrip final: { $detail }

journal.cli.transcribe.error.terminal.payload.path = tidak dapat menyiapkan atau menghapus muatan transkrip final { $path }: { $detail }

journal.cli.transcribe.error.terminal.request = tidak dapat menyerialisasi permintaan proses penulis transkrip final: { $detail }

journal.cli.transcribe.error.transcript.payload = tidak dapat menyiapkan muatan transkrip: { $detail }

journal.cli.transcribe.error.transcript.payload.path = tidak dapat menyiapkan atau menghapus muatan transkrip { $path }: { $detail }

journal.cli.transcribe.error.transcript.request = tidak dapat menyerialisasi permintaan proses penulis transkrip: { $detail }

journal.cli.transcribe.error.vad.contract.exit = kesalahan kontrak helper { $code_vad } (kode keluar { $code }): { $detail }

journal.cli.transcribe.error.vad.contract.exit.stderr = kesalahan kontrak helper { $code_vad } (kode keluar { $code }): { $detail }: { $stderr }

journal.cli.transcribe.error.vad.contract.signal = kesalahan kontrak helper { $code_vad } (tanpa kode keluar): { $detail }

journal.cli.transcribe.error.vad.contract.signal.stderr = kesalahan kontrak helper { $code_vad } (tanpa kode keluar): { $detail }: { $stderr }

journal.cli.transcribe.error.vad.could.not.create.vad.input.directory.error = tidak dapat membuat direktori input { $code_vad }: { $error }

journal.cli.transcribe.error.vad.could.not.remove.vad.input.directory.error = tidak dapat menghapus direktori input { $code_vad }: { $error }

journal.cli.transcribe.error.vad.could.not.remove.vad.input.directory.input.remains.in = tidak dapat menghapus direktori input { $code_vad }: input masih digunakan

journal.cli.transcribe.error.vad.could.not.send.vad.request.error = tidak dapat mengirim permintaan { $code_vad }: { $error }

journal.cli.transcribe.error.vad.could.not.serialize.vad.request.error = tidak dapat menyerialisasi permintaan { $code_vad }: { $error }

journal.cli.transcribe.error.vad.error.empty = respons kesalahan { $code_vad } kosong

journal.cli.transcribe.error.vad.error.many = respons kesalahan { $code_vad } berisi lebih dari satu baris

journal.cli.transcribe.error.vad.error.utf8 = respons kesalahan { $code_vad } bukan { $code_utf_8 }: { $error }

journal.cli.transcribe.error.vad.helper = helper { $code_vad } { $reason } (kode keluar { $code }): { $detail }

journal.cli.transcribe.error.vad.launch.failed = tidak dapat memulai helper { $code_vad } { $path }: { $detail }

journal.cli.transcribe.error.vad.response.empty = respons { $code_vad } kosong

journal.cli.transcribe.error.vad.response.many = respons { $code_vad } berisi lebih dari satu baris

journal.cli.transcribe.error.vad.response.utf8 = respons { $code_vad } bukan { $code_utf_8 }: { $error }

journal.cli.transcribe.error.vad.vad.error.response.lacks.schema.reason.or.detail = respons kesalahan { $code_vad } tidak memiliki skema, alasan, atau detail

journal.cli.transcribe.error.vad.vad.error.response.must.be.an.object = respons kesalahan { $code_vad } harus berupa objek

journal.cli.transcribe.error.vad.vad.error.response.violates.its.schema = respons kesalahan { $code_vad } melanggar skemanya

journal.cli.transcribe.error.vad.vad.error.response.was.not.json.error = respons kesalahan { $code_vad } bukan { $code_json }: { $error }

journal.cli.transcribe.error.vad.vad.helper.stdin.was.unavailable = { $code_stdin } helper { $code_vad } tidak tersedia

journal.cli.transcribe.error.vad.vad.helper.terminated.without.an.exit.code = helper { $code_vad } berhenti tanpa kode keluar

journal.cli.transcribe.error.vad.vad.response.has.an.unknown.schema = respons { $code_vad } memiliki skema tidak dikenal

journal.cli.transcribe.error.vad.vad.response.has.no.boolean.has.speech = respons { $code_vad } tidak memiliki boolean { $code_has_speech }

journal.cli.transcribe.error.vad.vad.response.has.no.non.empty.field = respons { $code_vad } tidak memiliki { $field } yang tidak kosong

journal.cli.transcribe.error.vad.vad.response.has.no.non.negative.finite.field = respons { $code_vad } tidak memiliki { $field } berhingga non-negatif

journal.cli.transcribe.error.vad.vad.response.has.no.speech.array = respons { $code_vad } tidak memiliki array ucapan

journal.cli.transcribe.error.vad.vad.response.must.be.an.object = respons { $code_vad } harus berupa objek

journal.cli.transcribe.error.vad.vad.response.was.not.json.error = respons { $code_vad } bukan { $code_json }: { $error }

journal.cli.transcribe.error.vad.vad.speech.entry.ends.before.it.starts = entri ucapan { $code_vad } berakhir sebelum dimulai

journal.cli.transcribe.error.vad.vad.speech.entry.has.no.valid.field.sample.index = entri ucapan { $code_vad } tidak memiliki indeks sampel { $field } yang valid

journal.cli.transcribe.error.vad.vad.speech.entry.must.be.an.object = entri ucapan { $code_vad } harus berupa objek

journal.cli.transcribe.error.vad.wait.failed = tidak dapat menunggu helper { $code_vad }: { $detail }

journal.cli.transcribe.error.vad.write = tidak dapat menulis input { $code_vad }: { $detail }

journal.cli.transcribe.error.voice.wait = transkripsi khusus suara sedang menunggu: { $detail }

journal.cli.transcribe.error.windows.admission.deadline.exceeded = admisi helper dengan batas tidak selesai sebelum batas waktunya

journal.cli.transcribe.error.windows.blocked = { $detail }; pembersihan helper sebelumnya memblokir admisi: { $blockers }

journal.cli.transcribe.error.windows.cancelled = helper dengan batas dibatalkan

journal.cli.transcribe.error.windows.cleanup = { $detail }; pembersihan belum selesai saat kembali: { $cleanup }

journal.cli.transcribe.error.windows.cleanup.blocked = { $detail }; pembersihan belum selesai saat kembali: { $cleanup }; pembersihan helper sebelumnya memblokir admisi: { $blockers }

journal.cli.transcribe.error.windows.cleanup.contended = admisi pembersihan helper dengan batas sedang diperebutkan

journal.cli.transcribe.error.windows.cleanup.pending = pembersihan helper dengan batas sebelumnya memblokir admisi

journal.cli.transcribe.error.windows.current.directory.not.directory = direktori kerja helper dengan batas bukan direktori

journal.cli.transcribe.error.windows.current.directory.outside.package = direktori kerja helper dengan batas berada di luar direktori root paketnya

journal.cli.transcribe.error.windows.current.directory.unavailable = direktori kerja helper dengan batas tidak dapat dikanonisasi

journal.cli.transcribe.error.windows.deadline.exceeded = helper dengan batas tidak selesai sebelum batas waktunya

journal.cli.transcribe.error.windows.executable.not.file = file executable helper dengan batas bukan file biasa

journal.cli.transcribe.error.windows.executable.outside.package = file executable helper dengan batas berada di luar direktori root paketnya

journal.cli.transcribe.error.windows.executable.unavailable = file executable helper dengan batas tidak dapat dikanonisasi

journal.cli.transcribe.error.windows.input.limit.exceeded = input helper dengan batas melebihi batas byte yang dideklarasikan

journal.cli.transcribe.error.windows.input.write.failed = proses penulis input helper dengan batas gagal

journal.cli.transcribe.error.windows.io.worker.start.failed = proses pekerja { $code_i_o } { $stream } helper dengan batas gagal dimulai

journal.cli.transcribe.error.windows.job.not.quiescent = penyelesaian helper dengan batas tidak memastikan kondisi tenang Job

journal.cli.transcribe.error.windows.launch.failed = helper dengan batas gagal sebelum identitas proses anak miliknya tersedia

journal.cli.transcribe.error.windows.launch.finalization.failed = finalisasi peluncuran native gagal: { $detail }

journal.cli.transcribe.error.windows.missing.system.root = lingkungan helper dengan batas harus memuat { $code_systemroot } yang tidak kosong

journal.cli.transcribe.error.windows.output.limit.exceeded = output { $stream } helper dengan batas melebihi batas byte yang dideklarasikan

journal.cli.transcribe.error.windows.output.read.failed = pembaca output { $stream } helper dengan batas gagal

journal.cli.transcribe.error.windows.package.root.unavailable = direktori root paket helper dengan batas tidak dapat dikanonisasi

journal.cli.transcribe.error.windows.path.environment.refused = lingkungan helper dengan batas tidak boleh memuat { $code_path }

journal.cli.transcribe.error.windows.path.not.representable = jalur helper dengan batas tidak dapat direpresentasikan oleh batas perintah Windows terkelola

journal.cli.transcribe.error.windows.process.observation.failed = observasi proses helper dengan batas gagal

journal.cli.transcribe.error.windows.zero.limit = batas byte { $stream } helper dengan batas harus bernilai positif

journal.cli.transcribe.error.windows.zero.timeout = batas waktu helper dengan batas harus bernilai positif

journal.cli.transcribe.error.writer.base.time.us.of.day.is.outside.a.day = { $code_base_time_us_of_day } berada di luar satu hari

journal.cli.transcribe.error.writer.byte.count.does.not.match.shape = { $code_byte_count } tidak cocok dengan bentuk

journal.cli.transcribe.error.writer.byte.count.is.too.large = { $code_byte_count } terlalu besar

journal.cli.transcribe.error.writer.cancelled = publikasi transkrip dibatalkan sebelum admisi

journal.cli.transcribe.error.writer.destination = tujuan sudah ada: { $path }

journal.cli.transcribe.error.writer.dtype.must.be.float32.le = { $code_dtype } harus berupa { $code_float32_le }

journal.cli.transcribe.error.writer.duration.and.noisy.must.be.provided.together = duration dan noisy harus diberikan bersama

journal.cli.transcribe.error.writer.durations.s.count.does.not.match.shape = jumlah { $code_durations_s } tidak cocok dengan bentuk

journal.cli.transcribe.error.writer.durations.s.must.be.finite.f32.values = { $code_durations_s } harus berupa nilai { $code_f32 } berhingga

journal.cli.transcribe.error.writer.encoder.must.be.nonempty = encoder tidak boleh kosong

journal.cli.transcribe.error.writer.field.must.be.a.boolean = { $field } harus berupa boolean

journal.cli.transcribe.error.writer.field.must.be.a.finite.number = { $field } harus berupa angka berhingga

journal.cli.transcribe.error.writer.field.must.be.a.string = { $field } harus berupa string

journal.cli.transcribe.error.writer.field.must.be.an.array = { $field } harus berupa array

journal.cli.transcribe.error.writer.field.must.be.an.integer = { $field } harus berupa bilangan bulat

journal.cli.transcribe.error.writer.field.must.be.an.unsigned.integer = { $field } harus berupa bilangan bulat tak bertanda

journal.cli.transcribe.error.writer.header.numbers.must.be.finite = angka header harus berhingga

journal.cli.transcribe.error.writer.id.range = id harus berada dalam { $code_1_i32_max }

journal.cli.transcribe.error.writer.invalid.f32.payload.chunk = potongan muatan { $code_f32 } tidak valid

journal.cli.transcribe.error.writer.jsonl.path.and.npz.path.must.be.sibling.files = { $code_jsonl_path } dan { $code_npz_path } harus berupa file sejajar dengan nama dasar yang sama

journal.cli.transcribe.error.writer.missing.required.field.key = kolom wajib { $key } tidak ada

journal.cli.transcribe.error.writer.noisy.s.is.required.when.noisy.rms.is.present = { $code_noisy_s } wajib ada jika { $code_noisy_rms } ada

journal.cli.transcribe.error.writer.npz.cancelled = dibatalkan

journal.cli.transcribe.error.writer.npz.count = { $code_npz } memiliki jumlah file yang tidak terduga

journal.cli.transcribe.error.writer.npz.members = file di dalam { $code_npz } tidak cocok dengan kontrak file pendamping transkrip

journal.cli.transcribe.error.writer.npz.missing = file { $name } di dalam { $code_npz } tidak ditemukan

journal.cli.transcribe.error.writer.npz.parent = tujuan npz tidak memiliki direktori induk

journal.cli.transcribe.error.writer.npz.readback = file { $name } di dalam { $code_npz } tidak cocok saat dibaca ulang

journal.cli.transcribe.error.writer.output.path.has.no.parent = jalur output tidak memiliki direktori induk

journal.cli.transcribe.error.writer.output.paths.must.be.nonempty = jalur output tidak boleh kosong

journal.cli.transcribe.error.writer.payload.finite = muatan embedding tidak berhingga di baris { $row }, kolom { $column }

journal.cli.transcribe.error.writer.payload.format.must.be.raw.f32le.row.major.v1 = { $code_payload_format } harus berupa { $code_raw_f32le_row_major_v1 }

journal.cli.transcribe.error.writer.payload.size.does.not.match.byte.count = ukuran muatan tidak cocok dengan { $code_byte_count }

journal.cli.transcribe.error.writer.prior.jsonl.snapshot.is.missing = snapshot jsonl sebelumnya tidak ditemukan

journal.cli.transcribe.error.writer.prior.npz.snapshot.is.missing = snapshot npz sebelumnya tidak ditemukan

journal.cli.transcribe.error.writer.prior.restore.refused = pemulihan versi sebelumnya ditolak

journal.cli.transcribe.error.writer.private.stage.is.missing = file penyiapan internal tidak ditemukan

journal.cli.transcribe.error.writer.private.transcript.copy.did.not.match.the.staged.file = salinan transkrip internal tidak cocok dengan file yang disiapkan

journal.cli.transcribe.error.writer.private.transcript.jsonl.is.missing = jsonl transkrip internal tidak ditemukan

journal.cli.transcribe.error.writer.rounded.header.number.is.not.json.representable = angka header yang dibulatkan tidak dapat direpresentasikan sebagai { $code_json }

journal.cli.transcribe.error.writer.schema = skema tidak dikenal: { $schema }

journal.cli.transcribe.error.writer.segment.meta.must.be.an.object = { $code_segment_meta } harus berupa objek

journal.cli.transcribe.error.writer.shape.byte.count.overflows = jumlah byte bentuk mengalami overflow

journal.cli.transcribe.error.writer.shape.must.be.row.count.width = bentuk harus berupa { $code_row_count_256 }

journal.cli.transcribe.error.writer.shape.row.count.is.too.large = jumlah baris bentuk terlalu besar

journal.cli.transcribe.error.writer.speaker.evidence.multi.fraction.is.required.with.speaker.evidence = { $code_speaker_evidence_multi_fraction } wajib ada bersama { $code_speaker_evidence }

journal.cli.transcribe.error.writer.speaker.evidence.version.is.required.with.speaker.evidence = { $code_speaker_evidence_version } wajib ada bersama { $code_speaker_evidence }

journal.cli.transcribe.error.writer.speaker.must.be.a.string.integer.null.or.absent = speaker harus berupa string, bilangan bulat, null, atau tidak ada

journal.cli.transcribe.error.writer.speech.loud.windows.is.required.when.loud.windows.is = { $code_speech_loud_windows } wajib ada jika { $code_loud_windows } bernilai positif

journal.cli.transcribe.error.writer.stage.path.already.exists = jalur penyiapan sudah ada

journal.cli.transcribe.error.writer.stage.path.is.a.symlink = jalur penyiapan adalah tautan simbolis

journal.cli.transcribe.error.writer.stage.path.is.not.a.private.directory = jalur penyiapan bukan direktori internal

journal.cli.transcribe.error.writer.stale.npz.unlink.refused = penghapusan npz usang ditolak

journal.cli.transcribe.error.writer.statement = ucapan { $index }: { $detail }

journal.cli.transcribe.error.writer.statement.duplicate = ucapan { $index } menduplikasi ID { $id }

journal.cli.transcribe.error.writer.statement.id.is.not.a.transcript.statement.id = ID ucapan bukan ID ucapan transkrip

journal.cli.transcribe.error.writer.statement.id.is.outside.i32 = ID ucapan berada di luar { $code_i32 }

journal.cli.transcribe.error.writer.statement.id.missing = ucapan { $index } tidak memiliki ID

journal.cli.transcribe.error.writer.statement.ids.count.does.not.match.shape = jumlah { $code_statement_ids } tidak cocok dengan bentuk

journal.cli.transcribe.error.writer.statement.ids.must.be.unique = ID ucapan harus unik

journal.cli.transcribe.error.writer.statement.text.ended.before.its.trimmed.length = teks ucapan berakhir sebelum mencapai panjang setelah pemangkasan

journal.cli.transcribe.error.writer.statement.text.is.not.valid.utf8 = teks ucapan bukan { $code_utf_8 } yang valid

journal.cli.transcribe.error.writer.text.must.be.a.nonempty.string = teks harus berupa string yang tidak kosong

journal.cli.transcribe.error.writer.turn.audio.duration.s.must.be.non.negative = { $code_audio_duration_s } harus bernilai non-negatif

journal.cli.transcribe.error.writer.turn.boundary.suspect.must.be.true.if.present = { $code_turn_boundary_suspect } harus bernilai true jika ada

journal.cli.transcribe.error.writer.turn.expected.version.expected.got.version = diharapkan versi { $expected }, diterima { $version }

journal.cli.transcribe.error.writer.turn.field.is.missing = { $field } tidak ada

journal.cli.transcribe.error.writer.turn.field.must.be.finite = { $field } harus berhingga

journal.cli.transcribe.error.writer.turn.invalid = { $code_speaker_turn_evidence } tidak valid: { $detail }

journal.cli.transcribe.error.writer.turn.range.index.end.s.end.s.exceeds.audio = rentang { $index } { $code_end_s } { $end_s } melebihi { $code_audio_duration_s } { $audio_duration_s }

journal.cli.transcribe.error.writer.turn.range.index.has.unexpected.keys = rentang { $index } memiliki kunci tidak terduga

journal.cli.transcribe.error.writer.turn.range.index.is.an.exact.duplicate = rentang { $index } adalah duplikat persis

journal.cli.transcribe.error.writer.turn.range.index.is.inverted.start.s.start.s = rentang { $index } terbalik: { $code_start_s } { $start_s } > { $code_end_s } { $end_s }

journal.cli.transcribe.error.writer.turn.range.index.must.be.an.object = rentang { $index } harus berupa objek

journal.cli.transcribe.error.writer.turn.range.index.start.s.must.be.non.negative = rentang { $index } { $code_start_s } harus bernilai non-negatif

journal.cli.transcribe.error.writer.turn.ranges.must.be.an.array = ranges harus berupa array

journal.cli.transcribe.error.writer.turn.ranges.must.be.sorted.range.index.is.out = ranges harus terurut: rentang { $index } tidak berurutan

journal.cli.transcribe.error.writer.turn.speaker.turns.evidence.has.unexpected.keys = bukti giliran pembicara memiliki kunci tidak terduga

journal.cli.transcribe.error.writer.turn.speaker.turns.evidence.must.be.an.object = bukti giliran pembicara harus berupa objek

journal.cli.transcribe.error.writer.turn.version.must.be.a.string = versi harus berupa string

journal.cli.transcribe.error.writer.zip.central.extra.at.extra.at.error = extra pusat di { $extra_at }: { $error }

journal.cli.transcribe.error.writer.zip.central.header.at.central.header.start.error = header pusat di { $central_header_start }: { $error }

journal.cli.transcribe.error.writer.zip.central.name.at.name.at.error = nama pusat di { $name_at }: { $error }

journal.cli.transcribe.error.writer.zip.central.record.extends.beyond.archive = item pusat melampaui batas arsip

journal.cli.transcribe.error.writer.zip.central.signature.at.central.header.start = tanda tangan pusat di { $central_header_start }

journal.cli.transcribe.error.writer.zip.cp437.scalar = skalar { $code_cp437 }

journal.cli.transcribe.error.writer.zip.flagged.name.is.not.utf8 = nama yang ditandai bukan { $code_utf_8 }

journal.cli.transcribe.error.writer.zip.local.header.at.header.start.error = header lokal di { $header_start }: { $error }

journal.cli.transcribe.error.writer.zip.local.signature.at.header.start = tanda tangan lokal di { $header_start }

journal.cli.transcribe.error.writer.zip.raw.and.exposed.central.populations.disagree = populasi pusat mentah dan yang terekspos tidak cocok

journal.cli.transcribe.error.writer.zip.raw.central.member.was.lost.from.the.zip = file pusat mentah hilang dari indeks ZIP

journal.cli.transcribe.error.writer.zip.repeated.exposed.central.coordinate = koordinat pusat yang terekspos berulang

journal.cli.transcribe.error.writer.zip.unicode.path.extra.crc.mismatch = ketidakcocokan CRC extra jalur Unicode

journal.cli.transcribe.error.writer.zip.unicode.path.extra.is.not.utf8 = extra jalur Unicode bukan { $code_utf_8 }

journal.cli.transcribe.error.writer.zip.unicode.path.extra.too.small = extra jalur Unicode terlalu kecil

journal.cli.transcribe.error.writer.zip.unproved = nama file { $index } di dalam ZIP tidak terbukti: { $detail }

journal.cli.transcribe.error.writer.zip.unreadable = arsip ZIP tidak dapat dibaca: { $detail }

journal.cli.transcribe.error.writer.zip.zip.member.name.collision.name = bentrok nama file di dalam ZIP: { $name }

journal.cli.transcribe.feed.failure = pengisian kumpulan kemungkinan pembicara gagal untuk { $path }: { $detail }

journal.cli.transcribe.feed.parse = gagal mengurai transkrip: { $detail }

journal.cli.transcribe.feed.pool.lock = penguncian kumpulan kemungkinan pembicara gagal: { $detail }

journal.cli.transcribe.feed.pool.read = pembacaan kumpulan kemungkinan pembicara gagal: { $detail }

journal.cli.transcribe.feed.pool.width = ketidakcocokan lebar sentroid kumpulan kemungkinan pembicara

journal.cli.transcribe.feed.pool.write = penulisan kumpulan kemungkinan pembicara gagal: { $detail }

journal.cli.transcribe.feed.read = gagal membaca transkrip: { $detail }

journal.cli.transcribe.feed.unreadable = transkrip yang sudah selesai atau embedding tidak dapat dibaca

journal.cli.transcribe.file.failed = { $file }: transkripsi gagal ({ $reason }); detail: { $output }

journal.cli.transcribe.help = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $syntax_continuation_3 }{ $line_break }{ $line_break }Transkripsikan file audio menggunakan { $stt } yang dapat diganti-ganti dan analisis pembicara native{ $line_break }{ $line_break }argumen posisi:{ $line_break }  { $input }            Jalur ke file audio di direktori segmen jurnal, contoh{ $line_break }                        { $sample }{ $line_break }{ $line_break }opsi:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_12 }tampilkan pesan bantuan ini dan keluar{ $line_break }{ $indent_2 }{ $all_option }{ $gap_17 }Transkripsikan secara batch semua segmen audio yang belum{ $line_break }                        diproses di jurnal{ $line_break }{ $indent_2 }{ $redo_option }{ $gap_16 }Proses ulang file, menimpa output yang sudah ada{ $line_break }{ $syntax_continuation_16 }{ $line_break }                        backend { $stt } yang digunakan (menimpa konfigurasi dan{ $line_break }                        default otomatis sesuai sumber daya){ $line_break }{ $indent_2 }{ $verbose_option }{ $gap_9 }Aktifkan output mendetail{ $line_break }{ $indent_2 }{ $debug_option }{ $gap_11 }Aktifkan pencatatan debug

journal.cli.transcribe.installation.capability.mismatch = kemampuan generasi tidak cocok dengan instalasi saat ini

journal.cli.transcribe.installation.coded = { $code }: { $detail }

journal.cli.transcribe.installation.fd.platform = { $fd }: platform tidak didukung

journal.cli.transcribe.installation.grant.kind = jenis izin akses generasi tidak terduga

journal.cli.transcribe.installation.grant.required = izin akses generasi terautentikasi tidak ada atau duplikat

journal.cli.transcribe.installation.helper.parent = { $helper }: file executable saat ini tidak memiliki direktori induk

journal.cli.transcribe.installation.id.encoding = ID generasi bukan { $unicode }

journal.cli.transcribe.installation.lock.kind = kunci generasi bukan file biasa

journal.cli.transcribe.installation.metadata.malformed = metadata generasi berformat salah

journal.cli.transcribe.installation.metadata.partial = metadata generasi tidak lengkap

journal.cli.transcribe.installation.metadata.required = metadata generasi tidak ada

journal.cli.transcribe.installation.metadata.unverified = metadata generasi tidak memiliki kemampuan peluncuran terautentikasi

journal.cli.transcribe.installation.obsolete = penanda deskriptor generasi { $windows } usang

journal.cli.transcribe.installation.platform = { $code }: { $platform }/{ $architecture }

journal.cli.transcribe.installation.provenance = asal-usul peluncuran generasi tidak cocok dengan direktori root ini

journal.cli.transcribe.installation.stamp = { $code }: { $path }: { $error }

journal.cli.transcribe.installation.token.encoding = token generasi bukan { $unicode }

journal.cli.transcribe.owner.running = jurnal Anda sedang berjalan dan mentranskripsikan rekaman sendiri. masukkan rekaman tersebut dengan '{ $import }'.

journal.cli.transcribe.owner.stopped = jurnal Anda tidak sedang berjalan. mulai dengan '{ $up }', lalu masukkan rekaman tersebut dengan '{ $import }'; jurnal Anda akan mentranskripsikannya.

journal.cli.transcribe.selection.conflict = { $all_flag } dan { $input } saling eksklusif

journal.cli.transcribe.selection.missing = berikan { $input } atau { $all_flag }

journal.cli.transcribe.sound.all.windows.failed = penandaan suara gagal untuk semua jendela: { $detail }

journal.cli.transcribe.sound.engine.absent = mesin ced belum diinstal

journal.cli.transcribe.sound.failed = penandaan suara gagal: { $error }

journal.cli.transcribe.sound.helper.executable = biner helper ced tidak dapat dijalankan: { $path }

journal.cli.transcribe.sound.helper.exit.code = helper ced keluar dengan kode { $code }: { $stderr }

journal.cli.transcribe.sound.helper.exit.stopped = helper ced dihentikan sebelum selesai: { $stderr }

journal.cli.transcribe.sound.helper.io = I/O helper ced gagal: { $detail }

journal.cli.transcribe.sound.helper.large = respons ced melebihi 64 MiB

journal.cli.transcribe.sound.helper.missing = biner helper ced tidak ditemukan: { $path }

journal.cli.transcribe.sound.helper.parent = file executable saat ini tidak memiliki direktori induk

journal.cli.transcribe.sound.helper.response = respons helper ced bukan JSON yang valid: { $detail }

journal.cli.transcribe.sound.helper.spawn = helper ced tidak dapat dimulai: { $detail }

journal.cli.transcribe.sound.helper.timeout.seconds = helper ced tidak keluar dalam { $seconds } detik

journal.cli.transcribe.sound.helper.unresolved = helper ced tidak dapat di-resolve: { $detail }

journal.cli.transcribe.sound.helper.windows = CED memerlukan pemanggil host Windows

journal.cli.transcribe.sound.package.platform = platform CED { $os }/{ $arch } tidak didukung

journal.cli.transcribe.sound.package.windows.runtime = verifikasi paket CED Windows memerlukan runtime Windows

journal.cli.transcribe.sound.prepare = penandaan suara tidak dapat menyiapkan audio: { $error }

journal.cli.transcribe.sound.probe.helper.exit.code = helper probe ced keluar dengan kode { $code }: { $stderr }

journal.cli.transcribe.sound.probe.helper.exit.stopped = helper probe ced dihentikan sebelum selesai: { $stderr }

journal.cli.transcribe.sound.probe.helper.unexpected = helper probe ced mengembalikan respons tidak terduga: { $response }

journal.cli.transcribe.sound.probe.unexpected = probe ced mengembalikan respons tidak terduga: { $response }

journal.cli.transcribe.sound.schema = penandaan suara mengembalikan skema respons tidak terduga

journal.cli.transcribe.sound.unsupported = penanda suara dinonaktifkan: aset ced tidak didukung di { $os }/{ $arch }

journal.cli.transcribe.sound.window.count = penandaan suara mengembalikan jumlah jendela tidak terduga

journal.cli.transcribe.sound.window.ok = penandaan suara mengembalikan jendela tanpa kolom { $field }

journal.cli.transcribe.sound.windows.launch = peluncuran helper CED gagal: { $error }

journal.cli.transcribe.sound.windows.library = pustaka permintaan CED tidak cocok dengan paket yang ditandatangani

journal.cli.transcribe.sound.windows.package.bin = file executable yang berjalan tidak berada di direktori bin paket

journal.cli.transcribe.sound.windows.package.member = muatan aplikasi CED yang ditandatangani menolak { $member }: { $error }

journal.cli.transcribe.sound.windows.package.parent = file executable yang berjalan tidak memiliki direktori induk

journal.cli.transcribe.sound.windows.package.root = direktori bin paket tidak memiliki direktori root paket

journal.cli.transcribe.sound.windows.probe = helper CED mengembalikan respons probe yang tidak valid

journal.cli.transcribe.sound.windows.root = { $variable } belum diatur

journal.cli.transcribe.sound.windows.signed = CED Windows memerlukan helper paket yang ditandatangani dan perintahnya yang dideklarasikan

journal.cli.transcribe.stage.confidential.cap = audio berdurasi { $seconds } dtk dan akan mengirim { $bytes } byte; STT rahasia menerima maksimal { $limit } byte

journal.cli.transcribe.stage.confidential.verification.clear = verifikasi transkripsi rahasia tidak dibersihkan untuk { $path }: { $error }

journal.cli.transcribe.stage.confidential.verification.record = verifikasi transkripsi rahasia tidak tercatat untuk { $path }: { $error }

journal.cli.transcribe.stage.embedded.missing.draft = penelusuran pengenalan tidak memiliki antrean di disk untuk draf

journal.cli.transcribe.stage.embedded.range.missing = rentang giliran bicara yang digabung tidak ada

journal.cli.transcribe.stage.embedded.scratch = tidak dapat membuat file sementara tertanam: { $error }

journal.cli.transcribe.stage.output.parent = jalur transkrip tidak memiliki direktori induk

journal.cli.transcribe.stage.owner.deleted.unrecorded = file asli khusus suara dihapus tetapi peristiwa penghapusannya tidak tercatat

journal.cli.transcribe.stage.owner.helper.outdated = helper analisis pembicara berasal dari sebelum dukungan rentang tumpang tindih atau giliran pembicara

journal.cli.transcribe.stage.owner.not.deleted = file asli khusus suara tidak dihapus sekarang: { $outcome }

journal.cli.transcribe.stage.owner.save.or.disable = simpan suara di Pembicara, atau nonaktifkan { $setting }

journal.cli.transcribe.stage.owner.save.to.finish = simpan suara di Pembicara untuk menyelesaikan rekaman yang difilter ini

journal.cli.transcribe.summary = { $processed } diproses, { $skipped } dilewati (sudah ditranskripsikan)

journal.cli.transcribe.summary.deferred = { $processed } diproses, { $skipped } dilewati (sudah ditranskripsikan), { $deferred } ditunda (penyedia belum siap, akan dicoba lagi)

journal.cli.transcribe.summary.deferred.failed = { $processed } diproses, { $skipped } dilewati (sudah ditranskripsikan), { $deferred } ditunda (penyedia belum siap, akan dicoba lagi), { $failed } gagal

journal.cli.transcribe.summary.failed = { $processed } diproses, { $skipped } dilewati (sudah ditranskripsikan), { $failed } gagal

journal.cli.transcribe.usage.error = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $syntax_continuation_3 }{ $line_break }{ $command }: kesalahan: { $message }

journal.cli.journal.help.overview.v3 = { $invocation } - jurnal di komputer ini{ $line_break }{ $line_break }usage: { $syntax }{ $line_break }{ $line_break }perintah umum:{ $line_break }{ $common }{ $line_break }{ $line_break }perintah lokal dan pemeliharaan:{ $line_break }{ $local }{ $line_break }{ $line_break }perintah layanan dan alur:{ $line_break }{ $processes }{ $line_break }{ $line_break }opsi:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_4 }tampilkan bantuan ini{ $line_break }{ $indent_2 }{ $version_option }{ $gap_1 }tampilkan versi{ $line_break }{ $indent_2 }{ $verbose_option }{ $gap_1 }aktifkan mode terperinci

journal.cli.journal.facet.retire.trashed = '{ $name }' ada di tong sampah; pulihkan di pengaturan, atau hapus permanen terlebih dahulu untuk menonaktifkan namanya

journal.cli.journal.archive.import.hidden.choices = tempat atau nama yang Anda sembunyikan di arsip disembunyikan di sini juga.

journal.cli.journal.archive.import.hidden.partial = beberapa tempat atau nama dari arsip kini disembunyikan di sini.

journal.cli.journal.archive.space.floor = salinan ini mungkin menyisakan terlalu sedikit ruang untuk jurnal Anda. ekspor tetap berjalan.

journal.cli.journal.archive.space.short = salinan ini mungkin tidak muat di disk yang Anda pilih. ekspor tetap berjalan.

journal.cli.transcribe.parakeet.not.installed = file ucapan Parakeet tidak ada di komputer ini. unduh dengan { $command }, lalu jalankan perintah ini lagi.

journal.cli.backfill.committed = DI-COMMIT

journal.cli.backfill.day.missing = Hari { $day } tidak ditemukan di jurnal

journal.cli.backfill.days = Tidak dapat menampilkan daftar hari chronicle: { $error }

journal.cli.backfill.flags.conflict = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $command }: kesalahan: argumen { $flag }: tidak diizinkan bersama argumen { $previous }

journal.cli.backfill.flags.missing = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $command }: kesalahan: argumen { $day_flag }: memerlukan satu argumen

journal.cli.backfill.flags.unknown = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $command }: kesalahan: argumen tidak dikenali: { $argument }

journal.cli.backfill.help = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $line_break }Tambahkan item pemrosesan kosong pada output native{ $line_break }{ $handlers } yang macet dan hanya berisi header{ $line_break }{ $line_break }opsi:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_5 }tampilkan pesan bantuan ini lalu keluar{ $line_break }{ $indent_2 }{ $day_option }{ $gap_6 }Tanggal dalam format { $date_format }; default: semua hari{ $line_break }{ $indent_2 }{ $commit_option }{ $gap_7 }Tulis ulang header { $jsonl_format } yang memenuhi syarat dengan item pemrosesan kosong{ $line_break }{ $indent_2 }{ $dry_run_option }{ $gap_6 }Pratinjau output yang memenuhi syarat tanpa menulis perubahan{ $line_break }{ $indent_2 }{ $verbose_option }{ $gap_2 }Aktifkan output mendetail{ $line_break }{ $indent_2 }{ $debug_option }{ $gap_4 }Aktifkan log debug

journal.cli.backfill.identity.ambiguous = direktori aliran bernama "{ $default_stream }" tidak dapat ditulis sebagai identitas item: { $path }

journal.cli.backfill.identity.duplicate = beberapa segmen berbagi aliran { $stream } kunci { $key }

journal.cli.backfill.identity.encoding = jalur segmen tidak dapat direpresentasikan dalam { $encoding }: { $path }

journal.cli.backfill.invalid.day = tanggal harus dalam format { $date_format }

journal.cli.backfill.marker = Stempel diberikan pada { $path }, tetapi tidak dapat menandai hari { $day } sebagai diperbarui: { $error }

journal.cli.backfill.preview = SIMULASI (tidak ada perubahan yang ditulis)

journal.cli.backfill.segment.directory = Tidak dapat menampilkan daftar isi direktori segmen { $path }: { $error }

journal.cli.backfill.segments = Tidak dapat menampilkan daftar segmen untuk hari { $day }: { $error }

journal.cli.backfill.stamp.changed = Tidak dapat memberi stempel pada { $path }: file berubah setelah klasifikasi

journal.cli.backfill.stamp.read = Tidak dapat memberi stempel pada { $path }: tidak dapat membaca ulang file: { $error }

journal.cli.backfill.stamp.write = Tidak dapat memberi stempel pada { $path }: penulisan gagal: { $error }

journal.cli.backfill.stream.directory = Tidak dapat menampilkan daftar isi direktori aliran { $path }: bukan direktori

journal.cli.backfill.stream.encoding = aliran segmen tidak dapat direpresentasikan dalam { $encoding }: { $path }

journal.cli.doctor.backlog.backfill.consolidation.failed = pembaruan entitas riwayat lama gagal: { $error }

journal.cli.doctor.backlog.backfill.consolidation.fix = perbaiki penyebab kesalahan di atas, hapus { $path } jika ada, lalu mulai ulang jurnal Anda untuk mencoba lagi

journal.cli.doctor.backlog.backfill.consolidation.unreadable = status pembaruan entitas riwayat lama tidak dapat dibaca: { $error }

journal.cli.doctor.backlog.band = { $recording_count ->
   *[other] kelompok { $band }: { $recordings } segmen siap / { $recordings_left } tersisa, { $outputs } { $output_count ->
       *[other] output
    } harian siap / { $outputs_left } tersisa, { $activities } { $activity_count ->
       *[other] aktivitas
    } tersisa, { $requests } { $request_count ->
       *[other] permintaan
    } pemilik, { $permission } menunggu izin, { $prerequisites } menunggu prasyarat
}

journal.cli.doctor.backlog.caught = sudah terkini

journal.cli.doctor.backlog.caught.capped = { $day_count ->
   *[other] sudah terkini; { $days } hari selesai dengan { $unit_count ->
       *[other] unit harian yang dibatasi
    }
}

journal.cli.doctor.backlog.change.recorded = { $name } mencatat perubahan pada { $location }; selesaikan perubahan yang tercatat sebelum hari itu diproses ulang

journal.cli.doctor.backlog.change.started = { $name } mungkin telah memulai perubahan tetapi tidak mengonfirmasi penyelesaian pada { $location }; selesaikan perubahan yang sedang berlangsung sebelum memproses ulang

journal.cli.doctor.backlog.checked = pekerjaan terbaru diperiksa

journal.cli.doctor.backlog.checked.capped = { $day_count ->
   *[other] pekerjaan terbaru diperiksa; { $days } hari selesai dengan { $unit_count ->
       *[other] unit harian yang dibatasi
    }
}

journal.cli.doctor.backlog.deferred = { $name } berhenti pada { $location }; proses ini dapat mencoba ulang pada proses berikutnya setelah hari lokal berubah

journal.cli.doctor.backlog.deferred.reason = { $name } berhenti pada { $location } dengan alasan { $reason }; proses ini dapat mencoba ulang pada proses berikutnya setelah hari lokal berubah

journal.cli.doctor.backlog.eligible = { $name } berhenti pada { $location }; proses ini dapat mencoba ulang pada proses berikutnya yang memenuhi syarat

journal.cli.doctor.backlog.eligible.reason = { $name } berhenti pada { $location } dengan alasan { $reason }; proses ini dapat mencoba ulang pada proses berikutnya yang memenuhi syarat

journal.cli.doctor.backlog.empty.date = tidak ada

journal.cli.doctor.backlog.exhausted = { $name } berhenti pada { $location } setelah percobaan ulang otomatisnya; jalankan { $command }

journal.cli.doctor.backlog.exhausted.reason = { $name } berhenti pada { $location } dengan alasan { $reason } setelah percobaan ulang otomatisnya; jalankan { $command }

journal.cli.doctor.backlog.hold.retry = { $day }: { $reason } (coba ulang { $unit })

journal.cli.doctor.backlog.inventory.partial.current = { $quantity ->
   *[other] { $inspected } dari { $total } hari diperiksa, { $oldest } hingga { $newest }, per { $as_of }; { $bands }; pemeriksaan tidak lengkap; disisihkan: { $holds }
}

journal.cli.doctor.backlog.inventory.partial.current.clear = { $quantity ->
   *[other] { $inspected } dari { $total } hari diperiksa, { $oldest } hingga { $newest }, per { $as_of }; { $bands }; pemeriksaan tidak lengkap
}

journal.cli.doctor.backlog.inventory.partial.last = { $quantity ->
   *[other] { $inspected } dari { $total } hari diperiksa, { $oldest } hingga { $newest }, per { $as_of }; { $bands }; pemeriksaan tidak lengkap; progres terakhir yang diketahui; disisihkan: { $holds }
}

journal.cli.doctor.backlog.inventory.partial.last.clear = { $quantity ->
   *[other] { $inspected } dari { $total } hari diperiksa, { $oldest } hingga { $newest }, per { $as_of }; { $bands }; pemeriksaan tidak lengkap; progres terakhir yang diketahui
}

journal.cli.doctor.backlog.inventory.whole.current = { $quantity ->
   *[other] { $inspected } dari { $total } hari diperiksa, { $oldest } hingga { $newest }, per { $as_of }; { $bands }; pemeriksaan seluruh jurnal; disisihkan: { $holds }
}

journal.cli.doctor.backlog.inventory.whole.current.clear = { $quantity ->
   *[other] { $inspected } dari { $total } hari diperiksa, { $oldest } hingga { $newest }, per { $as_of }; { $bands }; pemeriksaan seluruh jurnal
}

journal.cli.doctor.backlog.inventory.whole.last = { $quantity ->
   *[other] { $inspected } dari { $total } hari diperiksa, { $oldest } hingga { $newest }, per { $as_of }; { $bands }; pemeriksaan seluruh jurnal; progres terakhir yang diketahui; disisihkan: { $holds }
}

journal.cli.doctor.backlog.inventory.whole.last.clear = { $quantity ->
   *[other] { $inspected } dari { $total } hari diperiksa, { $oldest } hingga { $newest }, per { $as_of }; { $bands }; pemeriksaan seluruh jurnal; progres terakhir yang diketahui
}

journal.cli.doctor.backlog.pending = menunggu: { $days }

journal.cli.doctor.backlog.pending.counts = { $pending_count ->
   *[other] { $pending } hari menunggu, { $stuck } { $stuck_count ->
       *[other] hari
    } macet
}

journal.cli.doctor.backlog.pending.oldest = { $pending_count ->
   *[other] { $pending } hari menunggu, { $stuck } { $stuck_count ->
       *[other] hari
    } macet; tertua yang belum selesai { $day }
}

journal.cli.doctor.backlog.resolve = { $name } berhenti pada { $location }; selesaikan konflik sebelum memproses ulang hari yang sudah lewat

journal.cli.doctor.backlog.resolve.reason = { $name } berhenti pada { $location } dengan alasan { $reason }; selesaikan konflik sebelum memproses ulang hari yang sudah lewat

journal.cli.doctor.backlog.retry = { $name } berhenti pada { $location }; jalankan { $command }

journal.cli.doctor.backlog.retry.reason = { $name } berhenti pada { $location } dengan alasan { $reason }; jalankan { $command }

journal.cli.doctor.backlog.review.started = { $name } mungkin telah memulai perubahan tinjauan entitas tetapi tidak mengonfirmasi penyelesaian pada { $location }; selesaikan perubahan yang sedang berlangsung sebelum memproses ulang

journal.cli.doctor.backlog.stuck = macet: { $days }

journal.cli.doctor.backlog.unfinished = { $activity_count ->
   *[other] { $activities } aktivitas pada { $days } { $day_count ->
       *[other] hari
    } yang sudah selesai tidak dapat selesai diproses
}

journal.cli.doctor.backlog.unknown = tidak diketahui: { $days }

journal.cli.doctor.backlog.unknown.count = { $quantity ->
   *[other] tidak dapat memastikan sepenuhnya; { $days } hari tidak diketahui
}

journal.cli.doctor.backup.association = { $association ->
    [unbound] hubungan penyiapan tidak diketahui; hanya riwayat
    [unknown] hubungan penyiapan saat ini tidak tersedia
    [superseded] penyiapan sudah digantikan; hanya riwayat
    [current] cocok dengan penyiapan yang dipilih
   *[invalid] hubungan penyiapan yang tercatat tidak tersedia
}

journal.cli.doctor.backup.attempt.incomplete = { $outcome ->
    [success] pencadangan aktif; upaya terakhir yang tercatat: penyalinan berhasil pada { $date }; beberapa file tidak disalin; { $history }; { $association }
    [incomplete] pencadangan aktif; upaya terakhir yang tercatat: penyalinan tidak lengkap pada { $date }; beberapa file tidak disalin; { $history }; { $association }
   *[failed] pencadangan aktif; upaya terakhir yang tercatat: gagal pada { $date }; beberapa file tidak disalin; { $history }; { $association }
}

journal.cli.doctor.backup.attempt.locked = { $outcome ->
    [success] pencadangan aktif; upaya terakhir yang tercatat: penyalinan berhasil pada { $date }; repositori terkunci; { $history }; { $association }
    [incomplete] pencadangan aktif; upaya terakhir yang tercatat: penyalinan tidak lengkap pada { $date }; repositori terkunci; { $history }; { $association }
   *[failed] pencadangan aktif; upaya terakhir yang tercatat: gagal pada { $date }; repositori terkunci; { $history }; { $association }
}

journal.cli.doctor.backup.attempt.ordinary = { $outcome ->
    [success] pencadangan aktif; upaya terakhir yang tercatat: penyalinan berhasil pada { $date }; { $history }; { $association }
    [incomplete] pencadangan aktif; upaya terakhir yang tercatat: penyalinan tidak lengkap pada { $date }; { $history }; { $association }
   *[failed] pencadangan aktif; upaya terakhir yang tercatat: gagal pada { $date }; { $history }; { $association }
}

journal.cli.doctor.backup.attempt.refused = { $outcome ->
    [success] pencadangan aktif; upaya terakhir yang tercatat: penyalinan berhasil pada { $date }; kunci pencadangan ditolak; { $history }; { $association }
    [incomplete] pencadangan aktif; upaya terakhir yang tercatat: penyalinan tidak lengkap pada { $date }; kunci pencadangan ditolak; { $history }; { $association }
   *[failed] pencadangan aktif; upaya terakhir yang tercatat: gagal pada { $date }; kunci pencadangan ditolak; { $history }; { $association }
}

journal.cli.doctor.backup.attempt.timeout = { $outcome ->
    [success] pencadangan aktif; upaya terakhir yang tercatat: penyalinan berhasil pada { $date }; waktu habis; { $history }; { $association }
    [incomplete] pencadangan aktif; upaya terakhir yang tercatat: penyalinan tidak lengkap pada { $date }; waktu habis; { $history }; { $association }
   *[failed] pencadangan aktif; upaya terakhir yang tercatat: gagal pada { $date }; waktu habis; { $history }; { $association }
}

journal.cli.doctor.backup.attempt.unknown = { $outcome ->
    [success] pencadangan aktif; upaya terakhir yang tercatat: penyalinan berhasil pada { $date }; penyebab tidak diketahui; { $history }; { $association }
    [incomplete] pencadangan aktif; upaya terakhir yang tercatat: penyalinan tidak lengkap pada { $date }; penyebab tidak diketahui; { $history }; { $association }
   *[failed] pencadangan aktif; upaya terakhir yang tercatat: gagal pada { $date }; penyebab tidak diketahui; { $history }; { $association }
}

journal.cli.doctor.backup.check.failed = { $found ->
    [damage] pencadangan aktif; pemeriksaan acak terakhir yang tercatat: gagal pada { $date }; ditemukan kerusakan
    [refused] pencadangan aktif; pemeriksaan acak terakhir yang tercatat: gagal pada { $date }; kunci pencadangan ditolak
    [missing] pencadangan aktif; pemeriksaan acak terakhir yang tercatat: gagal pada { $date }; tidak ada cadangan di tujuan
   *[unrecorded] pencadangan aktif; pemeriksaan acak terakhir yang tercatat: gagal pada { $date }
}

journal.cli.doctor.backup.check.failed.elsewhere = { $found ->
    [damage] pencadangan aktif; pemeriksaan acak terakhir yang tercatat: gagal pada { $date }; ditemukan kerusakan; penyiapan yang sudah digantikan, yang mungkin menyimpan satu-satunya salinan media yang dipindahkan
    [refused] pencadangan aktif; pemeriksaan acak terakhir yang tercatat: gagal pada { $date }; kunci pencadangan ditolak; penyiapan yang sudah digantikan, yang mungkin menyimpan satu-satunya salinan media yang dipindahkan
   *[missing] pencadangan aktif; pemeriksaan acak terakhir yang tercatat: gagal pada { $date }; tidak ada cadangan di tujuan; penyiapan yang sudah digantikan, yang mungkin menyimpan satu-satunya salinan media yang dipindahkan
}

journal.cli.doctor.backup.date.unknown = tanggal tidak diketahui

journal.cli.doctor.backup.history.incomplete.dated = { $quantity ->
   *[other] penyalinan berhasil terakhir (riwayat): snapshot { $snapshot } pada { $date }, usia { $seconds } detik; penyalinan tidak lengkap, beberapa file tidak disalin; cakupan dan verifikasi saat ini tidak diketahui
}

journal.cli.doctor.backup.history.incomplete.undated = penyalinan berhasil terakhir (riwayat): snapshot { $snapshot } pada { $date }, usia tidak diketahui; penyalinan tidak lengkap, beberapa file tidak disalin; cakupan dan verifikasi saat ini tidak diketahui

journal.cli.doctor.backup.history.success.dated = { $quantity ->
   *[other] penyalinan berhasil terakhir (riwayat): snapshot { $snapshot } pada { $date }, usia { $seconds } detik; cakupan dan verifikasi saat ini tidak diketahui
}

journal.cli.doctor.backup.history.success.undated = penyalinan berhasil terakhir (riwayat): snapshot { $snapshot } pada { $date }, usia tidak diketahui; cakupan dan verifikasi saat ini tidak diketahui

journal.cli.doctor.backup.history.unknown = penyalinan berhasil terakhir tidak diketahui

journal.cli.doctor.backup.invalid.history = pencadangan aktif; status yang tercatat tidak tersedia; { $history }

journal.cli.doctor.backup.paused.history = pencadangan dijeda oleh Anda sejak { $date }; { $history }

journal.cli.doctor.backup.see.status = jalankan `{ $command_status }` untuk melihat kesalahannya

journal.cli.doctor.backup.snapshot.unknown = tidak diketahui

journal.cli.doctor.backup.status.invalid.pause = status pencadangan tidak tersedia: pengaturan jeda tidak valid

journal.cli.doctor.backup.status.invalid.settings = status pencadangan tidak tersedia: pengaturan pencadangan tidak valid

journal.cli.doctor.backup.status.invalid.switch = status pencadangan tidak tersedia: pengaturan aktif/nonaktif tidak valid

journal.cli.doctor.backup.status.no.attempt = pencadangan aktif; tidak ada upaya yang tercatat

journal.cli.doctor.backup.status.off = pencadangan nonaktif

journal.cli.doctor.backup.status.taken.over = pencadangan nonaktif; salinan lain jurnal Anda mengambil alih cadangan terenkripsi

journal.cli.doctor.backup.status.unavailable.journal = status pencadangan tidak tersedia: jurnal tidak dapat dibaca

journal.cli.doctor.backup.status.unavailable.settings = status pencadangan tidak tersedia: pengaturan tidak dapat dibaca

journal.cli.doctor.backup.status.unconfigured = pencadangan belum dikonfigurasi

journal.cli.doctor.brain.age.unknown = tidak diketahui

journal.cli.doctor.brain.no.component = tidak ada

journal.cli.doctor.brain.report = { $headline }; { $state_key }={ $state }; { $reason_key }={ $reason }; { $component_key }={ $component }; { $age_key }={ $age }

journal.cli.doctor.brain.unknown = tidak diketahui: status otak tidak tersedia

journal.cli.doctor.brain.unknown.reason = tidak diketahui: { $reason }

journal.cli.doctor.capture.health.active = { $rollup }; aplikasi { $brand } di setiap perangkat yang sudah menambahkan data ke jurnal Anda adalah versi terbaru

journal.cli.doctor.capture.health.data.unavailable = { $rollup }; aktivitas perangkat tidak tersedia

journal.cli.doctor.capture.health.inspect = buka { $health_path } untuk memeriksa setiap perangkat

journal.cli.doctor.capture.health.no.senders = { $rollup }; aplikasi { $brand } belum menambahkan apa pun ke jurnal Anda

journal.cli.doctor.capture.health.quiet = { $rollup }; tidak ada unggahan ditolak yang tercatat; lihat perangkat untuk waktu pengiriman terakhir

journal.cli.doctor.capture.health.registry.unavailable = { $rollup }; daftar perangkat tidak tersedia

journal.cli.doctor.capture.recent = aplikasi { $brand } di { $client } terakhir menambahkan data { $hours } j lalu

journal.cli.doctor.capture.recent.sources = { $quantity ->
   *[other] aplikasi { $brand } di { $client } terakhir menambahkan data { $hours } j lalu ({ $sources } perlu perhatian)
}

journal.cli.doctor.capture.rollup = { $rollup }; { $devices }

journal.cli.doctor.capture.sources = aplikasi { $brand } di { $client } mengalami masalah saat menambahkan { $sources }

journal.cli.doctor.capture.trouble = aplikasi { $brand } di { $client } mengalami masalah saat menambahkan data

journal.cli.doctor.capture.trouble.sources = { $quantity ->
   *[other] aplikasi { $brand } di { $client } mengalami masalah saat menambahkan data ({ $sources } perlu perhatian)
}

journal.cli.doctor.client.binding.active = item klien aktif records={ $records }; unbound=0; binding { $certificate_term } bersifat otoritatif

journal.cli.doctor.client.delivery.stall.activity.unavailable = aktivitas perangkat tidak tersedia

journal.cli.doctor.client.delivery.stall.inspect = buka { $health_path } untuk memeriksa unggahan yang ditolak

journal.cli.doctor.client.delivery.stall.list.unavailable = daftar perangkat tidak tersedia

journal.cli.doctor.client.delivery.stall.no.senders = aplikasi { $brand } belum menambahkan apa pun ke jurnal Anda

journal.cli.doctor.client.delivery.stall.quiet = tidak ada unggahan ditolak yang tercatat; lihat perangkat untuk waktu pengiriman terakhir

journal.cli.doctor.client.ingest.health.healthy = tidak ada perangkat yang datanya gagal diterima

journal.cli.doctor.client.ingest.health.rejection = data dari perangkat { $device } gagal diterima: { $reason }, { $attempts }x sejak { $since }

journal.cli.doctor.client.ingest.health.repair = perbarui atau mulai ulang perangkat, lalu pastikan unggahan yang valid menghilangkan penolakan tersebut

journal.cli.doctor.client.transport.refusal.healthy = tidak ada perangkat yang permintaannya ditolak dalam 7 hari terakhir

journal.cli.doctor.client.transport.refusal.repair = ini koneksi yang sibuk, bukan koneksi yang terputus; laporkan jika terus terjadi

journal.cli.doctor.clients.ledger.unavailable = register klien terotorisasi tidak tersedia: { $reason }

journal.cli.doctor.config.dir.readable.config.unwritable = direktori konfigurasi layanan tidak dapat ditulis: { $path }

journal.cli.doctor.config.dir.readable.config.will.create = direktori home dapat ditulis; instalasi akan membuat { $path }

journal.cli.doctor.config.dir.readable.config.writable = direktori home dan konfigurasi layanan dapat ditulis ({ $path })

journal.cli.doctor.config.dir.readable.home.missing = direktori home tidak ada: { $path }

journal.cli.doctor.config.dir.readable.home.unusable = direktori home tidak dapat dibaca dan ditulis: { $path }

journal.cli.doctor.config.dir.readable.owner.unavailable = tidak dapat menemukan direktori home Anda: { $error }

journal.cli.doctor.config.dir.readable.owner.windows = direktori home Windows hanya dapat dibaca di Windows

journal.cli.doctor.config.restore = perbaiki atau pulihkan { $config_file } dari cadangan

journal.cli.doctor.context.failed = pemeriksaan doctor gagal me-resolve konteks: { $error }

journal.cli.doctor.default.stt.ready.backend = backend yang dikonfigurasi adalah { $backend }; kesiapan parakeet tidak berlaku

journal.cli.doctor.default.stt.ready.download = model parakeet { $coreml } belum diunduh — ambil dengan: { $models_command }

journal.cli.doctor.default.stt.ready.other.model.ready = model parakeet siap di { $path }

journal.cli.doctor.default.stt.ready.unsupported = parakeet tidak didukung di platform ini

journal.cli.doctor.delivery.rejected = jurnal menolak unggahan dari { $client }

journal.cli.doctor.delivery.rejected.sources = { $quantity ->
   *[other] jurnal menolak unggahan dari { $client } ({ $sources } perlu perhatian)
}

journal.cli.doctor.device.day.listing.chronicle.error = aliran perangkat tidak tersedia: chronicle tidak dapat dibaca: { $error }

journal.cli.doctor.device.day.listing.continuity.error = aliran perangkat tidak tersedia: kontinuitas aliran tidak dapat dibaca: { $error }

journal.cli.doctor.device.day.listing.continuity.malformed = aliran perangkat tidak tersedia: kontinuitas aliran tidak dapat dibaca: item kontinuitas berformat salah atau tidak didukung

journal.cli.doctor.device.day.listing.fault = hari { $day } aliran { $stream } perangkat { $device }: { $reason }

journal.cli.doctor.device.day.listing.readable = jurnal dapat membaca { $days } hari terakhir untuk setiap perangkat yang terikat

journal.cli.doctor.device.day.listing.record.line = aliran perangkat tidak tersedia: registri aliran tidak dapat dibaca: item aliran { $record } berformat salah: data berformat salah di { $path } pada baris { $line }

journal.cli.doctor.device.day.listing.record.malformed = aliran perangkat tidak tersedia: registri aliran tidak dapat dibaca: item aliran { $record } berformat salah: data berformat salah di { $path }

journal.cli.doctor.device.day.listing.registry.error = aliran perangkat tidak tersedia: registri aliran tidak dapat dibaca: { $error }

journal.cli.doctor.device.day.listing.repair = perangkat yang menyinkronkan hari itu diberi tahu bahwa jurnal tidak dapat membacanya; aplikasi { $brand } yang lebih lama dari perbaikan 2026-09 menampilkannya sebagai offline; periksa segmen direktori aliran tersebut dan { $events_file } masing-masing

journal.cli.doctor.device.day.listing.streams.unbound = tidak ada aliran perangkat yang terikat

journal.cli.doctor.device.refusal.count = { $quantity ->
   *[other] permintaan dari perangkat { $device } ditolak: { $reason }, { $attempts }x hingga { $last_seen }
}

journal.cli.doctor.devices.absent = tidak ada perangkat terdaftar

journal.cli.doctor.devices.more = { $devices }{ $separator }+{ $extra } lagi

journal.cli.doctor.devices.unavailable = item perangkat tidak tersedia: { $error }

journal.cli.doctor.disk.space.layout.unsupported = direktori root instalasi yang di-resolve bukan pohon direktori instalasi berbasis tata letak

journal.cli.doctor.disk.space.package.install = instalasi paket diganti di tempatnya saat diperbarui, sehingga tidak diperlukan salinan kedua

journal.cli.doctor.disk.space.root.unresolved = tidak dapat me-resolve direktori root instalasi dari direktori bin instalasi: { $path }

journal.cli.doctor.disk.space.size.overflow = overflow ukuran pohon direktori instalasi di { $path }

journal.cli.doctor.disk.space.size.unreadable = tidak dapat mengukur pohon direktori instalasi di { $path }: { $error }

journal.cli.doctor.disk.space.space.available = { $free_gib } { $gib } tersedia di sistem file yang menyimpan { $path } ({ $required_gib } { $gib } diperlukan untuk salinan kedua instalasi ini ditambah ruang cadangan)

journal.cli.doctor.disk.space.space.inspect = tidak dapat memeriksa ruang kosong di { $path }: { $error }

journal.cli.doctor.disk.space.space.low = hanya { $free_gib } { $gib } tersedia di sistem file yang menyimpan { $path }; { $required_gib } { $gib } diperlukan untuk salinan kedua instalasi ini ditambah ruang cadangan

journal.cli.doctor.disk.space.space.unreadable = ruang kosong tidak dapat dibaca di { $path }

journal.cli.doctor.durability.action.recovered = tidak perlu tindakan: item yang dipulihkan tetap berada di samping file asli dan tercantum di sini

journal.cli.doctor.durability.action.refused = jurnal tidak akan mulai sampai kondisi ini teratasi; setiap baris di atas menjelaskan apakah kondisi ini teratasi setelah komputer dimulai ulang atau memerlukan bantuan


journal.cli.doctor.durability.action.unreadable = periksa jalur di bawah 'tidak dapat diperiksa'; item yang dipulihkan tetap berada di samping file asli dan tercantum di sini

journal.cli.doctor.durability.admission.helper = { $finding ->
    [exited] generasi { $generation } admisi { $admission }: helper { $identity }, keluar
    [escalated] generasi { $generation } admisi { $admission }: helper { $identity }, sudah dihentikan (escalated: true)
    [retired] generasi { $generation } admisi { $admission }: helper { $identity }, sudah dihentikan
    [unacknowledged] generasi { $generation } admisi { $admission }: helper { $identity }, tidak pernah dikonfirmasi
    [spawn] generasi { $generation } admisi { $admission }: helper { $identity }, gagal dimulai
    [unidentified] generasi { $generation } admisi { $admission }: helper { $identity }, tidak dikenal
    [rejected] generasi { $generation } admisi { $admission }: helper { $identity }, ditolak dan proses anak sudah dibersihkan
   *[reused] generasi { $generation } admisi { $admission }: helper { $identity }, PID digunakan ulang oleh pengguna lain
}

journal.cli.doctor.durability.admission.service = { $finding ->
    [exited] generasi { $generation } admisi { $admission }: layanan { $identity }, keluar
    [escalated] generasi { $generation } admisi { $admission }: layanan { $identity }, sudah dihentikan (escalated: true)
    [retired] generasi { $generation } admisi { $admission }: layanan { $identity }, sudah dihentikan
    [unacknowledged] generasi { $generation } admisi { $admission }: layanan { $identity }, tidak pernah dikonfirmasi
    [spawn] generasi { $generation } admisi { $admission }: layanan { $identity }, gagal dimulai
    [unidentified] generasi { $generation } admisi { $admission }: layanan { $identity }, tidak dikenal
    [rejected] generasi { $generation } admisi { $admission }: layanan { $identity }, ditolak dan proses anak sudah dibersihkan
   *[reused] generasi { $generation } admisi { $admission }: layanan { $identity }, PID digunakan ulang oleh pengguna lain
}

journal.cli.doctor.durability.clean = tidak ada pemulihan yang tercatat untuk dilaporkan

journal.cli.doctor.durability.clean.outstanding = { $quantity ->
   *[other] tidak ada pemulihan yang tercatat untuk dilaporkan; proses terbaru (generasi { $generation }) masih harus menjalankan { $launches } peluncuran
}

journal.cli.doctor.durability.closed = { $quantity ->
   *[other] generasi { $generation } ditutup oleh proses mulai yang menjadi generasi { $successor } ({ $time }): { $total } admisi, { $exited } sudah keluar, { $retired } dihentikan oleh jurnal, { $never } tidak pernah lolos admisi
}

journal.cli.doctor.durability.closed.restarted = { $quantity ->
   *[other] generasi { $generation } ditutup oleh proses mulai yang menjadi generasi { $successor } ({ $time }): { $total } admisi, { $exited } sudah keluar, { $retired } dihentikan oleh jurnal, { $never } tidak pernah lolos admisi; komputer sudah dimulai ulang sejak saat itu
}

journal.cli.doctor.durability.heading.aside = file internal yang disisihkan ({ $count }):

journal.cli.doctor.durability.heading.closed = proses yang ditutup oleh proses mulai berikutnya ({ $count }):

journal.cli.doctor.durability.heading.refused = proses mulai yang ditolak ({ $count }):

journal.cli.doctor.durability.heading.restored = file yang tidak dapat dicocokkan dengan rekaman saat pemulihan ({ $count }):

journal.cli.doctor.durability.heading.unreadable = tidak dapat diperiksa ({ $count }):

journal.cli.doctor.durability.heading.unresolved = proses yang tidak berhenti dengan bersih ({ $count }):

journal.cli.doctor.durability.more = ... dan { $count } lagi

journal.cli.doctor.durability.outstanding = { $quantity ->
   *[other] proses terbaru (generasi { $generation }) masih harus menjalankan { $launches } peluncuran
}

journal.cli.doctor.durability.refusal.restart = generasi { $generation }: item tentang proses yang dimulai oleh penghentian hilang, sehingga jurnal tidak akan mulai; kondisi ini teratasi setelah komputer dimulai ulang

journal.cli.doctor.durability.refusal.support = generasi { $generation }: item tentang proses yang dimulai oleh penghentian hilang, sehingga jurnal tidak akan mulai; kondisi ini tidak akan teratasi sendiri dan memerlukan bantuan dari dukungan

journal.cli.doctor.durability.unresolved = generasi { $generation }: { $reason }

journal.cli.doctor.executable.directory = tidak dapat menentukan direktori executable: { $path }

journal.cli.doctor.execution.error = eksekusi pemeriksaan gagal: { $kind }

journal.cli.doctor.execution.error.detail = eksekusi pemeriksaan gagal: { $kind }: { $error }

journal.cli.doctor.facet.fix = { $unrouted_quantity ->
   *[other] segmen tersebut tidak ada dalam daftar aktivitas; periksa deklarasi faset dengan `{ $doctor_command }` dan proses sense terbaru dengan `{ $logs_command }`
}

journal.cli.doctor.facet.no.active = tidak ada segmen aktif pada beberapa hari terakhir

journal.cli.doctor.facet.routed = { $active_quantity ->
   *[other] { $routed } dari { $active } segmen aktif sejak { $since } dikelompokkan di faset
}

journal.cli.doctor.facet.unrouted = { $active_quantity ->
   *[other] { $unrouted } dari { $active } segmen aktif sejak { $since } { $unrouted_quantity ->
       *[other] tidak dikelompokkan di faset mana pun
    }
}

journal.cli.doctor.help = usage: { $syntax }{ $line_break }{ $line_break }Jalankan diagnosis { $brand }.{ $line_break }{ $line_break }opsi:{ $line_break }{ $indent }{ $help_option }{ $help_gap }tampilkan pesan bantuan ini lalu keluar{ $line_break }{ $indent }{ $verbose_option }{ $verbose_gap }cetak setiap hasil pemeriksaan{ $line_break }{ $indent }{ $json_option }{ $json_gap }tampilkan JSON alih-alih teks{ $line_break }{ $indent }{ $jsonl_option }{ $jsonl_gap }tampilkan peristiwa dalam format satu JSON per baris alih-alih teks{ $line_break }{ $indent }{ $port_option }{ $port_gap }port untuk diuji koneksinya (default: { $port }){ $line_break }{ $indent }{ $readiness_option }{ $readiness_gap }jalankan rangkaian pemeriksaan kesiapan penyiapan{ $line_break }{ $line_break }Jika '{ $command }' tidak tersedia, kompilasi doctor native dari checkout Git ini:{ $line_break }{ $build_command }

journal.cli.doctor.holds.partition = partisi yang ditahan { $partition }

journal.cli.doctor.holds.partition.stopped = partisi { $partition } sedang berjalan saat jurnal berhenti; jurnal menahannya pada proses mulai berikutnya sampai prosesnya berakhir

journal.cli.doctor.holds.record.empty = file item kosong

journal.cli.doctor.holds.record.filename = nama file partisi tidak valid di direktori cakupan; jurnal tetap membacanya sebagai item tugas

journal.cli.doctor.holds.record.invalid = tidak dapat mengurai item: { $error }

journal.cli.doctor.holds.record.stray = entri bukan item di direktori cakupan

journal.cli.doctor.holds.record.unreadable = tidak dapat membaca item: { $error }

journal.cli.doctor.holds.remove = hapus { $path }: isinya tidak menahan apa pun

journal.cli.doctor.holds.scope.unknown = format direktori cakupan tidak dikenal; jurnal tetap menahan tugas apa pun yang tercatat di dalamnya

journal.cli.doctor.holds.scope.unreadable = tidak dapat menampilkan daftar isi direktori cakupan: { $error }

journal.cli.doctor.holds.stray = entri liar yang bukan direktori di jalur antrean tugas yang sedang berjalan

journal.cli.doctor.holds.unreadable = tidak dapat menampilkan daftar isi direktori penahanan yang sedang berjalan: { $error }

journal.cli.doctor.index.fix.checking = pencarian memeriksa sendiri hal ini dan membangun ulang indeksnya jika kerusakan terkonfirmasi; jalankan { $command } untuk detailnya

journal.cli.doctor.index.fix.deletions = pencarian terus mencoba ulang penghapusan ini; jalankan { $command } untuk detailnya

journal.cli.doctor.index.fix.errors = jalankan { $command } dan periksa kesalahannya

journal.cli.doctor.index.fix.failed.files = pencarian mencoba ulang pembaruan ini pada pemeriksaan hariannya; jalankan { $command } untuk detailnya

journal.cli.doctor.index.fix.failed.work = pencarian mencoba ulang pekerjaan ini setiap jam; jalankan { $command } untuk detailnya

journal.cli.doctor.index.fix.full = jalankan { $command }

journal.cli.doctor.index.fix.rebuild = pencarian membangun ulang indeksnya dari jurnal Anda jika kerusakan terkonfirmasi; jika terus terjadi, jalankan { $command }

journal.cli.doctor.index.fix.reset = jalankan { $command }

journal.cli.doctor.index.fix.upgrade = perbarui { $brand } ke versi terbaru

journal.cli.doctor.index.fix.warnings = jalankan { $command } dan periksa peringatannya

journal.cli.doctor.journal.absent = tidak ada jurnal lokal

journal.cli.doctor.journal.caught.up.backlog.unavailable = tidak dapat memastikan sepenuhnya; pembacaan backlog gagal: { $error }

journal.cli.doctor.journal.caught.up.chronicle.entry.unavailable = tidak dapat memastikan sepenuhnya; gagal membaca entri chronicle: { $error }

journal.cli.doctor.journal.caught.up.chronicle.unavailable = tidak dapat memastikan sepenuhnya; gagal membaca chronicle: { $error }

journal.cli.doctor.journal.caught.up.configs.unavailable = tidak dapat memastikan sepenuhnya; gagal membaca konfigurasi harian: { $error }

journal.cli.doctor.journal.caught.up.coverage.unavailable = tidak dapat menentukan cakupan unit harian pada { $day }: { $error }

journal.cli.doctor.journal.caught.up.definitions.unavailable = tidak dapat memastikan sepenuhnya; tidak dapat menemukan definisi pemrosesan harian: { $error }

journal.cli.doctor.journal.caught.up.facets.day.unavailable = tidak dapat memastikan sepenuhnya; gagal memeriksa faset aktif untuk { $day }: { $error }

journal.cli.doctor.journal.caught.up.facets.unavailable = tidak dapat memastikan sepenuhnya; gagal membaca faset: { $error }

journal.cli.doctor.journal.caught.up.inspect = buka status untuk melihat pekerjaan yang menunggu dan konfirmasi biaya apa pun; proses ulang hari yang sudah lewat untuk memberinya prioritas setelah hari ini

journal.cli.doctor.journal.caught.up.inventory.fix = buka status untuk melihat pekerjaan yang menunggu dan langkah berikutnya

journal.cli.doctor.journal.caught.up.inventory.unavailable = pemeriksaan seluruh jurnal tidak tersedia: { $error }

journal.cli.doctor.journal.caught.up.inventory.waiting = pemeriksaan seluruh jurnal belum melaporkan hasil

journal.cli.doctor.journal.caught.up.outside.backlog = unit harian di luar backlog terbaru pada { $day }

journal.cli.doctor.journal.caught.up.repair = jalankan ulang { $doctor_command }; periksa log jurnal Anda jika terus terjadi

journal.cli.doctor.journal.caught.up.unit.identity = tidak dapat membaca file unit harian { $file_name } pada hari { $day }: identitas item tidak cocok dengan jalurnya

journal.cli.doctor.journal.caught.up.unit.invalid = tidak dapat memastikan sepenuhnya; file unit harian { $file_name } pada hari { $day } berformat salah: { $source }

journal.cli.doctor.journal.caught.up.unit.unreadable = tidak dapat memastikan sepenuhnya; file unit harian { $file_name } pada hari { $day } tidak dapat dibaca: { $source }

journal.cli.doctor.journal.caught.up.unit.version = tidak dapat membaca file unit harian { $file_name } pada hari { $day }: versi item { $version } tidak didukung

journal.cli.doctor.journal.caught.up.units.entry.unavailable = tidak dapat memastikan sepenuhnya; gagal membaca entri unit harian untuk { $day }: { $error }

journal.cli.doctor.journal.caught.up.units.unavailable = tidak dapat memastikan sepenuhnya; gagal membaca direktori unit harian untuk { $day }: { $error }

journal.cli.doctor.journal.dir.writable.move = pindahkan atau hapus { $path }, lalu jalankan ulang

journal.cli.doctor.journal.dir.writable.not.directory = jalur jurnal ada tetapi bukan direktori: { $path }

journal.cli.doctor.journal.dir.writable.parent.unwritable = direktori jurnal tidak ada; direktori terdekat di atasnya yang sudah ada tidak dapat ditulis: { $path }

journal.cli.doctor.journal.dir.writable.parent.writable = direktori jurnal tidak ada; direktori induk { $path } dapat ditulis

journal.cli.doctor.journal.dir.writable.unwritable = direktori jurnal tidak dapat ditulis: { $path }

journal.cli.doctor.journal.dir.writable.writable = direktori jurnal dapat ditulis: { $path }

journal.cli.doctor.journal.sources.readable.healthy = pemindaian terakhir tidak menemukan hari yang tidak dapat dibaca

journal.cli.doctor.journal.sources.readable.inspect.folders = periksa folder hari yang disebutkan di atas — nama yang bukan tanggal kalender bukan hari yang dapat diproses jurnal

journal.cli.doctor.journal.sources.readable.repair.files = perbaiki file yang disebutkan di atas, lalu jalankan { $reprocess_command } untuk setiap hari tercantum yang sudah berakhir

journal.cli.doctor.journal.sources.readable.reprocess = jalankan { $reprocess_command } untuk setiap hari tercantum yang sudah berakhir

journal.cli.doctor.journal.sources.readable.stats.invalid = tidak dapat memeriksa — statistik tidak dapat dibaca

journal.cli.doctor.journal.sources.readable.stats.missing = tidak dapat memeriksa — tidak ada statistik untuk dibaca

journal.cli.doctor.journal.sources.readable.stats.predates = tidak dapat memeriksa — statistik dibuat sebelum versi ini

journal.cli.doctor.launchd.stale.plist.absent = plist launchd tidak ada

journal.cli.doctor.launchd.stale.plist.arguments.missing = plist tidak memiliki { $plist_argument }

journal.cli.doctor.launchd.stale.plist.invalid = tidak dapat mengurai plist: { $plist_error }: { $error }

journal.cli.doctor.launchd.stale.plist.repair.managed = jalankan { $uninstall_command } untuk menghapus plist usang ini, lalu buka aplikasi jurnal

journal.cli.doctor.launchd.stale.plist.repair.manual = periksa { $path } dan biarkan di tempatnya jika Anda tidak yakin apa yang membuatnya; { $uninstall_command } hanya menghapus plist XML biasa yang cocok dengan format yang diharapkan

journal.cli.doctor.launchd.stale.plist.target.exists = target plist launchd ada ({ $path })

journal.cli.doctor.launchd.stale.plist.target.missing = plist menunjuk ke executable yang tidak ada: { $path }

journal.cli.doctor.local.bin.solstone.reachable.file.invalid = { $path } bukan file

journal.cli.doctor.local.bin.solstone.reachable.file.missing = { $path } tidak ada

journal.cli.doctor.local.bin.solstone.reachable.path.absent = { $brand } tidak ada di { $path_variable }

journal.cli.doctor.local.bin.solstone.reachable.path.mismatch = { $path_variable } { $brand } me-resolve ke { $resolved }, seharusnya { $expected }

journal.cli.doctor.local.bin.solstone.reachable.path.ready = { $wrapper_path } ada di { $path_variable } di { $path }

journal.cli.doctor.local.bin.solstone.reachable.path.repair = tempatkan { $bin_dir } lebih ke depan di { $path_variable }, atau jalankan { $setup_command } untuk mengarahkan ulang wrapper yang dikelola

journal.cli.doctor.local.bin.solstone.reachable.symlink.ready = { $wrapper_path } terhubung melalui tautan simbolis ke { $path_variable } { $brand } di { $path }

journal.cli.doctor.local.bin.solstone.reachable.windows.path.priority = tempatkan { $install_dir } sebelum { $other_dir } di { $path_variable } Anda

journal.cli.doctor.local.bin.solstone.reachable.windows.ready = { $brand } ada di { $path_variable } di { $path }

journal.cli.doctor.local.bin.solstone.reachable.windows.repair = instal ulang jurnal untuk memulihkan { $executable }

journal.cli.doctor.local.bin.solstone.reachable.windows.terminal = buka jendela terminal baru lalu coba lagi; jika { $brand } tetap tidak ditemukan, instal ulang jurnal

journal.cli.doctor.local.bin.solstone.reachable.wrapper.install = jalankan { $setup_command } untuk menginstal wrapper { $brand } yang dikelola

journal.cli.doctor.orphan.pdf.found = { $quantity ->
   *[other] { $count } file asli PDF mentah tanpa transkrip dokumen yang dapat dibaca: { $paths }
}

journal.cli.doctor.orphan.segment.pdf.chronicle.unavailable = direktori chronicle tidak tersedia

journal.cli.doctor.orphan.segment.pdf.clear = semua file asli PDF mentah memiliki transkrip dokumen yang dapat dibaca

journal.cli.doctor.orphan.segment.pdf.repair = tambahkan { $transcript_file } yang dapat dibaca di samping file asli PDF, lalu jalankan ulang { $doctor_command }

journal.cli.doctor.package.executable.parent = file executable tidak memiliki direktori induk

journal.cli.doctor.package.layout = tidak dapat menemukan direktori root modul pemrosesan dalam paket dari direktori executable { $directory }{ $newline }direktori di atasnya yang diperiksa { $ancestor }{ $newline }kandidat site-packages: { $site }{ $newline }kandidat checkout Git ({ $pyproject } + { $git_dir }): { $checkout }{ $newline }penanda direktori share tata letak { $bundle }, { $layout }, { $template }: { $install }{ $newline }kandidat bundel Apple { $journal_payload }: { $embedded }

journal.cli.doctor.package.missing = direktori root instalasi { $root } tidak memiliki direktori { $path }

journal.cli.doctor.package.none = tidak ada

journal.cli.doctor.package.target = { $newline }direktori target Cargo { $target } berada di luar checkout Git mana pun: biner yang dikompilasi di sana tidak dapat menemukan muatan, jadi biarkan { $target_env } di dalam checkout Git

journal.cli.doctor.package.unavailable = tidak dapat menemukan direktori root modul pemrosesan dalam paket dari direktori executable { $directory }

journal.cli.doctor.parakeet.coreml.configured = pemeriksaan parakeet gagal: cache yang terinstal { $installed } tidak cocok dengan konfigurasi { $configured }

journal.cli.doctor.parakeet.coreml.digest = pemeriksaan parakeet gagal: ketidakcocokan hash aset untuk { $file }: diharapkan { $expected }, ditemukan { $found }

journal.cli.doctor.parakeet.coreml.failed = pemeriksaan parakeet gagal: { $error }

journal.cli.doctor.parakeet.coreml.missing = pemeriksaan parakeet gagal: aset tidak ada: { $file }

journal.cli.doctor.parakeet.coreml.missing.error = pemeriksaan parakeet gagal: aset tidak ada: { $file }: { $error }

journal.cli.doctor.parakeet.coreml.sentinel = pemeriksaan parakeet gagal: sentinel belum siap di { $path }

journal.cli.doctor.parakeet.coreml.size = pemeriksaan parakeet gagal: ketidakcocokan ukuran aset untuk { $file }: diharapkan { $expected }, ditemukan { $found }

journal.cli.doctor.parakeet.coreml.unreadable = pemeriksaan parakeet gagal: gagal membaca { $file }: { $error }

journal.cli.doctor.parakeet.cpp.executable = pemeriksaan { $parakeet_cpp } gagal: { $name } tidak dapat dijalankan di { $path }

journal.cli.doctor.parakeet.cpp.missing = pemeriksaan { $parakeet_cpp } gagal: { $name } tidak ada di { $path }

journal.cli.doctor.parakeet.cpp.model = pemeriksaan { $parakeet_cpp } gagal: model tidak ada di { $path }

journal.cli.doctor.parakeet.cpp.pin = pin { $parakeet_cpp } tidak memiliki { $key }

journal.cli.doctor.parakeet.cpp.platform = { $parakeet_cpp } tidak didukung di { $os }/{ $arch }

journal.cli.doctor.parakeet.cpp.stt.ready.backend.not.selected = backend yang dikonfigurasi bukan { $backend_name }; pemeriksaan tidak berlaku

journal.cli.doctor.parakeet.cpp.stt.ready.binary.unavailable = biner { $backend_name } tidak dapat dimulai

journal.cli.doctor.parakeet.cpp.stt.ready.install = { $backend_name } belum siap: unduh model ucapan dengan { $provider_command }, atau instal ulang jurnal jika helper bawaan tidak ada

journal.cli.doctor.parakeet.cpp.stt.ready.online = { $backend_name } siap (helper dan model cocok dengan paket bertanda tangan, helper dapat dijangkau)

journal.cli.doctor.parakeet.cpp.stt.ready.ready = { $backend_name } siap (helper bawaan ada, model terinstal, helper dapat dijangkau)

journal.cli.doctor.parakeet.cpp.stt.ready.runtime.install = instal runtime { $openmp } sistem yang menyediakan { $runtime_file }, lalu jalankan ulang { $doctor_command }

journal.cli.doctor.parakeet.cpp.stt.ready.runtime.unavailable = { $backend_name } tidak dapat dimulai: runtime { $openmp } tidak tersedia ({ $runtime_file })

journal.cli.doctor.parakeet.cpp.stt.ready.unsupported = { $backend_name } hanya didukung di linux dan windows

journal.cli.doctor.parakeet.helper.missing = helper { $parakeet } tidak dapat dijangkau: jurnal Anda sedang berjalan, tetapi helper tidak berjalan

journal.cli.doctor.parakeet.helper.offline = helper { $parakeet } tidak dapat dijangkau: jurnal Anda tidak sedang berjalan

journal.cli.doctor.parakeet.helper.phase = helper { $parakeet } tidak dapat dijangkau: jurnal Anda melaporkan statusnya sebagai { $phase }

journal.cli.doctor.parakeet.helper.phase.checking = helper { $parakeet } tidak dapat dijangkau: jurnal Anda melaporkan statusnya sedang memeriksa

journal.cli.doctor.parakeet.helper.start = helper { $parakeet } tidak dapat dijangkau; mulai jurnal Anda: { $start_command }

journal.cli.doctor.parakeet.helper.status.unreachable = { $cause ->
    [absent] helper { $parakeet } tidak dapat dijangkau: tidak ada proses yang menerima koneksi
    [unknown] helper { $parakeet } tidak dapat dijangkau: tidak dapat memastikan apakah ada proses yang menerima koneksi
    [runtime] helper { $parakeet } tidak dapat dijangkau: tidak ada jawaban
    [timeout] helper { $parakeet } tidak dapat dijangkau: terlalu lama menjawab
   *[transport] helper { $parakeet } tidak dapat dijangkau: koneksi terputus
}

journal.cli.doctor.parakeet.helper.unreachable = helper { $parakeet } tidak dapat dijangkau: { $error }

journal.cli.doctor.parakeet.reinstall = instal ulang jurnal

journal.cli.doctor.path.repair = perbaiki kepemilikan/izin { $path }

journal.cli.doctor.platform.unsupported = tidak didukung di { $platform }

journal.cli.doctor.progress.check = { $seconds } dtk memeriksa { $name }

journal.cli.doctor.progress.hash = { $seconds } dtk memverifikasi { $member }: { $hashed } dari { $total } { $megabytes }

journal.cli.doctor.search.log.finished = pemeriksaan pencarian terakhir yang selesai tidak dapat dibaca: { $error }

journal.cli.doctor.search.log.unavailable = status indeks pencarian tidak tersedia: { $error }

journal.cli.doctor.search.log.work = daftar pekerjaan pencarian tidak dapat dibaca: { $error }

journal.cli.doctor.sense.dispatch.capped.reason = setidaknya 99 kesalahan dispatch Sense sejak sinkronisasi handler terakhir yang berhasil; alasan terbaru: { $reason }

journal.cli.doctor.sense.dispatch.capped.unknown = setidaknya 99 kesalahan dispatch Sense sejak sinkronisasi handler terakhir yang berhasil; alasan terbaru tidak tersedia

journal.cli.doctor.sense.dispatch.clear = tidak ada kesalahan dispatch Sense sejak sinkronisasi handler terakhir yang berhasil

journal.cli.doctor.sense.dispatch.count.invalid = status Sense tidak lengkap: tidak ada jumlah kesalahan dispatch tidak negatif yang valid

journal.cli.doctor.sense.dispatch.count.out.of.range = status Sense tidak lengkap: jumlah kesalahan dispatch di luar rentang yang didukung

journal.cli.doctor.sense.dispatch.errors.reason = { $quantity ->
   *[other] { $count } kesalahan dispatch Sense sejak sinkronisasi handler terakhir yang berhasil; alasan terbaru: { $reason }
}

journal.cli.doctor.sense.dispatch.errors.unknown = { $quantity ->
   *[other] { $count } kesalahan dispatch Sense sejak sinkronisasi handler terakhir yang berhasil; alasan terbaru tidak tersedia
}

journal.cli.doctor.sense.dispatch.unreachable = { $cause ->
    [absent] tidak dapat memastikan status dispatch Sense: tidak ada proses yang menerima koneksi
    [unknown] tidak dapat memastikan status dispatch Sense: tidak dapat memastikan apakah ada proses yang menerima koneksi
    [runtime] tidak dapat memastikan status dispatch Sense: tidak ada jawaban
    [timeout] tidak dapat memastikan status dispatch Sense: terlalu lama menjawab
   *[transport] tidak dapat memastikan status dispatch Sense: koneksi terputus
}

journal.cli.doctor.service.absent = tidak ada layanan jurnal lokal

journal.cli.doctor.service.conflict.warning = selesaikan peringatan konflik supervisor macos sebelum mengubah jurnal Anda

journal.cli.doctor.service.crash.list = berhenti mendadak berulang kali: { $services }

journal.cli.doctor.service.identity.repair = jalankan { $setup_command } untuk menginstal ulang layanan

journal.cli.doctor.service.identity.repair.force = jalankan { $setup_command } dari instalasi ini untuk menyegarkan layanan

journal.cli.doctor.service.identity.target.absent = unit layanan berformat salah: tidak ada target file executable di { $path }

journal.cli.doctor.service.identity.target.current = target layanan cocok dengan instalasi saat ini: { $raw } -> { $path }

journal.cli.doctor.service.identity.target.mismatch = ketidakcocokan target layanan: { $raw } me-resolve ke { $resolved }, seharusnya { $expected }

journal.cli.doctor.service.identity.windows.current = target layanan cocok dengan instalasi saat ini: { $command }

journal.cli.doctor.service.identity.windows.mismatch = ketidakcocokan target layanan: { $mismatch }

journal.cli.doctor.service.registration.unreadable = tidak dapat membaca pendaftaran layanan jurnal — { $reason }

journal.cli.doctor.service.restart.attempts = { $quantity ->
   *[other] { $name } ({ $attempts } upaya mulai ulang)
}

journal.cli.doctor.service.running.logs = jalankan { $logs_command }

journal.cli.doctor.service.running.pid.invalid = PID proses anak probe tidak muat dalam ID grup proses

journal.cli.doctor.service.running.registration.no.reader = tidak ada pembaca untuk pendaftaran layanan

journal.cli.doctor.service.running.restart = jalankan { $restart_command }; jika terus terjadi, jalankan { $logs_command }

journal.cli.doctor.service.running.running = layanan jurnal sedang berjalan

journal.cli.doctor.service.running.start = jalankan { $start_command }

journal.cli.doctor.service.running.stopped = layanan terinstal tetapi tidak berjalan

journal.cli.doctor.service.running.unit.failed = unit layanan jurnal gagal

journal.cli.doctor.service.running.unreachable = { $cause ->
    [absent] tidak dapat memperoleh status — tidak ada proses yang menerima koneksi
    [unknown] tidak dapat memperoleh status — tidak dapat memastikan apakah ada proses yang menerima koneksi
    [runtime] tidak dapat memperoleh status — tidak ada jawaban
    [timeout] tidak dapat memperoleh status — terlalu lama menjawab
   *[transport] tidak dapat memperoleh status — koneksi terputus
}

journal.cli.doctor.skill.state.checkout.required = status skill router hanya tersedia dari checkout Git sumber

journal.cli.doctor.skill.state.directories.missing = direktori skill router tidak tersedia

journal.cli.doctor.skill.state.install = jalankan { $skills_command }

journal.cli.doctor.skill.state.link.foreign = { $skill } menunjuk ke tempat lain di { $path }

journal.cli.doctor.skill.state.link.missing = { $skill } tidak ada di { $path }

journal.cli.doctor.skill.state.link.stale = tautan skill router usang di { $path }

journal.cli.doctor.skill.state.links.ready = skill router { $brand }, journal sudah terinstal dan terkini

journal.cli.doctor.source.default = default

journal.cli.doctor.sources.days.more = { $days }, dan { $more } lagi

journal.cli.doctor.sources.fold.failed = { $quantity ->
   *[other] { $count } hari tidak selesai diproses ({ $days })
}

journal.cli.doctor.sources.statistics.refresh = jalankan { $command }; periksa log jurnal Anda jika terus terjadi

journal.cli.doctor.sources.statistics.stale = tidak dapat memeriksa — statistik sudah berumur { $hours } jam

journal.cli.doctor.sources.unreadable = { $quantity ->
   *[other] { $count } hari tidak dapat dipindai ({ $days })
}

journal.cli.doctor.sources.unreadable.cause = { $quantity ->
   *[other] { $count } hari tidak dapat dipindai ({ $days }): { $day }: { $cause }
}

journal.cli.doctor.sources.unreadable.undated = { $quantity ->
   *[other] { $count } hari tidak dapat dipindai ({ $days }): hari itu: { $cause }
}

journal.cli.doctor.speakers.installation.app = instalasi { $speakers_name } tidak lengkap ({ $detail }). Perbaikan: instal ulang aplikasi jurnal.

journal.cli.doctor.speakers.installation.journal = instalasi { $speakers_name } tidak lengkap ({ $detail }). Perbaikan: instal ulang jurnal.

journal.cli.doctor.speakers.ready = instalasi { $command } siap

journal.cli.doctor.speakers.reinstall.app = instal ulang aplikasi jurnal

journal.cli.doctor.speakers.unavailable = instalasi { $command } tidak tersedia

journal.cli.doctor.status.error = KESALAHAN

journal.cli.doctor.status.fail = GAGAL

journal.cli.doctor.status.ok = OK

journal.cli.doctor.status.skip = DILEWATI

journal.cli.doctor.status.warn = PERINGATAN

journal.cli.doctor.storage.inspection.log = privasi penyimpanan: { $error }

journal.cli.doctor.storage.privacy.choice = akun lain di komputer ini mungkin dapat membaca jurnal Anda. folder jurnal tersebut tidak dapat dijadikan pribadi di drive ini. Anda dapat menyimpannya di drive ini atau memindahkannya ke drive yang menjaga folder tetap pribadi. untuk menyimpannya di drive ini, pilih opsi tersebut di halaman Status jurnal Anda.

journal.cli.doctor.summary = { $total_quantity ->
   *[other] doctor: { $total } pemeriksaan, { $failed } gagal, { $warnings } { $warning_quantity ->
       *[other] peringatan
    }, { $skipped } dilewati, { $errors } { $error_quantity ->
       *[other] kesalahan
    }
}

journal.cli.doctor.supervisor.conflict.clear = tidak ada konflik supervisor macOS (pemeriksaan native: pemindaian peluncur pihak lain saja; tidak ditemukan peluncur KeepAlive yang bersaing)

journal.cli.doctor.supervisor.conflict.repair = { $quantity ->
   *[other] hapus peluncur pihak lain yang menargetkan { $app_path }: { $commands }; lalu jalankan ulang { $doctor_command }
}

journal.cli.doctor.supervisor.conflict.report = { $quantity ->
   *[other] konflik supervisor macOS: { $count } peluncur { $keep_alive } pihak lain menargetkan { $app_path }
}

journal.cli.doctor.supervisor.conflict.resolve = { $quantity ->
   *[other] selesaikan konflik supervisor macOS terlebih dahulu: hapus peluncur pihak lain yang menargetkan { $app_path }: { $commands }; lalu jalankan ulang { $doctor_command }
}

journal.cli.doctor.supervisor.conflict.unsupported = tidak didukung di windows

journal.cli.doctor.sync.directory.required = turunan direktori datar bukan direktori: { $path }

journal.cli.doctor.sync.entry.changed = entri berubah saat observasi: { $reason }

journal.cli.doctor.sync.entry.invalid = entri direktori datar { $entry } tidak valid: { $reason }

journal.cli.doctor.sync.entry.replaced = berubah atau hilang saat pemeriksaan

journal.cli.doctor.sync.entry.unsafe = Instalasi: perlu perhatian{ $newline }jurnal Anda berisi item yang tidak dapat diperiksa secara aman.{ $newline }pindahkan item yang disebutkan di bawah detail keluar dari folder `{ $sync_folder }` jurnal Anda, lalu coba lagi.{ $newline }{ $newline }detail:{ $newline }jalur: { $path }{ $newline }jenis: { $entry_type }{ $newline }alasan: { $reason }

journal.cli.doctor.sync.entry.unsafe.bytes = Instalasi: perlu perhatian{ $newline }jurnal Anda berisi item yang tidak dapat diperiksa secara aman.{ $newline }pindahkan item yang disebutkan di bawah detail keluar dari folder `{ $sync_folder }` jurnal Anda, lalu coba lagi.{ $newline }{ $newline }detail:{ $newline }jalur: { $path }{ $newline }jenis: { $entry_type }{ $newline }alasan: { $reason }{ $newline }byte nama: { $bytes }

journal.cli.doctor.sync.entry.vanished = entri direktori datar hilang saat membaca daftar: { $path }

journal.cli.doctor.sync.file.required = entri direktori datar bukan file biasa: { $path }

journal.cli.doctor.sync.folder.full = Instalasi: perlu perhatian{ $newline }jurnal Anda memiliki terlalu banyak item untuk diperiksa secara aman.{ $newline }tinjau item di folder `{ $sync_folder }` jurnal Anda. pindahkan hanya item yang Anda tahu tidak seharusnya ada di sana hingga tersisa maksimal 256 item, lalu coba lagi.{ $newline }{ $newline }detail:{ $newline }folder: { $folder }{ $newline }item ditemukan: lebih dari 256{ $newline }maksimum diperiksa: 256

journal.cli.doctor.sync.folder.unsafe = Instalasi: perlu perhatian{ $newline }sebagian jurnal Anda tidak dapat diperiksa secara aman.{ $newline }periksa jalur yang disebutkan di bawah detail. sebelum mencoba lagi, jalur itu harus berupa folder biasa di dalam jurnal Anda yang dapat Anda buka.{ $newline }{ $newline }detail:{ $newline }jalur: { $path }{ $newline }alasan: { $reason }

journal.cli.doctor.sync.heartbeat = Instalasi: perlu perhatian{ $newline }ada sinyal berkala terbaru dari proses lain.{ $newline }tunggu sebentar, lalu coba lagi.

journal.cli.doctor.sync.identity.changed = identitas direktori datar berubah: { $path }

journal.cli.doctor.sync.io = { $operation } gagal untuk { $path }: { $reason }

journal.cli.doctor.sync.kind.blockdevice = perangkat blok

journal.cli.doctor.sync.kind.characterdevice = perangkat karakter

journal.cli.doctor.sync.kind.directory = direktori

journal.cli.doctor.sync.kind.fifo = pipe bernama

journal.cli.doctor.sync.kind.other = objek sistem file lain

journal.cli.doctor.sync.kind.regularfile = file biasa

journal.cli.doctor.sync.kind.socket = soket Unix

journal.cli.doctor.sync.kind.symlink = tautan simbolis

journal.cli.doctor.sync.local = hanya komputer ini ({ $host })

journal.cli.doctor.sync.path.invalid = jalur direktori datar { $path } tidak valid: { $reason }

journal.cli.doctor.sync.peer.legacy = hanya komputer ini ({ $host }){ $newline }  proses penulis lain terakhir: { $writer } (mesin lama { $prefix }...)

journal.cli.doctor.sync.peer.unknown = hanya komputer ini ({ $host }){ $newline }  proses penulis lain terakhir: { $writer } (sinyal berkala tidak dikenal)

journal.cli.doctor.sync.peer.writer = hanya komputer ini ({ $host }){ $newline }  proses penulis lain terakhir: { $writer } (penulis { $prefix }... proses { $run })

journal.cli.doctor.sync.reason.disappeared = entri hilang saat observasi

journal.cli.doctor.sync.reason.nonregular = bukan file biasa ({ $kind })

journal.cli.doctor.sync.reason.oversized = file biasa berukuran { $size } byte, batasnya { $limit }

journal.cli.doctor.sync.reason.read = tidak dapat membaca file yang terdeteksi

journal.cli.doctor.sync.size = terlalu besar untuk diperiksa: { $path } ({ $kind }) berukuran { $size } byte, melebihi batas { $limit }

journal.cli.doctor.sync.symlink = turunan direktori datar berupa tautan simbolis: { $path }

journal.cli.doctor.sync.unsupported = Instalasi: perlu perhatian{ $newline }kemampuan pemindaian ulang sinkronisasi tidak tersedia di platform ini.

journal.cli.doctor.sync.unverifiable = Instalasi: perlu perhatian{ $newline }status saat memulai tidak dapat diverifikasi.{ $newline }tunggu sebentar, lalu coba lagi.

journal.cli.doctor.sync.waiting = Instalasi: menunggu{ $newline }ditemukan sinyal berkala terbaru dari proses lain.{ $newline }aplikasi { $brand } menunggu sambil memeriksa apakah aktivitas itu berlanjut. aplikasi akan segera memeriksa lagi.

journal.cli.doctor.task.pace.about.cap = ada pekerjaan yang berjalan lama; pekerjaan itu akan dihentikan otomatis jika melewati batasnya — tidak perlu tindakan kecuali terus terjadi

journal.cli.doctor.task.pace.healthy = tugas sesuai laju

journal.cli.doctor.task.pace.retry.wait = pemikiran gagal beberapa kali. jurnal Anda menunggu beberapa menit sebelum mencoba lagi.

journal.cli.doctor.task.pace.status.unavailable = status supervisor tidak tersedia

journal.cli.doctor.task.queue.holds.absent = tidak ada item partisi tugas yang sedang berjalan atau ditahan

journal.cli.doctor.task.queue.holds.clear = semua item partisi tugas bersih

journal.cli.doctor.tasks.duration = { $task } ({ $seconds } dtk dari batas { $limit } dtk)

journal.cli.doctor.tasks.long = berjalan lama: { $tasks }

journal.cli.doctor.transcription.unretryable = { $quantity ->
   *[other] { $count } rekaman yang tidak akan dicoba ulang sendiri oleh jurnal ({ $handler_key }: { $handler }, { $reason_key }: { $reason_code }): { $identities }
}

journal.cli.doctor.unretryable.transcribe.input.clear = 0 rekaman yang tidak akan dicoba ulang sendiri oleh jurnal (handler: { $handler }, { $reason_key }: { $reason_code })

journal.cli.doctor.unretryable.transcribe.input.days.unreadable = gagal membaca hari chronicle: { $error }

journal.cli.doctor.unretryable.transcribe.input.directory.unreadable = tidak dapat membaca direktori segmen { $path }: { $error }

journal.cli.doctor.unretryable.transcribe.input.entry.unreadable = tidak dapat membaca entri segmen di { $path }: { $error }

journal.cli.doctor.unretryable.transcribe.input.handler.missing = item pemrosesan di { $path } tidak memiliki kolom handler

journal.cli.doctor.unretryable.transcribe.input.identity.invalid = identitas segmen tidak valid di { $path }: { $error }

journal.cli.doctor.unretryable.transcribe.input.open = tidak dapat membuka { $path }: { $error }

journal.cli.doctor.unretryable.transcribe.input.read = tidak dapat membaca { $path }: { $error }

journal.cli.doctor.unretryable.transcribe.input.row.encoding = baris pertama di { $path } bukan UTF-8 yang valid: { $error }

journal.cli.doctor.unretryable.transcribe.input.row.json = baris pertama di { $path } bukan JSON yang valid: { $error }

journal.cli.doctor.unretryable.transcribe.input.row.large = baris pertama di { $path } melebihi batas byte

journal.cli.doctor.unretryable.transcribe.input.row.unavailable = baris pertama di { $path } tidak dapat dipastikan atau melebihi batas byte

journal.cli.doctor.unretryable.transcribe.input.scan.failed = tidak dapat menentukan berapa rekaman yang tidak akan dicoba ulang sendiri oleh jurnal ({ $reason })

journal.cli.doctor.unretryable.transcribe.input.segments.unreadable = gagal menampilkan daftar segmen untuk hari { $day }: { $error }

journal.cli.doctor.usage.argument = usage: { $syntax }{ $line_break }{ $command }: kesalahan: argumen tidak terduga

journal.cli.doctor.usage.formats = usage: { $syntax }{ $line_break }{ $command }: kesalahan: { $json_flag } dan { $jsonl_flag } tidak dapat digunakan bersamaan

journal.cli.doctor.usage.port = usage: { $syntax }{ $line_break }{ $command }: kesalahan: { $port_flag } memerlukan bilangan bulat

journal.cli.doctor.vad.contract = helper { $vad } berjalan tetapi tidak melaporkan kontrak penggunaan stdin tertutup (keluar { $exit_code }): { $stderr }

journal.cli.doctor.vad.executable = tidak dapat menentukan file executable saat ini untuk helper { $vad }: { $error }

journal.cli.doctor.vad.layout = pencarian helper { $vad } berada di luar muatan aplikasi bertanda tangan yang berjalan

journal.cli.doctor.vad.loader = helper { $vad } tidak dapat memuat { $library }

journal.cli.doctor.vad.missing = biner helper { $vad } tidak ada: { $path }

journal.cli.doctor.vad.parent = file executable saat ini tidak memiliki direktori induk untuk pencarian helper { $vad }

journal.cli.doctor.vad.probe.log = probe helper { $vad } gagal: { $error }

journal.cli.doctor.vad.ready = helper { $vad } dapat diluncurkan (kontrak penggunaan stdin tertutup)

journal.cli.doctor.vad.repair.install = instal ulang jurnal, lalu jalankan ulang { $doctor_command }

journal.cli.doctor.vad.repair.install.app = instal ulang aplikasi jurnal, lalu jalankan ulang { $doctor_command }

journal.cli.doctor.vad.repair.restart = mulai ulang jurnal, lalu jalankan ulang { $doctor_command }; jika masih kehabisan waktu, instal ulang jurnal

journal.cli.doctor.vad.repair.restart.app = mulai ulang aplikasi jurnal, lalu jalankan ulang { $doctor_command }; jika masih kehabisan waktu, instal ulang aplikasi jurnal

journal.cli.doctor.vad.spawn = helper { $vad } tidak dapat dijalankan: { $cause }

journal.cli.doctor.vad.timeout = helper { $vad } tidak keluar dalam { $timeout }

journal.cli.doctor.vad.unresolved = tidak dapat me-resolve jalur helper { $vad }: { $cause }

journal.cli.doctor.windows.onnx.helper = helper { $onnx } bukan file yang dideklarasikan dalam muatan aplikasi bertanda tangan

journal.cli.doctor.windows.onnx.member = muatan aplikasi { $onnx } bertanda tangan menolak { $member }: { $error }

journal.cli.doctor.windows.onnx.platform = verifikasi paket { $windows } { $onnx } memerlukan runtime { $windows }

journal.cli.doctor.windows.onnx.verification = tidak dapat memverifikasi muatan aplikasi { $onnx } bertanda tangan: { $error }

journal.cli.doctor.windows.parakeet.executable = tidak dapat menentukan file executable journal yang berjalan: { $error }

journal.cli.doctor.windows.parakeet.layout = file executable journal yang berjalan tidak berada di direktori bin paket: { $path }

journal.cli.doctor.windows.parakeet.member = muatan aplikasi { $parakeet_name } bertanda tangan menolak { $member }: { $error }

journal.cli.doctor.windows.parakeet.parent = file executable journal yang berjalan tidak memiliki direktori induk: { $path }

journal.cli.doctor.windows.parakeet.platform = verifikasi paket { $parakeet_name } Windows memerlukan runtime Windows

journal.cli.doctor.windows.parakeet.root = direktori bin paket tidak memiliki direktori root paket: { $path }

journal.cli.doctor.windows.parakeet.verification = tidak dapat memverifikasi muatan aplikasi { $parakeet_name } bertanda tangan: { $error }

journal.cli.importer.arg.archive.conflict.commands = argumen tidak dikenali: perintah koleksi audio bertentangan

journal.cli.importer.arg.archive.conflict.flags = argumen tidak dikenali: flag koleksi audio bertentangan

journal.cli.importer.arg.archive.identity.scope = --archive-identity hanya valid dengan --audio-archive

journal.cli.importer.arg.archive.identity.sha256 = --archive-identity harus berupa identitas SHA-256

journal.cli.importer.arg.error = solstone journal importer: kesalahan: { $detail }

journal.cli.importer.arg.expected.one = argumen { $argument }: memerlukan satu argumen

journal.cli.importer.arg.facet.scope = --facet hanya valid saat mengimpor satu file audio atau teks, atau untuk impor data tubuh

journal.cli.importer.arg.invalid.int = argumen { $flag }: nilai bilangan bulat tidak valid: '{ $value }'

journal.cli.importer.arg.media.required = argumen berikut wajib diisi: media

journal.cli.importer.arg.offset.limit.scope = argumen tidak dikenali: --offset/--limit hanya valid dengan --audio-archive-members

journal.cli.importer.arg.resume.scope = argumen tidak dikenali: --resume hanya valid dengan --audio-archive

journal.cli.importer.arg.source.zone.scope = argumen tidak dikenali: --source-zone hanya valid dengan --audio-archive

journal.cli.importer.arg.unrecognized = argumen tidak dikenali: { $arguments }

journal.cli.importer.arg.usage = usage: solstone journal importer [-h] [opsi] media [timestamp]

journal.cli.importer.audio.archive.admitted.line1 = koleksi audio { $run_id }: { $members }, { $source_bytes }, { $days }, { $tiles }

journal.cli.importer.audio.archive.changed = koleksi audio berubah setelah pratinjau; lakukan pratinjau lagi

journal.cli.importer.audio.archive.complete.line2 = { $parts } disimpan di { $tiles }; { $pending } menunggu pemrosesan, { $processed } sudah diproses, { $unavailable } tidak tersedia, { $rejected } ditolak

journal.cli.importer.audio.archive.complete.run = { $operation ->
    [new] proses koleksi audio baru: { $run_id }
    [resume] proses koleksi audio dilanjutkan: { $run_id }
   *[unchanged] proses koleksi audio, tidak ada lagi yang perlu disimpan: { $run_id }
}

journal.cli.importer.audio.archive.dry.run.resume = gunakan --audio-archive-status untuk memeriksa proses yang sudah lolos admisi

journal.cli.importer.audio.archive.failed = proses koleksi audio gagal: { $error }

journal.cli.importer.audio.archive.folder.needs.zone = folder memerlukan --source-zone

journal.cli.importer.audio.archive.left.out.count = { $reason }: { $count }

journal.cli.importer.audio.archive.left.out.header = tidak disertakan:

journal.cli.importer.audio.archive.left.out.inline = tidak disertakan: { $counts }

journal.cli.importer.audio.archive.left.out.reason = { $reason ->
    [source_rejected] file tidak dapat digunakan
    [unreadable] file tidak dapat dibaca
    [unsupported] rusak, atau bukan jenis file yang dapat digunakan oleh impor ini
    [changed] file berubah setelah pertama kali dibaca
    [bad_duration] rekaman kosong
    [unsettled_time] waktu mulai tidak diketahui
    [nonexistent_local_time] waktu mulai terlewat akibat perubahan jam
    [conflicting_evidence] waktu mulai saling bertentangan
    [interval_conflict] tumpang tindih dengan rekaman lain
    [held_by_existing_run] sudah ada di proses lain
    [duplicate_member] rekaman yang sama sudah ada di proses ini
    [published_tile] sesuatu sudah tersimpan untuk waktu itu
   *[other] alasan lain
}

journal.cli.importer.audio.archive.members.failed = gagal menampilkan daftar file koleksi audio: { $error }

journal.cli.importer.audio.archive.members.included = disertakan

journal.cli.importer.audio.archive.members.row = { $name } ({ $bytes } byte, { $duration } ms): { $state }

journal.cli.importer.audio.archive.members.summary = file koleksi audio: run_id={ $run_id } offset={ $offset } count={ $count }

journal.cli.importer.audio.archive.preview.line1 = pratinjau koleksi audio: { $members }, { $source_bytes }, { $days }, { $tiles }

journal.cli.importer.audio.archive.progress.saved = { $saved } dari { $total } disimpan ({ $tiles })

journal.cli.importer.audio.archive.span.line = rentang: { $span }

journal.cli.importer.audio.archive.span.none = tidak ada

journal.cli.importer.audio.archive.span.range = { $first } sampai { $last }

journal.cli.importer.audio.archive.status.failed = gagal memeriksa status koleksi audio: { $error }

journal.cli.importer.audio.archive.status.summary = status koleksi audio: run_id={ $run_id } total_parts={ $total_parts } saved_parts={ $saved_parts } saved_tiles={ $saved_tiles } pending_processing={ $pending } processed_parts={ $processed } unavailable_parts={ $unavailable } rejected_parts={ $rejected } save_complete={ $save_complete }

journal.cli.importer.audio.archive.zone.changed = zona waktu berubah setelah pratinjau; lakukan pratinjau lagi

journal.cli.importer.audio.complete = Impor audio umum selesai: { $outcome }

journal.cli.importer.audio.dropped.notice = sebagian dari rekaman ini tidak dapat diimpor: { $ranges } dari awal rekaman. bagian lainnya sudah ada di jurnal Anda, dan mengimpor file ini lagi akan menambahkannya untuk kedua kalinya.

journal.cli.importer.audio.dropped.range = { $start } sampai { $end }

journal.cli.importer.audio.failed = impor audio gagal: { $error }

journal.cli.importer.audio.manifest.failed = impor audio disimpan ke jurnal Anda, tetapi file ini tidak dapat ditandai sudah diimpor, sehingga mengimpornya lagi akan menambahkannya untuk kedua kalinya: { $error }

journal.cli.importer.audio.processing.failed = pemrosesan impor audio gagal: { $segments }

journal.cli.importer.audio.processing.stalled = impor audio masih diproses saat pengimpor berhenti menunggu: { $segments }

journal.cli.importer.audio.runtime.failed = runtime impor audio gagal: { $error }

journal.cli.importer.backends.header = Layanan yang dapat disinkronkan:

journal.cli.importer.blog.by = oleh { $value }

journal.cli.importer.blog.choose = pilih…

journal.cli.importer.blog.clock = saat jam dimundurkan, kemunculan waktu mana yang harus digunakan untuk entri ini?

journal.cli.importer.blog.comments = sertakan komentar beserta penulisnya

journal.cli.importer.blog.conflict = tambahkan juga versi { $value } ini ke jurnal Anda?

journal.cli.importer.blog.current.mood = suasana hati yang tercatat: { $value }

journal.cli.importer.blog.current.music = musik: { $value }

journal.cli.importer.blog.description = masukkan postingan dan komentar dari blog lama ke jurnal Anda

journal.cli.importer.blog.dreamwidth = Dreamwidth

journal.cli.importer.blog.earlier = kemunculan pertama

journal.cli.importer.blog.future = entri bertanggal di masa depan

journal.cli.importer.blog.kept = jurnal Anda menyimpan salinan ekspor blog Anda

journal.cli.importer.blog.later = kemunculan kedua

journal.cli.importer.blog.links = referensi media yang disimpan sebagai tautan: { $value }

journal.cli.importer.blog.livejournal = LiveJournal

journal.cli.importer.blog.missingdate = entri tanpa tanggal yang dapat dipakai

journal.cli.importer.blog.missingid = entri tanpa ID

journal.cli.importer.blog.name = nama blog ini (gunakan nama yang sama untuk ekspor lainnya)

journal.cli.importer.blog.no = tidak

journal.cli.importer.blog.on = balasan untuk postingan { $value }

journal.cli.importer.blog.originals = simpan salinan media yang dilampirkan

journal.cli.importer.blog.orphans = balasan tanpa postingan yang cocok di ekspor ini: { $value }

journal.cli.importer.blog.other = situs blog lain

journal.cli.importer.blog.partial = lanjutkan tanpa item yang tercantum di atas?

journal.cli.importer.blog.platform = dari mana blog ini berasal?

journal.cli.importer.blog.reply = balasan

journal.cli.importer.blog.revised = versi lain dari entri ini

journal.cli.importer.blog.revision = tambahkan versi ini

journal.cli.importer.blog.skip = lewati versi ini

journal.cli.importer.blog.skipped = entri dilewati: { $value }

journal.cli.importer.blog.undated = tanggal balasan tidak diketahui, ditampilkan pada tanggal postingan

journal.cli.importer.blog.unplacedmedia = media tanpa postingan yang cocok

journal.cli.importer.blog.untitled = postingan tanpa judul

journal.cli.importer.blog.yes = ya

journal.cli.importer.blog.zone = zona waktu yang digunakan blog

journal.cli.importer.body.apple.already.ran = impor ini sudah pernah dijalankan, jadi tidak ada yang dimasukkan. mulai impor baru dari kartu Apple Health.

journal.cli.importer.body.apple.card.only = --import-id hanya untuk menyimpan ekspor Apple Health dari kartunya, jadi tidak ada yang dimasukkan.

journal.cli.importer.body.apple.preview.intro = file ini tampak seperti ekspor Apple Health. menyimpannya akan membaca { $head }, dan { $tail }.

journal.cli.importer.body.apple.preview.moves = { $quantity ->
   *[other] menjawab ya dapat memindahkan maksimal { $count } item yang sudah tercantum di faset lain.
}

journal.cli.importer.body.apple.preview.span = rentangnya dari { $first } hingga { $last }: { $workouts }, { $nights } yang disusun dari tahap tidur, { $mindful }, { $readings }, { $daily }, dan { $logged }.

journal.cli.importer.body.apple.reads.daily = total harian seperti langkah dan jarak

journal.cli.importer.body.apple.reads.logged = entri yang dicatat seperti makanan dan gejala

journal.cli.importer.body.apple.reads.mindful = menit kesadaran

journal.cli.importer.body.apple.reads.readings = detak jantung dan pengukuran lainnya

journal.cli.importer.body.apple.reads.sleep = tidur

journal.cli.importer.body.apple.reads.workouts = olahraga

journal.cli.importer.body.apple.unknown.import = --import-id tidak menunjuk ke impor mana pun, jadi tidak ada yang dimasukkan.

journal.cli.importer.body.apple.whole = impor Apple Health selalu membaca seluruh ekspor, jadi tidak menerima --date-from, --date-to, atau --force. tidak ada yang disimpan; jalankan lagi tanpa flag tersebut.

journal.cli.importer.body.apple.wrong.export = impor tersebut tidak memuat ekspor ini, jadi tidak ada yang dimasukkan.

journal.cli.importer.body.days.hidden = { $quantity ->
   *[other] { $count } hari data tubuh disembunyikan di arsip, jadi juga disembunyikan di jurnal ini.
}

journal.cli.importer.body.facet.ask.existing = kelompokkan olahraga, tidur, dan data tubuh lainnya di faset yang Anda beri nama { $facet }?

journal.cli.importer.body.facet.ask.make.body = buat faset data tubuh untuk olahraga, tidur, dan data tubuh lainnya?

journal.cli.importer.body.facet.ask.unmute = faset data tubuh Anda sedang dijeda. aktifkan lagi untuk olahraga, tidur, dan data tubuh lainnya?

journal.cli.importer.body.facet.moves.body = { $quantity ->
   *[other] jawaban ya dapat memindahkan maksimal { $count } item yang sudah tercantum di tampilan aktivitas, dari { $from }.
}

journal.cli.importer.body.facet.moves.strava = { $quantity ->
   *[other] jawaban ya memindahkan { $count } olahraga yang sudah dikelompokkan, dari { $from }.
}

journal.cli.importer.body.facet.no.means.body = jika Anda menjawab tidak, olahraga dan tidur baru tidak dicantumkan di tampilan aktivitas, dan agen yang dibatasi ke beberapa faset tidak akan melihatnya. pencarian dan tampilan data tubuh tetap menampilkannya.

journal.cli.importer.body.facet.no.means.strava = jika Anda menjawab tidak, olahraga baru tidak dicantumkan di tampilan aktivitas, tidak ada orang atau hal yang diambil darinya, dan agen yang dibatasi ke beberapa faset tidak akan melihatnya. pencarian dan tampilan data tubuh tetap menampilkannya.

journal.cli.importer.body.facet.prompt.yn = { $question } [y/n]

journal.cli.importer.body.facet.save.failed = jawaban Anda tidak dapat disimpan: { $error }

journal.cli.importer.body.oura.bad.date = { $flag } memerlukan tanggal seperti 2026-01-31, dan { $text } bukan tanggal yang valid. tidak ada yang dibaca.

journal.cli.importer.body.oura.date.to.needs.from = --date-to memerlukan --date-from sebagai pasangannya. tidak ada yang dibaca.

journal.cli.importer.body.oura.range.future = rentang itu melewati hari ini, dan Oura belum memiliki data di sana. tidak ada yang dibaca.

journal.cli.importer.body.oura.window.conflict = gunakan --window-days atau tanggal, bukan keduanya. tidak ada yang dibaca.

journal.cli.importer.body.oura.window.zero = --window-days memerlukan minimal satu hari. tidak ada yang dibaca.

journal.cli.importer.body.zones.hours = { $quantity ->
   *[other] { $count } jam data { $source } mungkin tampil pada waktu yang salah: disimpan di zona waktu berbeda dari yang disimpan jurnal ini untuk { $source }.
}

journal.cli.importer.body.zones.under.hour = kurang dari satu jam data { $source } mungkin tampil pada waktu yang salah: disimpan di zona waktu berbeda dari yang disimpan jurnal ini untuk { $source }.

journal.cli.importer.connect.available = Layanan yang dapat dihubungkan: oura, plaud

journal.cli.importer.connect.oura.both.required = Oura memerlukan ID klien dan rahasia klien sekaligus, jadi tidak ada yang disimpan.

journal.cli.importer.connect.oura.done = Oura sudah terhubung, dan koneksinya disimpan di pengaturan jurnal ini.

journal.cli.importer.connect.oura.scopes = izin yang diminta: { $scopes }

journal.cli.importer.connect.unknown.backend = Layanan koneksi tidak dikenal: { $backend }

journal.cli.importer.count.attendee = { $quantity ->
   *[other] { $count } peserta unik
}

journal.cli.importer.count.calendar.event = { $quantity ->
   *[other] { $count } acara kalender
}

journal.cli.importer.count.conversation = { $quantity ->
   *[other] { $count } percakapan
}

journal.cli.importer.count.daily.total = { $quantity ->
   *[other] { $count } total harian
}

journal.cli.importer.count.day = { $quantity ->
   *[other] { $count } hari
}

journal.cli.importer.count.entity = { $quantity ->
   *[other] { $count } entitas
}

journal.cli.importer.count.event = { $quantity ->
   *[other] { $count } acara
}

journal.cli.importer.count.facet = { $quantity ->
   *[other] { $count } faset
}

journal.cli.importer.count.logged.entry = { $quantity ->
   *[other] { $count } entri yang dicatat
}

journal.cli.importer.count.member = { $quantity ->
   *[other] { $count } file
}

journal.cli.importer.count.message = { $quantity ->
   *[other] { $count } pesan
}

journal.cli.importer.count.mindful.session = { $quantity ->
   *[other] { $count } sesi kesadaran
}

journal.cli.importer.count.night = { $quantity ->
   *[other] { $count } malam
}

journal.cli.importer.count.part = { $quantity ->
   *[other] { $count } bagian
}

journal.cli.importer.count.pdf.document = { $quantity ->
   *[other] { $count } dokumen
}

journal.cli.importer.count.reading = { $quantity ->
   *[other] { $count } pengukuran
}

journal.cli.importer.count.recording = { $quantity ->
   *[other] { $count } rekaman
}

journal.cli.importer.count.segment = { $quantity ->
   *[other] { $count } segmen
}

journal.cli.importer.count.source.byte = { $quantity ->
   *[other] { $count } byte sumber
}

journal.cli.importer.count.tile = { $quantity ->
   *[other] { $count } blok audio
}

journal.cli.importer.count.total.page = { $quantity ->
   *[other] total { $count } halaman
}

journal.cli.importer.count.warning = { $quantity ->
   *[other] { $count } peringatan
}

journal.cli.importer.count.workout = { $quantity ->
   *[other] { $count } olahraga
}

journal.cli.importer.desktop.exe.no.parent = file executable saat ini tidak memiliki direktori induk

journal.cli.importer.desktop.missing.sibling = file executable sejajar tidak ada: { $path }

journal.cli.importer.embedded.body.refusal = ekspor Apple Health dan data Oura dimasukkan oleh jurnal di komputer, jadi tidak ada yang dimasukkan.

journal.cli.importer.error.apple.inspect = tidak dapat memeriksa ekspor Apple Health; coba lagi dengan ekspor yang valid

journal.cli.importer.error.facet.not.unmuted = "{ $facet }" bukan salah satu faset Anda yang aktif, jadi tidak ada yang diimpor. faset aktif Anda: { $enabled }

journal.cli.importer.error.facet.scope = --facet hanya berlaku untuk file audio, file teks biasa, atau impor data tubuh, jadi tidak ada yang diimpor; impor item ini tanpa flag tersebut

journal.cli.importer.error.facets.unreadable = tidak dapat membaca faset Anda, jadi tidak ada yang diimpor: { $error }

journal.cli.importer.error.no.facet.conflict = argumen --no-facet: tidak diizinkan bersama argumen --facet

journal.cli.importer.error.no.facet.scope = --no-facet hanya berlaku untuk impor data tubuh, jadi tidak ada yang diimpor; impor item ini tanpa flag tersebut

journal.cli.importer.error.preview.failed = tidak dapat mempratinjau impor: { $error }

journal.cli.importer.error.stopped = impor dihentikan

journal.cli.importer.error.timestamp.format = stempel waktu harus dalam format YYYYMMDD_HHMMSS

journal.cli.importer.error.timestamp.format.offset = stempel waktu harus dalam format YYYYMMDD_HHMMSS, atau tanggal dan waktu dengan offset-nya, seperti 2025-11-02T01:30:00-07:00

journal.cli.importer.error.unknown.source = sumber pengimpor tidak dikenal: { $source }

journal.cli.importer.error.zone.changed.preview = zona waktu berubah setelah pratinjau; lakukan pratinjau lagi sebelum mengimpor

journal.cli.importer.facebook.added = item ditambahkan: { $value }

journal.cli.importer.facebook.album = gambar yang ditambahkan ke Facebook

journal.cli.importer.facebook.albumpicturesadded = gambar yang hanya ada di album Anda turut disertakan, masing-masing pada tanggal saat ditambahkan ke Facebook: { $value }

journal.cli.importer.facebook.albumpicturesleft = gambar di album Anda yang tidak disertakan karena jurnal Anda tidak dapat memastikan gambar mana yang juga ada di postingan Anda: { $value }

journal.cli.importer.facebook.already = sudah dimasukkan sebelumnya: { $value }

journal.cli.importer.facebook.archived = postingan Facebook yang diarsipkan

journal.cli.importer.facebook.chatpicturesadded = gambar yang disertakan bersama obrolan Anda: { $value }

journal.cli.importer.facebook.chatpicturesheld = gambar di obrolan yang tidak ditambahkan karena gambar atau pesannya sudah dimasukkan sebelumnya: { $value }

journal.cli.importer.facebook.chatpicturesleft = gambar di obrolan yang tidak disertakan karena jurnal Anda tidak dapat memastikan obrolan atau pesan mana pasangannya: { $value }

journal.cli.importer.facebook.chatpicturesover = gambar yang tidak disertakan karena hanya 20 gambar yang dapat masuk dari setiap lima menit obrolan: { $value }

journal.cli.importer.facebook.chats = obrolan Messenger, tidak dimasukkan: { $value }

journal.cli.importer.facebook.comment = komentar Facebook

journal.cli.importer.facebook.dated = tanggal yang Anda berikan: { $value }

journal.cli.importer.facebook.description = impor postingan, komentar, acara, dan obrolan Messenger dari ekspor Facebook

journal.cli.importer.facebook.edited = disunting sejak pertama kali dimasukkan, dibiarkan seperti semula: { $value }

journal.cli.importer.facebook.event = acara Facebook

journal.cli.importer.facebook.friend = teman Facebook baru

journal.cli.importer.facebook.going = Anda menyatakan akan hadir

journal.cli.importer.facebook.group = grup: { $value }

journal.cli.importer.facebook.groupcomment = komentar grup Facebook

journal.cli.importer.facebook.groupjoin = bergabung dengan grup Facebook

journal.cli.importer.facebook.grouppost = postingan grup Facebook

journal.cli.importer.facebook.held = apakah ini obrolan yang sudah Anda masukkan, atau obrolan lain di ekspor ini? { $value }

journal.cli.importer.facebook.heldchoose = tidak dijawab, tidak disertakan

journal.cli.importer.facebook.heldlater = masih ada obrolan lain untuk ditanyakan kepada Anda, tidak disertakan untuk saat ini: { $value }. impor ekspor ini lagi untuk menjawabnya.

journal.cli.importer.facebook.heldseparate = tidak, obrolan terpisah

journal.cli.importer.facebook.heldthat = ya, obrolan yang sama dengan { $value }

journal.cli.importer.facebook.heldwaiting = obrolan yang tidak disertakan sampai Anda menjawabnya: { $value }

journal.cli.importer.facebook.hosted = Anda menjadi penyelenggara acara ini

journal.cli.importer.facebook.html = ekspor ini berformat HTML. ekspor ulang informasi Anda dan pilih JSON sebagai formatnya.

journal.cli.importer.facebook.inalbum = album: { $value }

journal.cli.importer.facebook.media = gambar, video, dan file suara, tidak dimasukkan: { $value }

journal.cli.importer.facebook.mediaonly = ZIP ini hanya berisi gambar dan video. di tampilan impor, mulai dari ZIP berisi postingan atau obrolan Anda, lalu tambahkan ZIP ini sebelum memulai impor.

journal.cli.importer.facebook.messages = pesan yang akan ditambahkan: { $value }

journal.cli.importer.facebook.messagesadded = pesan ditambahkan: { $value }

journal.cli.importer.facebook.messagesalready = pesan yang sudah dimasukkan sebelumnya: { $value }

journal.cli.importer.facebook.messagesedited = pesan yang disunting sejak pertama kali dimasukkan, dibiarkan seperti semula: { $value }

journal.cli.importer.facebook.messagesundated = pesan yang tidak disertakan karena tidak memiliki tanggal yang dapat digunakan: { $value }

journal.cli.importer.facebook.newchats = obrolan Messenger dengan pesan yang akan ditambahkan: { $value }

journal.cli.importer.facebook.nothing = tidak ada postingan, komentar, acara, atau obrolan yang dapat dimasukkan dari ekspor ini.

journal.cli.importer.facebook.notyours = obrolan tanpa satu pun pesan dari Anda, tidak disertakan: { $value }

journal.cli.importer.facebook.otherpage = postingan Facebook di halaman atau profil lain

journal.cli.importer.facebook.otherpeople = postingan yang ditulis orang lain di lini masa Anda, tidak disertakan: { $value }

journal.cli.importer.facebook.partial = lanjutkan tanpa file yang tidak dapat dibaca

journal.cli.importer.facebook.picturechoice = gambar di postingan dan album Anda

journal.cli.importer.facebook.picturechoicechats = gambar di ekspor ini

journal.cli.importer.facebook.pictures = gambar dan video yang tidak dimasukkan: { $value }

journal.cli.importer.facebook.picturesadded = gambar yang disertakan bersama postingan Anda: { $value }

journal.cli.importer.facebook.pictureselsewhere = gambar yang tidak ditemukan tetapi mungkin ada di ZIP lain dari ekspor ini: { $value }

journal.cli.importer.facebook.picturesheld = gambar yang tidak ditambahkan karena postingannya sudah dimasukkan sebelumnya: { $value }

journal.cli.importer.facebook.picturesinchats = impor salinan kecil gambar dari postingan, album, dan obrolan yang Anda impor

journal.cli.importer.facebook.picturesmissing = gambar yang tidak disertakan karena tidak ditemukan: { $value }

journal.cli.importer.facebook.picturesnone = jangan sertakan

journal.cli.importer.facebook.picturesnoroom = ruang kosong di komputer tempat jurnal Anda berjalan tidak cukup untuk gambar ini. kosongkan sebagian ruang, atau jangan sertakan gambar.

journal.cli.importer.facebook.picturesonposts = impor salinan kecil gambar dari postingan dan album Anda

journal.cli.importer.facebook.picturesover = gambar yang tidak disertakan karena hanya 20 gambar yang dapat masuk dari setiap lima menit postingan: { $value }

journal.cli.importer.facebook.picturesposts = impor salinan kecil

journal.cli.importer.facebook.picturesunusable = gambar yang tidak disertakan karena terlalu besar, beranimasi, atau tidak dapat dibaca: { $value }

journal.cli.importer.facebook.place = tempat: { $value }

journal.cli.importer.facebook.post = postingan Facebook

journal.cli.importer.facebook.reach = seberapa jauh ke belakang obrolan Messenger yang ingin diimpor

journal.cli.importer.facebook.reachall = semuanya

journal.cli.importer.facebook.reachchoose = pilih seberapa jauh ke belakang

journal.cli.importer.facebook.reachfive = 5 tahun terakhir

journal.cli.importer.facebook.reachnone = jangan impor obrolan

journal.cli.importer.facebook.reachone = setahun terakhir

journal.cli.importer.facebook.reachthree = 3 tahun terakhir

journal.cli.importer.facebook.reaction = reaksi Facebook

journal.cli.importer.facebook.reel = reel Facebook

journal.cli.importer.facebook.several = ZIP ini berisi lebih dari satu ekspor Facebook. impor setiap ekspor sebagai ZIP terpisah.

journal.cli.importer.facebook.small = sertakan reaksi, teman baru, dan grup yang Anda ikuti

journal.cli.importer.facebook.smallfound = reaksi, teman baru, dan grup yang diikuti, tidak disertakan: { $value }

journal.cli.importer.facebook.span = tanggal di ekspor ini: { $value }

journal.cli.importer.facebook.story = cerita Facebook

journal.cli.importer.facebook.trash = postingan di tong sampah Facebook Anda, tidak disertakan: { $value }

journal.cli.importer.facebook.twoyou = obrolan tidak disertakan karena dua orang di dalamnya memiliki nama Anda: { $value }

journal.cli.importer.facebook.undated = item yang tidak disertakan karena tidak memiliki tanggal yang dapat digunakan: { $value }

journal.cli.importer.facebook.unnamed = obrolan tanpa nama

journal.cli.importer.facebook.unreadable = tidak dapat membaca file ini: { $value }

journal.cli.importer.facebook.unrecognized = item yang tidak disertakan karena jurnal belum dapat membacanya: { $value }

journal.cli.importer.facebook.unsent = pesan yang pengirimannya dibatalkan, tidak disertakan: { $value }

journal.cli.importer.facebook.upcoming = acara yang belum terjadi, tidak disertakan: { $value }. impor ekspor berikutnya untuk menambahkannya.

journal.cli.importer.facebook.who = nama mana yang merupakan nama Anda di obrolan ini?

journal.cli.importer.facebook.whochoose = pilih nama Anda

journal.cli.importer.facebook.whosure = { $value } (di setiap obrolan)

journal.cli.importer.facebook.with = ditandai: { $value }

journal.cli.importer.facebook.wordless = pesan tanpa teks, seperti gambar dan stiker, tidak disertakan: { $value }

journal.cli.importer.facebook.yourname = nama Anda di obrolan ini: { $value }

journal.cli.importer.force.day.notice = pemberitahuan: file ini bertanggal { $fresh }, dan impor sebelumnya menggunakan { $stored }. impor --force ini akan menggunakan { $planned }. segmen yang ada tidak dipindahkan.

journal.cli.importer.force.pdf.day.notice = pemberitahuan: nama file ini bertanggal { $fresh }, dan impor sebelumnya menggunakan { $stored }. tanggal di dalam PDF sendiri dapat memilih hari yang berbeda. pilih --timestamp untuk menetapkan tanggalnya. segmen yang ada tidak dipindahkan.

journal.cli.importer.generic.text.complete = Impor teks umum selesai: segments={ $segments }

journal.cli.importer.generic.text.untimed.line1 = tidak ditemukan waktu giliran bicara di file ini, sehingga isinya disimpan sebagai satu segmen pada waktu mulai impor, setiap baris sesuai aslinya.

journal.cli.importer.generic.text.untimed.line2 = jika transkrip Anda menandai waktu dengan cara yang belum dapat dibaca jurnal, minta kami menambahkannya: { $url }

journal.cli.importer.help.opt.archive.members = { $indent }Tampilkan daftar file untuk proses koleksi audio (gunakan dengan --offset dan --limit)

journal.cli.importer.help.opt.archive.status = { $indent }Cetak status ringkas untuk proses koleksi audio

journal.cli.importer.help.opt.audio.archive.line1 = { $indent }--audio-archive PATH  Impor folder rekaman Ogg Opus atau manifes JSON

journal.cli.importer.help.opt.audio.archive.line2 = { $indent }Folder: nama file Limitless dan --source-zone diwajibkan.

journal.cli.importer.help.opt.audio.archive.line3 = { $indent }Manifes: { $example }

journal.cli.importer.help.opt.audio.archive.line4 = { $indent }Atau gunakan local_civil dan source_zone untuk waktu sebuah file.

journal.cli.importer.help.opt.audio.archive.line5 = { $indent }Jalur bersifat absolut atau relatif terhadap manifes.

journal.cli.importer.help.opt.audio.archive.line6 = { $indent }Waktu manifes eksplisit diprioritaskan di atas nama file.

journal.cli.importer.help.opt.audio.archive.line7 = { $indent }Mendukung Ogg Opus mono/stereo aliran tunggal; kontainer lain tidak disertakan.

journal.cli.importer.help.opt.audio.archive.line8 = { $indent }Menampilkan ukuran sebelum menyimpan; --dry-run tidak menyimpan apa pun.

journal.cli.importer.help.opt.auto = { $indent }--auto                gunakan stempel waktu yang terdeteksi

journal.cli.importer.help.opt.backends = { $indent }--backends            Tampilkan layanan pengimpor yang dapat disinkronkan

journal.cli.importer.help.opt.confirm.body = { $indent }--confirm-body-save   Konfirmasi bahwa proses ini boleh menyimpan output pengimpor data tubuh yang sensitif

journal.cli.importer.help.opt.debug = { $indent }-d, --debug            Aktifkan log debug

journal.cli.importer.help.opt.deterministic.line1 = { $indent }--deterministic-only  Jika tidak ada tanggal yang dapat dibaca dari file, lewati file (keluar 0)

journal.cli.importer.help.opt.deterministic.line2 = { $indent }alih-alih gagal

journal.cli.importer.help.opt.dry.run = { $indent }--dry-run             Tampilkan yang akan diimpor tanpa menulis ke jurnal

journal.cli.importer.help.opt.facet.line1 = { $indent }--facet FACET         Kelompokkan file audio atau teks ini, atau impor data tubuh ini, di FACET,

journal.cli.importer.help.opt.facet.line2 = { $indent }salah satu faset Anda yang aktif, bukan membiarkan jurnal Anda memilih

journal.cli.importer.help.opt.facet.line3 = { $indent }(untuk impor data tubuh: faset yang diingat, atau tidak ada)

journal.cli.importer.help.opt.force = { $indent }--force               Impor lagi. Segmen sebelumnya dari rekaman tetap ada, sehingga rekaman itu tersimpan dua kali; sumber data tubuh membuat impor terpisah

journal.cli.importer.help.opt.help = { $indent }-h, --help            tampilkan pesan bantuan ini lalu keluar

journal.cli.importer.help.opt.json.line1 = { $indent }--json                Tampilkan hasil sebagai JSON; penyimpanan koleksi audio menampilkan objek progres

journal.cli.importer.help.opt.json.line2 = { $indent }dan hasil akhir, satu objek JSON per baris.

journal.cli.importer.help.opt.limit = { $indent }--limit LIMIT         Jumlah maksimum file yang ditampilkan (default 100, maks 1000)

journal.cli.importer.help.opt.list.importers = { $indent }--list-importers      Tampilkan daftar pengimpor file yang tersedia

journal.cli.importer.help.opt.no.facet.line1 = { $indent }--no-facet            Kelompokkan impor data tubuh ini tanpa faset, apa pun default

journal.cli.importer.help.opt.no.facet.line2 = { $indent }yang diingat

journal.cli.importer.help.opt.offset = { $indent }--offset OFFSET       Offset file awal untuk daftar file

journal.cli.importer.help.opt.resume = { $indent }--resume IMPORT_ID    Isi bagian yang belum disimpan dari rencana koleksi audio yang dibekukan

journal.cli.importer.help.opt.save = { $indent }--save                Dengan --sync: unduh dan impor file baru (default adalah simulasi)

journal.cli.importer.help.opt.source = { $indent }--source SOURCE       Wajib untuk format terklasifikasi (ics, ekspor obrolan, gambar, PDF)

journal.cli.importer.help.opt.source.zone = { $indent }--source-zone IANA    Zona waktu untuk koleksi audio folder atau waktu sipil (mis. America/New_York)

journal.cli.importer.help.opt.timestamp = { $indent }File .txt/.md umum menggunakan ini, atau --auto untuk menggunakan stempel waktu yang terdeteksi (--timestamp YYYYMMDD_HHMMSS, atau tanggal dan waktu dengan offset-nya, seperti 2025-11-02T01:30:00-07:00)

journal.cli.importer.help.opt.verbose = { $indent }-v, --verbose         Aktifkan output mendetail

journal.cli.importer.help.options.header = opsi:

journal.cli.importer.help.positional.header = argumen posisi:

journal.cli.importer.help.positional.media = { $indent }media                 Jalur ke file audio atau teks

journal.cli.importer.help.summary = Impor file media ke jurnal

journal.cli.importer.help.usage = usage: solstone journal importer [-h] [--timestamp TIMESTAMP] [--facet FACET] [--no-facet]

journal.cli.importer.instagram.archived = postingan Instagram yang diarsipkan

journal.cli.importer.instagram.chats = obrolan Instagram yang tidak disertakan: { $value }

journal.cli.importer.instagram.comment = komentar Instagram

journal.cli.importer.instagram.left = file lain di ekspor ini yang tidak dibuka: { $value }

journal.cli.importer.instagram.mediaonly = pilih ZIP berisi aktivitas Instagram Anda dalam format JSON.

journal.cli.importer.instagram.newchats = obrolan Instagram dengan pesan untuk ditambahkan: { $value }

journal.cli.importer.instagram.nothing = tidak ditemukan postingan, cerita, reel, komentar, atau obrolan Instagram. pilih ZIP berisi aktivitas Instagram Anda dalam format JSON.

journal.cli.importer.instagram.omitted = bagian pesan yang tidak disertakan, seperti reaksi atau stiker: { $value }

journal.cli.importer.instagram.picturechoice = gambar di postingan dan cerita Anda

journal.cli.importer.instagram.picturesinchats = impor salinan kecil gambar dari postingan, cerita, dan obrolan yang Anda impor

journal.cli.importer.instagram.picturesonposts = impor salinan kecil gambar dari postingan dan cerita Anda

journal.cli.importer.instagram.post = postingan Instagram

journal.cli.importer.instagram.reach = seberapa jauh ke belakang obrolan Instagram yang ingin diimpor

journal.cli.importer.instagram.reaction = tanda suka Instagram

journal.cli.importer.instagram.reel = reel Instagram

journal.cli.importer.instagram.several = ZIP ini berisi lebih dari satu ekspor Instagram. pilih satu ekspor setiap kali mengimpor.

journal.cli.importer.instagram.small = sertakan tanda suka

journal.cli.importer.instagram.smallfound = tanda suka yang tidak disertakan: { $value }

journal.cli.importer.instagram.story = cerita Instagram

journal.cli.importer.instagram.videos = video dan audio yang tidak disertakan dari postingan, cerita, dan reel: { $value }

journal.cli.importer.keep.added = catatan dan entri ditambahkan: { $value }

journal.cli.importer.keep.additional = detail lain yang ditemukan di catatan ini: { $value }

journal.cli.importer.keep.already = catatan yang sudah ada di jurnal Anda: { $value }

journal.cli.importer.keep.archived = sertakan catatan yang diarsipkan

journal.cli.importer.keep.calendar = untuk memasukkan kalender, pilih impor kalender.

journal.cli.importer.keep.description = impor catatan Google Keep dari ZIP Google Takeout

journal.cli.importer.keep.keep.attachments = simpan salinan lampiran

journal.cli.importer.keep.labels = label di ekspor ini: { $value }

journal.cli.importer.keep.match = bagaimana jurnal harus menambahkan { $value }?

journal.cli.importer.keep.media.failed = tidak dapat membaca { $value }. unggahan Anda masih tersedia.

journal.cli.importer.keep.missing = tidak dapat memasukkan file ini: { $value }

journal.cli.importer.keep.no = tidak

journal.cli.importer.keep.other = folder lain yang tidak disertakan dalam impor ini: { $value }

journal.cli.importer.keep.partial = lanjutkan dengan catatan dan lampiran yang tersedia

journal.cli.importer.keep.pending = impor sebelumnya masih diselesaikan. coba lagi setelah selesai.

journal.cli.importer.keep.product = sertakan Google Keep

journal.cli.importer.keep.retained = file asli lampiran yang disimpan: { $value }

journal.cli.importer.keep.retention = pilihan ini berlaku untuk lampiran di catatan yang disertakan dalam impor ini. jurnal tidak menyertakan file lain di ZIP tersebut.

journal.cli.importer.keep.revision.of = tambahkan sebagai suntingan untuk { $value }

journal.cli.importer.keep.separate = tambahkan sebagai catatan terpisah

journal.cli.importer.keep.stale = impor Anda telah berubah. tinjau ulang sebelum memulai.

journal.cli.importer.keep.trash = sertakan catatan dari tong sampah

journal.cli.importer.keep.untitled = catatan tanpa judul

journal.cli.importer.keep.yes = ya

journal.cli.importer.linkedin.added = item ditambahkan: { $value }

journal.cli.importer.linkedin.already = sudah dimasukkan sebelumnya: { $value }

journal.cli.importer.linkedin.article = artikel LinkedIn

journal.cli.importer.linkedin.articleundated = ekspor tidak menyebutkan kapan ini dipublikasikan

journal.cli.importer.linkedin.badrows = item yang tidak disertakan karena tidak dapat dibaca: { $value }

journal.cli.importer.linkedin.basic = ekspor ini tidak memiliki postingan, komentar, atau reaksi. jika Anda meminta arsip data yang lebih besar, LinkedIn mengirimkannya dalam email kedua, maksimal dua hari kemudian. impor ZIP itu juga, dan hanya yang baru yang ditambahkan.

journal.cli.importer.linkedin.career = profil LinkedIn Anda

journal.cli.importer.linkedin.careernote = yang tercantum di profil Anda pada { $value }, bukan sesuatu yang terjadi hari itu

journal.cli.importer.linkedin.chats = obrolan LinkedIn, tidak dimasukkan: { $value }

journal.cli.importer.linkedin.comment = komentar LinkedIn

journal.cli.importer.linkedin.companyfollow = mengikuti perusahaan di LinkedIn

journal.cli.importer.linkedin.connectedwith = terhubung di LinkedIn dengan { $value }

journal.cli.importer.linkedin.connections = koneksi LinkedIn baru: { $value }

journal.cli.importer.linkedin.course = kursus LinkedIn Learning yang diselesaikan

journal.cli.importer.linkedin.description = impor postingan, komentar, koneksi, acara, dan pesan dari ekspor LinkedIn

journal.cli.importer.linkedin.drafts = draf artikel, tidak disertakan: { $value }

journal.cli.importer.linkedin.edited = disunting sejak pertama kali dimasukkan, dibiarkan seperti semula: { $value }

journal.cli.importer.linkedin.endorsementgiven = dukungan keterampilan LinkedIn yang Anda berikan

journal.cli.importer.linkedin.endorsementreceived = dukungan keterampilan LinkedIn yang Anda terima

journal.cli.importer.linkedin.event = acara LinkedIn

journal.cli.importer.linkedin.eventnote = tercantum di acara LinkedIn Anda. ekspor tidak menyebutkan apakah Anda hadir.

journal.cli.importer.linkedin.facts = di halaman orang, tampilkan kapan Anda terhubung, dan pekerjaan yang dicantumkan LinkedIn jika ada dalam ekspor

journal.cli.importer.linkedin.jobapplication = lamaran pekerjaan LinkedIn

journal.cli.importer.linkedin.jobs = sertakan pekerjaan yang Anda lamar atau simpan

journal.cli.importer.linkedin.jobsfound = pekerjaan yang Anda lamar atau simpan, tidak disertakan: { $value }

journal.cli.importer.linkedin.left = file lain di ekspor ini, tidak dibuka: { $value }

journal.cli.importer.linkedin.listedthen = LinkedIn mencantumkan { $value } per { $day }

journal.cli.importer.linkedin.matched = orang di jurnal Anda dengan nama lengkap yang sama dengan koneksi: { $value }. ini berubah seiring perubahan orang di jurnal Anda.

journal.cli.importer.linkedin.media = gambar atau video yang menyertainya tidak dimasukkan

journal.cli.importer.linkedin.memberfollow = mengikuti di LinkedIn

journal.cli.importer.linkedin.messagedrafts = draf pesan, tidak disertakan: { $value }

journal.cli.importer.linkedin.messagesadded = pesan ditambahkan: { $value }

journal.cli.importer.linkedin.namelessnotes = catatan undangan tidak disertakan karena ekspor tidak menyebutkan catatan itu termasuk obrolan mana: { $value }

journal.cli.importer.linkedin.newchats = obrolan LinkedIn dengan pesan yang akan ditambahkan: { $value }

journal.cli.importer.linkedin.nothing = ini tidak tampak seperti arsip data LinkedIn yang lebih besar. minta arsip tersebut dan impor ZIP-nya.

journal.cli.importer.linkedin.partial = lanjutkan tanpa file yang tidak dapat dibaca

journal.cli.importer.linkedin.post = postingan LinkedIn

journal.cli.importer.linkedin.reach = seberapa jauh ke belakang pesan LinkedIn yang ingin diimpor

journal.cli.importer.linkedin.reaction = reaksi LinkedIn

journal.cli.importer.linkedin.reactioncelebrate = reaksi: rayakan

journal.cli.importer.linkedin.reactioncurious = reaksi: penasaran

journal.cli.importer.linkedin.reactionfunny = reaksi: lucu

journal.cli.importer.linkedin.reactioninsightful = reaksi: bermanfaat

journal.cli.importer.linkedin.reactionlike = reaksi: suka

journal.cli.importer.linkedin.reactionlove = reaksi: cinta

journal.cli.importer.linkedin.reactionsupport = reaksi: dukungan

journal.cli.importer.linkedin.receivedfrom = ditulis tentang Anda oleh { $value }:

journal.cli.importer.linkedin.recommendationgiven = rekomendasi LinkedIn yang Anda tulis

journal.cli.importer.linkedin.recommendationreceived = rekomendasi LinkedIn tentang Anda

journal.cli.importer.linkedin.repost = posting ulang LinkedIn

journal.cli.importer.linkedin.savedjob = pekerjaan LinkedIn yang disimpan

journal.cli.importer.linkedin.sectioncertification = sertifikasi

journal.cli.importer.linkedin.sectioneducation = pendidikan

journal.cli.importer.linkedin.sectionheadline = moto profesional

journal.cli.importer.linkedin.sectionposition = posisi

journal.cli.importer.linkedin.sectionproject = proyek

journal.cli.importer.linkedin.sectionpublication = publikasi

journal.cli.importer.linkedin.sectionskill = keterampilan

journal.cli.importer.linkedin.sectionsummary = ringkasan

journal.cli.importer.linkedin.several = ZIP ini berisi lebih dari satu ekspor LinkedIn. impor setiap ekspor sebagai ZIP terpisah.

journal.cli.importer.linkedin.small = sertakan reaksi, suara jajak pendapat, akun yang diikuti, dukungan, dan kursus yang diselesaikan

journal.cli.importer.linkedin.smallfound = reaksi, suara jajak pendapat, akun yang diikuti, dukungan, dan kursus yang diselesaikan, tidak disertakan: { $value }

journal.cli.importer.linkedin.span = tanggal di ekspor ini: { $value }

journal.cli.importer.linkedin.twoyou = obrolan tidak disertakan karena dua profil di dalamnya mungkin merupakan milik Anda: { $value }

journal.cli.importer.linkedin.undated = item yang tidak disertakan karena tidak memiliki tanggal yang dapat digunakan: { $value }

journal.cli.importer.linkedin.unfollowed = kemudian berhenti diikuti

journal.cli.importer.linkedin.unnamed = koneksi tidak disertakan karena ekspor tidak menyebutkan namanya: { $value }

journal.cli.importer.linkedin.unplaced = postingan, komentar, reaksi, suara, dan posting ulang yang tidak disertakan karena waktunya tidak dapat dipercaya: { $value }

journal.cli.importer.linkedin.unplacedmessages = pesan yang tidak disertakan karena ekspor tidak menyebutkan pesan itu termasuk obrolan mana: { $value }

journal.cli.importer.linkedin.unreadable = tidak dapat membaca file ini: { $value }

journal.cli.importer.linkedin.upcoming = acara yang belum terjadi, tidak disertakan: { $value }. impor ekspor berikutnya untuk menambahkannya.

journal.cli.importer.linkedin.vote = suara jajak pendapat LinkedIn

journal.cli.importer.list.desc.apple.health = Pratinjau data export.xml Apple Health tanpa menulis ke jurnal

journal.cli.importer.list.desc.apple.journal = entri dari ekspor Apple Journal

journal.cli.importer.list.desc.chatgpt = Impor percakapan dari ekspor ChatGPT

journal.cli.importer.list.desc.claude = Impor percakapan dari ekspor obrolan Claude

journal.cli.importer.list.desc.day.one = entri dan lampiran dari ekspor { $slot1 } { $slot2 }

journal.cli.importer.list.desc.daylio = suasana hati, aktivitas, dan catatan dari ekspor { $slot1 } { $slot2 }

journal.cli.importer.list.desc.document = Impor dokumen dengan ekstraksi teks dan raster oleh proses pekerja

journal.cli.importer.list.desc.evernote = Catatan dari ekspor Evernote

journal.cli.importer.list.desc.gemini = Impor percakapan dari ekspor Gemini atau Bard dari Google Takeout

journal.cli.importer.list.desc.ics = Impor acara dari file kalender ICS atau ZIP ekspor Google Calendar

journal.cli.importer.list.desc.image = Impor satu gambar dan deskripsikan isinya dengan pengenalan visual

journal.cli.importer.list.desc.journal.archive = Gabungkan ekspor jurnal ke dalam jurnal saat ini

journal.cli.importer.list.desc.oura = Pratinjau dokumen JSON Oura API v2 (data uji sintetis; alur penyimpanan adalah tahap berikutnya yang dibatasi)

journal.cli.importer.list.desc.strava = Olahraga dari unduhan Strava (hanya activities.csv yang dibaca)

journal.cli.importer.list.header = Pengimpor file:

journal.cli.importer.mem.absent = file yang ditautkan catatan Anda tetapi tidak ada di ZIP: { $value }

journal.cli.importer.mem.added = catatan ditambahkan: { $value }

journal.cli.importer.mem.already = catatan yang sudah ada di jurnal Anda: { $value }

journal.cli.importer.mem.collections = koleksi: { $value }

journal.cli.importer.mem.description = impor catatan dan gambar dari ekspor Mem

journal.cli.importer.mem.files = file lain yang tidak disertakan: { $value }

journal.cli.importer.mem.incomplete = Mem tidak dapat menyertakan semuanya dalam ekspor ini. jika ZIP memiliki export-report.md, file itu mencantumkan yang tidak ada.

journal.cli.importer.mem.linked = dari file tertaut { $value }:

journal.cli.importer.mem.nothing = ini tidak tampak seperti ZIP yang dibuat Mem saat Anda mengekspor ke komputer Anda. di Mem, mulai ekspor baru, pilih "My Computer", dan impor ZIP itu apa adanya.

journal.cli.importer.mem.recordings = rekaman audio dan video yang tidak disertakan: { $value }

journal.cli.importer.mem.span = tanggal catatan ini: { $value }

journal.cli.importer.mem.texts = file teks yang tidak ditautkan catatan mana pun, tidak disertakan: { $value }

journal.cli.importer.mem.undated = catatan yang tidak disertakan karena tidak memiliki tanggal yang dapat digunakan: { $value }

journal.cli.importer.mem.unread = catatan yang tidak disertakan karena tidak dapat dibaca: { $value }

journal.cli.importer.mem.untitled = catatan tanpa judul

journal.cli.importer.notes.folder.retired = mengimpor folder catatan sudah dihentikan; vault Obsidian masuk ke jurnal Anda saat Anda mengaktifkannya di aplikasi solstone di komputer tempat vault tersebut berada

journal.cli.importer.oura.app.needed = jurnal ini belum terhubung ke aplikasi yang Anda daftarkan di Oura. daftarkan satu aplikasi, lalu jalankan `solstone journal importer --connect oura` di terminal dan tempel ID klien dan rahasia kliennya. cara: { $how }

journal.cli.importer.oura.app.prompt.client.id = ID klien:

journal.cli.importer.oura.app.prompt.client.secret = rahasia klien:

journal.cli.importer.oura.app.prompt.intro = jurnal ini belum terhubung ke aplikasi yang Anda daftarkan di Oura. untuk menghubungkannya:

journal.cli.importer.oura.app.prompt.note = keduanya disimpan di pengaturan jurnal ini dan digunakan hanya untuk terhubung ke Oura. tidak ada yang disimpan sampai Oura menyetujui. cara: { $how }

journal.cli.importer.oura.app.prompt.step1 = { $indent }1. masuk di https://developer.ouraring.com dan buat aplikasi

journal.cli.importer.oura.app.prompt.step2 = { $indent }2. tambahkan URI pengalihan http://localhost:8765/callback

journal.cli.importer.oura.app.prompt.step3 = { $indent }3. tempel ID klien dan rahasia klien aplikasi di bawah ini

journal.cli.importer.oura.connect.failed.browser = browser tidak dapat dibuka di sini. jalankan ini di komputer jurnal, bukan melalui sesi jarak jauh.

journal.cli.importer.oura.connect.failed.callback = proses masuk Oura kembali ke komputer ini di port 8765, dan proses lain sedang menggunakannya. tutup proses tersebut lalu jalankan lagi.

journal.cli.importer.oura.connect.failed.declined = Oura tidak terhubung, jadi tidak ada yang disimpan.

journal.cli.importer.oura.connect.failed.exchange = Oura tidak menerima koneksi, jadi tidak ada yang disimpan. periksa rahasia klien di halaman aplikasi Anda di Oura lalu jalankan lagi.

journal.cli.importer.oura.connect.failed.timeout = proses masuk Oura tidak selesai dalam lima menit, jadi tidak ada yang disimpan. jalankan lagi untuk mencoba ulang.

journal.cli.importer.plaud.begin.invalid.redirect = URI pengalihan callback Plaud tidak valid

journal.cli.importer.plaud.begin.loopback.bind = tidak dapat melakukan binding listener callback loopback

journal.cli.importer.plaud.begin.random.failed = gagal membuat pengenal masuk

journal.cli.importer.plaud.connect.detail.busy = proses masuk atau sinkronisasi lain sedang berjalan

journal.cli.importer.plaud.connect.detail.callback.invalid = alamat masuk tidak valid

journal.cli.importer.plaud.connect.detail.cancelled = proses masuk dibatalkan

journal.cli.importer.plaud.connect.detail.denied = proses masuk tidak disetujui

journal.cli.importer.plaud.connect.detail.exchange.failed = tidak dapat menyelesaikan proses masuk

journal.cli.importer.plaud.connect.detail.expired = upaya masuk kehabisan waktu

journal.cli.importer.plaud.connect.detail.storage = tidak dapat menyimpan akses masuk di jurnal ini

journal.cli.importer.plaud.connect.done = { $provider } sudah terhubung, dan akses masuk Anda disimpan di jurnal ini.

journal.cli.importer.plaud.connect.done.account = { $provider } sudah terhubung sebagai { $account }, dan akses masuk Anda disimpan di jurnal ini.

journal.cli.importer.plaud.connect.failed = tidak dapat menghubungkan { $provider }: { $detail }

journal.cli.importer.plaud.connect.next = jalankan { $command } untuk memasukkan rekaman sekarang, atau aktifkan sinkronisasi per jam di pengaturan.

journal.cli.importer.plaud.connect.open = buka tautan ini untuk masuk dengan { $provider }:

journal.cli.importer.plaud.connect.retry.url = itu bukan alamat masuk dari { $provider }. tempel alamat lengkap dari bilah alamat browser Anda, atau selesaikan di browser.

journal.cli.importer.plaud.connect.waiting = menunggu { $provider } menyelesaikan proses masuk. jika browser Anda berada di perangkat lain, tempel alamat akhir dari bilah alamat browser dan tekan enter:

journal.cli.importer.plaud.failure.audio.not.ready = tautan unduhan audio belum siap; akan mencoba lagi pada sinkronisasi berikutnya

journal.cli.importer.plaud.failure.catalogue = katalog gagal

journal.cli.importer.plaud.failure.download = unduhan gagal

journal.cli.importer.plaud.failure.manifest = pencocokan impor gagal

journal.cli.importer.plaud.failure.pipeline = impor gagal

journal.cli.importer.plaud.failure.temporary.url = gagal mendapatkan URL unduhan

journal.cli.importer.plaud.failure.token.refused = akses masuk kedaluwarsa atau dicabut; masuk kembali di pengaturan

journal.cli.importer.plaud.preview.complete = Pratinjau sinkronisasi Plaud selesai: files={ $files }

journal.cli.importer.plaud.sync.busy = jurnal Anda sedang memeriksa { $provider }. coba lagi setelah selesai.

journal.cli.importer.plaud.sync.missing.credential = kredensial Plaud belum dikonfigurasi

journal.cli.importer.plaud.sync.operation = Plaud { $detail }

journal.cli.importer.plaud.sync.state.failed = gagal memproses status sinkronisasi Plaud: { $message }

journal.cli.importer.preview.chatgpt = { $messages } dari ekspor ChatGPT

journal.cli.importer.preview.claude = { $messages } dari ekspor obrolan Claude

journal.cli.importer.preview.document.counts = { $documents }, { $pages }

journal.cli.importer.preview.document.none = Tidak ada dokumen ditemukan

journal.cli.importer.preview.document.unreadable = { $documents }, { $pages }; { $unreadable } tidak dapat dibaca ({ $failures })

journal.cli.importer.preview.gemini = { $messages } dari ekspor Gemini

journal.cli.importer.preview.ics.counts = { $events }, { $attendees }

journal.cli.importer.preview.ics.no.events = Tidak ada acara ditemukan di data ICS

journal.cli.importer.preview.ics.none = Tidak ada data ICS ditemukan

journal.cli.importer.preview.image.one = 1 gambar ({ $format }, { $width }×{ $height })

journal.cli.importer.registry.archive.error.and.record.failed = impor { $source } gagal: { $error }; gagal mencatat upaya: { $record_error }

journal.cli.importer.registry.archive.missing.facts = impor { $source } gagal: fakta upaya tidak ada untuk { $attempt }

journal.cli.importer.registry.archive.missing.provenance = impor { $source } gagal: asal-usul tidak ada untuk upaya { $attempt }

journal.cli.importer.registry.archive.record.attempt.failed = impor { $source } gagal: gagal mencatat upaya: { $error }

journal.cli.importer.registry.archive.record.completed.failed = impor { $source } gagal: gagal mencatat upaya selesai: { $error }

journal.cli.importer.registry.archive.record.merge.failed = impor { $source } gagal: gagal mencatat hasil penggabungan: { $error }

journal.cli.importer.registry.attempt.superseded = impor { $source } gagal: upaya { $import_id }:{ $generation } sudah digantikan

journal.cli.importer.registry.evernote.attachments.failed = Impor Evernote gagal. { $error }

journal.cli.importer.registry.found.nothing = impor { $source } gagal: tidak ditemukan apa pun untuk diimpor

journal.cli.importer.registry.gemini.folder.unreadable = Impor Gemini gagal. tidak dapat membaca folder ekspor yang tersimpan.

journal.cli.importer.registry.originals.choice.unreadable = tidak dapat membaca pilihan simpan file asli. buka kembali impor untuk mencoba lagi.

journal.cli.importer.registry.originals.cleanup.failed = disimpan ke jurnal Anda. tidak dapat menghapus salinan tambahan.

journal.cli.importer.registry.originals.keep.failed = tidak dapat menyimpan salinan file asli. coba lagi.

journal.cli.importer.registry.preview.failed = pratinjau impor gagal: { $error }

journal.cli.importer.registry.strava.discard.failed = tidak dapat membuang unduhan Strava yang disiapkan: { $error }

journal.cli.importer.registry.strava.filing.failed = impor { $source } gagal: olahraga tidak dapat dikelompokkan: { $error }

journal.cli.importer.registry.strava.release.failed = olahraga yang ditempatkan pada waktu yang salah tidak dapat dilepaskan

journal.cli.importer.registry.summary.image = 1 gambar diimpor

journal.cli.importer.registry.summary.pdf = { $documents } diimpor

journal.cli.importer.registry.unconfirmed = impor { $source } disimpan ke jurnal Anda, tetapi tidak dapat memastikan item sudah siap dicari; jalankan lagi

journal.cli.importer.size.listed.moves = { $quantity ->
   *[other] { $count } olahraga yang sudah tercantum di tampilan aktivitas akan dipindahkan ke faset impor ini dari { $from }
}

journal.cli.importer.size.recordings.across = { $recordings } dalam { $days }

journal.cli.importer.size.skipped = { $count } dilewati

journal.cli.importer.skipped.already = Impor dilewati: file ini sudah pernah diimpor; gunakan --force untuk mengimpornya lagi

journal.cli.importer.skipped.confirm.date = Impor dilewati: tanggal file perlu dikonfirmasi; jalankan ulang dengan --timestamp atau --auto

journal.cli.importer.skipped.no.date = Impor dilewati: tidak ada tanggal yang dapat dibaca dari file; tentukan dengan --timestamp YYYYMMDD_HHMMSS

journal.cli.importer.source.archive.already.present = impor { $source } tidak menggabungkan apa pun: konten arsip sudah ada

journal.cli.importer.source.archive.complete = impor { $source } selesai: segments_copied={ $segments_copied } imports_copied={ $imports_copied } entities_created={ $entities_created } entities_merged={ $entities_merged } facets_created={ $facets_created } facets_merged={ $facets_merged }

journal.cli.importer.source.archive.incomplete = impor { $source } tidak lengkap: { $detail }

journal.cli.importer.source.complete = impor { $source } selesai: entries_written={ $entries } files_created={ $files } errors={ $errors } summary={ $summary }

journal.cli.importer.source.failed = impor { $source } gagal: { $detail }

journal.cli.importer.source.preview = pratinjau { $source }: date_range={ $start }..{ $end } items={ $items } entities={ $entities } summary={ $summary }

journal.cli.importer.summary.archive = ekspor jurnal: { $days }, { $entities }, { $facets } ({ $warnings })

journal.cli.importer.summary.conversations = { $messages } diimpor dari { $conversations } dalam { $days }

journal.cli.importer.summary.document = { $documents } diimpor dalam { $days } ke { $segments }

journal.cli.importer.summary.ics.base = { $events } diimpor dalam { $days }

journal.cli.importer.summary.ics.over.limit = ; { $count } tidak dicantumkan menurut hari kejadiannya, melewati batas { $limit } tanggal yang dicantumkan satu impor

journal.cli.importer.summary.ics.reason.invalid = { $count } tidak dapat dibaca

journal.cli.importer.summary.ics.reason.no.change = { $count } tanpa waktu perubahan

journal.cli.importer.summary.ics.reason.unknown.zone = { $count } di zona waktu tidak dikenal

journal.cli.importer.summary.ics.skipped = ; { $skipped } tidak dicantumkan menurut hari kejadiannya ({ $reasons })

journal.cli.importer.summary.ics.truncated.series = { $quantity ->
   *[other] ; { $count } rangkaian berulang hanya dicantumkan untuk { $limit } tanggal terakhirnya
}

journal.cli.importer.summary.ics.unexpandable.series = { $quantity ->
   *[other] ; { $count } rangkaian berulang hanya dicantumkan untuk tanggal pertamanya
}

journal.cli.importer.summary.image.none = Tidak ada gambar yang dapat dibaca ditemukan

journal.cli.importer.sync.available = Layanan yang tersedia: { $backends }

journal.cli.importer.sync.complete = sinkronisasi { $backend } selesai: saved={ $saved } errors={ $errors }

journal.cli.importer.sync.unknown.backend = Layanan sinkronisasi tidak dikenal: { $backend }

journal.cli.importer.telegram.actions = pemberitahuan dari Telegram, seperti seseorang bergabung ke grup, yang tidak disertakan: { $value }

journal.cli.importer.telegram.edits = saat pesan yang sama memiliki kata-kata yang berbeda, jurnal Anda mempertahankan kedua versinya.

journal.cli.importer.telegram.extra = detail lain yang tidak dikenali jurnal Anda: { $value }

journal.cli.importer.telegram.format = di Telegram Desktop, ekspor obrolan Anda dalam format JSON. pilih result.json, atau kompres folder ekspor menjadi ZIP lalu pilih ZIP tersebut untuk menyertakan gambar.

journal.cli.importer.telegram.limits = Telegram tidak menyertakan obrolan rahasia. beberapa grup dan channel mungkin hanya menampilkan pesan Anda.

journal.cli.importer.telegram.local = pesan tanpa zona waktu, diberi tanggal menggunakan zona waktu jurnal Anda: { $value }

journal.cli.importer.telegram.loose = untuk menyertakan gambar, kompres folder yang berisi result.json menjadi ZIP lalu pilih ZIP tersebut.

journal.cli.importer.telegram.media = video, pesan suara, stiker, dan file lain yang tidak disertakan: { $value }

journal.cli.importer.telegram.missingowner = file ini tidak memiliki pengirim yang dapat Anda pilih sebagai diri Anda sendiri. coba ekspor obrolan Anda beserta informasi akun Anda.

journal.cli.importer.telegram.omitted = gambar yang dipilih untuk tidak disertakan: { $value }

journal.cli.importer.telegram.oneside = grup dan channel yang hanya menampilkan pesan Anda di file ini: { $value }

journal.cli.importer.telegram.other = bagian dan file lain yang tidak disertakan: { $value }

journal.cli.importer.telegram.outside = pesan di luar rentang tanggal yang Anda impor: { $value }

journal.cli.importer.telegram.pictures = impor salinan kecil gambar di obrolan ini

journal.cli.importer.telegram.reach = seberapa jauh ke belakang obrolan Telegram yang ingin diimpor

journal.cli.importer.telegram.reactions = pesan yang reaksinya tidak akan tampil di teks: { $value }

journal.cli.importer.telegram.unread = obrolan atau pesan yang tidak dapat dibaca jurnal Anda: { $value }

journal.cli.importer.telegram.unwritten = obrolan yang tidak disertakan karena tidak ada pesan dari Anda di file ini atau impor sebelumnya: { $value }

journal.cli.importer.text.failed = impor teks gagal: { $error }

journal.cli.importer.text.unconfirmed = impor teks disimpan ke jurnal Anda, tetapi tidak dapat memastikan item sudah siap dicari; jalankan lagi

journal.cli.importer.tiktok.activity = komentar dan tautan untuk ditambahkan: { $value }

journal.cli.importer.tiktok.chats = obrolan TikTok yang tidak disertakan: { $value }

journal.cli.importer.tiktok.comment = komentar Anda

journal.cli.importer.tiktok.favorites = impor tautan ke favorit Anda: { $value }

journal.cli.importer.tiktok.fields = kolom yang tidak disertakan jurnal Anda: { $value }

journal.cli.importer.tiktok.files = file lain yang tidak disertakan, termasuk gambar dan video, jika ada: { $value }

journal.cli.importer.tiktok.json = pilih file JSON dari TikTok atau ZIP yang memuatnya. jika Anda memiliki file teks, minta data Anda lagi dari TikTok lalu pilih JSON.

journal.cli.importer.tiktok.liked = video yang Anda sukai

journal.cli.importer.tiktok.likes = impor tautan ke video yang Anda sukai: { $value }

journal.cli.importer.tiktok.newchats = obrolan TikTok dengan pesan untuk ditambahkan: { $value }

journal.cli.importer.tiktok.outside = entri setelah hari ini, tidak disertakan: { $value }

journal.cli.importer.tiktok.post = video yang Anda posting

journal.cli.importer.tiktok.reach = seberapa jauh ke belakang obrolan TikTok yang ingin diimpor

journal.cli.importer.tiktok.saved = favorit

journal.cli.importer.tiktok.sections = bagian yang tidak disertakan jurnal Anda: { $value }

journal.cli.importer.tiktok.several = ZIP ini berisi lebih dari satu ekspor TikTok. pilih satu file JSON setiap kali mengimpor.

journal.cli.importer.tiktok.unreadable = entri yang tidak dapat dibaca jurnal Anda: { $value }

journal.cli.importer.tiktok.watch = impor riwayat tontonan Anda: { $value }

journal.cli.importer.tiktok.watched = video yang Anda tonton

journal.cli.importer.tiktok.zone = beberapa waktu tidak memiliki zona waktu. jurnal Anda memperlakukannya sebagai UTC, jadi beberapa entri mungkin jatuh pada tanggal yang berbeda.

journal.cli.importer.timestamp.confirm = stempel waktu terdeteksi { $timestamp }; jalankan ulang dengan --timestamp { $timestamp } atau --auto

journal.cli.importer.whatsapp.dates = bagaimana tanggal ditulis di obrolan ini?

journal.cli.importer.whatsapp.held = apakah Anda pernah mengimpor obrolan ini ke jurnal Anda sebelumnya? { $value }

journal.cli.importer.whatsapp.invalid = pilih satu obrolan yang diekspor dari WhatsApp sebagai file teks atau ZIP berisi satu obrolan.

journal.cli.importer.whatsapp.legacy = apakah ini obrolan yang sama dengan yang Anda impor sebagai teks? jika ya, pesan yang cocok akan tetap berada di tempatnya, tanpa waktu kirim aslinya.

journal.cli.importer.whatsapp.mixed = sebagian tanggal menempatkan hari di depan, sebagian lagi bulan. pilih satu urutan untuk semua tanggal. pesan dengan tanggal yang tidak sesuai urutan itu tidak akan disertakan.

journal.cli.importer.whatsapp.notices = pemberitahuan obrolan yang tidak disertakan: { $value }

journal.cli.importer.whatsapp.omitted = pesan dengan media yang tidak ada dalam ekspor: { $value }

journal.cli.importer.whatsapp.partial = hanya pesan dalam file ini yang dapat masuk. pesan yang lebih lama mungkin tidak ada.

journal.cli.importer.whatsapp.photos = gambar yang disertakan bersama obrolan ini: { $value }

journal.cli.importer.whatsapp.skipped = pesan di luar tanggal yang Anda pilih atau setelah hari ini: { $value }

journal.cli.importer.whatsapp.untimed = pesan yang sudah ada di jurnal Anda tanpa waktu kirim aslinya: { $value }

journal.cli.importer.whatsapp.who = nama mana yang merupakan nama Anda di obrolan ini?

journal.cli.importer.whatsapp.zone = file ini tidak memiliki zona waktu. jurnal Anda akan menggunakan { $value }.

journal.cli.maintenance.backup.erase = penghapusan permanen cadangan: { $state } { $removed_field }{ $removed } { $shared_field }{ $shared } { $staying_field }{ $staying } { $unreached_field }{ $unreached } { $pending_field }{ $pending }

journal.cli.maintenance.backup.erase.error.detail = penghapusan permanen cadangan: kesalahan { $reason_field }{ $reason } { $detail_field }{ $detail }

journal.cli.maintenance.backup.erase.reason = penghapusan permanen cadangan: { $state } { $removed_field }{ $removed } { $shared_field }{ $shared } { $staying_field }{ $staying } { $unreached_field }{ $unreached } { $pending_field }{ $pending } { $reason_field }{ $reason }

journal.cli.maintenance.backup.error = pencadangan: kesalahan { $reason_field }{ $reason }

journal.cli.maintenance.backup.error.detail = pencadangan: kesalahan { $reason_field }{ $reason } { $detail_field }{ $detail }

journal.cli.maintenance.backup.ok = pencadangan: OK { $field }{ $snapshot }

journal.cli.maintenance.backup.paused = pencadangan: dilewati. pencadangan dijeda, jadi tidak ada yang dijalankan. jalankan `{ $resume }` untuk memulainya lagi.

journal.cli.maintenance.backup.prune.error = pemangkasan cadangan: kesalahan { $reason_field }{ $reason }

journal.cli.maintenance.backup.prune.error.detail = pemangkasan cadangan: kesalahan { $reason_field }{ $reason } { $detail_field }{ $detail }

journal.cli.maintenance.backup.prune.ok = pemangkasan cadangan: OK

journal.cli.maintenance.backup.prune.paused = pemangkasan cadangan: dilewati. pencadangan dijeda, jadi tidak ada yang dijalankan. jalankan `{ $resume }` untuk memulainya lagi.

journal.cli.maintenance.backup.prune.skipped = pemangkasan cadangan: dilewati

journal.cli.maintenance.backup.prune.skipped.reason = pemangkasan cadangan: dilewati { $reason_field }{ $reason }

journal.cli.maintenance.backup.skipped = pencadangan: dilewati

journal.cli.maintenance.backup.taken.over = pencadangan: salinan lain jurnal Anda mengambil alih cadangan terenkripsi, jadi pencadangan nonaktif di sini. minta bantuan sebelum Anda menyiapkan pencadangan lagi: { $support_link }

journal.cli.maintenance.backup.unavailable = layanan pemeliharaan cadangan tidak tersedia.

journal.cli.maintenance.backup.usage.offload = usage: { $command } { $id }{ $options }{ $line_break }{ $command } { $id }: kesalahan: argumen tidak dikenali: { $args }

journal.cli.maintenance.backup.usage.routine = usage: { $command } { $id }{ $options }{ $line_break }{ $command } { $id }: kesalahan: argumen tidak dikenali: { $args }

journal.cli.maintenance.backup.verify.error = verifikasi cadangan: kesalahan { $reason_field }{ $reason }

journal.cli.maintenance.backup.verify.error.detail = verifikasi cadangan: kesalahan { $reason_field }{ $reason } { $detail_field }{ $detail }

journal.cli.maintenance.backup.verify.ok = verifikasi cadangan: OK { $field }{ $subset }

journal.cli.maintenance.backup.verify.paused = verifikasi cadangan: dilewati. pencadangan dijeda, jadi tidak ada yang dijalankan. jalankan `{ $resume }` untuk memulainya lagi.

journal.cli.maintenance.backup.verify.skipped = verifikasi cadangan: dilewati

journal.cli.maintenance.description.backup.erase = hapus juga dari cadangan Anda apa yang sudah Anda hapus permanen, saat Anda memilihnya.

journal.cli.maintenance.description.backup.offload = kosongkan ruang dari media mentah yang sudah diverifikasi setelah pencadangan.

journal.cli.maintenance.description.backup.prune = terapkan kebijakan retensi cadangan terenkripsi.

journal.cli.maintenance.description.backup.run = jalankan pencadangan terenkripsi.

journal.cli.maintenance.description.backup.verify = verifikasi pembacaan ulang cadangan terenkripsi.

journal.cli.maintenance.description.faces.backfill = segarkan saran foto profil dari rapat, termasuk rapat sebelumnya.

journal.cli.maintenance.description.health.mark.raw = tampilkan daftar media asli yang siap dihapus.

journal.cli.maintenance.description.health.prune.logs = pangkas log operasional lama.

journal.cli.maintenance.description.retention.owner.voice.originals = selesaikan penghapusan audio asli dari rekaman terbaru yang diproses dengan "jangan sertakan suara lain" aktif.

journal.cli.maintenance.description.speakers.backfill.labels = beri label pembicara, tanpa model, pada audio yang belum memiliki label pembicara.

journal.cli.maintenance.description.speakers.backfill.pool = perbarui daftar suara dari audio yang sudah ditranskripsi, lalu cari suara Anda.

journal.cli.maintenance.description.speakers.candidate.pair.suggestions = temukan pasangan suara yang mungkin orang yang sama, untuk tampilan saran.

journal.cli.maintenance.description.speakers.consolidate.pool = gabungkan suara tanpa nama yang terdengar seperti orang yang sama.

journal.cli.maintenance.description.speakers.discover.voices = Segarkan cache penemuan suara berulang.

journal.cli.maintenance.description.speakers.name.variants = Temukan varian nama pembicara untuk Saran.

journal.cli.maintenance.description.trash.erase = selesaikan langkah tong sampah yang terputus saat berhenti dan hapus permanen item yang sudah melewati masa tunggunya.

journal.cli.maintenance.face.generation = generasi pemrosesan wajah yang tertinggal tidak lolos admisi

journal.cli.maintenance.face.log.cache = cache pemindaian pemrosesan wajah yang tertinggal tidak disimpan: { $detail }

journal.cli.maintenance.face.log.deferred = pemulihan partisipasi wajah ditunda: { $detail }

journal.cli.maintenance.face.log.failed = pemrosesan wajah yang tertinggal gagal: { $detail }

journal.cli.maintenance.face.priority = prioritas riwayat wajah tidak tersedia: { $error }

journal.cli.maintenance.face.reconciliation = rekonsiliasi wajah: { $error }

journal.cli.maintenance.health.config.days = { $field } harus berupa bilangan bulat positif

journal.cli.maintenance.health.config.enabled = { $field } harus berupa boolean

journal.cli.maintenance.health.keep = { $routine }: pengaturan retensi Anda menyimpan semua media asli.

journal.cli.maintenance.health.mark.entry = { $indent }{ $id }: { $reason }

journal.cli.maintenance.health.mark.refused = { $routine }: beberapa item tidak dapat dicantumkan:

journal.cli.maintenance.health.mark.summary = { $routine }: item baru: { $new }.{ $line_break }  total saat ini: { $total }.

journal.cli.maintenance.health.mark.unavailable = { $routine }: tidak dapat membuat daftar: { $error }

journal.cli.maintenance.health.prune.args.integer = usage: { $command } { $syntax }{ $line_break }{ $command }: kesalahan: argumen { $flag }: nilai bilangan bulat tidak valid: '{ $value }'

journal.cli.maintenance.health.prune.args.missing = usage: { $command } { $syntax }{ $line_break }{ $command }: kesalahan: argumen { $flag }: memerlukan satu argumen

journal.cli.maintenance.health.prune.args.positive = { $routine }: { $flag } harus berupa bilangan bulat positif

journal.cli.maintenance.health.prune.args.unexpected = usage: { $command } { $syntax }{ $line_break }{ $command }: kesalahan: argumen tidak dikenali: { $value }

journal.cli.maintenance.health.prune.class = { $files_quantity ->
   *[other] { $dirs_quantity ->
       *[other] { $indent }{ $class }: { $files } file, { $dirs } direktori cache, { $bytes }
    }
}

journal.cli.maintenance.health.prune.disabled = { $routine }: nonaktif

journal.cli.maintenance.health.prune.halted = { $routine }: { $message }

journal.cli.maintenance.health.prune.missing = direktori jurnal tidak tersedia

journal.cli.maintenance.health.prune.preview = { $files_quantity ->
   *[other] { $dirs_quantity ->
       *[other] { $routine }: akan memangkas { $files } file log operasional, { $dirs } direktori cache, { $bytes } { $cutoff_field }{ $cutoff }
    }
}

journal.cli.maintenance.health.prune.queue = log telah dihapus, tetapi pembaruan pencariannya tidak dapat dimasukkan ke antrean: { $error }

journal.cli.maintenance.health.prune.refused = { $routine }: beberapa log tidak dapat dipangkas: { $summary }

journal.cli.maintenance.health.prune.refused.unnamed = { $routine }: beberapa log tidak dapat dipangkas: alat retensi menolak tanpa menyebutkan entri.

journal.cli.maintenance.health.prune.result = { $files_quantity ->
   *[other] { $dirs_quantity ->
       *[other] { $routine }: { $files } file log operasional, { $dirs } direktori cache, { $bytes } dipangkas { $cutoff_field }{ $cutoff }
    }
}

journal.cli.maintenance.health.prune.unavailable = { $routine }: tidak dapat memangkas log: { $error }

journal.cli.maintenance.health.prune.undateable = { $indent }kesalahan: tanggal retensi entri tidak dapat ditentukan

journal.cli.maintenance.health.prune.unreadable = { $indent }kesalahan: { $detail }

journal.cli.maintenance.health.unavailable = layanan pemeliharaan jurnal tidak tersedia.

journal.cli.maintenance.health.usage = usage: { $command } { $id } { $syntax }{ $line_break }{ $command } { $id }: kesalahan: argumen tidak dikenali: { $args }

journal.cli.maintenance.help.list = usage: { $syntax }

journal.cli.maintenance.help.root = usage: { $syntax }

journal.cli.maintenance.help.run = usage: { $syntax }

journal.cli.maintenance.help.sync = usage: { $syntax }

journal.cli.maintenance.list.empty = Tidak ada rutinitas pemeliharaan ditemukan.

journal.cli.maintenance.list.heading.description = DESKRIPSI

journal.cli.maintenance.list.heading.every = SETIAP

journal.cli.maintenance.list.heading.id = ID

journal.cli.maintenance.list.heading.runtime = DURASI MAKS

journal.cli.maintenance.list.heading.status = STATUS

journal.cli.maintenance.list.status.divergent = berbeda

journal.cli.maintenance.list.status.missing = tidak ada

journal.cli.maintenance.list.status.nothere = t/a

journal.cli.maintenance.list.status.synced = tersinkron

journal.cli.maintenance.missing.root = usage: { $syntax }{ $line_break }{ $command }: kesalahan: argumen berikut wajib diisi: { $argument }

journal.cli.maintenance.missing.run = usage: { $syntax }{ $line_break }{ $command }: kesalahan: argumen berikut wajib diisi: { $argument }

journal.cli.maintenance.retention.import.owed = pembersihan audio impor tidak lengkap: { $error }

journal.cli.maintenance.retention.owed = pembersihan audio asli suara pemilik tidak lengkap: { $error }

journal.cli.maintenance.retention.summary = { $routine }: { $deleted } dihapus, { $deleted_unrecorded } dihapus tanpa dicatat, { $gone } sudah hilang, { $owed } masih perlu dikerjakan, { $refused } disimpan untuk selamanya, { $not_provable } tidak dapat dibuktikan, { $not_owed } tidak perlu dikerjakan, { $skipped } dilewati saat sibuk, { $unknown } peristiwa tidak dapat dibaca

journal.cli.maintenance.retention.usage = usage: { $id } tidak menerima argumen.

journal.cli.maintenance.routine.unimplemented = { $count_quantity ->
   *[other] rutinitas pemeliharaan { $id } belum diimplementasikan ({ $count } argumen yang diteruskan).
}

journal.cli.maintenance.routine.unknown = Rutinitas pemeliharaan tidak dikenal: { $id }. Jalankan `{ $command }` untuk melihat rutinitas yang tersedia.

journal.cli.maintenance.schedule.error = kesalahan saat membaca/memperbarui { $path }: { $error }

journal.cli.maintenance.schedule.io = I/O jadwal gagal: { $detail }

journal.cli.maintenance.schedule.malformed = konfigurasi jadwal berformat salah di { $path }

journal.cli.maintenance.schedule.metadata = kunci metadata jadwal tidak dikenal: { $keys }

journal.cli.maintenance.schedule.shape = { $path }: konfigurasi jadwal harus berupa objek JSON

journal.cli.maintenance.schedule.state.shape = status jadwal di { $path } harus berupa objek JSON

journal.cli.maintenance.speakers.discovery.helper = helper penemuan pembicara gagal pada { $stage }: { $reason }

journal.cli.maintenance.speakers.discovery.input = penemuan pembicara gagal: { $detail }

journal.cli.maintenance.speakers.error.owner.voice.look.failed = pencarian suara pemilik gagal: { $error }

journal.cli.maintenance.speakers.error.speaker.candidate.consolidation.failed = penggabungan kandidat pembicara gagal: { $error }

journal.cli.maintenance.speakers.error.speaker.candidate.pair.refresh.failed = penyegaran pasangan kandidat pembicara gagal: { $error }

journal.cli.maintenance.speakers.error.speaker.label.backfill.failed = pengisian label pembicara yang tertinggal gagal: { $error }

journal.cli.maintenance.speakers.error.speaker.name.variant.refresh.failed = penyegaran varian nama pembicara gagal: { $error }

journal.cli.maintenance.speakers.not.admitted = generasi penemuan pembicara tidak lolos admisi saat memasuki pemeliharaan

journal.cli.maintenance.speakers.usage.backfill.labels = usage: { $command }

journal.cli.maintenance.speakers.usage.backfill.pool = usage: { $command }

journal.cli.maintenance.speakers.usage.candidate.pair.suggestions = usage: { $command }

journal.cli.maintenance.speakers.usage.consolidate.pool = usage: { $command }

journal.cli.maintenance.speakers.usage.discover.voices = usage: { $command }

journal.cli.maintenance.speakers.usage.name.variants = usage: { $command }

journal.cli.maintenance.sync.added = ditambahkan: { $count }: { $ids }

journal.cli.maintenance.sync.added.empty = ditambahkan: 0

journal.cli.maintenance.sync.disabled = nonaktif: { $count }: { $ids }

journal.cli.maintenance.sync.disabled.empty = nonaktif: 0

journal.cli.maintenance.sync.divergent = berbeda: { $count }: { $ids }

journal.cli.maintenance.sync.divergent.empty = berbeda: 0

journal.cli.maintenance.sync.removed = dikeluarkan: { $count }: { $ids }

journal.cli.maintenance.sync.removed.empty = dikeluarkan: 0

journal.cli.maintenance.sync.synced = tersinkron: { $count }: { $ids }

journal.cli.maintenance.sync.synced.empty = tersinkron: 0

journal.cli.maintenance.sync.warning.disabled = PERINGATAN: jadwal { $id } nonaktif; tetap nonaktif

journal.cli.maintenance.sync.warning.divergent = PERINGATAN: jadwal { $id } berbeda; dipertahankan tanpa perubahan

journal.cli.maintenance.trash.erased = tong sampah: { $erased } dihapus permanen, { $finished } selesai, { $waiting } menunggu, { $failed } gagal

journal.cli.maintenance.trash.error = tong sampah: { $failure }

journal.cli.maintenance.trash.usage = usage: { $id } tidak menerima argumen.

journal.cli.maintenance.usage.face = usage: { $syntax }{ $line_break }{ $command }: kesalahan: argumen tidak dikenali: argumen rekonsiliasi wajah tidak terduga

journal.cli.maintenance.usage.unknown = usage: { $syntax }{ $line_break }{ $command }: kesalahan: argumen tidak dikenal: { $arguments }

journal.cli.reprocess.empty.range = tidak ada data untuk hari { $day } hingga { $through }

journal.cli.reprocess.facet.classification = { $path }: klasifikasi faset tidak valid

journal.cli.reprocess.facet.utf8 = faset bukan { $encoding }

journal.cli.reprocess.help = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $day_line }{ $line_break }{ $line_break }Kirim hari jurnal yang sudah lewat untuk diproses ulang{ $line_break }{ $line_break }argumen posisi:{ $line_break }{ $day_column }Hari yang sudah lewat dalam format { $date_format }{ $line_break }{ $line_break }opsi:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_9 }tampilkan pesan bantuan ini lalu keluar{ $line_break }{ $indent_2 }{ $through_option }{ $gap_2 }Batas akhir inklusif rentang dalam format { $date_format }{ $line_break }{ $syntax_continuation_13 }{ $line_break }{ $indent_2 }{ $unit_option }{ $gap_8 }Minta percobaan ulang satu langkah pemrosesan harian yang gagal{ $line_break }{ $indent_2 }{ $facet_option }{ $gap_6 }Faset untuk unit tersebut; wajib jika unit memiliki faset{ $line_break }{ $indent_2 }{ $from_scratch_option }{ $gap_5 }Paksa pemrosesan ulang harian penuh dengan mempertahankan penanda (tidak{ $line_break }                     menandai hari sebagai diperbarui){ $line_break }{ $indent_2 }{ $mark_updated_option }{ $gap_5 }Tandai hari sebagai memiliki data mentah baru agar pemrosesan harian{ $line_break }                     memasukkannya lagi ke antrean, lalu picu pengosongan antrean{ $line_break }{ $indent_2 }{ $owed_option }{ $gap_13 }Tampilkan output harian yang perlu dikerjakan pada hari atau rentang itu dan alasannya,{ $line_break }                     tanpa mengirim apa pun{ $line_break }{ $indent_2 }{ $json_option }{ $gap_13 }Dengan { $owed_flag }, laporkan setiap hari sebagai status dan jumlah:{ $line_break }                     penandanya, cakupannya, berapa output harian yang dimilikinya, dan{ $line_break }                     berapa yang perlu dikerjakan, berdasarkan penyebabnya{ $line_break }{ $indent_2 }{ $verbose_option }{ $gap_6 }Aktifkan output mendetail{ $line_break }{ $indent_2 }{ $debug_option }{ $gap_8 }Aktifkan log debug

journal.cli.reprocess.input.day = tanggal tidak valid: { $day }

journal.cli.reprocess.intent.busy = hari yang diminta sedang dikerjakan eksekutor lain

journal.cli.reprocess.intent.invalid.day = tanggal pekerjaan tidak valid

journal.cli.reprocess.intent.uncertain = publikasi permintaan pemrosesan belum pasti: { $outcome }

journal.cli.reprocess.intent.unrecognized = permintaan pemrosesan tidak dikenali

journal.cli.reprocess.native.arguments = { $binary } { $verb } native gagal: argumen bukan { $encoding } yang valid

journal.cli.reprocess.no.data = tidak ada data untuk hari { $day }

journal.cli.reprocess.no.engine = belum ada model yang dipilih. pilih satu di halaman pemikiran, lalu coba lagi

journal.cli.reprocess.owed.internal = { $flag } hanya melaporkan; gunakan { $function }

journal.cli.reprocess.owed.only = { $owed_flag } hanya melaporkan; tidak ada yang dikirim

journal.cli.reprocess.owed.summary = { $owed_quantity ->
   *[other] { $days_quantity ->
       *[other] { $unreadable_quantity ->
           *[other] { $owed } output yang perlu dikerjakan pada { $days } hari yang sudah lewat; { $unreadable } hari tidak dapat dibaca
        }
    }
}

journal.cli.reprocess.owed.summary.causes = { $owed_quantity ->
   *[other] { $days_quantity ->
       *[other] { $unreadable_quantity ->
           *[other] { $owed } output yang perlu dikerjakan pada { $days } hari yang sudah lewat: { $summary }; { $unreadable } hari tidak dapat dibaca
        }
    }
}

journal.cli.reprocess.past.only = pemrosesan ulang hanya untuk hari-hari sebelumnya (tidak dapat memproses ulang hari ini atau hari mendatang)

journal.cli.reprocess.path.utf8 = jalur sumber bukan { $encoding }

journal.cli.reprocess.range.plan = { $days_quantity ->
   *[other] { $segments_quantity ->
       *[other] rencana pemrosesan ulang dari awal:{ $break }{ $days } hari berisi data ({ $segments } segmen) akan dimasukkan ke antrean. Progres akan terlihat di { $top } atau { $health }. Permintaan tetap bertahan setelah mulai ulang supervisor; hari yang tidak dapat selesai dari awal akan selesai sebagai pemrosesan ulang biasa.{ $break }Proses ini dapat memakan waktu berjam-jam; pekerjaan hari ini didahulukan di antara tugas.{ $break }jalankan ulang dengan { $yes } untuk melanjutkan
    }
}

journal.cli.reprocess.range.saved = { $days_quantity ->
   *[other] { $segments_quantity ->
       *[other] permintaan pemrosesan dari awal disimpan untuk { $days } hari ({ $segments } segmen){ $break }progres terlihat di status; pekerjaan hari ini didahulukan
    }
}

journal.cli.reprocess.record.invalid = Item unit harian berformat salah: identitas unit harian tidak valid

journal.cli.reprocess.record.io = Kesalahan I/O: { $cause }

journal.cli.reprocess.record.mismatch = Item unit harian berformat salah: ketidakcocokan identitas pada item di { $path }: diharapkan { $expected }, ditemukan { $found }

journal.cli.reprocess.retry.accepted = output harian ini sudah diterima

journal.cli.reprocess.retry.disabled = modul pemrosesan harian tidak lagi aktif

journal.cli.reprocess.retry.invalid.day = tanggal percobaan ulang tidak valid

journal.cli.reprocess.retry.invalid.unit = unit percobaan ulang tidak valid

journal.cli.reprocess.retry.missing = unit harian tidak ada

journal.cli.reprocess.retry.missing.evidence = bukti yang ditahan tidak ada

journal.cli.reprocess.retry.no.longer.held = unit tidak lagi ditahan

journal.cli.reprocess.retry.not.daily = bukan pekerjaan harian

journal.cli.reprocess.retry.state = unit harian ini tidak dapat dicoba ulang tanpa menyelesaikan statusnya saat ini

journal.cli.reprocess.schedule.lookback = jumlah hari ke belakang untuk jadwal harian di luar { $range }

journal.cli.reprocess.schema.missing = jalur prompt skema tidak ada

journal.cli.reprocess.schema.name = skema harus berupa nama file

journal.cli.reprocess.shape.invalid = bentuk tidak valid untuk { $path }

journal.cli.reprocess.shape.object = file pendamping bentuk bukan objek

journal.cli.reprocess.shape.written = bentuk sumber yang ditulis tidak valid: { $path }

journal.cli.reprocess.source.json.object = { $path } bukan objek { $encoding }

journal.cli.reprocess.source.line.error = { $path } baris { $line }: { $error }

journal.cli.reprocess.source.line.object = { $path } baris { $line } bukan objek

journal.cli.reprocess.source.symlink = sumber harian berupa tautan simbolis: { $path }

journal.cli.reprocess.source.utf8 = jalur sumber harian bukan { $encoding }

journal.cli.reprocess.submitted.from.scratch = pemrosesan ulang (from-scratch) dikirim untuk { $day }

journal.cli.reprocess.submitted.mark.updated = pemrosesan ulang (mark-updated) dikirim untuk { $day }

journal.cli.reprocess.submitted.process.now = pemrosesan ulang (process-now) dikirim untuk { $day }

journal.cli.reprocess.talent.overrides = gagal membaca pengaturan khusus modul pemrosesan dari { $path }

journal.cli.reprocess.template.utf8 = nama templat bukan { $encoding }

journal.cli.reprocess.through.order = { $through_flag } harus sama dengan atau setelah tanggal mulai

journal.cli.reprocess.through.required = { $through_flag } memerlukan { $from_scratch_flag }

journal.cli.reprocess.unit.failed = unit pemrosesan ulang gagal: { $error }

journal.cli.reprocess.unit.saved = permintaan percobaan ulang disimpan untuk { $unit } pada { $day }

journal.cli.reprocess.unreadable = { $day }  (tidak dapat dibaca: { $error })

journal.cli.reprocess.usage.conflict = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $day_line }{ $line_break }{ $command }: kesalahan: argumen { $option }: tidak diizinkan bersama argumen { $previous }

journal.cli.reprocess.usage.missing.day = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $day_line }{ $line_break }{ $command }: kesalahan: argumen berikut wajib diisi: { $positional }

journal.cli.reprocess.usage.missing.value = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $day_line }{ $line_break }{ $command }: kesalahan: argumen { $option }: memerlukan satu argumen

journal.cli.reprocess.usage.requires = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $day_line }{ $line_break }{ $command }: kesalahan: argumen { $option }: memerlukan { $required }

journal.cli.reprocess.usage.unknown = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $day_line }{ $line_break }{ $command }: kesalahan: argumen tidak dikenali: { $arguments }

journal.cli.reprocess.waiting = permintaan disimpan; mulai layanan latar belakang dengan { $start_command } untuk memprosesnya

journal.cli.schedule.cell.disabled = nonaktif

journal.cli.schedule.cell.invalid = tidak valid

journal.cli.schedule.cell.midnight = tengah malam

journal.cli.schedule.cell.never = tidak pernah

journal.cli.schedule.cell.now = sekarang

journal.cli.schedule.config = Konfigurasi: { $path }

journal.cli.schedule.empty = Tidak ada jadwal yang dikonfigurasi.{ $line_break }{ $line_break }Tambahkan jadwal ke: { $path }

journal.cli.schedule.error.cmd.invalid = jadwal '{ $name }' memiliki cmd tidak valid

journal.cli.schedule.error.config.malformed = konfigurasi jadwal di { $path } berformat salah

journal.cli.schedule.error.config.not.object = konfigurasi jadwal di { $path } harus berupa objek JSON

journal.cli.schedule.error.config.unreadable = konfigurasi jadwal di { $path } tidak dapat dibaca

journal.cli.schedule.error.entry.invalid = jadwal '{ $name }' bukan entri yang valid

journal.cli.schedule.error.state.malformed = status penjadwal di { $path } berformat salah

journal.cli.schedule.error.state.not.object = status penjadwal di { $path } harus berupa objek JSON

journal.cli.schedule.error.state.unreadable = status penjadwal di { $path } tidak dapat dibaca

journal.cli.schedule.header.cmd = PERINTAH

journal.cli.schedule.header.every = SETIAP

journal.cli.schedule.header.last.run = TERAKHIR

journal.cli.schedule.header.name = NAMA

journal.cli.schedule.header.next.due = JADWAL BERIKUTNYA

journal.cli.schedule.tag.disabled = [nonaktif]

journal.cli.schedule.weekly.friday = Jumat { $time }

journal.cli.schedule.weekly.monday = Senin { $time }

journal.cli.schedule.weekly.saturday = Sabtu { $time }

journal.cli.schedule.weekly.sunday = Minggu { $time }

journal.cli.schedule.weekly.thursday = Kamis { $time }

journal.cli.schedule.weekly.tuesday = Selasa { $time }

journal.cli.schedule.weekly.wednesday = Rabu { $time }

journal.cli.setup.after.logout.keeps.running = jurnal Anda tetap berjalan setelah Anda keluar dari sesi, dan ikut mulai saat komputer ini dinyalakan. untuk itu, penyiapan mengaktifkan lingering bagi akun Anda, sehingga layanan latar belakang Anda yang lain juga tetap berjalan, termasuk aplikasi solstone. untuk menonaktifkan lingering: { $command }

journal.cli.setup.after.logout.stops = jurnal Anda berhenti saat Anda keluar dari sesi di komputer ini, dan setelah dimulai ulang tetap nonaktif sampai Anda masuk ke sesi. agar tetap berjalan: { $command }

journal.cli.setup.clean.changed.during.service = instalasi berubah saat layanannya sedang dicopot

journal.cli.setup.clean.child.exited = pencopotan layanan keluar dengan kode { $code }

journal.cli.setup.clean.child.exited.detail = pencopotan layanan keluar dengan kode { $code }: { $detail }

journal.cli.setup.clean.child.timed.out = pencopotan layanan keluar dengan kode { $code } (batas waktu habis)

journal.cli.setup.clean.child.timed.out.detail = pencopotan layanan keluar dengan kode { $code } (batas waktu habis): { $detail }

journal.cli.setup.clean.config.invalid.toml = konfigurasi bukan TOML yang valid

journal.cli.setup.clean.config.io = tidak dapat membaca konfigurasi: { $error }

journal.cli.setup.clean.config.missing.journal = konfigurasi tidak memiliki kunci journal

journal.cli.setup.clean.config.not.absolute = jalur journal pada konfigurasi tidak absolut

journal.cli.setup.clean.config.not.string = nilai journal pada konfigurasi bukan string

journal.cli.setup.clean.confirm.keep.header = tidak akan dihapus:

journal.cli.setup.clean.confirm.keep.journal = { $indent }- jurnal Anda: { $path }

journal.cli.setup.clean.confirm.keep.macos.app = { $indent }- /Applications/solstone.app

journal.cli.setup.clean.confirm.keep.macos.permissions = { $indent }- izin mikrofon atau perekaman layar macos

journal.cli.setup.clean.confirm.keep.macos.support = { $indent }- ~/Library/Application Support/solstone/, kecuali yang ditandai untuk dihapus di atas

journal.cli.setup.clean.confirm.keep.python = { $indent }- instalasi jurnal pip, uv, atau pipx yang tersisa

journal.cli.setup.clean.confirm.marker.absent = tidak ada

journal.cli.setup.clean.confirm.service.unavailable = { $indent }lokasi layanan tidak tersedia: { $error }

journal.cli.setup.clean.journal.line = jurnal: { $path }

journal.cli.setup.clean.no.binding = copot bersih ditolak: tidak ada identitas instalasi yang diadopsi

journal.cli.setup.clean.no.owned.path = tidak ada jalur yang dimiliki

journal.cli.setup.clean.outcome.already.complete = copot bersih sudah selesai

journal.cli.setup.clean.outcome.cancelled = dibatalkan

journal.cli.setup.clean.outcome.complete = copot bersih selesai: { $removed } dihapus, { $already_absent } sudah tidak ada, { $preserved } dipertahankan, { $skipped } dilewati, { $failed } gagal

journal.cli.setup.clean.outcome.no.eligible = tidak ada file penyiapan yang memenuhi syarat untuk dihapus

journal.cli.setup.clean.outcome.not.tty = bukan tty; jalankan ulang dengan --yes untuk melanjutkan secara non-interaktif (dibatalkan)

journal.cli.setup.clean.outcome.service.unavailable = lokasi layanan tidak tersedia: { $error }

journal.cli.setup.clean.outcome.stopped.failed = copot bersih berhenti setelah langkah gagal

journal.cli.setup.clean.preflight.census.error = inventaris identitas instalasi tidak dapat dibaca: { $error }

journal.cli.setup.clean.preflight.census.unreadable = inventaris identitas instalasi tidak dapat dibaca

journal.cli.setup.clean.preflight.config.mismatch = konfigurasi journal tidak cocok dengan identitas instalasi

journal.cli.setup.clean.preflight.failed = pemeriksaan awal copot bersih gagal: { $error }

journal.cli.setup.clean.preflight.overlap = penyimpanan identitas tumpang tindih dengan jurnal yang dilindungi

journal.cli.setup.clean.preflight.prepared = identitas instalasi hanya berstatus disiapkan

journal.cli.setup.clean.readmit.failed = tidak dapat meloloskan admisi instalasi lagi setelah mencopot layanannya: { $error }

journal.cli.setup.clean.reason.manifest.preserved = manifes jurnal dipertahankan

journal.cli.setup.clean.reason.no.owned.path.known = tidak ada jalur milik instalasi yang diketahui

journal.cli.setup.clean.reason.no.owned.path.platform = tidak ada jalur yang dimiliki di platform ini

journal.cli.setup.clean.reason.preserved.mark = dipertahankan: { $mark }

journal.cli.setup.clean.reason.preserved.non.dir = target bukan direktori dipertahankan

journal.cli.setup.clean.reason.preserved.symlink = tautan simbolis dipertahankan

journal.cli.setup.clean.reason.service.guard.mismatch = pengaman layanan atau wrapper tidak cocok dengan instalasi ini, tidak dihapus

journal.cli.setup.clean.reason.skill.foreign = target tautan simbolis berasal dari pihak lain

journal.cli.setup.clean.reason.skill.preserved = isi skill milik Anda tetap dipertahankan

journal.cli.setup.clean.reason.skipped.after.failure = langkah tidak dijalankan setelah kegagalan sebelumnya

journal.cli.setup.clean.reason.wrapper.cross.repo = alias menunjuk ke { $target }, tidak dihapus

journal.cli.setup.clean.reason.wrapper.dangling = alias menggantung (target { $target } tidak ada), tidak dihapus

journal.cli.setup.clean.reason.wrapper.foreign = alias bukan tautan simbolis yang dikelola, tidak dihapus

journal.cli.setup.clean.reason.wrapper.guard.mismatch = pengaman wrapper tidak cocok dengan instalasi ini, tidak dihapus

journal.cli.setup.clean.reason.wrapper.unexpected = status alias tidak terduga: { $state }

journal.cli.setup.clean.reason.wrapper.unknown = tidak diketahui

journal.cli.setup.clean.reason.wrapper.worktree = menolak bertindak dari worktree git

journal.cli.setup.clean.refusal.incompatible = --clean-uninstall tidak dapat digabung dengan { $flags }

journal.cli.setup.clean.refusal.jsonl = output JSONL tidak didukung untuk --clean-uninstall di versi ini.

journal.cli.setup.clean.refused = copot bersih ditolak: { $reason }

journal.cli.setup.clean.step.running = [langkah { $step }/{ $total }] menjalankan pencopotan { $name }...

journal.cli.setup.error.home.dir = penyiapan tidak dapat menentukan direktori home Anda

journal.cli.setup.error.refused.before.mutation = solstone journal setup: ditolak sebelum mutasi: { $error }

journal.cli.setup.error.sign.in.windows.only = solstone journal setup: --initial-start-at-sign-in hanya tersedia di Windows

journal.cli.setup.host.journal.binding.changed = ikatan instalasi jurnal berubah

journal.cli.setup.host.packaged.speech.unavailable = bukti paket ucapan tidak tersedia

journal.cli.setup.identity.adopted.no.marker = item yang diadopsi tidak memiliki penanda adopsi

journal.cli.setup.identity.changed.retry = instalasi berubah saat mengubah folder jurnalnya; coba lagi

journal.cli.setup.identity.executable.unavailable = file executable saat ini tidak tersedia

journal.cli.setup.identity.finish.recovery.first = selesaikan penyiapan atau pemulihan sebelum mengubah folder jurnal

journal.cli.setup.identity.finish.setup.first = selesaikan penyiapan jurnal sebelum mengubah foldernya

journal.cli.setup.identity.foreign.artifacts = artefak wrapper atau layanan yang ada terikat ke instalasi lain

journal.cli.setup.identity.generation.decimal = generasi bukan desimal kanonis

journal.cli.setup.identity.generation.nonzero = generasi harus bukan nol

journal.cli.setup.identity.generation.overflow = overflow generasi

journal.cli.setup.identity.generation.range = generasi di luar rentang

journal.cli.setup.identity.guard.duplicate = pengaman identitas { $field } duplikat

journal.cli.setup.identity.guard.incomplete = pengaman artefak bukan identitas yang cocok dan lengkap

journal.cli.setup.identity.guard.invalid = pengaman identitas { $field } tidak valid

journal.cli.setup.identity.guard.mismatch = pengaman artefak tidak cocok dengan identitas

journal.cli.setup.identity.guard.missing = kolom pengaman identitas tidak lengkap

journal.cli.setup.identity.guard.root.mismatch = pengaman artefak tidak cocok dengan direktori root yang lolos admisi

journal.cli.setup.identity.guarded.no.record = artefak wrapper atau layanan yang ada berpengaman, tetapi tidak ada catatan instalasi yang cocok di penyimpanan identitas

journal.cli.setup.identity.home.unset = HOME belum diatur

journal.cli.setup.identity.io.create.home = pembuatan direktori home penyiapan: { $error }

journal.cli.setup.identity.legacy.manifest.invalid = bukti manifes lama berformat salah atau tidak dapat dibaca

journal.cli.setup.identity.legacy.needs.manifest = artefak lama memerlukan manifes schema-v1 yang valid dan tanpa penyedia

journal.cli.setup.identity.namespace.mismatch = item namespace tidak cocok dengan namespace direktori root-nya

journal.cli.setup.identity.no.bootstrap.evidence = artefak yang ada tidak memiliki bukti bootstrap yang valid

journal.cli.setup.identity.not.found = identitas instalasi tidak ada

journal.cli.setup.identity.owner.root.changed = direktori root admisi pemilik berubah selama penguncian

journal.cli.setup.identity.path.outside = PATH me-resolve ke luar instalasi V2

journal.cli.setup.identity.prepared.uninstall = identitas berstatus disiapkan tidak dapat dicopot

journal.cli.setup.identity.provider.app.dir = basis penyedia instalasi tidak memiliki direktori aplikasi

journal.cli.setup.identity.provider.parent = basis penyedia instalasi tidak memiliki direktori induk

journal.cli.setup.identity.record.stage.malformed = tahap item berformat salah

journal.cli.setup.identity.record.stage.stale = tahap item usang tidak cocok dengan namanya

journal.cli.setup.identity.root.unavailable = direktori root instalasi tidak tersedia

journal.cli.setup.identity.tombstoned.no.marker = item yang ditandai terhapus (tombstone) tidak memiliki penanda adopsi

journal.cli.setup.identity.uncertain.artifacts = pengikatan artefak berformat salah atau ambigu

journal.cli.setup.identity.windows.path.odd = jalur Windows memiliki jumlah byte ganjil

journal.cli.setup.identity.windows.platform.mismatch = platform pemilik tidak cocok dengan build Windows ini

journal.cli.setup.identity.wrapper.journal.unsafe = jalur jurnal efektif tidak dapat direpresentasikan secara aman di wrapper yang dikelola

journal.cli.setup.narrate.artifacts.header = artefak:

journal.cli.setup.narrate.artifacts.none = { $indent }tidak ada

journal.cli.setup.narrate.close.finish.unix = selesaikan penyiapan: solstone journal open /init

journal.cli.setup.narrate.close.finish.url = selesaikan penyiapan: { $url }/init

journal.cli.setup.narrate.close.open.unix = buka jurnal Anda: solstone journal open

journal.cli.setup.narrate.close.open.url = buka jurnal Anda: { $url }

journal.cli.setup.narrate.close.skip.service.unix = setelah jurnal Anda berjalan, buka dengan: solstone journal open

journal.cli.setup.narrate.close.skip.service.url = setelah jurnal Anda berjalan, buka di { $url }

journal.cli.setup.narrate.complete.counts = { $skipped } dari { $total } langkah sudah selesai; { $ran } dijalankan

journal.cli.setup.narrate.complete.installed = solstone sudah terinstal.

journal.cli.setup.narrate.complete.set.up = solstone sudah disiapkan.

journal.cli.setup.narrate.model.recovery.direct = instalasi model tidak selesai. jalankan { $journal } install-models --variant { $variant }, lalu { $journal } setup.

journal.cli.setup.narrate.model.recovery.installer = instalasi model tidak selesai. jalankan { $journal } install-models --variant { $variant }.

journal.cli.setup.narrate.prior.clean.force = solstone journal setup terakhir berjalan tanpa kesalahan pada { $completed_at }; menjalankan ulang semua langkah (--force).

journal.cli.setup.narrate.prior.clean.verify = solstone journal setup terakhir berjalan tanpa kesalahan pada { $completed_at }; memverifikasi status saat ini.

journal.cli.setup.narrate.prior.force.hint = Gunakan --force untuk menjalankan ulang semua langkah tanpa syarat.

journal.cli.setup.narrate.prior.incomplete.header = solstone journal setup terakhir dijalankan pada { $started_at } dan meninggalkan langkah berikut belum selesai:

journal.cli.setup.narrate.prior.incomplete.hint = Menjalankan ulang akan memverifikasi status dan menjalankan ulang langkah yang belum selesai.

journal.cli.setup.narrate.prior.incomplete.item = { $indent }- { $name } (gagal)

journal.cli.setup.narrate.sol.keeps.journal = solstone di Mac ini sudah menyimpan jurnal ini, jadi penyiapan tidak menginstal peluncur latar belakang.{ $line_break }Jalankan solstone journal doctor jika ada yang tampak salah.

journal.cli.setup.narrate.step.failed = solstone journal setup: { $name } gagal: { $message }

journal.cli.setup.narrate.step.running = [langkah { $index }/{ $total }] menjalankan { $name }...

journal.cli.setup.narrate.step.running.command = [langkah { $index }/{ $total }] menjalankan { $name }: { $command }

journal.cli.setup.narrate.step.skipped = [langkah { $index }/{ $total }] { $name } dilewati: { $reason }

journal.cli.setup.parser.cwd = tidak dapat menentukan direktori saat ini: { $error }

journal.cli.setup.parser.path.empty = { $journal_flag } tidak boleh kosong

journal.cli.setup.parser.path.encoding = { $journal_flag } tidak dapat di-resolve: jalur bukan { $encoding }

journal.cli.setup.parser.path.resolve = { $journal_flag } tidak dapat di-resolve: { $error }

journal.cli.setup.parser.port = { $port_flag } harus berada dalam { $range } (diberikan { $value })

journal.cli.setup.parser.sign.in.encoding = argumen { $sign_in_flag }: harus { $on_value } atau { $off_value }

journal.cli.setup.parser.sign.in.invalid = argumen { $sign_in_flag }: pilihan tidak valid: { $value } (pilih dari { $choices })

journal.cli.setup.parser.sign.in.repeated = argumen { $sign_in_flag }: tidak boleh diulang

journal.cli.setup.parser.timeout = argumen { $timeout_flag }: nilai bilangan bulat tidak valid

journal.cli.setup.parser.unknown = argumen tidak dikenali

journal.cli.setup.parser.variant = argumen { $variant_flag }: pilihan tidak valid: { $value } (pilih dari { $choices })

journal.cli.setup.path.added = path: ~/.local/bin ditambahkan ke PATH shell

journal.cli.setup.path.added.restart = path: ~/.local/bin ditambahkan ke PATH shell — mulai ulang shell Anda atau jalankan 'exec $SHELL -l' untuk memuatnya

journal.cli.setup.path.already = path: ~/.local/bin sudah ada di PATH

journal.cli.setup.path.manual = path: tidak dapat menambahkan ~/.local/bin ke PATH secara otomatis — tambahkan baris ini ke rc shell Anda secara manual: export PATH="$HOME/.local/bin:$PATH"

journal.cli.setup.path.windows = Paket Windows mengekspos solstone secara langsung; tidak ada wrapper PATH POSIX yang diinstal.

journal.cli.setup.plan.brain = akan mengatur opsi penyedia lokal jika komputer ini dapat menjalankan model lokal, dan melakukan bootstrap jika tidak ada yang menghalangi

journal.cli.setup.plan.doctor = akan menjalankan: { $binary } journal doctor --readiness

journal.cli.setup.plan.heading.dry.run = simulasi penyiapan:

journal.cli.setup.plan.heading.explain = rencana penyiapan:

journal.cli.setup.plan.identity.admission = admisi identitas: akan dijalankan sebelum langkah penyiapan yang mengubah state

journal.cli.setup.plan.install.models = akan menjalankan: { $binary } journal install-models --variant { $variant }

journal.cli.setup.plan.journal = { $indent }jurnal: { $path } ({ $source })

journal.cli.setup.plan.mode = { $indent }mode: { $mode }

journal.cli.setup.plan.model.download.default = { $indent }unduhan model: tanpa batas waktu penyiapan (default)

journal.cli.setup.plan.port = { $indent }port: { $value } ({ $source })

journal.cli.setup.plan.service = akan menginstal dan memulai layanan jurnal

journal.cli.setup.plan.skills.journal = akan menjalankan: { $binary } skills install --project { $journal } --agent all

journal.cli.setup.plan.skills.user = akan menjalankan: { $binary } skills install --agent all

journal.cli.setup.plan.source.checkout.false = { $indent }checkout Git sumber: False

journal.cli.setup.plan.source.checkout.true = { $indent }checkout Git sumber: True

journal.cli.setup.plan.step.header = [langkah { $index }/{ $total }] { $name }

journal.cli.setup.plan.step.timeout = { $indent }step_timeout_seconds: { $value } ({ $source })

journal.cli.setup.plan.variant = { $indent }varian: { $value } ({ $source })

journal.cli.setup.plan.wrapper.unix = akan menyiapkan wrapper solstone dan journal yang dikelola secara in-process

journal.cli.setup.plan.wrapper.windows = akan melewati penyiapan wrapper POSIX; paket Windows mengekspos perintah secara langsung

journal.cli.setup.plan.write.config = akan menulis: { $path }

journal.cli.setup.prompt.existing.journal = { $path } sudah berisi data jurnal; lanjutkan? [y/N]:

journal.cli.setup.prompt.proceed = lanjutkan? [y/N]:

journal.cli.setup.retarget.config.unreadable = tidak dapat membaca pengaturan jurnal tersimpan: { $error }

journal.cli.setup.retarget.rollback.failed = penyiapan gagal dan tidak dapat memulihkan ikatan instalasi jurnal tersimpan sebelumnya: { $error }

journal.cli.setup.service.restart.exited = mulai ulang layanan keluar dengan kode { $code }

journal.cli.setup.warning.launcher.ownership = peringatan: tidak dapat memeriksa kepemilikan peluncur solstone: { $error }

journal.cli.setup.warning.manifest = peringatan: tidak dapat menulis manifes penyiapan: { $error }

journal.cli.setup.warning.package.receipt = solstone journal setup: peringatan: bukti paket tidak ditulis: { $error }

journal.cli.setup.wrapper.retired.note = alat baris perintah versi lama telah dikeluarkan; cadangannya ada di ~/.local/share/solstone/setup-backups

journal.cli.setup.wrapper.skip.path = file login shell dibiarkan tanpa perubahan karena --skip-path dipilih

journal.cli.speakers.backfill.error.flags.mismatch = ketidakcocokan flag pengisian tertinggal yang tidak dapat diubah untuk operasi { $operation_id }: diharapkan commit={ $expected_commit } reattribute={ $expected_reattribute } accumulation={ $expected_accumulation }, diterima commit={ $got_commit } reattribute={ $got_reattribute } accumulation={ $got_accumulation }

journal.cli.speakers.backfill.error.invalid.flags = flag pengisian tertinggal tidak valid: { $detail }

journal.cli.speakers.backfill.error.journal.root = admisi direktori root jurnal gagal: { $error }

journal.cli.speakers.backfill.error.ledger = operasi register gagal: { $error }

journal.cli.speakers.backfill.error.lock = kunci eksekusi pengisian tertinggal gagal: { $error }

journal.cli.speakers.backfill.error.not.found = operasi pengisian tertinggal tidak ditemukan: { $id }

journal.cli.speakers.backfill.error.scan = pemindaian pengisian tertinggal gagal: { $error }

journal.cli.speakers.owner.voice.error.identity.invalid = identitas pemilik yang dikonfigurasi tidak lolos admisi

journal.cli.speakers.owner.voice.error.no.candidate = Tidak ada kandidat yang tersedia

journal.cli.speakers.owner.voice.error.no.saved.voice = Tidak ada suara pemilik yang tersimpan

journal.cli.speakers.owner.voice.error.stale.candidate = Versi kandidat tidak cocok atau generasi usang

journal.cli.speakers.pool.error.centroid.width = ketidakcocokan lebar sentroid kumpulan kemungkinan pembicara

journal.cli.speakers.pool.error.lock = kunci kumpulan kemungkinan pembicara gagal: { $error }

journal.cli.speakers.pool.error.read = pembacaan kumpulan kemungkinan pembicara gagal: { $error }

journal.cli.speakers.pool.error.write = penulisan kumpulan kemungkinan pembicara gagal: { $error }

journal.cli.speakers.pool.refusal.days.unreadable = pembaruan daftar suara ditolak: daftar hari jurnal tidak dapat dibaca

journal.cli.speakers.pool.refusal.format.unsupported = pembaruan daftar suara ditolak: daftar suara berada dalam format yang tidak dapat ditambahkan oleh versi ini

journal.cli.speakers.pool.refusal.lock.timeout = pembaruan daftar suara ditolak: batas waktu kunci daftar suara habis

journal.cli.speakers.pool.refusal.lock.timeout.kept = pembaruan daftar suara ditolak: batas waktu kunci daftar suara habis; yang sudah ditambahkan tetap disimpan

journal.cli.speakers.pool.refusal.pool.unreadable = pembaruan daftar suara ditolak: daftar suara tidak dapat dibaca

journal.cli.speakers.pool.refusal.pool.write.failed = pembaruan daftar suara ditolak: daftar suara tidak dapat ditulis

journal.cli.speakers.pool.refusal.pool.write.failed.kept = pembaruan daftar suara ditolak: daftar suara tidak dapat ditulis; yang sudah ditambahkan tetap disimpan

journal.cli.speakers.pool.refusal.progress.invalid = pembaruan daftar suara ditolak: file progres pembaruan tidak valid; mengeluarkan awareness/speaker_candidates_backfill.json dari jurnal Anda akan memulai ulang pembaruan dengan aman

journal.cli.speakers.pool.refusal.progress.unreadable = pembaruan daftar suara ditolak: file progres pembaruan tidak dapat dibaca; periksa apakah folder awareness jurnal Anda dapat dibaca

journal.cli.speakers.pool.refusal.progress.write.failed = pembaruan daftar suara ditolak: file progres pembaruan tidak dapat ditulis

journal.cli.speakers.pool.refusal.progress.write.failed.kept = pembaruan daftar suara ditolak: file progres pembaruan tidak dapat ditulis; yang sudah ditambahkan tetap disimpan

journal.cli.think.activity.blocked = aktivitas diblokir

journal.cli.think.activity.body.data = aktivitas ini berasal dari olahraga { $provider }, yang merupakan data tubuh; tidak ada proses lanjutan yang dijalankan.

journal.cli.think.activity.day.missing = file hari aktivitas tidak ada: { $path }

journal.cli.think.activity.fingerprint.failed = tidak dapat membuat sidik jari input aktivitas

journal.cli.think.activity.malformed = deklarasi faset berformat salah. perbaiki, lalu coba ulang dengan { $reactivate_flag }.

journal.cli.think.activity.missing = faset tujuan tidak ada. setelah memulihkan deklarasinya, coba ulang dengan { $reactivate_flag }; jika tidak, klasifikasikan ulang segmen sumber.

journal.cli.think.activity.muted.blocked = faset tujuan dijeda. aktifkan lagi, lalu coba ulang aktivitas yang diblokir dengan { $reactivate_flag }.

journal.cli.think.activity.muted.retry = faset tujuan dijeda. aktifkan lagi untuk melanjutkan pemrosesan aktivitas yang belum selesai.

journal.cli.think.activity.owner.field.held = output aktivitas ditahan oleh pemilik

journal.cli.think.activity.pending = percobaan ulang aktivitas menunggu

journal.cli.think.activity.read.blocked = deklarasi faset tidak dapat dibaca. setelah memulihkan akses, coba ulang aktivitas yang diblokir dengan { $reactivate_flag }.

journal.cli.think.activity.read.retry = deklarasi faset tidak dapat dibaca. aktivitas yang belum selesai akan dicoba ulang secara otomatis.

journal.cli.think.activity.record.missing = tidak ada item aktivitas untuk klasifikasi ini. setelah memperbaiki deklarasi, proses ulang segmen sumber.

journal.cli.think.activity.repair.required = perlu perbaikan

journal.cli.think.activity.replaced = faset tujuan telah diganti. klasifikasikan ulang segmen sumber; hasil lama tidak dapat diterapkan pada penggantinya.

journal.cli.think.activity.retry.identity = ketidakcocokan identitas pekerjaan aktivitas

journal.cli.think.activity.retry.kind = bukan pekerjaan aktivitas

journal.cli.think.activity.retry.muted = faset aktivitas dijeda

journal.cli.think.activity.routing = perbaiki deklarasi, lalu proses ulang segmen sumber ini.

journal.cli.think.activity.row.missing = baris aktivitas tidak ada: { $path }

journal.cli.think.activity.settled = { $facet }/{ $activity } selesai: aktivitas ini berasal dari olahraga { $provider }, yang merupakan data tubuh; tidak ada proses lanjutan yang dijalankan.

journal.cli.think.activity.state = status aktivitas tidak disimpan: { $error }

journal.cli.think.activity.state.segment = { $segment }: status aktivitas tidak disimpan: { $error }

journal.cli.think.activity.work.malformed = pekerjaan aktivitas berformat salah: { $path }

journal.cli.think.activity.work.pending = pekerjaan aktivitas menunggu: { $failures }

journal.cli.think.activity.work.running = input aktivitas sebelumnya masih berjalan

journal.cli.think.activity.work.unreadable = tidak dapat membaca pekerjaan aktivitas { $path }: { $error }

journal.cli.think.activity.work.version = versi pekerjaan aktivitas tidak didukung

journal.cli.think.argument.integer = argumen { $option }: nilai bilangan bulat tidak valid

journal.cli.think.argument.unknown = argumen tidak dikenali: { $argument }

journal.cli.think.argument.value = argumen { $option }: memerlukan satu argumen

journal.cli.think.cancelled = pemikiran dibatalkan

journal.cli.think.daily.blockers.more = { $names }, +{ $count } lagi

journal.cli.think.daily.incomplete = { $units ->
   *[other] { $blockers ->
       *[other] { $phase } ({ $units } unit harian non-terminal; { $blockers } pemblokir segmen tersisa{ $details })
    }
}

journal.cli.think.daily.incomplete.record = { $phase } ({ $units } unit harian non-terminal; { $blockers } pemblokir segmen tersisa{ $details })

journal.cli.think.daily.inputs.changed = input mentah berubah saat pemrosesan seluruh hari

journal.cli.think.daily.location.packet = penggunaan ulang lokasi harian tidak memiliki paket tersimpan

journal.cli.think.daily.location.read = lokasi harian tidak dapat dibaca

journal.cli.think.daily.snapshot.changed = bukti harian berubah sebelum penyiapan

journal.cli.think.daily.snapshot.changed.after = bukti atau kontrak harian berubah selama penyiapan

journal.cli.think.daily.snapshot.freeze = penyiapan input harian: { $error }

journal.cli.think.daily.snapshot.parent = direktori root modul pemrosesan tidak memiliki direktori induk

journal.cli.think.daily.snapshot.removed = modul pemrosesan harian dihapus selama penyiapan

journal.cli.think.error = { $command }: { $message }

journal.cli.think.error.with.log = { $primary }; { $log }

journal.cli.think.health.day.invalid = tanggal { $day } tidak valid; diharapkan { $date_format }

journal.cli.think.health.directory = tidak dapat membaca direktori { $path }: { $detail }

journal.cli.think.health.marker = kesalahan penanda kesehatan sistem: { $detail }

journal.cli.think.health.marker.atomic = publikasi penanda kesehatan sistem gagal: { $error }

journal.cli.think.health.marker.fingerprint = pembacaan sidik jari penanda kesehatan sistem gagal: { $detail }

journal.cli.think.health.marker.io = I/O penanda kesehatan sistem gagal di { $path }: { $error }

journal.cli.think.health.marker.lock = kunci penanda kesehatan sistem gagal: { $error }

journal.cli.think.health.marker.malformed = penanda kesehatan sistem berformat salah: { $path }

journal.cli.think.health.marker.stream = penanda kesehatan sistem aliran berformat salah

journal.cli.think.health.metadata = tidak dapat membaca metadata file { $path }: { $detail }

journal.cli.think.health.progress.unreadable = progres segmen berisi item yang tidak dapat dibaca

journal.cli.think.health.read = kesalahan I/O jurnal: { $detail }

journal.cli.think.health.source = kesalahan sumber log kesehatan sistem: { $detail }

journal.cli.think.help = usage: { $syntax }

journal.cli.think.host.sense.missing = eksekutor Sense yang di-host tidak tersedia

journal.cli.think.intent.gone = permintaan destruktif tidak lagi menunggu

journal.cli.think.log.activity.join = { $command }: { $day }/{ $segment } yang datang terlambat sudah bergabung dengan aktivitas terbukanya

journal.cli.think.log.activity.no.advance = { $command }: { $day }/{ $segment } tidak memajukan status aktivitas langsung

journal.cli.think.log.activity.replay = { $command }: { $day }/{ $segment } yang datang terlambat diputar ulang bersama hari alirannya

journal.cli.think.log.activity.turn = memajukan status aktivitas { $stream } tanpa gilirannya: { $error }

journal.cli.think.log.budget = hasil pemikiran melebihi batas item log operasional

journal.cli.think.log.cadence.read = Gagal memuat status frekuensi: { $error }

journal.cli.think.log.cadence.set.aside = Gagal memuat status frekuensi: artefak rusak disisihkan

journal.cli.think.log.daily.search = tidak dapat memeriksa pekerjaan pencarian sebelum pemikiran harian: { $error }

journal.cli.think.log.day.format = tanggal harus dalam format { $date_format }

journal.cli.think.log.day.local = tanggal lokal tidak valid

journal.cli.think.log.display.metadata = tidak dapat menyimpan metadata tampilan untuk { $path }: { $error }

journal.cli.think.log.failed = log proses pemikiran { $path } gagal: { $detail }

journal.cli.think.log.failure.lock = kunci kegagalan log proses pemikiran tercemar

journal.cli.think.log.held.release = tidak dapat melepaskan { $name } yang ditahan untuk { $segment }: { $error }

journal.cli.think.log.lock = kunci log proses pemikiran tercemar

journal.cli.think.log.name.answers = jawaban nama: { $answers } diubah, { $judged } aktivitas dinilai ulang, { $changed } diubah, { $waiting } menunggu

journal.cli.think.log.provider = { $left ->
   *[other] penyedia pemikiran tidak tersedia; { $left } segmen menunggu proses berikutnya
}

journal.cli.think.log.provider.record = penyedia pemikiran tidak tersedia; { $left } segmen menunggu proses berikutnya

journal.cli.think.log.reconciliation = rekonsiliasi percobaan ulang gagal: { $error }

journal.cli.think.log.segment.turn = menjalankan pemikiran untuk { $day }/{ $segment } tanpa gilirannya: { $error }

journal.cli.think.log.work.discovery = penemuan pekerjaan: proses memakan { $elapsed } ms untuk { $inspected } dari { $days } hari; { $handed } tugas diurutkan untuk antrean

journal.cli.think.markdown.entities = Entitas Sense

journal.cli.think.markdown.entity = { $kind } — { $name } (role={ $role }, source={ $source }) — { $context }

journal.cli.think.markdown.object.both = { $frames ->
   *[other] { $photos ->
       *[other] { $class }: di { $frames } gambar layar dan { $photos } foto
    }
}

journal.cli.think.markdown.object.both.maximum = { $frames ->
   *[other] { $photos ->
       *[other] { $class }: di { $frames } gambar layar dan { $photos } foto, maksimal { $most } sekaligus
    }
}

journal.cli.think.markdown.object.frames = { $frames ->
   *[other] { $class }: di { $frames } gambar layar
}

journal.cli.think.markdown.object.frames.maximum = { $frames ->
   *[other] { $class }: di { $frames } gambar layar, maksimal { $most } sekaligus
}

journal.cli.think.markdown.object.photos = { $photos ->
   *[other] { $class }: di { $photos } foto
}

journal.cli.think.markdown.object.photos.maximum = { $photos ->
   *[other] { $class }: di { $photos } foto, maksimal { $most } sekaligus
}

journal.cli.think.markdown.objects = Objek

journal.cli.think.markdown.partial.counts = Tidak disertakan: { $details }

journal.cli.think.markdown.partial.input = Tidak disertakan: Sebagian input tidak muat. Hasil ini ditulis dari sebagian input.

journal.cli.think.markdown.partial.story = Cerita ini, dan apa pun yang disimpan bersamanya, ditulis dari sebagian aktivitas, bukan seluruhnya.

journal.cli.think.markdown.quotes = Kutipan

journal.cli.think.markdown.sense.entities = ### Entitas

journal.cli.think.markdown.sense.facets = ### Faset

journal.cli.think.markdown.sense.record = ## Sense: { $kind }

journal.cli.think.markdown.sense.speakers = **Pembicara:** { $names }

journal.cli.think.markdown.speaker = Orang { $number }

journal.cli.think.markdown.terminal.clock = { $clock } · terminal

journal.cli.think.markdown.terminal.notice = teks yang ditampilkan di terminal Anda. ini menunjukkan apa yang terlihat, bukan apa yang Anda baca, ketik, atau lakukan. penyamaran kata sandi dan rahasia lain hanya dilakukan sebisanya; hal yang Anda kecualikan dari deskripsi layar tidak dihapus dari teks ini.

journal.cli.think.markdown.topics = Topik

journal.cli.think.outcome.completed = { $command }: { $count } selesai

journal.cli.think.outcome.failed = { $command }: { $count } gagal

journal.cli.think.phase.daily.prerequisites = pekerjaan harian menunggu prasyarat segmennya

journal.cli.think.phase.exit = keluar { $code }

journal.cli.think.phase.segment.prerequisites = prasyarat segmen berubah

journal.cli.think.plan.activity.count = segmen: { $segments }

journal.cli.think.plan.activity.empty = Tidak ada agen yang cocok dengan jenis aktivitas '{ $kind }'

journal.cli.think.plan.activity.heading = { $operation ->
    [refresh] Hari { $day } { $activity_flag } { $activity } { $facet_flag } { $facet } (penyegaran)
   *[ordinary] Hari { $day } { $activity_flag } { $activity } { $facet_flag } { $facet }
}

journal.cli.think.plan.activity.missing = Aktivitas tidak ditemukan: { $activity } di faset '{ $facet }' pada { $day }

journal.cli.think.plan.activity.type = jenis:    { $kind }

journal.cli.think.plan.cadence = Hari { $day } — agen frekuensi

journal.cli.think.plan.cadence.fire = { $segments ->
   *[other] { $activities ->
       *[other] dijalankan  { $name } — periode: { $segments } segmen, { $activities } aktivitas
    }
}

journal.cli.think.plan.cadence.fire.record = dijalankan  { $name } — periode: { $segments } segmen, { $activities } aktivitas

journal.cli.think.plan.cadence.idle = tanpa operasi { $name } — tidak ada pekerjaan baru sejak proses frekuensi terakhir

journal.cli.think.plan.cadence.skip = dilewati  { $name } — interval belum berlalu ({ $seconds } dtk < { $minutes } mnt)

journal.cli.think.plan.day = Hari { $day }

journal.cli.think.plan.day.refresh = Hari { $day } (penyegaran)

journal.cli.think.plan.day.segment = Hari { $day } segmen { $segment }

journal.cli.think.plan.day.segment.refresh = Hari { $day } segmen { $segment } (penyegaran)

journal.cli.think.plan.empty.cadence = Tidak ada prompt untuk jadwal: { $cadence }

journal.cli.think.plan.empty.weekly = Tidak ada prompt untuk jadwal: { $weekly }

journal.cli.think.plan.flush = Hari { $day } { $flush_flag } segmen { $segment }

journal.cli.think.plan.flush.empty = Tidak ada agen yang memenuhi syarat untuk penutupan segmen

journal.cli.think.plan.flush.talent = { $kind ->
    [generate] gen  { $name }
   *[agent] agen  { $name }
}

journal.cli.think.plan.idle = segmen tanpa aktivitas: hanya tulis stub (kecuali { $refresh_flag })

journal.cli.think.plan.orchestrator = Orkestrator Sense (linear):

journal.cli.think.plan.post.indexer = Pasca-tahap: { $command }

journal.cli.think.plan.post.stats = Pasca-tahap: { $command }

journal.cli.think.plan.pre = Pra-tahap:  { $command } { $day } { $jobs_flag } { $jobs }

journal.cli.think.plan.priority = Prioritas { $priority }:

journal.cli.think.plan.reprocess = { $count ->
   *[other] Hari { $day } — proses ulang { $count } segmen
}

journal.cli.think.plan.reprocess.record = Hari { $day } — proses ulang { $count } segmen

journal.cli.think.plan.schedule.empty = Tidak ada prompt untuk jadwal: { $schedule }

journal.cli.think.plan.segment.row = [{ $index }/{ $total }] { $segment } ({ $start }-{ $end }) stream={ $stream }

journal.cli.think.plan.skip = dilewati { $name } — tidak ada aktivitas: { $facets }

journal.cli.think.plan.state = mesin status aktivitas: pembaruan per segmen

journal.cli.think.plan.step.entities = { $presence ->
    [existing] { $step }. { $name } ({ $kind }/{ $format }) (ada) — selalu untuk segmen aktif
    [new] { $step }. { $name } ({ $kind }/{ $format }) (baru) — selalu untuk segmen aktif
   *[plain] { $step }. { $name } ({ $kind }/{ $format }) — selalu untuk segmen aktif
}

journal.cli.think.plan.step.possible = { $presence ->
    [existing] { $step }. { $name } ({ $kind }/{ $format }) (ada) — jika ada transkrip ucapan (tidak pernah menahan segmen)
    [new] { $step }. { $name } ({ $kind }/{ $format }) (baru) — jika ada transkrip ucapan (tidak pernah menahan segmen)
   *[plain] { $step }. { $name } ({ $kind }/{ $format }) — jika ada transkrip ucapan (tidak pernah menahan segmen)
}

journal.cli.think.plan.step.screen = { $presence ->
    [existing] { $step }. { $name } ({ $kind }/{ $format }) (ada) — jika { $recommend_screen_record }
    [new] { $step }. { $name } ({ $kind }/{ $format }) (baru) — jika { $recommend_screen_record }
   *[plain] { $step }. { $name } ({ $kind }/{ $format }) — jika { $recommend_screen_record }
}

journal.cli.think.plan.step.sense = { $presence ->
    [existing] { $step }. { $name } ({ $kind }/{ $format }) (ada) — wajib
    [new] { $step }. { $name } ({ $kind }/{ $format }) (baru) — wajib
   *[plain] { $step }. { $name } ({ $kind }/{ $format }) — wajib
}

journal.cli.think.plan.step.speaker.voices = { $presence ->
    [existing] { $step }. { $name } ({ $kind }/{ $format }) (ada), jika ada representasi vektor audio
    [new] { $step }. { $name } ({ $kind }/{ $format }) (baru), jika ada representasi vektor audio
   *[plain] { $step }. { $name } ({ $kind }/{ $format }), jika ada representasi vektor audio
}

journal.cli.think.plan.table.facet = { $row ->
    [generator_existing] gen  { $name }/{ $facet } (ada)
    [generator_new] gen  { $name }/{ $facet } (baru)
    [generator_plain] gen  { $name }/{ $facet }
    [agent_existing] agen  { $name }/{ $facet } (ada)
    [agent_new] agen  { $name }/{ $facet } (baru)
   *[agent_plain] agen  { $name }/{ $facet }
}

journal.cli.think.plan.table.talent = { $row ->
    [generator_existing] gen  { $name } (ada)
    [generator_new] gen  { $name } (baru)
    [generator_plain] gen  { $name }
    [agent_existing] agen  { $name } (ada)
    [agent_new] agen  { $name } (baru)
   *[agent_plain] agen  { $name }
}

journal.cli.think.plan.total = { $total ->
   *[other] Total: { $total } agen
}

journal.cli.think.plan.total.record = Total: { $total } agen

journal.cli.think.plan.weekly = Hari { $day } — agen mingguan

journal.cli.think.preflight.disk = Jurnal Anda kehabisan ruang di disknya ({ $detail }). Perbaikan: kosongkan ruang di disk tersebut, lalu mulai ulang jurnal Anda.

journal.cli.think.preflight.held = { $reason }: { $role_key }{ $role } { $pid_key }{ $pid } { $time_key }{ $started } { $generation_key }{ $generation } { $age_key }{ $age }; gunakan jalur yang dikelola supervisor atau hentikan proses tersebut dengan benar

journal.cli.think.preflight.held.unavailable = { $reason }: { $owner }; gunakan jalur yang dikelola supervisor atau hentikan proses saat ini dengan benar

journal.cli.think.priority.environment = prioritas pekerjaan tidak valid: { $error }

journal.cli.think.priority.syntax = prioritas pekerjaan tidak valid; diharapkan kelompok 1–6 dan waktu sumber

journal.cli.think.repair.segment.missing = segmen perbaikan tidak ada

journal.cli.think.reprocess.record = tidak dapat mencatat hasil pemrosesan ulang: { $error }

journal.cli.think.retry.activity.changed = izin percobaan ulang aktivitas berubah

journal.cli.think.retry.activity.released = aktivitas tidak lagi disisihkan

journal.cli.think.retry.daily.changed = izin percobaan ulang harian berubah

journal.cli.think.retry.daily.missing = izin harian tidak ada

journal.cli.think.retry.daily.released = unit harian tidak lagi ditahan

journal.cli.think.retry.daily.terminal.missing = item akhir harian tidak ada

journal.cli.think.retry.daily.unresolved = percobaan ulang harian belum terselesaikan

journal.cli.think.retry.daily.unused = proses penulis harian tidak menggunakan izin percobaan ulang

journal.cli.think.retry.day.mismatch = tanggal percobaan ulang tidak cocok

journal.cli.think.retry.evidence.missing = bukti percobaan ulang tidak ada

journal.cli.think.retry.permission.changed = izin percobaan ulang berubah

journal.cli.think.retry.raw.coordinate.invalid = koordinat percobaan ulang native tidak valid

journal.cli.think.retry.raw.coordinate.utf8 = koordinat percobaan ulang bukan UTF-8

journal.cli.think.retry.raw.fingerprint.invalid = sidik jari input kegagalan native berformat salah

journal.cli.think.retry.raw.handler.missing = kegagalan native tidak memiliki handler

journal.cli.think.retry.raw.header.incomplete = header pemrosesan native tidak lengkap

journal.cli.think.retry.raw.header.kind = header pemrosesan native bukan objek

journal.cli.think.retry.raw.kind = bukan analisis native

journal.cli.think.retry.raw.parent.missing = output native tidak memiliki direktori induk

journal.cli.think.retry.raw.permission.unused = proses penulis native tidak menggunakan izin percobaan ulang

journal.cli.think.retry.raw.receipt.changed = bukti akhir native berubah

journal.cli.think.retry.raw.receipt.missing = bukti akhir native tidak ada

journal.cli.think.retry.raw.receipt.unpublished = proses penulis native belum mempublikasikan bukti akhir percobaan ulang ini

journal.cli.think.retry.raw.receipt.unreadable = bukti akhir native tidak dapat dibaca

journal.cli.think.retry.raw.record.malformed = item pemrosesan native berformat salah

journal.cli.think.retry.raw.released = output native tidak lagi ditahan

journal.cli.think.retry.raw.schema.unknown = skema pemrosesan native tidak dikenali

journal.cli.think.retry.raw.source.invalid = kegagalan native tidak memiliki nama file sumber yang aman

journal.cli.think.retry.raw.source.mismatch = sumber kegagalan native tidak cocok dengan outputnya

journal.cli.think.retry.segment.changed = izin percobaan ulang segmen berubah

journal.cli.think.retry.talent.disabled = modul pemrosesan yang ditahan tidak lagi aktif

journal.cli.think.retry.talent.dispatch = modul pemrosesan yang ditahan tidak dapat dijalankan

journal.cli.think.retry.talent.segment.missing = segmen tidak lagi ada

journal.cli.think.retry.talent.skipped = modul pemrosesan yang ditahan tidak dapat dicoba ulang

journal.cli.think.routing.log.malformed = tidak dapat membaca pemulihan perutean dari log kesehatan sistem yang berformat salah

journal.cli.think.routing.source.invalid = sumber perutean yang disimpan tidak valid

journal.cli.think.segment.ambiguous = { $count ->
   *[other] segmen ambigu { $day }/{ $segment }: { $count } aliran berbagi nama ini
}

journal.cli.think.sense.complete = Pemrosesan batch selesai

journal.cli.think.sense.config.concurrency = sense: { $handler }.{ $setting } tidak valid; menggunakan default 1

journal.cli.think.sense.config.read = sense: konfigurasi jurnal tidak tersedia: { $error }

journal.cli.think.sense.config.runtime = sense: { $handler }.{ $setting } tidak valid; menggunakan default { $seconds } dtk

journal.cli.think.sense.conflict = { $sense_batch_flag } tidak kompatibel dengan { $options }

journal.cli.think.sense.day = { $sense_batch_flag } memerlukan { $day_flag }

journal.cli.think.sense.day.missing = Direktori hari tidak ditemukan: { $path }

journal.cli.think.sense.deferred = { $quantity ->
   *[other] Pemrosesan batch ditunda: { $deferred } dari { $ran } handler menunggu; file yang belum selesai akan dicoba ulang
}

journal.cli.think.sense.dry.empty = Tidak ada file yang belum diproses ditemukan

journal.cli.think.sense.dry.would.process = { $quantity ->
   *[other] akan memproses { $count } file ({ $breakdown }):
}

journal.cli.think.sense.error.delete = tidak dapat menghapus { $path }: { $error }

journal.cli.think.sense.error.deleted.dirty = pemrosesan ulang menghapus { $path }, tetapi tidak dapat menandai hari { $day } sebagai kotor secara durabel: { $detail }

journal.cli.think.sense.error.failed = { $failed } gagal dari { $ran } dijalankan

journal.cli.think.sense.error.held = lease batch sense untuk hari { $day } sedang dipegang proses lain

journal.cli.think.sense.error.join = Proses pekerja Sense tidak berhenti dengan benar

journal.cli.think.sense.error.lease = kesalahan lease batch sense: { $error }

journal.cli.think.sense.error.runtime = runtime callosum batch tidak tersedia

journal.cli.think.sense.error.scan = tidak dapat memindai { $path }: { $error }

journal.cli.think.sense.error.timeout = batch sense melewati batas waktu setelah { $duration }

journal.cli.think.sense.files = { $quantity ->
   *[other] Ditemukan { $count } file yang belum diproses untuk diproses ({ $extensions })
}

journal.cli.think.sense.interrupted.write = gagal mencatat peristiwa { $event } ke { $path }: { $error }

journal.cli.think.sense.lease.skip = Lease batch Sense untuk hari { $day } sedang dipegang; melewati penyisiran batch

journal.cli.think.sense.nothing = Tidak ada file yang belum diproses ditemukan di { $path }

journal.cli.think.sense.priority.encoding = { $variable } berisi UTF-8 tidak valid

journal.cli.think.sense.processing.day = { $quantity ->
   *[other] Memproses file dari hari { $day } dengan { $jobs } pekerjaan paralel
}

journal.cli.think.sense.processing.segment = { $quantity ->
   *[other] Memproses file dari hari { $day } (segmen: { $segment }) dengan { $jobs } pekerjaan paralel
}

journal.cli.think.sense.refused = batch sense ditolak: { $reason }

journal.cli.think.sense.reprocess.deleted.count = { $quantity ->
   *[other] { $count } file output dihapus
}

journal.cli.think.sense.reprocess.deleted.file = dihapus: { $path }

journal.cli.think.sense.reprocess.dry.empty = tidak ada file untuk dihapus

journal.cli.think.sense.reprocess.dry.would.delete = { $quantity ->
   *[other] akan menghapus { $count } file output:
}

journal.cli.think.sense.reprocess.kept.before.voice.only = { $quantity ->
   *[other] { $count } transkrip yang dibuat sebelum "jangan sertakan suara lain" aktif dipertahankan: nonaktifkan opsi tersebut untuk memproses ulang transkrip itu
}

journal.cli.think.sense.reprocess.kept.only.copy = { $quantity ->
   *[other] { $count } file output yang tidak akan dibuat lagi oleh proses ini dipertahankan
}

journal.cli.think.sense.reprocess.kept.voice.only = { $quantity ->
   *[other] { $count } file output yang dibuat saat "jangan sertakan suara lain" aktif dipertahankan: file tersebut tidak diproses ulang
}

journal.cli.think.sense.retry.changed = input percobaan ulang native berubah

journal.cli.think.sense.retry.handler = handler percobaan ulang native tidak dikenal

journal.cli.think.sense.retry.kind = percobaan ulang bukan analisis native

journal.cli.think.sense.retry.mismatch = handler kegagalan native tidak cocok dengan sumbernya

journal.cli.think.sense.worker.authority = otoritas peluncuran { $handler } tidak dikelola

journal.cli.think.sense.worker.deferred = ditunda (keluar { $code })

journal.cli.think.sense.worker.detail = sense: day={ $day } stream={ $stream } segment={ $segment } file={ $file } error={ $error }

journal.cli.think.sense.worker.exit = { $handler } keluar { $code }

journal.cli.think.sense.worker.failed = gagal (keluar { $code })

journal.cli.think.sense.worker.launch = gagal memulai { $handler }

journal.cli.think.sense.worker.launch.failed = sense: peluncuran { $handler } gagal: { $error }

journal.cli.think.sense.worker.log.tail = sense: log diagnostik handler={ $log } tail={ $tail }

journal.cli.think.sense.worker.log.unreadable = sense: log diagnostik handler={ $log } tidak dapat dibaca: { $error }

journal.cli.think.sense.worker.output.incomplete = { $handler } keluar 0 dengan output belum selesai (output analisis tidak lengkap): { $path }

journal.cli.think.sense.worker.output.nonregular = { $handler } keluar 0 tanpa file output biasa: { $path }

journal.cli.think.sense.worker.output.unfinished = { $handler } keluar 0 dengan output belum selesai ({ $reason }): { $path }

journal.cli.think.sense.worker.output.unreadable = { $handler } keluar 0 tanpa output yang dapat dibaca { $path }: { $error }

journal.cli.think.sense.worker.pool = kumpulan { $handler } tidak tersedia

journal.cli.think.sense.worker.program.executable = current_exe dispatcher { $handler } gagal: { $error }

journal.cli.think.sense.worker.program.missing = dispatcher { $handler } tidak ada: { $path }

journal.cli.think.sense.worker.program.nonexecutable = dispatcher { $handler } tidak dapat dijalankan: { $path }

journal.cli.think.sense.worker.program.nonregular = dispatcher { $handler } bukan file biasa: { $path }

journal.cli.think.sense.worker.status = sense: handler={ $handler } file={ $file } outcome={ $outcome } log={ $log }

journal.cli.think.sense.worker.survivors = sense: process-tree-not-reaped handler={ $handler } reason={ $reason } survivors={ $count }

journal.cli.think.sense.worker.termination = sense: penghentian terkelola gagal handler={ $handler }: { $error }

journal.cli.think.sense.worker.timeout = { $handler } watchdog_timeout setelah { $seconds } dtk

journal.cli.think.sense.worker.watchdog = watchdog gagal atau gagal menunggu proses

journal.cli.think.settle.save = status penyelesaian aktivitas tidak disimpan: { $error }

journal.cli.think.updated.capability = kemampuan pembaruan tertinggal tidak tersedia di platform ini

journal.cli.think.updated.conflict = { $updated_flag } tidak kompatibel dengan { $options }

journal.cli.think.updated.io = I/O pembaruan tertinggal gagal di { $path }: { $error }

journal.cli.think.updated.marker = kesalahan penanda pembaruan tertinggal: { $error }

journal.cli.think.updated.path = kesalahan jalur pembaruan tertinggal: { $error }

journal.cli.think.updated.state = status pembaruan tertinggal berformat salah: { $detail }

journal.cli.think.usage.error = usage: { $syntax }{ $line_break }{ $command }: kesalahan: { $message }

journal.cli.think.validation.activity.incompatible = { $activity_flag } tidak kompatibel dengan { $segment_flag }, { $segments_flag }, dan { $flush_flag }

journal.cli.think.validation.activity.requires.day = { $activity_flag } memerlukan { $day_flag }

journal.cli.think.validation.activity.requires.facet = { $activity_flag } memerlukan { $facet_flag }

journal.cli.think.validation.cadence.incompatible = { $cadence_flag } tidak kompatibel dengan { $segment_flag }, { $segments_flag }, { $activity_flag }, { $flush_flag }, dan { $weekly_flag }

journal.cli.think.validation.daily.only = { $daily_only_flag } memerlukan { $day_flag } dan tidak dapat digabung dengan mode pemikiran lain

journal.cli.think.validation.facet.requires.activity = { $facet_flag } memerlukan { $activity_flag }

journal.cli.think.validation.flush.incompatible = { $flush_flag } tidak kompatibel dengan { $segments_flag } dan { $refresh_flag }

journal.cli.think.validation.flush.requires.segment = { $flush_flag } memerlukan { $segment_flag }

journal.cli.think.validation.multi.worker.unlimited.jobs = { $jobs_flag } 0 tidak kompatibel dengan { $segments_flag } yang memakai beberapa pekerja; atur { $jobs_flag } ke batas positif atau { $segment_workers_flag } 1

journal.cli.think.validation.no.activity.prompts.with.activity = { $no_activity_prompts_flag } tidak dapat digabung dengan { $activity_flag }

journal.cli.think.validation.reactivate.incompatible.refresh = { $reactivate_flag } tidak kompatibel dengan { $refresh_flag }

journal.cli.think.validation.reactivate.requires.activity = { $reactivate_flag } memerlukan { $activity_flag }

journal.cli.think.validation.repair.segment = { $repair_segment_flag } memerlukan { $day_flag } dan { $segment_flag } dan tidak dapat digabung dengan mode pemikiran lain

journal.cli.think.validation.retry.unit = { $retry_unit_flag } memerlukan { $day_flag } dan { $retry_cause_flag } tanpa mode pemikiran lain

journal.cli.think.validation.segment.workers.range = { $segment_workers_flag } harus berada di antara 1 dan 32

journal.cli.think.validation.segments.incompatible = { $segments_flag } tidak kompatibel dengan { $segment_flag } dan { $facet_flag }

journal.cli.think.validation.settle.incompatible = { $settle_flag } tidak kompatibel dengan { $segment_flag }, { $segments_flag }, { $activity_flag }, { $flush_flag }, { $refresh_flag }, { $weekly_flag }, dan { $cadence_flag }

journal.cli.think.validation.weekly.incompatible = { $weekly_flag } tidak kompatibel dengan { $segment_flag }, { $segments_flag }, { $activity_flag }, dan { $flush_flag }

journal.cli.think.validation.work.intent = { $work_intent_flag } memerlukan permintaan harian dari awal

journal.cli.think.wait.cortex = gagal menunggu cortex: { $error }

journal.cli.think.wait.failed = gagal menunggu: { $error }

journal.cli.doctor.durability.action.restored.v2 = minta bantuan untuk mengembalikan atau mengeluarkan file yang tidak dapat dicocokkan dengan rekaman saat pemulihan: { $support_link }

journal.cli.doctor.journal.disk.space.available = { $free } kosong di tempat jurnal Anda berada ({ $path }; peringatan di bawah { $floor })

journal.cli.doctor.journal.disk.space.low = hanya { $free } kosong di tempat jurnal Anda berada ({ $path }; { $used }% terpakai; peringatan di bawah { $floor })

journal.cli.doctor.journal.disk.space.low.fix = kosongkan ruang di drive tempat jurnal Anda berada

journal.cli.doctor.journal.disk.space.unknown = tidak dapat memeriksa ruang kosong di tempat jurnal Anda berada ({ $path })

journal.cli.doctor.journal.disk.space.unknown.error = tidak dapat memeriksa ruang kosong di tempat jurnal Anda berada ({ $path }): { $error }

journal.cli.doctor.journal.disk.space.unknown.fix = pastikan { $path } dapat diakses, dan periksa ruang kosong di drive tersebut secara langsung

journal.cli.setup.clean.confirm.detail.clear.if.present = menghapus jika ada

journal.cli.setup.clean.confirm.detail.service.check = memeriksa dan menghentikan layanan yang berjalan

journal.cli.setup.clean.confirm.detail.service.linux = menghentikan dan menonaktifkan layanan

journal.cli.setup.clean.confirm.detail.service.macos = melepas layanan jika dimuat dan menghapus file plist-nya

journal.cli.setup.clean.confirm.detail.updates.off = menonaktifkan pembaruan otomatis

journal.cli.setup.clean.confirm.detail.windows.task = menghentikan dan menghapus tugas

journal.cli.setup.clean.confirm.header.none = { $command } tidak menemukan item untuk dihapus pada instalasi ini; semua yang di bawah sudah tidak ada atau bertanda [{ $keep_marker }].

journal.cli.setup.clean.confirm.header.remove = { $command } berencana menghapus item bertanda [{ $remove_marker }] di bawah ini, dan mempertahankan item bertanda [{ $keep_marker }].

journal.cli.setup.clean.confirm.label.agent.skill = skill agen

journal.cli.setup.clean.confirm.label.config = konfigurasi

journal.cli.setup.clean.confirm.label.launcher = peluncur perintah

journal.cli.setup.clean.confirm.label.launcher.older = peluncur perintah lama

journal.cli.setup.clean.confirm.label.package.receipt = bukti instalasi paket

journal.cli.setup.clean.confirm.label.rclone.cache = cache { $tool }

journal.cli.setup.clean.confirm.label.service = layanan latar belakang

journal.cli.setup.clean.confirm.label.setup.backups = cadangan peluncur penyiapan

journal.cli.setup.clean.confirm.label.setup.state = status penyiapan jurnal

journal.cli.setup.clean.confirm.label.skills.lock = lock file skill

journal.cli.setup.clean.confirm.label.skills.state = status skill

journal.cli.setup.clean.confirm.label.update.service = layanan pembaruan otomatis

journal.cli.setup.clean.confirm.label.update.timer = timer pembaruan otomatis

journal.cli.setup.clean.confirm.label.windows.app.icon = ikon aplikasi jurnal

journal.cli.setup.clean.confirm.label.windows.app.settings = pengaturan aplikasi jurnal

journal.cli.setup.clean.confirm.label.windows.app.settings.temp = pengaturan sementara aplikasi jurnal

journal.cli.setup.clean.confirm.label.windows.app.window = data jendela aplikasi jurnal

journal.cli.setup.clean.confirm.label.windows.resume.entry = entri pelanjutan saat masuk

journal.cli.setup.clean.confirm.label.windows.resume.script = skrip pelanjutan saat masuk

journal.cli.setup.clean.confirm.label.windows.task = tugas terjadwal

journal.cli.setup.clean.confirm.label.windows.task.xml = definisi tugas latar belakang

journal.cli.setup.clean.confirm.label.windows.update.receipt = bukti pembaruan

journal.cli.setup.clean.confirm.marker.keep = pertahankan

journal.cli.setup.clean.confirm.marker.remove = hapus

journal.cli.setup.clean.confirm.note.none = jurnal Anda sendiri tidak tersentuh. jika ada langkah yang gagal, pembersihan berhenti dan langkah berikutnya dilewati; jika semua langkah berhasil, instalasi ini ditandai sebagai sudah dicopot.

journal.cli.setup.clean.confirm.note.remove = jurnal Anda sendiri tidak tersentuh. jika ada langkah yang gagal, pembersihan berhenti dan langkah berikutnya dilewati.

journal.cli.setup.clean.confirm.reason.journal = bagian dari jurnal Anda

journal.cli.setup.clean.confirm.reason.launcher.other = bukan peluncur instalasi ini

journal.cli.setup.clean.confirm.reason.launcher.step.skipped = dilewati bersama peluncur perintah

journal.cli.setup.clean.confirm.reason.mismatch = pemeriksaan instalasi tidak cocok

journal.cli.setup.clean.confirm.reason.not.file = seharusnya berupa file di sini

journal.cli.setup.clean.confirm.reason.not.folder = bukan folder biasa

journal.cli.setup.clean.confirm.reason.other.install = masih digunakan instalasi lain

journal.cli.setup.clean.confirm.reason.other.install.unknown = tidak dapat memeriksa instalasi lain

journal.cli.setup.clean.confirm.reason.service.step.skipped = dilewati bersama layanan latar belakang

journal.cli.setup.clean.confirm.reason.skill.modified = berbeda dari skill instalasi ini

journal.cli.setup.clean.confirm.reason.skill.other = bukan skill instalasi ini

journal.cli.setup.clean.confirm.reason.unverified = tidak dapat memverifikasi item ini; langkah mungkin gagal

journal.cli.setup.clean.confirm.reason.worktree = dilewati di worktree git

journal.cli.setup.clean.confirm.row = { $indent }{ $marker } { $label }: { $target }

journal.cli.setup.clean.confirm.row.detail = { $indent }{ $marker } { $label }: { $target } ({ $detail })

journal.cli.setup.clean.confirm.target.windows.task = tugas latar belakang windows

journal.cli.doctor.skill.state.conflict.fix = pindahkan { $paths } ke tempat lain jika Anda ingin menggunakan versi { $brand } di sana, lalu jalankan { $command }

journal.cli.doctor.skill.state.install.project = jalankan { $command }

journal.cli.doctor.skill.state.link.outdated = { $skill } usang di { $path }

journal.cli.doctor.skill.state.mixed.fix = jalankan { $command } untuk memperbarui selebihnya; pindahkan { $paths } ke tempat lain terlebih dahulu jika Anda ingin menggunakan versi { $brand } di sana

journal.cli.setup.narrate.step.warning = solstone journal setup: peringatan { $name }: { $message }

journal.cli.think.sense.reprocess.kept.waiting.speech = { $quantity ->
   *[other] { $count } transkrip yang belum dapat ditranskripsi ulang dipertahankan. pengaturan transkripsi menampilkan apa yang sedang ditunggu. jalankan perintah ini lagi setelah transkrip tersebut siap
}

journal.cli.importer.body.apple.space.estimate = impor ini mungkin perlu sekitar { $need } ruang kosong. disk memiliki { $free } ruang kosong. impor tetap berjalan.

journal.cli.signin.store.locked = keyring di komputer yang menjalankan jurnal Anda terkunci. buka kuncinya lalu coba lagi.

journal.cli.signin.store.unavailable = saat ini jurnal Anda tidak dapat membuka penyimpanan kunci di komputer yang menjalankan jurnal Anda. coba lagi sebentar lagi.

journal.cli.think.plan.muted = dilewati { $name } karena faset dijeda: { $facets }

journal.cli.think.plan.no.active = dilewati { $name } karena tidak ada faset yang aktif

journal.cli.doctor.parakeet.not.used = jurnal ini tidak menggunakan Parakeet di komputer ini

journal.cli.setup.clean.confirm.label.recognition.files = file pengenalan ucapan dan teks

journal.cli.setup.clean.reason.journal.running = jurnal Anda masih berjalan. tutup aplikasi jurnal, atau hentikan jurnal jika Anda memulainya di terminal, lalu jalankan perintah ini lagi

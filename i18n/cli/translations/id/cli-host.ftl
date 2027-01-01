journal.cli.check.disk.error = ruang kosong di { $path } tidak dapat diverifikasi: { $message }

journal.cli.check.disk.free = { $gb } GB kosong di { $path } (perlu 20 GB)

journal.cli.check.disk.low = jurnal dan model lokal perlu setidaknya 20 GB kosong — { $path } memiliki { $gb } GB

journal.cli.check.disk.overflow = overflow ruang kosong

journal.cli.check.feedback = Merasa hasil pembacaan ini tidak tepat untuk komputer Anda? Kami menyambut patch — { $url }

journal.cli.check.gpu.absent = tidak ada GPU yang dapat digunakan — model lokal bawaan memerlukan GPU perangkat keras

journal.cli.check.gpu.absent.linux = tidak ada GPU yang dapat digunakan — model lokal bawaan memerlukan GPU perangkat keras minimal 6 GB

journal.cli.check.gpu.cuda.integrity = kegagalan integritas runtime CUDA

journal.cli.check.gpu.low.linux = GPU { $gpu } memiliki { $gb } GB — model lokal bawaan memerlukan minimal 6 GB

journal.cli.check.gpu.low.windows = GPU { $gpu } memiliki { $gb } GB; model lokal bawaan memerlukan minimal 6 GB

journal.cli.check.gpu.nvidia = GPU NVIDIA dengan { $gb } GB

journal.cli.check.gpu.nvidia.cpu = GPU NVIDIA dengan { $gb } GB; model berjalan di GPU Anda; transkripsi berjalan di CPU Anda di komputer ini

journal.cli.check.gpu.nvidia.low = GPU NVIDIA memiliki { $gb } GB — model lokal bawaan memerlukan minimal 6 GB

journal.cli.check.gpu.nvidia.unknown = GPU NVIDIA terdeteksi tetapi memorinya tidak dapat dibaca — kesiapan GPU tidak diketahui

journal.cli.check.gpu.readiness.unknown = kesiapan GPU tidak dapat ditentukan: { $error }

journal.cli.check.gpu.render.permission = node render GPU ada di bawah { $path }, tetapi akun Anda tidak dapat membukanya. tambahkan diri Anda ke grup render dengan `{ $repair }`, mulai ulang komputer, lalu jalankan `{ $command }` lagi

journal.cli.check.gpu.unified = GPU NVIDIA dengan { $gb } GB (memori terpadu)

journal.cli.check.gpu.unified.cpu = GPU NVIDIA dengan { $gb } GB (memori terpadu); model berjalan di GPU Anda; transkripsi berjalan di CPU Anda di komputer ini

journal.cli.check.gpu.unknown = tidak dapat membaca memori GPU. pemikiran lokal memerlukan minimal 6 GB

journal.cli.check.gpu.vulkan = GPU Vulkan { $gpu } dengan { $gb } GB

journal.cli.check.gpu.vulkan.cpu = GPU Vulkan { $gpu } dengan { $gb } GB; model berjalan di GPU Anda; transkripsi berjalan di CPU Anda di komputer ini

journal.cli.check.gpu.vulkan.incomplete = GPU NVIDIA tidak ditemukan dan probe Vulkan tidak selesai — kesiapan GPU tidak diketahui

journal.cli.check.label.ced = ced

journal.cli.check.label.disk = disk

journal.cli.check.label.gpu = gpu

journal.cli.check.label.memory = memori

journal.cli.check.label.platform = platform

journal.cli.check.label.ram = ram

journal.cli.check.label.rfdetr = rfdetr

journal.cli.check.marker.blocked = [diblokir]

journal.cli.check.marker.ok = [ok]

journal.cli.check.marker.unknown = [tidak diketahui]

journal.cli.check.marker.warn = [peringatan]

journal.cli.check.memory.available = memori total cukup, tetapi hanya { $gb } GB yang kosong saat ini — tutup beberapa aplikasi sebelum model lokal dimuat

journal.cli.check.memory.eligible = { $gb } GB memori memenuhi batas minimum 16 GB

journal.cli.check.memory.minimum = Apple Silicon memerlukan minimal 16 GB memori untuk model lokal bawaan (Mac ini memiliki { $gb } GB)

journal.cli.check.memory.unknown = memori yang tersedia tidak dapat diverifikasi

journal.cli.check.overall.blocked = Belum siap — komputer ini belum dapat menjalankan model lokal bawaan.

journal.cli.check.overall.ready = Siap — selanjutnya, instal jurnal:  lihat { $file }

journal.cli.check.overall.warning = Sebagian besar sudah siap (lihat peringatan di atas) — Anda dapat menginstal jurnal:  lihat { $file }

journal.cli.check.platform.apple = Apple Silicon macOS (arm64)

journal.cli.check.platform.intel = Mac Intel tidak didukung — gunakan Mac Apple Silicon, atau jalankan jurnal di Linux yang didukung.

journal.cli.check.platform.linux = Linux ({ $arch })

journal.cli.check.platform.unsupported = { $os }/{ $arch } belum dapat menjalankan model lokal bawaan. platform yang didukung adalah apple silicon macos, x86_64/aarch64 linux dan x86_64/aarch64 windows.

journal.cli.check.platform.windows = Windows ({ $arch })

journal.cli.check.ram.low = { $gb } GB memori sistem tergolong rendah — 8 GB atau lebih disarankan

journal.cli.check.ram.total = { $gb } GB memori sistem

journal.cli.check.ram.unknown = memori sistem tidak dapat diverifikasi

journal.cli.check.title = { $command } — dapatkah komputer ini menjalankan jurnal dengan model lokal bawaan?

journal.cli.depict.admission = admisi proses jurnal gagal: { $detail }

journal.cli.depict.admission.binding.mismatch = ikatan instalasi peluncuran tidak cocok

journal.cli.depict.admission.birth.invalid = waktu mulai proses { $linux } memiliki { $boot } dengan format salah

journal.cli.depict.admission.birth.position = waktu mulai proses { $linux } memiliki { $boot } dengan format salah di baris { $line } kolom { $column }

journal.cli.depict.admission.byte.count = pipe peluncuran mengembalikan jumlah byte yang tidak valid

journal.cli.depict.admission.cleanup.pending = pembersihan { $io } peluncuran sebelumnya belum selesai

journal.cli.depict.admission.commit.mismatch = commit admisi peluncuran tidak cocok

journal.cli.depict.admission.deadline.elapsed = tenggat peluncuran sudah lewat

journal.cli.depict.admission.deadline.invalid = tenggat peluncuran { $windows } kedaluwarsa atau tidak valid

journal.cli.depict.admission.descriptor.encoding = deskriptor peluncuran { $windows } bukan { $unicode }

journal.cli.depict.admission.descriptor.size = deskriptor peluncuran { $windows } terlalu besar

journal.cli.depict.admission.endpoint = endpoint peluncuran tidak valid

journal.cli.depict.admission.entry.hosted = tugas terinstal di titik masuk hosted

journal.cli.depict.admission.entry.mismatch = varian peluncuran atau tindakan terinstal tidak cocok

journal.cli.depict.admission.frame.size = ukuran frame peluncuran tidak valid

journal.cli.depict.admission.grant.access = akses atau jenis handle peluncuran tidak cocok dengan izin aksesnya

journal.cli.depict.admission.grant.disk = izin akses peluncuran bukan file disk

journal.cli.depict.admission.grant.duplicate = handle peluncuran atau jenis izin akses duplikat

journal.cli.depict.admission.grant.ordinary = izin akses peluncuran bukan file disk biasa

journal.cli.depict.admission.guard.duplicate = pengaman instalasi: pengaman identitas { $field } duplikat

journal.cli.depict.admission.guard.encoding = pengaman instalasi bukan { $unicode }

journal.cli.depict.admission.guard.invalid = pengaman instalasi: pengaman identitas { $field } tidak valid

journal.cli.depict.admission.guard.mismatch = tuple pengaman peluncuran berbeda dari pengaman yang diwariskan

journal.cli.depict.admission.guard.missing = pengaman instalasi: kolom pengaman identitas tidak lengkap

journal.cli.depict.admission.handle.invalid = handle yang ditransfer tidak valid

journal.cli.depict.admission.identity.io.local.folder = resolusi folder standar { $local_data }: { $error }

journal.cli.depict.admission.identity.io.marker.clone = pengklonan penanda adopsi: { $error }

journal.cli.depict.admission.identity.io.marker.read = pembacaan penanda adopsi: { $error }

journal.cli.depict.admission.identity.io.marker.stat = pemeriksaan status penanda adopsi: { $error }

journal.cli.depict.admission.identity.io.namespace.read = pembacaan direktori namespace: { $error }

journal.cli.depict.admission.identity.io.owner.open = pembukaan direktori pemilik: { $error }

journal.cli.depict.admission.identity.io.record.read = pembacaan item identitas: { $error }

journal.cli.depict.admission.identity.io.record.stat = pemeriksaan status item identitas: { $error }

journal.cli.depict.admission.identity.io.root = kanonisasi root: { $error }

journal.cli.depict.admission.identity.io.storage.attrs = kueri atribut penyimpanan: { $error }

journal.cli.depict.admission.identity.io.storage.file = pembukaan file penyimpanan: { $error }

journal.cli.depict.admission.identity.io.storage.identity = kueri identitas penyimpanan: { $error }

journal.cli.depict.admission.identity.io.storage.lock = penguncian penyimpanan identitas: { $error }

journal.cli.depict.admission.identity.io.storage.open = pembukaan direktori penyimpanan: { $error }

journal.cli.depict.admission.identity.local.encoding = folder standar { $local_data } bukan { $utf } yang valid

journal.cli.depict.admission.identity.marker.content = penanda adopsi memiliki konten tidak valid

journal.cli.depict.admission.identity.marker.missing = item yang di-commit tidak memiliki penanda adopsi

journal.cli.depict.admission.identity.marker.orphan = penanda adopsi tanpa entri

journal.cli.depict.admission.identity.marker.size = penanda adopsi memiliki ukuran tidak valid

journal.cli.depict.admission.identity.namespace.child = sub-entri namespace tidak diketahui

journal.cli.depict.admission.identity.owner.poisoned = koordinator pemilik tercemar

journal.cli.depict.admission.identity.path.device = jalur verbatim dan jalur perangkat { $windows } tidak diterima

journal.cli.depict.admission.identity.path.encoding = jalur { $windows } bukan { $utf } yang valid

journal.cli.depict.admission.identity.path.escape = jalur { $windows } berada di luar root absolutnya

journal.cli.depict.admission.identity.path.nul = jalur { $windows } memuat { $nul } di dalamnya

journal.cli.depict.admission.identity.path.relative = jalur { $windows } harus lengkap dan absolut

journal.cli.depict.admission.identity.path.server = jalur { $unc } { $windows } tidak memiliki server

journal.cli.depict.admission.identity.path.share = jalur { $unc } { $windows } tidak memiliki folder berbagi

journal.cli.depict.admission.identity.path.size = jalur melebihi { $limit } byte

journal.cli.depict.admission.identity.prepared = item identitas instalasi sudah disiapkan

journal.cli.depict.admission.identity.record.missing = item namespace tidak ada

journal.cli.depict.admission.identity.record.size = item identitas melebihi batas

journal.cli.depict.admission.identity.root.mismatch = item tidak mengikat root yang diminta

journal.cli.depict.admission.identity.storage.directory = jalur penyimpanan bukan direktori

journal.cli.depict.admission.identity.storage.file = jalur penyimpanan bukan file biasa

journal.cli.depict.admission.identity.storage.reparse = jalur penyimpanan adalah reparse point

journal.cli.depict.admission.identity.tombstoned = item identitas instalasi ditandai terhapus

journal.cli.depict.admission.nonce = nonce endpoint peluncuran tidak valid

journal.cli.depict.admission.obsolete = penanda peluncuran { $windows } sudah usang

journal.cli.depict.admission.offer.mismatch = asal-usul penawaran peluncuran tidak cocok

journal.cli.depict.admission.parent.mismatch = server peluncuran bukan proses induk langsung yang tepat

journal.cli.depict.admission.parent.provenance = asal-usul peluncuran induk tidak valid

journal.cli.depict.admission.peer.unverified = peer pipe peluncuran tidak dapat diverifikasi masih aktif

journal.cli.depict.admission.process.creation = { $filetime } pembuatan proses { $windows } saat ini tidak tersedia

journal.cli.depict.admission.process.signaled = proses { $windows } saat ini sudah diberi sinyal

journal.cli.depict.admission.provenance = asal-usul peluncuran tidak valid

journal.cli.depict.admission.record.ascii = item identitas bukan { $ascii }

journal.cli.depict.admission.record.checksum = checksum item identitas tidak cocok

journal.cli.depict.admission.record.field = { $field } item identitas tidak valid

journal.cli.depict.admission.record.lines = item identitas tidak tepat delapan baris { $linefeed }

journal.cli.depict.admission.record.size = item identitas melebihi { $size }

journal.cli.depict.admission.root.missing = file executable peluncuran tidak memiliki root instalasi

journal.cli.depict.admission.server.mismatch = identitas server pipe peluncuran tidak cocok

journal.cli.depict.admission.snapshot.absent = proses saat ini tidak ada di snapshot induk

journal.cli.depict.admission.task.provenance = asal-usul tugas terinstal tidak valid

journal.cli.depict.admission.wait.complete = penungguan { $io } peluncuran gagal: { $error }; pembatalan { $io } selesai

journal.cli.depict.admission.wait.deadline.complete = tenggat peluncuran sudah lewat; pembatalan { $io } selesai

journal.cli.depict.admission.wait.deadline.incomplete = tenggat peluncuran sudah lewat; pembersihan { $io } belum selesai dan dipertahankan

journal.cli.depict.admission.wait.incomplete = penungguan { $io } peluncuran gagal: { $error }; pembersihan { $io } belum selesai dan dipertahankan

journal.cli.depict.detection.unavailable = Deteksi objek tidak tersedia. Jalankan `{ $command }` untuk memeriksa atau memperbaiki aset { $engine }.

journal.cli.depict.detection.unavailable.windows = deteksi objek tidak tersedia. perbaiki atau instal ulang jurnal Anda.

journal.cli.depict.help = usage: { $syntax }

journal.cli.depict.input.kind = bukan gambar: { $path }. tidak ada yang diubah. pilih file gambar sebagai gantinya.

journal.cli.depict.metadata.invalid = depict native: { $format } { $variable } tidak valid

journal.cli.describe.cancelled = describe dibatalkan

journal.cli.describe.decode.failed = gagal mendekode video: { $path }

journal.cli.describe.deferred = describe ditunda

journal.cli.describe.deferred.reason = describe ditunda: { $reason }

journal.cli.describe.faces.skipped = pengayaan wajah dilewati: { $kind }

journal.cli.describe.file.encoding = jalur video harus memiliki nama file { $encoding }

journal.cli.describe.input.kind = bukan rekaman layar atau gambar: { $path }. tidak ada yang diubah. pilih file video atau gambar sebagai gantinya.

journal.cli.describe.output.encode = gagal mengodekan output: { $error }

journal.cli.describe.output.write = gagal menulis output: { $error }

journal.cli.describe.path.config = tidak dapat membaca jalur jurnal: { $reason }

journal.cli.describe.path.home = tidak dapat me-resolve direktori home: { $reason }

journal.cli.describe.pipeline.flat.bound = nama direktori terikat sudah ada dan bukan direktori

journal.cli.describe.pipeline.flat.create.flat.directory.child = pembuatan subdirektori datar gagal untuk { $path }: { $detail }

journal.cli.describe.pipeline.flat.normal = nama harus berupa satu komponen biasa

journal.cli.describe.pipeline.flat.read.flat.directory.identity = pembacaan identitas direktori datar gagal untuk { $path }: { $detail }

journal.cli.describe.pipeline.flat.relative = jalur harus berupa rangkaian komponen portabel biasa yang tidak kosong

journal.cli.describe.pipeline.flat.revalidate.flat.directory = validasi ulang direktori datar gagal untuk { $path }: { $detail }

journal.cli.describe.pipeline.flat.stat.flat.directory.descendant = pemeriksaan status turunan direktori datar gagal untuk { $path }: { $detail }

journal.cli.describe.pipeline.flat.stat.opened.flat.directory.descendant = pemeriksaan status turunan direktori datar yang dibuka gagal untuk { $path }: { $detail }

journal.cli.describe.pipeline.flat.utf8 = nama bukan teks { $encoding } yang valid

journal.cli.describe.pipeline.frames.failed = semua permintaan frame describe gagal

journal.cli.describe.pipeline.install.observe.installed.destination.after.move = { $path }: pemeriksaan tujuan yang terinstal setelah pemindahan: { $detail }

journal.cli.describe.pipeline.install.reconcile.install.after.failed.move = { $path }: rekonsiliasi instalasi setelah pemindahan gagal: { $detail }

journal.cli.describe.pipeline.install.revalidate.install.paths.after.move = { $path }: validasi ulang jalur instalasi setelah pemindahan: { $detail }

journal.cli.describe.pipeline.jobs = { $flag } harus positif

journal.cli.describe.pipeline.merge.frame = frame penggabungan tidak ada

journal.cli.describe.pipeline.metadata.object = { $segment_meta } harus berupa objek

journal.cli.describe.pipeline.ocr.coverage = cakupan { $ocr } layar tidak lengkap; diagnostik frame pribadi mencatat bagian yang kosong

journal.cli.describe.pipeline.ocr.publication = publikasi { $ocr } layar gagal: { $kind }

journal.cli.describe.pipeline.ocr.retire = agregat usang { $ocr } layar tidak dapat dihapus: { $kind }

journal.cli.describe.pipeline.parent = video tidak memiliki direktori induk

journal.cli.describe.pipeline.progress = jendela frame describe tidak mengalami progres

journal.cli.describe.pipeline.publish.anchor.is.not.a.mount.manager.volume.guid.path = jangkar bukan jalur { $guid } volume { $manager }

journal.cli.describe.pipeline.publish.changed = publikasi yang disiapkan berubah

journal.cli.describe.pipeline.publish.component = komponen akhir publikasi bukan komponen biasa

journal.cli.describe.pipeline.publish.current.directory.is.not.valid.utf = direktori saat ini bukan { $encoding } yang valid

journal.cli.describe.pipeline.publish.destination = tujuan publikasi bukan file biasa

journal.cli.describe.pipeline.publish.destination.already.identifies.the.source.file = tujuan sudah mengidentifikasi file sumber

journal.cli.describe.pipeline.publish.destination.changed.during.publication = tujuan berubah saat publikasi

journal.cli.describe.pipeline.publish.destination.has.no.normal.name = tujuan tidak memiliki nama biasa

journal.cli.describe.pipeline.publish.destination.is.a.reparse.point = tujuan adalah reparse point

journal.cli.describe.pipeline.publish.destination.is.not.a.regular.file = tujuan bukan file biasa

journal.cli.describe.pipeline.publish.identity = identitas publikasi yang disiapkan berubah

journal.cli.describe.pipeline.publish.identity.value.out.of.range = nilai identitas di luar rentang

journal.cli.describe.pipeline.publish.install.publication.exhausted = upaya publikasi instalasi habis

journal.cli.describe.pipeline.publish.leaf = komponen akhir publikasi tidak ada

journal.cli.describe.pipeline.publish.mode.exceeds.o = mode melebihi { $octal }

journal.cli.describe.pipeline.publish.move.spelling.contains.an.interior.nul = ejaan pemindahan memuat { $nul } di dalamnya

journal.cli.describe.pipeline.publish.parent = direktori induk publikasi tidak ada

journal.cli.describe.pipeline.publish.path = { $path }: { $detail }

journal.cli.describe.pipeline.publish.publication.path.is.not.valid.utf = jalur publikasi bukan { $encoding } yang valid

journal.cli.describe.pipeline.publish.published.destination.identity.does.not.match.the.live.source = identitas tujuan yang dipublikasikan tidak cocok dengan sumber aktif

journal.cli.describe.pipeline.publish.published.destination.is.not.a.regular.file = tujuan yang dipublikasikan bukan file biasa

journal.cli.describe.pipeline.publish.published.destination.name.is.absent = nama tujuan yang dipublikasikan tidak ada

journal.cli.describe.pipeline.publish.source.and.destination.are.on.different.volumes = sumber dan tujuan berada di volume berbeda

journal.cli.describe.pipeline.publish.source.and.destination.name.the.same.file = sumber dan tujuan merujuk ke file yang sama

journal.cli.describe.pipeline.publish.source.has.no.normal.name = sumber tidak memiliki nama biasa

journal.cli.describe.pipeline.publish.source.identity.changed.before.publication = identitas sumber berubah sebelum publikasi

journal.cli.describe.pipeline.publish.source.identity.is.negative = identitas sumber bernilai negatif

journal.cli.describe.pipeline.publish.source.name.changed.before.publication = nama sumber berubah sebelum publikasi

journal.cli.describe.pipeline.publish.source.name.is.absent.before.publication = nama sumber tidak ada sebelum publikasi

journal.cli.describe.pipeline.publish.sync = sinkronisasi direktori induk publikasi describe gagal: { $error }

journal.cli.describe.pipeline.publish.uncertain = { $path }: { $operation }: { $detail }

journal.cli.describe.pipeline.reappear = frame describe { $frame } tidak muncul lagi dengan stempel waktu yang sama

journal.cli.describe.pipeline.record.parent.changed = direktori induk teks layar berubah

journal.cli.describe.pipeline.record.parent.plain = direktori induk teks layar bukan direktori biasa

journal.cli.describe.pipeline.reopen = describe tidak dapat membuka ulang video untuk membuat muatan frame

journal.cli.describe.pipeline.resize = gagal mengubah ukuran frame kategorisasi

journal.cli.describe.pipeline.response.id = respons sesi tidak menyertakan id

journal.cli.describe.pipeline.response.unmatched = respons tidak berkorelasi

journal.cli.describe.pipeline.retry.binding = binding frame percobaan ulang { $ocr } berubah

journal.cli.describe.pipeline.retry.evidence.missing = bukti percobaan ulang tidak ada

journal.cli.describe.pipeline.retry.handler = handler kegagalan native berubah

journal.cli.describe.pipeline.retry.id = identitas percobaan ulang native bukan { $encoding }

journal.cli.describe.pipeline.retry.incomplete = percobaan ulang { $ocr } tidak mencapai frame terakhir yang memenuhi syarat

journal.cli.describe.pipeline.retry.input.changed = input percobaan ulang berubah saat dibaca

journal.cli.describe.pipeline.retry.input.regular = input percobaan ulang bukan file biasa

journal.cli.describe.pipeline.retry.io.allocate = tidak dapat mengalokasikan file penyiapan

journal.cli.describe.pipeline.retry.io.dest.namespace = namespace tujuan berubah sebelum publikasi

journal.cli.describe.pipeline.retry.io.file.kind = entri bukan file biasa

journal.cli.describe.pipeline.retry.io.file.reparse = entri adalah reparse point

journal.cli.describe.pipeline.retry.io.fsync = fsync direktori induk terganggu untuk { $path }: { $error }

journal.cli.describe.pipeline.retry.io.parent.identity = identitas direktori induk terikat berubah sebelum publikasi

journal.cli.describe.pipeline.retry.io.parent.kind = direktori induk bukan direktori asli

journal.cli.describe.pipeline.retry.io.parent.rename = nama jalur direktori induk berubah sebelum publikasi

journal.cli.describe.pipeline.retry.io.parent.reparse = direktori induk adalah reparse point

journal.cli.describe.pipeline.retry.io.prepare = identitas file penyiapan berubah saat disiapkan

journal.cli.describe.pipeline.retry.io.stage.identity = identitas file penyiapan berubah sebelum publikasi

journal.cli.describe.pipeline.retry.io.stage.namespace = namespace file penyiapan berubah sebelum publikasi

journal.cli.describe.pipeline.retry.io.tmp = tidak dapat mengalokasikan file sementara unik

journal.cli.describe.pipeline.retry.journal = jurnal percobaan ulang native tidak cocok

journal.cli.describe.pipeline.retry.open = tidak dapat membuka ulang video untuk percobaan ulang { $ocr }

journal.cli.describe.pipeline.retry.permission.changed = izin percobaan ulang native berubah

journal.cli.describe.pipeline.retry.permission.missing = izin percobaan ulang native tidak ada

journal.cli.describe.pipeline.root.canonicalize.journal.root = kanonisasi direktori root jurnal: { $detail }

journal.cli.describe.pipeline.root.cloud.files.sync.root.status.could.not.be.verified = status root sinkronisasi { $cloud_files } tidak dapat diverifikasi

journal.cli.describe.pipeline.root.filesystem.is.not.ntfs.or.refs = sistem file bukan { $ntfs } atau { $refs }

journal.cli.describe.pipeline.root.filesystem.type.could.not.be.verified = jenis sistem file tidak dapat diverifikasi

journal.cli.describe.pipeline.root.journal.root.contains.a.reparse.point = direktori root jurnal memuat reparse point

journal.cli.describe.pipeline.root.journal.root.contains.an.interior.nul = direktori root jurnal memuat { $nul } di dalamnya

journal.cli.describe.pipeline.root.journal.root.has.an.invalid.portable.name = direktori root jurnal memiliki nama portabel tidak valid

journal.cli.describe.pipeline.root.journal.root.is.a.cloud.files.sync.root = direktori root jurnal adalah root sinkronisasi { $cloud_files }

journal.cli.describe.pipeline.root.journal.root.is.a.reparse.point = direktori root jurnal adalah reparse point

journal.cli.describe.pipeline.root.journal.root.is.on.a.non.local.volume = direktori root jurnal berada di volume nonlokal

journal.cli.describe.pipeline.root.journal.root.is.on.a.ram.disk = direktori root jurnal berada di disk { $ram }

journal.cli.describe.pipeline.root.journal.root.is.on.removable.or.optical.media = direktori root jurnal berada di media lepas-pasang atau optik

journal.cli.describe.pipeline.root.journal.root.must.be.lexically.canonical = direktori root jurnal harus kanonis secara leksikal

journal.cli.describe.pipeline.root.journal.root.must.use.a.fully.qualified.drive.path = direktori root jurnal harus menggunakan jalur drive lengkap

journal.cli.describe.pipeline.root.journal.root.volume.type.is.unknown = jenis volume direktori root jurnal tidak diketahui

journal.cli.describe.pipeline.root.open.filesystem.root = pembukaan root sistem file: { $detail }

journal.cli.describe.pipeline.root.open.journal.directory = pembukaan direktori jurnal: { $detail }

journal.cli.describe.pipeline.root.open.journal.root = pembukaan direktori root jurnal: { $detail }

journal.cli.describe.pipeline.root.open.journal.root.ancestor = pembukaan direktori di atas direktori root jurnal: { $detail }

journal.cli.describe.pipeline.root.open.journal.root.namespace.watch = pembukaan deteksi perubahan namespace direktori root jurnal: { $detail }

journal.cli.describe.pipeline.root.open.verified.drive.root = pembukaan root drive yang diverifikasi: { $detail }

journal.cli.describe.pipeline.root.open.verified.journal.root = pembukaan direktori root jurnal yang diverifikasi: { $detail }

journal.cli.describe.pipeline.root.query.journal.root.ancestor.attributes = kueri atribut direktori di atas direktori root jurnal: { $detail }

journal.cli.describe.pipeline.root.query.journal.root.attributes = kueri atribut direktori root jurnal: { $detail }

journal.cli.describe.pipeline.root.query.journal.root.drive.type = kueri jenis drive direktori root jurnal: { $detail }

journal.cli.describe.pipeline.root.query.journal.root.identity = kueri identitas direktori root jurnal: { $detail }

journal.cli.describe.pipeline.root.query.journal.root.namespace.watch.attributes = kueri atribut deteksi perubahan namespace direktori root jurnal: { $detail }

journal.cli.describe.pipeline.root.query.journal.root.namespace.watch.identity = kueri identitas deteksi perubahan namespace direktori root jurnal: { $detail }

journal.cli.describe.pipeline.root.query.retained.journal.root.attributes = kueri atribut direktori root jurnal yang dipertahankan: { $detail }

journal.cli.describe.pipeline.root.query.retained.journal.root.identity = kueri identitas direktori root jurnal yang dipertahankan: { $detail }

journal.cli.describe.pipeline.root.query.verified.drive.root.attributes = kueri atribut root drive yang diverifikasi: { $detail }

journal.cli.describe.pipeline.root.query.verified.drive.root.identity = kueri identitas root drive yang diverifikasi: { $detail }

journal.cli.describe.pipeline.root.query.verified.journal.root.attributes = kueri atribut direktori root jurnal yang diverifikasi: { $detail }

journal.cli.describe.pipeline.root.query.verified.journal.root.identity = kueri identitas direktori root jurnal yang diverifikasi: { $detail }

journal.cli.describe.pipeline.root.read.source.file.identity = pembacaan identitas file sumber: { $detail }

journal.cli.describe.pipeline.root.restat.acquired.journal.root = pemeriksaan ulang status direktori root jurnal yang diperoleh: { $detail }

journal.cli.describe.pipeline.root.stat.acquired.journal.root = pemeriksaan status direktori root jurnal yang diperoleh: { $detail }

journal.cli.describe.pipeline.root.stat.canonical.root.component = pemeriksaan status komponen root kanonis: { $detail }

journal.cli.describe.pipeline.root.stat.opened.canonical.root.component = pemeriksaan status komponen root kanonis yang dibuka: { $detail }

journal.cli.describe.pipeline.root.stat.opened.filesystem.root = pemeriksaan status root sistem file yang dibuka: { $detail }

journal.cli.describe.pipeline.row.frame = baris describe tidak menyertakan { $frame_key }

journal.cli.describe.pipeline.source.bytes = byte sumber { $ocr } berubah

journal.cli.describe.pipeline.source.changed = sumber { $ocr } berubah sebelum publikasi

journal.cli.describe.pipeline.source.identity = identitas sumber { $ocr } berubah

journal.cli.describe.pipeline.source.open = sumber { $ocr } berubah saat dibuka

journal.cli.describe.pipeline.source.plain = sumber { $ocr } bukan file biasa

journal.cli.describe.pipeline.temp = tidak dapat mengalokasikan file sementara describe

journal.cli.describe.pipeline.timestamp = frame describe { $frame } tidak menyertakan stempel waktu

journal.cli.describe.pipeline.windows.cleanup = { $detail }; tidak dapat menghapus file penyiapan { $stage }: { $error }

journal.cli.describe.pipeline.windows.name.alternate.data.stream = nama memuat tanda titik dua

journal.cli.describe.pipeline.windows.name.control = nama memuat karakter kontrol

journal.cli.describe.pipeline.windows.name.dot.component = '.' dan '..' bukan nama yang valid

journal.cli.describe.pipeline.windows.name.empty = nama kosong

journal.cli.describe.pipeline.windows.name.forbidden.character = nama memuat karakter yang tidak diizinkan { $windows }

journal.cli.describe.pipeline.windows.name.reserved.device = nama dicadangkan oleh { $windows }

journal.cli.describe.pipeline.windows.name.root.or.prefix = nama harus berupa satu komponen relatif

journal.cli.describe.pipeline.windows.name.separator = nama memuat pemisah jalur

journal.cli.describe.pipeline.windows.name.too.long = nama lebih panjang dari { $length_limit } byte { $encoding }

journal.cli.describe.pipeline.windows.name.trailing.dot.or.space = nama diakhiri titik atau spasi

journal.cli.describe.pipeline.windows.path.already.exists = direktori di atas jalur publikasi '{ $component }' muncul selama operasi create-only

journal.cli.describe.pipeline.windows.path.classify.install.source = klasifikasi sumber instalasi: { $detail }

journal.cli.describe.pipeline.windows.path.component = komponen jalur publikasi tidak portabel: { $detail }

journal.cli.describe.pipeline.windows.path.create.publication.path.ancestor = pembuatan direktori di atas jalur publikasi: { $detail }

journal.cli.describe.pipeline.windows.path.dot.component = jalur publikasi memuat '.' atau '..'

journal.cli.describe.pipeline.windows.path.drive.relative = jalur publikasi relatif terhadap drive

journal.cli.describe.pipeline.windows.path.empty = jalur publikasi kosong

journal.cli.describe.pipeline.windows.path.identity.changed = identitas jalur publikasi berubah pada tingkat yang dipertahankan { $level }

journal.cli.describe.pipeline.windows.path.identity.mismatch = identitas direktori di atas jalur publikasi '{ $component }' berubah antara pembuatan dan pembukaan ulang

journal.cli.describe.pipeline.windows.path.interior.nul = jalur publikasi memuat { $nul } di dalamnya

journal.cli.describe.pipeline.windows.path.missing = komponen jalur publikasi '{ $component }' tidak ada

journal.cli.describe.pipeline.windows.path.move.spelling.diverged = ejaan pemindahan jalur publikasi tidak lagi merujuk ke direktori induk akhir

journal.cli.describe.pipeline.windows.path.not.directory = direktori di atas jalur publikasi '{ $component }' bukan direktori

journal.cli.describe.pipeline.windows.path.not.regular.file = komponen akhir jalur publikasi '{ $component }' bukan file biasa

journal.cli.describe.pipeline.windows.path.open.install.source = pembukaan sumber instalasi: { $detail }

journal.cli.describe.pipeline.windows.path.open.publication.path.ancestor = pembukaan direktori di atas jalur publikasi: { $detail }

journal.cli.describe.pipeline.windows.path.open.publication.path.anchor = pembukaan jangkar jalur publikasi: { $detail }

journal.cli.describe.pipeline.windows.path.open.publication.path.move.spelling = pembukaan ejaan pemindahan jalur publikasi: { $detail }

journal.cli.describe.pipeline.windows.path.path.too.long = jalur publikasi melebihi batas panjang yang diperluas

journal.cli.describe.pipeline.windows.path.query.install.path.attributes = kueri atribut jalur instalasi: { $detail }

journal.cli.describe.pipeline.windows.path.query.install.source.identity = kueri identitas sumber instalasi: { $detail }

journal.cli.describe.pipeline.windows.path.query.publication.path.attributes = kueri atribut jalur publikasi: { $detail }

journal.cli.describe.pipeline.windows.path.query.publication.path.identity = kueri identitas jalur publikasi: { $detail }

journal.cli.describe.pipeline.windows.path.reopen.publication.path.ancestor = pembukaan ulang direktori di atas jalur publikasi: { $detail }

journal.cli.describe.pipeline.windows.path.reparse.point = direktori di atas jalur publikasi '{ $component }' adalah reparse point

journal.cli.describe.pipeline.windows.path.resolve.publication.path.current.directory = resolusi direktori saat ini jalur publikasi: { $detail }

journal.cli.describe.pipeline.windows.path.revalidate.install.source.after.classification = validasi ulang sumber instalasi setelah klasifikasi: { $detail }

journal.cli.describe.pipeline.windows.path.root.only = jalur publikasi adalah root drive tanpa tujuan

journal.cli.describe.pipeline.windows.path.rooted.without.drive = jalur publikasi berakar tanpa drive

journal.cli.describe.pipeline.windows.path.unc.or.device.prefix = jalur publikasi memiliki awalan { $unc } atau perangkat

journal.cli.describe.pipeline.windows.path.unstable = jalur publikasi tidak memiliki volume { $guid } { $manager }: { $detail }

journal.cli.describe.pipeline.withdraw = pencabutan { $ocr } layar tidak dapat disiapkan: { $detail }

journal.cli.describe.settings.finite = { $setting } harus berupa bilangan berhingga

journal.cli.describe.settings.importance = { $setting } harus { $ignore }, { $low }, { $normal }, atau { $high }

journal.cli.describe.settings.object = { $setting } harus berupa objek

journal.cli.describe.settings.string = { $setting } harus berupa string

journal.cli.describe.settings.strings = { $setting } harus berupa array string

journal.cli.describe.settings.uint = { $setting } harus berupa bilangan bulat tak bertanda 32-bit

journal.cli.describe.stored.error.empty = Respons Markdown kosong untuk { $category }

journal.cli.describe.stored.error.incomplete = Ekstraksi tidak pernah selesai

journal.cli.describe.stored.error.invalid = Respons { $format } tidak valid

journal.cli.describe.stored.error.invalid.category = Respons { $format } tidak valid untuk { $category }: { $error }

journal.cli.describe.stored.error.resize = gagal mengubah ukuran frame ekstraksi

journal.cli.describe.stored.error.schema = Validasi skema gagal untuk { $category }

journal.cli.describe.stored.error.schema.detail = Validasi skema gagal untuk { $category }: { $errors }

journal.cli.describe.stored.error.truncated = Respons Markdown terpotong untuk { $category }

journal.cli.describe.stored.note.bounded = [{ $mark }: output ekstraksi dibatasi sebelum masuk jurnal - panjang tidak wajar disanitasi/dipotong]

journal.cli.describe.stored.note.ocr = teks yang dikenali dari layar Anda. teks ini dapat memuat kesalahan pengenalan. ini menunjukkan apa yang terlihat, bukan apa yang Anda baca, ketik, atau lakukan. penyamaran kata sandi dan rahasia lain dilakukan sebisa mungkin; hal yang Anda kecualikan dari deskripsi layar tidak dihapus dari teks ini.

journal.cli.describe.stored.ocr.heading = { $clock } · { $category }

journal.cli.describe.usage.argument.unknown = usage: { $syntax }{ $line_break }{ $command }: kesalahan: argumen tidak dikenal: { $argument }

journal.cli.describe.usage.backfill.arguments = usage: { $syntax }{ $line_break }{ $command }: kesalahan: pemrosesan wajah yang tertinggal memerlukan { $arguments }

journal.cli.describe.usage.backfill.budget = usage: { $syntax }{ $line_break }{ $command }: kesalahan: batas pemrosesan wajah yang tertinggal di luar rentang yang diizinkan

journal.cli.describe.usage.backfill.desktop = usage: { $syntax }{ $line_break }{ $command }: kesalahan: pemrosesan wajah yang tertinggal hanya tersedia di jurnal desktop

journal.cli.describe.usage.describe.repeated = usage: { $syntax }{ $line_break }{ $command }: kesalahan: { $describe_flag } diberikan lebih dari sekali

journal.cli.describe.usage.file.extra = usage: { $syntax }{ $line_break }{ $command }: kesalahan: hanya satu jalur video yang boleh diberikan

journal.cli.describe.usage.file.required = usage: { $syntax }{ $line_break }{ $command }: kesalahan: argumen berikut wajib diisi: { $file }

journal.cli.describe.usage.frames.repeated = usage: { $syntax }{ $line_break }{ $command }: kesalahan: { $frames_only_flag } diberikan lebih dari sekali

journal.cli.describe.usage.help = usage: { $syntax }

journal.cli.describe.usage.help.extra = usage: { $syntax }{ $line_break }{ $command }: kesalahan: { $help_flag } tidak menerima argumen lain

journal.cli.describe.usage.jobs.positive = usage: { $syntax }{ $line_break }{ $command }: kesalahan: { $jobs_flag } memerlukan bilangan bulat positif

journal.cli.describe.usage.jobs.repeated = usage: { $syntax }{ $line_break }{ $command }: kesalahan: { $jobs_flag } diberikan lebih dari sekali

journal.cli.describe.usage.journal.path = usage: { $syntax }{ $line_break }{ $command }: kesalahan: { $journal_flag } memerlukan jalur

journal.cli.describe.usage.journal.repeated = usage: { $syntax }{ $line_break }{ $command }: kesalahan: { $journal_flag } diberikan lebih dari sekali

journal.cli.describe.usage.mode.required = usage: { $syntax }{ $line_break }{ $command }: kesalahan: tepat satu dari { $frames_only_flag } atau { $describe_flag } wajib diisi

journal.cli.describe.usage.redo.mode = usage: { $syntax }{ $line_break }{ $command }: kesalahan: { $redo_flag } memerlukan { $describe_flag }

journal.cli.describe.usage.redo.repeated = usage: { $syntax }{ $line_break }{ $command }: kesalahan: { $redo_flag } diberikan lebih dari sekali

journal.cli.describe.usage.registry.extra = usage: { $syntax }{ $line_break }{ $command }: kesalahan: { $category_registry_flag } tidak menerima argumen lain

journal.cli.describe.usage.version.extra = usage: { $syntax }{ $line_break }{ $command }: kesalahan: { $version_flag } tidak menerima argumen lain

journal.cli.host.arguments.invalid = { $command }: kesalahan: argumen tidak valid

journal.cli.host.backfill.facet.ids.help = usage: { $syntax }{ $line_break }{ $line_break }Isi pengenal { $term } yang kosong di semua deklarasi faset.{ $line_break }{ $line_break }opsi:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }tampilkan pesan bantuan ini lalu keluar{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_4 }Tulis ID faset yang diisi ke disk (default: simulasi){ $line_break }

journal.cli.host.backfill.facet.ids.solstone.journal.backfill.facet.ids.error = { $command_solstone_journal_backfill_facet_ids }: kesalahan: { $error }

journal.cli.host.backfill.facet.ids.usage = usage: { $syntax }{ $line_break }

journal.cli.host.backfill.facets.applied = { $scanned_quantity ->
    *[other] { $backfilled_quantity ->
        *[other] { $scanned } faset diperiksa; ID diisi untuk { $backfilled } faset.
    }
}

journal.cli.host.backfill.facets.dry = { $scanned_quantity ->
    *[other] { $backfilled_quantity ->
        *[other] Simulasi: { $scanned } faset diperiksa; { $backfilled } faset memerlukan ID (berikan { $literal_commit } untuk menerapkan).
    }
}

journal.cli.host.check.help = usage: { $syntax }{ $line_break }{ $line_break }Keputusan kesiapan untuk model jurnal lokal bawaan.{ $line_break }{ $line_break }opsi:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }tampilkan pesan bantuan ini lalu keluar{ $line_break }{ $spaces_2 }{ $option_5 }{ $spaces_6 }keluarkan keputusan kesiapan sebagai { $term } untuk agen{ $line_break }

journal.cli.host.check.usage = usage: { $syntax }{ $line_break }

journal.cli.host.config.admit.rewrite.identity.admission = solstone journal config: admisi identitas ditolak: { $error }

journal.cli.host.config.admit.rewrite.identity.owner = solstone journal config: tidak dapat menggunakan direktori home Anda: { $error }

journal.cli.host.config.admit.rewrite.identity.root = solstone journal config: root identitas ditolak: { $error }

journal.cli.host.config.admit.rewrite.path = solstone journal config: jalur jurnal ditolak: { $error }

journal.cli.host.config.corrupt.settings.file.at.path.couldn = file pengaturan Anda di { $path } tidak dapat dibaca. pengaturan Anda tidak diubah. perbaiki file tersebut atau pulihkan { $literal_1 } dari cadangan, lalu coba lagi.

journal.cli.host.config.cross.filesystem.cannot.move.across.filesystems.filesystem = solstone journal config: ditolak: tidak dapat memindahkan lintas sistem file (ID sistem file { $source_device } dan { $target_device }); hentikan jurnal Anda dengan '{ $literal_1 }', salin folder jurnal ke jalur baru, gunakan { $literal_3 }, lalu mulai lagi dengan '{ $literal_2 }'

journal.cli.host.config.decide.move.requires.not.active.target = solstone journal config: ditolak: { $literal_3 } memerlukan target yang tidak aktif; jurnal saat ini { $current_state } dan target { $target_state }; flag valid: { $literal_1 }, { $literal_2 }

journal.cli.host.config.execute.already.set.path = solstone journal config: jurnal sudah diatur ke { $path }

journal.cli.host.config.execute.before.mutation = solstone journal config: ditolak sebelum perubahan: { $error }

journal.cli.host.config.execute.warning.force.bypasses.confirmation.and = solstone journal config: peringatan: { $literal_1 } melewati konfirmasi dan pemeriksaan aktivitas target

journal.cli.host.config.existing.target.move.target.already.exists.path = solstone journal config: ditolak: target pemindahan sudah ada: { $path }

journal.cli.host.config.help = usage: { $syntax }{ $line_break }{ $spaces_7 }{ $syntax_4 }{ $line_break }{ $line_break }argumen posisional:{ $line_break }{ $spaces_2 }{ $choices }{ $line_break }{ $spaces_4 }{ $subcommand }{ $spaces_10 }tampilkan jalur dan sumber jurnal yang dikonfigurasi{ $line_break }{ $spaces_4 }{ $subcommand_10 }{ $spaces_2 }ubah jalur jurnal yang digunakan instalasi ini{ $line_break }

journal.cli.host.config.identity.root.from.current.executable = solstone journal config: { $error }

journal.cli.host.config.journal.path.contains.shell.active.character = solstone journal config: ditolak: jalur jurnal memuat karakter khusus shell: { $path }

journal.cli.host.config.journal.path.source.tree.fallback.path = solstone journal config: ditolak: { $path } adalah jalur fallback pohon sumber tetapi ini bukan checkout sumber

journal.cli.host.config.maybe.restart.current.service.could.not.restart.service.at = tidak dapat memulai ulang layanan di folder jurnal asli

journal.cli.host.config.missing.current.move.source.does.not.exist = solstone journal config: ditolak: sumber pemindahan tidak ada: { $path }

journal.cli.host.config.missing.parent.move.target.parent.does.not = solstone journal config: ditolak: direktori induk target pemindahan tidak ada: { $directory }

journal.cli.host.config.overlap = solstone journal config: ditolak: { $target } tumpang tindih dengan folder jurnal saat ini { $current }

journal.cli.host.config.plan.action.action = tindakan:  { $action }

journal.cli.host.config.plan.current.left.intact.re.adopt = jurnal saat ini dibiarkan utuh. untuk mengadopsinya kembali nanti: { $literal_1 } { $path } { $literal_2 } { $literal_3 }

journal.cli.host.config.plan.current.path.state = saat ini: { $path } ({ $state })

journal.cli.host.config.plan.dry.run.yes.nothing.will = simulasi: ya; tidak ada yang akan diubah

journal.cli.host.config.plan.filesystem.different.devices = sistem file: perangkat berbeda

journal.cli.host.config.plan.filesystem.same.device = sistem file: perangkat sama

journal.cli.host.config.plan.move = pindahkan

journal.cli.host.config.plan.plan.summary = { $literal_1 } - ringkasan rencana

journal.cli.host.config.plan.proceed = lanjutkan

journal.cli.host.config.plan.re.run.with.yes.proceed = jalankan ulang dengan { $literal_1 } untuk melanjutkan

journal.cli.host.config.plan.switch = alihkan

journal.cli.host.config.plan.target.path.state = target:  { $path } ({ $state })

journal.cli.host.config.preflight.coordinates.saved.location.not.recognized.or = lokasi jurnal yang tersimpan tidak dikenali atau tidak dapat dibaca; pengaturan tidak diubah

journal.cli.host.config.preflight.coordinates.settings.could.not.be.read = pengaturan Anda tidak dapat dibaca; pengaturan tidak diubah: { $error }

journal.cli.host.config.prepare.folder.relocation.requires.managed.posix = pemindahan folder jurnal memerlukan instalasi { $literal_1 } yang dikelola

journal.cli.host.config.read.wrapper.targets.cannot.read.path.e = solstone journal config: ditolak: tidak dapat membaca { $path }: { $e }

journal.cli.host.config.read.wrapper.targets.location.changed.while.this.command = lokasi jurnal berubah saat perintah ini menunggu; coba ubah folder lagi

journal.cli.host.config.refusal.current.current.state.and.target = solstone journal config: ditolak: jurnal saat ini { $current_state } dan target { $target_state }; flag valid: { $flags }

journal.cli.host.config.rewrite.preflighted.with.path.not.utf8 = jalur jurnal bukan { $literal_1 }

journal.cli.host.config.run.move.could.not.stop.service.before = solstone journal config: tidak dapat menghentikan layanan sebelum pemindahan ({ $error })

journal.cli.host.config.run.move.could.not.stop.service.before.stop.service.before.move = solstone journal config: tidak dapat menghentikan layanan sebelum pemindahan

journal.cli.host.config.run.move.move.failed.e = solstone journal config: pemindahan gagal: { $e }

journal.cli.host.config.run.move.moved.wrapper.updated.service.restarted = jurnal dipindahkan; wrapper diperbarui; layanan dimulai ulang.

journal.cli.host.config.run.move.remains.at.target.could.not = jurnal tetap di { $target }; tidak dapat menyelesaikan penyimpanan lokasi baru: { $e }; coba lagi: { $literal_1 } { $path } { $literal_2 } { $literal_3 }

journal.cli.host.config.run.move.remains.at.target.retry.path = jurnal tetap di { $target }; coba lagi: { $literal_1 } { $path } { $literal_2 } { $literal_3 }

journal.cli.host.config.run.move.service.installed.but.not.running = layanan terinstal tetapi tidak berjalan; jurnal dipindahkan; wrapper diperbarui.

journal.cli.host.config.run.move.service.not.installed.moved.wrapper = layanan tidak terinstal; jurnal dipindahkan; wrapper diperbarui.

journal.cli.host.config.run.move.wrapper.updated.target.but.service = wrapper diperbarui ke { $target } tetapi layanan gagal dimulai; mulai ulang secara manual

journal.cli.host.config.run.switch.cannot.create.path.e = solstone journal config: ditolak: tidak dapat membuat { $path }: { $e }

journal.cli.host.config.run.switch.cannot.inspect.managed.wrappers = solstone journal config: ditolak: tidak dapat memeriksa wrapper yang dikelola: { $error }

journal.cli.host.config.run.switch.cannot.lock.managed.wrappers = solstone journal config: ditolak: tidak dapat mengunci wrapper yang dikelola: { $error }

journal.cli.host.config.run.switch.could.not.finish.saving.new = tidak dapat menyelesaikan penyimpanan lokasi baru jurnal: { $message }; coba lagi: { $literal_1 } { $path } { $literal_2 } { $literal_3 }

journal.cli.host.config.run.switch.could.not.finish.saving.new.journal.path.switch.yes = tidak dapat menyelesaikan penyimpanan lokasi baru jurnal: { $e }; coba lagi: { $literal_1 } { $path } { $literal_2 } { $literal_3 }

journal.cli.host.config.run.switch.could.not.stop.service.before = tidak dapat menghentikan layanan sebelum mengubah folder jurnal

journal.cli.host.config.run.switch.now.at.target.could.not = jurnal Anda sekarang ada di { $target }; tidak dapat memperbarui layanan: { $error }; coba lagi: { $literal_1 } { $path } { $literal_2 } { $literal_3 }

journal.cli.host.config.run.switch.service.installed.but.not.running = layanan terinstal tetapi tidak berjalan; wrapper diperbarui.

journal.cli.host.config.run.switch.service.not.installed.wrapper.updated = layanan tidak terinstal; wrapper diperbarui.

journal.cli.host.config.run.switch.wrapper.rewritten.target.but.service = solstone journal config: wrapper ditulis ulang ke { $target } tetapi mulai ulang layanan jurnal tidak dapat dijalankan ({ $error }); mulai ulang secara manual

journal.cli.host.config.run.switch.wrapper.rewritten.target.but.service.investigate.and.restart.manually = solstone journal config: wrapper ditulis ulang ke { $target } tetapi '{ $literal_1 }' keluar dengan kode { $code }; selidiki dan mulai ulang secara manual

journal.cli.host.config.run.switch.wrapper.updated.service.restarted = wrapper diperbarui; layanan dimulai ulang.

journal.cli.host.config.run.unsupported.folder.service.action = tindakan layanan folder jurnal tidak didukung

journal.cli.host.config.service.summary.service.installed.and.running.will = layanan: terinstal dan berjalan; akan dihentikan, jurnal dipindahkan, wrapper ditulis ulang, layanan dimulai ulang

journal.cli.host.config.service.summary.service.installed.and.running.will.will.rewrite.wrapper.restart = layanan: terinstal dan berjalan; wrapper akan ditulis ulang, layanan dimulai ulang

journal.cli.host.config.service.summary.service.installed.but.not.running = layanan: terinstal tetapi tidak berjalan; akan memindahkan jurnal dan menulis ulang wrapper

journal.cli.host.config.service.summary.service.installed.but.not.running.running.will.rewrite.wrapper = layanan: terinstal tetapi tidak berjalan; akan menulis ulang wrapper

journal.cli.host.config.service.summary.service.not.installed.will.move = layanan: tidak terinstal; akan memindahkan jurnal dan menulis ulang wrapper

journal.cli.host.config.service.summary.service.not.installed.will.rewrite = layanan: tidak terinstal; akan menulis ulang wrapper

journal.cli.host.config.show.next.next = berikutnya: { $next }

journal.cli.host.config.show.source.built.in.default = default bawaan ({ $literal_1 })

journal.cli.host.config.show.source.source.tree.fallback = fallback pohon sumber

journal.cli.host.config.show.source.user.toml = konfigurasi tingkat pengguna ({ $literal_1 })

journal.cli.host.config.state.active = aktif

journal.cli.host.config.state.not.active = tidak aktif

journal.cli.host.config.usage = usage: { $syntax }{ $line_break }{ $spaces_7 }{ $syntax_4 }{ $line_break }

journal.cli.host.config.wrapper.next.move.path.aside.then.run = sisihkan { $path }, lalu jalankan '{ $literal_1 }'

journal.cli.host.config.wrapper.refusal.wrapper.not.managed.wrapper.run = solstone journal config: ditolak: { $wrapper } bukan wrapper yang dikelola (jalankan '{ $literal_1 }' untuk menginstal wrapper terlebih dahulu)

journal.cli.host.contract.build.bundle.browser.schema.bytes.diverged.from = kontrak: byte skema browser menyimpang dari { $literal_1 }

journal.cli.host.contract.build.bundle.cannot.read.browser.schema.path = kontrak: tidak dapat membaca skema browser { $path }: { $error }

journal.cli.host.contract.build.bundle.invalid.json.schema.path = kontrak: { $literal_1 } Schema { $path } tidak valid: { $error }

journal.cli.host.contract.build.bundle.missing.required.schema.sources.sources = kontrak: sumber skema wajib tidak ada: { $sources }

journal.cli.host.contract.build.bundle.path.duplicate.format.id.format = kontrak: { $path }: ID format kontrak jurnal '{ $format_id }' duplikat

journal.cli.host.contract.build.bundle.path.format.id.must.be = kontrak: { $path }: { $literal_1 } harus berupa string

journal.cli.host.contract.build.bundle.schema.must.be.json.object = kontrak: skema harus berupa objek { $literal_1 }: { $path }

journal.cli.host.contract.build.help = usage: { $syntax }{ $line_break }{ $line_break }Bangun bundel kontrak jurnal.{ $line_break }{ $line_break }opsi:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }tampilkan pesan bantuan ini lalu keluar{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_15 }Periksa apakah bundel sudah terkini tanpa menulis.{ $line_break }{ $spaces_2 }{ $option_8 }{ $spaces_11 }Root checkout kontrak atau paket terinstal.{ $line_break }

journal.cli.host.contract.build.usage = usage: { $syntax }{ $line_break }

journal.cli.host.contract.check.help = usage: { $syntax }{ $line_break }{ $line_break }Periksa bundel dan file jurnal terhadap skemanya.{ $line_break }{ $line_break }opsi:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }tampilkan pesan bantuan ini lalu keluar{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_8 }Root jurnal tambahan untuk divalidasi (dapat diulang).{ $line_break }{ $spaces_2 }{ $option_8 }{ $spaces_11 }Root checkout kontrak atau paket terinstal.{ $line_break }

journal.cli.host.contract.check.usage = usage: { $syntax }{ $line_break }

journal.cli.host.contract.classify.breaking.changes.bundle.malformed = bundel kontrak solstone journal formatnya salah

journal.cli.host.contract.classify.breaking.changes.format.removed.format = { $format }: format dihapus

journal.cli.host.contract.classify.breaking.changes.format.removed.key.field.field = { $format }: kolom kunci '{ $field }' dihapus

journal.cli.host.contract.classify.breaking.changes.format.removed.producer.path.path = { $format }: jalur produsen '{ $path }' dihapus

journal.cli.host.contract.discover.schema.sources.path.missing.meta = kontrak: { $path }: tidak memiliki { $contract_meta }

journal.cli.host.contract.fixture.journal.fixture.missing.path = kontrak: jurnal pengujian tidak ada: { $path }

journal.cli.host.contract.format.errors.invalid.json.schema = { $literal_1 } Schema tidak valid: { $error }

journal.cli.host.contract.from.root.package.tree.not.found.path = kontrak: pohon paket solstone tidak ditemukan: { $path }

journal.cli.host.contract.help = usage: { $syntax }{ $line_break }{ $line_break }Bangun dan validasi bundel kontrak jurnal.{ $line_break }{ $line_break }argumen posisional:{ $line_break }{ $spaces_2 }{ $choices }{ $line_break }{ $spaces_4 }{ $subcommand }{ $spaces_15 }Bangun bundel kontrak.{ $line_break }{ $spaces_4 }{ $subcommand_8 }{ $spaces_15 }Periksa bundel dan file jurnal.{ $line_break }{ $line_break }opsi:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }tampilkan pesan bantuan ini lalu keluar{ $line_break }

journal.cli.host.contract.load.json.invalid.json.in.path = kontrak: { $literal_1 } tidak valid di { $path }: { $error }

journal.cli.host.contract.metadata.path.allowed.producers.must.be = kontrak: { $path }: { $literal_1 } harus berupa daftar

journal.cli.host.contract.metadata.path.key.fields.must.be = kontrak: { $path }: { $literal_1 } harus berupa daftar

journal.cli.host.contract.metadata.path.missing.metadata.key = kontrak: { $path }: metadata kontrak tidak ada: { $key }

journal.cli.host.contract.resolve.could.not.inspect.current.executable = kontrak: tidak dapat memeriksa file executable saat ini: { $error }

journal.cli.host.contract.resolve.from.executable.could.not.locate.installed.package = kontrak: tidak dapat menemukan paket solstone terinstal atau checkout sumber dari { $path }

journal.cli.host.contract.run.build.cannot.create.bundle.directory = kontrak: tidak dapat membuat direktori bundel: { $error }

journal.cli.host.contract.run.build.cannot.write.path = kontrak: tidak dapat menulis { $path }: { $error }

journal.cli.host.contract.run.build.path.stale.run.build = { $path } sudah usang; jalankan `{ $literal_1 }`

journal.cli.host.contract.run.build.wrote.path = { $path } telah ditulis

journal.cli.host.contract.run.check.bundle.artifact.missing.path = kontrak: artefak bundel tidak ada: { $path }

journal.cli.host.contract.run.check.no.covered.files.found.under = kontrak: tidak ditemukan file yang tercakup kontrak di bawah { $path }

journal.cli.host.contract.run.check.tree.not.found.path.expected = kontrak: pohon direktori jurnal tidak ditemukan: { $path } (diharapkan { $expected })

journal.cli.host.contract.usage = usage: { $syntax }{ $line_break }

journal.cli.host.contract.validate.contract.file.unsupported.file.kind.kind = jenis file kontrak tidak didukung: { $kind }

journal.cli.host.contract.validate.headered.jsonl.headered.jsonl.requires.header.line = { $literal_1 } memerlukan baris header

journal.cli.host.contract.validate.headered.jsonl.invalid.utf8 = { $literal_1 } tidak valid: { $error }

journal.cli.host.contract.validate.headered.jsonl.line.must.be.json.object = baris harus berupa objek { $literal_1 }

journal.cli.host.contract.validate.headered.jsonl.missing.schema.definition = definisi skema tidak ada

journal.cli.host.contract.validate.json.invalid.json = { $literal_1 } tidak valid: { $error }

journal.cli.host.contract.validated = { $quantity ->
    *[other] { $display_count } file yang tercakup kontrak di bawah { $root } telah divalidasi
}

journal.cli.host.contract.walk.four.levels.cannot.read.entry = kontrak: tidak dapat membaca entri jurnal: { $error }

journal.cli.host.contract.walk.schema.files.cannot.read.path = kontrak: tidak dapat membaca { $path }: { $error }

journal.cli.host.contract.walk.schema.files.cannot.read.schema.entry = kontrak: tidak dapat membaca entri skema: { $error }

journal.cli.host.convey.help = usage: { $syntax }{ $line_break }{ $line_break }Antarmuka web { $term }{ $line_break }{ $line_break }opsi:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }tampilkan pesan bantuan ini lalu keluar{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_4 }Port yang dipakai server{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_2 }Aktifkan output mendetail{ $line_break }{ $spaces_2 }{ $option_10 }{ $spaces_4 }Aktifkan log debug{ $line_break }

journal.cli.host.convey.usage = usage: { $syntax }{ $line_break }

journal.cli.host.cortex.help = usage: { $syntax }{ $line_break }{ $line_break }Pengelola modul pemrosesan { $term } { $term_4 }{ $line_break }{ $line_break }opsi:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }tampilkan pesan bantuan ini lalu keluar{ $line_break }{ $spaces_2 }{ $option_8 }{ $spaces_2 }Aktifkan output mendetail{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_4 }Aktifkan log debug{ $line_break }

journal.cli.host.cortex.service.cortex.service.failed = layanan cortex gagal: { $error }

journal.cli.host.cortex.usage = usage: { $syntax }{ $line_break }

journal.cli.host.down.help = usage: { $syntax }{ $line_break }{ $line_break }Hentikan layanan jurnal.{ $line_break }{ $line_break }opsi:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }tampilkan pesan bantuan ini lalu keluar{ $line_break }

journal.cli.host.facet.candidates.help = usage: { $syntax }{ $line_break }{ $line_break }Catat kandidat tinjauan faset yang berulang.{ $line_break }{ $line_break }opsi:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }tampilkan pesan bantuan ini lalu keluar{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_2 }Aktifkan output mendetail{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_4 }Aktifkan log debug{ $line_break }

journal.cli.host.facet.candidates.recorded = { $quantity ->
    *[other] { $display_count } kandidat faset dicatat/diperbarui.
}

journal.cli.host.facet.candidates.run.facet.candidates = solstone journal facet-candidates: kesalahan: { $error }

journal.cli.host.facet.candidates.run.facet.candidates.root.path.not = solstone journal facet-candidates: kesalahan: direktori root jurnal { $path } bukan direktori

journal.cli.host.facet.candidates.usage = usage: { $syntax }{ $line_break }

journal.cli.host.grab.help = usage: { $syntax }{ $line_break }{ $line_break }Telusuri frame layar yang terdeteksi dan tulis gambar frame secara opsional.{ $line_break }{ $line_break }argumen posisional:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_11 }Token jalur: { $path_tokens }{ $line_break }{ $line_break }opsi:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }tampilkan pesan bantuan ini lalu keluar{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_6 }Tulis gambar frame yang dipilih di sini ({ $extension }, { $extension_12 }, { $extension_13 }, atau{ $line_break }{ $spaces_17 }{ $extension_15 }).{ $line_break }{ $spaces_2 }{ $option_16 }{ $spaces_8 }Ganti jalur output yang sudah ada.{ $line_break }{ $spaces_2 }{ $option_18 }{ $spaces_9 }Keluarkan { $term } alih-alih tabel atau output biasa.{ $line_break }{ $spaces_2 }{ $option_21 }{ $spaces_2 }Aktifkan output mendetail{ $line_break }{ $spaces_2 }{ $option_22 }{ $spaces_4 }Aktifkan log debug{ $line_break }

journal.cli.host.grab.usage = usage: { $syntax }{ $line_break }

journal.cli.host.health.callosum.clients = { $quantity ->
    *[other] Callosum: { $clients } klien
}

journal.cli.host.health.ced.ready = mesin dan model penanda suara ced.cpp siap

journal.cli.host.health.ced.unsupported = instalasi ced: platform { $os }/{ $arch } tidak didukung; melewati aset penanda suara ced

journal.cli.host.health.crash.attempts = { $quantity ->
    *[other] { $space_2 }{ $name } { $attempts } upaya mulai ulang
}

journal.cli.host.health.crash.reason = { $quantity ->
    *[other] { $space_2 }{ $name } { $attempts } upaya mulai ulang{ $space_2 }{ $reason }
}

journal.cli.host.health.crashed = { $line_break }Berhenti mendadak:{ $line_break }

journal.cli.host.health.heartbeat.ok = Sinyal berkala: ok{ $line_break }

journal.cli.host.health.heartbeat.stale = { $line_break }Sinyal berkala: USANG ({ $stale })

journal.cli.host.health.held = { $space_2 }ditahan { $partition } { $reason }

journal.cli.host.health.help = usage: { $syntax }{ $line_break }{ $line_break }Tampilkan status layanan supervisor yang tersimpan.{ $line_break }{ $line_break }opsi:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }tampilkan pesan bantuan ini lalu keluar{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_2 }aktifkan output mendetail{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_4 }aktifkan output debug{ $line_break }

journal.cli.host.health.logs.help = usage: { $syntax }{ $line_break }{ $line_break }Lihat log layanan operasional.{ $line_break }{ $line_break }opsi:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }tampilkan pesan bantuan ini lalu keluar{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_18 }jumlah baris yang ditampilkan (default: 5){ $line_break }{ $spaces_2 }{ $option_8 }{ $spaces_20 }ikuti output log{ $line_break }{ $spaces_2 }{ $option_10 }{ $spaces_10 }tampilkan baris pada atau setelah { $argument }{ $line_break }{ $spaces_2 }{ $option_13 }{ $spaces_8 }tampilkan baris untuk satu layanan{ $line_break }{ $spaces_2 }{ $option_15 }{ $spaces_8 }tampilkan baris yang cocok dengan { $argument_16 }{ $line_break }{ $spaces_2 }{ $option_17 }{ $spaces_9 }aktifkan output mendetail{ $line_break }{ $spaces_2 }{ $option_19 }{ $spaces_11 }aktifkan output debug{ $line_break }

journal.cli.host.health.logs.usage = usage: { $syntax }{ $line_break }

journal.cli.host.health.media.absent = Pemroses media: tidak melaporkan

journal.cli.host.health.media.depth.stale = Pemroses media: { $depth } menunggu (usang, { $seconds } dtk sejak beacon)

journal.cli.host.health.media.idle = Pemroses media: tidak ada aktivitas

journal.cli.host.health.media.pending = Pemroses media: { $depth } menunggu

journal.cli.host.health.media.stale = Pemroses media: usang ({ $seconds } dtk sejak beacon)

journal.cli.host.health.not.running = Tidak dapat terhubung: jurnal Anda tidak berjalan{ $line_break }

journal.cli.host.health.queue = { $space_2 }dalam antrean { $name } { $count }

journal.cli.host.health.queue.hold = { $space_2 }penangguhan antrean { $reason } { $details }

journal.cli.host.health.rfdetr.assets = Deteksi objek terganggu karena aset RF-DETR tidak tersedia. Deskripsi layar akan tetap berlanjut. Gunakan `{ $command }` untuk memeriksa atau memperbaiki aset RF-DETR.

journal.cli.host.health.rfdetr.package = deteksi objek tidak tersedia. perbaiki atau instal ulang jurnal Anda.

journal.cli.host.health.rfdetr.ready = mesin dan model deteksi objek rf-detr.cpp siap

journal.cli.host.health.rfdetr.unsupported = instalasi rf-detr: platform { $os }/{ $arch } tidak didukung; melewati aset deteksi objek rf-detr

journal.cli.host.health.runtime = Tidak dapat terhubung: runtime status sistem tidak tersedia: { $message }{ $line_break }

journal.cli.host.health.service.days = { $space_2 }{ $name } pid { $pid }{ $space_2 }waktu aktif { $days } hr

journal.cli.host.health.service.days.hours = { $space_2 }{ $name } pid { $pid }{ $space_2 }waktu aktif { $days } hr { $hours } j

journal.cli.host.health.service.days.hours.minutes = { $space_2 }{ $name } pid { $pid }{ $space_2 }waktu aktif { $days } hr { $hours } j { $minutes } mnt

journal.cli.host.health.service.days.minutes = { $space_2 }{ $name } pid { $pid }{ $space_2 }waktu aktif { $days } hr { $minutes } mnt

journal.cli.host.health.service.hours = { $space_2 }{ $name } pid { $pid }{ $space_2 }waktu aktif { $hours } j

journal.cli.host.health.service.hours.minutes = { $space_2 }{ $name } pid { $pid }{ $space_2 }waktu aktif { $hours } j { $minutes } mnt

journal.cli.host.health.service.minutes = { $space_2 }{ $name } pid { $pid }{ $space_2 }waktu aktif { $minutes } mnt

journal.cli.host.health.service.seconds = { $space_2 }{ $name } pid { $pid }{ $space_2 }waktu aktif { $seconds } dtk

journal.cli.host.health.services = Layanan:{ $line_break }

journal.cli.host.health.socket.encoding = Tidak dapat terhubung: jalur soket callosum bukan UTF-8 yang valid{ $line_break }

journal.cli.host.health.socket.inspect = Tidak dapat terhubung: soket callosum tidak dapat diperiksa: { $reason }{ $line_break }

journal.cli.host.health.socket.missing = Tidak dapat terhubung: soket callosum tidak ditemukan di { $path }{ $line_break }

journal.cli.host.health.socket.type = jalur bukan soket Unix

journal.cli.host.health.status.error = Tidak dapat terhubung: kesalahan status supervisor: { $service }: { $reason }{ $line_break }

journal.cli.host.health.status.invalid = Tidak dapat terhubung: supervisor mengirim muatan status tidak valid di { $path }

journal.cli.host.health.task.running = { $space_2 }{ $name } { $duration } dtk

journal.cli.host.health.task.slow = { $space_2 }{ $name } { $duration } dtk{ $space_2 }LAMBAT (batas { $limit } dtk)

journal.cli.host.health.task.stuck = { $space_2 }{ $name } { $duration } dtk{ $space_2 }MACET (batas { $limit } dtk)

journal.cli.host.health.tasks = Tugas:{ $line_break }

journal.cli.host.health.tasks.empty = Tugas: tidak ada{ $line_break }

journal.cli.host.health.timeout = batas waktu habis saat menunggu status supervisor (10 dtk){ $line_break }

journal.cli.host.health.timeout.malformed.frames = { $quantity ->
    *[other] batas waktu habis saat menunggu status supervisor (10 dtk; { $count } frame berformat salah dibuang){ $line_break }
}

journal.cli.host.health.usage = usage: { $syntax }{ $line_break }

journal.cli.host.heartbeat.error = { $command }: { $detail }

journal.cli.host.heartbeat.help = usage: { $syntax }{ $line_break }{ $line_break }Jalankan putaran perbaikan kesehatan sistem deterministik{ $line_break }{ $line_break }opsi:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }tampilkan pesan bantuan ini lalu keluar{ $line_break }{ $spaces_2 }{ $option_5 }{ $spaces_5 }Jalankan pemeriksaan lengkap tanpa melihat kapan terakhir dijalankan{ $line_break }

journal.cli.host.heartbeat.oplog = gagal membuat oplog sinyal berkala: { $detail }

journal.cli.host.heartbeat.usage = usage: { $syntax }{ $line_break }

journal.cli.host.hosted.service.hosted.service.admission.refused = admisi layanan { $service } yang di-host ditolak: { $error }

journal.cli.host.importer.desktop.run.resolved.could.not.show.import.day = tidak dapat menampilkan pemberitahuan hari impor: { $error }{ $line_break }

journal.cli.host.importer.desktop.run.resolved.could.not.show.import.size = tidak dapat menampilkan ukuran impor: { $error }{ $line_break }

journal.cli.host.install.models.coreml.disclosure.parakeet.assets.downloading.parakeet.tdt = aset parakeet: mengunduh model { $literal_4 } { $model } ({ $literal_3 }) dari { $literal_2 }. lihat { $literal_1 }.

journal.cli.host.install.models.help.v2 = usage: { $syntax }{ $line_break }{ $spaces_30 }{ $syntax_4 }{ $line_break }{ $spaces_30 }{ $syntax_5 }{ $line_break }{ $line_break }instal dan verifikasi model { $argument } bawaan { $term } (aset { $argument_8 } lokal plus{ $line_break }{ $term_9 }{ $path } bawaan). tindakan default memeriksa artefak { $argument_8 } lokal dan{ $line_break }mengambilnya jika tidak ada; { $flag } mengambil ulang; { $flag_12 } hanya memverifikasi dan keluar{ $line_break }dengan kode bukan nol jika ada masalah.{ $line_break }{ $line_break }opsi:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }tampilkan pesan bantuan ini lalu keluar{ $line_break }{ $spaces_2 }{ $option_16 }{ $spaces_15 }verifikasi aset bawaan dan artefak { $argument_8 } lokal tanpa{ $line_break }{ $spaces_24 }mengambilnya.{ $line_break }{ $spaces_2 }{ $option_19 }{ $spaces_15 }abaikan kesiapan dan ambil ulang/verifikasi{ $line_break }{ $spaces_24 }artefak { $argument_8 } lokal.{ $line_break }{ $spaces_2 }{ $option_21 }{ $spaces_7 }instal atau verifikasi hanya model bawaan yang diperlukan untuk{ $line_break }{ $spaces_24 }kesiapan jurnal; jangan ambil penyedia opsional.{ $line_break }{ $spaces_2 }{ $flag_23 } { $choices }{ $line_break }{ $spaces_24 }varian jurnal untuk diinstal atau diverifikasi. { $literal } mengikuti{ $line_break }{ $spaces_24 }{ $argument_26 } pada { $literal_27 }{ $path_28 }, lalu deteksi otomatis ({ $literal }).{ $line_break }

journal.cli.host.install.models.install.required.rfdetr.rf.detr.install.unsupported.platform = instalasi { $literal_1 }: platform { $os }/{ $arch } tidak didukung; melewati aset deteksi objek { $literal_1 }

journal.cli.host.install.models.install.with.live.progress.parakeet.model.model.name.percent = model parakeet { $model_name }: { $percent }% ({ $received } / { $total } MB)

journal.cli.host.install.models.install.with.live.progress.parakeet.model.model.name.verifying = model parakeet { $model_name }: memverifikasi unduhan

journal.cli.host.install.models.install.with.live.progress.parakeet.setup.download.starting = penyiapan parakeet: unduhan dimulai

journal.cli.host.install.models.install.with.live.progress.parakeet.setup.downloading.required.files = penyiapan parakeet: mengunduh file yang diperlukan { $percent }% ({ $received } / { $total } MB)

journal.cli.host.install.models.install.with.live.progress.preparing.parakeet.speech.model.model = menyiapkan model ucapan parakeet: { $model_name }

journal.cli.host.install.models.parakeet.ready.parakeet.cpp.check.failed.model = pemeriksaan { $literal_1 } gagal: model tidak ada di { $path }

journal.cli.host.install.models.parakeet.ready.parakeet.cpp.check.failed.name = pemeriksaan { $literal_1 } gagal: { $name } tidak ada di { $path }

journal.cli.host.install.models.parakeet.ready.parakeet.cpp.check.failed.name.not.executable.at.path = pemeriksaan { $literal_1 } gagal: { $name } tidak dapat dieksekusi di { $path }

journal.cli.host.install.models.parakeet.ready.parakeet.cpp.check.failed.record = pemeriksaan { $literal_1 } gagal: catatan instalasi model ucapan tidak ada, tidak dapat dibaca, atau tidak cocok dengan file di { $path }. jalankan `{ $install_command }` untuk memperbaikinya.

journal.cli.host.install.models.parakeet.ready.parakeet.model.path.missing = jalur model parakeet tidak ada

journal.cli.host.install.models.parakeet.ready.parakeet.path.missing = jalur parakeet tidak ada

journal.cli.host.install.models.parakeet.without.download.parakeet.install.unsupported.platform.os = instalasi parakeet: platform { $os }/{ $arch } tidak didukung; yang didukung: { $literal_1 }, { $literal_2 }

journal.cli.host.install.models.parakeet.without.download.parakeet.speech.recognition.ships.inside = parakeet: pengenalan ucapan disertakan di dalam aplikasi jurnal di windows, jadi tidak ada yang perlu diunduh

journal.cli.host.install.models.ready.line.model.ready.path = model siap: { $path }

journal.cli.host.install.models.resolve.variant.invalid.variant.cuda.use.cpu = { $literal_1 }={ $literal_2 } tidak valid; gunakan { $literal_3 } pada { $os }/{ $arch }

journal.cli.host.install.models.resolve.variant.invalid.variant.value.use.cpu = { $literal_1 }='{ $value }' tidak valid; gunakan { $literal_3 } atau { $literal_2 }

journal.cli.host.install.models.resolve.variant.variant.coreml.not.supported.on = varian { $literal_1 } tidak didukung pada { $os }

journal.cli.host.install.models.resolve.variant.variant.coreml.not.supported.on.supported.on.os.arch = varian { $literal_1 } tidak didukung pada { $os }/{ $arch }

journal.cli.host.install.models.resolve.variant.variant.cpu.not.supported.on = varian { $literal_1 } tidak didukung pada { $os }

journal.cli.host.install.models.resolve.variant.variant.cpu.not.supported.on.supported.on.os.arch = varian { $literal_1 } tidak didukung pada { $os }/{ $arch }

journal.cli.host.install.models.resolve.variant.variant.cuda.not.supported.on = varian { $literal_1 } tidak didukung pada { $os }

journal.cli.host.install.models.resolve.variant.variant.cuda.not.supported.on.supported.on.os.arch = varian { $literal_1 } tidak didukung pada { $os }/{ $arch }

journal.cli.host.install.models.rfdetr.bundled.asset.disclosure.rf.detr.assets.verifying.bundled = aset rf-detr: memverifikasi mesin { $literal_2 } { $version } bawaan ({ $literal_3 }) dan bobot { $literal_4 } nano { $literal_5 } ({ $literal_3 }). lihat { $literal_1 }.

journal.cli.host.install.models.rfdetr.repair.object.detection.unavailable.repair.or = deteksi objek tidak tersedia. perbaiki atau instal ulang jurnal Anda. { $error }

journal.cli.host.install.models.run.inner.speech.install.already.running.wait = instalasi ucapan sudah berjalan; tunggu sampai selesai

journal.cli.host.install.models.run.inner.with.bundled.asset.verification.failed = verifikasi aset bawaan gagal: { $error }

journal.cli.host.install.models.run.inner.with.observing.parakeet.install.state.suffix = memeriksa instalasi parakeet: { $state }{ $suffix }

journal.cli.host.install.models.run.inner.with.parakeet.install.already.running.for = instalasi parakeet sudah berjalan untuk target lain

journal.cli.host.install.models.run.inner.with.parakeet.install.failed = instalasi parakeet gagal

journal.cli.host.install.models.run.inner.with.timed.out.observing.parakeet.install = waktu habis saat memeriksa instalasi parakeet

journal.cli.host.install.models.usage = usage: { $syntax }{ $line_break }{ $spaces_30 }{ $syntax_4 }{ $line_break }{ $spaces_30 }{ $syntax_5 }{ $line_break }

journal.cli.host.install.provider.dispatch.message.provider.install.failed = instalasi { $provider } gagal

journal.cli.host.install.provider.global.local.model.assets.downloading.llama = aset model lokal: mengunduh runtime { $literal_4 } ({ $literal_7 }; build { $literal_6 } juga memuat komponen runtime berlisensi { $literal_5 }) dan model ({ $literal_3 }) dari { $literal_2 }. lihat { $literal_1 }.

journal.cli.host.install.provider.global.local.thinking.downloads.model.and = pemikiran lokal mengunduh model dan proyektor visi ({ $literal_3 }) dari { $literal_2 } saat diperlukan. runtime disertakan bersama jurnal. lihat { $literal_1 }.

journal.cli.host.install.provider.global.local.thinking.downloads.model.apache = pemikiran lokal mengunduh model ({ $literal_3 }) dari { $literal_2 }. runtime { $literal_4 } disertakan bersama jurnal. lihat { $literal_1 }.

journal.cli.host.install.provider.global.parakeet.cpp.and.its.speech = { $literal_2 } dan model ucapannya disertakan bersama jurnal di windows, jadi tidak ada yang perlu diinstal. lihat { $literal_1 }.

journal.cli.host.install.provider.global.parakeet.cpp.can.t.run = { $literal_1 } tidak dapat berjalan di mac. sebagai gantinya, mac melakukan transkripsi dengan model { $literal_2 } miliknya.

journal.cli.host.install.provider.global.parakeet.cpp.fetches.speech.model = { $literal_3 } disertakan bersama jurnal. sebelum dapat berjalan, jurnal Anda mengambil model ucapan ({ $literal_4 }) dari { $literal_2 } ke cache penyedia jurnal ini. lihat { $literal_1 }.

journal.cli.host.install.provider.help = usage: { $syntax }{ $line_break }{ $line_break }Instal atau coba lagi runtime penyedia.{ $line_break }{ $line_break }argumen posisional:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_8 }Penyedia yang akan diinstal: '{ $literal }' atau '{ $literal_7 }'.{ $line_break }{ $line_break }opsi:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }tampilkan pesan bantuan ini lalu keluar{ $line_break }

journal.cli.host.install.provider.local.target.sha.local.fingerprint.dispatch.omitted.target = pengiriman sidik jari lokal tidak menyertakan target_fingerprint_sha256

journal.cli.host.install.provider.observe.existing.with.provider.install.already.running.for = instalasi { $provider } sudah berjalan untuk target lain

journal.cli.host.install.provider.observe.existing.with.timed.out.observing.provider.install = waktu habis saat memeriksa instalasi { $provider }

journal.cli.host.install.provider.progress.line.observing.provider.install.state.suffix = memeriksa instalasi { $provider }: { $state }{ $suffix }

journal.cli.host.install.provider.run.inner.with.parakeet.already.installed = parakeet sudah terinstal

journal.cli.host.install.provider.run.inner.with.unsupported.provider.provider.supported.local = penyedia { $provider } tidak didukung; yang didukung: { $literal_1 }

journal.cli.host.install.provider.run.local.inner.with.platform.and.target.sha.local.already.installed = lokal sudah terinstal

journal.cli.host.install.provider.unavailable.status.error.could.not.read.persisted.provider = tidak dapat membaca status instalasi { $provider } yang disimpan: { $error }

journal.cli.host.install.provider.usage = usage: { $syntax }{ $line_break }

journal.cli.host.installation.executable = tidak dapat me-resolve file executable saat ini: { $error }

journal.cli.host.installation.executable.parent = file executable saat ini tidak memiliki direktori induk

journal.cli.host.installation.recovery = instalasi ini tidak dapat diverifikasi.{ $line_break }jalankan `{ $setup }` untuk memeriksanya. jika penyiapan selesai dengan baik, coba lagi.{ $line_break }detail: { $detail }

journal.cli.host.installation.root = tidak dapat me-resolve root identitas instalasi dari { $directory }

journal.cli.host.logs.count = jumlah tidak valid: { $detail }

journal.cli.host.logs.follow.descriptor = katalog gagal untuk { $path }: deskriptor oplog berubah saat diikuti

journal.cli.host.logs.follow.empty = Tidak ditemukan file log.

journal.cli.host.logs.follow.failed = { $operation } gagal untuk { $path }

journal.cli.host.logs.follow.root = katalog gagal untuk { $path }: root jurnal tidak tersedia

journal.cli.host.logs.follow.source = { $operation } gagal untuk { $path }: { $source }

journal.cli.host.logs.grep.compile = pola regex tidak dapat dikompilasi

journal.cli.host.logs.grep.invalid = pola regex tidak valid pada offset byte { $offset }

journal.cli.host.logs.grep.unsupported = fitur regex '{ $family }' tidak didukung pada offset byte { $offset }

journal.cli.host.logs.health.error = log kesehatan sistem: { $detail }

journal.cli.host.logs.health.usage = { $command }: kesalahan: { $detail }

journal.cli.host.logs.service.empty = === log layanan === (tidak ada file oplog)

journal.cli.host.logs.service.error = log layanan: { $detail }

journal.cli.host.logs.service.heading = === log layanan ===

journal.cli.host.logs.service.operation = { $operation } gagal: { $source }

journal.cli.host.logs.service.unsupported = Kesalahan: platform '{ $platform }' tidak didukung

journal.cli.host.logs.since.invalid = Waktu tidak valid: '{ $input }'. Gunakan misalnya { $examples }

journal.cli.host.logs.since.overflow = bilangan bulat Python terlalu besar untuk dikonversi ke int C

journal.cli.host.main.windows.service.admission.failed = admisi layanan windows gagal: { $error }

journal.cli.host.malformed.jsonl.warning.solstone.observe.utils.invalid.json.at.line.in = { $literal_warning_solstone_observe_utils }:{ $literal_json } tidak valid di baris { $line } pada { $path }: { $error }

journal.cli.host.mcp.activity.activity = { $command_solstone_journal_mcp_activity }: { $error }

journal.cli.host.mcp.activity.activity.is.not.compiled.into.this.build = { $command_solstone_journal_mcp_activity } tidak dikompilasi ke dalam build ini

journal.cli.host.mcp.activity.activity.unknown.outcome = { $command_solstone_journal_mcp_activity }: hasil { $value } tidak dikenal

journal.cli.host.mcp.activity.activity.unknown.tool = { $command_solstone_journal_mcp_activity }: alat { $value } tidak dikenal

journal.cli.host.mcp.activity.bytes = { $space_4 }byte:    { $space_3 }{ $byte_count }

journal.cli.host.mcp.activity.created = { $space_4 }dibuat:     { $created }

journal.cli.host.mcp.activity.help = usage: { $syntax }{ $line_break }{ $spaces_37 }{ $syntax_4 }{ $line_break }{ $spaces_37 }{ $syntax_5 }{ $line_break }{ $line_break }Tampilkan apa yang diminta koneksi dan bagaimana tiap permintaan berakhir.{ $line_break }{ $line_break }opsi:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_11 }tampilkan pesan bantuan ini lalu keluar{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_8 }hanya koneksi token Bearer, berdasarkan labelnya{ $line_break }{ $spaces_2 }{ $option_11 }{ $spaces_4 }hanya koneksi { $term }, berdasarkan ID kliennya{ $line_break }{ $spaces_2 }{ $option_14 }{ $spaces_2 }dengan { $flag }, izin akses mana, jika satu ID klien memiliki beberapa{ $line_break }{ $spaces_2 }{ $option_16 }{ $spaces_10 }hanya permintaan ke alat ini{ $line_break }{ $spaces_2 }{ $option_18 }{ $spaces_4 }hanya permintaan yang berakhir seperti ini{ $line_break }{ $spaces_2 }{ $option_19 }{ $spaces_2 }dari tanggal ini{ $line_break }{ $spaces_2 }{ $option_20 }{ $spaces_4 }hingga dan termasuk tanggal ini{ $line_break }{ $spaces_2 }{ $option_21 }{ $spaces_12 }maksimal N permintaan, 1 hingga 1000 (default: 20){ $line_break }{ $spaces_2 }{ $option_23 }{ $spaces_15 }cetak { $term_25 }{ $line_break }

journal.cli.host.mcp.activity.no.match = { $examined_quantity ->
    *[other] Tidak ada yang cocok dari { $examined } item yang diperiksa; mungkin masih ada yang lebih lama.
}

journal.cli.host.mcp.activity.no.recorded.mcp.activity.matches = Tidak ada aktivitas { $literal_mcp } tercatat yang cocok.

journal.cli.host.mcp.activity.origin = { $space_4 }asal:     { $space_2 }{ $origin }

journal.cli.host.mcp.activity.raise.limit.or.narrow.day.from.day.to.to.see = Tingkatkan { $literal_limit } atau persempit { $literal_day_from }/{ $literal_day_to } untuk melihat lebih banyak.

journal.cli.host.mcp.activity.reason = { $space_4 }alasan:   { $space_2 }{ $reason }

journal.cli.host.mcp.activity.record = { $space_4 }item:     { $space_2 }{ $day }/{ $segment }

journal.cli.host.mcp.activity.request = { $space_4 }permintaan: { $rendered }

journal.cli.host.mcp.activity.request.arguments.exceeded.the.record.bound.and.were.not.stored = { $space_4 }permintaan: (argumen melebihi batas ukuran item dan tidak disimpan)

journal.cli.host.mcp.activity.request.legacy = { $space_4 }permintaan: (skema 1: tidak tercatat)

journal.cli.host.mcp.activity.result = { $count_quantity ->
    *[other] { $space_4 }hasil:    { $space_2 }{ $count } hasil, hash { $digest }
}

journal.cli.host.mcp.activity.result.targets = { $count_quantity ->
    *[other] { $space_4 }hasil:    { $space_2 }{ $count } hasil, hash { $digest }, target { $targets }
}

journal.cli.host.mcp.activity.result.truncated = { $count_quantity ->
    *[other] { $space_4 }hasil:    { $space_2 }{ $count } hasil, hash { $digest }, target { $targets }, ...
}

journal.cli.host.mcp.activity.schema.connection = (skema 1: tidak ada koneksi tercatat)

journal.cli.host.mcp.activity.shown.complete = { $shown_quantity ->
    *[other] { $shown } item ditampilkan dari { $examined } yang diperiksa. { $counts }
}

journal.cli.host.mcp.activity.shown.partial = { $shown_quantity ->
    *[other] { $shown } item ditampilkan dari { $examined } yang diperiksa (mungkin masih ada yang lebih lama). { $counts }
}

journal.cli.host.mcp.activity.unreadable = { $count_quantity ->
    *[other] { $count } item dalam rentang tidak dapat diurai dan tidak dihitung di atas.
}

journal.cli.host.mcp.connect.clients.footer = saat diminta, masukkan kode pemasangan dan pilih izin di browser Anda.

journal.cli.host.mcp.connect.clients.heading = hubungkan agen pemrograman di komputer ini:

journal.cli.host.mcp.connect.help = usage: { $syntax }{ $line_break }{ $line_break }tampilkan cara menghubungkan agen pemrograman lokal dan periksa kesiapan { $term } lokal.{ $line_break }{ $line_break }opsi:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_4 }tampilkan pesan bantuan ini lalu keluar{ $line_break }{ $spaces_2 }{ $json_option }{ $spaces_8 }keluarkan { $json_term } yang dapat dibaca mesin{ $line_break }

journal.cli.host.mcp.connect.local.config.error = { $term } lokal: { $url } (tidak dapat membaca konfigurasi jurnal)

journal.cli.host.mcp.connect.local.disabled = { $term } lokal: { $url } (dinonaktifkan di tampilan agen)

journal.cli.host.mcp.connect.local.listening = { $term } lokal: { $url } (menerima koneksi)

journal.cli.host.mcp.connect.local.not.running = { $term } lokal: { $url } (tidak berjalan. mulai jurnal Anda dengan { $up_cmd } atau buka aplikasi jurnal.)

journal.cli.host.mcp.connect.local.port.in.use = { $term } lokal: { $url } (port { $port } sedang digunakan program lain)

journal.cli.host.mcp.connect.local.unreachable = { $term } lokal: { $url } (dilaporkan berjalan, tetapi tidak menjawab)

journal.cli.host.mcp.connect.not.compiled = { $cmd } tidak dikompilasi ke dalam build ini

journal.cli.host.mcp.connect.pairing.closed = waktu pemasangan: sudah habis. buka tampilan agen jurnal Anda untuk mendapatkan kode pemasangan:

journal.cli.host.mcp.connect.pairing.locked = waktu pemasangan: terkunci setelah terlalu banyak upaya. buka tampilan agen jurnal Anda untuk kode pemasangan baru:

journal.cli.host.mcp.connect.pairing.open = waktu pemasangan: aktif (kedaluwarsa { $expires_at })

journal.cli.host.mcp.connect.pairing.other.door = waktu pemasangan: kode pemasangan saat ini untuk rute lain. buka tampilan agen jurnal Anda untuk kode pemasangan lokal:

journal.cli.host.mcp.connect.pairing.unavailable = waktu pemasangan: tidak tersedia (tidak dapat membaca penyimpanan { $oauth_term })

journal.cli.host.mcp.connect.remote.heading = rute { $term } aktif lainnya:

journal.cli.host.mcp.connect.uninitialized = jurnal Anda belum disiapkan di komputer ini. jalankan { $setup_cmd } terlebih dahulu.

journal.cli.host.mcp.help = usage: { $syntax }{ $line_break }{ $line_break }opsi:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }tampilkan pesan bantuan ini lalu keluar{ $line_break }{ $line_break }subperintah:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_15 }Jalankan endpoint { $term }{ $line_break }{ $spaces_2 }{ $subcommand_9 }{ $spaces_12 }Jalankan koneksi untuk agen di komputer ini{ $line_break }{ $spaces_2 }{ $subcommand_10 }{ $spaces_16 }Tampilkan status endpoint { $term }{ $line_break }{ $spaces_2 }{ $subcommand_12 }{ $spaces_17 }Kelola token Bearer { $term }{ $line_break }{ $spaces_2 }{ $subcommand_14 }{ $spaces_15 }Kelola kode pemasangan agen{ $line_break }{ $spaces_2 }{ $subcommand_15 }{ $spaces_17 }Kelola klien { $term_16 } terdaftar{ $line_break }{ $spaces_2 }{ $subcommand_17 }{ $spaces_12 }kelola izin koneksi{ $line_break }{ $spaces_2 }{ $subcommand_18 }{ $spaces_14 }Tampilkan apa yang diminta koneksi dan bagaimana tiap permintaan berakhir{ $line_break }{ $spaces_2 }{ $subcommand_20 }{ $spaces_17 }Jalankan satu pembacaan { $term } tanpa membuka port{ $line_break }

journal.cli.host.mcp.help.v2 = usage: { $syntax }{ $line_break }{ $line_break }opsi:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }tampilkan pesan bantuan ini lalu keluar{ $line_break }{ $line_break }subperintah:{ $line_break }{ $spaces_2 }{ $subcommand_0 }{ $spaces_15 }tampilkan cara menghubungkan agen pemrograman lokal dan periksa kesiapan { $term } lokal{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_15 }jalankan endpoint { $term }{ $line_break }{ $spaces_2 }{ $subcommand_9 }{ $spaces_12 }jalankan koneksi untuk agen di komputer ini{ $line_break }{ $spaces_2 }{ $subcommand_10 }{ $spaces_16 }tampilkan status endpoint { $term }{ $line_break }{ $spaces_2 }{ $subcommand_12 }{ $spaces_17 }kelola token Bearer { $term }{ $line_break }{ $spaces_2 }{ $subcommand_14 }{ $spaces_15 }kelola kode pemasangan agen{ $line_break }{ $spaces_2 }{ $subcommand_15 }{ $spaces_17 }kelola klien { $term_16 } terdaftar{ $line_break }{ $spaces_2 }{ $subcommand_17 }{ $spaces_12 }kelola izin koneksi{ $line_break }{ $spaces_2 }{ $subcommand_18 }{ $spaces_14 }tampilkan apa yang diminta koneksi dan bagaimana tiap permintaan berakhir{ $line_break }{ $spaces_2 }{ $subcommand_20 }{ $spaces_17 }jalankan satu pembacaan { $term } tanpa membuka port{ $line_break }

journal.cli.host.mcp.local.door.help = usage: { $syntax }{ $line_break }{ $line_break }Jalankan koneksi untuk agen di komputer ini.{ $line_break }{ $line_break }opsi:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }tampilkan pesan bantuan ini lalu keluar{ $line_break }

journal.cli.host.mcp.local.door.local.door.is.not.compiled.into.this.build = { $command_solstone_journal_mcp_local_door } tidak dikompilasi ke dalam build ini

journal.cli.host.mcp.local.door.mcp.local.door.failed = mcp local-door gagal: { $class }

journal.cli.host.mcp.oauth.error.detail = { $command_solstone_journal_mcp } { $command } { $operation }: { $error }

journal.cli.host.mcp.oauth.help = usage: { $syntax }{ $line_break }{ $line_break }Kelola klien { $term } terdaftar.{ $line_break }{ $line_break }opsi:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }tampilkan pesan bantuan ini lalu keluar{ $line_break }{ $line_break }subperintah:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_8 }Tampilkan daftar klien { $term } terdaftar{ $line_break }{ $spaces_2 }{ $subcommand_8 }{ $spaces_6 }Cabut klien { $term } terdaftar{ $line_break }

journal.cli.host.mcp.oauth.list.help = usage: { $syntax }{ $line_break }{ $line_break }Tampilkan daftar klien { $term } terdaftar.{ $line_break }{ $line_break }opsi:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }tampilkan pesan bantuan ini lalu keluar{ $line_break }

journal.cli.host.mcp.oauth.oauth.is.not.compiled.into.this.build = { $command_solstone_journal_mcp_oauth } tidak dikompilasi ke dalam build ini

journal.cli.host.mcp.oauth.oauth.revoke.no.such.oauth.client = { $command_solstone_journal_mcp_oauth_revoke }: tidak ada klien { $literal_oauth } tersebut

journal.cli.host.mcp.oauth.revoke.help = usage: { $syntax }{ $line_break }{ $line_break }Cabut klien { $term } terdaftar.{ $line_break }{ $line_break }opsi:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_13 }tampilkan pesan bantuan ini lalu keluar{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_2 }klien yang dicabut{ $line_break }

journal.cli.host.mcp.oauth.revoked.oauth.client = Klien { $literal_oauth } { $client_id } dicabut.

journal.cli.host.mcp.pairing.at.expires.at = Kedaluwarsa pada { $expires_at }.

journal.cli.host.mcp.pairing.at.it.works.only.at.your.own.domain = Hanya berfungsi di domain Anda sendiri.

journal.cli.host.mcp.pairing.at.it.works.only.for.an.agent.on.this.computer = Hanya berfungsi untuk agen di komputer ini.

journal.cli.host.mcp.pairing.at.it.works.only.for.an.agent.on.this.computer.to = Hanya berfungsi untuk agen di komputer ini. Untuk menghubungkan agen dengan cara lain, gunakan { $literal_door } lan, { $literal_solstone_me } atau hostname.

journal.cli.host.mcp.pairing.at.it.works.only.for.an.agent.on.your.network = Hanya berfungsi untuk agen di jaringan Anda.

journal.cli.host.mcp.pairing.at.it.works.only.through.solstone.me = Hanya berfungsi melalui { $literal_solstone_me }.

journal.cli.host.mcp.pairing.at.pairing.generate.no.hostname.is.set.up.for.this.journal = { $command_solstone_journal_mcp_pairing_generate }: belum ada hostname yang disiapkan untuk jurnal ini. siapkan dulu di tampilan agen.

journal.cli.host.mcp.pairing.at.pairing.generate.this.journal.s.config.could.not.be.read = { $command_solstone_journal_mcp_pairing_generate }: konfigurasi jurnal ini tidak dapat dibaca.

journal.cli.host.mcp.pairing.at.pairing.revoke.no.active.pairing.code.to.revoke = { $command_solstone_journal_mcp_pairing_revoke }: tidak ada kode pemasangan aktif untuk dicabut

journal.cli.host.mcp.pairing.at.revoked.the.active.pairing.code = Kode pemasangan aktif dicabut.

journal.cli.host.mcp.pairing.at.save.this.now.it.will.not.be.shown.again.and = Simpan sekarang. Kode ini tidak akan ditampilkan lagi dan tidak dapat dipulihkan:

journal.cli.host.mcp.pairing.generate.help = usage: { $syntax }{ $line_break }{ $line_break }Buat kode pemasangan untuk agen, berlaku selama 10 menit dan satu kali pakai. Kode ditampilkan sekali.{ $line_break }{ $line_break }opsi:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }tampilkan pesan bantuan ini lalu keluar{ $line_break }{ $spaces_2 }{ $flag } { $choices }{ $line_break }{ $spaces_24 }tempat kode berfungsi (default: { $literal }, agen di komputer ini){ $line_break }

journal.cli.host.mcp.pairing.generated = Kode pemasangan dibuat, berlaku selama 10 menit dan satu kali pakai.

journal.cli.host.mcp.pairing.help = usage: { $syntax }{ $line_break }{ $line_break }Kelola kode pemasangan agen.{ $line_break }{ $line_break }opsi:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }tampilkan pesan bantuan ini lalu keluar{ $line_break }{ $line_break }subperintah:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_4 }Buat kode pemasangan{ $line_break }{ $spaces_2 }{ $subcommand_7 }{ $spaces_6 }Cabut kode pemasangan saat ini{ $line_break }

journal.cli.host.mcp.pairing.pairing.is.not.compiled.into.this.build = { $command_solstone_journal_mcp_pairing } tidak dikompilasi ke dalam build ini

journal.cli.host.mcp.pairing.revoke.help = usage: { $syntax }{ $line_break }{ $line_break }Cabut kode pemasangan saat ini.{ $line_break }{ $line_break }opsi:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }tampilkan pesan bantuan ini lalu keluar{ $line_break }

journal.cli.host.mcp.permission.categories = Kategori:     { $categories }

journal.cli.host.mcp.permission.clear.help = usage: { $syntax }{ $line_break }{ $line_break }bersihkan izin satu koneksi.{ $line_break }{ $line_break }opsi:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_11 }tampilkan pesan bantuan ini lalu keluar{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_8 }koneksi token Bearer, berdasarkan labelnya{ $line_break }{ $spaces_2 }{ $option_8 }{ $spaces_4 }koneksi { $term }, berdasarkan ID kliennya{ $line_break }{ $spaces_2 }{ $option_11 }{ $spaces_2 }dengan { $flag }, izin akses mana, jika satu ID klien memiliki beberapa{ $line_break }

journal.cli.host.mcp.permission.cleared.permission.for.connection = Izin untuk koneksi { $connection } dibersihkan.

journal.cli.host.mcp.permission.connection = Koneksi:      { $connection }

journal.cli.host.mcp.permission.generation = Generasi:     { $generation }

journal.cli.host.mcp.permission.help = usage: { $syntax }{ $line_break }{ $line_break }kelola izin koneksi.{ $line_break }{ $line_break }opsi:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }tampilkan pesan bantuan ini lalu keluar{ $line_break }{ $line_break }subperintah:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_8 }tampilkan izin, untuk semua koneksi atau satu koneksi{ $line_break }{ $spaces_2 }{ $subcommand_7 }{ $spaces_9 }tetapkan izin satu koneksi{ $line_break }{ $spaces_2 }{ $subcommand_9 }{ $spaces_7 }bersihkan izin satu koneksi{ $line_break }

journal.cli.host.mcp.permission.list.facets.v2 = { $state ->
    [paused] { $connection }{ $tab }generasi: { $generation }{ $tab }status: dijeda{ $tab }baca: faset ({ $facets })
    [active] { $connection }{ $tab }generasi: { $generation }{ $tab }status: aktif{ $tab }baca: faset ({ $facets })
   *[unknown] { $connection }{ $tab }generasi: { $generation }{ $tab }status: tidak diketahui{ $tab }baca: faset ({ $facets })
}

journal.cli.host.mcp.permission.list.none.v2 = { $state ->
    [paused] { $connection }{ $tab }generasi: { $generation }{ $tab }status: dijeda{ $tab }tidak ada izin baca
    [active] { $connection }{ $tab }generasi: { $generation }{ $tab }status: aktif{ $tab }tidak ada izin baca
   *[unknown] { $connection }{ $tab }generasi: { $generation }{ $tab }status: tidak diketahui{ $tab }tidak ada izin baca
}

journal.cli.host.mcp.permission.list.tiles.off = petak: nonaktif

journal.cli.host.mcp.permission.list.tiles.on = petak: aktif

journal.cli.host.mcp.permission.list.tiles.only = { $connection }{ $tab }petak: aktif (baca dan sarankan)

journal.cli.host.mcp.permission.list.tiles.only.unreadable = { $connection }{ $tab }petak: tidak dapat dibaca

journal.cli.host.mcp.permission.list.tiles.unreadable = petak: tidak dapat dibaca

journal.cli.host.mcp.permission.list.whole.v2 = { $state ->
    [paused] { $connection }{ $tab }generasi: { $generation }{ $tab }status: dijeda{ $tab }baca: { $literal_whole_journal }
    [active] { $connection }{ $tab }generasi: { $generation }{ $tab }status: aktif{ $tab }baca: { $literal_whole_journal }
   *[unknown] { $connection }{ $tab }generasi: { $generation }{ $tab }status: tidak diketahui{ $tab }baca: { $literal_whole_journal }
}

journal.cli.host.mcp.permission.no.mcp.connection.permissions.configured = Tidak ada izin koneksi { $literal_mcp } yang dikonfigurasi.

journal.cli.host.mcp.permission.no.permission.was.configured.for.connection = Tidak ada izin yang dikonfigurasi untuk koneksi { $connection }.

journal.cli.host.mcp.permission.permission.clear = { $command_solstone_journal_mcp_permission_clear }: { $error }

journal.cli.host.mcp.permission.permission.management.is.not.compiled.into.this.build = pengelolaan { $command_solstone_journal_mcp_permission } tidak dikompilasi ke dalam build ini

journal.cli.host.mcp.permission.permission.no.permission.configured = Izin:         tidak ada izin dikonfigurasi

journal.cli.host.mcp.permission.permission.set = { $command_solstone_journal_mcp_permission_set }: { $error }

journal.cli.host.mcp.permission.permission.set.choose.a.category.from = { $command_solstone_journal_mcp_permission_set }: pilih kategori dari { $categories }

journal.cli.host.mcp.permission.permission.set.choose.places.precision = { $command_solstone_journal_mcp_permission_set }: pilih tingkat detail tempat dari { $levels }

journal.cli.host.mcp.permission.permission.set.places.precision.requires.places = { $command_solstone_journal_mcp_permission_set }: { $flag } memerlukan { $category_flag }

journal.cli.host.mcp.permission.permission.show = { $command_solstone_journal_mcp_permission_show }: { $error }

journal.cli.host.mcp.permission.places.precision = Detail tempat: { $precision }

journal.cli.host.mcp.permission.read.no.read.permission.configured = Baca:  { $space_7 }tidak ada izin baca dikonfigurasi

journal.cli.host.mcp.permission.scope.facets = Cakupan baca: faset ({ $facets })

journal.cli.host.mcp.permission.scope.whole = Cakupan baca: { $literal_whole_journal }

journal.cli.host.mcp.permission.set.facet.requires.category = { $command_solstone_journal_mcp_permission_set }: { $flag_facet } memerlukan { $flag_preset } atau setidaknya satu { $flag_category }

journal.cli.host.mcp.permission.set.help.places.precision = { $spaces_2 }{ $option }{ $spaces_2 }tingkat detail lokasi saat { $flag } ditetapkan: { $values } (default: { $default }){ $line_break }

journal.cli.host.mcp.permission.set.help.tiles = { $spaces_2 }{ $opt_preset }{ $spaces_5 }terapkan { $val_everyday } atau { $val_everything } (termasuk petak saat tersedia){ $line_break }{ $spaces_2 }{ $opt_tiles }{ $spaces_13 }izinkan membaca file petak dan menyarankan petak (nonaktif kecuali Anda memberikan { $flag_preset } atau { $opt_tiles }; setiap { $sub_set } mengganti izin yang ada){ $line_break }{ $spaces_2 }{ $opt_no_tiles }{ $spaces_10 }nonaktifkan petak saat menggunakan { $flag_preset } atau { $flag_category } (gunakan { $sub_clear } untuk menghapus semua izin){ $line_break }

journal.cli.host.mcp.permission.set.help.v3 = usage: { $syntax }{ $line_break }{ $spaces_43 }{ $syntax_4 }{ $line_break }{ $spaces_43 }{ $syntax_5 }{ $line_break }{ $line_break }tetapkan izin satu koneksi.{ $line_break }{ $line_break }opsi:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_11 }tampilkan pesan bantuan ini lalu keluar{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_8 }koneksi token Bearer, berdasarkan labelnya{ $line_break }{ $spaces_2 }{ $option_11 }{ $spaces_4 }koneksi { $term }, berdasarkan ID kliennya{ $line_break }{ $spaces_2 }{ $option_14 }{ $spaces_2 }dengan { $flag }, izin akses mana, jika satu ID klien memiliki beberapa{ $line_break }{ $spaces_2 }{ $option_16 }{ $spaces_2 }jenis yang boleh dibaca koneksi ini (ulangi untuk tiap jenis){ $line_break }{ $spaces_2 }{ $option_17 }{ $spaces_8 }untuk pembacaan jurnal, hanya faset ini, berdasarkan nama; ulangi untuk lebih banyak (default: seluruh jurnal){ $line_break }

journal.cli.host.mcp.permission.set.mcp.read.permission.for.connection.generation = Izin baca { $literal_mcp } ditetapkan untuk koneksi { $connection } (generasi { $generation }).

journal.cli.host.mcp.permission.set.preset.conflict = { $command_solstone_journal_mcp_permission_set }: { $flag_preset } tidak dapat digabungkan dengan { $flag_category } atau { $flag_places_precision }

journal.cli.host.mcp.permission.set.preset.invalid = { $command_solstone_journal_mcp_permission_set }: pilih preset dari { $values }

journal.cli.host.mcp.permission.set.tiles.only = izin petak { $literal_mcp } ditetapkan untuk koneksi { $connection }.

journal.cli.host.mcp.permission.set.tiles.unavailable = { $command_solstone_journal_mcp_permission_set }: izin petak tidak dikompilasi ke dalam build ini

journal.cli.host.mcp.permission.show.help = usage: { $syntax }{ $line_break }{ $line_break }tampilkan izin, untuk semua koneksi atau untuk satu koneksi.{ $line_break }{ $line_break }opsi:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_11 }tampilkan pesan bantuan ini lalu keluar{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_8 }koneksi token Bearer, berdasarkan labelnya{ $line_break }{ $spaces_2 }{ $option_8 }{ $spaces_4 }koneksi { $term }, berdasarkan ID kliennya{ $line_break }{ $spaces_2 }{ $option_11 }{ $spaces_2 }dengan { $flag }, izin akses mana, jika satu ID klien memiliki beberapa{ $line_break }

journal.cli.host.mcp.permission.status = { $state ->
    [paused] Status: dijeda
    [active] Status: aktif
   *[unknown] Status: tidak diketahui
}

journal.cli.host.mcp.permission.tiles.off = Petak: nonaktif

journal.cli.host.mcp.permission.tiles.on = Petak: aktif (baca dan sarankan)

journal.cli.host.mcp.permission.tiles.unreadable = Petak: tidak dapat dibaca (diperlakukan sebagai nonaktif)

journal.cli.host.mcp.probe.help = usage: { $syntax }{ $line_break }{ $spaces_34 }{ $flag } { $argument } { $flag_6 } { $term }{ $line_break }{ $line_break }Jalankan satu pembacaan { $term_8 } sebagai koneksi, tanpa membuka port.{ $line_break }{ $line_break }opsi:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_11 }tampilkan pesan bantuan ini lalu keluar{ $line_break }{ $spaces_2 }{ $option_12 }{ $spaces_8 }koneksi token Bearer, berdasarkan labelnya{ $line_break }{ $spaces_2 }{ $option_14 }{ $spaces_4 }koneksi { $term_16 }, berdasarkan ID kliennya{ $line_break }{ $spaces_2 }{ $option_17 }{ $spaces_2 }dengan { $flag_18 }, izin akses mana, jika satu ID klien memiliki beberapa{ $line_break }{ $spaces_2 }{ $option_19 }{ $spaces_10 }alat yang dipanggil{ $line_break }{ $spaces_2 }{ $option_21 }{ $spaces_5 }argumen alat, sebagai objek { $term }{ $line_break }

journal.cli.host.mcp.service.help = usage: { $syntax }{ $line_break }{ $line_break }Jalankan endpoint { $term }.{ $line_break }{ $line_break }opsi:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }tampilkan pesan bantuan ini lalu keluar{ $line_break }

journal.cli.host.mcp.service.mcp.service.failed = layanan mcp gagal: { $class }

journal.cli.host.mcp.service.service.is.not.compiled.into.this.build = { $command_solstone_journal_mcp_service } tidak dikompilasi ke dalam build ini

journal.cli.host.mcp.status.capability.compiled.in.true = kemampuan disertakan dalam build: true

journal.cli.host.mcp.status.capability.disabled = kemampuan: nonaktif

journal.cli.host.mcp.status.capability.enabled = kemampuan: aktif

journal.cli.host.mcp.status.capability.error = kemampuan: kesalahan

journal.cli.host.mcp.status.help = usage: { $syntax }{ $line_break }{ $line_break }Tampilkan status endpoint { $term }.{ $line_break }{ $line_break }opsi:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }tampilkan pesan bantuan ini lalu keluar{ $line_break }

journal.cli.host.mcp.status.lan.disabled = koneksi LAN: nonaktif di port { $port }

journal.cli.host.mcp.status.lan.enabled = koneksi LAN: aktif di port { $port }

journal.cli.host.mcp.status.local.disabled = koneksi lokal: tidak aktif di { $resource }

journal.cli.host.mcp.status.local.enabled = koneksi lokal: aktif di { $resource }

journal.cli.host.mcp.status.mcp.capability.config.status.only.this.does.not.report.service = Hanya status kemampuan/konfigurasi { $literal_mcp }; ini tidak melaporkan apakah layanan berjalan.

journal.cli.host.mcp.status.status.could.not.read.bearer.token.ledger = { $command_solstone_journal_mcp_status }: tidak dapat membaca catatan token Bearer: { $error }

journal.cli.host.mcp.status.status.could.not.read.mcp.capability.configuration = { $command_solstone_journal_mcp_status }: tidak dapat membaca konfigurasi kemampuan { $literal_mcp }: { $error }

journal.cli.host.mcp.status.status.is.not.compiled.into.this.build = { $command_solstone_journal_mcp_status } tidak dikompilasi ke dalam build ini

journal.cli.host.mcp.status.status.mcp.capability.configuration.is.invalid = { $command_solstone_journal_mcp_status }: konfigurasi kemampuan { $literal_mcp } tidak valid: { $error }

journal.cli.host.mcp.status.token.count = jumlah token: { $count }

journal.cli.host.mcp.status.token.unavailable = jumlah token: tidak tersedia

journal.cli.host.mcp.token.create.help = usage: { $syntax }{ $line_break }{ $line_break }Buat token Bearer untuk satu koneksi. Token hanya ditampilkan sekali.{ $line_break }{ $line_break }opsi:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }tampilkan pesan bantuan ini lalu keluar{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_2 }nama untuk koneksi tujuan token tersebut{ $line_break }

journal.cli.host.mcp.token.created.bearer.token.for.label = Token Bearer dibuat untuk label { $label }.

journal.cli.host.mcp.token.grant.before.the.agent.connects.an.agent.that.connected.first = Beri akses sebelum agen terhubung. Agen yang terhubung lebih dulu mempertahankan daftar alat lamanya sampai terhubung kembali.

journal.cli.host.mcp.token.help = usage: { $syntax }{ $line_break }{ $line_break }Kelola token Bearer { $term }.{ $line_break }{ $line_break }opsi:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }tampilkan pesan bantuan ini lalu keluar{ $line_break }{ $line_break }subperintah:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_6 }Buat token Bearer untuk koneksi{ $line_break }{ $spaces_2 }{ $subcommand_8 }{ $spaces_8 }Tampilkan daftar token{ $line_break }{ $spaces_2 }{ $subcommand_10 }{ $spaces_6 }Cabut token{ $line_break }

journal.cli.host.mcp.token.list.help = usage: { $syntax }{ $line_break }{ $line_break }Tampilkan label tiap token dan waktu pembuatannya.{ $line_break }{ $line_break }opsi:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }tampilkan pesan bantuan ini lalu keluar{ $line_break }

journal.cli.host.mcp.token.revoke.help = usage: { $syntax }{ $line_break }{ $line_break }Cabut token Bearer untuk satu label.{ $line_break }{ $line_break }opsi:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }tampilkan pesan bantuan ini lalu keluar{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_2 }label token yang dicabut{ $line_break }

journal.cli.host.mcp.token.revoked.bearer.token.for.label = Token Bearer untuk label { $label } dicabut.

journal.cli.host.mcp.token.save.this.token.now.it.will.not.be.shown.again = Simpan token ini sekarang. Token ini tidak akan ditampilkan lagi dan tidak dapat dipulihkan:

journal.cli.host.mcp.token.token.management.is.not.compiled.into.this.build = pengelolaan { $command_solstone_journal_mcp_token } tidak dikompilasi ke dalam build ini

journal.cli.host.mcp.token.until.you.grant.it.read.access.an.agent.using.this = sampai Anda menetapkan izin untuknya, agen yang menggunakan token ini hanya melihat { $literal_save_memory } dan { $literal_recall_memory }. untuk menerapkan preset sehari-hari bagi pembacaan jurnal, plus membaca dan menyarankan petak saat tersedia (tambahkan { $literal_facet } NAME untuk membatasi pembacaan jurnal ke faset itu; petak tetap mencakup seluruh jurnal):

journal.cli.host.mcp.usage = usage: { $syntax }{ $line_break }

journal.cli.host.mcp.usage.v2 = usage: { $syntax }{ $line_break }

journal.cli.host.navigate.error.is.no.longer.supported.put.facet.selection.in.the.destination.url.for = { $command }: kesalahan: { $option } tidak lagi didukung. Letakkan pilihan faset di { $term } tujuan; misalnya, { $path }

journal.cli.host.navigate.help = usage: { $syntax }{ $line_break }{ $line_break }Arahkan browser ke suatu jalur.{ $line_break }{ $line_break }argumen posisional:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_18 }Jalur { $term } tujuan navigasi.{ $line_break }{ $line_break }opsi:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }tampilkan pesan bantuan ini lalu keluar{ $line_break }

journal.cli.host.navigate.print.navigation.navigate.path = Navigasi: { $path }

journal.cli.host.navigate.run.navigate.callosum.socket.unavailable.path = solstone journal navigate: kesalahan: soket { $literal_1 } tidak tersedia: { $path }

journal.cli.host.navigate.run.navigate.failed.encode.callosum.request = solstone journal navigate: kesalahan: gagal mengodekan permintaan { $literal_1 }: { $error }

journal.cli.host.navigate.usage = usage: { $syntax }{ $line_break }

journal.cli.host.open.help = usage: { $syntax }{ $line_break }{ $line_break }buka jurnal Anda di browser dengan tautan sekali pakai.{ $line_break }{ $line_break }argumen posisional:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_10 }halaman yang dibuka (default: /){ $line_break }{ $line_break }opsi:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_4 }tampilkan pesan bantuan ini lalu keluar{ $line_break }{ $spaces_2 }{ $option_8 }{ $spaces_3 }cetak tautan sekali pakai alih-alih membuka browser{ $line_break }

journal.cli.host.open.mint.could.not.make.link = jurnal Anda tidak dapat membuat tautan: { $error }

journal.cli.host.open.mint.could.not.make.link.try = jurnal Anda tidak dapat membuat tautan. coba lagi.

journal.cli.host.open.mint.response.from.could.not.be = respons dari jurnal Anda tidak dapat dibaca. coba lagi.

journal.cli.host.open.run.browser.could.not.be.opened = browser tidak dapat dibuka di sini. jalankan ulang perintah ini dengan { $literal_1 }, lalu buka tautan yang dicetak dalam satu menit.

journal.cli.host.open.run.open.it.from.another.computer = untuk membukanya dari komputer lain, teruskan dulu port jurnal melalui { $literal_1 }, dan biarkan terminal itu tetap terbuka:

journal.cli.host.open.run.open.url.path = buka jurnal Anda: { $url }{ $path }

journal.cli.host.open.socket.linux.down.isn.t.running.for.this = jurnal Anda tidak berjalan untuk akun ini di komputer ini, jadi tidak ada yang dapat dibuka. mulai dengan { $literal_1 }.

journal.cli.host.open.socket.linux.old.running.older.than.this.command = jurnal Anda yang sedang berjalan adalah versi yang lebih lama daripada perintah ini. mulai ulang dengan { $literal_1 }, lalu { $literal_2 }, dan coba lagi.

journal.cli.host.open.socket.mac.down.isn.t.running.for.this = jurnal Anda tidak berjalan untuk akun ini di komputer ini, jadi tidak ada yang dapat dibuka. buka aplikasi jurnal untuk memulainya.

journal.cli.host.open.socket.mac.old.running.older.than.this.command = jurnal Anda yang sedang berjalan adalah versi yang lebih lama daripada perintah ini. tutup aplikasi jurnal, buka lagi, dan coba lagi.

journal.cli.host.open.socket.windows.down.isn.t.running.for.this = jurnal Anda tidak berjalan untuk akun ini di komputer ini, jadi tidak ada yang dapat dibuka. mulai dari aplikasi jurnal, lalu coba lagi.

journal.cli.host.open.socket.windows.old.running.older.than.this.command = jurnal Anda yang sedang berjalan adalah versi yang lebih lama daripada perintah ini. mulai ulang dari aplikasi jurnal, lalu coba lagi.

journal.cli.host.open.usage = usage: { $syntax }{ $line_break }

journal.cli.host.parser.convey.argument.journal.expected.one.argument = { $command }: kesalahan: argumen { $flag }: diharapkan satu argumen

journal.cli.host.parser.convey.argument.port.expected.one.argument = { $command }: kesalahan: argumen { $flag }: diharapkan satu argumen

journal.cli.host.parser.convey.argument.port.invalid.int.value = { $command }: kesalahan: argumen { $flag }: nilai int tidak valid

journal.cli.host.parser.convey.argument.port.invalid.int.value.value = { $command }: kesalahan: argumen { $flag }: nilai int tidak valid: '{ $value }'

journal.cli.host.parser.convey.argument.port.must.be.between.n1.and.n65535 = { $command }: kesalahan: argumen { $flag }: harus antara 1 dan 65535

journal.cli.host.parser.convey.the.following.arguments.are.required.port = { $command }: kesalahan: argumen berikut wajib diisi: { $flag }

journal.cli.host.parser.convey.unrecognized.arguments.arguments = { $command }: kesalahan: argumen tidak dikenal: { $arguments }

journal.cli.host.parser.cortex.unrecognized.arguments.arguments = { $command }: kesalahan: argumen tidak dikenal: { $arguments }

journal.cli.host.parser.direct.port.value.argument.direct.port.invalid.int.value.value = { $command }: kesalahan: argumen { $flag }: nilai int tidak valid: '{ $value }'

journal.cli.host.parser.direct.port.value.argument.direct.port.must.be.between.n1.and.n65535 = { $command }: kesalahan: argumen { $flag }: harus antara 1 dan 65535

journal.cli.host.parser.grab.argument.out.expected.one.argument = { $command }: kesalahan: argumen { $flag }: diharapkan satu argumen

journal.cli.host.parser.grab.path.tokens.must.be.valid.unicode = { $command }: kesalahan: token jalur harus berupa Unicode yang valid

journal.cli.host.parser.grab.unrecognized.arguments.arguments = { $command }: kesalahan: argumen tidak dikenal: { $arguments }

journal.cli.host.parser.mcp.activity.expected.argument.after.name = { $command }: kesalahan: diharapkan argumen setelah { $name }

journal.cli.host.parser.mcp.activity.limit.must.be.between.n1.and.n1000 = { $command }: kesalahan: { $flag } harus antara 1 dan 1000

journal.cli.host.parser.mcp.activity.must.be.nonempty.name = { $command }: kesalahan: { $name } tidak boleh kosong

journal.cli.host.parser.mcp.activity.unknown.option.accepted.token.oauth.created.tool.outcome.day.from.day.to.limit.json.other = { $command }: kesalahan: opsi { $other } tidak dikenal; yang diterima: { $flag }, { $flag_2 }, { $flag_3 }, { $flag_4 }, { $flag_5 }, { $flag_6 }, { $flag_7 }, { $flag_8 }, { $flag_9 }

journal.cli.host.parser.mcp.connect.unexpected.arg = { $command }: kesalahan: argumen tidak dikenali untuk { $subcommand }: { $value }

journal.cli.host.parser.mcp.invalid.mcp.command.value = { $command }: kesalahan: perintah { $term } tidak valid: { $value }

journal.cli.host.parser.mcp.oauth.client.id.client.id.must.be.valid.utf.n8.and.nonempty = { $command }: kesalahan: client-id harus berupa { $term } yang valid dan tidak kosong

journal.cli.host.parser.mcp.oauth.client.id.expected.exactly.one.client.id.client.id.argument = { $command }: kesalahan: diharapkan tepat satu argumen { $flag } { $argument }

journal.cli.host.parser.mcp.oauth.client.id.the.following.arguments.are.required.client.id.client.id = { $command }: kesalahan: argumen berikut wajib diisi: { $flag } { $argument }

journal.cli.host.parser.mcp.oauth.invalid.mcp.oauth.command.value = { $command }: kesalahan: perintah { $term } oauth tidak valid: { $value }

journal.cli.host.parser.mcp.oauth.the.following.arguments.are.required.list.revoke = { $command }: kesalahan: argumen berikut wajib diisi: { $literal }, { $literal_2 }

journal.cli.host.parser.mcp.pairing.expected.optional.door.local.lan.solstone.me.hostname.argument = { $command }: kesalahan: diharapkan argumen opsional { $syntax }

journal.cli.host.parser.mcp.pairing.invalid.mcp.pairing.command.value = { $command }: kesalahan: perintah { $term } pairing tidak valid: { $value }

journal.cli.host.parser.mcp.pairing.the.following.arguments.are.required.generate.revoke = { $command }: kesalahan: argumen berikut wajib diisi: { $literal }, { $literal_2 }

journal.cli.host.parser.mcp.pairing.unknown.door.choose.one.of.local.lan.solstone.me.hostname = { $command }: kesalahan: cara terhubung tidak dikenal, pilih salah satu dari { $literal }, { $literal_2 }, { $literal_3 }, { $literal_4 }

journal.cli.host.parser.mcp.permission.invalid.mcp.permission.command.value = { $command }: kesalahan: perintah { $term } permission tidak valid: { $value }

journal.cli.host.parser.mcp.permission.set.at.least.one.category.is.required = { $command }: kesalahan: setidaknya satu { $flag } wajib diisi

journal.cli.host.parser.mcp.permission.set.category.must.be.nonempty = { $command }: kesalahan: kategori tidak boleh kosong

journal.cli.host.parser.mcp.permission.set.category.must.be.valid.utf.n8.and.nonempty = { $command }: kesalahan: kategori harus berupa { $term } yang valid dan tidak kosong

journal.cli.host.parser.mcp.permission.set.choice.required = { $command }: kesalahan: berikan { $flag_preset }, setidaknya satu { $flag_category }, atau { $flag_tiles }

journal.cli.host.parser.mcp.permission.set.expected.argument.after.category = { $command }: kesalahan: diharapkan argumen setelah { $flag }

journal.cli.host.parser.mcp.permission.set.expected.argument.after.facet = { $command }: kesalahan: diharapkan argumen setelah { $flag }

journal.cli.host.parser.mcp.permission.set.expected.argument.after.places.precision = { $command }: kesalahan: diharapkan argumen setelah { $flag }

journal.cli.host.parser.mcp.permission.set.expected.argument.after.preset = { $command }: kesalahan: diharapkan argumen setelah { $flag }

journal.cli.host.parser.mcp.permission.set.facet.name.must.be.nonempty = { $command }: kesalahan: nama faset tidak boleh kosong

journal.cli.host.parser.mcp.permission.set.facet.name.must.be.valid.utf.n8.and.nonempty = { $command }: kesalahan: nama faset harus berupa { $term } yang valid dan tidak kosong

journal.cli.host.parser.mcp.permission.set.notiles.alone = { $command }: kesalahan: { $flag_no_tiles } memerlukan { $flag_preset } atau setidaknya satu { $flag_category }; gunakan { $sub_clear } untuk menghapus semua izin

journal.cli.host.parser.mcp.permission.set.places.precision.must.be.nonempty = { $command }: kesalahan: tingkat detail tempat tidak boleh kosong

journal.cli.host.parser.mcp.permission.set.places.precision.must.be.valid.utf.n8.and.nonempty = { $command }: kesalahan: tingkat detail tempat harus berupa { $term } yang valid dan tidak kosong

journal.cli.host.parser.mcp.permission.set.places.precision.repeated = { $command }: kesalahan: { $flag } hanya boleh diberikan sekali

journal.cli.host.parser.mcp.permission.set.preset.nonempty = { $command }: kesalahan: preset harus berupa { $term } yang valid dan tidak kosong

journal.cli.host.parser.mcp.permission.set.preset.repeated = { $command }: kesalahan: { $flag } hanya boleh diberikan sekali

journal.cli.host.parser.mcp.permission.set.tiles.conflict = { $command }: kesalahan: { $flag_tiles } dan { $flag_no_tiles } tidak dapat digabungkan

journal.cli.host.parser.mcp.permission.the.following.arguments.are.required.show.set.clear = { $command }: kesalahan: argumen berikut wajib diisi: { $literal }, { $literal_2 }, { $literal_3 }

journal.cli.host.parser.mcp.probe.arguments.is.required = { $command }: kesalahan: { $flag } wajib diisi

journal.cli.host.parser.mcp.probe.expected.argument.after.arguments = { $command }: kesalahan: diharapkan argumen setelah { $flag }

journal.cli.host.parser.mcp.probe.expected.argument.after.tool = { $command }: kesalahan: diharapkan argumen setelah { $flag }

journal.cli.host.parser.mcp.probe.tool.is.required = { $command }: kesalahan: { $flag } wajib diisi

journal.cli.host.parser.mcp.required.v2 = { $command }: kesalahan: argumen berikut wajib diisi: { $literal_0 }, { $literal }, { $literal_2 }, { $literal_3 }, { $literal_4 }, { $literal_5 }, { $literal_6 }, { $literal_7 }, { $literal_8 }, { $literal_9 }

journal.cli.host.parser.mcp.target.created.cannot.be.used.with.token = { $command }: kesalahan: { $flag } tidak dapat digunakan dengan { $flag_2 }

journal.cli.host.parser.mcp.target.created.timestamp.must.be.nonempty = { $command }: kesalahan: stempel waktu pembuatan tidak boleh kosong

journal.cli.host.parser.mcp.target.created.timestamp.must.be.valid.utf.n8.and.nonempty = { $command }: kesalahan: stempel waktu pembuatan harus berupa { $term } yang valid dan tidak kosong

journal.cli.host.parser.mcp.target.expected.argument.after.created = { $command }: kesalahan: diharapkan argumen setelah { $flag }

journal.cli.host.parser.mcp.target.expected.argument.after.oauth = { $command }: kesalahan: diharapkan argumen setelah { $flag }

journal.cli.host.parser.mcp.target.expected.argument.after.token = { $command }: kesalahan: diharapkan argumen setelah { $flag }

journal.cli.host.parser.mcp.target.oauth.client.id.must.be.nonempty = { $command }: kesalahan: client-id oauth tidak boleh kosong

journal.cli.host.parser.mcp.target.oauth.client.id.must.be.valid.utf.n8.and.nonempty = { $command }: kesalahan: client-id oauth harus berupa { $term } yang valid dan tidak kosong

journal.cli.host.parser.mcp.target.one.of.token.or.oauth.is.required = { $command }: kesalahan: salah satu dari { $flag } atau { $flag_2 } wajib diisi

journal.cli.host.parser.mcp.target.specify.either.token.or.oauth.not.both = { $command }: kesalahan: tentukan { $flag } atau { $flag_2 }, bukan keduanya

journal.cli.host.parser.mcp.target.token.label.must.be.nonempty = { $command }: kesalahan: label token tidak boleh kosong

journal.cli.host.parser.mcp.target.token.label.must.be.valid.utf.n8.and.nonempty = { $command }: kesalahan: label token harus berupa { $term } yang valid dan tidak kosong

journal.cli.host.parser.mcp.target.unexpected.argument.option = { $command }: kesalahan: argumen tidak terduga: { $option }

journal.cli.host.parser.mcp.the.following.arguments.are.required.service.local.door.status.token.pairing.oauth.permission.activity.probe = { $command }: kesalahan: argumen berikut wajib diisi: { $literal }, { $literal_2 }, { $literal_3 }, { $literal_4 }, { $literal_5 }, { $literal_6 }, { $literal_7 }, { $literal_8 }, { $literal_9 }

journal.cli.host.parser.mcp.token.invalid.mcp.token.command.value = { $command }: kesalahan: perintah { $term } token tidak valid: { $value }

journal.cli.host.parser.mcp.token.label.expected.exactly.one.label.label.argument = { $command }: kesalahan: diharapkan tepat satu argumen { $flag } { $argument }

journal.cli.host.parser.mcp.token.label.label.must.be.valid.utf.n8.and.nonempty = { $command }: kesalahan: label harus berupa { $term } yang valid dan tidak kosong

journal.cli.host.parser.mcp.token.label.the.following.arguments.are.required.label.label = { $command }: kesalahan: argumen berikut wajib diisi: { $flag } { $argument }

journal.cli.host.parser.mcp.token.the.following.arguments.are.required.create.list.revoke = { $command }: kesalahan: argumen berikut wajib diisi: { $literal }, { $literal_2 }, { $literal_3 }

journal.cli.host.parser.schedule.unrecognized.arguments.arguments = { $command }: kesalahan: argumen tidak dikenal: { $arguments }

journal.cli.host.parser.spl.invalid.choice.choose.from.service.value = { $command }: kesalahan: pilihan tidak valid: { $value } (pilih dari { $literal })

journal.cli.host.parser.spl.the.following.arguments.are.required.service = { $command }: kesalahan: argumen berikut wajib diisi: { $literal }

journal.cli.host.parser.spl.unrecognized.arguments.arguments = { $command }: kesalahan: argumen tidak dikenal: { $arguments }

journal.cli.host.parser.supervisor.argument.direct.port.cannot.be.repeated = { $command }: kesalahan: argumen { $flag }: tidak dapat diulang

journal.cli.host.parser.supervisor.argument.direct.port.expected.one.argument = { $command }: kesalahan: argumen { $flag }: diharapkan satu argumen

journal.cli.host.parser.supervisor.argument.direct.port.invalid.int.value = { $command }: kesalahan: argumen { $flag }: nilai int tidak valid

journal.cli.host.parser.validate.day.day.must.be.eight.digits.yyyymmdd.got.value = { $command }: kesalahan: tanggal harus delapan digit ({ $argument }), diterima { $value }

journal.cli.host.process.admission = admisi proses jurnal gagal: { $error }

journal.cli.host.read.error.error.solstone.observe.utils.error.reading = { $literal_error_solstone_observe_utils }:Kesalahan saat membaca { $path }: { $error }

journal.cli.host.render.oauth.store.error.no.active.pairing.code = { $command_solstone_journal_mcp } { $command } { $operation }: tidak ada kode pemasangan aktif

journal.cli.host.render.oauth.store.error.no.such.oauth.client = { $command_solstone_journal_mcp } { $command } { $operation }: tidak ada klien { $literal_oauth } tersebut

journal.cli.host.render.supervisor.host.outcome.supervisor.failed.to.boot = supervisor gagal melakukan boot: { $reason }

journal.cli.host.render.supervisor.host.outcome.supervisor.lifecycle.shutdown.failed.cause.readiness.self.heartbeat.identity = penghentian siklus hidup supervisor gagal: cause={ $cause }, readiness={ $readiness }, self_heartbeat={ $self_heartbeat }, identity={ $identity }

journal.cli.host.render.token.store.error.token = { $command_solstone_journal_mcp_token } { $operation }: { $error }

journal.cli.host.render.token.store.error.token.a.bearer.token.already.exists.for.label = { $command_solstone_journal_mcp_token } { $operation }: token Bearer sudah ada untuk label { $label }

journal.cli.host.render.token.store.error.token.invalid.label = { $command_solstone_journal_mcp_token } { $operation }: label tidak valid: { $error }

journal.cli.host.render.token.store.error.token.no.bearer.token.exists.for.label = { $command_solstone_journal_mcp_token } { $operation }: tidak ada token Bearer untuk label { $label }

journal.cli.host.resolve.connection.key.solstone.journal.mcp.failed.to.query.oauth.store = { $command_solstone_journal_mcp }: gagal mengueri penyimpanan oauth: { $e }

journal.cli.host.resolve.connection.key.solstone.journal.mcp.failed.to.query.token.store = { $command_solstone_journal_mcp }: gagal mengueri penyimpanan token: { $e }

journal.cli.host.resolve.connection.key.solstone.journal.mcp.multiple.oauth.grants.matched.client.id.specify = { $command_solstone_journal_mcp }: beberapa izin akses { $literal_oauth } cocok dengan { $literal_client_id } { $client_id }; tentukan { $literal_created } { $timestamp_arg }

journal.cli.host.resolve.connection.key.solstone.journal.mcp.no.bearer.token.exists.for.label = { $command_solstone_journal_mcp }: tidak ada token Bearer untuk label { $label }

journal.cli.host.resolve.connection.key.solstone.journal.mcp.no.oauth.grant.found.matching.client.id = { $command_solstone_journal_mcp }: tidak ditemukan izin akses { $literal_oauth } yang cocok dengan { $literal_client_id } { $client_id }

journal.cli.host.schedule.help = usage: { $syntax }{ $line_break }{ $line_break }Tampilkan tugas terjadwal{ $line_break }{ $line_break }opsi:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }tampilkan pesan bantuan ini lalu keluar{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_2 }Aktifkan output mendetail{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_4 }Aktifkan log debug{ $line_break }

journal.cli.host.schedule.usage = usage: { $syntax }{ $line_break }

journal.cli.host.sense.help = usage: { $syntax }{ $line_break }{ $spaces_20 }{ $syntax_4 }{ $line_break }{ $spaces_20 }{ $syntax_5 }{ $line_break }{ $line_break }proses file yang masuk atau file dari hari tertentu{ $line_break }{ $line_break }opsi:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }tampilkan pesan bantuan ini lalu keluar{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_13 }Proses file dari tanggal tertentu (format { $argument }) alih-alih menunggu file baru{ $line_break }{ $spaces_2 }{ $option_12 }{ $spaces_2 }Maksimal tugas deskripsi layar bersamaan saat menggunakan { $flag } (default: 1).{ $line_break }{ $spaces_2 }{ $flag_14 } { $choices }{ $line_break }{ $spaces_24 }Hapus output layar atau audio yang file aslinya masih ada di sini, lalu proses ulang (memerlukan { $flag }){ $line_break }{ $spaces_2 }{ $option_17 }{ $spaces_5 }Filter ke segmen tertentu (format { $argument_19 }, memerlukan { $flag }){ $line_break }{ $spaces_2 }{ $option_20 }{ $spaces_7 }Filter ke aliran tertentu (memerlukan { $flag }){ $line_break }{ $spaces_2 }{ $option_22 }{ $spaces_13 }Tampilkan apa yang akan diproses (atau dihapus dengan { $flag_14 }) tanpa membuat perubahan{ $line_break }{ $spaces_2 }{ $option_23 }{ $spaces_9 }Aktifkan output mendetail{ $line_break }{ $spaces_2 }{ $option_25 }{ $spaces_11 }Aktifkan log debug{ $line_break }

journal.cli.host.sense.help.unfinished = { $spaces_2 }{ $option }{ $spaces_10 }dengan { $flag } { $kinds }, selesaikan yang belum memiliki teks atau deskripsi dan pertahankan sisanya

journal.cli.host.sense.sense.batch.failed = batch sense gagal: { $error }

journal.cli.host.sense.sense.parent.loss.admission.failed = admisi kehilangan induk sense gagal: { $error }

journal.cli.host.sense.service.sense.service.failed = layanan sense gagal: { $class }

journal.cli.host.sense.usage = usage: { $syntax }{ $line_break }{ $spaces_20 }{ $syntax_4 }{ $line_break }{ $spaces_20 }{ $syntax_5 }{ $line_break }

journal.cli.host.service.argument.port = kesalahan: argumen '{ $text }' tidak terduga; berikan port sebagai { $flag } { $port }

journal.cli.host.service.argument.range = kesalahan: argumen '{ $text }' tidak terduga; berikan port antara 1 dan 65535 sebagai { $flag } { $argument }

journal.cli.host.service.argument.unexpected = kesalahan: argumen '{ $text }' tidak terduga; berikan port sebagai { $flag } { $argument }

journal.cli.host.service.conflicting.absent.systemd.state = status { $systemd } untuk layanan yang tidak ada saling bertentangan

journal.cli.host.service.could.not.clear.the.service.s.ready.state = tidak dapat membersihkan status siap layanan: { $error }

journal.cli.host.service.could.not.find.the.solstone.installation.from = tidak dapat menemukan instalasi { $solstone } dari { $path }

journal.cli.host.service.could.not.resolve.journal = tidak dapat me-resolve jurnal

journal.cli.host.service.could.not.resolve.the.solstone.executable = tidak dapat me-resolve file executable { $solstone }: { $error }

journal.cli.host.service.could.not.verify.the.saved.installation = tidak dapat memverifikasi instalasi yang tersimpan: { $error }

journal.cli.host.service.could.not.verify.the.solstone.installation = tidak dapat memverifikasi instalasi { $solstone }: { $error }

journal.cli.host.service.could.not.verify.the.solstone.setup.storage = tidak dapat memverifikasi penyimpanan penyiapan { $solstone }: { $error }

journal.cli.host.service.couldn.t.confirm.that.the.service.uses.this.journal = tidak dapat memastikan bahwa layanan ini menggunakan jurnal ini. jalankan '{ $setup }' untuk memperbarui lokasi tersimpannya.

journal.cli.host.service.create.service.directory = pembuatan direktori layanan: { $source }

journal.cli.host.service.create.service.health.directory = pembuatan direktori kesehatan sistem layanan: { $source }

journal.cli.host.service.duplicate.systemd.property = properti { $systemd } duplikat: { $key }

journal.cli.host.service.entry.is.not.a.regular.file = entri bukan file biasa

journal.cli.host.service.error.details = kesalahan: { $detail }

journal.cli.host.service.executable.parent = file executable layanan tidak memiliki direktori induk

journal.cli.host.service.incomplete.systemd.property.set = set properti { $systemd } tidak lengkap

journal.cli.host.service.inspect.launchd.directory = pemeriksaan direktori { $launchd }: { $error }

journal.cli.host.service.inspect.service.directory = pemeriksaan direktori layanan: { $error }

journal.cli.host.service.inspect.service.health.directory = pemeriksaan direktori kesehatan sistem layanan: { $error }

journal.cli.host.service.inspect.service.journal.root = pemeriksaan direktori root jurnal layanan: { $error }

journal.cli.host.service.installation.changed.while.waiting.for.the.new.journal.folder = instalasi berubah saat menunggu folder jurnal baru

journal.cli.host.service.launchd.accepted.the.unload.request.but.the.service.is = { $launchd } menerima permintaan pelepasan, tetapi layanan masih ada

journal.cli.host.service.launchd.directory.is.not.a.real.directory = direktori { $launchd } bukan direktori asli

journal.cli.host.service.launchd.observation.was.not.utf = observasi { $launchd } bukan UTF-8

journal.cli.host.service.launchd.omitted.or.malformed.arguments = argumen { $launchd } tidak ada atau berformat salah

journal.cli.host.service.launchd.omitted.the.runtime.state = status runtime { $launchd } tidak ada

journal.cli.host.service.malformed.systemd.property = properti { $systemd } berformat salah

journal.cli.host.service.manager.disable.service = penonaktifan layanan gagal: { $result }

journal.cli.host.service.manager.disable.stale.service = penonaktifan layanan usang gagal: { $result }

journal.cli.host.service.manager.enable.service = pengaktifan layanan gagal: { $result }

journal.cli.host.service.manager.load.installed.service = pemuatan layanan terinstal gagal: { $result }

journal.cli.host.service.manager.load.service = pemuatan layanan gagal: { $result }

journal.cli.host.service.manager.load.service.after.changing.journal.folder = pemuatan layanan setelah mengubah folder jurnal gagal: { $result }

journal.cli.host.service.manager.reload.service.after.changing.journal.folder = pemuatan ulang layanan setelah mengubah folder jurnal gagal: { $result }

journal.cli.host.service.manager.reload.systemd = pemuatan ulang systemd gagal: { $result }

journal.cli.host.service.manager.reload.systemd.for.route.repair = pemuatan ulang systemd untuk perbaikan rute gagal: { $result }

journal.cli.host.service.manager.request.launchd.unload = permintaan pelepasan launchd gagal: { $result }

journal.cli.host.service.manager.restart.service = proses mulai ulang layanan gagal: { $result }

journal.cli.host.service.manager.restart.service.for.route.repair = proses mulai ulang layanan untuk perbaikan rute gagal: { $result }

journal.cli.host.service.manager.start.after.changing.journal.folder = proses mulai setelah mengubah folder jurnal gagal: { $result }

journal.cli.host.service.manager.start.service = proses mulai layanan gagal: { $result }

journal.cli.host.service.manager.stop.service = penghentian layanan gagal: { $result }

journal.cli.host.service.manager.stop.service.before.changing.journal.folder = penghentian layanan sebelum mengubah folder jurnal gagal: { $result }

journal.cli.host.service.manager.stop.service.before.restart = penghentian layanan sebelum mulai ulang gagal: { $result }

journal.cli.host.service.manager.stop.stale.service = penghentian layanan usang gagal: { $result }

journal.cli.host.service.manager.unload.stale.launchd.service = pelepasan layanan launchd usang gagal: { $result }

journal.cli.host.service.manager.unload.stale.service = pelepasan layanan usang gagal: { $result }

journal.cli.host.service.metadata = metadata: { $error }

journal.cli.host.service.open.your.journal = buka jurnal Anda: { $url }

journal.cli.host.service.open.your.journal.solstone.journal.open = buka jurnal Anda: { $open }

journal.cli.host.service.port.invalid = kesalahan: port '{ $value }' tidak valid

journal.cli.host.service.preserved.service.unit = unit layanan { $path } dipertahankan

journal.cli.host.service.read = pembacaan: { $error }

journal.cli.host.service.ready.timeout = layanan tidak siap dalam 120 detik

journal.cli.host.service.recheck.stale.launchd.unit = pemeriksaan ulang unit { $launchd } usang: { $error }

journal.cli.host.service.refused.agent.other = `{ $command }` tidak dijalankan: launch agent bukan yang dikelola jurnal Anda. jurnal Anda membiarkannya apa adanya.

journal.cli.host.service.refused.agent.program = `{ $command }` tidak dijalankan: program launch agent bukan peluncur jurnal. jurnal Anda membiarkannya apa adanya.

journal.cli.host.service.refused.file = `{ $command }` tidak dijalankan: { $path } bukan file layanan yang dibuat jurnal Anda. jurnal Anda membiarkannya apa adanya.

journal.cli.host.service.refused.restart.agent = jika hal itu disengaja, mulai ulang sendiri layanan dengan `{ $step }`.

journal.cli.host.service.refused.restart.unit = jika hal itu disengaja, mulai ulang sendiri layanan dengan `{ $step }`, lalu konfirmasi build yang berjalan dengan `{ $check }`.

journal.cli.host.service.refused.run = jika hal itu disengaja, jalankan sendiri `{ $step }`.

journal.cli.host.service.refused.unit.dropin = `{ $command }` tidak dijalankan: unit memuat drop-in yang tidak ditulis jurnal Anda. jurnal Anda membiarkannya apa adanya.

journal.cli.host.service.refused.unit.file = `{ $command }` tidak dijalankan: file unit bukan yang dikelola jurnal Anda. jurnal Anda membiarkannya apa adanya.

journal.cli.host.service.refused.unit.launcher = `{ $command }` tidak dijalankan: { $exec_start } milik unit bukan peluncur jurnal. jurnal Anda membiarkannya apa adanya.

journal.cli.host.service.refused.unit.name = `{ $command }` tidak dijalankan: ada unit lain yang memakai nama ini. jurnal Anda membiarkannya apa adanya.

journal.cli.host.service.refused.unit.state = `{ $command }` tidak dijalankan: unit berada dalam status yang tidak terduga. jurnal Anda membiarkannya apa adanya.

journal.cli.host.service.remove.service.unit = penghapusan unit layanan: { $error }

journal.cli.host.service.remove.stale.launchd.unit = penghapusan unit { $launchd } usang: { $error }

journal.cli.host.service.removed = { $path } dihapus

journal.cli.host.service.removed.stale.launchd.plist = plist { $launchd } usang { $path } dihapus

journal.cli.host.service.removed.stale.service.registration = pendaftaran layanan usang dihapus

journal.cli.host.service.route.repair.service.launcher.is.not.an.executable.regular = peluncur layanan perbaikan rute bukan file biasa yang dapat dieksekusi

journal.cli.host.service.route.repair.service.launcher.is.unavailable = peluncur layanan perbaikan rute tidak tersedia: { $error }

journal.cli.host.service.route.repair.service.unit.has.an.invalid.command.tail = unit layanan perbaikan rute memiliki akhir perintah tidak valid

journal.cli.host.service.route.repair.service.unit.has.an.invalid.execstart = unit layanan perbaikan rute memiliki { $exec_start } tidak valid

journal.cli.host.service.route.repair.service.unit.has.no.execstart = unit layanan perbaikan rute tidak memiliki { $exec_start }

journal.cli.host.service.route.repair.service.unit.is.not.utf = unit layanan perbaikan rute bukan UTF-8

journal.cli.host.service.run.solstone.journal.setup.or.solstone.journal.service.install = jalankan '{ $setup }' atau '{ $install }' untuk menginstalnya.

journal.cli.host.service.scan.launchd.directory = pemindaian direktori { $launchd }: { $error }

journal.cli.host.service.scan.launchd.entry = pemindaian entri { $launchd }: { $error }

journal.cli.host.service.service.became.active.during.the.journal.folder.change = layanan menjadi aktif saat perubahan folder jurnal

journal.cli.host.service.service.command.output.exceeded.kib = output perintah layanan melebihi 256 KiB

journal.cli.host.service.service.command.output.failed = output perintah layanan gagal: { $error }

journal.cli.host.service.service.command.spawn.failed = pembuatan proses perintah layanan gagal: { $error }

journal.cli.host.service.service.command.timed.out = batas waktu perintah layanan habis

journal.cli.host.service.service.command.wait.failed = penungguan perintah layanan gagal: { $error }

journal.cli.host.service.service.directory.contains.unsafe.component = direktori layanan memuat komponen tidak aman

journal.cli.host.service.service.directory.escaped.home = direktori layanan berada di luar direktori home

journal.cli.host.service.service.enabled = layanan diaktifkan

journal.cli.host.service.service.health.path.is.not.a.real.directory = jalur kesehatan sistem layanan bukan direktori asli

journal.cli.host.service.service.home = direktori home layanan: { $error }

journal.cli.host.service.service.install.could.not.resolve.journal = instalasi layanan: tidak dapat me-resolve jurnal

journal.cli.host.service.service.install.current.executable.has.no.directory = instalasi layanan: file executable saat ini tidak memiliki direktori

journal.cli.host.service.service.install.invalid.installation.identity.arguments = instalasi layanan: argumen identitas instalasi tidak valid: { $error }

journal.cli.host.service.service.install.requires.installation.identity.arguments = instalasi layanan memerlukan argumen identitas instalasi

journal.cli.host.service.service.installed = layanan: terinstal

journal.cli.host.service.service.journal.root.is.not.a.real.directory = direktori root jurnal layanan bukan direktori asli

journal.cli.host.service.service.launcher.is.not.an.executable.regular.file = peluncur layanan bukan file biasa yang dapat dieksekusi

journal.cli.host.service.service.launcher.is.unavailable = peluncur layanan tidak tersedia: { $error }

journal.cli.host.service.service.loaded.into.launchd = layanan dimuat ke { $launchd }

journal.cli.host.service.service.lock = penguncian layanan: { $error }

journal.cli.host.service.service.management.is.supported.only.on.linux.and.mac = pengelolaan layanan hanya didukung di linux dan mac

journal.cli.host.service.service.not.installed = layanan: tidak terinstal

journal.cli.host.service.service.not.installed.run.solstone.journal.service.install.first = layanan tidak terinstal. jalankan '{ $install }' terlebih dahulu.

journal.cli.host.service.service.path.is.not.utf = jalur layanan bukan UTF-8

journal.cli.host.service.service.registration.has.no.matching.managed.file = pendaftaran layanan tidak memiliki file terkelola yang cocok

journal.cli.host.service.service.registration.has.no.valid.port = pendaftaran layanan tidak memiliki port yang valid

journal.cli.host.service.service.restarted = layanan dimulai ulang

journal.cli.host.service.service.started = layanan dimulai

journal.cli.host.service.service.stderr.reader.panicked = pembaca stderr layanan mengalami kegagalan internal

journal.cli.host.service.service.stderr.unavailable = stderr layanan tidak tersedia

journal.cli.host.service.service.stdout.reader.panicked = pembaca stdout layanan mengalami kegagalan internal

journal.cli.host.service.service.stdout.unavailable = stdout layanan tidak tersedia

journal.cli.host.service.service.stopped = layanan berhenti

journal.cli.host.service.service.stopped.but.its.ready.state.could.not.be = layanan berhenti, tetapi status siapnya tidak dapat dibersihkan: { $error }

journal.cli.host.service.service.unit.changed.before.publication.nothing.was.written = unit layanan berubah sebelum publikasi; tidak ada yang ditulis

journal.cli.host.service.service.unit.changed.during.operation.preserved.replacement = unit layanan berubah saat operasi; pengganti dipertahankan

journal.cli.host.service.service.unit.has.no.parent = unit layanan tidak memiliki direktori induk

journal.cli.host.service.service.unit.has.no.trusted.home.ancestor = unit layanan tidak berada di bawah direktori home yang tepercaya

journal.cli.host.service.service.unit.publication.failed = publikasi unit layanan gagal: { $error }

journal.cli.host.service.service.unit.published.with.uncertain.durability = unit layanan dipublikasikan dengan ketahanan yang tidak pasti: { $other }

journal.cli.host.service.service.was.not.installed = layanan tidak terinstal

journal.cli.host.service.sign.in.invalid = kesalahan: { $flag } mengharapkan { $literal } atau { $literal_3 }

journal.cli.host.service.stale.launchd.plist.changed.during.cleanup.preserved = plist { $launchd } usang berubah saat pembersihan; { $path } dipertahankan

journal.cli.host.service.state.running = status: berjalan ({ $manager })

journal.cli.host.service.state.stopped = status: berhenti

journal.cli.host.service.subcommand.unknown = subperintah tidak dikenal: { $value }; tersedia: { $literal }

journal.cli.host.service.systemd.observation.was.not.utf = observasi { $systemd } bukan UTF-8

journal.cli.host.service.the.previous.service.did.not.stop.before.replacement = layanan sebelumnya tidak berhenti sebelum penggantian

journal.cli.host.service.the.solstone.executable.has.no.containing.directory = file executable { $solstone } tidak memiliki direktori induk

journal.cli.host.service.unchecked.file = `{ $command }` tidak dapat memeriksa file layanan di { $path }: { $cause }

journal.cli.host.service.unchecked.registration = `{ $command }` tidak dapat memeriksa pendaftaran layanan: { $cause }

journal.cli.host.service.unit.exceeds.mib = unit melebihi 1 MiB

journal.cli.host.service.unit.path.has.no.trusted.home.ancestor = jalur unit tidak berada di bawah direktori home yang tepercaya

journal.cli.host.service.unrecognized.systemd.active.substate.pair = pasangan active/substate { $systemd } tidak dikenali

journal.cli.host.service.unsafe.service.directory = direktori layanan tidak aman: { $path }

journal.cli.host.service.usage = Penggunaan: { $syntax }{ $line_break }     { $spaces_7 }{ $syntax_4 }{ $spaces_2 }(default: 5015; hanya { $term }){ $line_break }     { $spaces_7 }{ $syntax_7 }{ $spaces_2 }(mulai ulang; { $flag } tidak melakukan apa pun jika tidak terinstal){ $line_break }     { $spaces_7 }{ $syntax_9 }{ $spaces_29 }(mulai + status; layanan harus terinstal){ $line_break }     { $spaces_7 }{ $syntax_11 }{ $spaces_27 }(hentikan){ $line_break }

journal.cli.host.service.windows.only = perintah layanan ini hanya tersedia di Windows

journal.cli.host.service.wrote = { $path } telah ditulis

journal.cli.host.settings.bind = convey{ $line_break }{ $space_2 }alamat binding:{ $space_14 }{ $address }

journal.cli.host.settings.convey.error.argument.convey.command.invalid.choice.choose.from.status = { $command }: kesalahan: argumen { $literal }: pilihan tidak valid: '{ $value }' (pilih dari { $literal_3 })

journal.cli.host.settings.convey.help = usage: { $syntax }{ $line_break }{ $line_break }argumen posisional:{ $line_break }{ $spaces_2 }{ $choices }{ $line_break }{ $spaces_4 }{ $subcommand }{ $spaces_4 }Tampilkan status alamat binding convey dan { $term } dasbor{ $line_break }{ $line_break }opsi:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }tampilkan pesan bantuan ini lalu keluar{ $line_break }

journal.cli.host.settings.convey.usage = usage: { $syntax }{ $line_break }

journal.cli.host.settings.error.argument.section.invalid.choice.choose.from.convey = { $command }: kesalahan: argumen { $literal }: pilihan tidak valid: '{ $value }' (pilih dari { $literal_3 })

journal.cli.host.settings.error.unrecognized.arguments = { $command }: kesalahan: argumen tidak dikenali: { $value }

journal.cli.host.settings.help = usage: { $syntax }{ $line_break }{ $line_break }Kelola pengaturan lokal jurnal{ $line_break }{ $line_break }argumen posisional:{ $line_break }{ $spaces_2 }{ $choices }{ $line_break }{ $spaces_4 }{ $subcommand }{ $spaces_7 }Kelola pengaturan convey{ $line_break }{ $line_break }opsi:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }tampilkan pesan bantuan ini lalu keluar{ $line_break }{ $spaces_2 }{ $option_10 }{ $spaces_2 }Aktifkan output mendetail{ $line_break }{ $spaces_2 }{ $option_11 }{ $spaces_4 }Aktifkan log debug{ $line_break }

journal.cli.host.settings.open = buka dengan:{ $space_6 }{ $command }

journal.cli.host.settings.port.read = Kesalahan: { $path }: { $detail }

journal.cli.host.settings.status.help = usage: { $syntax }{ $line_break }{ $line_break }opsi:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }tampilkan pesan bantuan ini lalu keluar{ $line_break }{ $spaces_2 }{ $option_5 }{ $spaces_6 }Cetak status yang dapat dibaca mesin.{ $line_break }

journal.cli.host.settings.url = URL dasbor:{ $space_5 }{ $url }

journal.cli.host.settings.usage = usage: { $syntax }{ $line_break }

journal.cli.host.setup.error = { $literal }: kesalahan: { $detail }

journal.cli.host.setup.usage = usage: { $syntax }{ $line_break }{ $spaces_21 }{ $syntax_4 }{ $line_break }{ $spaces_21 }{ $syntax_5 }{ $line_break }{ $spaces_21 }{ $syntax_6 }{ $line_break }{ $spaces_21 }{ $syntax_7 }{ $line_break }{ $spaces_21 }{ $syntax_8 }{ $line_break }{ $spaces_21 }{ $syntax_9 } (hanya { $term }){ $line_break }

journal.cli.host.spl.help = usage: { $syntax }{ $line_break }{ $line_break }opsi:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }tampilkan pesan bantuan ini lalu keluar{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_2 }Aktifkan output mendetail{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_4 }Aktifkan log debug{ $line_break }

journal.cli.host.spl.service.spl.service.failed = layanan spl gagal: { $class }

journal.cli.host.spl.usage = usage: { $syntax }{ $line_break }

journal.cli.host.start.help = usage: { $syntax }{ $line_break }{ $spaces_21 }{ $syntax_4 }{ $line_break }{ $spaces_21 }{ $syntax_5 }{ $line_break }{ $spaces_21 }{ $syntax_6 }{ $line_break }{ $spaces_21 }{ $syntax_7 }{ $line_break }{ $line_break }Monitor kesehatan sistem jurnal{ $line_break }{ $line_break }argumen posisional:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_15 }Port { $term } (0 = pilih otomatis port yang tersedia){ $line_break }{ $line_break }opsi:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_9 }tampilkan pesan bantuan ini lalu keluar{ $line_break }{ $spaces_2 }{ $option_14 }{ $spaces_9 }Nonaktifkan pemrosesan harian pada tengah malam{ $line_break }{ $spaces_2 }{ $option_15 }{ $spaces_8 }Jangan mulai server { $term_17 } (jalankan secara manual untuk{ $line_break }{ $spaces_21 }debug){ $line_break }{ $spaces_2 }{ $option_18 }{ $spaces_11 }Jangan mulai relai jaringan pribadi{ $line_break }{ $spaces_2 }{ $option_20 }{ $spaces_8 }Jangan mulai aplikasi web { $term }{ $line_break }{ $spaces_2 }{ $option_21 }{ $spaces_6 }Jangan inisialisasi atau jalankan mesin penjadwal{ $line_break }{ $spaces_2 }{ $option_23 }{ $spaces_4 }Wajibkan proses induk langsung tetap aktif{ $line_break }{ $spaces_2 }{ $option_25 }{ $spaces_2 }Gunakan jalur ini sebagai direktori root jurnal alih-alih{ $line_break }{ $spaces_21 }resolusi jurnal biasa.{ $line_break }{ $spaces_2 }{ $flag } { $argument }{ $line_break }{ $spaces_21 }Port koneksi perangkat yang dipasangkan (default: 7657){ $line_break }{ $spaces_2 }{ $option_28 }{ $spaces_6 }Aktifkan output mendetail{ $line_break }{ $spaces_2 }{ $option_29 }{ $spaces_8 }Aktifkan log debug{ $line_break }

journal.cli.host.start.usage = usage: { $syntax }{ $line_break }{ $spaces_21 }{ $syntax_4 }{ $line_break }{ $spaces_21 }{ $syntax_5 }{ $line_break }{ $spaces_21 }{ $syntax_6 }{ $line_break }{ $spaces_21 }{ $syntax_7 }{ $line_break }

journal.cli.host.supervisor.admission.wait.active = upaya mulai { $brand } lain sedang menunggu setelah menemukan aktivitas jurnal terbaru.{ $break_line }upaya mulai ini tidak dilanjutkan selama penantian itu masih berlangsung.{ $break_line }tunggu sebentar, lalu coba lagi.

journal.cli.host.supervisor.admission.wait.terminal = sinyal berkala terbaru dari proses lain masih ada.{ $break_line }aplikasi solstone tidak dimulai selama sinyal berkala tersebut masih ada.{ $break_line }tunggu sebentar, lalu coba lagi.

journal.cli.host.supervisor.admission.wait.unverifiable = status awal tidak dapat diverifikasi.{ $break_line }tunggu sebentar, lalu coba lagi.

journal.cli.host.supervisor.already.running = jurnal Anda sudah berjalan.{ $break_line }{ $break_line }upaya mulai ini dilewati agar yang sedang berjalan tidak terganggu. tidak ada yang perlu dilakukan.{ $break_line }

journal.cli.host.supervisor.binding.home = direktori home: { $error }

journal.cli.host.supervisor.binding.installation.root = root instalasi: { $error }

journal.cli.host.supervisor.binding.journal.token = token jurnal: { $error }

journal.cli.host.supervisor.binding.owner.storage = penyimpanan pemilik: { $error }

journal.cli.host.supervisor.binding.root.token = token root: { $error }

journal.cli.host.supervisor.binding.saved.binding = ikatan tersimpan: { $error }

journal.cli.host.supervisor.binding.unreadable = ikatan instalasi tersimpan tidak dapat dimuat

journal.cli.host.supervisor.help = usage: { $syntax }{ $line_break }{ $spaces_26 }{ $syntax_4 }{ $line_break }{ $spaces_26 }{ $syntax_5 }{ $line_break }{ $spaces_26 }{ $syntax_6 }{ $line_break }{ $spaces_26 }{ $syntax_7 }{ $line_break }{ $line_break }Monitor kesehatan sistem jurnal{ $line_break }{ $line_break }argumen posisional:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_15 }Port { $term } (0 = pilih otomatis port yang tersedia){ $line_break }{ $line_break }opsi:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_9 }tampilkan pesan bantuan ini lalu keluar{ $line_break }{ $spaces_2 }{ $option_14 }{ $spaces_9 }Nonaktifkan pemrosesan harian pada tengah malam{ $line_break }{ $spaces_2 }{ $option_15 }{ $spaces_8 }Jangan mulai server { $term_17 } (jalankan secara manual untuk{ $line_break }{ $spaces_21 }debug){ $line_break }{ $spaces_2 }{ $option_19 }{ $spaces_11 }Jangan mulai relai jaringan pribadi{ $line_break }{ $spaces_2 }{ $option_21 }{ $spaces_8 }Jangan mulai aplikasi web { $term }{ $line_break }{ $spaces_2 }{ $option_22 }{ $spaces_6 }Jangan inisialisasi atau jalankan mesin penjadwal{ $line_break }{ $spaces_2 }{ $option_24 }{ $spaces_2 }Gunakan jalur ini sebagai direktori root jurnal alih-alih{ $line_break }{ $spaces_21 }resolusi jurnal biasa.{ $line_break }{ $spaces_2 }{ $flag } { $argument }{ $line_break }{ $spaces_21 }Port koneksi perangkat yang dipasangkan (default: 7657){ $line_break }{ $spaces_2 }{ $option_27 }{ $spaces_6 }Aktifkan output mendetail{ $line_break }{ $spaces_2 }{ $option_28 }{ $spaces_8 }Aktifkan log debug{ $line_break }

journal.cli.host.supervisor.journal.program.folder = Menginstal ulang atau mencopot akan menghapus folder program ini. Pilih lokasi jurnal di luar folder ini. Jika jurnal Anda sudah ada di sana, tutup aplikasi jurnal. Jika penyiapan selesai, jalankan `{ $stop }`, lalu `{ $uninstall }` dan tunggu sampai berhasil. Pindahkan seluruh folder jurnal ke luar folder program sebelum menginstal ulang atau mencopot, lalu pilih lokasi barunya dengan `{ $setup }`, dengan mengganti { $path } dengan lokasi barunya.

journal.cli.host.supervisor.journal.token.mismatch = instalasi ini tidak dapat diverifikasi.{ $line_break }jalankan `{ $setup }` untuk memeriksanya. jika penyiapan selesai dengan baik, coba lagi.{ $line_break }detail: ikatan instalasi tersimpan ditujukan untuk jurnal lain

journal.cli.host.supervisor.lifecycle.redirect = { $supervisor } adalah perintah peluncuran server (memerlukan port). Untuk siklus hidup, gunakan: { $service_verb }. Apakah yang Anda maksud: { $requested } ?

journal.cli.host.supervisor.recovery.closing = upaya mulai ini tidak dapat dilanjutkan.{ $line_break }{ $line_break }proses sebelumnya masih dimatikan. tunggu sebentar, lalu coba lagi.{ $line_break }{ $line_break }kenangan Anda tidak tersentuh.{ $line_break }

journal.cli.host.supervisor.recovery.coordinator.retirement.unverified = detail: proses helper tidak dapat dipastikan berhenti

journal.cli.host.supervisor.recovery.coordinator.stopped.before.ready = detail: proses helper berhenti sebelum siap

journal.cli.host.supervisor.recovery.identity.establishment = detail: proses helper tidak dapat diidentifikasi

journal.cli.host.supervisor.recovery.initial.admission.handshake = detail: proses helper tidak menjawab tepat waktu

journal.cli.host.supervisor.recovery.launch = detail: proses helper tidak dapat dimulai

journal.cli.host.supervisor.recovery.retry = upaya mulai ini tidak dapat dilanjutkan.{ $line_break }{ $line_break }tunggu sebentar, lalu coba lagi.{ $line_break }{ $line_break }kenangan Anda tidak tersentuh.{ $line_break }

journal.cli.host.supervisor.supervisor.runtime.unavailable = runtime supervisor tidak tersedia: { $error }

journal.cli.host.supervisor.supervisor.service.capture.unavailable = pencatatan output layanan supervisor tidak tersedia: { $error }

journal.cli.host.supervisor.usage = usage: { $syntax }{ $line_break }{ $spaces_26 }{ $syntax_4 }{ $line_break }{ $spaces_26 }{ $syntax_5 }{ $line_break }{ $spaces_26 }{ $syntax_6 }{ $line_break }{ $spaces_26 }{ $syntax_7 }{ $line_break }

journal.cli.host.supervisor.your.journal.can.t.start.because.another.account.on.this = jurnal Anda tidak dapat dimulai karena akun lain di komputer ini sedang menjalankan jurnalnya. satu jurnal berjalan di komputer pada satu waktu, jadi jurnal Anda dapat dimulai setelah akun tersebut menghentikan jurnalnya atau keluar dari sesi.

journal.cli.host.supervisor.your.journal.can.t.start.because.port.on.this.computer = jurnal Anda tidak dapat dimulai karena port { $port } di komputer ini sudah digunakan, biasanya oleh jurnal yang berjalan di bawah akun lain. hanya satu jurnal yang dapat berjalan di komputer ini pada satu waktu.

journal.cli.host.thinking.chatgpt.help = usage: { $syntax }{ $line_break }{ $line_break }Kelola proses masuk, token, dan katalog model { $term }.{ $line_break }{ $line_break }argumen posisional:{ $line_break }{ $spaces_2 }{ $choices }{ $line_break }{ $spaces_4 }{ $subcommand }{ $spaces_14 }Masuk ke { $term } melalui { $term_9 } browser{ $line_break }{ $spaces_4 }{ $subcommand_10 }{ $spaces_13 }Keluar dan cabut kredensial { $term } aktif{ $line_break }{ $spaces_4 }{ $subcommand_12 }{ $spaces_15 }Tampilkan status autentikasi { $term } saat ini{ $line_break }{ $spaces_4 }{ $subcommand_14 }{ $spaces_15 }Tampilkan daftar model { $term } yang tersedia{ $line_break }{ $line_break }opsi:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }tampilkan pesan bantuan ini lalu keluar{ $line_break }

journal.cli.host.thinking.chatgpt.models.help = usage: { $syntax }{ $line_break }{ $line_break }Tampilkan daftar model { $term } yang tersedia.{ $line_break }{ $line_break }opsi:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }tampilkan pesan bantuan ini lalu keluar{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_8 }Direktori root jurnal{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_16 }Keluarkan { $term_11 } yang dapat dibaca mesin{ $line_break }

journal.cli.host.thinking.chatgpt.models.usage = usage: { $syntax }{ $line_break }

journal.cli.host.thinking.chatgpt.sign.in.help = usage: { $syntax }{ $line_break }{ $line_break }Masuk ke { $term } melalui { $term_4 } browser.{ $line_break }{ $line_break }opsi:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }tampilkan pesan bantuan ini lalu keluar{ $line_break }{ $spaces_2 }{ $option_8 }{ $spaces_8 }Direktori root jurnal{ $line_break }{ $spaces_2 }{ $option_10 }{ $spaces_10 }Jangan buka browser default secara otomatis{ $line_break }

journal.cli.host.thinking.chatgpt.sign.in.usage = usage: { $syntax }{ $line_break }

journal.cli.host.thinking.chatgpt.sign.out.help = usage: { $syntax }{ $line_break }{ $line_break }Keluar dan cabut kredensial { $term } aktif.{ $line_break }{ $line_break }opsi:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }tampilkan pesan bantuan ini lalu keluar{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_8 }Direktori root jurnal{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_14 }Hapus file kredensial dan pendaftaran tersimpan{ $line_break }

journal.cli.host.thinking.chatgpt.sign.out.usage = usage: { $syntax }{ $line_break }

journal.cli.host.thinking.chatgpt.status.help = usage: { $syntax }{ $line_break }{ $line_break }Tampilkan status autentikasi { $term } saat ini.{ $line_break }{ $line_break }opsi:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }tampilkan pesan bantuan ini lalu keluar{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_8 }Direktori root jurnal{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_16 }Keluarkan { $term_11 } yang dapat dibaca mesin{ $line_break }

journal.cli.host.thinking.chatgpt.status.usage = usage: { $syntax }{ $line_break }

journal.cli.host.thinking.chatgpt.usage = usage: { $syntax }{ $line_break }

journal.cli.host.thinking.credential.chatgpt.auth.server.temporarily.unavailable = server autentikasi { $literal_1 } tidak tersedia sementara (429 atau 5xx)

journal.cli.host.thinking.credential.chatgpt.credential.store.busy = penyimpanan kredensial { $literal_1 } sedang sibuk

journal.cli.host.thinking.credential.chatgpt.request.was.by.auth = permintaan { $literal_1 } ditolak oleh server autentikasi

journal.cli.host.thinking.credential.chatgpt.request.was.code = permintaan { $literal_1 } ditolak: { $code }

journal.cli.host.thinking.credential.chatgpt.server.returned.malformed.payload = server { $literal_1 } mengembalikan muatan berformat salah ({ $field } tidak ada atau tidak valid)

journal.cli.host.thinking.credential.chatgpt.server.returned.malformed.payload.server.returned.malformed.payload = server { $literal_1 } mengembalikan muatan berformat salah

journal.cli.host.thinking.credential.chatgpt.store.unavailable = jurnal Anda tidak dapat membuka akses masuk { $literal_1 } saat ini. coba lagi sebentar lagi. jika terus terjadi, periksa apakah penyimpanan kunci di komputer ini, seperti keyring di linux, sedang berjalan dan tidak terkunci.

journal.cli.host.thinking.credential.chatgpt.token.grant.was.received = izin token { $literal_1 } diterima dari server tetapi tidak dapat disimpan ke disk

journal.cli.host.thinking.credential.i.o.during.credential.operation = kesalahan I/O saat operasi kredensial: { $msg }

journal.cli.host.thinking.credential.network.communicating.with.chatgpt.auth = kesalahan jaringan saat berkomunikasi dengan server autentikasi { $literal_1 }

journal.cli.host.thinking.credential.path.credential.storage.unreadable.or = { $path }: penyimpanan kredensial tidak dapat dibaca atau rusak; jalankan '{ $literal_1 }'

journal.cli.host.thinking.credential.this.chatgpt.account.isn.t = akun { $literal_1 } ini tidak memenuhi syarat

journal.cli.host.thinking.help = usage: { $syntax }{ $line_break }{ $line_break }Pilih opsi pemikiran jurnal atau kelola autentikasi { $term }.{ $line_break }{ $line_break }argumen posisional:{ $line_break }{ $spaces_2 }{ $choices }{ $line_break }{ $spaces_4 }{ $subcommand }{ $spaces_13 }Atur opsi pemikiran ({ $literal }, { $literal_10 }, atau { $literal_11 }){ $line_break }{ $spaces_4 }{ $subcommand_12 }{ $spaces_14 }Kelola proses masuk dan token { $term }{ $line_break }{ $line_break }opsi:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }tampilkan pesan bantuan ini lalu keluar{ $line_break }

journal.cli.host.thinking.run.chatgpt.saved.unlogged = perubahan Anda disimpan, tetapi jurnal Anda tidak dapat memastikan entri log untuk perubahan itu.

journal.cli.host.thinking.run.chatgpt.sign.in.account.mismatch.run.thinking.chatgpt = akun tidak cocok: jalankan '{ $literal_1 }'

journal.cli.host.thinking.run.chatgpt.sign.in.chatgpt.sign.in.failed.outcome = proses masuk { $literal_1 } gagal: { $outcome }

journal.cli.host.thinking.run.chatgpt.sign.in.chatgpt.sign.in.required.run = proses masuk { $literal_2 } diperlukan: jalankan '{ $literal_1 }'

journal.cli.host.thinking.run.chatgpt.sign.in.signed.in.chatgpt.successfully = berhasil masuk ke { $literal_1 }.

journal.cli.host.thinking.run.chatgpt.sign.out.signed.out.chatgpt = telah keluar dari { $literal_1 }.

journal.cli.host.thinking.run.chatgpt.sign.out.signed.out.chatgpt.complete.sign = telah keluar dari { $literal_1 }.{ $line_break }Untuk menyelesaikan proses keluar, putuskan koneksi solstone di pengaturan akun { $literal_1 } Anda.

journal.cli.host.thinking.run.chatgpt.status.plan.usage.declined = penggunaan paket: ditolak

journal.cli.host.thinking.run.chatgpt.status.status.not.signed.in = status: belum masuk

journal.cli.host.thinking.run.chatgpt.status.status.signed.in = status: sudah masuk

journal.cli.host.thinking.set.lane.help = usage: { $syntax }{ $line_break }{ $line_break }Atur opsi pemikiran yang digunakan oleh { $literal }.{ $line_break }{ $line_break }argumen posisional:{ $line_break }{ $spaces_2 }{ $choices }{ $line_break }{ $spaces_24 }Opsi pemikiran yang diaktifkan.{ $line_break }{ $line_break }opsi:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }tampilkan pesan bantuan ini lalu keluar{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_3 }Penyedia { $argument }: { $literal_12 }, { $literal_13 }, { $literal_14 }, { $literal_15 }, atau { $literal_16 }{ $line_break }{ $spaces_2 }{ $option_17 }{ $spaces_9 }Nama model { $argument } cloud{ $line_break }{ $spaces_2 }{ $option_19 }{ $spaces_8 }Direktori root jurnal{ $line_break }

journal.cli.host.thinking.set.lane.usage = usage: { $syntax }{ $line_break }

journal.cli.host.thinking.usage = usage: { $syntax }{ $line_break }

journal.cli.host.top.failure = { $command_solstone_journal } top: { $error }

journal.cli.host.top.help = usage: { $syntax }{ $line_break }{ $line_break }Tampilkan aktivitas layanan, observasi, tugas, dan otak secara interaktif.{ $line_break }{ $line_break }opsi:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }tampilkan pesan bantuan ini lalu keluar{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_2 }aktifkan output mendetail{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_4 }aktifkan output debug{ $line_break }

journal.cli.host.top.usage = usage: { $syntax }{ $line_break }

journal.cli.host.up.help = usage: { $syntax }{ $line_break }{ $line_break }Mulai layanan jurnal yang terinstal jika belum berjalan, lalu tunggu sampai siap.{ $line_break }{ $line_break }opsi:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }tampilkan pesan bantuan ini lalu keluar{ $line_break }

journal.cli.host.usage.commands = Penggunaan:{ $line_break }{ $commands }

journal.cli.host.warm.development = GAP adalah direktori sejajar tata letak pengembangan yang tidak dibangun dan oleh karena itu tidak dijalankan; item ini dilaporkan dengan namanya tetapi tidak menggagalkan warm.

journal.cli.host.warm.inventory = Warm memeriksa { $count } biner native yang dinyatakan oleh file pengemasan maturin { $bindings } di host.

journal.cli.host.warm.linux.dynamic = Di Linux, { $solstone_core_speakers_analyze } dan { $solstone_core_vad_analyze } memuat { $onnx } bawaan secara dinamis, dan { $solstone_core_vulkan_probe } memuat pemuat { $vulkan } host secara dinamis. Warm membuktikan resolusi pemuatnya sekaligus proses mulainya. { $solstone_core_describe } tidak dinyatakan statis maupun dinamis di sini; validasi wheel hanya melarang { $ffmpeg } yang ditautkan secara dinamis.

journal.cli.host.warm.linux.static = Di Linux, { $solstone_core }, { $solstone_core_journal }, { $solstone_retention }, { $solstone_core_sol }, dan { $solstone_core_depict } ditautkan secara statis dengan musl. Warm membuktikan bahwa semuanya dimulai dan mencapai kodenya sendiri; tidak ada resolusi pemuat dinamis yang perlu dibuktikan.

journal.cli.host.warm.mac = Di macOS setiap Mach-O menautkan { $library }. Properti ini tidak kosong tetapi berbeda dari Linux: warm memperlihatkan kegagalan penandatanganan, karantina, dan { $dyld } di sana.

journal.cli.host.warm.platforms = Baris warm yang dibatasi platform: { $rows }. Semuanya melaporkan TIDAK BERLAKU jika cakupan berlakunya tidak meliputi host ini dan tidak menggagalkan warm.

journal.cli.host.warm.repair.development = { $space_2 }perbaikan: Bangun crate ini di lingkungan pengembangan yang dikonfigurasi.

journal.cli.host.warm.repair.execution = { $space_2 }perbaikan: Perbaiki kegagalan eksekusi host yang dilaporkan, lalu instal ulang alat host yang memilikinya jika perlu.

journal.cli.host.warm.repair.missing = { $space_2 }perbaikan: Instal ulang atau tingkatkan versi alat host yang memilikinya dengan jenis penginstal yang membuat lingkungan ini.

journal.cli.host.warm.repair.platform = { $space_2 }perbaikan: Tidak perlu perbaikan di platform ini.

journal.cli.host.warm.row.development = GAP { $binary }: { $path } tidak ada di samping file executable pengembangan

journal.cli.host.warm.row.executable = TIDAK DAPAT DIMUAT { $binary }: tidak dapat me-resolve file executable saat ini: { $error }

journal.cli.host.warm.row.exit = DIJALANKAN { $binary }: mengembalikan kode keluar { $code }

journal.cli.host.warm.row.library = TIDAK DAPAT DIMUAT { $binary }: pustaka bersama { $library } tidak dapat dimuat

journal.cli.host.warm.row.missing = HILANG { $binary }: { $path } tidak ada di samping file executable yang berjalan

journal.cli.host.warm.row.no.code = TIDAK DAPAT DIMUAT { $binary }: dihentikan tanpa kode keluar

journal.cli.host.warm.row.platform = TIDAK BERLAKU { $binary }: biner khusus Linux tidak berlaku di platform ini

journal.cli.host.warm.row.signal = TIDAK DAPAT DIMUAT { $binary }: dihentikan oleh sinyal { $signal }

journal.cli.host.warm.row.spawn = TIDAK DAPAT DIMUAT { $binary }: gagal membuat proses { $path }: { $error }

journal.cli.host.warm.summary = { $quantity ->
    *[other] Ringkasan: { $ran } dijalankan, { $missing } hilang, { $cannot_load } tidak dapat dimuat, { $gaps } gap, { $not_applicable } tidak berlaku.
}

journal.cli.host.warm.unresolved = { $space_2 }pustaka tidak ter-resolve: { $library }

journal.cli.host.windows.service.adopted.installation.has.no.journal.path = instalasi yang diadopsi tidak memiliki jalur jurnal

journal.cli.host.windows.service.background.service.is.not.installed = layanan latar belakang tidak terinstal

journal.cli.host.windows.service.background.service.stopped = layanan latar belakang berhenti

journal.cli.host.windows.service.background.support.for.your.journal.couldn.t.be.changed.run = dukungan latar belakang untuk jurnal Anda tidak dapat diubah.{ $break_line }jalankan `{ $command_solstone_journal_service_status }` untuk memeriksanya.{ $break_line }detail: { $reason }

journal.cli.host.windows.service.background.support.for.your.journal.couldn.t.be.checked.try = dukungan latar belakang untuk jurnal Anda tidak dapat diperiksa.{ $break_line }coba lagi sebentar lagi. jika terus gagal, sertakan detail di bawah ini dalam permintaan dukungan.{ $break_line }detail: { $reason }

journal.cli.host.windows.service.before.uninstall.deadline.is.out.of.range = tenggat sebelum pencopotan di luar rentang

journal.cli.host.windows.service.cannot.identify.one.running.service.task = tidak dapat mengidentifikasi satu tugas layanan yang berjalan

journal.cli.host.windows.service.cannot.resolve.task.artifact.directory = tidak dapat me-resolve direktori artefak tugas

journal.cli.host.windows.service.clean.uninstall.requires.an.adopted.installation.identity = pencopotan bersih memerlukan identitas instalasi yang diadopsi

journal.cli.host.windows.service.could.not.clear.prior.update.intent = tidak dapat membersihkan permintaan pembaruan sebelumnya: { $error }

journal.cli.host.windows.service.could.not.clear.windows.sign.in.resume = tidak dapat membersihkan kelanjutan saat masuk { $literal_windows }: { $error }

journal.cli.host.windows.service.could.not.consume.update.intent = tidak dapat memproses permintaan pembaruan: { $error }

journal.cli.host.windows.service.could.not.inspect.current.executable = tidak dapat memeriksa file executable saat ini: { $error }

journal.cli.host.windows.service.could.not.load.installation.binding = tidak dapat memuat ikatan instalasi: { $error }

journal.cli.host.windows.service.could.not.locate.owner.base = tidak dapat menemukan direktori home Anda: { $error }

journal.cli.host.windows.service.could.not.prepare.windows.sign.in.resume = tidak dapat menyiapkan kelanjutan saat masuk { $literal_windows }: { $error }

journal.cli.host.windows.service.could.not.read.update.intent.record = tidak dapat membaca catatan permintaan pembaruan: { $error }

journal.cli.host.windows.service.could.not.resolve.identity.root.from.executable.directory = tidak dapat me-resolve root identitas dari direktori executable

journal.cli.host.windows.service.could.not.resolve.root.token = tidak dapat me-resolve token root: { $error }

journal.cli.host.windows.service.could.not.resolve.uninstall.root = tidak dapat me-resolve root pencopotan

journal.cli.host.windows.service.could.not.retrieve.user.sid = tidak dapat mengambil { $literal_sid } pengguna: { $error }

journal.cli.host.windows.service.could.not.write.update.intent.record = tidak dapat menulis catatan permintaan pembaruan: { $error }

journal.cli.host.windows.service.direct.worker.stop.request.direct.worker.observation = permintaan penghentian proses pekerja langsung: { $termination }; observasi proses pekerja langsung: { $observed }

journal.cli.host.windows.service.error.invalid.port = kesalahan: port '{ $port }' tidak valid

journal.cli.host.windows.service.installation.identity.census.is.unreadable = inventaris identitas instalasi tidak dapat dibaca

journal.cli.host.windows.service.installation.provider.location.is.unavailable = lokasi penyedia instalasi tidak tersedia

journal.cli.host.windows.service.installed.command.contains.invalid.text = perintah terinstal memuat teks tidak valid

journal.cli.host.windows.service.installed.task.action.did.not.match.its.readback = tindakan tugas terinstal tidak cocok dengan pembacaan baliknya

journal.cli.host.windows.service.is.registered.expected = { $registered } terdaftar, diharapkan { $expected }

journal.cli.host.windows.service.it.belongs.to.a.different.installation.of.the.journal = layanan ini milik instalasi jurnal yang berbeda

journal.cli.host.windows.service.it.is.registered.to.another.account = layanan ini terdaftar pada akun lain

journal.cli.host.windows.service.it.runs.the.journal.at.expected = layanan ini menjalankan jurnal di { $registered }, diharapkan { $journal }

journal.cli.host.windows.service.journal = jurnal: { $error }

journal.cli.host.windows.service.journal.path.contains.invalid.text = jalur jurnal memuat teks tidak valid

journal.cli.host.windows.service.native.process.birth.changed = waktu mulai proses native berubah

journal.cli.host.windows.service.native.process.birth.is.missing = waktu mulai proses native tidak ada

journal.cli.host.windows.service.native.process.pid.is.invalid = PID proses native tidak valid

journal.cli.host.windows.service.native.windows.directory.is.unavailable = direktori { $literal_windows } native tidak tersedia

journal.cli.host.windows.service.no.reason = windows tidak memberikan alasan.

journal.cli.host.windows.service.scheduler.returned.no.task.run.instance = penjadwal tidak mengembalikan instans proses tugas

journal.cli.host.windows.service.scheduler.rpc.may.have.changed.state.re.inspection.required = { $reason }; { $observation }; RPC penjadwal mungkin telah mengubah status; pemeriksaan ulang diperlukan

journal.cli.host.windows.service.selected.journal.differs.from.the.saved.installation.binding = jurnal yang dipilih berbeda dari ikatan instalasi tersimpan

journal.cli.host.windows.service.service.exited.abnormally.cleanup.remains.unverified = layanan berhenti tidak normal; pembersihan belum terverifikasi

journal.cli.host.windows.service.service.forwarder.admission.is.invalid = admisi penerus layanan tidak valid

journal.cli.host.windows.service.service.installation.guard.differs.from.the.saved.binding = pengaman instalasi layanan berbeda dari ikatan tersimpan

journal.cli.host.windows.service.service.readiness.has.no.exact.native.identity = kesiapan layanan tidak memiliki identitas native yang persis

journal.cli.host.windows.service.service.readiness.has.no.installed.forwarder.admission = kesiapan layanan tidak memiliki admisi penerus terinstal

journal.cli.host.windows.service.service.readiness.identity.changed = identitas kesiapan layanan berubah

journal.cli.host.windows.service.service.run.exited.during.admission = proses layanan keluar saat admisi

journal.cli.host.windows.service.service.scheduler.instance.does.not.match.its.admitted.forwarder = instans penjadwal layanan tidak cocok dengan penerus yang lolos admisi

journal.cli.host.windows.service.service.stop.deadline.elapsed.cleanup.remains.unverified = tenggat penghentian layanan lewat; pembersihan belum terverifikasi

journal.cli.host.windows.service.service.task.changed.during.run.admission = tugas layanan berubah saat admisi proses

journal.cli.host.windows.service.service.task.changed.during.start = tugas layanan berubah saat mulai

journal.cli.host.windows.service.service.task.changed.during.stop = tugas layanan berubah saat berhenti

journal.cli.host.windows.service.service.task.changed.while.recording.its.state = tugas layanan berubah saat mencatat statusnya

journal.cli.host.windows.service.service.task.deletion.was.not.observed = penghapusan tugas layanan tidak terdeteksi

journal.cli.host.windows.service.service.task.differs.from.the.current.installation.binding = tugas layanan berbeda dari ikatan instalasi saat ini

journal.cli.host.windows.service.service.task.instance.changed.during.stop = instans tugas layanan berubah saat berhenti

journal.cli.host.windows.service.service.task.instance.changed.while.retaining.native.handles = instans tugas layanan berubah saat mempertahankan handle native

journal.cli.host.windows.service.service.task.is.absent.and.its.forwarder.cleanup.cannot.be = tugas layanan tidak ada dan pembersihan penerusnya tidak dapat diverifikasi

journal.cli.host.windows.service.service.task.is.not.installed = tugas layanan tidak terinstal

journal.cli.host.windows.service.stop.before.switching = hentikan jurnal Anda sebelum beralih ke folder lain

journal.cli.host.windows.service.stopped.background.support.for.your.journal.starts.again.when.you = Berhenti: dukungan latar belakang untuk jurnal Anda dimulai lagi saat Anda masuk berikutnya.

journal.cli.host.windows.service.stopped.background.support.for.your.journal.stays.off.until.you = Berhenti: dukungan latar belakang untuk jurnal Anda tetap nonaktif sampai Anda memulainya atau membuka aplikasi jurnal.

journal.cli.host.windows.service.supervisor.readiness.not.ready = Kesiapan supervisor: belum siap

journal.cli.host.windows.service.supervisor.readiness.ready = Kesiapan supervisor: siap

journal.cli.host.windows.service.switch.changed = pengaturan folder jurnal Anda berubah saat peralihan. periksa folder mana yang ingin Anda gunakan sebelum mencoba lagi.

journal.cli.host.windows.service.switch.check.folder = tidak dapat memastikan peralihan dari { $previous } ke { $target }. periksa folder mana yang ingin Anda gunakan, lalu coba pilih lagi. jika tidak dapat, hubungi dukungan.

journal.cli.host.windows.service.switch.config.unreadable = tidak dapat membaca pengaturan jurnal tersimpan: { $error }

journal.cli.host.windows.service.switch.folder.missing = folder jurnal tersebut tidak ada

journal.cli.host.windows.service.switch.folder.unwritable = windows tidak mengizinkan Anda menyimpan file di { $path }, jadi jurnal tidak dapat berjalan di sana. Anda masih menggunakan jurnal di { $current }. dapatkan izin untuk menyimpan file di folder tersebut, lalu coba lagi.

journal.cli.host.windows.service.switch.restart = jurnal di { $target } belum berhenti. mulai ulang komputer Anda sebelum beralih folder.

journal.cli.host.windows.service.switch.returned.not.started = jurnal di { $target } gagal dimulai, sehingga Anda kembali ke jurnal di { $previous }, tetapi jurnal tersebut juga gagal dimulai. tunggu sebentar, lalu mulai jurnal Anda.

journal.cli.host.windows.service.switch.returned.running = jurnal di { $target } gagal dimulai, sehingga Anda kembali ke jurnal di { $previous }, dan jurnal tersebut berjalan.

journal.cli.host.windows.service.switch.returned.stopped = jurnal di { $target } gagal dimulai, sehingga Anda kembali ke jurnal di { $previous }. jurnal tersebut masih berhenti, seperti sebelum Anda beralih.

journal.cli.host.windows.service.switch.rollback.failed = tidak dapat memastikan folder mana yang digunakan jurnal Anda ({ $error })

journal.cli.host.windows.service.switch.stayed = jurnal Anda masih diatur ke { $target }. jika ingin kembali ke { $previous }, tunggu beberapa menit, lalu coba beralih kembali.

journal.cli.host.windows.service.systemroot.is.unavailable = SystemRoot tidak tersedia

journal.cli.host.windows.service.task = Tugas: { $task }

journal.cli.host.windows.service.task.control.deadline.elapsed.before.spawn = tenggat kontrol tugas habis sebelum proses dibuat

journal.cli.host.windows.service.task.control.exchange.failed = pertukaran kontrol tugas gagal: { $error }

journal.cli.host.windows.service.task.control.exchange.failed.worker.channel.closed = pertukaran kontrol tugas gagal: kanal proses pekerja tertutup

journal.cli.host.windows.service.task.control.exchange.timed.out = batas waktu pertukaran kontrol tugas habis

journal.cli.host.windows.service.task.control.input.exceeds.its.byte.limit = input kontrol tugas melebihi batas byte

journal.cli.host.windows.service.task.control.output.exceeds.its.byte.limit = output kontrol tugas melebihi batas byte

journal.cli.host.windows.service.task.control.spawn.failed = pembuatan proses kontrol tugas gagal: { $error }

journal.cli.host.windows.service.task.control.stdio.missing = stdio kontrol tugas tidak ada

journal.cli.host.windows.service.task.control.worker.exited = proses pekerja kontrol tugas keluar

journal.cli.host.windows.service.task.operation.returned.inconsistent.evidence = operasi tugas mengembalikan bukti tidak konsisten

journal.cli.host.windows.service.task.operation.returned.invalid.json = operasi tugas mengembalikan { $literal_json } tidak valid

journal.cli.host.windows.service.task.profile.unconfirmed = tidak dapat memastikan profil tugas layanan tersimpan

journal.cli.host.windows.service.task.request.is.not.a.json.object = permintaan tugas bukan objek { $literal_json }

journal.cli.host.windows.service.task.xml.readback.missing = pembacaan balik XML tugas tidak ada

journal.cli.host.windows.service.the.installed.solstone.exe.facade.is.unavailable = solstone.exe yang terinstal tidak ada

journal.cli.host.windows.service.the.registered.task.has.no.readable.definition = tugas terdaftar tidak memiliki definisi yang dapat dibaca

journal.cli.host.windows.service.update.intent.record.is.invalid = catatan permintaan pembaruan tidak valid

journal.cli.host.windows.service.windows.run.key.was.not.opened = kunci Run { $literal_windows } tidak dibuka

journal.cli.host.windows.service.windows.service.action.contains.non.unicode.text = tindakan layanan windows memuat teks non-Unicode

journal.cli.host.windows.service.windows.service.action.differs.from.the.complete.saved.binding = tindakan layanan windows berbeda dari ikatan tersimpan lengkap

journal.cli.host.windows.service.windows.service.binding.unavailable = ikatan layanan windows tidak tersedia

journal.cli.host.windows.service.windows.sign.in.resume.command.exceeds.the.run.key.limit = perintah kelanjutan saat masuk { $literal_windows } melebihi batas kunci Run atau memiliki jalur tidak valid

journal.cli.host.windows.service.windows.sign.in.resume.failed.windows.error = kelanjutan saat masuk { $literal_windows } { $action } gagal (kesalahan { $literal_windows } { $code })

journal.cli.host.windows.service.windows.sign.in.resume.registry.readback.differed = pembacaan balik registri kelanjutan saat masuk { $literal_windows } berbeda

journal.cli.host.windows.service.your.journal.didn.t.report.ready.so.the.start.can = jurnal Anda tidak melaporkan siap, sehingga proses mulai tidak dapat dipastikan. jalankan `{ $command_solstone_journal_service } logs` untuk melihat alasannya

journal.cli.host.windows.service.your.journal.is.ready = jurnal Anda siap

journal.cli.share.activities = tidak dapat membaca aktivitas { $facet } untuk { $day }: { $detail }

journal.cli.share.activity.missing = tidak ada aktivitas '{ $activity }' di { $facet } pada { $day }

journal.cli.share.activity.unmatched = aktivitas '{ $activity }' tidak cocok dengan { $person }

journal.cli.share.facets = tidak dapat menampilkan daftar faset: { $detail }

journal.cli.share.failure = { $command }: { $detail }

journal.cli.share.help.match = usage: { $syntax }{ $line_break }{ $line_break }opsi:{ $line_break }{ $indent_2 }{ $person_option }{ $gap_3 }ID entitas, atau nama atau alias unik seseorang{ $line_break }{ $indent_2 }{ $day_option }{ $gap_4 }tanggal yang dibaca{ $line_break }{ $indent_2 }{ $facet_option }{ $gap_5 }hanya faset ini (default: semua faset)

journal.cli.share.help.package = usage: { $syntax }{ $line_break }{ $line_break }opsi:{ $line_break }{ $indent_2 }{ $person_option }{ $gap_3 }ID entitas, atau nama atau alias unik seseorang{ $line_break }{ $indent_2 }{ $day_option }{ $gap_4 }tanggal aktivitas{ $line_break }{ $indent_2 }{ $facet_option }{ $gap_5 }faset aktivitas{ $line_break }{ $indent_2 }{ $activity_option }{ $gap_5 }ID aktivitas

journal.cli.share.help.root = usage: { $syntax }{ $line_break }{ $line_break }Temukan aktivitas bersama orang tertaut dan lihat pratinjau apa yang akan dibagikan.{ $line_break }Kedua subperintah hanya membaca jurnal.{ $line_break }{ $line_break }perintah:{ $line_break }{ $match_command }Tampilkan aktivitas hari itu yang cocok dengan seseorang, satu baris { $json } per aktivitas{ $line_break }{ $package_command }Cetak paket ringkasan terbatas untuk satu aktivitas yang cocok

journal.cli.share.parse.argument = { $command }: kesalahan: argumen '{ $argument }' tidak dikenali

journal.cli.share.parse.duplicate = { $command }: kesalahan: { $flag } diberikan lebih dari sekali

journal.cli.share.parse.encoding = { $command }: kesalahan: argumen harus berupa { $encoding } yang valid

journal.cli.share.parse.missing = { $command }: kesalahan: subperintah wajib diisi

journal.cli.share.parse.required = { $command }: kesalahan: { $option } wajib diisi

journal.cli.share.parse.unknown = { $command }: kesalahan: subperintah '{ $argument }' tidak dikenal

journal.cli.share.parse.value = { $command }: kesalahan: { $flag } memerlukan nilai

journal.cli.share.provider.activity.unavailable = ringkasan aktivitas tidak tersedia: { $detail }

journal.cli.share.provider.child.cleanup = { $primary } (pembersihan: { $cleanup })

journal.cli.share.provider.child.exit = keluar { $code }

journal.cli.share.provider.child.exit.signal = keluar { $code } sinyal { $signal }

journal.cli.share.provider.child.invalid = respons proses anak tidak valid ({ $status }): { $detail }; { $stdin_closed_early_field }{ $early }; { $stdout_field }{ $out }; { $stderr_field }{ $err }

journal.cli.share.provider.child.process = I/O proses gagal: { $primary }; { $status_field }{ $status }; { $stdin_closed_early_field }{ $early }; { $stdout_field }{ $out }; { $stderr_field }{ $err }

journal.cli.share.provider.child.process.cleanup = I/O proses gagal: { $primary }; { $status_field }{ $status }; { $stdin_closed_early_field }{ $early }; { $stdout_field }{ $out }; { $stderr_field }{ $err }; { $cleanup_field }{ $cleanup }

journal.cli.share.provider.child.protocol = protokol { $reason } ({ $status }): { $detail }; { $stdin_closed_early_field }{ $early }; { $stdout_field }{ $out }; { $stderr_field }{ $err }

journal.cli.share.provider.child.signal = sinyal { $signal }

journal.cli.share.provider.child.status.unknown = status tidak diketahui

journal.cli.share.provider.child.truncated = { $bytes } [terpotong]

journal.cli.share.provider.child.unavailable = tidak tersedia

journal.cli.share.provider.child.unexpected = proses anak tidak terduga ({ $status }); { $stdin_closed_early_field }{ $early }; { $stdout_field }{ $out }; { $stderr_field }{ $err }

journal.cli.share.provider.entities.read = tidak dapat membaca entitas: { $detail }

journal.cli.share.provider.entity.invalid = gagal memuat entitas jurnal { $entity }: { $detail }

journal.cli.share.provider.matching = mencocokkan { $facet }/{ $day }/{ $activity } untuk { $entity }

journal.cli.share.provider.model.unconfigured = Belum ada model yang dipilih. Pilih satu di Pemikiran.

journal.cli.share.provider.person.absent = tidak ada orang di jurnal ini bernama '{ $query }'

journal.cli.share.provider.person.ambiguous = '{ $query }' merujuk ke lebih dari satu orang ({ $people }); gunakan ID entitas

journal.cli.share.provider.presence.unavailable = pemeriksaan kehadiran tidak tersedia: { $detail }

journal.cli.share.provider.segment.unavailable = ringkasan segmen tidak tersedia: { $detail }

journal.cli.share.provider.talent.invalid = modul pemrosesan '{ $talent }' mengembalikan { $json } tidak valid: { $error }

journal.cli.share.provider.talent.prepare = modul pemrosesan '{ $talent }': { $detail }

journal.cli.share.provider.talent.timeout.numeric = konfigurasi '{ $talent }' menyatakan { $timeout_s_field } nonnumerik

journal.cli.share.provider.talent.timeout.range = konfigurasi '{ $talent }' menyatakan { $timeout_s_field } di luar rentang yang didukung

journal.cli.share.provider.talent.tokens = modul pemrosesan '{ $talent }' tidak menyatakan { $max_output_tokens_field }

journal.cli.share.provider.talent.type = jenis modul pemrosesan tidak didukung: { $kind }

journal.cli.share.provider.talent.unfinished = modul pemrosesan '{ $talent }' tidak selesai: { $outcome }

journal.cli.share.startup.failed = { $command } gagal: { $detail }

journal.cli.share.startup.runtime.current = tidak dapat me-resolve file executable proses pekerja: { $error }

journal.cli.share.startup.runtime.parent = file executable proses pekerja tidak memiliki direktori induk: { $path }

journal.cli.share.startup.runtime.root = tidak dapat me-resolve root instalasi dari direktori executable: { $path }

journal.cli.share.startup.sibling.missing = { $command } gagal: file executable sejajar { $path } tidak ada

journal.cli.share.startup.sibling.parent = { $command } gagal: file executable saat ini tidak memiliki direktori induk

journal.cli.share.transport.child.inspect = pemeriksaan proses anak sebelum penghentian: { $detail }

journal.cli.share.transport.child.reap = pembersihan proses anak: { $detail }

journal.cli.share.transport.child.retry = percobaan ulang pembersihan proses anak: { $detail }

journal.cli.share.transport.child.terminate = penghentian proses anak: { $detail }

journal.cli.share.transport.collector = pengumpul { $pipe }: { $detail }

journal.cli.share.transport.collector.panic = pengumpul { $pipe }: thread mengalami kegagalan internal

journal.cli.share.transport.field.array = { $field } harus berupa array atau null

journal.cli.share.transport.field.boolean = { $field } harus berupa boolean

journal.cli.share.transport.field.optional = { $field } harus berupa string atau null

journal.cli.share.transport.field.string = { $field } harus berupa string

journal.cli.share.transport.field.strings = { $field } hanya boleh memuat string

journal.cli.share.transport.object = item harus berupa objek { $json }

journal.cli.share.transport.outcome = hasil respons tidak didukung

journal.cli.share.transport.pipe.missing = pipe { $pipe } tidak tersedia

journal.cli.share.transport.request.empty = { $contents } tidak boleh kosong

journal.cli.share.transport.request.overflow = { $overflow } memerlukan bagian konten pertama berupa teks

journal.cli.share.transport.schema = skema item tidak didukung

journal.cli.share.transport.stdout.limit = { $stdout } terpotong pada { $limit } byte

journal.cli.share.transport.usage = { $usage } wajib diisi

journal.cli.share.transport.worker.channel = kanal penyelesaian proses pekerja pipe: { $detail }

journal.cli.share.transport.worker.join = penungguan proses pekerja { $pipe }: thread mengalami kegagalan internal

journal.cli.share.transport.worker.start = proses mulai pekerja { $pipe }: { $detail }

journal.cli.share.transport.writer = proses penulis { $stdin }: { $detail }

journal.cli.share.transport.writer.panic = proses penulis { $stdin }: thread mengalami kegagalan internal

journal.cli.share.usage.match = usage: { $syntax }

journal.cli.share.usage.package = usage: { $syntax }

journal.cli.share.usage.root = usage: { $syntax }

journal.cli.streams.arguments = usage: { $syntax }{ $break }{ $command }: kesalahan: argumen tidak dikenali: { $arguments }

journal.cli.streams.empty = Tidak ditemukan aliran

journal.cli.streams.header.day = Tanggal Terakhir

journal.cli.streams.header.name = Nama

journal.cli.streams.header.segment = Segmen Terakhir

journal.cli.streams.header.sequence = Urutan

journal.cli.streams.header.type = Jenis

journal.cli.streams.help = usage: { $syntax }{ $paragraph }Periksa dan kelola identitas aliran{ $paragraph }argumen posisional:{ $break }{ $indent }{ $name_input }{ $name_space }Nama aliran untuk diperiksa (kosongkan untuk menampilkan semua aliran){ $paragraph }opsi:{ $break }{ $indent }{ $help_input }{ $help_space }tampilkan pesan bantuan ini lalu keluar{ $break }{ $indent }{ $rebuild_input }{ $rebuild_space }Bangun ulang status aliran dari penanda tiap segmen{ $break }{ $indent }{ $verbose_input }{ $verbose_space }Aktifkan output mendetail{ $break }{ $indent }{ $debug_input }{ $debug_space }Aktifkan log debug

journal.cli.streams.inspect.malformed = Tidak dapat membaca aliran { $path }: item dengan format salah

journal.cli.streams.inspect.not.found = Aliran tidak ditemukan: { $name }

journal.cli.streams.list.error = Tidak dapat menampilkan daftar aliran: { $error }

journal.cli.streams.marker.sequence = penanda { $path } tidak dapat dibaca: urutan tidak valid

journal.cli.streams.marker.unreadable = penanda { $path } tidak dapat dibaca: tidak dapat membaca penanda

journal.cli.streams.rebuild.empty = { $segment_quantity ->
    *[other] Tidak ditemukan aliran ({ $segments } segmen dipindai)
}

journal.cli.streams.rebuild.result = { $stream_quantity ->
    *[other] { $streams } aliran dibangun ulang dari { $segment_quantity ->
        *[other] { $segments } segmen:
    }
}

journal.cli.streams.record.malformed = Tidak dapat membaca item aliran { $path }: item dengan format salah

journal.cli.streams.repair.ahead = { $stream }: urutan status aliran lebih maju daripada penanda; tidak diubah

journal.cli.streams.repair.locked = { $stream }: tidak dapat mengunci { $path }; tidak diubah

journal.cli.streams.repair.malformed = { $stream }: item aliran dengan format salah di { $path }; tidak diubah

journal.cli.streams.repair.missing = { $stream }: tidak ada item aliran di { $path }; tidak diubah

journal.cli.streams.repair.write.failed = { $stream }: gagal menulis ke { $path }: publikasi atomik gagal

journal.cli.streams.segments.error = Tidak dapat menampilkan daftar segmen: { $error }

journal.cli.streams.supervisor = jurnal tidak berjalan. mulai dengan '{ $command }' lalu coba lagi.

journal.cli.talent.compose.facet.missing = faset '{ $facet }' tidak ditemukan

journal.cli.talent.compose.prompt.path.has.no.parent = modul pemrosesan { $talent }: jalur prompt tidak memiliki direktori induk

journal.cli.talent.compose.prompt.path.is.missing = modul pemrosesan { $talent }: jalur prompt tidak ada

journal.cli.talent.compose.schema.directory.is.unavailable = modul pemrosesan { $talent }: direktori skema tidak tersedia: { $error }

journal.cli.talent.compose.schema.file.could.not.be.read = modul pemrosesan { $talent }: file skema tidak dapat dibaca: { $error }

journal.cli.talent.compose.schema.file.is.not.a.valid.json.schema = modul pemrosesan { $talent }: file skema bukan { $schema_format } yang valid: { $path }

journal.cli.talent.compose.schema.file.is.not.valid.json = modul pemrosesan { $talent }: file skema bukan { $json } yang valid: { $path }

journal.cli.talent.compose.schema.file.not.found.cause = modul pemrosesan { $talent }: file skema tidak ditemukan: { $error }

journal.cli.talent.compose.schema.file.not.found.path = modul pemrosesan { $talent }: file skema tidak ditemukan: { $path }

journal.cli.talent.compose.schema.must.be.a.string.got = modul pemrosesan { $talent }: skema harus berupa string, diterima { $type_name }: { $value }

journal.cli.talent.compose.schema.path.escapes.talent.directory = modul pemrosesan { $talent }: jalur skema berada di luar direktori modul pemrosesan: { $path }

journal.cli.talent.compose.schema.path.must.be.relative = modul pemrosesan { $talent }: jalur skema harus relatif: { $path }

journal.cli.talent.compose.schema.path.must.not.contain = modul pemrosesan { $talent }: jalur skema tidak boleh memuat '..': { $path }

journal.cli.talent.compose.settings = gagal membaca konfigurasi jurnal: { $detail }

journal.cli.talent.config.access.retired = Prompt '{ $talent }' menetapkan { $access_tier } yang sudah dihentikan

journal.cli.talent.config.activities = Prompt terjadwal aktivitas '{ $talent }' harus memiliki daftar { $activities } yang tidak kosong (jenis aktivitas yang dicocokkan, atau { $all_types } untuk semua jenis).

journal.cli.talent.config.budget.invalid = Prompt '{ $talent }' memiliki { $max_output_tokens } tidak valid: { $value }. Diharapkan bilangan bulat positif yang diukur terhadap model bawaan.

journal.cli.talent.config.budget.required = Prompt '{ $talent }' tidak memiliki { $max_output_tokens } yang wajib. Ukur output terbesarnya pada model bawaan dan nyatakan 1,5 kali nilai itu, dibulatkan ke atas ke kelipatan 256.

journal.cli.talent.config.budget.retired = Prompt '{ $talent }' menyatakan { $thinking_budget } yang sudah dihentikan. Pemikiran diatur hanya di Pemikiran, untuk model milik pemilik sendiri.

journal.cli.talent.config.cwd.retired = Prompt '{ $talent }' menetapkan { $cwd } yang sudah dihentikan

journal.cli.talent.config.frontmatter = gagal mengurai frontmatter dari { $path }

journal.cli.talent.config.output.required = Prompt '{ $talent }' memiliki type={ $generate } tetapi tidak memiliki kolom { $output } yang wajib.

journal.cli.talent.config.priority = Prompt terjadwal '{ $talent }' tidak memiliki kolom { $priority } yang wajib. Semua prompt dengan { $schedule } harus menyatakan prioritas secara eksplisit.

journal.cli.talent.config.read = gagal membaca { $path }: { $error }

journal.cli.talent.config.stat = gagal memeriksa status { $path }: { $error }

journal.cli.talent.config.stem = nama file modul pemrosesan tidak memiliki nama dasar { $encoding }: { $path }

journal.cli.talent.config.type.invalid = Prompt '{ $talent }' memiliki jenis yang tidak valid: { $value }. Diharapkan { $generate }.

journal.cli.talent.config.type.required = Prompt '{ $talent }' memiliki output tetapi tidak memiliki kolom { $type } yang wajib.

journal.cli.talent.daily.accepted.response = respons yang diterima tidak ada

journal.cli.talent.daily.accepted.result = hasil harian yang diterima tidak ada

journal.cli.talent.daily.artifact.before = konflik: artefak wajib berubah setelah penyiapan prompt

journal.cli.talent.daily.artifact.changed = konflik: output wajib berubah setelah penyiapan

journal.cli.talent.daily.artifact.snapshot = snapshot artefak wajib yang dibekukan tidak ada

journal.cli.talent.daily.artifact.snapshot.invalid = snapshot artefak yang dibekukan tidak valid: { $error }

journal.cli.talent.daily.attempt.day = tanggal upaya harian tidak ada

journal.cli.talent.daily.attempt.day.invalid = tanggal upaya harian tidak valid

journal.cli.talent.daily.attempt.mismatch = { $key } harian tidak cocok

journal.cli.talent.daily.attempt.token = token upaya harian tidak ada

journal.cli.talent.daily.commit.observer = diharapkan status fakta entitas

journal.cli.talent.daily.commit.suggest = diharapkan status saran entitas

journal.cli.talent.daily.commit.text = diharapkan output teks

journal.cli.talent.daily.facet.changed = konflik: faset yang memilikinya berubah setelah penyiapan prompt

journal.cli.talent.daily.facet.identity = identitas faset yang dibekukan tidak ada

journal.cli.talent.daily.facet.path = jalur output faset tidak valid

journal.cli.talent.daily.maintenance.changed = konflik: waktu harian berubah setelah penyiapan prompt

journal.cli.talent.daily.maintenance.output = output pemeliharaan tidak valid: { $error }

journal.cli.talent.daily.maintenance.primary = output pemeliharaan tidak memiliki nilai utama

journal.cli.talent.daily.maintenance.snapshot = snapshot waktu harian yang dibekukan tidak ada

journal.cli.talent.daily.observer.changed = konflik: observasi berubah setelah penyiapan prompt

journal.cli.talent.daily.observer.conflict = konflik: { $error }

journal.cli.talent.daily.observer.entity.gone = konflik: entitas observasi hilang

journal.cli.talent.daily.observer.validation = validasi: { $error }

journal.cli.talent.daily.output.outside = output harian berada di luar jurnal

journal.cli.talent.daily.output.path = jalur output harian tidak valid

journal.cli.talent.daily.owner.alias.claimed = konflik: alias promosi diklaim setelah penyiapan

journal.cli.talent.daily.owner.alias.target.detached = konflik: target alias tidak lagi terkait

journal.cli.talent.daily.owner.identity.blocked.facet = konflik: nama promosi disembunyikan di faset ini

journal.cli.talent.daily.owner.identity.blocked.hidden = konflik: entitas tersembunyi, jadi namanya tidak diubah

journal.cli.talent.daily.owner.identity.blocked.identity = konflik: identitas promosi disembunyikan

journal.cli.talent.daily.owner.identity.changed = konflik: identitas yang dipromosikan berubah setelah penyiapan

journal.cli.talent.daily.owner.identity.deleted = konflik: identitas yang dipromosikan dihapus setelah penyiapan

journal.cli.talent.daily.owner.identity.disappeared = konflik: identitas promosi hilang

journal.cli.talent.daily.owner.identity.map.group.lost = konflik: promosi { $name } cocok dengan { $directory }, yang kehilangan grup peta identitasnya

journal.cli.talent.daily.owner.identity.merged = konflik: identitas yang dipromosikan digabung dan hilang setelah penyiapan

journal.cli.talent.daily.owner.identity.moved = konflik: identitas yang dipromosikan dipindahkan setelah penyiapan

journal.cli.talent.daily.owner.identity.unreadable = konflik: promosi { $name } menurunkan ID entitas { $slug }, yang identitasnya di { $directory } tidak dapat dibaca

journal.cli.talent.daily.owner.merge.proposals.changed = konflik: usulan penggabungan berubah setelah penyiapan

journal.cli.talent.daily.owner.name.matches.multiple = konflik: promosi { $name } cocok dengan { $count } identitas berdasarkan nama

journal.cli.talent.daily.owner.no.usable.entity.id = konflik: promosi { $name } tidak memiliki ID entitas yang dapat digunakan

journal.cli.talent.daily.owner.owning.facet.changed.absent = konflik: faset yang memilikinya tidak ada lagi

journal.cli.talent.daily.owner.owning.facet.changed.invalid = konflik: faset yang memilikinya tidak memiliki identitas tetap yang valid

journal.cli.talent.daily.owner.owning.facet.changed.replaced = konflik: faset yang memilikinya diganti setelah penyiapan

journal.cli.talent.daily.owner.principal.grant.refused.exists = konflik: pemilik jurnal sudah ada, jadi orang ini tidak ditandai

journal.cli.talent.daily.owner.principal.grant.refused.name = konflik: nama pemilik yang dikonfigurasi tidak lagi cocok dengan orang ini

journal.cli.talent.daily.owner.principal.settings = pengaturan jurnal tidak dapat dibaca, jadi orang ini tidak ditandai sebagai pemilik

journal.cli.talent.daily.owner.promoted.entity.blocked.hidden = konflik: entitas yang dipromosikan tersembunyi

journal.cli.talent.daily.owner.promoted.entity.blocked.name = konflik: entitas yang dipromosikan { $name } tersembunyi

journal.cli.talent.daily.owner.relationship.changed = konflik: relasi promosi berubah setelah penyiapan

journal.cli.talent.daily.owner.relationship.occupied = konflik: promosi { $name } memerlukan direktori relasi { $relationship_dir }, yang sudah terisi

journal.cli.talent.daily.packet.absent = upaya harian tidak memiliki paket yang dibekukan

journal.cli.talent.daily.packet.digest = hash paket harian tidak cocok

journal.cli.talent.daily.packet.scope = cakupan paket harian tidak cocok

journal.cli.talent.daily.packet.talent = modul pemrosesan paket harian tidak cocok

journal.cli.talent.daily.parse.entities = entitas harus berupa array

journal.cli.talent.daily.parse.output = tidak dapat mengurai output sebagai JSON: { $error }

journal.cli.talent.daily.publication.plan = publikasi memerlukan hasil yang sudah dibuat dan disimpan, serta rencana yang persis seperti saat disiapkan

journal.cli.talent.daily.publication.record = item publikasi tidak ada

journal.cli.talent.daily.response.malformed = format respons harian yang disimpan salah

journal.cli.talent.daily.retry.scope = cakupan percobaan ulang harian berubah

journal.cli.talent.daily.review.aliases = promosi tinjauan tidak memiliki alias

journal.cli.talent.daily.review.eligibility = kelayakan tinjauan yang dibekukan tidak ada

journal.cli.talent.daily.review.hints = petunjuk tinjauan yang dibekukan tidak ada

journal.cli.talent.daily.review.inputs = input admisi tinjauan yang dibekukan tidak ada

journal.cli.talent.daily.review.merges = output tinjauan tidak memiliki penggabungan

journal.cli.talent.daily.review.name = kandidat yang dibekukan tidak memiliki nama

journal.cli.talent.daily.review.owner = status keputusan pemilik untuk tinjauan yang dibekukan tidak ada

journal.cli.talent.daily.review.promotion = status keputusan pemilik untuk promosi yang dibekukan tidak ada

journal.cli.talent.daily.review.promotion.changed = konflik: keputusan pemilik tentang promosi berubah setelah penyiapan prompt

journal.cli.talent.daily.review.promotions = output tinjauan tidak memiliki promosi

journal.cli.talent.daily.review.proposals = status usulan yang dibekukan tidak ada

journal.cli.talent.daily.review.proposals.changed = konflik: usulan penggabungan berubah setelah penyiapan prompt

journal.cli.talent.daily.review.type = kandidat yang dibekukan tidak memiliki jenis

journal.cli.talent.daily.type = jenis modul pemrosesan tidak didukung: { $kind }

journal.cli.talent.daily.validation.aliases = validasi: kandidat tinjauan yang dipromosikan harus menyertakan array alias

journal.cli.talent.daily.validation.json = validasi: JSON { $shape } tidak valid: { $error }

journal.cli.talent.daily.validation.maintenance.missing = validasi: nilai utama pemeliharaan tidak ada

journal.cli.talent.daily.validation.maintenance.time = validasi: nilai utama pemeliharaan harus HH:MM

journal.cli.talent.daily.validation.merges = validasi: penggabungan tinjauan harus berupa array

journal.cli.talent.daily.validation.observer = validasi: entities:entity_observer memerlukan array entitas

journal.cli.talent.daily.validation.promotions = validasi: promosi tinjauan harus berupa array

journal.cli.talent.daily.validation.suggest = validasi: entitas saran harus berupa array

journal.cli.talent.daily.write.contract = kontrak penulisan harian tidak didukung untuk { $talent }

journal.cli.talent.error.list.choice = usage: { $syntax }{ $line_break }{ $program }: kesalahan: argumen { $flag }: pilihan tidak valid: '{ $value }' (pilih dari { $choices })

journal.cli.talent.error.list.unknown = usage: { $syntax }{ $line_break }{ $program }: kesalahan: argumen tidak dikenali: { $arguments }

journal.cli.talent.error.list.value = usage: { $syntax }{ $line_break }{ $program }: kesalahan: argumen { $flag }: diharapkan satu argumen

journal.cli.talent.error.log.required = usage: { $syntax }{ $line_break }{ $program }: kesalahan: argumen berikut wajib diisi: { $arguments }

journal.cli.talent.error.logs.count = usage: { $syntax }{ $line_break }{ $program }: kesalahan: argumen { $count_options }: nilai int tidak valid: '{ $value }'

journal.cli.talent.error.logs.value = usage: { $syntax }{ $line_break }{ $program }: kesalahan: argumen { $flag }: diharapkan satu argumen

journal.cli.talent.error.passages.required = usage: { $syntax }{ $line_break }{ $program }: kesalahan: argumen berikut wajib diisi: { $arguments }

journal.cli.talent.error.passages.unknown = usage: { $syntax }{ $line_break }{ $program }: kesalahan: argumen tidak dikenali: { $arguments }

journal.cli.talent.error.passages.value = usage: { $syntax }{ $line_break }{ $program }: kesalahan: argumen { $flag }: diharapkan satu argumen

journal.cli.talent.error.root.choice = usage: { $syntax }{ $line_break }{ $program }: kesalahan: argumen { $subcommand }: pilihan tidak valid: '{ $value }' (pilih dari { $choices })

journal.cli.talent.error.root.encoding = usage: { $syntax }{ $line_break }{ $program }: kesalahan: argumen bukan { $encoding } yang valid

journal.cli.talent.error.root.unknown = usage: { $syntax }{ $line_break }{ $program }: kesalahan: argumen tidak dikenali: { $arguments }

journal.cli.talent.error.show.required = usage: { $syntax }{ $line_break }{ $program }: kesalahan: argumen berikut wajib diisi: { $arguments }

journal.cli.talent.error.show.unknown = usage: { $syntax }{ $line_break }{ $program }: kesalahan: argumen tidak dikenali: { $arguments }

journal.cli.talent.error.show.value = usage: { $syntax }{ $line_break }{ $program }: kesalahan: argumen { $flag }: diharapkan satu argumen

journal.cli.talent.facet.malformed = data dengan format salah di { $path }

journal.cli.talent.facet.malformed.line = data dengan format salah di { $path } pada baris { $line }

journal.cli.talent.facet.object = deklarasi faset bukan objek: { $path }

journal.cli.talent.floor.invalid.budget = { $budget } tidak ada atau tidak valid

journal.cli.talent.floor.mismatch = { $entries ->
    *[other] jumlah entri tidak cocok: { $entries } entri diurai tetapi tersedia { $sources ->
        *[other] { $sources } sumber entri
    }
}

journal.cli.talent.help.list = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $line_break }opsi:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_12 }tampilkan pesan bantuan ini lalu keluar{ $line_break }{ $syntax_continuation_5 }{ $line_break }                        Filter menurut jenis jadwal{ $line_break }{ $syntax_continuation_7 }{ $line_break }                        Filter menurut asal{ $line_break }{ $indent_2 }{ $disabled_option }{ $gap_12 }Sertakan prompt yang dinonaktifkan{ $line_break }{ $indent_2 }{ $json_option }{ $gap_16 }Output dalam { $jsonl }

journal.cli.talent.help.log = usage: { $syntax }{ $line_break }{ $line_break }argumen posisional:{ $line_break }  { $id }ID agen{ $line_break }{ $line_break }opsi:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_2 }tampilkan pesan bantuan ini lalu keluar{ $line_break }{ $indent_2 }{ $json_option }{ $gap_6 }Output { $jsonl } mentah{ $line_break }{ $indent_2 }{ $full_option }{ $gap_6 }Perluas detail peristiwa

journal.cli.talent.help.logs = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $line_break }argumen posisional:{ $line_break }  { $agent }Filter ke agen tertentu{ $line_break }{ $line_break }opsi:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_12 }tampilkan pesan bantuan ini lalu keluar{ $line_break }{ $syntax_continuation_9 }{ $line_break }                        Jumlah proses yang ditampilkan (default: 20){ $line_break }{ $indent_2 }{ $day_option }{ $gap_8 }Tampilkan hanya proses dari tanggal ini{ $line_break }{ $indent_2 }{ $daily_option }{ $gap_15 }Tampilkan hanya proses terjadwal harian{ $line_break }{ $indent_2 }{ $errors_option }{ $gap_14 }Tampilkan hanya proses yang mengalami kesalahan{ $line_break }{ $indent_2 }{ $summary_option }{ $gap_13 }Tampilkan ringkasan berkelompok

journal.cli.talent.help.passages = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }                           name{ $line_break }{ $line_break }Salin kutipan persis dari sumber yang dibaca modul pemrosesan aktivitas.{ $line_break }Unit sumber yang pendek disimpan utuh tanpa memanggil model; unit yang{ $line_break }lebih panjang memerlukan satu respons model untuk memilih apa yang disalin.{ $line_break }Tidak ada kutipan yang ditulis ke jurnal; penggunaan respons model dicatat seperti biasa.{ $line_break }{ $line_break }argumen posisional:{ $line_break }  { $name }Nama modul pemrosesan aktivitas, seperti work atau conversation{ $line_break }{ $line_break }opsi:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_12 }tampilkan pesan bantuan ini lalu keluar{ $line_break }{ $indent_2 }{ $json_option }{ $gap_16 }Output dokumen kutipan dalam { $json }{ $line_break }{ $indent_2 }{ $day_option }{ $gap_8 }Tanggal aktivitas{ $line_break }{ $indent_2 }{ $facet_option }{ $gap_10 }Faset aktivitas{ $line_break }{ $indent_2 }{ $activity_option }{ $gap_9 }ID aktivitas

journal.cli.talent.help.root = usage: { $syntax }{ $line_break }{ $line_break }Periksa konfigurasi prompt modul pemrosesan{ $line_break }{ $line_break }argumen posisional:{ $line_break }{ $syntax_continuation_5 }{ $line_break }    { $list }Tampilkan daftar prompt menurut jadwal{ $line_break }{ $show }Tampilkan detail untuk prompt tertentu{ $line_break }{ $passages }Salin kutipan sumber dari sumber aktivitas{ $line_break }{ $logs }Tampilkan log proses modul pemrosesan terbaru{ $line_break }{ $log }Tampilkan peristiwa untuk proses agen{ $line_break }{ $line_break }opsi:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_12 }tampilkan pesan bantuan ini lalu keluar{ $line_break }{ $indent_2 }{ $verbose_option }{ $gap_9 }Aktifkan output mendetail{ $line_break }{ $indent_2 }{ $debug_option }{ $gap_11 }Aktifkan log debug

journal.cli.talent.help.show = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }                           name{ $line_break }{ $line_break }argumen posisional:{ $line_break }  { $name }Nama prompt{ $line_break }{ $line_break }opsi:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_12 }tampilkan pesan bantuan ini lalu keluar{ $line_break }{ $indent_2 }{ $json_option }{ $gap_16 }Output dalam { $jsonl }{ $line_break }{ $indent_2 }{ $prompt_option }{ $gap_14 }Tampilkan konteks prompt lengkap (mode simulasi){ $line_break }{ $indent_2 }{ $day_option }{ $gap_8 }Tanggal untuk konteks prompt{ $line_break }{ $indent_2 }{ $segment_option }{ $gap_2 }Segmen untuk prompt terjadwal segmen{ $line_break }{ $indent_2 }{ $facet_option }{ $gap_10 }Faset untuk prompt multifaset{ $line_break }{ $indent_2 }{ $activity_option }{ $gap_9 }ID aktivitas untuk prompt terjadwal aktivitas{ $line_break }{ $indent_2 }{ $query_option }{ $gap_10 }Contoh kueri untuk agen alat{ $line_break }{ $indent_2 }{ $full_option }{ $gap_16 }Tampilkan konten lengkap tanpa pemotongan

journal.cli.talent.hook.briefing.date.overflow = tanggal ringkasan mengalami overflow

journal.cli.talent.hook.briefing.failed = hook awal ringkasan pagi gagal: { $error }

journal.cli.talent.hook.budget = permintaan yang disiapkan tidak muat dalam batas input minimum

journal.cli.talent.hook.daily.lookback = jumlah hari ke belakang untuk jadwal harian di luar { $range }

journal.cli.talent.hook.day.invalid = tanggal tidak valid atau tidak dapat diurai: '{ $day }'

journal.cli.talent.hook.day.missing = tanggal tidak ada

journal.cli.talent.hook.document.stream = bukan segmen impor dokumen

journal.cli.talent.hook.entity.minimum = paket entitas untuk { $entity } minimal { $count } karakter; maksimum { $maximum }

journal.cli.talent.hook.entity.name = nama entitas tidak ada

journal.cli.talent.hook.entity.size = paket entitas untuk { $entity } berisi { $count } karakter; maksimum { $maximum }

journal.cli.talent.hook.facet.missing = faset tidak ada

journal.cli.talent.hook.facet.read = faset { $facet } tidak dapat dibaca: { $error }

journal.cli.talent.hook.facets.list = faset tidak dapat ditampilkan: { $error }

journal.cli.talent.hook.facts.size = konteks fakta entitas berisi { $count } karakter; maksimum { $maximum }

journal.cli.talent.hook.failure = hook { $phase } '{ $stage }' untuk modul pemrosesan '{ $talent }': { $detail }

journal.cli.talent.hook.identities.read = identitas entitas tidak dapat dibaca: { $error }

journal.cli.talent.hook.identity.object = identitas entitas bukan objek: { $path }

journal.cli.talent.hook.lookup.control = komponen jalur '{ $candidate }' tidak valid: nama memuat karakter kontrol

journal.cli.talent.hook.lookup.dotcomponent = komponen jalur '{ $candidate }' tidak valid: { $dot } dan { $parent } bukan nama yang valid

journal.cli.talent.hook.lookup.empty = komponen jalur '{ $candidate }' tidak valid: nama kosong

journal.cli.talent.hook.lookup.kind = { $path } bukan direktori ({ $kind })

journal.cli.talent.hook.lookup.layout = tata letak langsung memerlukan aliran "{ $default_stream }", diterima { $stream }

journal.cli.talent.hook.lookup.rootorprefix = komponen jalur '{ $candidate }' tidak valid: nama harus berupa satu komponen relatif

journal.cli.talent.hook.lookup.separator = komponen jalur '{ $candidate }' tidak valid: nama memuat pemisah jalur

journal.cli.talent.hook.possible.no.prompt = modul pemrosesan tidak memiliki prompt

journal.cli.talent.hook.resolution.absent = ambiguitas yang di-resolve { $ambiguity } menyebut entitas { $entity } yang tidak ada dalam panggilan resolusi ini

journal.cli.talent.hook.resolution.hidden = ambiguitas yang di-resolve { $ambiguity } menyebut entitas tersembunyi { $entity }

journal.cli.talent.hook.review.changed = input tinjauan berubah saat penyiapan

journal.cli.talent.hook.stream.layout = tata letak langsung memerlukan aliran "{ $default_stream }", diterima "{ $stream }"

journal.cli.talent.hook.suggest.size = konteks saran entitas berisi { $count } karakter; maksimum { $maximum }

journal.cli.talent.hook.suggestions.array = JSON saran tidak memiliki array { $entities }

journal.cli.talent.hook.suggestions.json = JSON saran tidak valid di { $path }: { $error }

journal.cli.talent.hook.suggestions.missing = artefak saran tidak ada: { $path }

journal.cli.talent.hook.sunday = tanggal permintaan { $day } bukan hari Minggu

journal.cli.talent.hook.transcript.bytes = byte transkrip bukan UTF-8 yang valid

journal.cli.talent.hook.transcript.read = transkrip { $file } tidak dapat dibaca: { $error }

journal.cli.talent.hook.transcript.utf8 = transkrip { $file } bukan UTF-8: { $error }

journal.cli.talent.hook.week.incomplete = minggu yang berakhir { $end } belum selesai sebelum hari ini { $today }

journal.cli.talent.last.age = { $age } yang lalu

journal.cli.talent.last.age.duration = { $age } yang lalu ({ $duration })

journal.cli.talent.list.empty = Tidak ada prompt yang cocok dengan filter.

journal.cli.talent.list.group.activity = aktivitas:

journal.cli.talent.list.group.cadence = frekuensi:

journal.cli.talent.list.group.daily = harian:

journal.cli.talent.list.group.segment = segmen:

journal.cli.talent.list.group.unscheduled = tidak terjadwal:

journal.cli.talent.list.group.weekly = mingguan:

journal.cli.talent.list.header.last = TERAKHIR

journal.cli.talent.list.header.name = NAMA

journal.cli.talent.list.header.tags = TAG

journal.cli.talent.list.header.title = JUDUL

journal.cli.talent.list.tag.disabled = nonaktif

journal.cli.talent.list.tag.fail = GAGAL

journal.cli.talent.list.visible = { $count ->
    *[other] { $count } prompt ({ $hidden } nonaktif tersembunyi, gunakan { $disabled_flag })
}

journal.cli.talent.log.event.thinking = pemikiran

journal.cli.talent.log.event.tool = alat

journal.cli.talent.log.event.updated = diperbarui

journal.cli.talent.log.missing = Proses modul pemrosesan tidak ditemukan: { $run }

journal.cli.talent.log.tokens = { $result } [{ $input }in/{ $output }out]

journal.cli.talent.logs.day.invalid = Format { $day_flag } tidak valid: { $day }. Diharapkan { $day_format }.

journal.cli.talent.logs.total = total

journal.cli.talent.outcome.facet.write = FacetEntityWriteError: { $error }

journal.cli.talent.outcome.object = hasil bukan objek JSON

journal.cli.talent.outcome.observation.write = ObservationWriteError: { $error }

journal.cli.talent.outcome.observer.entities = entitas bukan daftar

journal.cli.talent.outcome.observer.parse = tidak dapat mengurai hasil sebagai JSON

journal.cli.talent.outcome.review.arrays = hasil tidak memuat array yang diharapkan

journal.cli.talent.outcome.review.candidate = EntityReviewCandidateError: { $error }

journal.cli.talent.outcome.review.parse = JSON tidak valid

journal.cli.talent.passages.generate = kutipan sumber tidak dapat menghubungi generate: { $error }

journal.cli.talent.passages.generate.missing = kutipan sumber tidak dapat menghubungi generate: file executable sejajar { $path } tidak ada

journal.cli.talent.passages.generate.parent = kutipan sumber tidak dapat menghubungi generate: file executable saat ini tidak memiliki direktori induk

journal.cli.talent.passages.incomplete = beberapa unit sumber tidak memiliki kutipan; lihat hasil tiap unit

journal.cli.talent.passages.unavailable = kutipan sumber tidak tersedia: { $detail }

journal.cli.talent.passages.unit.failed = # unit { $index } · { $kind } · tidak ada kutipan: { $reason }

journal.cli.talent.passages.unit.failed.time = # unit { $index } · { $kind } · { $time } · tidak ada kutipan: { $reason }

journal.cli.talent.passages.unit.not.attempted = # unit { $index } · { $kind } · tidak dicoba

journal.cli.talent.passages.unit.not.attempted.time = # unit { $index } · { $kind } · { $time } · tidak dicoba

journal.cli.talent.passages.unit.passages = { $count ->
    *[other] # unit { $index } · { $kind } · { $count } kutipan
}

journal.cli.talent.passages.unit.passages.time = { $count ->
    *[other] # unit { $index } · { $kind } · { $time } · { $count } kutipan
}

journal.cli.talent.passages.verbatim = Persis dari sumber:

journal.cli.talent.path.absolute = jalur jurnal harus relatif

journal.cli.talent.path.backslash = jalur jurnal harus menggunakan garis miring

journal.cli.talent.path.component = jalur jurnal memuat komponen tidak valid

journal.cli.talent.path.day = tanggal harus { $day_format }

journal.cli.talent.path.empty = jalur jurnal tidak boleh kosong

journal.cli.talent.path.escape = { $relative } berada di luar direktori root jurnal (di-resolve ke { $path })

journal.cli.talent.path.unreadable = jalur jurnal tidak dapat dibaca

journal.cli.talent.prepare.configuration.name.declares.an.invalid.mobile.local.timeout = konfigurasi '{ $name }' menyatakan { $timeout } yang tidak valid

journal.cli.talent.prepare.invalid.config.must.have.type.day.or.prompt = Konfigurasi tidak valid: harus memiliki { $type }, { $day }, atau { $prompt }

journal.cli.talent.prepare.invalid.config.segment.or.span.requires.day = Konfigurasi tidak valid: { $segment } atau { $span } memerlukan { $day }

journal.cli.talent.prepare.invalid.talent.type.kind = jenis modul pemrosesan '{ $kind }' tidak valid

journal.cli.talent.prepare.memory.incomplete = konteks ingatan pribadi tidak lengkap

journal.cli.talent.prepare.request.field.field.is.retired = kolom permintaan '{ $field }' sudah dihentikan

journal.cli.talent.prepare.request.overrides.field.for.talent.name.are.not.allowed = Penimpaan permintaan '{ $field }' untuk modul pemrosesan '{ $name }' tidak diizinkan ({ $declared } != { $requested })

journal.cli.talent.prepare.request.overrides.for.field.are.not.allowed = penimpaan permintaan untuk '{ $field }' tidak diizinkan; penyedia dan model pemikiran hanya diatur di Pemikiran

journal.cli.talent.prepare.request.overrides.for.field.are.not.allowed.budget = penimpaan permintaan untuk '{ $field }' tidak diizinkan; setiap modul pemrosesan memiliki batasnya sendiri

journal.cli.talent.prepare.segment.missing = { $count ->
    *[other] Direktori segmen tidak ditemukan: { $segments }
}

journal.cli.talent.prepare.talent.name.declares.field.in.frontmatter = modul pemrosesan '{ $name }' menyatakan '{ $field }' di frontmatter; penyedia dan model pemikiran hanya diatur di Pemikiran

journal.cli.talent.prepare.talent.name.declares.outbound.approval.in.frontmatter = modul pemrosesan '{ $name }' menyatakan { $outbound_approval } di frontmatter; kolom ini hanya untuk konfigurasi peluncuran dan tidak boleh berasal dari definisi modul pemrosesan

journal.cli.talent.prepare.talent.name.not.found = modul pemrosesan '{ $name }' tidak ditemukan

journal.cli.talent.prepare.talent.request.missing.name = permintaan modul pemrosesan tidak memiliki nama

journal.cli.talent.preview.all.lines = (gunakan { $full_flag } untuk melihat semua { $count } baris)

journal.cli.talent.preview.banner = Pratinjau apa yang akan dikirim modul pemrosesan ini. Perakitan yang sama dengan proses sebenarnya; model tidak dipanggil.

journal.cli.talent.preview.effective = Prompt efektif untuk: { $talent }

journal.cli.talent.preview.empty = (kosong)

journal.cli.talent.preview.instruction = INSTRUKSI

journal.cli.talent.preview.no.day = Tidak ada tanggal yang diberikan, sehingga pratinjau ini tidak memuat segmen dari tanggal mana pun. Berikan { $day_flag } { $day_format } untuk menyertakannya.

journal.cli.talent.preview.omitted = { $count ->
    *[other] ... ({ $count } baris tidak ditampilkan)
}

journal.cli.talent.preview.omitted.legacy = ... ({ $count } baris tidak ditampilkan)

journal.cli.talent.preview.prestep = Pratinjau prompt tidak dapat merakit modul pemrosesan ini: langkah awal yang wajib tidak tersedia.

journal.cli.talent.preview.recovery.choose.a.completed.owner.activity.not.an.anticipated.or.cogi = Pilih aktivitas pemilik yang sudah selesai, bukan item perkiraan atau cogitate.

journal.cli.talent.preview.recovery.choose.a.talent.configured.for.this.activity.kind = Pilih modul pemrosesan yang dikonfigurasi untuk jenis aktivitas ini.

journal.cli.talent.preview.recovery.choose.a.talent.that.loads.its.activity.s.sources = Pilih modul pemrosesan yang memuat sumber aktivitasnya.

journal.cli.talent.preview.recovery.choose.a.talent.that.reads.its.activity.source.without.a.pre = Pilih modul pemrosesan yang membaca sumber aktivitasnya tanpa langkah awal.

journal.cli.talent.preview.recovery.choose.a.talent.whose.required.pre.step.is.available.in.the = Pilih modul pemrosesan yang langkah awal wajibnya tersedia di runtime native.

journal.cli.talent.preview.recovery.choose.a.talent.whose.schedule.is.activity = Pilih modul pemrosesan dengan jadwal { $schedule }

journal.cli.talent.preview.recovery.choose.an.activity.id.stored.in.the.requested.day.and.facet = Pilih ID aktivitas yang tersimpan pada tanggal dan faset yang diminta.

journal.cli.talent.preview.recovery.choose.an.activity.with.at.least.one.recorded.segment = Pilih aktivitas dengan setidaknya satu segmen.

journal.cli.talent.preview.recovery.choose.either.activity.or.segment.not.both = Pilih { $activity_flag } atau { $segment_flag }, bukan keduanya.

journal.cli.talent.preview.recovery.correct.the.activity.preview.input.then.retry.detail = Perbaiki input pratinjau aktivitas, lalu coba lagi: { $detail }

journal.cli.talent.preview.recovery.correct.the.talent.configuration.detail = Perbaiki konfigurasi modul pemrosesan: { $detail }

journal.cli.talent.preview.recovery.make.the.selected.activity.and.talent.eligible.then.retry = Jadikan aktivitas dan modul pemrosesan yang dipilih memenuhi syarat, lalu coba lagi.

journal.cli.talent.preview.recovery.make.the.selected.talent.eligible.then.retry = Jadikan modul pemrosesan yang dipilih memenuhi syarat, lalu coba lagi.

journal.cli.talent.preview.recovery.pass.day.yyyymmdd.facet.name.and.activity.id = Berikan { $day_flag } { $yyyymmdd }, { $facet_flag } { $name } dan { $activity_flag } ID.

journal.cli.talent.preview.recovery.pass.day.yyyymmdd.with.activity = Berikan { $day_flag } { $yyyymmdd } dengan { $activity_flag }.

journal.cli.talent.preview.recovery.pass.facet.name.with.activity = Berikan { $facet_flag } { $name } dengan { $activity_flag }.

journal.cli.talent.preview.recovery.remove.duplicate.records.with.this.id.in.the.requested.day.a = Hapus item duplikat dengan ID ini pada tanggal dan faset yang diminta.

journal.cli.talent.preview.recovery.repair.the.activity.span.so.every.segment.is.a.non.empty.str = Perbaiki rentang aktivitas agar setiap segmen berupa string tidak kosong.

journal.cli.talent.preview.recovery.restore.a.readable.activity.record.file.then.retry.detail = Pulihkan file item aktivitas yang dapat dibaca, lalu coba lagi: { $detail }

journal.cli.talent.preview.recovery.restore.a.readable.segment.directory.then.retry.detail = Pulihkan direktori segmen yang dapat dibaca, lalu coba lagi: { $detail }

journal.cli.talent.preview.recovery.restore.readable.segment.directories.then.retry.detail = Pulihkan direktori segmen yang dapat dibaca, lalu coba lagi: { $detail }

journal.cli.talent.preview.recovery.restore.the.selected.activity.segment.then.retry = Pulihkan segmen aktivitas yang dipilih, lalu coba lagi.

journal.cli.talent.preview.skipped = Modul pemrosesan ini tidak akan dijalankan: { $reason }

journal.cli.talent.show.body = teks isi:

journal.cli.talent.show.body.lines = { $count ->
    *[other] { $count } baris
}

journal.cli.talent.show.hook = Prompt '{ $talent }' adalah prompt hook dan tidak dapat dijalankan langsung.

journal.cli.talent.show.missing = Prompt tidak ditemukan: { $talent }

journal.cli.talent.show.missing.path = Prompt tidak ditemukan: { $talent }{ $line_break }  diperiksa di: { $path }

journal.cli.talent.show.variables = variabel:

journal.cli.talent.startup.executable = modul pemrosesan gagal: tidak dapat memeriksa file executable saat ini: { $error }

journal.cli.talent.startup.package = modul pemrosesan gagal: tidak dapat menemukan paket { $package } yang terinstal

journal.cli.talent.work.duration = durasi sumber Work tidak valid: { $error }

journal.cli.talent.work.duration.range = durasi sumber Work di luar rentang

journal.cli.talent.work.interval = interval sumber Work tidak valid: { $error }

journal.cli.talent.work.interval.range = interval sumber Work di luar rentang

journal.cli.talent.work.key = segmen sumber Work tidak valid: { $segment }

journal.cli.talent.work.read = tidak dapat membaca hasil segmen Work: { $error }

journal.cli.talent.work.unavailable = segmen sumber Work tidak tersedia: { $day }/{ $segment }

journal.cli.host.install.provider.observe.existing.with.different.target = instalasi { $provider } digantikan oleh instalasi lain untuk target yang berbeda. hasil instalasi awal tidak diketahui, dan output status menunjukkan instalasi pengganti.

journal.cli.host.install.provider.observe.existing.with.target.absent = instalasi { $provider } tidak dapat diikuti lagi karena status saat ini tidak memiliki target. hasil instalasi tersebut tidak diketahui.

journal.cli.host.experiences.list.facet.failed = tidak dapat menampilkan daftar pengalaman untuk faset { $facet }: { $error }

journal.cli.host.experiences.list.facets.failed = tidak dapat menampilkan daftar faset: { $error }

journal.cli.host.experiences.list.failed = tidak dapat menampilkan daftar pengalaman: { $error }

journal.cli.host.install.models.parakeet.not.used = jurnal ini tidak menggunakan Parakeet di komputer ini, jadi Parakeet tidak diunduh. tambahkan { $force } untuk tetap mengunduhnya.

journal.cli.talent.hook.week.arguments = gunakan think --weekly dengan satu tanggal --day.

journal.cli.talent.hook.week.changed = hari pertama dalam minggu berubah. periksa negara di pengaturan sebelum menjalankan tugas mingguan lagi.

journal.cli.talent.hook.week.repair = koreksi mingguan ini sudah tidak tertunda. periksa halaman tersimpan sebelum meminta koreksi lain.

journal.cli.talent.hook.week.start = { $day } jatuh di tengah minggu. gunakan { $start } sebagai hari pertama atau periksa negara di pengaturan.

journal.cli.talent.hook.week.unreadable = jurnal Anda tidak dapat memeriksa minggu tersimpan untuk { $day }. periksa file di reflections/weekly sebelum mencoba lagi.

journal.cli.talent.hook.week.wait = jurnal Anda tidak dapat memperbarui minggu yang dimulai pada { $day }. periksa halaman tersimpan dan koreksi yang tertunda sebelum mencoba lagi.

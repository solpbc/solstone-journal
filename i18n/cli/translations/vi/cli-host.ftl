journal.cli.check.disk.error = không xác minh được dung lượng trống tại { $path }: { $message }

journal.cli.check.disk.free = còn trống { $gb } GB tại { $path } (cần 20 GB)

journal.cli.check.disk.low = nhật ký và các mô hình trên máy cần tối thiểu 20 GB trống: { $path } còn { $gb } GB

journal.cli.check.disk.overflow = tràn số dung lượng trống

journal.cli.check.feedback = bạn thấy kết quả này chưa đúng với máy của bạn? rất mong nhận được bản vá: { $url }

journal.cli.check.gpu.absent = không tìm thấy GPU dùng được: các mô hình đi kèm trên máy cần GPU phần cứng

journal.cli.check.gpu.absent.linux = không tìm thấy GPU dùng được: các mô hình đi kèm trên máy cần GPU phần cứng tối thiểu 6 GB

journal.cli.check.gpu.cuda.integrity = lỗi toàn vẹn môi trường chạy CUDA

journal.cli.check.gpu.low.linux = GPU { $gpu } có { $gb } GB: các mô hình đi kèm trên máy cần tối thiểu 6 GB

journal.cli.check.gpu.low.windows = GPU { $gpu } có { $gb } GB; các mô hình đi kèm trên máy cần tối thiểu 6 GB

journal.cli.check.gpu.nvidia = GPU NVIDIA có { $gb } GB

journal.cli.check.gpu.nvidia.cpu = GPU NVIDIA có { $gb } GB; một mô hình chạy trên GPU; việc chép lời chạy trên CPU trên máy này

journal.cli.check.gpu.nvidia.low = GPU NVIDIA có { $gb } GB: các mô hình đi kèm trên máy cần tối thiểu 6 GB

journal.cli.check.gpu.nvidia.unknown = phát hiện GPU NVIDIA nhưng không đọc được bộ nhớ: chưa rõ GPU đã sẵn sàng chưa

journal.cli.check.gpu.readiness.unknown = không xác định được GPU đã sẵn sàng chưa: { $error }

journal.cli.check.gpu.render.permission = có thiết bị GPU render tại { $path }, nhưng tài khoản của bạn không mở được. thêm tài khoản vào nhóm render bằng `{ $repair }`, khởi động lại máy tính rồi chạy lại `{ $command }`

journal.cli.check.gpu.unified = GPU NVIDIA có { $gb } GB (bộ nhớ hợp nhất)

journal.cli.check.gpu.unified.cpu = GPU NVIDIA có { $gb } GB (bộ nhớ hợp nhất); một mô hình chạy trên GPU; việc chép lời chạy trên CPU trên máy này

journal.cli.check.gpu.unknown = không đọc được bộ nhớ GPU. suy nghĩ trên máy cần tối thiểu 6 GB

journal.cli.check.gpu.vulkan = GPU Vulkan { $gpu } có { $gb } GB

journal.cli.check.gpu.vulkan.cpu = GPU Vulkan { $gpu } có { $gb } GB; một mô hình chạy trên GPU; việc chép lời chạy trên CPU trên máy này

journal.cli.check.gpu.vulkan.incomplete = không tìm thấy GPU NVIDIA và phép dò Vulkan chưa hoàn tất: chưa rõ GPU đã sẵn sàng chưa

journal.cli.check.label.ced = ced

journal.cli.check.label.disk = ổ đĩa

journal.cli.check.label.gpu = gpu

journal.cli.check.label.memory = bộ nhớ

journal.cli.check.label.platform = nền tảng

journal.cli.check.label.ram = ram

journal.cli.check.label.rfdetr = rfdetr

journal.cli.check.marker.blocked = [blocked]

journal.cli.check.marker.ok = [ok]

journal.cli.check.marker.unknown = [unknown]

journal.cli.check.marker.warn = [warn]

journal.cli.check.memory.available = tổng bộ nhớ đủ, nhưng hiện chỉ còn trống { $gb } GB: đóng bớt vài ứng dụng trước khi tải mô hình trên máy

journal.cli.check.memory.eligible = { $gb } GB bộ nhớ đạt mức tối thiểu 16 GB

journal.cli.check.memory.minimum = Apple Silicon cần tối thiểu 16 GB bộ nhớ cho các mô hình đi kèm trên máy (máy Mac này có { $gb } GB)

journal.cli.check.memory.unknown = không xác minh được bộ nhớ khả dụng

journal.cli.check.overall.blocked = chưa sẵn sàng: máy tính này chưa chạy được các mô hình đi kèm trên máy.

journal.cli.check.overall.ready = sẵn sàng: bước tiếp theo là cài journal, xem { $file }

journal.cli.check.overall.warning = gần như sẵn sàng (xem các cảnh báo ở trên): bạn có thể cài journal, xem { $file }

journal.cli.check.platform.apple = Apple Silicon macOS (arm64)

journal.cli.check.platform.intel = máy Mac dùng chip Intel không được hỗ trợ: dùng máy Mac Apple Silicon, hoặc chạy journal trên bản Linux được hỗ trợ.

journal.cli.check.platform.linux = Linux ({ $arch })

journal.cli.check.platform.unsupported = { $os }/{ $arch } chưa chạy được các mô hình đi kèm trên máy. các nền tảng được hỗ trợ gồm apple silicon macos, linux x86_64/aarch64 và windows x86_64/aarch64.

journal.cli.check.platform.windows = Windows ({ $arch })

journal.cli.check.ram.low = { $gb } GB bộ nhớ hệ thống hơi thấp: khuyến nghị từ 8 GB trở lên

journal.cli.check.ram.total = { $gb } GB bộ nhớ hệ thống

journal.cli.check.ram.unknown = không xác minh được bộ nhớ hệ thống

journal.cli.check.title = { $command }: máy tính này có chạy được journal với các mô hình đi kèm trên máy không?

journal.cli.depict.admission = không cho phép tiến trình nhật ký chạy: { $detail }

journal.cli.depict.admission.binding.mismatch = bản cài đã lưu khi khởi chạy không khớp

journal.cli.depict.admission.birth.invalid = thông tin tạo tiến trình { $linux } có { $boot } sai định dạng

journal.cli.depict.admission.birth.position = thông tin tạo tiến trình { $linux } có { $boot } sai định dạng tại dòng { $line } cột { $column }

journal.cli.depict.admission.byte.count = pipe khởi chạy trả về số byte không hợp lệ

journal.cli.depict.admission.cleanup.pending = bước dọn dẹp { $io } của lần khởi chạy trước chưa xong

journal.cli.depict.admission.commit.mismatch = xác nhận cho chạy khi khởi chạy không khớp

journal.cli.depict.admission.deadline.elapsed = đã hết hạn chờ khởi chạy

journal.cli.depict.admission.deadline.invalid = hạn chờ khởi chạy { $windows } đã hết hạn hoặc không hợp lệ

journal.cli.depict.admission.descriptor.encoding = mô tả khởi chạy { $windows } không phải { $unicode }

journal.cli.depict.admission.descriptor.size = mô tả khởi chạy { $windows } vượt quá kích thước cho phép

journal.cli.depict.admission.endpoint = điểm cuối khởi chạy không hợp lệ

journal.cli.depict.admission.entry.hosted = gặp tác vụ đã cài ở lối vào hosted

journal.cli.depict.admission.entry.mismatch = biến thể khởi chạy hoặc hành động đã cài không khớp

journal.cli.depict.admission.frame.size = kích thước khung khởi chạy không hợp lệ

journal.cli.depict.admission.grant.access = quyền truy cập hoặc loại handle khởi chạy không khớp quyền đã cấp

journal.cli.depict.admission.grant.disk = quyền đã cấp khi khởi chạy không phải tệp trên ổ đĩa

journal.cli.depict.admission.grant.duplicate = trùng handle khởi chạy hoặc loại quyền đã cấp

journal.cli.depict.admission.grant.ordinary = quyền đã cấp khi khởi chạy không phải tệp thường trên ổ đĩa

journal.cli.depict.admission.guard.duplicate = chốt kiểm tra bản cài: trùng chốt danh tính { $field }

journal.cli.depict.admission.guard.encoding = chốt kiểm tra bản cài không phải { $unicode }

journal.cli.depict.admission.guard.invalid = chốt kiểm tra bản cài: chốt danh tính { $field } không hợp lệ

journal.cli.depict.admission.guard.mismatch = bộ chốt kiểm tra khi khởi chạy khác với chốt kế thừa

journal.cli.depict.admission.guard.missing = chốt kiểm tra bản cài: thiếu trường chốt danh tính

journal.cli.depict.admission.handle.invalid = handle đã chuyển giao không hợp lệ

journal.cli.depict.admission.identity.io.local.folder = phân giải thư mục đã biết { $local_data }: { $error }

journal.cli.depict.admission.identity.io.marker.clone = nhân bản tệp đánh dấu tiếp quản: { $error }

journal.cli.depict.admission.identity.io.marker.read = đọc tệp đánh dấu tiếp quản: { $error }

journal.cli.depict.admission.identity.io.marker.stat = đọc thông tin tệp đánh dấu tiếp quản: { $error }

journal.cli.depict.admission.identity.io.namespace.read = đọc thư mục không gian tên: { $error }

journal.cli.depict.admission.identity.io.owner.open = mở thư mục của người chủ: { $error }

journal.cli.depict.admission.identity.io.record.read = đọc bản ghi danh tính: { $error }

journal.cli.depict.admission.identity.io.record.stat = đọc thông tin bản ghi danh tính: { $error }

journal.cli.depict.admission.identity.io.root = chuẩn hóa thư mục gốc: { $error }

journal.cli.depict.admission.identity.io.storage.attrs = truy vấn thuộc tính bộ lưu trữ: { $error }

journal.cli.depict.admission.identity.io.storage.file = mở tệp bộ lưu trữ: { $error }

journal.cli.depict.admission.identity.io.storage.identity = truy vấn danh tính bộ lưu trữ: { $error }

journal.cli.depict.admission.identity.io.storage.lock = khóa bộ lưu trữ danh tính: { $error }

journal.cli.depict.admission.identity.io.storage.open = mở thư mục bộ lưu trữ: { $error }

journal.cli.depict.admission.identity.local.encoding = thư mục đã biết { $local_data } không phải { $utf } hợp lệ

journal.cli.depict.admission.identity.marker.content = tệp đánh dấu tiếp quản có nội dung không hợp lệ

journal.cli.depict.admission.identity.marker.missing = bản ghi đã ghi không có tệp đánh dấu tiếp quản

journal.cli.depict.admission.identity.marker.orphan = tệp đánh dấu tiếp quản không thuộc mục nào

journal.cli.depict.admission.identity.marker.size = tệp đánh dấu tiếp quản có kích thước không hợp lệ

journal.cli.depict.admission.identity.namespace.child = mục con không gian tên không rõ

journal.cli.depict.admission.identity.owner.poisoned = trình điều phối của người chủ đã hỏng khóa

journal.cli.depict.admission.identity.path.device = không chấp nhận đường dẫn nguyên văn và đường dẫn thiết bị của { $windows }

journal.cli.depict.admission.identity.path.encoding = đường dẫn { $windows } không phải { $utf } hợp lệ

journal.cli.depict.admission.identity.path.escape = đường dẫn { $windows } thoát ra ngoài thư mục gốc tuyệt đối

journal.cli.depict.admission.identity.path.nul = đường dẫn { $windows } chứa ký tự { $nul } ở giữa

journal.cli.depict.admission.identity.path.relative = đường dẫn { $windows } phải đầy đủ

journal.cli.depict.admission.identity.path.server = đường dẫn { $unc } của { $windows } không có máy chủ

journal.cli.depict.admission.identity.path.share = đường dẫn { $unc } của { $windows } không có tên chia sẻ

journal.cli.depict.admission.identity.path.size = đường dẫn vượt quá { $limit } byte

journal.cli.depict.admission.identity.prepared = đã chuẩn bị bản ghi danh tính bản cài

journal.cli.depict.admission.identity.record.missing = thiếu bản ghi không gian tên

journal.cli.depict.admission.identity.record.size = bản ghi danh tính vượt quá giới hạn

journal.cli.depict.admission.identity.root.mismatch = bản ghi không gắn với thư mục gốc đã yêu cầu

journal.cli.depict.admission.identity.storage.directory = đường dẫn bộ lưu trữ không phải thư mục

journal.cli.depict.admission.identity.storage.file = đường dẫn bộ lưu trữ không phải tệp thường

journal.cli.depict.admission.identity.storage.reparse = đường dẫn bộ lưu trữ là điểm phân tích lại (reparse point)

journal.cli.depict.admission.identity.tombstoned = bản ghi danh tính bản cài đã đánh dấu xóa

journal.cli.depict.admission.nonce = nonce điểm cuối khởi chạy không hợp lệ

journal.cli.depict.admission.obsolete = tệp đánh dấu khởi chạy { $windows } đã cũ

journal.cli.depict.admission.offer.mismatch = nguồn gốc đề nghị khởi chạy không khớp

journal.cli.depict.admission.parent.mismatch = máy chủ khởi chạy không phải đúng tiến trình cha trực tiếp

journal.cli.depict.admission.parent.provenance = nguồn gốc khởi chạy của tiến trình cha không hợp lệ

journal.cli.depict.admission.peer.unverified = không xác minh được tiến trình đầu kia của pipe khởi chạy đang chạy

journal.cli.depict.admission.process.creation = không lấy được thời điểm tạo { $filetime } của tiến trình { $windows } hiện tại

journal.cli.depict.admission.process.signaled = tiến trình { $windows } hiện tại đã kết thúc

journal.cli.depict.admission.provenance = nguồn gốc khởi chạy không hợp lệ

journal.cli.depict.admission.record.ascii = bản ghi danh tính không phải { $ascii }

journal.cli.depict.admission.record.checksum = mã kiểm tra bản ghi danh tính không khớp

journal.cli.depict.admission.record.field = trường { $field } của bản ghi danh tính không hợp lệ

journal.cli.depict.admission.record.lines = bản ghi danh tính không có đúng tám dòng { $linefeed }

journal.cli.depict.admission.record.size = bản ghi danh tính vượt quá { $size }

journal.cli.depict.admission.root.missing = tệp chạy của lần khởi chạy không có thư mục gốc bản cài

journal.cli.depict.admission.server.mismatch = danh tính máy chủ pipe khởi chạy không khớp

journal.cli.depict.admission.snapshot.absent = tiến trình hiện tại không có trong bản chụp của tiến trình cha

journal.cli.depict.admission.task.provenance = nguồn gốc tác vụ đã cài không hợp lệ

journal.cli.depict.admission.wait.complete = không chờ được { $io } khi khởi chạy: { $error }; đã hủy { $io } xong

journal.cli.depict.admission.wait.deadline.complete = đã hết hạn chờ khởi chạy; đã hủy { $io } xong

journal.cli.depict.admission.wait.deadline.incomplete = đã hết hạn chờ khởi chạy; bước dọn dẹp { $io } chưa xong và được giữ lại

journal.cli.depict.admission.wait.incomplete = không chờ được { $io } khi khởi chạy: { $error }; bước dọn dẹp { $io } chưa xong và được giữ lại

journal.cli.depict.detection.unavailable = nhận diện đối tượng không có sẵn. chạy `{ $command }` để kiểm tra hoặc sửa tệp { $engine }.

journal.cli.depict.detection.unavailable.windows = nhận diện đối tượng không có sẵn. sửa hoặc cài lại nhật ký của bạn.

journal.cli.depict.help = cách dùng: { $syntax }

journal.cli.depict.input.kind = không phải hình ảnh: { $path }. không có gì thay đổi. chọn một tệp hình ảnh.

journal.cli.depict.metadata.invalid = depict gốc: { $format } của { $variable } không hợp lệ

journal.cli.describe.cancelled = đã hủy mô tả

journal.cli.describe.decode.failed = không giải mã được video: { $path }

journal.cli.describe.deferred = đã để việc mô tả lại sau

journal.cli.describe.deferred.reason = đã để việc mô tả lại sau: { $reason }

journal.cli.describe.faces.skipped = đã bỏ qua bổ sung dữ liệu khuôn mặt: { $kind }

journal.cli.describe.file.encoding = đường dẫn video phải có tên tệp { $encoding }

journal.cli.describe.input.kind = không phải bản ghi màn hình hay hình ảnh: { $path }. không có gì thay đổi. chọn một tệp video hoặc hình ảnh.

journal.cli.describe.output.encode = không mã hóa được đầu ra: { $error }

journal.cli.describe.output.write = không ghi được đầu ra: { $error }

journal.cli.describe.path.config = không đọc được đường dẫn nhật ký: { $reason }

journal.cli.describe.path.home = không phân giải được thư mục chính: { $reason }

journal.cli.describe.pipeline.flat.bound = tên thư mục gắn đã tồn tại và không phải thư mục

journal.cli.describe.pipeline.flat.create.flat.directory.child = không tạo được mục con thư mục phẳng cho { $path }: { $detail }

journal.cli.describe.pipeline.flat.normal = tên phải là một thành phần thường

journal.cli.describe.pipeline.flat.read.flat.directory.identity = không đọc được danh tính thư mục phẳng cho { $path }: { $detail }

journal.cli.describe.pipeline.flat.relative = đường dẫn phải là chuỗi không rỗng gồm các thành phần thường có thể dùng chéo nền tảng

journal.cli.describe.pipeline.flat.revalidate.flat.directory = không kiểm tra hợp lệ lại được thư mục phẳng cho { $path }: { $detail }

journal.cli.describe.pipeline.flat.stat.flat.directory.descendant = không đọc được thông tin mục cấp dưới của thư mục phẳng cho { $path }: { $detail }

journal.cli.describe.pipeline.flat.stat.opened.flat.directory.descendant = không đọc được thông tin mục cấp dưới đã mở của thư mục phẳng cho { $path }: { $detail }

journal.cli.describe.pipeline.flat.utf8 = tên không phải văn bản { $encoding } hợp lệ

journal.cli.describe.pipeline.frames.failed = không thực hiện được yêu cầu mô tả khung hình nào

journal.cli.describe.pipeline.install.observe.installed.destination.after.move = { $path }: ghi nhận đích đã cài sau khi chuyển: { $detail }

journal.cli.describe.pipeline.install.reconcile.install.after.failed.move = { $path }: đối chiếu bản cài sau khi không chuyển được: { $detail }

journal.cli.describe.pipeline.install.revalidate.install.paths.after.move = { $path }: kiểm tra hợp lệ lại đường dẫn bản cài sau khi chuyển: { $detail }

journal.cli.describe.pipeline.jobs = { $flag } phải là số dương

journal.cli.describe.pipeline.merge.frame = thiếu khung hình gộp

journal.cli.describe.pipeline.metadata.object = { $segment_meta } phải là một đối tượng

journal.cli.describe.pipeline.ocr.coverage = phạm vi { $ocr } màn hình chưa đầy đủ; log chẩn đoán khung hình nội bộ có ghi nhận khoảng trống

journal.cli.describe.pipeline.ocr.publication = không đặt được { $ocr } màn hình vào vị trí: { $kind }

journal.cli.describe.pipeline.ocr.retire = không ngừng dùng được bản tổng hợp cũ của { $ocr } màn hình: { $kind }

journal.cli.describe.pipeline.parent = video không có thư mục cha

journal.cli.describe.pipeline.progress = cửa sổ khung hình mô tả không có tiến triển

journal.cli.describe.pipeline.publish.anchor.is.not.a.mount.manager.volume.guid.path = điểm neo không phải đường dẫn { $guid } ổ đĩa { $manager }

journal.cli.describe.pipeline.publish.changed = bản đã chuẩn bị để đặt vào vị trí đã thay đổi

journal.cli.describe.pipeline.publish.component = phần cuối đường dẫn đặt vào vị trí không phải thành phần đơn giản

journal.cli.describe.pipeline.publish.current.directory.is.not.valid.utf = thư mục hiện tại không phải { $encoding } hợp lệ

journal.cli.describe.pipeline.publish.destination = đích đặt vào vị trí không phải tệp đơn giản

journal.cli.describe.pipeline.publish.destination.already.identifies.the.source.file = đích đã trỏ tới cùng tệp nguồn

journal.cli.describe.pipeline.publish.destination.changed.during.publication = đích đã thay đổi trong lúc đặt vào vị trí

journal.cli.describe.pipeline.publish.destination.has.no.normal.name = đích không có tên thường

journal.cli.describe.pipeline.publish.destination.is.a.reparse.point = đích là điểm phân tích lại (reparse point)

journal.cli.describe.pipeline.publish.destination.is.not.a.regular.file = đích không phải tệp thường

journal.cli.describe.pipeline.publish.identity = danh tính của bản đã chuẩn bị để đặt vào vị trí đã thay đổi

journal.cli.describe.pipeline.publish.identity.value.out.of.range = giá trị danh tính nằm ngoài khoảng cho phép

journal.cli.describe.pipeline.publish.install.publication.exhausted = hết lượt đặt bản cài vào vị trí

journal.cli.describe.pipeline.publish.leaf = thiếu phần cuối đường dẫn đặt vào vị trí

journal.cli.describe.pipeline.publish.mode.exceeds.o = chế độ vượt quá { $octal }

journal.cli.describe.pipeline.publish.move.spelling.contains.an.interior.nul = cách viết khi chuyển chứa ký tự { $nul } ở giữa

journal.cli.describe.pipeline.publish.parent = thiếu thư mục cha đặt vào vị trí

journal.cli.describe.pipeline.publish.path = { $path }: { $detail }

journal.cli.describe.pipeline.publish.publication.path.is.not.valid.utf = đường dẫn đặt vào vị trí không phải { $encoding } hợp lệ

journal.cli.describe.pipeline.publish.published.destination.identity.does.not.match.the.live.source = danh tính đích đã đặt vào vị trí không khớp nguồn hiện tại

journal.cli.describe.pipeline.publish.published.destination.is.not.a.regular.file = đích đã đặt vào vị trí không phải tệp thường

journal.cli.describe.pipeline.publish.published.destination.name.is.absent = thiếu tên đích đã đặt vào vị trí

journal.cli.describe.pipeline.publish.source.and.destination.are.on.different.volumes = nguồn và đích nằm trên các ổ đĩa khác nhau

journal.cli.describe.pipeline.publish.source.and.destination.name.the.same.file = nguồn và đích trỏ tới cùng một tệp

journal.cli.describe.pipeline.publish.source.has.no.normal.name = nguồn không có tên thường

journal.cli.describe.pipeline.publish.source.identity.changed.before.publication = danh tính nguồn đã thay đổi trước khi đặt vào vị trí

journal.cli.describe.pipeline.publish.source.identity.is.negative = danh tính nguồn là số âm

journal.cli.describe.pipeline.publish.source.name.changed.before.publication = tên nguồn đã thay đổi trước khi đặt vào vị trí

journal.cli.describe.pipeline.publish.source.name.is.absent.before.publication = thiếu tên nguồn trước khi đặt vào vị trí

journal.cli.describe.pipeline.publish.sync = không đồng bộ được thư mục cha của bản mô tả: { $error }

journal.cli.describe.pipeline.publish.uncertain = { $path }: { $operation }: { $detail }

journal.cli.describe.pipeline.reappear = khung hình mô tả { $frame } không xuất hiện lại với cùng dấu thời gian

journal.cli.describe.pipeline.record.parent.changed = thư mục cha của chữ trên màn hình đã thay đổi

journal.cli.describe.pipeline.record.parent.plain = thư mục cha của chữ trên màn hình không phải thư mục đơn giản

journal.cli.describe.pipeline.reopen = bước mô tả không mở lại được video để tạo dữ liệu khung hình

journal.cli.describe.pipeline.resize = không đổi được kích thước khung hình phân loại

journal.cli.describe.pipeline.response.id = phản hồi phiên thiếu id

journal.cli.describe.pipeline.response.unmatched = phản hồi không khớp yêu cầu

journal.cli.describe.pipeline.retry.binding = liên kết khung hình thử lại { $ocr } đã thay đổi

journal.cli.describe.pipeline.retry.evidence.missing = thiếu bằng chứng thử lại

journal.cli.describe.pipeline.retry.handler = trình xử lý lỗi gốc đã thay đổi

journal.cli.describe.pipeline.retry.id = danh tính thử lại gốc không phải { $encoding }

journal.cli.describe.pipeline.retry.incomplete = lần thử lại { $ocr } chưa đến khung hình đủ điều kiện cuối cùng

journal.cli.describe.pipeline.retry.input.changed = đầu vào thử lại đã thay đổi trong lúc đọc

journal.cli.describe.pipeline.retry.input.regular = đầu vào thử lại không phải tệp thường

journal.cli.describe.pipeline.retry.io.allocate = không cấp phát được khu vực chuẩn bị

journal.cli.describe.pipeline.retry.io.dest.namespace = không gian tên đích đã thay đổi trước khi đặt vào vị trí

journal.cli.describe.pipeline.retry.io.file.kind = mục không phải tệp thường

journal.cli.describe.pipeline.retry.io.file.reparse = mục là điểm phân tích lại (reparse point)

journal.cli.describe.pipeline.retry.io.fsync = fsync thư mục cha chạy kém cho { $path }: { $error }

journal.cli.describe.pipeline.retry.io.parent.identity = danh tính thư mục cha đã gắn đã thay đổi trước khi đặt vào vị trí

journal.cli.describe.pipeline.retry.io.parent.kind = thư mục cha không phải thư mục thật

journal.cli.describe.pipeline.retry.io.parent.rename = tên đường dẫn thư mục cha đã thay đổi trước khi đặt vào vị trí

journal.cli.describe.pipeline.retry.io.parent.reparse = thư mục cha là điểm phân tích lại (reparse point)

journal.cli.describe.pipeline.retry.io.prepare = danh tính khu vực chuẩn bị đã thay đổi trong lúc chuẩn bị

journal.cli.describe.pipeline.retry.io.stage.identity = danh tính khu vực chuẩn bị đã thay đổi trước khi đặt vào vị trí

journal.cli.describe.pipeline.retry.io.stage.namespace = không gian tên khu vực chuẩn bị đã thay đổi trước khi đặt vào vị trí

journal.cli.describe.pipeline.retry.io.tmp = không cấp phát được tệp tạm duy nhất

journal.cli.describe.pipeline.retry.journal = nhật ký thử lại gốc không khớp

journal.cli.describe.pipeline.retry.open = không mở lại được video để thử lại { $ocr }

journal.cli.describe.pipeline.retry.permission.changed = quyền thử lại gốc đã thay đổi

journal.cli.describe.pipeline.retry.permission.missing = thiếu quyền thử lại gốc

journal.cli.describe.pipeline.root.canonicalize.journal.root = chuẩn hóa thư mục gốc của nhật ký: { $detail }

journal.cli.describe.pipeline.root.cloud.files.sync.root.status.could.not.be.verified = không xác minh được trạng thái thư mục gốc đồng bộ { $cloud_files }

journal.cli.describe.pipeline.root.filesystem.is.not.ntfs.or.refs = hệ thống tệp không phải { $ntfs } hoặc { $refs }

journal.cli.describe.pipeline.root.filesystem.type.could.not.be.verified = không xác minh được loại hệ thống tệp

journal.cli.describe.pipeline.root.journal.root.contains.a.reparse.point = thư mục gốc của nhật ký chứa điểm phân tích lại (reparse point)

journal.cli.describe.pipeline.root.journal.root.contains.an.interior.nul = thư mục gốc của nhật ký chứa ký tự { $nul } ở giữa

journal.cli.describe.pipeline.root.journal.root.has.an.invalid.portable.name = thư mục gốc của nhật ký có tên dùng chéo nền tảng không hợp lệ

journal.cli.describe.pipeline.root.journal.root.is.a.cloud.files.sync.root = thư mục gốc của nhật ký là thư mục gốc đồng bộ { $cloud_files }

journal.cli.describe.pipeline.root.journal.root.is.a.reparse.point = thư mục gốc của nhật ký là điểm phân tích lại (reparse point)

journal.cli.describe.pipeline.root.journal.root.is.on.a.non.local.volume = thư mục gốc của nhật ký nằm trên ổ đĩa không cục bộ

journal.cli.describe.pipeline.root.journal.root.is.on.a.ram.disk = thư mục gốc của nhật ký nằm trên ổ đĩa { $ram }

journal.cli.describe.pipeline.root.journal.root.is.on.removable.or.optical.media = thư mục gốc của nhật ký nằm trên thiết bị lưu trữ rời hoặc đĩa quang

journal.cli.describe.pipeline.root.journal.root.must.be.lexically.canonical = thư mục gốc của nhật ký phải có dạng chuẩn theo chuỗi đường dẫn

journal.cli.describe.pipeline.root.journal.root.must.use.a.fully.qualified.drive.path = thư mục gốc của nhật ký phải dùng đường dẫn ổ đĩa đầy đủ

journal.cli.describe.pipeline.root.journal.root.volume.type.is.unknown = không rõ loại ổ đĩa chứa thư mục gốc của nhật ký

journal.cli.describe.pipeline.root.open.filesystem.root = mở thư mục gốc hệ thống tệp: { $detail }

journal.cli.describe.pipeline.root.open.journal.directory = mở thư mục nhật ký: { $detail }

journal.cli.describe.pipeline.root.open.journal.root = mở thư mục gốc của nhật ký: { $detail }

journal.cli.describe.pipeline.root.open.journal.root.ancestor = mở thư mục cấp cha của thư mục gốc của nhật ký: { $detail }

journal.cli.describe.pipeline.root.open.journal.root.namespace.watch = mở trình cập nhật không gian tên của thư mục gốc của nhật ký: { $detail }

journal.cli.describe.pipeline.root.open.verified.drive.root = mở thư mục gốc ổ đĩa đã xác minh: { $detail }

journal.cli.describe.pipeline.root.open.verified.journal.root = mở thư mục gốc của nhật ký đã xác minh: { $detail }

journal.cli.describe.pipeline.root.query.journal.root.ancestor.attributes = truy vấn thuộc tính cấp cha của thư mục gốc của nhật ký: { $detail }

journal.cli.describe.pipeline.root.query.journal.root.attributes = truy vấn thuộc tính thư mục gốc của nhật ký: { $detail }

journal.cli.describe.pipeline.root.query.journal.root.drive.type = truy vấn loại ổ đĩa thư mục gốc của nhật ký: { $detail }

journal.cli.describe.pipeline.root.query.journal.root.identity = truy vấn danh tính thư mục gốc của nhật ký: { $detail }

journal.cli.describe.pipeline.root.query.journal.root.namespace.watch.attributes = truy vấn thuộc tính mục cập nhật không gian tên của thư mục gốc nhật ký: { $detail }

journal.cli.describe.pipeline.root.query.journal.root.namespace.watch.identity = truy vấn danh tính mục cập nhật không gian tên của thư mục gốc nhật ký: { $detail }

journal.cli.describe.pipeline.root.query.retained.journal.root.attributes = truy vấn thuộc tính thư mục gốc nhật ký đã giữ lại: { $detail }

journal.cli.describe.pipeline.root.query.retained.journal.root.identity = truy vấn danh tính thư mục gốc nhật ký đã giữ lại: { $detail }

journal.cli.describe.pipeline.root.query.verified.drive.root.attributes = truy vấn thuộc tính thư mục gốc ổ đĩa đã xác minh: { $detail }

journal.cli.describe.pipeline.root.query.verified.drive.root.identity = truy vấn danh tính thư mục gốc ổ đĩa đã xác minh: { $detail }

journal.cli.describe.pipeline.root.query.verified.journal.root.attributes = truy vấn thuộc tính thư mục gốc nhật ký đã xác minh: { $detail }

journal.cli.describe.pipeline.root.query.verified.journal.root.identity = truy vấn danh tính thư mục gốc nhật ký đã xác minh: { $detail }

journal.cli.describe.pipeline.root.read.source.file.identity = đọc danh tính tệp nguồn: { $detail }

journal.cli.describe.pipeline.root.restat.acquired.journal.root = đọc lại thông tin thư mục gốc nhật ký đã lấy: { $detail }

journal.cli.describe.pipeline.root.stat.acquired.journal.root = đọc thông tin thư mục gốc nhật ký đã lấy: { $detail }

journal.cli.describe.pipeline.root.stat.canonical.root.component = đọc thông tin thành phần chuẩn của thư mục gốc: { $detail }

journal.cli.describe.pipeline.root.stat.opened.canonical.root.component = đọc thông tin thành phần chuẩn đã mở của thư mục gốc: { $detail }

journal.cli.describe.pipeline.root.stat.opened.filesystem.root = đọc thông tin thư mục gốc hệ thống tệp đã mở: { $detail }

journal.cli.describe.pipeline.row.frame = dòng mô tả thiếu { $frame_key }

journal.cli.describe.pipeline.source.bytes = các byte nguồn { $ocr } đã thay đổi

journal.cli.describe.pipeline.source.changed = nguồn { $ocr } đã thay đổi trước khi đặt vào vị trí

journal.cli.describe.pipeline.source.identity = danh tính nguồn { $ocr } đã thay đổi

journal.cli.describe.pipeline.source.open = nguồn { $ocr } đã thay đổi trong lúc mở

journal.cli.describe.pipeline.source.plain = nguồn { $ocr } không phải tệp đơn giản

journal.cli.describe.pipeline.temp = không cấp phát được tệp tạm để mô tả

journal.cli.describe.pipeline.timestamp = khung hình mô tả { $frame } thiếu dấu thời gian

journal.cli.describe.pipeline.windows.cleanup = { $detail }; không gỡ được khu vực chuẩn bị { $stage }: { $error }

journal.cli.describe.pipeline.windows.name.alternate.data.stream = tên chứa dấu hai chấm

journal.cli.describe.pipeline.windows.name.control = tên chứa ký tự điều khiển

journal.cli.describe.pipeline.windows.name.dot.component = "." và ".." không phải tên hợp lệ

journal.cli.describe.pipeline.windows.name.empty = tên rỗng

journal.cli.describe.pipeline.windows.name.forbidden.character = tên chứa ký tự { $windows } không cho phép

journal.cli.describe.pipeline.windows.name.reserved.device = tên được { $windows } dành riêng

journal.cli.describe.pipeline.windows.name.root.or.prefix = tên phải là một thành phần tương đối duy nhất

journal.cli.describe.pipeline.windows.name.separator = tên chứa dấu phân cách đường dẫn

journal.cli.describe.pipeline.windows.name.too.long = tên dài hơn { $length_limit } byte { $encoding }

journal.cli.describe.pipeline.windows.name.trailing.dot.or.space = tên kết thúc bằng dấu chấm hoặc dấu cách

journal.cli.describe.pipeline.windows.path.already.exists = thư mục cấp cha "{ $component }" của đường dẫn đặt vào vị trí đã xuất hiện trong lúc thao tác chỉ tạo mới

journal.cli.describe.pipeline.windows.path.classify.install.source = phân loại nguồn cài: { $detail }

journal.cli.describe.pipeline.windows.path.component = thành phần đường dẫn đặt vào vị trí không dùng chéo nền tảng được: { $detail }

journal.cli.describe.pipeline.windows.path.create.publication.path.ancestor = tạo thư mục cấp cha của đường dẫn đặt vào vị trí: { $detail }

journal.cli.describe.pipeline.windows.path.dot.component = đường dẫn đặt vào vị trí chứa "." hoặc ".."

journal.cli.describe.pipeline.windows.path.drive.relative = đường dẫn đặt vào vị trí tương đối theo ổ đĩa

journal.cli.describe.pipeline.windows.path.empty = đường dẫn đặt vào vị trí rỗng

journal.cli.describe.pipeline.windows.path.identity.changed = danh tính đường dẫn đặt vào vị trí đã thay đổi tại cấp được giữ lại { $level }

journal.cli.describe.pipeline.windows.path.identity.mismatch = danh tính thư mục cấp cha "{ $component }" của đường dẫn đặt vào vị trí đã thay đổi giữa lúc tạo và mở lại

journal.cli.describe.pipeline.windows.path.interior.nul = đường dẫn đặt vào vị trí chứa ký tự { $nul } ở giữa

journal.cli.describe.pipeline.windows.path.missing = thành phần "{ $component }" của đường dẫn đặt vào vị trí không tồn tại

journal.cli.describe.pipeline.windows.path.move.spelling.diverged = cách viết khi chuyển của đường dẫn đặt vào vị trí không còn trỏ tới thư mục cha cuối cùng

journal.cli.describe.pipeline.windows.path.not.directory = thư mục cấp cha "{ $component }" của đường dẫn đặt vào vị trí không phải thư mục

journal.cli.describe.pipeline.windows.path.not.regular.file = phần cuối "{ $component }" của đường dẫn đặt vào vị trí không phải tệp thường

journal.cli.describe.pipeline.windows.path.open.install.source = mở nguồn cài: { $detail }

journal.cli.describe.pipeline.windows.path.open.publication.path.ancestor = mở thư mục cấp cha của đường dẫn đặt vào vị trí: { $detail }

journal.cli.describe.pipeline.windows.path.open.publication.path.anchor = mở điểm neo đường dẫn đặt vào vị trí: { $detail }

journal.cli.describe.pipeline.windows.path.open.publication.path.move.spelling = mở cách viết khi chuyển đường dẫn đặt vào vị trí: { $detail }

journal.cli.describe.pipeline.windows.path.path.too.long = đường dẫn đặt vào vị trí vượt quá giới hạn độ dài mở rộng

journal.cli.describe.pipeline.windows.path.query.install.path.attributes = truy vấn thuộc tính đường dẫn cài: { $detail }

journal.cli.describe.pipeline.windows.path.query.install.source.identity = truy vấn danh tính nguồn cài: { $detail }

journal.cli.describe.pipeline.windows.path.query.publication.path.attributes = truy vấn thuộc tính đường dẫn đặt vào vị trí: { $detail }

journal.cli.describe.pipeline.windows.path.query.publication.path.identity = truy vấn danh tính đường dẫn đặt vào vị trí: { $detail }

journal.cli.describe.pipeline.windows.path.reopen.publication.path.ancestor = mở lại thư mục cấp cha của đường dẫn đặt vào vị trí: { $detail }

journal.cli.describe.pipeline.windows.path.reparse.point = thư mục cấp cha "{ $component }" của đường dẫn đặt vào vị trí là điểm phân tích lại (reparse point)

journal.cli.describe.pipeline.windows.path.resolve.publication.path.current.directory = phân giải thư mục hiện tại của đường dẫn đặt vào vị trí: { $detail }

journal.cli.describe.pipeline.windows.path.revalidate.install.source.after.classification = kiểm tra hợp lệ lại nguồn cài sau khi phân loại: { $detail }

journal.cli.describe.pipeline.windows.path.root.only = đường dẫn đặt vào vị trí chỉ là gốc ổ đĩa không có đích

journal.cli.describe.pipeline.windows.path.rooted.without.drive = đường dẫn đặt vào vị trí bắt đầu từ gốc nhưng không có ổ đĩa

journal.cli.describe.pipeline.windows.path.unc.or.device.prefix = đường dẫn đặt vào vị trí có tiền tố { $unc } hoặc thiết bị

journal.cli.describe.pipeline.windows.path.unstable = đường dẫn đặt vào vị trí không có { $guid } ổ đĩa { $manager }: { $detail }

journal.cli.describe.pipeline.withdraw = không chuẩn bị được bước gỡ { $ocr } màn hình: { $detail }

journal.cli.describe.settings.finite = { $setting } phải là số hữu hạn

journal.cli.describe.settings.importance = { $setting } phải là { $ignore }, { $low }, { $normal } hoặc { $high }

journal.cli.describe.settings.object = { $setting } phải là đối tượng

journal.cli.describe.settings.string = { $setting } phải là chuỗi

journal.cli.describe.settings.strings = { $setting } phải là mảng chuỗi

journal.cli.describe.settings.uint = { $setting } phải là số nguyên không dấu 32 bit

journal.cli.describe.stored.error.empty = phản hồi markdown rỗng cho { $category }

journal.cli.describe.stored.error.incomplete = bước trích xuất chưa bao giờ hoàn tất

journal.cli.describe.stored.error.invalid = phản hồi { $format } không hợp lệ

journal.cli.describe.stored.error.invalid.category = phản hồi { $format } không hợp lệ cho { $category }: { $error }

journal.cli.describe.stored.error.resize = không đổi được kích thước khung hình trích xuất

journal.cli.describe.stored.error.schema = { $category } không qua được bước kiểm tra hợp lệ theo lược đồ

journal.cli.describe.stored.error.schema.detail = { $category } không qua được bước kiểm tra hợp lệ theo lược đồ: { $errors }

journal.cli.describe.stored.error.truncated = phản hồi markdown bị cắt bớt cho { $category }

journal.cli.describe.stored.note.bounded = [{ $mark }: đầu ra trích xuất được giới hạn trước khi đưa vào nhật ký, độ dài bất thường đã được lọc và cắt bớt]

journal.cli.describe.stored.note.ocr = văn bản được nhận dạng từ màn hình của bạn. có thể có lỗi nhận dạng. nội dung này cho biết điều đã hiển thị, không phải điều bạn đã đọc, gõ hay làm. che mật khẩu và bí mật khác chỉ là cố gắng hết sức, không bảo đảm; những gì bạn bỏ qua trong phần mô tả màn hình không bị gỡ khỏi văn bản này.

journal.cli.describe.stored.ocr.heading = { $clock } · { $category }

journal.cli.describe.usage.argument.unknown = cách dùng: { $syntax }{ $line_break }{ $command }: lỗi: đối số không rõ: { $argument }

journal.cli.describe.usage.backfill.arguments = cách dùng: { $syntax }{ $line_break }{ $command }: lỗi: xử lý bù khuôn mặt cần { $arguments }

journal.cli.describe.usage.backfill.budget = cách dùng: { $syntax }{ $line_break }{ $command }: lỗi: hạn mức xử lý bù khuôn mặt nằm ngoài khoảng cho phép

journal.cli.describe.usage.backfill.desktop = cách dùng: { $syntax }{ $line_break }{ $command }: lỗi: xử lý bù khuôn mặt chỉ có trên nhật ký ở máy tính

journal.cli.describe.usage.describe.repeated = cách dùng: { $syntax }{ $line_break }{ $command }: lỗi: { $describe_flag } được truyền nhiều hơn một lần

journal.cli.describe.usage.file.extra = cách dùng: { $syntax }{ $line_break }{ $command }: lỗi: chỉ truyền được một đường dẫn video

journal.cli.describe.usage.file.required = cách dùng: { $syntax }{ $line_break }{ $command }: lỗi: thiếu đối số bắt buộc: { $file }

journal.cli.describe.usage.frames.repeated = cách dùng: { $syntax }{ $line_break }{ $command }: lỗi: { $frames_only_flag } được truyền nhiều hơn một lần

journal.cli.describe.usage.help = cách dùng: { $syntax }

journal.cli.describe.usage.help.extra = cách dùng: { $syntax }{ $line_break }{ $command }: lỗi: { $help_flag } không nhận đối số khác

journal.cli.describe.usage.jobs.positive = cách dùng: { $syntax }{ $line_break }{ $command }: lỗi: { $jobs_flag } cần số nguyên dương

journal.cli.describe.usage.jobs.repeated = cách dùng: { $syntax }{ $line_break }{ $command }: lỗi: { $jobs_flag } được truyền nhiều hơn một lần

journal.cli.describe.usage.journal.path = cách dùng: { $syntax }{ $line_break }{ $command }: lỗi: { $journal_flag } cần đường dẫn

journal.cli.describe.usage.journal.repeated = cách dùng: { $syntax }{ $line_break }{ $command }: lỗi: { $journal_flag } được truyền nhiều hơn một lần

journal.cli.describe.usage.mode.required = cách dùng: { $syntax }{ $line_break }{ $command }: lỗi: cần đúng một trong hai cờ { $frames_only_flag } hoặc { $describe_flag }

journal.cli.describe.usage.redo.mode = cách dùng: { $syntax }{ $line_break }{ $command }: lỗi: { $redo_flag } cần { $describe_flag }

journal.cli.describe.usage.redo.repeated = cách dùng: { $syntax }{ $line_break }{ $command }: lỗi: { $redo_flag } được truyền nhiều hơn một lần

journal.cli.describe.usage.registry.extra = cách dùng: { $syntax }{ $line_break }{ $command }: lỗi: { $category_registry_flag } không nhận đối số khác

journal.cli.describe.usage.version.extra = cách dùng: { $syntax }{ $line_break }{ $command }: lỗi: { $version_flag } không nhận đối số khác

journal.cli.host.arguments.invalid = { $command }: lỗi: đối số không hợp lệ

journal.cli.host.backfill.facet.ids.help = cách dùng: { $syntax }{ $line_break }{ $line_break }xử lý bù các mã định danh { $term } bị thiếu trên mọi khai báo khía cạnh.{ $line_break }{ $line_break }tùy chọn:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }hiện trợ giúp này rồi thoát{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_4 }ghi các mã định danh khía cạnh đã xử lý bù xuống đĩa (mặc định là chạy thử){ $line_break }

journal.cli.host.backfill.facet.ids.solstone.journal.backfill.facet.ids.error = { $command_solstone_journal_backfill_facet_ids }: lỗi: { $error }

journal.cli.host.backfill.facet.ids.usage = cách dùng: { $syntax }{ $line_break }

journal.cli.host.backfill.facets.applied = { $scanned_quantity ->
    *[other] { $backfilled_quantity ->
        *[other] đã kiểm tra { $scanned } khía cạnh; đã xử lý bù mã định danh cho { $backfilled } khía cạnh.
    }
}

journal.cli.host.backfill.facets.dry = { $scanned_quantity ->
    *[other] { $backfilled_quantity ->
        *[other] chạy thử: đã kiểm tra { $scanned } khía cạnh; { $backfilled } khía cạnh cần mã định danh (truyền { $literal_commit } để áp dụng).
    }
}

journal.cli.host.check.help = cách dùng: { $syntax }{ $line_break }{ $line_break }đánh giá mức sẵn sàng cho các mô hình đi kèm chạy trên máy của nhật ký.{ $line_break }{ $line_break }tùy chọn:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }hiện trợ giúp này rồi thoát{ $line_break }{ $spaces_2 }{ $option_5 }{ $spaces_6 }xuất kết quả sẵn sàng dạng { $term } cho tác nhân AI{ $line_break }

journal.cli.host.check.usage = cách dùng: { $syntax }{ $line_break }

journal.cli.host.config.admit.rewrite.identity.admission = solstone journal config: từ chối chấp nhận danh tính: { $error }

journal.cli.host.config.admit.rewrite.identity.owner = solstone journal config: không dùng được thư mục chính của bạn: { $error }

journal.cli.host.config.admit.rewrite.identity.root = solstone journal config: từ chối thư mục gốc danh tính: { $error }

journal.cli.host.config.admit.rewrite.path = solstone journal config: từ chối đường dẫn nhật ký: { $error }

journal.cli.host.config.corrupt.settings.file.at.path.couldn = không đọc được tệp cài đặt tại { $path }. cài đặt của bạn không thay đổi. sửa tệp hoặc khôi phục { $literal_1 } từ bản sao lưu rồi thử lại.

journal.cli.host.config.cross.filesystem.cannot.move.across.filesystems.filesystem = solstone journal config: từ chối: không chuyển qua hệ thống tệp khác được (mã hệ thống tệp { $source_device } và { $target_device }); dừng nhật ký của bạn bằng "{ $literal_1 }", sao chép thư mục nhật ký sang đường dẫn mới, dùng { $literal_3 } rồi khởi động lại bằng "{ $literal_2 }"

journal.cli.host.config.decide.move.requires.not.active.target = solstone journal config: từ chối: { $literal_3 } cần đích không hoạt động; hiện tại là { $current_state } và đích là { $target_state }; cờ hợp lệ: { $literal_1 }, { $literal_2 }

journal.cli.host.config.execute.already.set.path = solstone journal config: nhật ký đã đặt tại { $path }

journal.cli.host.config.execute.before.mutation = solstone journal config: từ chối trước khi thay đổi: { $error }

journal.cli.host.config.execute.warning.force.bypasses.confirmation.and = solstone journal config: cảnh báo: { $literal_1 } bỏ qua bước xác nhận và kiểm tra hoạt động của đích

journal.cli.host.config.existing.target.move.target.already.exists.path = solstone journal config: từ chối: đích chuyển đã tồn tại: { $path }

journal.cli.host.config.help = cách dùng: { $syntax }{ $line_break }{ $spaces_7 }{ $syntax_4 }{ $line_break }{ $line_break }đối số theo vị trí:{ $line_break }{ $spaces_2 }{ $choices }{ $line_break }{ $spaces_4 }{ $subcommand }{ $spaces_10 }hiện đường dẫn và nguồn nhật ký đã cấu hình{ $line_break }{ $spaces_4 }{ $subcommand_10 }{ $spaces_2 }thay đổi đường dẫn nhật ký dùng cho bản cài này{ $line_break }

journal.cli.host.config.identity.root.from.current.executable = solstone journal config: { $error }

journal.cli.host.config.journal.path.contains.shell.active.character = solstone journal config: từ chối: đường dẫn nhật ký chứa ký tự đặc biệt của shell: { $path }

journal.cli.host.config.journal.path.source.tree.fallback.path = solstone journal config: từ chối: { $path } là đường dẫn dự phòng của cây mã nguồn nhưng đây không phải bản mã nguồn

journal.cli.host.config.maybe.restart.current.service.could.not.restart.service.at = không khởi động lại được dịch vụ tại thư mục nhật ký ban đầu

journal.cli.host.config.missing.current.move.source.does.not.exist = solstone journal config: từ chối: nguồn chuyển không tồn tại: { $path }

journal.cli.host.config.missing.parent.move.target.parent.does.not = solstone journal config: từ chối: thư mục cha của đích chuyển không tồn tại: { $directory }

journal.cli.host.config.overlap = solstone journal config: bị từ chối: { $target } chồng lấn với thư mục nhật ký hiện tại { $current }

journal.cli.host.config.plan.action.action = hành động: { $action }

journal.cli.host.config.plan.current.left.intact.re.adopt = giữ nguyên nhật ký hiện tại. để tiếp quản lại sau: { $literal_1 } { $path } { $literal_2 } { $literal_3 }

journal.cli.host.config.plan.current.path.state = hiện tại: { $path } ({ $state })

journal.cli.host.config.plan.dry.run.yes.nothing.will = chạy thử: có; sẽ không thay đổi gì

journal.cli.host.config.plan.filesystem.different.devices = hệ thống tệp: khác thiết bị

journal.cli.host.config.plan.filesystem.same.device = hệ thống tệp: cùng thiết bị

journal.cli.host.config.plan.move = chuyển

journal.cli.host.config.plan.plan.summary = { $literal_1 }: tóm tắt kế hoạch

journal.cli.host.config.plan.proceed = tiếp tục

journal.cli.host.config.plan.re.run.with.yes.proceed = chạy lại với { $literal_1 } để tiếp tục

journal.cli.host.config.plan.switch = chuyển đổi

journal.cli.host.config.plan.target.path.state = đích: { $path } ({ $state })

journal.cli.host.config.preflight.coordinates.saved.location.not.recognized.or = không nhận ra hoặc không đọc được vị trí nhật ký đã lưu; cài đặt không thay đổi

journal.cli.host.config.preflight.coordinates.settings.could.not.be.read = không đọc được cài đặt của bạn; cài đặt không thay đổi: { $error }

journal.cli.host.config.prepare.folder.relocation.requires.managed.posix = chuyển thư mục nhật ký cần bản cài { $literal_1 } được quản lý

journal.cli.host.config.read.wrapper.targets.cannot.read.path.e = solstone journal config: từ chối: không đọc được { $path }: { $e }

journal.cli.host.config.read.wrapper.targets.location.changed.while.this.command = vị trí nhật ký đã thay đổi trong lúc lệnh này chờ; thử đổi thư mục lại

journal.cli.host.config.refusal.current.current.state.and.target = solstone journal config: từ chối: hiện tại là { $current_state } và đích là { $target_state }; cờ hợp lệ: { $flags }

journal.cli.host.config.rewrite.preflighted.with.path.not.utf8 = đường dẫn nhật ký không phải { $literal_1 }

journal.cli.host.config.run.move.could.not.stop.service.before = solstone journal config: không dừng được dịch vụ trước khi chuyển ({ $error })

journal.cli.host.config.run.move.could.not.stop.service.before.stop.service.before.move = solstone journal config: không dừng được dịch vụ trước khi chuyển

journal.cli.host.config.run.move.move.failed.e = solstone journal config: không chuyển được: { $e }

journal.cli.host.config.run.move.moved.wrapper.updated.service.restarted = đã chuyển nhật ký; đã cập nhật tệp lệnh bao; đã khởi động lại dịch vụ.

journal.cli.host.config.run.move.remains.at.target.could.not = nhật ký vẫn ở { $target }; không lưu xong được vị trí mới: { $e }; thử lại: { $literal_1 } { $path } { $literal_2 } { $literal_3 }

journal.cli.host.config.run.move.remains.at.target.retry.path = nhật ký vẫn ở { $target }; thử lại: { $literal_1 } { $path } { $literal_2 } { $literal_3 }

journal.cli.host.config.run.move.service.installed.but.not.running = đã cài dịch vụ nhưng chưa chạy; đã chuyển nhật ký; đã cập nhật tệp lệnh bao.

journal.cli.host.config.run.move.service.not.installed.moved.wrapper = chưa cài dịch vụ; đã chuyển nhật ký; đã cập nhật tệp lệnh bao.

journal.cli.host.config.run.move.wrapper.updated.target.but.service = đã cập nhật tệp lệnh bao tới { $target } nhưng không khởi động được dịch vụ; khởi động lại thủ công

journal.cli.host.config.run.switch.cannot.create.path.e = solstone journal config: từ chối: không tạo được { $path }: { $e }

journal.cli.host.config.run.switch.cannot.inspect.managed.wrappers = solstone journal config: từ chối: không kiểm tra được các tệp lệnh bao được quản lý: { $error }

journal.cli.host.config.run.switch.cannot.lock.managed.wrappers = solstone journal config: từ chối: không khóa được các tệp lệnh bao được quản lý: { $error }

journal.cli.host.config.run.switch.could.not.finish.saving.new = không lưu xong được vị trí nhật ký mới: { $message }; thử lại: { $literal_1 } { $path } { $literal_2 } { $literal_3 }

journal.cli.host.config.run.switch.could.not.finish.saving.new.journal.path.switch.yes = không lưu xong được vị trí nhật ký mới: { $e }; thử lại: { $literal_1 } { $path } { $literal_2 } { $literal_3 }

journal.cli.host.config.run.switch.could.not.stop.service.before = không dừng được dịch vụ trước khi đổi thư mục nhật ký

journal.cli.host.config.run.switch.now.at.target.could.not = nhật ký của bạn hiện ở { $target }; không cập nhật được dịch vụ của nhật ký: { $error }; thử lại: { $literal_1 } { $path } { $literal_2 } { $literal_3 }

journal.cli.host.config.run.switch.service.installed.but.not.running = đã cài dịch vụ nhưng chưa chạy; đã cập nhật tệp lệnh bao.

journal.cli.host.config.run.switch.service.not.installed.wrapper.updated = chưa cài dịch vụ; đã cập nhật tệp lệnh bao.

journal.cli.host.config.run.switch.wrapper.rewritten.target.but.service = solstone journal config: đã ghi lại tệp lệnh bao tới { $target } nhưng không chạy được bước khởi động lại dịch vụ nhật ký ({ $error }); khởi động lại thủ công

journal.cli.host.config.run.switch.wrapper.rewritten.target.but.service.investigate.and.restart.manually = solstone journal config: đã ghi lại tệp lệnh bao tới { $target } nhưng "{ $literal_1 }" thoát với mã { $code }; kiểm tra và khởi động lại thủ công

journal.cli.host.config.run.switch.wrapper.updated.service.restarted = đã cập nhật tệp lệnh bao; đã khởi động lại dịch vụ.

journal.cli.host.config.run.unsupported.folder.service.action = thao tác dịch vụ thư mục nhật ký không được hỗ trợ

journal.cli.host.config.service.summary.service.installed.and.running.will = dịch vụ: đã cài và đang chạy; sẽ dừng, chuyển, ghi lại tệp lệnh bao rồi khởi động lại

journal.cli.host.config.service.summary.service.installed.and.running.will.will.rewrite.wrapper.restart = dịch vụ: đã cài và đang chạy; sẽ ghi lại tệp lệnh bao rồi khởi động lại

journal.cli.host.config.service.summary.service.installed.but.not.running = dịch vụ: đã cài nhưng chưa chạy; sẽ chuyển và ghi lại tệp lệnh bao

journal.cli.host.config.service.summary.service.installed.but.not.running.running.will.rewrite.wrapper = dịch vụ: đã cài nhưng chưa chạy; sẽ ghi lại tệp lệnh bao

journal.cli.host.config.service.summary.service.not.installed.will.move = dịch vụ: chưa cài; sẽ chuyển và ghi lại tệp lệnh bao

journal.cli.host.config.service.summary.service.not.installed.will.rewrite = dịch vụ: chưa cài; sẽ ghi lại tệp lệnh bao

journal.cli.host.config.show.next.next = bước tiếp: { $next }

journal.cli.host.config.show.source.built.in.default = mặc định tích hợp ({ $literal_1 })

journal.cli.host.config.show.source.source.tree.fallback = dự phòng từ cây mã nguồn

journal.cli.host.config.show.source.user.toml = cấu hình của người dùng ({ $literal_1 })

journal.cli.host.config.state.active = đang hoạt động

journal.cli.host.config.state.not.active = không hoạt động

journal.cli.host.config.usage = cách dùng: { $syntax }{ $line_break }{ $spaces_7 }{ $syntax_4 }{ $line_break }

journal.cli.host.config.wrapper.next.move.path.aside.then.run = chuyển { $path } sang chỗ khác rồi chạy "{ $literal_1 }"

journal.cli.host.config.wrapper.refusal.wrapper.not.managed.wrapper.run = solstone journal config: từ chối: { $wrapper } không phải tệp lệnh bao được quản lý (chạy "{ $literal_1 }" để cài tệp lệnh bao trước)

journal.cli.host.contract.build.bundle.browser.schema.bytes.diverged.from = quy ước: các byte lược đồ trình duyệt khác với { $literal_1 }

journal.cli.host.contract.build.bundle.cannot.read.browser.schema.path = quy ước: không đọc được lược đồ trình duyệt { $path }: { $error }

journal.cli.host.contract.build.bundle.invalid.json.schema.path = quy ước: { $literal_1 } Schema không hợp lệ { $path }: { $error }

journal.cli.host.contract.build.bundle.missing.required.schema.sources.sources = quy ước: thiếu nguồn lược đồ bắt buộc: { $sources }

journal.cli.host.contract.build.bundle.path.duplicate.format.id.format = quy ước: { $path }: trùng mã định danh định dạng quy ước nhật ký "{ $format_id }"

journal.cli.host.contract.build.bundle.path.format.id.must.be = quy ước: { $path }: { $literal_1 } phải là chuỗi

journal.cli.host.contract.build.bundle.schema.must.be.json.object = quy ước: lược đồ phải là đối tượng { $literal_1 }: { $path }

journal.cli.host.contract.build.help = cách dùng: { $syntax }{ $line_break }{ $line_break }dựng gói quy ước giao tiếp nhật ký.{ $line_break }{ $line_break }tùy chọn:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }hiện trợ giúp này rồi thoát{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_15 }kiểm tra xem gói đã mới nhất chưa mà không ghi gì.{ $line_break }{ $spaces_2 }{ $option_8 }{ $spaces_11 }thư mục gốc bản mã nguồn hoặc gói đã cài của quy ước.{ $line_break }

journal.cli.host.contract.build.usage = cách dùng: { $syntax }{ $line_break }

journal.cli.host.contract.check.help = cách dùng: { $syntax }{ $line_break }{ $line_break }kiểm tra gói và các tệp của nhật ký theo lược đồ tương ứng.{ $line_break }{ $line_break }tùy chọn:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }hiện trợ giúp này rồi thoát{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_8 }thư mục gốc nhật ký bổ sung cần kiểm tra hợp lệ (dùng lặp được).{ $line_break }{ $spaces_2 }{ $option_8 }{ $spaces_11 }thư mục gốc bản mã nguồn hoặc gói đã cài của quy ước.{ $line_break }

journal.cli.host.contract.check.usage = cách dùng: { $syntax }{ $line_break }

journal.cli.host.contract.classify.breaking.changes.bundle.malformed = gói quy ước solstone journal sai định dạng

journal.cli.host.contract.classify.breaking.changes.format.removed.format = { $format }: đã gỡ định dạng

journal.cli.host.contract.classify.breaking.changes.format.removed.key.field.field = { $format }: đã gỡ trường khóa "{ $field }"

journal.cli.host.contract.classify.breaking.changes.format.removed.producer.path.path = { $format }: đã gỡ đường dẫn tạo tệp "{ $path }"

journal.cli.host.contract.discover.schema.sources.path.missing.meta = quy ước: { $path }: thiếu { $contract_meta }

journal.cli.host.contract.fixture.journal.fixture.missing.path = quy ước: thiếu nhật ký mẫu kiểm thử: { $path }

journal.cli.host.contract.format.errors.invalid.json.schema = { $literal_1 } Schema không hợp lệ: { $error }

journal.cli.host.contract.from.root.package.tree.not.found.path = quy ước: không tìm thấy cây gói solstone: { $path }

journal.cli.host.contract.help = cách dùng: { $syntax }{ $line_break }{ $line_break }dựng và kiểm tra hợp lệ gói quy ước giao tiếp nhật ký.{ $line_break }{ $line_break }đối số theo vị trí:{ $line_break }{ $spaces_2 }{ $choices }{ $line_break }{ $spaces_4 }{ $subcommand }{ $spaces_15 }dựng gói quy ước.{ $line_break }{ $spaces_4 }{ $subcommand_8 }{ $spaces_15 }kiểm tra gói và các tệp của nhật ký.{ $line_break }{ $line_break }tùy chọn:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }hiện trợ giúp này rồi thoát{ $line_break }

journal.cli.host.contract.load.json.invalid.json.in.path = quy ước: { $literal_1 } không hợp lệ trong { $path }: { $error }

journal.cli.host.contract.metadata.path.allowed.producers.must.be = quy ước: { $path }: { $literal_1 } phải là danh sách

journal.cli.host.contract.metadata.path.key.fields.must.be = quy ước: { $path }: { $literal_1 } phải là danh sách

journal.cli.host.contract.metadata.path.missing.metadata.key = quy ước: { $path }: thiếu siêu dữ liệu quy ước: { $key }

journal.cli.host.contract.resolve.could.not.inspect.current.executable = quy ước: không kiểm tra được tệp chạy hiện tại: { $error }

journal.cli.host.contract.resolve.from.executable.could.not.locate.installed.package = quy ước: không tìm thấy gói solstone đã cài hoặc bản mã nguồn từ { $path }

journal.cli.host.contract.run.build.cannot.create.bundle.directory = quy ước: không tạo được thư mục gói: { $error }

journal.cli.host.contract.run.build.cannot.write.path = quy ước: không ghi được { $path }: { $error }

journal.cli.host.contract.run.build.path.stale.run.build = { $path } đã cũ; chạy `{ $literal_1 }`

journal.cli.host.contract.run.build.wrote.path = đã ghi { $path }

journal.cli.host.contract.run.check.bundle.artifact.missing.path = quy ước: thiếu tệp gói: { $path }

journal.cli.host.contract.run.check.no.covered.files.found.under = quy ước: không tìm thấy tệp nào thuộc phạm vi quy ước dưới { $path }

journal.cli.host.contract.run.check.tree.not.found.path.expected = quy ước: không tìm thấy cây nhật ký: { $path } (cần { $expected })

journal.cli.host.contract.usage = cách dùng: { $syntax }{ $line_break }

journal.cli.host.contract.validate.contract.file.unsupported.file.kind.kind = loại tệp quy ước không được hỗ trợ: { $kind }

journal.cli.host.contract.validate.headered.jsonl.headered.jsonl.requires.header.line = { $literal_1 } cần một dòng header

journal.cli.host.contract.validate.headered.jsonl.invalid.utf8 = { $literal_1 } không hợp lệ: { $error }

journal.cli.host.contract.validate.headered.jsonl.line.must.be.json.object = dòng phải là đối tượng { $literal_1 }

journal.cli.host.contract.validate.headered.jsonl.missing.schema.definition = thiếu định nghĩa lược đồ

journal.cli.host.contract.validate.json.invalid.json = { $literal_1 } không hợp lệ: { $error }

journal.cli.host.contract.validated = { $quantity ->
    *[other] đã kiểm tra hợp lệ { $display_count } tệp thuộc phạm vi quy ước dưới { $root }
}

journal.cli.host.contract.walk.four.levels.cannot.read.entry = quy ước: không đọc được mục trong nhật ký: { $error }

journal.cli.host.contract.walk.schema.files.cannot.read.path = quy ước: không đọc được { $path }: { $error }

journal.cli.host.contract.walk.schema.files.cannot.read.schema.entry = quy ước: không đọc được mục lược đồ: { $error }

journal.cli.host.convey.help = cách dùng: { $syntax }{ $line_break }{ $line_break }giao diện web { $term }{ $line_break }{ $line_break }tùy chọn:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }hiện trợ giúp này rồi thoát{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_4 }cổng để phục vụ{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_2 }bật đầu ra chi tiết{ $line_break }{ $spaces_2 }{ $option_10 }{ $spaces_4 }bật log gỡ lỗi{ $line_break }

journal.cli.host.convey.usage = cách dùng: { $syntax }{ $line_break }

journal.cli.host.cortex.help = cách dùng: { $syntax }{ $line_break }{ $line_break }trình quản lý mô-đun xử lý { $term } { $term_4 }{ $line_break }{ $line_break }tùy chọn:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }hiện trợ giúp này rồi thoát{ $line_break }{ $spaces_2 }{ $option_8 }{ $spaces_2 }bật đầu ra chi tiết{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_4 }bật log gỡ lỗi{ $line_break }

journal.cli.host.cortex.service.cortex.service.failed = dịch vụ cortex gặp lỗi: { $error }

journal.cli.host.cortex.usage = cách dùng: { $syntax }{ $line_break }

journal.cli.host.down.help = cách dùng: { $syntax }{ $line_break }{ $line_break }dừng dịch vụ nhật ký.{ $line_break }{ $line_break }tùy chọn:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }hiện trợ giúp này rồi thoát{ $line_break }

journal.cli.host.experiences.list.facet.failed = không liệt kê được trải nghiệm cho khía cạnh { $facet }: { $error }

journal.cli.host.experiences.list.facets.failed = không liệt kê được các khía cạnh: { $error }

journal.cli.host.experiences.list.failed = không liệt kê được trải nghiệm: { $error }

journal.cli.host.facet.candidates.help = cách dùng: { $syntax }{ $line_break }{ $line_break }ghi nhận các đề xuất khía cạnh lặp lại để xem lại.{ $line_break }{ $line_break }tùy chọn:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }hiện trợ giúp này rồi thoát{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_2 }bật đầu ra chi tiết{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_4 }bật log gỡ lỗi{ $line_break }

journal.cli.host.facet.candidates.recorded = { $quantity ->
    *[other] đã ghi nhận/cập nhật { $display_count } đề xuất khía cạnh.
}

journal.cli.host.facet.candidates.run.facet.candidates = solstone journal facet-candidates: lỗi: { $error }

journal.cli.host.facet.candidates.run.facet.candidates.root.path.not = solstone journal facet-candidates: lỗi: thư mục gốc nhật ký { $path } không phải thư mục

journal.cli.host.facet.candidates.usage = cách dùng: { $syntax }{ $line_break }

journal.cli.host.grab.help = cách dùng: { $syntax }{ $line_break }{ $line_break }duyệt các khung hình màn hình đã ghi nhận và xuất ảnh khung hình nếu muốn.{ $line_break }{ $line_break }đối số theo vị trí:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_11 }token đường dẫn: { $path_tokens }{ $line_break }{ $line_break }tùy chọn:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }hiện trợ giúp này rồi thoát{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_6 }ghi ảnh khung hình đã chọn tại đây ({ $extension }, { $extension_12 }, { $extension_13 } hoặc{ $line_break }{ $spaces_17 }{ $extension_15 }).{ $line_break }{ $spaces_2 }{ $option_16 }{ $spaces_8 }thay thế đường dẫn đầu ra đã có.{ $line_break }{ $spaces_2 }{ $option_18 }{ $spaces_9 }xuất { $term } thay vì bảng hoặc văn bản thuần.{ $line_break }{ $spaces_2 }{ $option_21 }{ $spaces_2 }bật đầu ra chi tiết{ $line_break }{ $spaces_2 }{ $option_22 }{ $spaces_4 }bật log gỡ lỗi{ $line_break }

journal.cli.host.grab.usage = cách dùng: { $syntax }{ $line_break }

journal.cli.host.health.callosum.clients = { $quantity ->
    *[other] Callosum: { $clients } máy khách
}

journal.cli.host.health.ced.ready = bộ máy xử lý và mô hình nhãn âm thanh ced.cpp đã sẵn sàng

journal.cli.host.health.ced.unsupported = cài ced: nền tảng { $os }/{ $arch } không được hỗ trợ; bỏ qua tệp nhãn âm thanh ced

journal.cli.host.health.crash.attempts = { $quantity ->
    *[other] { $space_2 }{ $name } { $attempts } lần thử khởi động lại
}

journal.cli.host.health.crash.reason = { $quantity ->
    *[other] { $space_2 }{ $name } { $attempts } lần thử khởi động lại{ $space_2 }{ $reason }
}

journal.cli.host.health.crashed = { $line_break }đã gặp sự cố và dừng:{ $line_break }

journal.cli.host.health.heartbeat.ok = tín hiệu định kỳ: bình thường{ $line_break }

journal.cli.host.health.heartbeat.stale = { $line_break }tín hiệu định kỳ: đã cũ ({ $stale })

journal.cli.host.health.held = { $space_2 }đang giữ lại { $partition } { $reason }

journal.cli.host.health.help = cách dùng: { $syntax }{ $line_break }{ $line_break }hiện trạng thái dịch vụ của supervisor đã giữ lại.{ $line_break }{ $line_break }tùy chọn:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }hiện trợ giúp này rồi thoát{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_2 }bật đầu ra chi tiết{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_4 }bật log gỡ lỗi{ $line_break }

journal.cli.host.health.logs.help = cách dùng: { $syntax }{ $line_break }{ $line_break }xem log vận hành của dịch vụ.{ $line_break }{ $line_break }tùy chọn:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }hiện trợ giúp này rồi thoát{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_18 }số dòng cần hiện (mặc định: 5){ $line_break }{ $spaces_2 }{ $option_8 }{ $spaces_20 }theo dòng mới nhất của log{ $line_break }{ $spaces_2 }{ $option_10 }{ $spaces_10 }hiện các dòng từ { $argument } trở đi{ $line_break }{ $spaces_2 }{ $option_13 }{ $spaces_8 }hiện các dòng cho một dịch vụ{ $line_break }{ $spaces_2 }{ $option_15 }{ $spaces_8 }hiện các dòng khớp { $argument_16 }{ $line_break }{ $spaces_2 }{ $option_17 }{ $spaces_9 }bật đầu ra chi tiết{ $line_break }{ $spaces_2 }{ $option_19 }{ $spaces_11 }bật log gỡ lỗi{ $line_break }

journal.cli.host.health.logs.usage = cách dùng: { $syntax }{ $line_break }

journal.cli.host.health.media.absent = trình xử lý tệp phương tiện: không báo về

journal.cli.host.health.media.depth.stale = trình xử lý tệp phương tiện: { $depth } đang chờ (đã cũ, { $seconds } giây kể từ tín hiệu định kỳ gần nhất)

journal.cli.host.health.media.idle = trình xử lý tệp phương tiện: đang rảnh

journal.cli.host.health.media.pending = trình xử lý tệp phương tiện: { $depth } đang chờ

journal.cli.host.health.media.stale = trình xử lý tệp phương tiện: đã cũ ({ $seconds } giây kể từ tín hiệu định kỳ gần nhất)

journal.cli.host.health.not.running = không kết nối được: nhật ký của bạn chưa chạy{ $line_break }

journal.cli.host.health.queue = { $space_2 }đã xếp hàng { $name } { $count }

journal.cli.host.health.queue.hold = { $space_2 }tạm giữ hàng chờ { $reason } { $details }

journal.cli.host.health.rfdetr.assets = nhận diện đối tượng đang chạy kém vì thiếu tệp RF-DETR. phần mô tả màn hình vẫn tiếp tục. dùng `{ $command }` để kiểm tra hoặc sửa tệp RF-DETR.

journal.cli.host.health.rfdetr.package = nhận diện đối tượng không có sẵn. sửa hoặc cài lại nhật ký của bạn.

journal.cli.host.health.rfdetr.ready = bộ máy xử lý và mô hình nhận diện đối tượng rf-detr.cpp đã sẵn sàng

journal.cli.host.health.rfdetr.unsupported = cài rf-detr: nền tảng { $os }/{ $arch } không được hỗ trợ; bỏ qua tệp nhận diện đối tượng rf-detr

journal.cli.host.health.runtime = không kết nối được: môi trường chạy kiểm tra tình trạng không có sẵn: { $message }{ $line_break }

journal.cli.host.health.service.days = { $space_2 }{ $name } pid { $pid }{ $space_2 }đã chạy { $days } ngày

journal.cli.host.health.service.days.hours = { $space_2 }{ $name } pid { $pid }{ $space_2 }đã chạy { $days } ngày { $hours } giờ

journal.cli.host.health.service.days.hours.minutes = { $space_2 }{ $name } pid { $pid }{ $space_2 }đã chạy { $days } ngày { $hours } giờ { $minutes } phút

journal.cli.host.health.service.days.minutes = { $space_2 }{ $name } pid { $pid }{ $space_2 }đã chạy { $days } ngày { $minutes } phút

journal.cli.host.health.service.hours = { $space_2 }{ $name } pid { $pid }{ $space_2 }đã chạy { $hours } giờ

journal.cli.host.health.service.hours.minutes = { $space_2 }{ $name } pid { $pid }{ $space_2 }đã chạy { $hours } giờ { $minutes } phút

journal.cli.host.health.service.minutes = { $space_2 }{ $name } pid { $pid }{ $space_2 }đã chạy { $minutes } phút

journal.cli.host.health.service.seconds = { $space_2 }{ $name } pid { $pid }{ $space_2 }đã chạy { $seconds } giây

journal.cli.host.health.services = dịch vụ:{ $line_break }

journal.cli.host.health.socket.encoding = không kết nối được: đường dẫn socket callosum không phải UTF-8 hợp lệ{ $line_break }

journal.cli.host.health.socket.inspect = không kết nối được: không kiểm tra được socket callosum: { $reason }{ $line_break }

journal.cli.host.health.socket.missing = không kết nối được: không tìm thấy socket callosum tại { $path }{ $line_break }

journal.cli.host.health.socket.type = đường dẫn không phải Unix socket

journal.cli.host.health.status.error = không kết nối được: lỗi trạng thái supervisor: { $service }: { $reason }{ $line_break }

journal.cli.host.health.status.invalid = không kết nối được: supervisor gửi dữ liệu trạng thái không hợp lệ tại { $path }

journal.cli.host.health.task.running = { $space_2 }{ $name } { $duration } giây

journal.cli.host.health.task.slow = { $space_2 }{ $name } { $duration } giây{ $space_2 }chậm (giới hạn { $limit } giây)

journal.cli.host.health.task.stuck = { $space_2 }{ $name } { $duration } giây{ $space_2 }bị kẹt (giới hạn { $limit } giây)

journal.cli.host.health.tasks = tác vụ:{ $line_break }

journal.cli.host.health.tasks.empty = tác vụ: không có{ $line_break }

journal.cli.host.health.timeout = hết thời gian chờ trạng thái supervisor (10 giây){ $line_break }

journal.cli.host.health.timeout.malformed.frames = { $quantity ->
   *[other] hết thời gian chờ trạng thái supervisor (10 giây; đã bỏ qua { $count } khung sai định dạng){ $line_break }
}

journal.cli.host.health.usage = cách dùng: { $syntax }{ $line_break }

journal.cli.host.heartbeat.error = { $command }: { $detail }

journal.cli.host.heartbeat.help = cách dùng: { $syntax }{ $line_break }{ $line_break }chạy lượt sửa tình trạng theo quy tắc xác định{ $line_break }{ $line_break }tùy chọn:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }hiện trợ giúp này rồi thoát{ $line_break }{ $spaces_2 }{ $option_5 }{ $spaces_5 }chạy kiểm tra đầy đủ bất kể lần chạy gần nhất{ $line_break }

journal.cli.host.heartbeat.oplog = không tạo được log thao tác tín hiệu định kỳ: { $detail }

journal.cli.host.heartbeat.usage = cách dùng: { $syntax }{ $line_break }

journal.cli.host.hosted.service.hosted.service.admission.refused = từ chối cho chạy dịch vụ { $service } trong nhật ký: { $error }

journal.cli.host.importer.desktop.run.resolved.could.not.show.import.day = không hiện được thông báo ngày nhập: { $error }{ $line_break }

journal.cli.host.importer.desktop.run.resolved.could.not.show.import.size = không hiện được kích thước bản nhập: { $error }{ $line_break }

journal.cli.host.install.models.coreml.disclosure.parakeet.assets.downloading.parakeet.tdt = tệp parakeet: đang tải mô hình { $model } { $literal_4 } ({ $literal_3 }) từ { $literal_2 }. xem { $literal_1 }.

journal.cli.host.install.models.help.v2 = cách dùng: { $syntax }{ $line_break }{ $spaces_30 }{ $syntax_4 }{ $line_break }{ $spaces_30 }{ $syntax_5 }{ $line_break }{ $line_break }cài và xác minh các mô hình { $argument } đi kèm của { $term } ({ $argument_8 } trên máy cùng tệp{ $line_break }{ $term_9 }{ $path } đi kèm). thao tác mặc định kiểm tra tệp { $argument_8 } trên máy và{ $line_break }tải nếu thiếu; { $flag } tải lại; { $flag_12 } chỉ xác minh và thoát{ $line_break }khác 0 khi có sự cố.{ $line_break }{ $line_break }tùy chọn:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }hiện trợ giúp này rồi thoát{ $line_break }{ $spaces_2 }{ $option_16 }{ $spaces_15 }xác minh tệp đi kèm và tệp { $argument_8 } trên máy mà không{ $line_break }{ $spaces_24 }tải.{ $line_break }{ $spaces_2 }{ $option_19 }{ $spaces_15 }bỏ qua mức sẵn sàng, lấy lại rồi xác minh tệp { $argument_8 }{ $line_break }{ $spaces_24 }trên máy.{ $line_break }{ $spaces_2 }{ $option_21 }{ $spaces_7 }chỉ cài hoặc xác minh các mô hình đi kèm cần cho{ $line_break }{ $spaces_24 }mức sẵn sàng của nhật ký; không tải nhà cung cấp tùy chọn.{ $line_break }{ $spaces_2 }{ $flag_23 } { $choices }{ $line_break }{ $spaces_24 }biến thể nhật ký cần cài hoặc xác minh. { $literal } dùng{ $line_break }{ $spaces_24 }{ $argument_26 } trên { $literal_27 }{ $path_28 }, sau đó { $literal } tự nhận diện.{ $line_break }

journal.cli.host.install.models.install.required.rfdetr.rf.detr.install.unsupported.platform = cài { $literal_1 }: nền tảng { $os }/{ $arch } không được hỗ trợ; bỏ qua tệp nhận diện đối tượng { $literal_1 }

journal.cli.host.install.models.install.with.live.progress.parakeet.model.model.name.percent = mô hình parakeet { $model_name }: { $percent }% ({ $received } / { $total } MB)

journal.cli.host.install.models.install.with.live.progress.parakeet.model.model.name.verifying = mô hình parakeet { $model_name }: đang xác minh tệp tải xuống

journal.cli.host.install.models.install.with.live.progress.parakeet.setup.download.starting = thiết lập parakeet: đang bắt đầu tải xuống

journal.cli.host.install.models.install.with.live.progress.parakeet.setup.downloading.required.files = thiết lập parakeet: đang tải tệp bắt buộc { $percent }% ({ $received } / { $total } MB)

journal.cli.host.install.models.install.with.live.progress.preparing.parakeet.speech.model.model = đang chuẩn bị mô hình nhận dạng lời nói parakeet: { $model_name }

journal.cli.host.install.models.parakeet.ready.parakeet.cpp.check.failed.model = { $literal_1 } không qua được bước kiểm tra: thiếu mô hình tại { $path }

journal.cli.host.install.models.parakeet.ready.parakeet.cpp.check.failed.name = { $literal_1 } không qua được bước kiểm tra: thiếu { $name } tại { $path }

journal.cli.host.install.models.parakeet.ready.parakeet.cpp.check.failed.name.not.executable.at.path = { $literal_1 } không qua được bước kiểm tra: { $name } không chạy được tại { $path }

journal.cli.host.install.models.parakeet.ready.parakeet.cpp.check.failed.record = { $literal_1 } không qua được bước kiểm tra: bản ghi về bản cài của mô hình nhận dạng lời nói không có, không đọc được hoặc không khớp với tệp tại { $path }. chạy `{ $install_command }` để sửa.

journal.cli.host.install.models.parakeet.ready.parakeet.model.path.missing = thiếu đường dẫn mô hình parakeet

journal.cli.host.install.models.parakeet.ready.parakeet.path.missing = thiếu đường dẫn parakeet

journal.cli.host.install.models.parakeet.without.download.parakeet.install.unsupported.platform.os = cài parakeet: nền tảng { $os }/{ $arch } không được hỗ trợ; được hỗ trợ: { $literal_1 }, { $literal_2 }

journal.cli.host.install.models.parakeet.without.download.parakeet.speech.recognition.ships.inside = parakeet: nhận dạng lời nói đi kèm trong ứng dụng journal trên windows nên không cần tải gì thêm

journal.cli.host.install.models.ready.line.model.ready.path = mô hình đã sẵn sàng: { $path }

journal.cli.host.install.models.resolve.variant.invalid.variant.cuda.use.cpu = { $literal_1 }={ $literal_2 } không hợp lệ; dùng { $literal_3 } trên { $os }/{ $arch }

journal.cli.host.install.models.resolve.variant.invalid.variant.value.use.cpu = { $literal_1 }="{ $value }" không hợp lệ; dùng { $literal_3 } hoặc { $literal_2 }

journal.cli.host.install.models.resolve.variant.variant.coreml.not.supported.on = biến thể { $literal_1 } không được hỗ trợ trên { $os }

journal.cli.host.install.models.resolve.variant.variant.coreml.not.supported.on.supported.on.os.arch = biến thể { $literal_1 } không được hỗ trợ trên { $os }/{ $arch }

journal.cli.host.install.models.resolve.variant.variant.cpu.not.supported.on = biến thể { $literal_1 } không được hỗ trợ trên { $os }

journal.cli.host.install.models.resolve.variant.variant.cpu.not.supported.on.supported.on.os.arch = biến thể { $literal_1 } không được hỗ trợ trên { $os }/{ $arch }

journal.cli.host.install.models.resolve.variant.variant.cuda.not.supported.on = biến thể { $literal_1 } không được hỗ trợ trên { $os }

journal.cli.host.install.models.resolve.variant.variant.cuda.not.supported.on.supported.on.os.arch = biến thể { $literal_1 } không được hỗ trợ trên { $os }/{ $arch }

journal.cli.host.install.models.rfdetr.bundled.asset.disclosure.rf.detr.assets.verifying.bundled = tệp rf-detr: đang xác minh bộ máy xử lý { $literal_2 } { $version } đi kèm ({ $literal_3 }) và trọng số { $literal_4 } nano { $literal_5 } ({ $literal_3 }). xem { $literal_1 }.

journal.cli.host.install.models.rfdetr.repair.object.detection.unavailable.repair.or = nhận diện đối tượng không có sẵn. sửa hoặc cài lại nhật ký của bạn. { $error }

journal.cli.host.install.models.run.inner.speech.install.already.running.wait = đang có lượt cài nhận dạng lời nói khác; chờ hoàn tất

journal.cli.host.install.models.run.inner.with.bundled.asset.verification.failed = không xác minh được tệp đi kèm: { $error }

journal.cli.host.install.models.run.inner.with.observing.parakeet.install.state.suffix = đang ghi nhận lượt cài parakeet: { $state }{ $suffix }

journal.cli.host.install.models.run.inner.with.parakeet.install.already.running.for = đang có lượt cài parakeet cho đích khác

journal.cli.host.install.models.run.inner.with.parakeet.install.failed = không cài được parakeet

journal.cli.host.install.models.run.inner.with.timed.out.observing.parakeet.install = hết thời gian chờ ghi nhận lượt cài parakeet

journal.cli.host.install.models.usage = cách dùng: { $syntax }{ $line_break }{ $spaces_30 }{ $syntax_4 }{ $line_break }{ $spaces_30 }{ $syntax_5 }{ $line_break }

journal.cli.host.install.provider.dispatch.message.provider.install.failed = không cài được { $provider }

journal.cli.host.install.provider.global.local.model.assets.downloading.llama = tệp mô hình trên máy: đang tải môi trường chạy { $literal_4 } ({ $literal_7 }; bản dựng { $literal_6 } cũng mang các thành phần môi trường chạy theo giấy phép { $literal_5 }) và mô hình ({ $literal_3 }) từ { $literal_2 }. xem { $literal_1 }.

journal.cli.host.install.provider.global.local.thinking.downloads.model.and = suy nghĩ trên máy tải mô hình và bộ chiếu hình ảnh ({ $literal_3 }) từ { $literal_2 } khi cần. môi trường chạy đi kèm trong nhật ký. xem { $literal_1 }.

journal.cli.host.install.provider.global.local.thinking.downloads.model.apache = suy nghĩ trên máy tải mô hình ({ $literal_3 }) từ { $literal_2 }. môi trường chạy { $literal_4 } đi kèm trong nhật ký. xem { $literal_1 }.

journal.cli.host.install.provider.global.parakeet.cpp.and.its.speech = { $literal_2 } và mô hình nhận dạng lời nói đi kèm trong nhật ký trên windows nên không cần cài thêm. xem { $literal_1 }.

journal.cli.host.install.provider.global.parakeet.cpp.can.t.run = { $literal_1 } không chạy được trên mac. mac chép lời bằng mô hình { $literal_2 }.

journal.cli.host.install.provider.global.parakeet.cpp.fetches.speech.model = { $literal_3 } đi kèm trong nhật ký. trước khi chạy được, nhật ký của bạn tải mô hình nhận dạng lời nói ({ $literal_4 }) từ { $literal_2 } vào bộ nhớ đệm nhà cung cấp của nhật ký này. xem { $literal_1 }.

journal.cli.host.install.provider.help = cách dùng: { $syntax }{ $line_break }{ $line_break }cài hoặc thử lại môi trường chạy của nhà cung cấp.{ $line_break }{ $line_break }đối số theo vị trí:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_8 }nhà cung cấp cần cài: "{ $literal }" hoặc "{ $literal_7 }".{ $line_break }{ $line_break }tùy chọn:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }hiện trợ giúp này rồi thoát{ $line_break }

journal.cli.host.install.provider.local.target.sha.local.fingerprint.dispatch.omitted.target = lệnh điều phối mã nhận diện trên máy thiếu target_fingerprint_sha256

journal.cli.host.install.provider.observe.existing.with.different.target = lượt cài { $provider } đã bị thay thế bởi một lượt cài khác cho đích khác. kết quả của lượt cài ban đầu không rõ, và đầu ra trạng thái là của lượt cài thay thế.

journal.cli.host.install.provider.observe.existing.with.provider.install.already.running.for = đang có lượt cài { $provider } cho đích khác

journal.cli.host.install.provider.observe.existing.with.target.absent = không còn lần được lượt cài { $provider } vì trạng thái hiện tại không có đích. kết quả của lượt cài đó không rõ.

journal.cli.host.install.provider.observe.existing.with.timed.out.observing.provider.install = hết thời gian chờ ghi nhận lượt cài { $provider }

journal.cli.host.install.provider.progress.line.observing.provider.install.state.suffix = đang ghi nhận lượt cài { $provider }: { $state }{ $suffix }

journal.cli.host.install.provider.run.inner.with.parakeet.already.installed = parakeet đã được cài từ trước

journal.cli.host.install.provider.run.inner.with.unsupported.provider.provider.supported.local = nhà cung cấp { $provider } không được hỗ trợ; được hỗ trợ: { $literal_1 }

journal.cli.host.install.provider.run.local.inner.with.platform.and.target.sha.local.already.installed = local đã được cài từ trước

journal.cli.host.install.provider.unavailable.status.error.could.not.read.persisted.provider = không đọc được trạng thái cài { $provider } đã lưu: { $error }

journal.cli.host.install.provider.usage = cách dùng: { $syntax }{ $line_break }

journal.cli.host.installation.executable = không phân giải được tệp chạy hiện tại: { $error }

journal.cli.host.installation.executable.parent = tệp chạy hiện tại không có thư mục chứa

journal.cli.host.installation.recovery = không xác minh được bản cài này.{ $line_break }chạy `{ $setup }` để kiểm tra. nếu thiết lập hoàn tất, thử lại.{ $line_break }chi tiết: { $detail }

journal.cli.host.installation.root = không phân giải được thư mục gốc danh tính bản cài từ { $directory }

journal.cli.host.logs.count = số lượng không hợp lệ: { $detail }

journal.cli.host.logs.follow.descriptor = không lập được danh mục cho { $path }: mô tả tệp của log thao tác đã thay đổi khi theo dòng mới nhất

journal.cli.host.logs.follow.empty = chưa tìm thấy tệp log nào.

journal.cli.host.logs.follow.failed = không thực hiện được thao tác { $operation } cho { $path }

journal.cli.host.logs.follow.root = không lập được danh mục cho { $path }: thư mục gốc của nhật ký không có sẵn

journal.cli.host.logs.follow.source = không thực hiện được thao tác { $operation } cho { $path }: { $source }

journal.cli.host.logs.grep.compile = không biên dịch được mẫu regex

journal.cli.host.logs.grep.invalid = mẫu regex không hợp lệ tại vị trí byte { $offset }

journal.cli.host.logs.grep.unsupported = tính năng regex "{ $family }" không được hỗ trợ tại vị trí byte { $offset }

journal.cli.host.logs.health.error = log tình trạng: { $detail }

journal.cli.host.logs.health.usage = { $command }: lỗi: { $detail }

journal.cli.host.logs.service.empty = === log dịch vụ === (không có tệp log thao tác)

journal.cli.host.logs.service.error = log dịch vụ: { $detail }

journal.cli.host.logs.service.heading = === log dịch vụ ===

journal.cli.host.logs.service.operation = không thực hiện được thao tác { $operation }: { $source }

journal.cli.host.logs.service.unsupported = lỗi: nền tảng "{ $platform }" không được hỗ trợ

journal.cli.host.logs.since.invalid = thời gian không hợp lệ: "{ $input }". ví dụ, dùng { $examples }

journal.cli.host.logs.since.overflow = số nguyên Python quá lớn để chuyển sang int của C

journal.cli.host.main.windows.service.admission.failed = bước cho phép dịch vụ windows chạy gặp lỗi: { $error }

journal.cli.host.malformed.jsonl.warning.solstone.observe.utils.invalid.json.at.line.in = { $literal_warning_solstone_observe_utils }: { $literal_json } không hợp lệ tại dòng { $line } trong { $path }: { $error }

journal.cli.host.mcp.activity.activity = { $command_solstone_journal_mcp_activity }: { $error }

journal.cli.host.mcp.activity.activity.is.not.compiled.into.this.build = { $command_solstone_journal_mcp_activity } không được biên dịch vào bản dựng này

journal.cli.host.mcp.activity.activity.unknown.outcome = { $command_solstone_journal_mcp_activity }: kết quả không rõ: { $value }

journal.cli.host.mcp.activity.activity.unknown.tool = { $command_solstone_journal_mcp_activity }: công cụ không rõ: { $value }

journal.cli.host.mcp.activity.bytes = { $space_4 }byte:{ $space_3 }    { $byte_count }

journal.cli.host.mcp.activity.created = { $space_4 }đã tạo:     { $created }

journal.cli.host.mcp.activity.help = cách dùng: { $syntax }{ $line_break }{ $spaces_37 }{ $syntax_4 }{ $line_break }{ $spaces_37 }{ $syntax_5 }{ $line_break }{ $line_break }hiện những gì các kết nối đã yêu cầu và kết quả của từng yêu cầu.{ $line_break }{ $line_break }tùy chọn:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_11 }hiện trợ giúp này rồi thoát{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_8 }chỉ kết nối bearer-token, theo nhãn{ $line_break }{ $spaces_2 }{ $option_11 }{ $spaces_4 }chỉ kết nối { $term }, theo mã định danh máy khách{ $line_break }{ $spaces_2 }{ $option_14 }{ $spaces_2 }cùng với { $flag }, chọn quyền đã cấp khi một mã định danh máy khách có nhiều quyền{ $line_break }{ $spaces_2 }{ $option_16 }{ $spaces_10 }chỉ yêu cầu tới công cụ này{ $line_break }{ $spaces_2 }{ $option_18 }{ $spaces_4 }chỉ yêu cầu kết thúc như thế này{ $line_break }{ $spaces_2 }{ $option_19 }{ $spaces_2 }từ ngày này{ $line_break }{ $spaces_2 }{ $option_20 }{ $spaces_4 }đến hết ngày này{ $line_break }{ $spaces_2 }{ $option_21 }{ $spaces_12 }tối đa N yêu cầu, từ 1 đến 1.000 (mặc định: 20){ $line_break }{ $spaces_2 }{ $option_23 }{ $spaces_15 }in { $term_25 }{ $line_break }

journal.cli.host.mcp.activity.no.match = { $examined_quantity ->
    *[other] không có kết quả khớp trong { $examined } bản ghi đã kiểm tra; có thể còn thêm trong các bản ghi cũ hơn.
}

journal.cli.host.mcp.activity.no.recorded.mcp.activity.matches = không có hoạt động { $literal_mcp } có ghi nhận nào khớp.

journal.cli.host.mcp.activity.origin = { $space_4 }nguồn gốc:{ $space_2 }{ $origin }

journal.cli.host.mcp.activity.raise.limit.or.narrow.day.from.day.to.to.see = tăng { $literal_limit } hoặc thu hẹp { $literal_day_from }/{ $literal_day_to } để xem thêm.

journal.cli.host.mcp.activity.reason = { $space_4 }lý do:{ $space_2 }    { $reason }

journal.cli.host.mcp.activity.record = { $space_4 }bản ghi:{ $space_2 }  { $day }/{ $segment }

journal.cli.host.mcp.activity.request = { $space_4 }yêu cầu:    { $rendered }

journal.cli.host.mcp.activity.request.arguments.exceeded.the.record.bound.and.were.not.stored = { $space_4 }yêu cầu:    (đối số vượt quá giới hạn bản ghi nên không được lưu trữ)

journal.cli.host.mcp.activity.request.legacy = { $space_4 }yêu cầu:    (lược đồ 1: không có ghi nhận)

journal.cli.host.mcp.activity.result = { $count_quantity ->
    *[other] { $space_4 }kết quả:{ $space_2 }  { $count } kết quả, mã băm { $digest }
}

journal.cli.host.mcp.activity.result.targets = { $count_quantity ->
    *[other] { $space_4 }kết quả:{ $space_2 }  { $count } kết quả, mã băm { $digest }, đích { $targets }
}

journal.cli.host.mcp.activity.result.truncated = { $count_quantity ->
    *[other] { $space_4 }kết quả:{ $space_2 }  { $count } kết quả, mã băm { $digest }, đích { $targets }, ...
}

journal.cli.host.mcp.activity.schema.connection = (lược đồ 1: không có ghi nhận kết nối)

journal.cli.host.mcp.activity.shown.complete = { $shown_quantity ->
    *[other] đã hiện { $shown } bản ghi trong tổng số { $examined } đã kiểm tra. { $counts }
}

journal.cli.host.mcp.activity.shown.partial = { $shown_quantity ->
    *[other] đã hiện { $shown } bản ghi trong tổng số { $examined } đã kiểm tra (có thể còn thêm trong các bản ghi cũ hơn). { $counts }
}

journal.cli.host.mcp.activity.unreadable = { $count_quantity ->
    *[other] { $count } bản ghi trong khoảng này không phân tích cú pháp được và không được đếm ở trên.
}

journal.cli.host.mcp.connect.clients.footer = khi được hỏi, nhập mã ghép nối và chọn quyền trong trình duyệt.

journal.cli.host.mcp.connect.clients.heading = kết nối tác nhân lập trình trên máy tính này:

journal.cli.host.mcp.connect.help = cách dùng: { $syntax }{ $line_break }{ $line_break }xem cách kết nối tác nhân lập trình trên máy và kiểm tra mức sẵn sàng của { $term } trên máy.{ $line_break }{ $line_break }tùy chọn:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_4 }hiện thông báo trợ giúp này rồi thoát{ $line_break }{ $spaces_2 }{ $json_option }{ $spaces_8 }xuất { $json_term } máy đọc được{ $line_break }

journal.cli.host.mcp.connect.local.config.error = { $term } trên máy: { $url } (không đọc được cấu hình nhật ký)

journal.cli.host.mcp.connect.local.disabled = { $term } trên máy: { $url } (đã tắt trong trang tác nhân)

journal.cli.host.mcp.connect.local.listening = { $term } trên máy: { $url } (đang chờ kết nối)

journal.cli.host.mcp.connect.local.not.running = { $term } trên máy: { $url } (chưa chạy. khởi động nhật ký bằng { $up_cmd } hoặc mở ứng dụng journal.)

journal.cli.host.mcp.connect.local.port.in.use = { $term } trên máy: { $url } (cổng { $port } đang được chương trình khác dùng)

journal.cli.host.mcp.connect.local.unreachable = { $term } trên máy: { $url } (được báo đang chạy nhưng không phản hồi)

journal.cli.host.mcp.connect.not.compiled = { $cmd } không được biên dịch trong bản dựng này

journal.cli.host.mcp.connect.pairing.closed = hiện không có mã ghép nối nào còn hiệu lực. mở trang tác nhân trong nhật ký để lấy mã ghép nối:

journal.cli.host.mcp.connect.pairing.locked = thời gian ghép nối: bị khóa do thử quá nhiều lần. mở trang tác nhân trong nhật ký để lấy mã ghép nối mới:

journal.cli.host.mcp.connect.pairing.open = thời gian ghép nối: còn hiệu lực (hết hạn { $expires_at })

journal.cli.host.mcp.connect.pairing.other.door = thời gian ghép nối: mã ghép nối hiện tại dành cho tuyến khác. mở trang tác nhân trong nhật ký để lấy mã ghép nối trên máy:

journal.cli.host.mcp.connect.pairing.unavailable = thời gian ghép nối: hiện không dùng được (không đọc được kho { $oauth_term })

journal.cli.host.mcp.connect.remote.heading = các tuyến { $term } khác đang hoạt động:

journal.cli.host.mcp.connect.uninitialized = nhật ký của bạn chưa được thiết lập trên máy tính này. chạy { $setup_cmd } trước.

journal.cli.host.mcp.help = cách dùng: { $syntax }{ $line_break }{ $line_break }tùy chọn:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }hiện trợ giúp này rồi thoát{ $line_break }{ $line_break }lệnh con:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_15 }chạy điểm cuối { $term }{ $line_break }{ $spaces_2 }{ $subcommand_9 }{ $spaces_12 }chạy kết nối cho tác nhân AI trên máy tính này{ $line_break }{ $spaces_2 }{ $subcommand_10 }{ $spaces_16 }hiện trạng thái điểm cuối { $term }{ $line_break }{ $spaces_2 }{ $subcommand_12 }{ $spaces_17 }quản lý bearer token của { $term }{ $line_break }{ $spaces_2 }{ $subcommand_14 }{ $spaces_15 }quản lý mã ghép nối cho tác nhân AI{ $line_break }{ $spaces_2 }{ $subcommand_15 }{ $spaces_17 }quản lý máy khách { $term_16 } đã đăng ký{ $line_break }{ $spaces_2 }{ $subcommand_17 }{ $spaces_12 }quản lý quyền kết nối{ $line_break }{ $spaces_2 }{ $subcommand_18 }{ $spaces_14 }hiện những gì các kết nối đã yêu cầu và kết quả của từng yêu cầu{ $line_break }{ $spaces_2 }{ $subcommand_20 }{ $spaces_17 }gọi thử một thao tác đọc { $term } mà không mở cổng{ $line_break }

journal.cli.host.mcp.help.v2 = cách dùng: { $syntax }{ $line_break }{ $line_break }tùy chọn:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }hiện thông báo trợ giúp này rồi thoát{ $line_break }{ $line_break }lệnh con:{ $line_break }{ $spaces_2 }{ $subcommand_0 }{ $spaces_15 }xem cách kết nối tác nhân lập trình trên máy và kiểm tra mức sẵn sàng của { $term } trên máy{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_15 }chạy điểm cuối { $term }{ $line_break }{ $spaces_2 }{ $subcommand_9 }{ $spaces_12 }chạy kết nối cho các tác nhân trên máy tính này{ $line_break }{ $spaces_2 }{ $subcommand_10 }{ $spaces_16 }hiện trạng thái điểm cuối { $term }{ $line_break }{ $spaces_2 }{ $subcommand_12 }{ $spaces_17 }quản lý bearer token { $term }{ $line_break }{ $spaces_2 }{ $subcommand_14 }{ $spaces_15 }quản lý mã ghép nối cho tác nhân{ $line_break }{ $spaces_2 }{ $subcommand_15 }{ $spaces_17 }quản lý máy khách { $term_16 } đã đăng ký{ $line_break }{ $spaces_2 }{ $subcommand_17 }{ $spaces_12 }quản lý quyền kết nối{ $line_break }{ $spaces_2 }{ $subcommand_18 }{ $spaces_14 }xem các kết nối đã yêu cầu gì và kết quả từng yêu cầu{ $line_break }{ $spaces_2 }{ $subcommand_20 }{ $spaces_17 }gọi thử một lượt đọc { $term } mà không mở cổng{ $line_break }

journal.cli.host.mcp.local.door.help = cách dùng: { $syntax }{ $line_break }{ $line_break }chạy kết nối cho tác nhân AI trên máy tính này.{ $line_break }{ $line_break }tùy chọn:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }hiện trợ giúp này rồi thoát{ $line_break }

journal.cli.host.mcp.local.door.local.door.is.not.compiled.into.this.build = { $command_solstone_journal_mcp_local_door } không được biên dịch vào bản dựng này

journal.cli.host.mcp.local.door.mcp.local.door.failed = mcp local-door gặp lỗi: { $class }

journal.cli.host.mcp.oauth.error.detail = { $command_solstone_journal_mcp } { $command } { $operation }: { $error }

journal.cli.host.mcp.oauth.help = cách dùng: { $syntax }{ $line_break }{ $line_break }quản lý máy khách { $term } đã đăng ký.{ $line_break }{ $line_break }tùy chọn:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }hiện trợ giúp này rồi thoát{ $line_break }{ $line_break }lệnh con:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_8 }liệt kê máy khách { $term } đã đăng ký{ $line_break }{ $spaces_2 }{ $subcommand_8 }{ $spaces_6 }thu hồi một máy khách { $term } đã đăng ký{ $line_break }

journal.cli.host.mcp.oauth.list.help = cách dùng: { $syntax }{ $line_break }{ $line_break }liệt kê máy khách { $term } đã đăng ký.{ $line_break }{ $line_break }tùy chọn:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }hiện trợ giúp này rồi thoát{ $line_break }

journal.cli.host.mcp.oauth.oauth.is.not.compiled.into.this.build = { $command_solstone_journal_mcp_oauth } không được biên dịch vào bản dựng này

journal.cli.host.mcp.oauth.oauth.revoke.no.such.oauth.client = { $command_solstone_journal_mcp_oauth_revoke }: không có máy khách { $literal_oauth } như vậy

journal.cli.host.mcp.oauth.revoke.help = cách dùng: { $syntax }{ $line_break }{ $line_break }thu hồi một máy khách { $term } đã đăng ký.{ $line_break }{ $line_break }tùy chọn:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_13 }hiện trợ giúp này rồi thoát{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_2 }máy khách cần thu hồi{ $line_break }

journal.cli.host.mcp.oauth.revoked.oauth.client = đã thu hồi máy khách { $literal_oauth } { $client_id }.

journal.cli.host.mcp.pairing.at.expires.at = hết hạn lúc { $expires_at }.

journal.cli.host.mcp.pairing.at.it.works.only.at.your.own.domain = chỉ dùng được tại tên miền riêng của bạn.

journal.cli.host.mcp.pairing.at.it.works.only.for.an.agent.on.this.computer = chỉ dùng được cho tác nhân AI trên máy tính này.

journal.cli.host.mcp.pairing.at.it.works.only.for.an.agent.on.this.computer.to = chỉ dùng được cho tác nhân AI trên máy tính này. để kết nối tác nhân theo cách khác, dùng { $literal_door } lan, { $literal_solstone_me } hoặc hostname.

journal.cli.host.mcp.pairing.at.it.works.only.for.an.agent.on.your.network = chỉ dùng được cho tác nhân AI trên mạng của bạn.

journal.cli.host.mcp.pairing.at.it.works.only.through.solstone.me = chỉ dùng được qua { $literal_solstone_me }.

journal.cli.host.mcp.pairing.at.pairing.generate.no.hostname.is.set.up.for.this.journal = { $command_solstone_journal_mcp_pairing_generate }: chưa thiết lập tên máy chủ cho nhật ký này. thiết lập trong trang tác nhân trước.

journal.cli.host.mcp.pairing.at.pairing.generate.this.journal.s.config.could.not.be.read = { $command_solstone_journal_mcp_pairing_generate }: không đọc được cấu hình của nhật ký này.

journal.cli.host.mcp.pairing.at.pairing.revoke.no.active.pairing.code.to.revoke = { $command_solstone_journal_mcp_pairing_revoke }: không có mã ghép nối nào đang hoạt động để hủy

journal.cli.host.mcp.pairing.at.revoked.the.active.pairing.code = đã hủy mã ghép nối đang hoạt động.

journal.cli.host.mcp.pairing.at.save.this.now.it.will.not.be.shown.again.and = lưu mã này ngay. mã sẽ không hiển thị lại và không thể lấy lại:

journal.cli.host.mcp.pairing.generate.help = cách dùng: { $syntax }{ $line_break }{ $line_break }tạo mã ghép nối cho tác nhân AI, có hiệu lực trong 10 phút và dùng một lần. mã chỉ hiển thị một lần.{ $line_break }{ $line_break }tùy chọn:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }hiện trợ giúp này rồi thoát{ $line_break }{ $spaces_2 }{ $flag } { $choices }{ $line_break }{ $spaces_24 }nơi mã có hiệu lực (mặc định: { $literal }, tác nhân trên máy tính này){ $line_break }

journal.cli.host.mcp.pairing.generated = đã tạo mã ghép nối, có hiệu lực trong 10 phút và dùng một lần.

journal.cli.host.mcp.pairing.help = cách dùng: { $syntax }{ $line_break }{ $line_break }quản lý mã ghép nối cho tác nhân AI.{ $line_break }{ $line_break }tùy chọn:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }hiện trợ giúp này rồi thoát{ $line_break }{ $line_break }lệnh con:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_4 }tạo mã ghép nối{ $line_break }{ $spaces_2 }{ $subcommand_7 }{ $spaces_6 }hủy mã ghép nối hiện tại{ $line_break }

journal.cli.host.mcp.pairing.pairing.is.not.compiled.into.this.build = { $command_solstone_journal_mcp_pairing } không được biên dịch vào bản dựng này

journal.cli.host.mcp.pairing.revoke.help = cách dùng: { $syntax }{ $line_break }{ $line_break }hủy mã ghép nối hiện tại.{ $line_break }{ $line_break }tùy chọn:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }hiện trợ giúp này rồi thoát{ $line_break }

journal.cli.host.mcp.permission.categories = loại dữ liệu:       { $categories }

journal.cli.host.mcp.permission.clear.help = cách dùng: { $syntax }{ $line_break }{ $line_break }xóa quyền của một kết nối.{ $line_break }{ $line_break }tùy chọn:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_11 }hiện trợ giúp này rồi thoát{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_8 }kết nối bearer-token, theo nhãn{ $line_break }{ $spaces_2 }{ $option_8 }{ $spaces_4 }kết nối { $term }, theo mã định danh máy khách{ $line_break }{ $spaces_2 }{ $option_11 }{ $spaces_2 }cùng với { $flag }, chọn quyền đã cấp khi một mã định danh máy khách có nhiều quyền{ $line_break }

journal.cli.host.mcp.permission.cleared.permission.for.connection = đã xóa quyền cho kết nối { $connection }.

journal.cli.host.mcp.permission.connection = kết nối:            { $connection }

journal.cli.host.mcp.permission.generation = số phiên bản quyền: { $generation }

journal.cli.host.mcp.permission.help = cách dùng: { $syntax }{ $line_break }{ $line_break }quản lý quyền kết nối.{ $line_break }{ $line_break }tùy chọn:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }hiện trợ giúp này rồi thoát{ $line_break }{ $line_break }lệnh con:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_8 }hiện quyền cho mọi kết nối hoặc một kết nối{ $line_break }{ $spaces_2 }{ $subcommand_7 }{ $spaces_9 }đặt quyền cho một kết nối{ $line_break }{ $spaces_2 }{ $subcommand_9 }{ $spaces_7 }xóa quyền của một kết nối{ $line_break }

journal.cli.host.mcp.permission.list.facets.v2 = { $state ->
    [paused] { $connection }{ $tab }số phiên bản quyền: { $generation }{ $tab }trạng thái: đã tạm dừng{ $tab }đọc: khía cạnh ({ $facets })
    [active] { $connection }{ $tab }số phiên bản quyền: { $generation }{ $tab }trạng thái: đang hoạt động{ $tab }đọc: khía cạnh ({ $facets })
   *[unknown] { $connection }{ $tab }số phiên bản quyền: { $generation }{ $tab }trạng thái: không rõ{ $tab }đọc: khía cạnh ({ $facets })
}

journal.cli.host.mcp.permission.list.none.v2 = { $state ->
    [paused] { $connection }{ $tab }số phiên bản quyền: { $generation }{ $tab }trạng thái: đã tạm dừng{ $tab }không có quyền đọc
    [active] { $connection }{ $tab }số phiên bản quyền: { $generation }{ $tab }trạng thái: đang hoạt động{ $tab }không có quyền đọc
   *[unknown] { $connection }{ $tab }số phiên bản quyền: { $generation }{ $tab }trạng thái: không rõ{ $tab }không có quyền đọc
}

journal.cli.host.mcp.permission.list.tiles.off = ô: tắt

journal.cli.host.mcp.permission.list.tiles.on = ô: bật

journal.cli.host.mcp.permission.list.tiles.only = { $connection }{ $tab }ô: bật (đọc và đề xuất)

journal.cli.host.mcp.permission.list.tiles.only.unreadable = { $connection }{ $tab }ô: không đọc được

journal.cli.host.mcp.permission.list.tiles.unreadable = ô: không đọc được

journal.cli.host.mcp.permission.list.whole.v2 = { $state ->
    [paused] { $connection }{ $tab }số phiên bản quyền: { $generation }{ $tab }trạng thái: đã tạm dừng{ $tab }đọc: { $literal_whole_journal }
    [active] { $connection }{ $tab }số phiên bản quyền: { $generation }{ $tab }trạng thái: đang hoạt động{ $tab }đọc: { $literal_whole_journal }
   *[unknown] { $connection }{ $tab }số phiên bản quyền: { $generation }{ $tab }trạng thái: không rõ{ $tab }đọc: { $literal_whole_journal }
}

journal.cli.host.mcp.permission.no.mcp.connection.permissions.configured = chưa cấu hình quyền kết nối { $literal_mcp } nào.

journal.cli.host.mcp.permission.no.permission.was.configured.for.connection = chưa cấu hình quyền cho kết nối { $connection }.

journal.cli.host.mcp.permission.permission.clear = { $command_solstone_journal_mcp_permission_clear }: { $error }

journal.cli.host.mcp.permission.permission.management.is.not.compiled.into.this.build = tính năng quản lý { $command_solstone_journal_mcp_permission } không được biên dịch vào bản dựng này

journal.cli.host.mcp.permission.permission.no.permission.configured = quyền:              chưa cấu hình quyền nào

journal.cli.host.mcp.permission.permission.set = { $command_solstone_journal_mcp_permission_set }: { $error }

journal.cli.host.mcp.permission.permission.set.choose.a.category.from = { $command_solstone_journal_mcp_permission_set }: chọn một loại dữ liệu từ { $categories }

journal.cli.host.mcp.permission.permission.set.choose.places.precision = { $command_solstone_journal_mcp_permission_set }: chọn mức chi tiết địa điểm từ { $levels }

journal.cli.host.mcp.permission.permission.set.places.precision.requires.places = { $command_solstone_journal_mcp_permission_set }: { $flag } cần { $category_flag }

journal.cli.host.mcp.permission.permission.show = { $command_solstone_journal_mcp_permission_show }: { $error }

journal.cli.host.mcp.permission.places.precision = chi tiết địa điểm: { $precision }

journal.cli.host.mcp.permission.read.no.read.permission.configured = đọc:{ $space_7 }         chưa cấu hình quyền đọc

journal.cli.host.mcp.permission.scope.facets = phạm vi đọc:        khía cạnh ({ $facets })

journal.cli.host.mcp.permission.scope.whole = phạm vi đọc:        { $literal_whole_journal }

journal.cli.host.mcp.permission.set.facet.requires.category = { $command_solstone_journal_mcp_permission_set }: { $flag_facet } cần { $flag_preset } hoặc ít nhất một { $flag_category }

journal.cli.host.mcp.permission.set.help.places.precision = { $spaces_2 }{ $option }{ $spaces_2 }mức chi tiết vị trí khi đặt { $flag }: { $values } (mặc định: { $default }){ $line_break }

journal.cli.host.mcp.permission.set.help.tiles = { $spaces_2 }{ $opt_preset }{ $spaces_5 }áp dụng { $val_everyday } hoặc { $val_everything } (gồm cả ô khi có){ $line_break }{ $spaces_2 }{ $opt_tiles }{ $spaces_13 }cho phép đọc tệp ô và đề xuất ô (tắt trừ khi truyền { $flag_preset } hoặc { $opt_tiles }; mỗi lần { $sub_set } thay thế quyền hiện có){ $line_break }{ $spaces_2 }{ $opt_no_tiles }{ $spaces_10 }tắt ô khi dùng { $flag_preset } hoặc { $flag_category } (dùng { $sub_clear } để xóa mọi quyền){ $line_break }

journal.cli.host.mcp.permission.set.help.v3 = cách dùng: { $syntax }{ $line_break }{ $spaces_43 }{ $syntax_4 }{ $line_break }{ $spaces_43 }{ $syntax_5 }{ $line_break }{ $line_break }đặt quyền cho một kết nối.{ $line_break }{ $line_break }tùy chọn:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_11 }hiện trợ giúp này rồi thoát{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_8 }kết nối bearer-token, theo nhãn{ $line_break }{ $spaces_2 }{ $option_11 }{ $spaces_4 }kết nối { $term }, theo mã định danh máy khách{ $line_break }{ $spaces_2 }{ $option_14 }{ $spaces_2 }cùng với { $flag }, chọn quyền đã cấp khi một mã định danh máy khách có nhiều quyền{ $line_break }{ $spaces_2 }{ $option_16 }{ $spaces_2 }loại dữ liệu mà kết nối này được đọc (lặp lại cho từng loại){ $line_break }{ $spaces_2 }{ $option_17 }{ $spaces_8 }với thao tác đọc nhật ký, chỉ khía cạnh này theo tên; lặp lại để thêm (mặc định: toàn bộ nhật ký){ $line_break }

journal.cli.host.mcp.permission.set.mcp.read.permission.for.connection.generation = đã đặt quyền đọc { $literal_mcp } cho kết nối { $connection } (số phiên bản quyền { $generation }).

journal.cli.host.mcp.permission.set.preset.conflict = { $command_solstone_journal_mcp_permission_set }: không dùng chung { $flag_preset } với { $flag_category } hoặc { $flag_places_precision }

journal.cli.host.mcp.permission.set.preset.invalid = { $command_solstone_journal_mcp_permission_set }: chọn gói cấu hình sẵn từ { $values }

journal.cli.host.mcp.permission.set.tiles.only = đã đặt quyền ô { $literal_mcp } cho kết nối { $connection }.

journal.cli.host.mcp.permission.set.tiles.unavailable = { $command_solstone_journal_mcp_permission_set }: quyền ô không được biên dịch trong bản dựng này

journal.cli.host.mcp.permission.show.help = cách dùng: { $syntax }{ $line_break }{ $line_break }hiện quyền cho mọi kết nối hoặc cho một kết nối.{ $line_break }{ $line_break }tùy chọn:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_11 }hiện trợ giúp này rồi thoát{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_8 }kết nối bearer-token, theo nhãn{ $line_break }{ $spaces_2 }{ $option_8 }{ $spaces_4 }kết nối { $term }, theo mã định danh máy khách{ $line_break }{ $spaces_2 }{ $option_11 }{ $spaces_2 }cùng với { $flag }, chọn quyền đã cấp khi một mã định danh máy khách có nhiều quyền{ $line_break }

journal.cli.host.mcp.permission.status = { $state ->
    [paused] trạng thái: đã tạm dừng
    [active] trạng thái: đang hoạt động
   *[unknown] trạng thái: không rõ
}

journal.cli.host.mcp.permission.tiles.off = ô: tắt

journal.cli.host.mcp.permission.tiles.on = ô: bật (đọc và đề xuất)

journal.cli.host.mcp.permission.tiles.unreadable = ô: không đọc được (xem như tắt)

journal.cli.host.mcp.probe.help = cách dùng: { $syntax }{ $line_break }{ $spaces_34 }{ $flag } { $argument } { $flag_6 } { $term }{ $line_break }{ $line_break }gọi thử một thao tác đọc { $term_8 } như một kết nối mà không mở cổng.{ $line_break }{ $line_break }tùy chọn:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_11 }hiện trợ giúp này rồi thoát{ $line_break }{ $spaces_2 }{ $option_12 }{ $spaces_8 }kết nối bearer-token, theo nhãn{ $line_break }{ $spaces_2 }{ $option_14 }{ $spaces_4 }kết nối { $term_16 }, theo mã định danh máy khách{ $line_break }{ $spaces_2 }{ $option_17 }{ $spaces_2 }cùng với { $flag_18 }, chọn quyền đã cấp khi một mã định danh máy khách có nhiều quyền{ $line_break }{ $spaces_2 }{ $option_19 }{ $spaces_10 }công cụ cần gọi{ $line_break }{ $spaces_2 }{ $option_21 }{ $spaces_5 }đối số của công cụ, dạng đối tượng { $term }{ $line_break }

journal.cli.host.mcp.service.help = cách dùng: { $syntax }{ $line_break }{ $line_break }chạy điểm cuối { $term }.{ $line_break }{ $line_break }tùy chọn:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }hiện trợ giúp này rồi thoát{ $line_break }

journal.cli.host.mcp.service.mcp.service.failed = dịch vụ mcp gặp lỗi: { $class }

journal.cli.host.mcp.service.service.is.not.compiled.into.this.build = { $command_solstone_journal_mcp_service } không được biên dịch vào bản dựng này

journal.cli.host.mcp.status.capability.compiled.in.true = khả năng đã được biên dịch vào: có

journal.cli.host.mcp.status.capability.disabled = khả năng: đã tắt

journal.cli.host.mcp.status.capability.enabled = khả năng: đã bật

journal.cli.host.mcp.status.capability.error = khả năng: lỗi

journal.cli.host.mcp.status.help = cách dùng: { $syntax }{ $line_break }{ $line_break }hiện trạng thái điểm cuối { $term }.{ $line_break }{ $line_break }tùy chọn:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }hiện trợ giúp này rồi thoát{ $line_break }

journal.cli.host.mcp.status.lan.disabled = lối kết nối lan: đang tắt tại cổng { $port }

journal.cli.host.mcp.status.lan.enabled = lối kết nối lan: đã bật tại cổng { $port }

journal.cli.host.mcp.status.local.disabled = lối kết nối trên máy: chưa bật tại { $resource }

journal.cli.host.mcp.status.local.enabled = lối kết nối trên máy: đã bật tại { $resource }

journal.cli.host.mcp.status.mcp.capability.config.status.only.this.does.not.report.service = chỉ là trạng thái khả năng/cấu hình { $literal_mcp }; không báo việc dịch vụ đang chạy hay không.

journal.cli.host.mcp.status.status.could.not.read.bearer.token.ledger = { $command_solstone_journal_mcp_status }: không đọc được sổ bearer token: { $error }

journal.cli.host.mcp.status.status.could.not.read.mcp.capability.configuration = { $command_solstone_journal_mcp_status }: không đọc được cấu hình khả năng { $literal_mcp }: { $error }

journal.cli.host.mcp.status.status.is.not.compiled.into.this.build = { $command_solstone_journal_mcp_status } không được biên dịch vào bản dựng này

journal.cli.host.mcp.status.status.mcp.capability.configuration.is.invalid = { $command_solstone_journal_mcp_status }: cấu hình khả năng { $literal_mcp } không hợp lệ: { $error }

journal.cli.host.mcp.status.token.count = số token: { $count }

journal.cli.host.mcp.status.token.unavailable = số token: không có sẵn

journal.cli.host.mcp.token.create.help = cách dùng: { $syntax }{ $line_break }{ $line_break }tạo bearer token cho một kết nối. token chỉ hiển thị một lần.{ $line_break }{ $line_break }tùy chọn:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }hiện trợ giúp này rồi thoát{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_2 }tên cho kết nối dùng token này{ $line_break }

journal.cli.host.mcp.token.created.bearer.token.for.label = đã tạo bearer token cho nhãn { $label }.

journal.cli.host.mcp.token.grant.before.the.agent.connects.an.agent.that.connected.first = cấp quyền trước khi tác nhân kết nối. tác nhân đã kết nối trước sẽ giữ danh sách công cụ cũ cho đến khi kết nối lại.

journal.cli.host.mcp.token.help = cách dùng: { $syntax }{ $line_break }{ $line_break }quản lý bearer token của { $term }.{ $line_break }{ $line_break }tùy chọn:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }hiện trợ giúp này rồi thoát{ $line_break }{ $line_break }lệnh con:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_6 }tạo bearer token cho một kết nối{ $line_break }{ $spaces_2 }{ $subcommand_8 }{ $spaces_8 }liệt kê token{ $line_break }{ $spaces_2 }{ $subcommand_10 }{ $spaces_6 }thu hồi token{ $line_break }

journal.cli.host.mcp.token.list.help = cách dùng: { $syntax }{ $line_break }{ $line_break }liệt kê nhãn và thời điểm tạo của từng token.{ $line_break }{ $line_break }tùy chọn:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }hiện trợ giúp này rồi thoát{ $line_break }

journal.cli.host.mcp.token.revoke.help = cách dùng: { $syntax }{ $line_break }{ $line_break }thu hồi bearer token cho một nhãn.{ $line_break }{ $line_break }tùy chọn:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }hiện trợ giúp này rồi thoát{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_2 }nhãn của token cần thu hồi{ $line_break }

journal.cli.host.mcp.token.revoked.bearer.token.for.label = đã thu hồi bearer token cho nhãn { $label }.

journal.cli.host.mcp.token.save.this.token.now.it.will.not.be.shown.again = lưu token này ngay. token sẽ không hiển thị lại và không thể lấy lại:

journal.cli.host.mcp.token.token.management.is.not.compiled.into.this.build = tính năng quản lý { $command_solstone_journal_mcp_token } không được biên dịch vào bản dựng này

journal.cli.host.mcp.token.until.you.grant.it.read.access.an.agent.using.this = cho đến khi bạn đặt quyền cho token này, tác nhân dùng token này chỉ thấy { $literal_save_memory } và { $literal_recall_memory }. để áp dụng gói cấu hình sẵn hàng ngày cho việc đọc nhật ký, cùng với đọc và đề xuất ô khi có sẵn (thêm { $literal_facet } NAME để giới hạn việc đọc nhật ký vào khía cạnh đó; ô vẫn bao gồm toàn bộ nhật ký):

journal.cli.host.mcp.usage = cách dùng: { $syntax }{ $line_break }

journal.cli.host.mcp.usage.v2 = cách dùng: { $syntax }{ $line_break }

journal.cli.host.navigate.error.is.no.longer.supported.put.facet.selection.in.the.destination.url.for = { $command }: lỗi: { $option } không còn được hỗ trợ. đặt lựa chọn khía cạnh trong { $term } đích; ví dụ: { $path }

journal.cli.host.navigate.help = cách dùng: { $syntax }{ $line_break }{ $line_break }điều hướng trình duyệt đến một đường dẫn.{ $line_break }{ $line_break }đối số theo vị trí:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_18 }đường dẫn { $term } cần điều hướng đến.{ $line_break }{ $line_break }tùy chọn:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }hiện trợ giúp này rồi thoát{ $line_break }

journal.cli.host.navigate.print.navigation.navigate.path = điều hướng: { $path }

journal.cli.host.navigate.run.navigate.callosum.socket.unavailable.path = solstone journal navigate: lỗi: socket { $literal_1 } không có sẵn: { $path }

journal.cli.host.navigate.run.navigate.failed.encode.callosum.request = solstone journal navigate: lỗi: không mã hóa được yêu cầu { $literal_1 }: { $error }

journal.cli.host.navigate.usage = cách dùng: { $syntax }{ $line_break }

journal.cli.host.open.help = cách dùng: { $syntax }{ $line_break }{ $line_break }mở nhật ký của bạn trong trình duyệt bằng một liên kết dùng một lần.{ $line_break }{ $line_break }đối số theo vị trí:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_10 }trang cần mở (mặc định: /){ $line_break }{ $line_break }tùy chọn:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_4 }hiện trợ giúp này rồi thoát{ $line_break }{ $spaces_2 }{ $option_8 }{ $spaces_3 }in liên kết dùng một lần thay vì mở trình duyệt{ $line_break }

journal.cli.host.open.mint.could.not.make.link = nhật ký của bạn không tạo được liên kết: { $error }

journal.cli.host.open.mint.could.not.make.link.try = nhật ký của bạn không tạo được liên kết. thử lại.

journal.cli.host.open.mint.response.from.could.not.be = không đọc được phản hồi từ nhật ký của bạn. thử lại.

journal.cli.host.open.run.browser.could.not.be.opened = không mở được trình duyệt ở đây. chạy lại lệnh này với { $literal_1 } rồi mở liên kết in ra trong vòng một phút.

journal.cli.host.open.run.open.it.from.another.computer = để mở nhật ký từ máy tính khác, trước tiên chuyển tiếp các cổng của nhật ký qua { $literal_1 } rồi giữ terminal đó mở:

journal.cli.host.open.run.open.url.path = mở nhật ký của bạn: { $url }{ $path }

journal.cli.host.open.socket.linux.down.isn.t.running.for.this = nhật ký của bạn chưa chạy cho tài khoản này trên máy tính này nên không có gì để mở. khởi động bằng { $literal_1 }.

journal.cli.host.open.socket.linux.old.running.older.than.this.command = nhật ký đang chạy cũ hơn lệnh này. khởi động lại bằng { $literal_1 }, sau đó { $literal_2 }, rồi thử lại.

journal.cli.host.open.socket.mac.down.isn.t.running.for.this = nhật ký của bạn chưa chạy cho tài khoản này trên máy tính này nên không có gì để mở. mở ứng dụng journal để khởi động.

journal.cli.host.open.socket.mac.old.running.older.than.this.command = nhật ký đang chạy cũ hơn lệnh này. thoát ứng dụng journal, mở lại rồi thử lại.

journal.cli.host.open.socket.windows.down.isn.t.running.for.this = nhật ký của bạn chưa chạy cho tài khoản này trên máy tính này nên không có gì để mở. khởi động từ ứng dụng journal rồi thử lại.

journal.cli.host.open.socket.windows.old.running.older.than.this.command = nhật ký đang chạy cũ hơn lệnh này. khởi động lại từ ứng dụng journal rồi thử lại.

journal.cli.host.open.usage = cách dùng: { $syntax }{ $line_break }

journal.cli.host.parser.convey.argument.journal.expected.one.argument = { $command }: lỗi: đối số { $flag }: cần một đối số

journal.cli.host.parser.convey.argument.port.expected.one.argument = { $command }: lỗi: đối số { $flag }: cần một đối số

journal.cli.host.parser.convey.argument.port.invalid.int.value = { $command }: lỗi: đối số { $flag }: giá trị số nguyên không hợp lệ

journal.cli.host.parser.convey.argument.port.invalid.int.value.value = { $command }: lỗi: đối số { $flag }: giá trị số nguyên không hợp lệ: "{ $value }"

journal.cli.host.parser.convey.argument.port.must.be.between.n1.and.n65535 = { $command }: lỗi: đối số { $flag }: phải từ 1 đến 65.535

journal.cli.host.parser.convey.the.following.arguments.are.required.port = { $command }: lỗi: thiếu đối số bắt buộc: { $flag }

journal.cli.host.parser.convey.unrecognized.arguments.arguments = { $command }: lỗi: đối số không nhận diện được: { $arguments }

journal.cli.host.parser.cortex.unrecognized.arguments.arguments = { $command }: lỗi: đối số không nhận diện được: { $arguments }

journal.cli.host.parser.direct.port.value.argument.direct.port.invalid.int.value.value = { $command }: lỗi: đối số { $flag }: giá trị số nguyên không hợp lệ: "{ $value }"

journal.cli.host.parser.direct.port.value.argument.direct.port.must.be.between.n1.and.n65535 = { $command }: lỗi: đối số { $flag }: phải từ 1 đến 65.535

journal.cli.host.parser.grab.argument.out.expected.one.argument = { $command }: lỗi: đối số { $flag }: cần một đối số

journal.cli.host.parser.grab.path.tokens.must.be.valid.unicode = { $command }: lỗi: các token đường dẫn phải là Unicode hợp lệ

journal.cli.host.parser.grab.unrecognized.arguments.arguments = { $command }: lỗi: đối số không nhận diện được: { $arguments }

journal.cli.host.parser.mcp.activity.expected.argument.after.name = { $command }: lỗi: cần đối số sau { $name }

journal.cli.host.parser.mcp.activity.limit.must.be.between.n1.and.n1000 = { $command }: lỗi: { $flag } phải từ 1 đến 1.000

journal.cli.host.parser.mcp.activity.must.be.nonempty.name = { $command }: lỗi: { $name } không được rỗng

journal.cli.host.parser.mcp.activity.unknown.option.accepted.token.oauth.created.tool.outcome.day.from.day.to.limit.json.other = { $command }: lỗi: tùy chọn không rõ { $other }; các tùy chọn được nhận: { $flag }, { $flag_2 }, { $flag_3 }, { $flag_4 }, { $flag_5 }, { $flag_6 }, { $flag_7 }, { $flag_8 }, { $flag_9 }

journal.cli.host.parser.mcp.connect.unexpected.arg = { $command }: lỗi: đối số không nhận diện được cho { $subcommand }: { $value }

journal.cli.host.parser.mcp.invalid.mcp.command.value = { $command }: lỗi: lệnh { $term } không hợp lệ: { $value }

journal.cli.host.parser.mcp.oauth.client.id.client.id.must.be.valid.utf.n8.and.nonempty = { $command }: lỗi: client-id phải là { $term } hợp lệ và không rỗng

journal.cli.host.parser.mcp.oauth.client.id.expected.exactly.one.client.id.client.id.argument = { $command }: lỗi: cần đúng một đối số { $flag } { $argument }

journal.cli.host.parser.mcp.oauth.client.id.the.following.arguments.are.required.client.id.client.id = { $command }: lỗi: thiếu đối số bắt buộc: { $flag } { $argument }

journal.cli.host.parser.mcp.oauth.invalid.mcp.oauth.command.value = { $command }: lỗi: lệnh { $term } oauth không hợp lệ: { $value }

journal.cli.host.parser.mcp.oauth.the.following.arguments.are.required.list.revoke = { $command }: lỗi: thiếu đối số bắt buộc: { $literal }, { $literal_2 }

journal.cli.host.parser.mcp.pairing.expected.optional.door.local.lan.solstone.me.hostname.argument = { $command }: lỗi: cần đối số { $syntax } tùy chọn

journal.cli.host.parser.mcp.pairing.invalid.mcp.pairing.command.value = { $command }: lỗi: lệnh ghép nối { $term } không hợp lệ: { $value }

journal.cli.host.parser.mcp.pairing.the.following.arguments.are.required.generate.revoke = { $command }: lỗi: thiếu đối số bắt buộc: { $literal }, { $literal_2 }

journal.cli.host.parser.mcp.pairing.unknown.door.choose.one.of.local.lan.solstone.me.hostname = { $command }: lỗi: lối kết nối không rõ, chọn một trong { $literal }, { $literal_2 }, { $literal_3 }, { $literal_4 }

journal.cli.host.parser.mcp.permission.invalid.mcp.permission.command.value = { $command }: lỗi: lệnh quyền { $term } không hợp lệ: { $value }

journal.cli.host.parser.mcp.permission.set.at.least.one.category.is.required = { $command }: lỗi: cần ít nhất một { $flag }

journal.cli.host.parser.mcp.permission.set.category.must.be.nonempty = { $command }: lỗi: loại dữ liệu không được rỗng

journal.cli.host.parser.mcp.permission.set.category.must.be.valid.utf.n8.and.nonempty = { $command }: lỗi: loại dữ liệu phải là { $term } hợp lệ và không rỗng

journal.cli.host.parser.mcp.permission.set.choice.required = { $command }: lỗi: truyền { $flag_preset }, ít nhất một { $flag_category } hoặc { $flag_tiles }

journal.cli.host.parser.mcp.permission.set.expected.argument.after.category = { $command }: lỗi: cần đối số sau { $flag }

journal.cli.host.parser.mcp.permission.set.expected.argument.after.facet = { $command }: lỗi: cần đối số sau { $flag }

journal.cli.host.parser.mcp.permission.set.expected.argument.after.places.precision = { $command }: lỗi: cần đối số sau { $flag }

journal.cli.host.parser.mcp.permission.set.expected.argument.after.preset = { $command }: lỗi: cần đối số sau { $flag }

journal.cli.host.parser.mcp.permission.set.facet.name.must.be.nonempty = { $command }: lỗi: tên khía cạnh không được rỗng

journal.cli.host.parser.mcp.permission.set.facet.name.must.be.valid.utf.n8.and.nonempty = { $command }: lỗi: tên khía cạnh phải là { $term } hợp lệ và không rỗng

journal.cli.host.parser.mcp.permission.set.notiles.alone = { $command }: lỗi: { $flag_no_tiles } cần { $flag_preset } hoặc ít nhất một { $flag_category }; dùng { $sub_clear } để xóa mọi quyền

journal.cli.host.parser.mcp.permission.set.places.precision.must.be.nonempty = { $command }: lỗi: mức chi tiết địa điểm không được rỗng

journal.cli.host.parser.mcp.permission.set.places.precision.must.be.valid.utf.n8.and.nonempty = { $command }: lỗi: mức chi tiết địa điểm phải là { $term } hợp lệ và không rỗng

journal.cli.host.parser.mcp.permission.set.places.precision.repeated = { $command }: lỗi: { $flag } chỉ truyền được một lần

journal.cli.host.parser.mcp.permission.set.preset.nonempty = { $command }: lỗi: gói cấu hình sẵn phải là { $term } hợp lệ và không để trống

journal.cli.host.parser.mcp.permission.set.preset.repeated = { $command }: lỗi: { $flag } chỉ truyền được một lần

journal.cli.host.parser.mcp.permission.set.tiles.conflict = { $command }: lỗi: không dùng chung { $flag_tiles } và { $flag_no_tiles }

journal.cli.host.parser.mcp.permission.the.following.arguments.are.required.show.set.clear = { $command }: lỗi: thiếu đối số bắt buộc: { $literal }, { $literal_2 }, { $literal_3 }

journal.cli.host.parser.mcp.probe.arguments.is.required = { $command }: lỗi: cần { $flag }

journal.cli.host.parser.mcp.probe.expected.argument.after.arguments = { $command }: lỗi: cần đối số sau { $flag }

journal.cli.host.parser.mcp.probe.expected.argument.after.tool = { $command }: lỗi: cần đối số sau { $flag }

journal.cli.host.parser.mcp.probe.tool.is.required = { $command }: lỗi: cần { $flag }

journal.cli.host.parser.mcp.required.v2 = { $command }: lỗi: thiếu các đối số bắt buộc: { $literal_0 }, { $literal }, { $literal_2 }, { $literal_3 }, { $literal_4 }, { $literal_5 }, { $literal_6 }, { $literal_7 }, { $literal_8 }, { $literal_9 }

journal.cli.host.parser.mcp.target.created.cannot.be.used.with.token = { $command }: lỗi: { $flag } không dùng được cùng với { $flag_2 }

journal.cli.host.parser.mcp.target.created.timestamp.must.be.nonempty = { $command }: lỗi: dấu thời gian tạo không được rỗng

journal.cli.host.parser.mcp.target.created.timestamp.must.be.valid.utf.n8.and.nonempty = { $command }: lỗi: dấu thời gian tạo phải là { $term } hợp lệ và không rỗng

journal.cli.host.parser.mcp.target.expected.argument.after.created = { $command }: lỗi: cần đối số sau { $flag }

journal.cli.host.parser.mcp.target.expected.argument.after.oauth = { $command }: lỗi: cần đối số sau { $flag }

journal.cli.host.parser.mcp.target.expected.argument.after.token = { $command }: lỗi: cần đối số sau { $flag }

journal.cli.host.parser.mcp.target.oauth.client.id.must.be.nonempty = { $command }: lỗi: client-id oauth không được rỗng

journal.cli.host.parser.mcp.target.oauth.client.id.must.be.valid.utf.n8.and.nonempty = { $command }: lỗi: client-id oauth phải là { $term } hợp lệ và không rỗng

journal.cli.host.parser.mcp.target.one.of.token.or.oauth.is.required = { $command }: lỗi: cần { $flag } hoặc { $flag_2 }

journal.cli.host.parser.mcp.target.specify.either.token.or.oauth.not.both = { $command }: lỗi: chỉ truyền { $flag } hoặc { $flag_2 }, không truyền cả hai

journal.cli.host.parser.mcp.target.token.label.must.be.nonempty = { $command }: lỗi: nhãn token không được rỗng

journal.cli.host.parser.mcp.target.token.label.must.be.valid.utf.n8.and.nonempty = { $command }: lỗi: nhãn token phải là { $term } hợp lệ và không rỗng

journal.cli.host.parser.mcp.target.unexpected.argument.option = { $command }: lỗi: đối số không mong đợi: { $option }

journal.cli.host.parser.mcp.the.following.arguments.are.required.service.local.door.status.token.pairing.oauth.permission.activity.probe = { $command }: lỗi: thiếu đối số bắt buộc: { $literal }, { $literal_2 }, { $literal_3 }, { $literal_4 }, { $literal_5 }, { $literal_6 }, { $literal_7 }, { $literal_8 }, { $literal_9 }

journal.cli.host.parser.mcp.token.invalid.mcp.token.command.value = { $command }: lỗi: lệnh token { $term } không hợp lệ: { $value }

journal.cli.host.parser.mcp.token.label.expected.exactly.one.label.label.argument = { $command }: lỗi: cần đúng một đối số { $flag } { $argument }

journal.cli.host.parser.mcp.token.label.label.must.be.valid.utf.n8.and.nonempty = { $command }: lỗi: nhãn phải là { $term } hợp lệ và không rỗng

journal.cli.host.parser.mcp.token.label.the.following.arguments.are.required.label.label = { $command }: lỗi: thiếu đối số bắt buộc: { $flag } { $argument }

journal.cli.host.parser.mcp.token.the.following.arguments.are.required.create.list.revoke = { $command }: lỗi: thiếu đối số bắt buộc: { $literal }, { $literal_2 }, { $literal_3 }

journal.cli.host.parser.schedule.unrecognized.arguments.arguments = { $command }: lỗi: đối số không nhận diện được: { $arguments }

journal.cli.host.parser.spl.invalid.choice.choose.from.service.value = { $command }: lỗi: lựa chọn không hợp lệ: { $value } (chọn từ { $literal })

journal.cli.host.parser.spl.the.following.arguments.are.required.service = { $command }: lỗi: thiếu đối số bắt buộc: { $literal }

journal.cli.host.parser.spl.unrecognized.arguments.arguments = { $command }: lỗi: đối số không nhận diện được: { $arguments }

journal.cli.host.parser.supervisor.argument.direct.port.cannot.be.repeated = { $command }: lỗi: đối số { $flag }: không được lặp lại

journal.cli.host.parser.supervisor.argument.direct.port.expected.one.argument = { $command }: lỗi: đối số { $flag }: cần một đối số

journal.cli.host.parser.supervisor.argument.direct.port.invalid.int.value = { $command }: lỗi: đối số { $flag }: giá trị số nguyên không hợp lệ

journal.cli.host.parser.validate.day.day.must.be.eight.digits.yyyymmdd.got.value = { $command }: lỗi: ngày phải gồm tám chữ số ({ $argument }), nhưng nhận { $value }

journal.cli.host.process.admission = không cho phép tiến trình nhật ký chạy: { $error }

journal.cli.host.read.error.error.solstone.observe.utils.error.reading = { $literal_error_solstone_observe_utils }: lỗi đọc { $path }: { $error }

journal.cli.host.render.oauth.store.error.no.active.pairing.code = { $command_solstone_journal_mcp } { $command } { $operation }: không có mã ghép nối nào đang hoạt động

journal.cli.host.render.oauth.store.error.no.such.oauth.client = { $command_solstone_journal_mcp } { $command } { $operation }: không có máy khách { $literal_oauth } như vậy

journal.cli.host.render.supervisor.host.outcome.supervisor.failed.to.boot = supervisor không khởi động được: { $reason }

journal.cli.host.render.supervisor.host.outcome.supervisor.lifecycle.shutdown.failed.cause.readiness.self.heartbeat.identity = không tắt được vòng đời supervisor: cause={ $cause }, readiness={ $readiness }, self_heartbeat={ $self_heartbeat }, identity={ $identity }

journal.cli.host.render.token.store.error.token = { $command_solstone_journal_mcp_token } { $operation }: { $error }

journal.cli.host.render.token.store.error.token.a.bearer.token.already.exists.for.label = { $command_solstone_journal_mcp_token } { $operation }: đã có bearer token cho nhãn { $label }

journal.cli.host.render.token.store.error.token.invalid.label = { $command_solstone_journal_mcp_token } { $operation }: nhãn không hợp lệ: { $error }

journal.cli.host.render.token.store.error.token.no.bearer.token.exists.for.label = { $command_solstone_journal_mcp_token } { $operation }: không có bearer token cho nhãn { $label }

journal.cli.host.resolve.connection.key.solstone.journal.mcp.failed.to.query.oauth.store = { $command_solstone_journal_mcp }: không truy vấn được kho oauth: { $e }

journal.cli.host.resolve.connection.key.solstone.journal.mcp.failed.to.query.token.store = { $command_solstone_journal_mcp }: không truy vấn được kho token: { $e }

journal.cli.host.resolve.connection.key.solstone.journal.mcp.multiple.oauth.grants.matched.client.id.specify = { $command_solstone_journal_mcp }: nhiều quyền đã cấp { $literal_oauth } khớp với { $literal_client_id } { $client_id }; chỉ rõ { $literal_created } { $timestamp_arg }

journal.cli.host.resolve.connection.key.solstone.journal.mcp.no.bearer.token.exists.for.label = { $command_solstone_journal_mcp }: không có bearer token cho nhãn { $label }

journal.cli.host.resolve.connection.key.solstone.journal.mcp.no.oauth.grant.found.matching.client.id = { $command_solstone_journal_mcp }: không tìm thấy quyền đã cấp { $literal_oauth } nào khớp { $literal_client_id } { $client_id }

journal.cli.host.schedule.help = cách dùng: { $syntax }{ $line_break }{ $line_break }hiện các tác vụ theo lịch chạy{ $line_break }{ $line_break }tùy chọn:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }hiện trợ giúp này rồi thoát{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_2 }bật đầu ra chi tiết{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_4 }bật log gỡ lỗi{ $line_break }

journal.cli.host.schedule.usage = cách dùng: { $syntax }{ $line_break }

journal.cli.host.sense.help = cách dùng: { $syntax }{ $line_break }{ $spaces_20 }{ $syntax_4 }{ $line_break }{ $spaces_20 }{ $syntax_5 }{ $line_break }{ $line_break }xử lý các tệp mới đến hoặc tệp của một ngày cụ thể{ $line_break }{ $line_break }tùy chọn:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }hiện trợ giúp này rồi thoát{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_13 }xử lý tệp của ngày cụ thể (định dạng { $argument }) thay vì cập nhật theo thư mục{ $line_break }{ $spaces_2 }{ $option_12 }{ $spaces_2 }số tác vụ mô tả màn hình chạy đồng thời tối đa khi dùng { $flag } (mặc định: 1).{ $line_break }{ $spaces_2 }{ $flag_14 } { $choices }{ $line_break }{ $spaces_24 }xóa đầu ra màn hình hoặc âm thanh hiện có mà bản gốc vẫn còn, rồi xử lý lại (cần { $flag }){ $line_break }{ $spaces_2 }{ $option_17 }{ $spaces_5 }lọc theo đoạn cụ thể (định dạng { $argument_19 }, cần { $flag }){ $line_break }{ $spaces_2 }{ $option_20 }{ $spaces_7 }lọc theo luồng dữ liệu cụ thể (cần { $flag }){ $line_break }{ $spaces_2 }{ $option_22 }{ $spaces_13 }hiện những gì sẽ được xử lý (hoặc xóa khi dùng { $flag_14 }) mà không thay đổi gì{ $line_break }{ $spaces_2 }{ $option_23 }{ $spaces_9 }bật đầu ra chi tiết{ $line_break }{ $spaces_2 }{ $option_25 }{ $spaces_11 }bật log gỡ lỗi{ $line_break }

journal.cli.host.sense.help.unfinished = { $spaces_2 }{ $option }{ $spaces_10 }cùng với { $flag } { $kinds }, hoàn tất phần chưa có bản chép lời hay mô tả và giữ nguyên phần còn lại

journal.cli.host.sense.sense.batch.failed = lô sense gặp lỗi: { $error }

journal.cli.host.sense.sense.parent.loss.admission.failed = bước cho phép chạy sense khi mất tiến trình cha gặp lỗi: { $error }

journal.cli.host.sense.service.sense.service.failed = dịch vụ sense gặp lỗi: { $class }

journal.cli.host.sense.usage = cách dùng: { $syntax }{ $line_break }{ $spaces_20 }{ $syntax_4 }{ $line_break }{ $spaces_20 }{ $syntax_5 }{ $line_break }

journal.cli.host.service.argument.port = lỗi: đối số không mong đợi "{ $text }"; truyền cổng dạng { $flag } { $port }

journal.cli.host.service.argument.range = lỗi: đối số không mong đợi "{ $text }"; truyền cổng từ 1 đến 65.535 dạng { $flag } { $argument }

journal.cli.host.service.argument.unexpected = lỗi: đối số không mong đợi "{ $text }"; truyền cổng dạng { $flag } { $argument }

journal.cli.host.service.conflicting.absent.systemd.state = trạng thái vắng mặt của { $systemd } bị mâu thuẫn

journal.cli.host.service.could.not.clear.the.service.s.ready.state = không xóa được trạng thái sẵn sàng của dịch vụ: { $error }

journal.cli.host.service.could.not.find.the.solstone.installation.from = không tìm thấy bản cài { $solstone } từ { $path }

journal.cli.host.service.could.not.resolve.journal = không phân giải được nhật ký

journal.cli.host.service.could.not.resolve.the.solstone.executable = không phân giải được tệp chạy { $solstone }: { $error }

journal.cli.host.service.could.not.verify.the.saved.installation = không xác minh được bản cài đã lưu: { $error }

journal.cli.host.service.could.not.verify.the.solstone.installation = không xác minh được bản cài { $solstone }: { $error }

journal.cli.host.service.could.not.verify.the.solstone.setup.storage = không xác minh được bộ lưu trữ thiết lập { $solstone }: { $error }

journal.cli.host.service.couldn.t.confirm.that.the.service.uses.this.journal = không xác nhận được dịch vụ dùng nhật ký này. chạy "{ $setup }" để cập nhật vị trí đã lưu.

journal.cli.host.service.create.service.directory = tạo thư mục dịch vụ: { $source }

journal.cli.host.service.create.service.health.directory = tạo thư mục tình trạng dịch vụ: { $source }

journal.cli.host.service.duplicate.systemd.property = trùng thuộc tính { $systemd }: { $key }

journal.cli.host.service.entry.is.not.a.regular.file = mục không phải tệp thường

journal.cli.host.service.error.details = lỗi: { $detail }

journal.cli.host.service.executable.parent = tệp chạy dịch vụ không có thư mục cha

journal.cli.host.service.incomplete.systemd.property.set = bộ thuộc tính { $systemd } chưa đầy đủ

journal.cli.host.service.inspect.launchd.directory = kiểm tra thư mục { $launchd }: { $error }

journal.cli.host.service.inspect.service.directory = kiểm tra thư mục dịch vụ: { $error }

journal.cli.host.service.inspect.service.health.directory = kiểm tra thư mục tình trạng dịch vụ: { $error }

journal.cli.host.service.inspect.service.journal.root = kiểm tra thư mục gốc nhật ký của dịch vụ: { $error }

journal.cli.host.service.installation.changed.while.waiting.for.the.new.journal.folder = bản cài đã thay đổi trong lúc chờ thư mục nhật ký mới

journal.cli.host.service.launchd.accepted.the.unload.request.but.the.service.is = { $launchd } đã chấp nhận yêu cầu gỡ tải nhưng dịch vụ vẫn còn

journal.cli.host.service.launchd.directory.is.not.a.real.directory = thư mục { $launchd } không phải thư mục thật

journal.cli.host.service.launchd.observation.was.not.utf = ghi nhận { $launchd } không phải UTF-8

journal.cli.host.service.launchd.omitted.or.malformed.arguments = { $launchd } thiếu đối số hoặc đối số sai định dạng

journal.cli.host.service.launchd.omitted.the.runtime.state = { $launchd } thiếu trạng thái chạy

journal.cli.host.service.malformed.systemd.property = thuộc tính { $systemd } sai định dạng

journal.cli.host.service.manager.disable.service = không tắt được dịch vụ: { $result }

journal.cli.host.service.manager.disable.stale.service = không tắt được dịch vụ đã cũ: { $result }

journal.cli.host.service.manager.enable.service = không bật được dịch vụ: { $result }

journal.cli.host.service.manager.load.installed.service = không tải được dịch vụ đã cài: { $result }

journal.cli.host.service.manager.load.service = không tải được dịch vụ: { $result }

journal.cli.host.service.manager.load.service.after.changing.journal.folder = không tải được dịch vụ sau khi đổi thư mục nhật ký: { $result }

journal.cli.host.service.manager.reload.service.after.changing.journal.folder = không tải lại được dịch vụ sau khi đổi thư mục nhật ký: { $result }

journal.cli.host.service.manager.reload.systemd = không tải lại được systemd: { $result }

journal.cli.host.service.manager.reload.systemd.for.route.repair = không tải lại được systemd để sửa tuyến: { $result }

journal.cli.host.service.manager.request.launchd.unload = không yêu cầu được gỡ tải launchd: { $result }

journal.cli.host.service.manager.restart.service = không khởi động lại được dịch vụ: { $result }

journal.cli.host.service.manager.restart.service.for.route.repair = không khởi động lại được dịch vụ để sửa tuyến: { $result }

journal.cli.host.service.manager.start.after.changing.journal.folder = không khởi động được sau khi đổi thư mục nhật ký: { $result }

journal.cli.host.service.manager.start.service = không khởi động được dịch vụ: { $result }

journal.cli.host.service.manager.stop.service = không dừng được dịch vụ: { $result }

journal.cli.host.service.manager.stop.service.before.changing.journal.folder = không dừng được dịch vụ trước khi đổi thư mục nhật ký: { $result }

journal.cli.host.service.manager.stop.service.before.restart = không dừng được dịch vụ trước khi khởi động lại: { $result }

journal.cli.host.service.manager.stop.stale.service = không dừng được dịch vụ đã cũ: { $result }

journal.cli.host.service.manager.unload.stale.launchd.service = không gỡ tải được dịch vụ launchd đã cũ: { $result }

journal.cli.host.service.manager.unload.stale.service = không gỡ tải được dịch vụ đã cũ: { $result }

journal.cli.host.service.metadata = siêu dữ liệu: { $error }

journal.cli.host.service.open.your.journal = mở nhật ký của bạn: { $url }

journal.cli.host.service.open.your.journal.solstone.journal.open = mở nhật ký của bạn: { $open }

journal.cli.host.service.port.invalid = lỗi: cổng không hợp lệ: "{ $value }"

journal.cli.host.service.preserved.service.unit = đã giữ lại unit dịch vụ { $path }

journal.cli.host.service.read = đọc: { $error }

journal.cli.host.service.ready.timeout = dịch vụ không sẵn sàng trong vòng 120 giây

journal.cli.host.service.recheck.stale.launchd.unit = kiểm tra lại unit { $launchd } đã cũ: { $error }

journal.cli.host.service.refused.agent.other = `{ $command }` chưa chạy được: launch agent không phải do nhật ký của bạn quản lý. nhật ký của bạn giữ nguyên không động tới.

journal.cli.host.service.refused.agent.program = `{ $command }` chưa chạy được: chương trình của launch agent không phải trình khởi chạy của nhật ký. nhật ký của bạn giữ nguyên không động tới.

journal.cli.host.service.refused.file = `{ $command }` chưa chạy được: { $path } không phải tệp dịch vụ do nhật ký của bạn tạo. nhật ký của bạn giữ nguyên không động tới.

journal.cli.host.service.refused.restart.agent = nếu đó là chủ ý, tự khởi động lại dịch vụ bằng `{ $step }`.

journal.cli.host.service.refused.restart.unit = nếu đó là chủ ý, tự khởi động lại dịch vụ bằng `{ $step }`, rồi xác nhận bản dựng đang chạy bằng `{ $check }`.

journal.cli.host.service.refused.run = nếu đó là chủ ý, tự chạy `{ $step }`.

journal.cli.host.service.refused.unit.dropin = `{ $command }` chưa chạy được: unit có drop-in mà nhật ký của bạn không viết. nhật ký của bạn giữ nguyên không động tới.

journal.cli.host.service.refused.unit.file = `{ $command }` chưa chạy được: tệp unit không phải do nhật ký của bạn quản lý. nhật ký của bạn giữ nguyên không động tới.

journal.cli.host.service.refused.unit.launcher = `{ $command }` chưa chạy được: { $exec_start } của unit không phải trình khởi chạy của nhật ký. nhật ký của bạn giữ nguyên không động tới.

journal.cli.host.service.refused.unit.name = `{ $command }` chưa chạy được: tên này đang trỏ tới một unit khác. nhật ký của bạn giữ nguyên không động tới.

journal.cli.host.service.refused.unit.state = `{ $command }` chưa chạy được: unit đang ở trạng thái không mong đợi. nhật ký của bạn giữ nguyên không động tới.

journal.cli.host.service.remove.service.unit = gỡ unit dịch vụ: { $error }

journal.cli.host.service.remove.stale.launchd.unit = gỡ unit { $launchd } đã cũ: { $error }

journal.cli.host.service.removed = đã gỡ { $path }

journal.cli.host.service.removed.stale.launchd.plist = đã gỡ plist { $launchd } đã cũ { $path }

journal.cli.host.service.removed.stale.service.registration = đã gỡ đăng ký dịch vụ đã cũ

journal.cli.host.service.route.repair.service.launcher.is.not.an.executable.regular = sửa tuyến: trình khởi chạy dịch vụ không phải tệp thường chạy được

journal.cli.host.service.route.repair.service.launcher.is.unavailable = sửa tuyến: trình khởi chạy dịch vụ không có sẵn: { $error }

journal.cli.host.service.route.repair.service.unit.has.an.invalid.command.tail = sửa tuyến: unit dịch vụ có phần đuôi lệnh không hợp lệ

journal.cli.host.service.route.repair.service.unit.has.an.invalid.execstart = sửa tuyến: unit dịch vụ có { $exec_start } không hợp lệ

journal.cli.host.service.route.repair.service.unit.has.no.execstart = sửa tuyến: unit dịch vụ không có { $exec_start }

journal.cli.host.service.route.repair.service.unit.is.not.utf = sửa tuyến: unit dịch vụ không phải UTF-8

journal.cli.host.service.run.solstone.journal.setup.or.solstone.journal.service.install = chạy "{ $setup }" hoặc "{ $install }" để cài.

journal.cli.host.service.scan.launchd.directory = quét thư mục { $launchd }: { $error }

journal.cli.host.service.scan.launchd.entry = quét mục { $launchd }: { $error }

journal.cli.host.service.service.became.active.during.the.journal.folder.change = dịch vụ đã bắt đầu hoạt động trong lúc đổi thư mục nhật ký

journal.cli.host.service.service.command.output.exceeded.kib = đầu ra lệnh dịch vụ vượt quá 256 KiB

journal.cli.host.service.service.command.output.failed = không lấy được đầu ra của lệnh dịch vụ: { $error }

journal.cli.host.service.service.command.spawn.failed = không khởi chạy được lệnh dịch vụ: { $error }

journal.cli.host.service.service.command.timed.out = lệnh dịch vụ đã hết thời gian chờ

journal.cli.host.service.service.command.wait.failed = không chờ được lệnh dịch vụ: { $error }

journal.cli.host.service.service.directory.contains.unsafe.component = thư mục dịch vụ chứa thành phần không an toàn

journal.cli.host.service.service.directory.escaped.home = thư mục dịch vụ thoát khỏi thư mục chính

journal.cli.host.service.service.enabled = đã bật dịch vụ

journal.cli.host.service.service.health.path.is.not.a.real.directory = đường dẫn tình trạng dịch vụ không phải thư mục thật

journal.cli.host.service.service.home = thư mục chính của dịch vụ: { $error }

journal.cli.host.service.service.install.could.not.resolve.journal = cài dịch vụ: không phân giải được nhật ký

journal.cli.host.service.service.install.current.executable.has.no.directory = cài dịch vụ: tệp chạy hiện tại không có thư mục

journal.cli.host.service.service.install.invalid.installation.identity.arguments = cài dịch vụ: đối số danh tính bản cài không hợp lệ: { $error }

journal.cli.host.service.service.install.requires.installation.identity.arguments = cài dịch vụ cần các đối số danh tính bản cài

journal.cli.host.service.service.installed = dịch vụ: đã cài

journal.cli.host.service.service.journal.root.is.not.a.real.directory = thư mục gốc nhật ký của dịch vụ không phải thư mục thật

journal.cli.host.service.service.launcher.is.not.an.executable.regular.file = trình khởi chạy dịch vụ không phải tệp thường chạy được

journal.cli.host.service.service.launcher.is.unavailable = trình khởi chạy dịch vụ không có sẵn: { $error }

journal.cli.host.service.service.loaded.into.launchd = đã tải dịch vụ vào { $launchd }

journal.cli.host.service.service.lock = khóa dịch vụ: { $error }

journal.cli.host.service.service.management.is.supported.only.on.linux.and.mac = chỉ hỗ trợ quản lý dịch vụ trên linux và mac

journal.cli.host.service.service.not.installed = dịch vụ: chưa cài

journal.cli.host.service.service.not.installed.run.solstone.journal.service.install.first = chưa cài dịch vụ. chạy "{ $install }" trước.

journal.cli.host.service.service.path.is.not.utf = đường dẫn dịch vụ không phải UTF-8

journal.cli.host.service.service.registration.has.no.matching.managed.file = đăng ký dịch vụ không có tệp được quản lý tương ứng

journal.cli.host.service.service.registration.has.no.valid.port = đăng ký dịch vụ không có cổng hợp lệ

journal.cli.host.service.service.restarted = đã khởi động lại dịch vụ

journal.cli.host.service.service.started = đã khởi động dịch vụ

journal.cli.host.service.service.stderr.reader.panicked = trình đọc stderr của dịch vụ gặp panic

journal.cli.host.service.service.stderr.unavailable = stderr của dịch vụ không có sẵn

journal.cli.host.service.service.stdout.reader.panicked = trình đọc stdout của dịch vụ gặp panic

journal.cli.host.service.service.stdout.unavailable = stdout của dịch vụ không có sẵn

journal.cli.host.service.service.stopped = đã dừng dịch vụ

journal.cli.host.service.service.stopped.but.its.ready.state.could.not.be = đã dừng dịch vụ nhưng không xóa được trạng thái sẵn sàng: { $error }

journal.cli.host.service.service.unit.changed.before.publication.nothing.was.written = unit dịch vụ đã thay đổi trước khi đặt vào vị trí; không ghi gì cả

journal.cli.host.service.service.unit.changed.during.operation.preserved.replacement = unit dịch vụ đã thay đổi trong lúc thao tác; đã giữ lại bản thay thế

journal.cli.host.service.service.unit.has.no.parent = unit dịch vụ không có thư mục cha

journal.cli.host.service.service.unit.has.no.trusted.home.ancestor = đường dẫn unit dịch vụ không có cấp cha tin cậy trong thư mục chính

journal.cli.host.service.service.unit.publication.failed = không đặt được unit dịch vụ vào vị trí: { $error }

journal.cli.host.service.service.unit.published.with.uncertain.durability = unit dịch vụ đã đặt vào vị trí nhưng độ bền không chắc chắn: { $other }

journal.cli.host.service.service.was.not.installed = chưa cài dịch vụ

journal.cli.host.service.sign.in.invalid = lỗi: { $flag } cần { $literal } hoặc { $literal_3 }

journal.cli.host.service.stale.launchd.plist.changed.during.cleanup.preserved = plist { $launchd } cũ đã thay đổi trong lúc dọn dẹp; đã giữ lại { $path }

journal.cli.host.service.state.running = trạng thái: đang chạy ({ $manager })

journal.cli.host.service.state.stopped = trạng thái: đã dừng

journal.cli.host.service.subcommand.unknown = lệnh con không rõ: { $value }; có sẵn: { $literal }

journal.cli.host.service.systemd.observation.was.not.utf = ghi nhận { $systemd } không phải UTF-8

journal.cli.host.service.the.previous.service.did.not.stop.before.replacement = dịch vụ trước đó không dừng trước khi bị thay thế

journal.cli.host.service.the.solstone.executable.has.no.containing.directory = tệp chạy { $solstone } không có thư mục chứa

journal.cli.host.service.unchecked.file = `{ $command }` không kiểm tra được tệp dịch vụ tại { $path }: { $cause }

journal.cli.host.service.unchecked.registration = `{ $command }` không kiểm tra được đăng ký dịch vụ: { $cause }

journal.cli.host.service.unit.exceeds.mib = unit vượt quá 1 MiB

journal.cli.host.service.unit.path.has.no.trusted.home.ancestor = đường dẫn unit không có cấp cha tin cậy trong thư mục chính

journal.cli.host.service.unrecognized.systemd.active.substate.pair = cặp active/substate { $systemd } không nhận dạng được

journal.cli.host.service.unsafe.service.directory = thư mục dịch vụ không an toàn: { $path }

journal.cli.host.service.usage = Cách dùng: { $syntax }{ $line_break }{ $spaces_7 }{ $syntax_4 }{ $spaces_2 }(mặc định: 5015; chỉ { $term }){ $line_break }{ $spaces_7 }{ $syntax_7 }{ $spaces_2 }(khởi động lại; { $flag } không làm gì nếu chưa cài){ $line_break }{ $spaces_7 }{ $syntax_9 }{ $spaces_29 }(khởi động + trạng thái; phải cài dịch vụ trước){ $line_break }{ $spaces_7 }{ $syntax_11 }{ $spaces_27 }(dừng){ $line_break }

journal.cli.host.service.windows.only = lệnh dịch vụ này chỉ có trên Windows

journal.cli.host.service.wrote = đã ghi { $path }

journal.cli.host.settings.bind = convey{ $line_break }{ $space_2 }gắn cổng:{ $space_14 }{ $address }

journal.cli.host.settings.convey.error.argument.convey.command.invalid.choice.choose.from.status = { $command }: lỗi: đối số { $literal }: lựa chọn không hợp lệ: "{ $value }" (chọn từ { $literal_3 })

journal.cli.host.settings.convey.help = cách dùng: { $syntax }{ $line_break }{ $line_break }đối số theo vị trí:{ $line_break }{ $spaces_2 }{ $choices }{ $line_break }{ $spaces_4 }{ $subcommand }{ $spaces_4 }hiện trạng thái gắn cổng convey và { $term } trang tổng quan{ $line_break }{ $line_break }tùy chọn:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }hiện trợ giúp này rồi thoát{ $line_break }

journal.cli.host.settings.convey.usage = cách dùng: { $syntax }{ $line_break }

journal.cli.host.settings.error.argument.section.invalid.choice.choose.from.convey = { $command }: lỗi: đối số { $literal }: lựa chọn không hợp lệ: "{ $value }" (chọn từ { $literal_3 })

journal.cli.host.settings.error.unrecognized.arguments = { $command }: lỗi: đối số không nhận diện được: { $value }

journal.cli.host.settings.help = cách dùng: { $syntax }{ $line_break }{ $line_break }quản lý cài đặt nhật ký trên máy{ $line_break }{ $line_break }đối số theo vị trí:{ $line_break }{ $spaces_2 }{ $choices }{ $line_break }{ $spaces_4 }{ $subcommand }{ $spaces_7 }quản lý cài đặt convey{ $line_break }{ $line_break }tùy chọn:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }hiện trợ giúp này rồi thoát{ $line_break }{ $spaces_2 }{ $option_10 }{ $spaces_2 }bật đầu ra chi tiết{ $line_break }{ $spaces_2 }{ $option_11 }{ $spaces_4 }bật log gỡ lỗi{ $line_break }

journal.cli.host.settings.open = mở bằng:{ $space_6 }{ $command }

journal.cli.host.settings.port.read = lỗi: { $path }: { $detail }

journal.cli.host.settings.status.help = cách dùng: { $syntax }{ $line_break }{ $line_break }tùy chọn:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }hiện trợ giúp này rồi thoát{ $line_break }{ $spaces_2 }{ $option_5 }{ $spaces_6 }in trạng thái cho máy đọc được.{ $line_break }

journal.cli.host.settings.url = url trang tổng quan:{ $space_5 }{ $url }

journal.cli.host.settings.usage = cách dùng: { $syntax }{ $line_break }

journal.cli.host.setup.error = { $literal }: lỗi: { $detail }

journal.cli.host.setup.usage = cách dùng: { $syntax }{ $line_break }{ $spaces_21 }{ $syntax_4 }{ $line_break }{ $spaces_21 }{ $syntax_5 }{ $line_break }{ $spaces_21 }{ $syntax_6 }{ $line_break }{ $spaces_21 }{ $syntax_7 }{ $line_break }{ $spaces_21 }{ $syntax_8 }{ $line_break }{ $spaces_21 }{ $syntax_9 } (chỉ { $term }){ $line_break }

journal.cli.host.spl.help = cách dùng: { $syntax }{ $line_break }{ $line_break }tùy chọn:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }hiện trợ giúp này rồi thoát{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_2 }bật đầu ra chi tiết{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_4 }bật log gỡ lỗi{ $line_break }

journal.cli.host.spl.service.spl.service.failed = dịch vụ spl gặp lỗi: { $class }

journal.cli.host.spl.usage = cách dùng: { $syntax }{ $line_break }

journal.cli.host.start.help = cách dùng: { $syntax }{ $line_break }{ $spaces_21 }{ $syntax_4 }{ $line_break }{ $spaces_21 }{ $syntax_5 }{ $line_break }{ $spaces_21 }{ $syntax_6 }{ $line_break }{ $spaces_21 }{ $syntax_7 }{ $line_break }{ $line_break }kiểm tra tình trạng hệ thống nhật ký{ $line_break }{ $line_break }đối số theo vị trí:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_15 }cổng { $term } (0 = tự chọn cổng trống){ $line_break }{ $line_break }tùy chọn:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_9 }hiện trợ giúp này rồi thoát{ $line_break }{ $spaces_2 }{ $option_14 }{ $spaces_9 }tắt lượt chạy xử lý hàng ngày lúc nửa đêm{ $line_break }{ $spaces_2 }{ $option_15 }{ $spaces_8 }không khởi động máy chủ { $term_17 } (chạy thủ công để{ $line_break }{ $spaces_21 }gỡ lỗi){ $line_break }{ $spaces_2 }{ $option_18 }{ $spaces_11 }không khởi động máy chủ chuyển tiếp của mạng riêng{ $line_break }{ $spaces_2 }{ $option_20 }{ $spaces_8 }không khởi động ứng dụng web { $term }{ $line_break }{ $spaces_2 }{ $option_21 }{ $spaces_6 }không khởi tạo hoặc chạy bộ máy xử lý lịch chạy{ $line_break }{ $spaces_2 }{ $option_23 }{ $spaces_4 }cần tiến trình cha trực tiếp tiếp tục chạy{ $line_break }{ $spaces_2 }{ $option_25 }{ $spaces_2 }dùng đường dẫn này làm thư mục gốc của nhật ký thay vì cách xác định{ $line_break }{ $spaces_21 }nhật ký thông thường.{ $line_break }{ $spaces_2 }{ $flag } { $argument }{ $line_break }{ $spaces_21 }cổng lối kết nối thiết bị đã ghép nối (mặc định: 7657){ $line_break }{ $spaces_2 }{ $option_28 }{ $spaces_6 }bật đầu ra chi tiết{ $line_break }{ $spaces_2 }{ $option_29 }{ $spaces_8 }bật log gỡ lỗi{ $line_break }

journal.cli.host.start.usage = cách dùng: { $syntax }{ $line_break }{ $spaces_21 }{ $syntax_4 }{ $line_break }{ $spaces_21 }{ $syntax_5 }{ $line_break }{ $spaces_21 }{ $syntax_6 }{ $line_break }{ $spaces_21 }{ $syntax_7 }{ $line_break }

journal.cli.host.supervisor.admission.wait.active = một lần khởi động { $brand } khác đang chờ sau khi thấy hoạt động nhật ký gần đây.{ $break_line }lần khởi động này không tiếp tục trong lúc lần kia còn đang chờ.{ $break_line }chờ một chút rồi thử lại.

journal.cli.host.supervisor.admission.wait.terminal = có tín hiệu định kỳ gần đây từ lần chạy khác.{ $break_line }ứng dụng solstone không khởi động khi tín hiệu định kỳ đó vẫn còn.{ $break_line }chờ một chút rồi thử lại.

journal.cli.host.supervisor.admission.wait.unverifiable = không xác minh được trạng thái khởi động.{ $break_line }chờ một chút rồi thử lại.

journal.cli.host.supervisor.already.running = nhật ký của bạn đang chạy rồi.{ $break_line }{ $break_line }lần khởi động này đã lùi lại để không làm gián đoạn bản đang chạy. không cần làm gì thêm.{ $break_line }

journal.cli.host.supervisor.binding.home = thư mục chính: { $error }

journal.cli.host.supervisor.binding.installation.root = thư mục gốc bản cài: { $error }

journal.cli.host.supervisor.binding.journal.token = token nhật ký: { $error }

journal.cli.host.supervisor.binding.owner.storage = bộ lưu trữ của người chủ: { $error }

journal.cli.host.supervisor.binding.root.token = token gốc: { $error }

journal.cli.host.supervisor.binding.saved.binding = bản cài đã lưu: { $error }

journal.cli.host.supervisor.binding.unreadable = không tải được liên kết với bản cài đã lưu

journal.cli.host.supervisor.help = cách dùng: { $syntax }{ $line_break }{ $spaces_26 }{ $syntax_4 }{ $line_break }{ $spaces_26 }{ $syntax_5 }{ $line_break }{ $spaces_26 }{ $syntax_6 }{ $line_break }{ $spaces_26 }{ $syntax_7 }{ $line_break }{ $line_break }kiểm tra tình trạng hệ thống nhật ký{ $line_break }{ $line_break }đối số theo vị trí:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_15 }cổng { $term } (0 = tự chọn cổng trống){ $line_break }{ $line_break }tùy chọn:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_9 }hiện thông báo trợ giúp này rồi thoát{ $line_break }{ $spaces_2 }{ $option_14 }{ $spaces_9 }tắt lượt xử lý hàng ngày lúc nửa đêm{ $line_break }{ $spaces_2 }{ $option_15 }{ $spaces_8 }không khởi động máy chủ { $term_17 } (chạy thủ công để{ $line_break }{ $spaces_21 }gỡ lỗi){ $line_break }{ $spaces_2 }{ $option_19 }{ $spaces_11 }không khởi động máy chủ chuyển tiếp của mạng riêng{ $line_break }{ $spaces_2 }{ $option_21 }{ $spaces_8 }không khởi động ứng dụng web { $term }{ $line_break }{ $spaces_2 }{ $option_22 }{ $spaces_6 }không khởi tạo hoặc chạy bộ lập lịch{ $line_break }{ $spaces_2 }{ $option_24 }{ $spaces_2 }dùng đường dẫn này làm thư mục gốc nhật ký thay vì{ $line_break }{ $spaces_21 }cách xác định nhật ký thông thường.{ $line_break }{ $spaces_2 }{ $flag } { $argument }{ $line_break }{ $spaces_21 }cổng lối kết nối cho thiết bị đã ghép nối (mặc định: 7657){ $line_break }{ $spaces_2 }{ $option_27 }{ $spaces_6 }bật đầu ra chi tiết{ $line_break }{ $spaces_2 }{ $option_28 }{ $spaces_8 }bật ghi log gỡ lỗi{ $line_break }

journal.cli.host.supervisor.journal.program.folder = cài lại hoặc gỡ cài đặt sẽ xóa thư mục chương trình này. chọn vị trí nhật ký bên ngoài thư mục đó. nếu nhật ký của bạn đã ở đó, thoát ứng dụng journal. nếu việc thiết lập đã hoàn tất, chạy `{ $stop }`, rồi `{ $uninstall }` và chờ lệnh chạy xong. di chuyển toàn bộ thư mục nhật ký ra ngoài thư mục chương trình trước khi cài lại hoặc gỡ cài đặt, rồi chọn vị trí mới bằng `{ $setup }`, thay { $path } bằng vị trí mới đó.

journal.cli.host.supervisor.journal.token.mismatch = không xác minh được bản cài này.{ $line_break }chạy `{ $setup }` để kiểm tra. nếu thiết lập hoàn tất, thử lại.{ $line_break }chi tiết: liên kết với bản cài đã lưu thuộc về nhật ký khác

journal.cli.host.supervisor.lifecycle.redirect = { $supervisor } là lệnh khởi chạy máy chủ (nhận một cổng). để quản lý vòng đời, dùng: { $service_verb }. có phải bạn muốn gõ: { $requested }?

journal.cli.host.supervisor.recovery.closing = lần khởi động này không thể tiếp tục.{ $line_break }{ $line_break }lần chạy trước vẫn đang tắt. chờ một lát rồi thử lại.{ $line_break }{ $line_break }các ký ức của bạn không bị ảnh hưởng.{ $line_break }

journal.cli.host.supervisor.recovery.coordinator.retirement.unverified = chi tiết: không xác nhận được tiến trình hỗ trợ đã dừng

journal.cli.host.supervisor.recovery.coordinator.stopped.before.ready = chi tiết: tiến trình hỗ trợ đã dừng trước khi sẵn sàng

journal.cli.host.supervisor.recovery.identity.establishment = chi tiết: không xác định được tiến trình hỗ trợ

journal.cli.host.supervisor.recovery.initial.admission.handshake = chi tiết: tiến trình hỗ trợ không phản hồi kịp thời

journal.cli.host.supervisor.recovery.launch = chi tiết: không khởi chạy được tiến trình hỗ trợ

journal.cli.host.supervisor.recovery.retry = lần khởi động này không thể tiếp tục.{ $line_break }{ $line_break }chờ một lát rồi thử lại.{ $line_break }{ $line_break }các ký ức của bạn không bị ảnh hưởng.{ $line_break }

journal.cli.host.supervisor.supervisor.runtime.unavailable = không dùng được môi trường chạy supervisor: { $error }

journal.cli.host.supervisor.supervisor.service.capture.unavailable = không dùng được tính năng ghi nhận dịch vụ của supervisor: { $error }

journal.cli.host.supervisor.usage = cách dùng: { $syntax }{ $line_break }{ $spaces_26 }{ $syntax_4 }{ $line_break }{ $spaces_26 }{ $syntax_5 }{ $line_break }{ $spaces_26 }{ $syntax_6 }{ $line_break }{ $spaces_26 }{ $syntax_7 }{ $line_break }

journal.cli.host.supervisor.your.journal.can.t.start.because.another.account.on.this = nhật ký của bạn không khởi động được vì tài khoản khác trên máy tính này đang chạy nhật ký. mỗi máy tính chỉ chạy một nhật ký cùng lúc, nên nhật ký của bạn chỉ khởi động được khi tài khoản kia dừng nhật ký hoặc đăng xuất.

journal.cli.host.supervisor.your.journal.can.t.start.because.port.on.this.computer = nhật ký của bạn không khởi động được vì cổng { $port } trên máy tính này đang được dùng, thường là do nhật ký chạy ở tài khoản khác. mỗi máy tính chỉ chạy được một nhật ký cùng lúc.

journal.cli.host.thinking.chatgpt.help = cách dùng: { $syntax }{ $line_break }{ $line_break }quản lý đăng nhập { $term }, token và danh mục mô hình.{ $line_break }{ $line_break }đối số theo vị trí:{ $line_break }{ $spaces_2 }{ $choices }{ $line_break }{ $spaces_4 }{ $subcommand }{ $spaces_14 }đăng nhập { $term } qua { $term_9 } trong trình duyệt{ $line_break }{ $spaces_4 }{ $subcommand_10 }{ $spaces_13 }đăng xuất và thu hồi thông tin đăng nhập { $term } đang dùng{ $line_break }{ $spaces_4 }{ $subcommand_12 }{ $spaces_15 }hiện trạng thái xác thực { $term } hiện tại{ $line_break }{ $spaces_4 }{ $subcommand_14 }{ $spaces_15 }liệt kê các mô hình { $term } khả dụng{ $line_break }{ $line_break }tùy chọn:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }hiện thông báo trợ giúp này rồi thoát{ $line_break }

journal.cli.host.thinking.chatgpt.models.help = cách dùng: { $syntax }{ $line_break }{ $line_break }liệt kê các mô hình { $term } khả dụng.{ $line_break }{ $line_break }tùy chọn:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }hiện thông báo trợ giúp này rồi thoát{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_8 }thư mục gốc nhật ký{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_16 }xuất { $term_11 } máy đọc được{ $line_break }

journal.cli.host.thinking.chatgpt.models.usage = cách dùng: { $syntax }{ $line_break }

journal.cli.host.thinking.chatgpt.sign.in.help = cách dùng: { $syntax }{ $line_break }{ $line_break }đăng nhập { $term } qua { $term_4 } trong trình duyệt.{ $line_break }{ $line_break }tùy chọn:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }hiện thông báo trợ giúp này rồi thoát{ $line_break }{ $spaces_2 }{ $option_8 }{ $spaces_8 }thư mục gốc nhật ký{ $line_break }{ $spaces_2 }{ $option_10 }{ $spaces_10 }không tự mở trình duyệt mặc định{ $line_break }

journal.cli.host.thinking.chatgpt.sign.in.usage = cách dùng: { $syntax }{ $line_break }

journal.cli.host.thinking.chatgpt.sign.out.help = cách dùng: { $syntax }{ $line_break }{ $line_break }đăng xuất và thu hồi thông tin đăng nhập { $term } đang dùng.{ $line_break }{ $line_break }tùy chọn:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }hiện thông báo trợ giúp này rồi thoát{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_8 }thư mục gốc nhật ký{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_14 }gỡ tệp thông tin đăng nhập đã lưu và bản đăng ký{ $line_break }

journal.cli.host.thinking.chatgpt.sign.out.usage = cách dùng: { $syntax }{ $line_break }

journal.cli.host.thinking.chatgpt.status.help = cách dùng: { $syntax }{ $line_break }{ $line_break }hiện trạng thái xác thực { $term } hiện tại.{ $line_break }{ $line_break }tùy chọn:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }hiện thông báo trợ giúp này rồi thoát{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_8 }thư mục gốc nhật ký{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_16 }xuất { $term_11 } máy đọc được{ $line_break }

journal.cli.host.thinking.chatgpt.status.usage = cách dùng: { $syntax }{ $line_break }

journal.cli.host.thinking.chatgpt.usage = cách dùng: { $syntax }{ $line_break }

journal.cli.host.thinking.credential.chatgpt.auth.server.temporarily.unavailable = máy chủ xác thực { $literal_1 } tạm thời không dùng được (429 hoặc 5xx)

journal.cli.host.thinking.credential.chatgpt.credential.store.busy = kho thông tin đăng nhập { $literal_1 } đang bận

journal.cli.host.thinking.credential.chatgpt.request.was.by.auth = yêu cầu { $literal_1 } bị máy chủ xác thực từ chối

journal.cli.host.thinking.credential.chatgpt.request.was.code = yêu cầu { $literal_1 } bị từ chối: { $code }

journal.cli.host.thinking.credential.chatgpt.server.returned.malformed.payload = máy chủ { $literal_1 } trả về dữ liệu sai định dạng (thiếu hoặc không hợp lệ { $field })

journal.cli.host.thinking.credential.chatgpt.server.returned.malformed.payload.server.returned.malformed.payload = máy chủ { $literal_1 } trả về dữ liệu sai định dạng

journal.cli.host.thinking.credential.chatgpt.store.unavailable = nhật ký của bạn hiện không mở được phiên đăng nhập { $literal_1 }. thử lại sau một lát. nếu vẫn gặp lỗi, kiểm tra xem kho khóa trên máy tính này, chẳng hạn như chùm chìa khóa trên linux, có đang chạy và đã mở khóa chưa.

journal.cli.host.thinking.credential.chatgpt.token.grant.was.received = đã nhận token { $literal_1 } từ máy chủ nhưng không lưu được vào đĩa

journal.cli.host.thinking.credential.i.o.during.credential.operation = lỗi I/O khi thao tác thông tin đăng nhập: { $msg }

journal.cli.host.thinking.credential.network.communicating.with.chatgpt.auth = lỗi mạng khi kết nối máy chủ xác thực { $literal_1 }

journal.cli.host.thinking.credential.path.credential.storage.unreadable.or = { $path }: kho thông tin đăng nhập không đọc được hoặc bị hỏng; chạy "{ $literal_1 }"

journal.cli.host.thinking.credential.this.chatgpt.account.isn.t = tài khoản { $literal_1 } này không đủ điều kiện

journal.cli.host.thinking.help = cách dùng: { $syntax }{ $line_break }{ $line_break }chọn luồng suy nghĩ của nhật ký hoặc quản lý xác thực { $term }.{ $line_break }{ $line_break }đối số theo vị trí:{ $line_break }{ $spaces_2 }{ $choices }{ $line_break }{ $spaces_4 }{ $subcommand }{ $spaces_13 }đặt luồng suy nghĩ ({ $literal }, { $literal_10 } hoặc { $literal_11 }){ $line_break }{ $spaces_4 }{ $subcommand_12 }{ $spaces_14 }quản lý đăng nhập { $term } và token{ $line_break }{ $line_break }tùy chọn:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }hiện thông báo trợ giúp này rồi thoát{ $line_break }

journal.cli.host.thinking.run.chatgpt.saved.unlogged = thay đổi của bạn đã được lưu, nhưng nhật ký của bạn không xác nhận được mục ghi trong log.

journal.cli.host.thinking.run.chatgpt.sign.in.account.mismatch.run.thinking.chatgpt = không khớp tài khoản: chạy "{ $literal_1 }"

journal.cli.host.thinking.run.chatgpt.sign.in.chatgpt.sign.in.failed.outcome = không đăng nhập được { $literal_1 }: { $outcome }

journal.cli.host.thinking.run.chatgpt.sign.in.chatgpt.sign.in.required.run = cần đăng nhập { $literal_2 }: chạy "{ $literal_1 }"

journal.cli.host.thinking.run.chatgpt.sign.in.signed.in.chatgpt.successfully = đã đăng nhập { $literal_1 } thành công.

journal.cli.host.thinking.run.chatgpt.sign.out.signed.out.chatgpt = đã đăng xuất { $literal_1 }.

journal.cli.host.thinking.run.chatgpt.sign.out.signed.out.chatgpt.complete.sign = đã đăng xuất { $literal_1 }.{ $line_break }để hoàn tất đăng xuất, ngắt kết nối solstone trong phần cài đặt tài khoản { $literal_1 } của bạn.

journal.cli.host.thinking.run.chatgpt.status.plan.usage.declined = mức dùng gói: đã từ chối

journal.cli.host.thinking.run.chatgpt.status.status.not.signed.in = trạng thái: chưa đăng nhập

journal.cli.host.thinking.run.chatgpt.status.status.signed.in = trạng thái: đã đăng nhập

journal.cli.host.thinking.set.lane.help = cách dùng: { $syntax }{ $line_break }{ $line_break }đặt luồng suy nghĩ mà { $literal } dùng.{ $line_break }{ $line_break }đối số theo vị trí:{ $line_break }{ $spaces_2 }{ $choices }{ $line_break }{ $spaces_24 }luồng suy nghĩ muốn bật.{ $line_break }{ $line_break }tùy chọn:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }hiện thông báo trợ giúp này rồi thoát{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_3 }nhà cung cấp { $argument }: { $literal_12 }, { $literal_13 }, { $literal_14 }, { $literal_15 } hoặc { $literal_16 }{ $line_break }{ $spaces_2 }{ $option_17 }{ $spaces_9 }tên mô hình { $argument } đám mây{ $line_break }{ $spaces_2 }{ $option_19 }{ $spaces_8 }thư mục gốc nhật ký{ $line_break }

journal.cli.host.thinking.set.lane.usage = cách dùng: { $syntax }{ $line_break }

journal.cli.host.thinking.usage = cách dùng: { $syntax }{ $line_break }

journal.cli.host.top.failure = { $command_solstone_journal } top: { $error }

journal.cli.host.top.help = cách dùng: { $syntax }{ $line_break }{ $line_break }hiện chế độ xem tương tác về hoạt động của dịch vụ, ghi nhận, tác vụ và bộ não.{ $line_break }{ $line_break }tùy chọn:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }hiện thông báo trợ giúp này rồi thoát{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_2 }bật đầu ra chi tiết{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_4 }bật đầu ra gỡ lỗi{ $line_break }

journal.cli.host.top.usage = cách dùng: { $syntax }{ $line_break }

journal.cli.host.up.help = cách dùng: { $syntax }{ $line_break }{ $line_break }khởi động dịch vụ nhật ký đã cài nếu chưa chạy, rồi chờ đến khi sẵn sàng.{ $line_break }{ $line_break }tùy chọn:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }hiện thông báo trợ giúp này rồi thoát{ $line_break }

journal.cli.host.usage.commands = Cách dùng:{ $line_break }{ $commands }

journal.cli.host.warm.development = GAP là tệp nhị phân cùng cấp ở bản phát triển chưa được biên dịch nên chưa được chạy thử; phần này được báo theo tên nhưng không khiến warm báo lỗi.

journal.cli.host.warm.inventory = warm kiểm tra { $count } tệp nhị phân gốc được khai báo bởi các gói đóng gói maturin { $bindings } của máy chủ.

journal.cli.host.warm.linux.dynamic = trên Linux, { $solstone_core_speakers_analyze } và { $solstone_core_vad_analyze } tải động { $onnx } đi kèm, còn { $solstone_core_vulkan_probe } tải động trình nạp { $vulkan } của máy. warm chứng minh việc nạp thư viện lẫn việc khởi chạy của các tệp này. { $solstone_core_describe } không được kiểm tra tĩnh hay động ở đây; bước kiểm tra wheel chỉ cấm liên kết động với { $ffmpeg }.

journal.cli.host.warm.linux.static = trên Linux, { $solstone_core }, { $solstone_core_journal }, { $solstone_retention }, { $solstone_core_sol } và { $solstone_core_depict } được liên kết tĩnh bằng musl. warm chứng minh các tệp này khởi chạy được và chạy tới mã riêng; không có bước nạp thư viện động nào để chứng minh.

journal.cli.host.warm.mac = trên macOS mọi tệp Mach-O đều liên kết { $library }. đặc tính này luôn tồn tại nhưng khác Linux: warm giúp lộ lỗi ký mã, cách ly và { $dyld } ở đó.

journal.cli.host.warm.platforms = các dòng warm giới hạn theo nền tảng: { $rows }. các dòng này báo NOT APPLICABLE khi nền tảng này không thuộc phạm vi áp dụng và không khiến warm báo lỗi.

journal.cli.host.warm.repair.development = { $space_2 }sửa: biên dịch crate này trong môi trường phát triển đã cấu hình.

journal.cli.host.warm.repair.execution = { $space_2 }sửa: khắc phục lỗi thực thi được báo, rồi cài lại công cụ máy chủ tương ứng nếu cần.

journal.cli.host.warm.repair.missing = { $space_2 }sửa: cài lại hoặc nâng cấp công cụ máy chủ tương ứng bằng trình cài đặt đã tạo môi trường này.

journal.cli.host.warm.repair.platform = { $space_2 }sửa: không cần sửa trên nền tảng này.

journal.cli.host.warm.row.development = GAP { $binary }: không có { $path } cạnh tệp chạy phát triển

journal.cli.host.warm.row.executable = CANNOT LOAD { $binary }: không xác định được tệp chạy hiện tại: { $error }

journal.cli.host.warm.row.exit = RAN { $binary }: trả về mã thoát { $code }

journal.cli.host.warm.row.library = CANNOT LOAD { $binary }: không tải được thư viện dùng chung { $library }

journal.cli.host.warm.row.missing = MISSING { $binary }: không có { $path } cạnh tệp chạy đang chạy

journal.cli.host.warm.row.no.code = CANNOT LOAD { $binary }: kết thúc mà không có mã thoát

journal.cli.host.warm.row.platform = NOT APPLICABLE { $binary }: tệp nhị phân chỉ dành cho Linux không áp dụng trên nền tảng này

journal.cli.host.warm.row.signal = CANNOT LOAD { $binary }: kết thúc bởi tín hiệu { $signal }

journal.cli.host.warm.row.spawn = CANNOT LOAD { $binary }: không khởi chạy được { $path }: { $error }

journal.cli.host.warm.summary = { $quantity ->
   *[other] bản tóm tắt: { $ran } đã chạy, { $missing } thiếu, { $cannot_load } không tải được, { $gaps } khoảng trống, { $not_applicable } không áp dụng.
}

journal.cli.host.warm.unresolved = { $space_2 }thư viện chưa xác định được: { $library }

journal.cli.host.windows.service.adopted.installation.has.no.journal.path = bản cài đã tiếp quản không có đường dẫn nhật ký

journal.cli.host.windows.service.background.service.is.not.installed = dịch vụ nền chưa được cài

journal.cli.host.windows.service.background.service.stopped = dịch vụ nền đã dừng

journal.cli.host.windows.service.background.support.for.your.journal.couldn.t.be.changed.run = hỗ trợ chạy nền cho nhật ký của bạn không thay đổi được.{ $break_line }chạy `{ $command_solstone_journal_service_status }` để kiểm tra.{ $break_line }chi tiết: { $reason }

journal.cli.host.windows.service.background.support.for.your.journal.couldn.t.be.checked.try = hỗ trợ chạy nền cho nhật ký của bạn không kiểm tra được.{ $break_line }thử lại sau một lát. nếu vẫn lỗi, gửi kèm các chi tiết bên dưới trong yêu cầu hỗ trợ.{ $break_line }chi tiết: { $reason }

journal.cli.host.windows.service.before.uninstall.deadline.is.out.of.range = thời hạn trước khi gỡ cài đặt nằm ngoài phạm vi cho phép

journal.cli.host.windows.service.cannot.identify.one.running.service.task = không xác định được một tác vụ dịch vụ đang chạy duy nhất

journal.cli.host.windows.service.cannot.resolve.task.artifact.directory = không xác định được thư mục kết quả của tác vụ

journal.cli.host.windows.service.clean.uninstall.requires.an.adopted.installation.identity = gỡ cài đặt hoàn toàn cần có danh tính bản cài đã tiếp quản

journal.cli.host.windows.service.could.not.clear.prior.update.intent = không xóa được yêu cầu cập nhật trước đó: { $error }

journal.cli.host.windows.service.could.not.clear.windows.sign.in.resume = không xóa được lệnh tiếp tục khi đăng nhập { $literal_windows }: { $error }

journal.cli.host.windows.service.could.not.consume.update.intent = không dùng được yêu cầu cập nhật: { $error }

journal.cli.host.windows.service.could.not.inspect.current.executable = không kiểm tra được tệp chạy hiện tại: { $error }

journal.cli.host.windows.service.could.not.load.installation.binding = không tải được liên kết với bản cài: { $error }

journal.cli.host.windows.service.could.not.locate.owner.base = không tìm thấy thư mục chính của bạn: { $error }

journal.cli.host.windows.service.could.not.prepare.windows.sign.in.resume = không chuẩn bị được lệnh tiếp tục khi đăng nhập { $literal_windows }: { $error }

journal.cli.host.windows.service.could.not.read.update.intent.record = không đọc được bản ghi yêu cầu cập nhật: { $error }

journal.cli.host.windows.service.could.not.resolve.identity.root.from.executable.directory = không xác định được thư mục gốc danh tính từ thư mục của tệp chạy

journal.cli.host.windows.service.could.not.resolve.root.token = không xác định được token gốc: { $error }

journal.cli.host.windows.service.could.not.resolve.uninstall.root = không xác định được thư mục gốc gỡ cài đặt

journal.cli.host.windows.service.could.not.retrieve.user.sid = không lấy được { $literal_sid } người dùng: { $error }

journal.cli.host.windows.service.could.not.write.update.intent.record = không ghi được bản ghi yêu cầu cập nhật: { $error }

journal.cli.host.windows.service.direct.worker.stop.request.direct.worker.observation = yêu cầu dừng tiến trình xử lý trực tiếp: { $termination }; ghi nhận tiến trình xử lý trực tiếp: { $observed }

journal.cli.host.windows.service.error.invalid.port = lỗi: cổng không hợp lệ: "{ $port }"

journal.cli.host.windows.service.installation.identity.census.is.unreadable = không đọc được bản kiểm đếm danh tính bản cài

journal.cli.host.windows.service.installation.provider.location.is.unavailable = không dùng được vị trí trình cung cấp bản cài

journal.cli.host.windows.service.installed.command.contains.invalid.text = lệnh đã cài chứa văn bản không hợp lệ

journal.cli.host.windows.service.installed.task.action.did.not.match.its.readback = hành động của tác vụ đã cài không khớp với kết quả đọc lại

journal.cli.host.windows.service.is.registered.expected = { $registered } đang được đăng ký, mong đợi { $expected }

journal.cli.host.windows.service.it.belongs.to.a.different.installation.of.the.journal = tác vụ thuộc về bản cài journal khác

journal.cli.host.windows.service.it.is.registered.to.another.account = tác vụ đang đăng ký cho tài khoản khác

journal.cli.host.windows.service.it.runs.the.journal.at.expected = tác vụ chạy nhật ký tại { $registered }, mong đợi { $journal }

journal.cli.host.windows.service.journal = nhật ký: { $error }

journal.cli.host.windows.service.journal.path.contains.invalid.text = đường dẫn nhật ký chứa văn bản không hợp lệ

journal.cli.host.windows.service.native.process.birth.changed = thời điểm khởi tạo tiến trình gốc đã thay đổi

journal.cli.host.windows.service.native.process.birth.is.missing = thiếu thời điểm khởi tạo tiến trình gốc

journal.cli.host.windows.service.native.process.pid.is.invalid = PID tiến trình gốc không hợp lệ

journal.cli.host.windows.service.native.windows.directory.is.unavailable = không dùng được thư mục { $literal_windows } gốc

journal.cli.host.windows.service.no.reason = windows không nêu lý do.

journal.cli.host.windows.service.scheduler.returned.no.task.run.instance = bộ lập lịch không trả về phiên chạy tác vụ nào

journal.cli.host.windows.service.scheduler.rpc.may.have.changed.state.re.inspection.required = { $reason }; { $observation }; RPC bộ lập lịch có thể đã đổi trạng thái; cần kiểm tra lại

journal.cli.host.windows.service.selected.journal.differs.from.the.saved.installation.binding = nhật ký đã chọn khác với liên kết bản cài đã lưu

journal.cli.host.windows.service.service.exited.abnormally.cleanup.remains.unverified = dịch vụ thoát bất thường; việc dọn dẹp chưa được xác minh

journal.cli.host.windows.service.service.forwarder.admission.is.invalid = thông tin cho phép trình chuyển tiếp của dịch vụ không hợp lệ

journal.cli.host.windows.service.service.installation.guard.differs.from.the.saved.binding = chốt kiểm tra bản cài của dịch vụ khác với liên kết đã lưu

journal.cli.host.windows.service.service.readiness.has.no.exact.native.identity = trạng thái sẵn sàng của dịch vụ không có danh tính gốc chính xác

journal.cli.host.windows.service.service.readiness.has.no.installed.forwarder.admission = trạng thái sẵn sàng của dịch vụ thiếu thông tin cho phép trình chuyển tiếp đã cài

journal.cli.host.windows.service.service.readiness.identity.changed = danh tính trạng thái sẵn sàng của dịch vụ đã thay đổi

journal.cli.host.windows.service.service.run.exited.during.admission = phiên chạy dịch vụ đã thoát trong lúc cho phép chạy

journal.cli.host.windows.service.service.scheduler.instance.does.not.match.its.admitted.forwarder = phiên bộ lập lịch của dịch vụ không khớp trình chuyển tiếp được cho phép chạy

journal.cli.host.windows.service.service.stop.deadline.elapsed.cleanup.remains.unverified = đã quá thời hạn dừng dịch vụ; việc dọn dẹp chưa được xác minh

journal.cli.host.windows.service.service.task.changed.during.run.admission = tác vụ dịch vụ đã thay đổi trong lúc cho phép chạy

journal.cli.host.windows.service.service.task.changed.during.start = tác vụ dịch vụ đã thay đổi trong lúc khởi động

journal.cli.host.windows.service.service.task.changed.during.stop = tác vụ dịch vụ đã thay đổi trong lúc dừng

journal.cli.host.windows.service.service.task.changed.while.recording.its.state = tác vụ dịch vụ đã thay đổi khi đang ghi trạng thái

journal.cli.host.windows.service.service.task.deletion.was.not.observed = không ghi nhận được việc xóa tác vụ dịch vụ

journal.cli.host.windows.service.service.task.differs.from.the.current.installation.binding = tác vụ dịch vụ khác với liên kết bản cài hiện tại

journal.cli.host.windows.service.service.task.instance.changed.during.stop = phiên tác vụ dịch vụ đã thay đổi trong lúc dừng

journal.cli.host.windows.service.service.task.instance.changed.while.retaining.native.handles = phiên tác vụ dịch vụ đã thay đổi khi đang giữ handle gốc

journal.cli.host.windows.service.service.task.is.absent.and.its.forwarder.cleanup.cannot.be = tác vụ dịch vụ không còn và không xác minh được việc dọn dẹp trình chuyển tiếp

journal.cli.host.windows.service.service.task.is.not.installed = tác vụ dịch vụ chưa được cài

journal.cli.host.windows.service.stop.before.switching = dừng nhật ký của bạn trước khi chuyển sang thư mục khác

journal.cli.host.windows.service.stopped.background.support.for.your.journal.starts.again.when.you = đã dừng: hỗ trợ chạy nền cho nhật ký của bạn sẽ tự chạy lại ở lần đăng nhập sau.

journal.cli.host.windows.service.stopped.background.support.for.your.journal.stays.off.until.you = đã dừng: hỗ trợ chạy nền cho nhật ký của bạn vẫn tắt cho đến khi bạn khởi động hỗ trợ này hoặc mở ứng dụng journal.

journal.cli.host.windows.service.supervisor.readiness.not.ready = trạng thái sẵn sàng của supervisor: chưa sẵn sàng

journal.cli.host.windows.service.supervisor.readiness.ready = trạng thái sẵn sàng của supervisor: sẵn sàng

journal.cli.host.windows.service.switch.changed = cài đặt thư mục nhật ký của bạn đã thay đổi trong lúc chuyển. kiểm tra xem bạn muốn dùng thư mục nào trước khi thử lại.

journal.cli.host.windows.service.switch.check.folder = không xác nhận được việc chuyển từ { $previous } sang { $target }. kiểm tra xem bạn muốn dùng thư mục nào rồi thử chọn lại. nếu không được, liên hệ bộ phận hỗ trợ.

journal.cli.host.windows.service.switch.config.unreadable = không đọc được cài đặt nhật ký đã lưu: { $error }

journal.cli.host.windows.service.switch.folder.missing = không tìm thấy thư mục nhật ký đó

journal.cli.host.windows.service.switch.folder.unwritable = windows không cho phép lưu tệp trong { $path }, nên nhật ký không thể chạy ở đó. bạn vẫn đang dùng nhật ký trong { $current }. cấp quyền lưu tệp trong thư mục đó rồi thử lại.

journal.cli.host.windows.service.switch.restart = nhật ký trong { $target } chưa dừng. khởi động lại máy tính trước khi chuyển thư mục.

journal.cli.host.windows.service.switch.returned.not.started = nhật ký trong { $target } không khởi động được, nên bạn đã quay lại nhật ký trong { $previous }, nhưng nhật ký đó cũng không khởi động được. chờ một phút rồi khởi động nhật ký của bạn.

journal.cli.host.windows.service.switch.returned.running = nhật ký trong { $target } không khởi động được, nên bạn đã quay lại nhật ký trong { $previous } và nhật ký đó đang chạy.

journal.cli.host.windows.service.switch.returned.stopped = nhật ký trong { $target } không khởi động được, nên bạn đã quay lại nhật ký trong { $previous }. nhật ký đó vẫn đang dừng như trước khi bạn chuyển.

journal.cli.host.windows.service.switch.rollback.failed = không xác nhận được nhật ký của bạn đang dùng thư mục nào ({ $error })

journal.cli.host.windows.service.switch.stayed = nhật ký của bạn vẫn đang đặt ở { $target }. nếu muốn quay lại { $previous }, chờ vài phút rồi thử chuyển lại.

journal.cli.host.windows.service.systemroot.is.unavailable = không dùng được SystemRoot

journal.cli.host.windows.service.task = tác vụ: { $task }

journal.cli.host.windows.service.task.control.deadline.elapsed.before.spawn = đã quá thời hạn kiểm soát tác vụ trước khi khởi chạy

journal.cli.host.windows.service.task.control.exchange.failed = không trao đổi được thông tin kiểm soát tác vụ: { $error }

journal.cli.host.windows.service.task.control.exchange.failed.worker.channel.closed = không trao đổi được thông tin kiểm soát tác vụ: kênh của tiến trình xử lý đã đóng

journal.cli.host.windows.service.task.control.exchange.timed.out = trao đổi kiểm soát tác vụ quá thời gian chờ

journal.cli.host.windows.service.task.control.input.exceeds.its.byte.limit = đầu vào kiểm soát tác vụ vượt giới hạn byte

journal.cli.host.windows.service.task.control.output.exceeds.its.byte.limit = đầu ra kiểm soát tác vụ vượt giới hạn byte

journal.cli.host.windows.service.task.control.spawn.failed = không khởi chạy được tiến trình kiểm soát tác vụ: { $error }

journal.cli.host.windows.service.task.control.stdio.missing = thiếu stdio kiểm soát tác vụ

journal.cli.host.windows.service.task.control.worker.exited = tiến trình xử lý kiểm soát tác vụ đã thoát

journal.cli.host.windows.service.task.operation.returned.inconsistent.evidence = thao tác tác vụ trả về bằng chứng không nhất quán

journal.cli.host.windows.service.task.operation.returned.invalid.json = thao tác tác vụ trả về { $literal_json } không hợp lệ

journal.cli.host.windows.service.task.profile.unconfirmed = không xác nhận được hồ sơ tác vụ dịch vụ đã lưu

journal.cli.host.windows.service.task.request.is.not.a.json.object = yêu cầu tác vụ không phải đối tượng { $literal_json }

journal.cli.host.windows.service.task.xml.readback.missing = thiếu bản đọc lại XML tác vụ

journal.cli.host.windows.service.the.installed.solstone.exe.facade.is.unavailable = thiếu tệp solstone.exe đã cài

journal.cli.host.windows.service.the.registered.task.has.no.readable.definition = tác vụ đã đăng ký không có định nghĩa đọc được

journal.cli.host.windows.service.update.intent.record.is.invalid = bản ghi yêu cầu cập nhật không hợp lệ

journal.cli.host.windows.service.windows.run.key.was.not.opened = không mở được khóa Run của { $literal_windows }

journal.cli.host.windows.service.windows.service.action.contains.non.unicode.text = hành động của dịch vụ windows chứa văn bản không phải Unicode

journal.cli.host.windows.service.windows.service.action.differs.from.the.complete.saved.binding = hành động của dịch vụ windows khác với toàn bộ liên kết đã lưu

journal.cli.host.windows.service.windows.service.binding.unavailable = không dùng được liên kết dịch vụ windows

journal.cli.host.windows.service.windows.sign.in.resume.command.exceeds.the.run.key.limit = lệnh tiếp tục khi đăng nhập { $literal_windows } vượt giới hạn khóa Run hoặc có đường dẫn không hợp lệ

journal.cli.host.windows.service.windows.sign.in.resume.failed.windows.error = không thực hiện được thao tác { $action } trên lệnh tiếp tục khi đăng nhập { $literal_windows } (lỗi { $literal_windows } { $code })

journal.cli.host.windows.service.windows.sign.in.resume.registry.readback.differed = kết quả đọc lại registry của lệnh tiếp tục khi đăng nhập { $literal_windows } không khớp

journal.cli.host.windows.service.your.journal.didn.t.report.ready.so.the.start.can = nhật ký của bạn chưa báo sẵn sàng nên không xác nhận được việc khởi động. chạy `{ $command_solstone_journal_service } logs` để xem lý do

journal.cli.host.windows.service.your.journal.is.ready = nhật ký của bạn đã sẵn sàng

journal.cli.share.activities = không đọc được hoạt động { $facet } cho ngày { $day }: { $detail }

journal.cli.share.activity.missing = không có hoạt động "{ $activity }" trong { $facet } vào { $day }

journal.cli.share.activity.unmatched = hoạt động "{ $activity }" không khớp với { $person }

journal.cli.share.facets = không liệt kê được các khía cạnh: { $detail }

journal.cli.share.failure = { $command }: { $detail }

journal.cli.share.help.match = cách dùng: { $syntax }{ $line_break }{ $line_break }tùy chọn:{ $line_break }{ $indent_2 }{ $person_option }{ $gap_3 }mã định danh thực thể, hoặc tên hay tên khác duy nhất của một người{ $line_break }{ $indent_2 }{ $day_option }{ $gap_4 }ngày cần đọc{ $line_break }{ $indent_2 }{ $facet_option }{ $gap_5 }chỉ khía cạnh này (mặc định: mọi khía cạnh)

journal.cli.share.help.package = cách dùng: { $syntax }{ $line_break }{ $line_break }tùy chọn:{ $line_break }{ $indent_2 }{ $person_option }{ $gap_3 }mã định danh thực thể, hoặc tên hay tên khác duy nhất của một người{ $line_break }{ $indent_2 }{ $day_option }{ $gap_4 }ngày của hoạt động{ $line_break }{ $indent_2 }{ $facet_option }{ $gap_5 }khía cạnh của hoạt động{ $line_break }{ $indent_2 }{ $activity_option }{ $gap_5 }mã định danh hoạt động

journal.cli.share.help.root = cách dùng: { $syntax }{ $line_break }{ $line_break }tìm các hoạt động chung với một người đã liên kết và xem trước những gì sẽ được chia sẻ.{ $line_break }cả hai lệnh con đều chỉ đọc nhật ký.{ $line_break }{ $line_break }lệnh con:{ $line_break }{ $match_command }liệt kê các hoạt động trong ngày khớp với một người, mỗi hoạt động một dòng { $json }{ $line_break }{ $package_command }in gói tóm tắt theo phạm vi cho một hoạt động khớp

journal.cli.share.parse.argument = { $command }: lỗi: đối số không nhận diện được "{ $argument }"

journal.cli.share.parse.duplicate = { $command }: lỗi: { $flag } được truyền nhiều hơn một lần

journal.cli.share.parse.encoding = { $command }: lỗi: đối số phải là { $encoding } hợp lệ

journal.cli.share.parse.missing = { $command }: lỗi: cần một lệnh con

journal.cli.share.parse.required = { $command }: lỗi: cần { $option }

journal.cli.share.parse.unknown = { $command }: lỗi: lệnh con không rõ "{ $argument }"

journal.cli.share.parse.value = { $command }: lỗi: { $flag } cần một giá trị

journal.cli.share.provider.activity.unavailable = không có bản tóm tắt hoạt động: { $detail }

journal.cli.share.provider.child.cleanup = { $primary } (dọn dẹp: { $cleanup })

journal.cli.share.provider.child.exit = thoát { $code }

journal.cli.share.provider.child.exit.signal = thoát { $code } tín hiệu { $signal }

journal.cli.share.provider.child.invalid = phản hồi tiến trình con không hợp lệ ({ $status }): { $detail }; { $stdin_closed_early_field }{ $early }; { $stdout_field }{ $out }; { $stderr_field }{ $err }

journal.cli.share.provider.child.process = lỗi i/o tiến trình: { $primary }; { $status_field }{ $status }; { $stdin_closed_early_field }{ $early }; { $stdout_field }{ $out }; { $stderr_field }{ $err }

journal.cli.share.provider.child.process.cleanup = lỗi i/o tiến trình: { $primary }; { $status_field }{ $status }; { $stdin_closed_early_field }{ $early }; { $stdout_field }{ $out }; { $stderr_field }{ $err }; { $cleanup_field }{ $cleanup }

journal.cli.share.provider.child.protocol = giao thức { $reason } ({ $status }): { $detail }; { $stdin_closed_early_field }{ $early }; { $stdout_field }{ $out }; { $stderr_field }{ $err }

journal.cli.share.provider.child.signal = tín hiệu { $signal }

journal.cli.share.provider.child.status.unknown = không rõ trạng thái

journal.cli.share.provider.child.truncated = { $bytes } [bị cắt bớt]

journal.cli.share.provider.child.unavailable = không có sẵn

journal.cli.share.provider.child.unexpected = tiến trình con không mong đợi ({ $status }); { $stdin_closed_early_field }{ $early }; { $stdout_field }{ $out }; { $stderr_field }{ $err }

journal.cli.share.provider.entities.read = không đọc được các thực thể: { $detail }

journal.cli.share.provider.entity.invalid = không tải được thực thể nhật ký { $entity }: { $detail }

journal.cli.share.provider.matching = đang đối chiếu { $facet }/{ $day }/{ $activity } với { $entity }

journal.cli.share.provider.model.unconfigured = chưa chọn mô hình. chọn một mô hình trong trang suy nghĩ.

journal.cli.share.provider.person.absent = không có người nào trong nhật ký này tên "{ $query }"

journal.cli.share.provider.person.ambiguous = "{ $query }" trùng tên nhiều người ({ $people }); dùng mã định danh thực thể

journal.cli.share.provider.presence.unavailable = không kiểm tra được sự có mặt: { $detail }

journal.cli.share.provider.segment.unavailable = không có bản tóm tắt đoạn: { $detail }

journal.cli.share.provider.talent.invalid = mô-đun xử lý "{ $talent }" trả về { $json } không hợp lệ: { $error }

journal.cli.share.provider.talent.prepare = mô-đun xử lý "{ $talent }": { $detail }

journal.cli.share.provider.talent.timeout.numeric = cấu hình "{ $talent }" khai báo { $timeout_s_field } không phải số

journal.cli.share.provider.talent.timeout.range = cấu hình "{ $talent }" khai báo { $timeout_s_field } ngoài khoảng được hỗ trợ

journal.cli.share.provider.talent.tokens = mô-đun xử lý "{ $talent }" không khai báo { $max_output_tokens_field }

journal.cli.share.provider.talent.type = loại mô-đun xử lý không được hỗ trợ: { $kind }

journal.cli.share.provider.talent.unfinished = mô-đun xử lý "{ $talent }" không hoàn tất: { $outcome }

journal.cli.share.startup.failed = { $command } gặp lỗi: { $detail }

journal.cli.share.startup.runtime.current = không phân giải được tệp chạy của tiến trình xử lý: { $error }

journal.cli.share.startup.runtime.parent = tệp chạy của tiến trình xử lý không có thư mục cha: { $path }

journal.cli.share.startup.runtime.root = không phân giải được thư mục gốc bản cài từ thư mục tệp chạy: { $path }

journal.cli.share.startup.sibling.missing = { $command } gặp lỗi: thiếu tệp chạy cùng cấp { $path }

journal.cli.share.startup.sibling.parent = { $command } gặp lỗi: tệp chạy hiện tại không có thư mục cha

journal.cli.share.transport.child.inspect = kiểm tra tiến trình con trước khi kết thúc: { $detail }

journal.cli.share.transport.child.reap = dọn tiến trình con: { $detail }

journal.cli.share.transport.child.retry = thử dọn lại tiến trình con: { $detail }

journal.cli.share.transport.child.terminate = kết thúc tiến trình con: { $detail }

journal.cli.share.transport.collector = trình thu gom { $pipe }: { $detail }

journal.cli.share.transport.collector.panic = trình thu gom { $pipe }: luồng gặp panic

journal.cli.share.transport.field.array = { $field } phải là mảng hoặc null

journal.cli.share.transport.field.boolean = { $field } phải là boolean

journal.cli.share.transport.field.optional = { $field } phải là chuỗi hoặc null

journal.cli.share.transport.field.string = { $field } phải là chuỗi

journal.cli.share.transport.field.strings = { $field } chỉ được chứa chuỗi

journal.cli.share.transport.object = bản ghi phải là đối tượng { $json }

journal.cli.share.transport.outcome = kết quả phản hồi không được hỗ trợ

journal.cli.share.transport.pipe.missing = đường truyền { $pipe } không có sẵn

journal.cli.share.transport.request.empty = { $contents } không được rỗng

journal.cli.share.transport.request.overflow = { $overflow } yêu cầu phần nội dung đầu tiên là văn bản

journal.cli.share.transport.schema = lược đồ bản ghi không được hỗ trợ

journal.cli.share.transport.stdout.limit = { $stdout } bị cắt bớt ở { $limit } byte

journal.cli.share.transport.usage = cần { $usage }

journal.cli.share.transport.worker.channel = kênh báo hoàn tất tiến trình xử lý pipe: { $detail }

journal.cli.share.transport.worker.join = chờ tiến trình xử lý { $pipe } kết thúc: luồng gặp panic

journal.cli.share.transport.worker.start = khởi chạy tiến trình xử lý { $pipe }: { $detail }

journal.cli.share.transport.writer = trình ghi { $stdin }: { $detail }

journal.cli.share.transport.writer.panic = trình ghi { $stdin }: luồng gặp panic

journal.cli.share.usage.match = cách dùng: { $syntax }

journal.cli.share.usage.package = cách dùng: { $syntax }

journal.cli.share.usage.root = cách dùng: { $syntax }

journal.cli.streams.arguments = cách dùng: { $syntax }{ $break }{ $command }: lỗi: đối số không nhận diện được: { $arguments }

journal.cli.streams.empty = chưa tìm thấy luồng dữ liệu nào

journal.cli.streams.header.day = ngày cuối

journal.cli.streams.header.name = tên

journal.cli.streams.header.segment = đoạn cuối

journal.cli.streams.header.sequence = thứ tự

journal.cli.streams.header.type = loại

journal.cli.streams.help = cách dùng: { $syntax }{ $paragraph }kiểm tra và quản lý danh tính của luồng dữ liệu{ $paragraph }đối số theo vị trí:{ $break }{ $indent }{ $name_input }{ $name_space }tên luồng dữ liệu cần kiểm tra (bỏ trống để liệt kê tất cả){ $paragraph }tùy chọn:{ $break }{ $indent }{ $help_input }{ $help_space }hiện trợ giúp này rồi thoát{ $break }{ $indent }{ $rebuild_input }{ $rebuild_space }dựng lại trạng thái luồng dữ liệu từ các tệp đánh dấu của từng đoạn{ $break }{ $indent }{ $verbose_input }{ $verbose_space }bật đầu ra chi tiết{ $break }{ $indent }{ $debug_input }{ $debug_space }bật log gỡ lỗi

journal.cli.streams.inspect.malformed = không đọc được luồng dữ liệu { $path }: bản ghi sai định dạng

journal.cli.streams.inspect.not.found = không tìm thấy luồng dữ liệu: { $name }

journal.cli.streams.list.error = không liệt kê được các luồng dữ liệu: { $error }

journal.cli.streams.marker.sequence = tệp đánh dấu không đọc được { $path }: số thứ tự không hợp lệ

journal.cli.streams.marker.unreadable = tệp đánh dấu không đọc được { $path }: không đọc được tệp đánh dấu

journal.cli.streams.rebuild.empty = { $segment_quantity ->
    *[other] chưa tìm thấy luồng dữ liệu nào (đã quét { $segments } đoạn)
}

journal.cli.streams.rebuild.result = { $stream_quantity ->
    *[other] đã dựng lại { $streams } luồng dữ liệu từ { $segment_quantity ->
        *[other] { $segments } đoạn:
    }
}

journal.cli.streams.record.malformed = không đọc được bản ghi luồng dữ liệu { $path }: bản ghi sai định dạng

journal.cli.streams.repair.ahead = { $stream }: số thứ tự trạng thái luồng dữ liệu đang đi trước các tệp đánh dấu; giữ nguyên

journal.cli.streams.repair.locked = { $stream }: không khóa được { $path }; giữ nguyên

journal.cli.streams.repair.malformed = { $stream }: bản ghi luồng dữ liệu sai định dạng tại { $path }; giữ nguyên

journal.cli.streams.repair.missing = { $stream }: không có bản ghi luồng dữ liệu tại { $path }; giữ nguyên

journal.cli.streams.repair.write.failed = { $stream }: không ghi được { $path }: không đặt được vào vị trí trong một bước

journal.cli.streams.segments.error = không liệt kê được các đoạn: { $error }

journal.cli.streams.supervisor = nhật ký chưa chạy. khởi động bằng "{ $command }" rồi thử lại.

journal.cli.talent.compose.facet.missing = không tìm thấy khía cạnh "{ $facet }"

journal.cli.talent.compose.prompt.path.has.no.parent = mô-đun xử lý { $talent }: đường dẫn câu lệnh không có thư mục cha

journal.cli.talent.compose.prompt.path.is.missing = mô-đun xử lý { $talent }: thiếu đường dẫn câu lệnh

journal.cli.talent.compose.schema.directory.is.unavailable = mô-đun xử lý { $talent }: thư mục lược đồ không có sẵn: { $error }

journal.cli.talent.compose.schema.file.could.not.be.read = mô-đun xử lý { $talent }: không đọc được tệp lược đồ: { $error }

journal.cli.talent.compose.schema.file.is.not.a.valid.json.schema = mô-đun xử lý { $talent }: tệp lược đồ không phải { $schema_format } hợp lệ: { $path }

journal.cli.talent.compose.schema.file.is.not.valid.json = mô-đun xử lý { $talent }: tệp lược đồ không phải { $json } hợp lệ: { $path }

journal.cli.talent.compose.schema.file.not.found.cause = mô-đun xử lý { $talent }: không tìm thấy tệp lược đồ: { $error }

journal.cli.talent.compose.schema.file.not.found.path = mô-đun xử lý { $talent }: không tìm thấy tệp lược đồ: { $path }

journal.cli.talent.compose.schema.must.be.a.string.got = mô-đun xử lý { $talent }: lược đồ phải là chuỗi, nhưng nhận { $type_name }: { $value }

journal.cli.talent.compose.schema.path.escapes.talent.directory = mô-đun xử lý { $talent }: đường dẫn lược đồ thoát ra ngoài thư mục mô-đun xử lý: { $path }

journal.cli.talent.compose.schema.path.must.be.relative = mô-đun xử lý { $talent }: đường dẫn lược đồ phải là đường dẫn tương đối: { $path }

journal.cli.talent.compose.schema.path.must.not.contain = mô-đun xử lý { $talent }: đường dẫn lược đồ không được chứa "..": { $path }

journal.cli.talent.compose.settings = không đọc được cấu hình nhật ký: { $detail }

journal.cli.talent.config.access.retired = câu lệnh "{ $talent }" đặt { $access_tier } đã ngừng dùng

journal.cli.talent.config.activities = câu lệnh chạy theo hoạt động "{ $talent }" phải có danh sách { $activities } không rỗng (các loại hoạt động cần khớp, hoặc { $all_types } cho mọi loại).

journal.cli.talent.config.budget.invalid = câu lệnh "{ $talent }" có { $max_output_tokens } không hợp lệ: { $value }. cần số nguyên dương được đo theo mô hình đi kèm.

journal.cli.talent.config.budget.required = câu lệnh "{ $talent }" thiếu { $max_output_tokens } bắt buộc. đo đầu ra lớn nhất trên mô hình đi kèm rồi khai báo gấp 1,5 lần con số đó, làm tròn lên bội số của 256.

journal.cli.talent.config.budget.retired = câu lệnh "{ $talent }" khai báo { $thinking_budget } đã ngừng dùng. suy nghĩ chỉ được đặt trong trang suy nghĩ, cho mô hình của chính người chủ.

journal.cli.talent.config.cwd.retired = câu lệnh "{ $talent }" đặt { $cwd } đã ngừng dùng

journal.cli.talent.config.frontmatter = không phân tích cú pháp được frontmatter từ { $path }

journal.cli.talent.config.output.required = câu lệnh "{ $talent }" có type={ $generate } nhưng thiếu trường { $output } bắt buộc.

journal.cli.talent.config.priority = câu lệnh theo lịch chạy "{ $talent }" thiếu trường { $priority } bắt buộc. mọi câu lệnh có { $schedule } phải khai báo mức ưu tiên rõ ràng.

journal.cli.talent.config.read = không đọc được { $path }: { $error }

journal.cli.talent.config.stat = không đọc được thông tin { $path }: { $error }

journal.cli.talent.config.stem = tên tệp mô-đun xử lý không có phần tên gốc { $encoding }: { $path }

journal.cli.talent.config.type.invalid = câu lệnh "{ $talent }" có loại không hợp lệ { $value }. cần { $generate }.

journal.cli.talent.config.type.required = câu lệnh "{ $talent }" có đầu ra nhưng thiếu trường { $type } bắt buộc.

journal.cli.talent.daily.accepted.response = thiếu phản hồi được chấp nhận

journal.cli.talent.daily.accepted.result = thiếu kết quả hàng ngày được chấp nhận

journal.cli.talent.daily.artifact.before = xung đột: tệp được tạo bắt buộc đã thay đổi sau khi chuẩn bị câu lệnh

journal.cli.talent.daily.artifact.changed = xung đột: đầu ra bắt buộc đã thay đổi sau khi chuẩn bị

journal.cli.talent.daily.artifact.snapshot = thiếu bản chụp tệp được tạo bắt buộc đã chốt

journal.cli.talent.daily.artifact.snapshot.invalid = bản chụp tệp được tạo đã chốt không hợp lệ: { $error }

journal.cli.talent.daily.attempt.day = thiếu ngày thử hàng ngày

journal.cli.talent.daily.attempt.day.invalid = ngày thử hàng ngày không hợp lệ

journal.cli.talent.daily.attempt.mismatch = { $key } hàng ngày không khớp

journal.cli.talent.daily.attempt.token = thiếu token lần thử hàng ngày

journal.cli.talent.daily.commit.observer = cần trạng thái dữ kiện thực thể

journal.cli.talent.daily.commit.suggest = cần trạng thái đề xuất thực thể

journal.cli.talent.daily.commit.text = cần đầu ra văn bản

journal.cli.talent.daily.facet.changed = xung đột: khía cạnh chứa mục này đã thay đổi sau khi chuẩn bị câu lệnh

journal.cli.talent.daily.facet.identity = thiếu danh tính khía cạnh đã chốt

journal.cli.talent.daily.facet.path = đường dẫn đầu ra khía cạnh không hợp lệ

journal.cli.talent.daily.maintenance.changed = xung đột: giờ hàng ngày đã thay đổi sau khi chuẩn bị câu lệnh

journal.cli.talent.daily.maintenance.output = đầu ra bảo trì không hợp lệ: { $error }

journal.cli.talent.daily.maintenance.primary = đầu ra bảo trì thiếu phần chính

journal.cli.talent.daily.maintenance.snapshot = thiếu bản chụp giờ hàng ngày đã chốt

journal.cli.talent.daily.observer.changed = xung đột: ghi nhận đã thay đổi sau khi chuẩn bị câu lệnh

journal.cli.talent.daily.observer.conflict = xung đột: { $error }

journal.cli.talent.daily.observer.entity.gone = xung đột: thực thể của ghi nhận không còn

journal.cli.talent.daily.observer.validation = kiểm tra hợp lệ: { $error }

journal.cli.talent.daily.output.outside = đầu ra hàng ngày nằm ngoài nhật ký

journal.cli.talent.daily.output.path = đường dẫn đầu ra hàng ngày không hợp lệ

journal.cli.talent.daily.owner.alias.claimed = xung đột: tên khác để đưa lên bản chính đã bị dùng sau khi chuẩn bị

journal.cli.talent.daily.owner.alias.target.detached = xung đột: đích của tên khác không còn gắn vào

journal.cli.talent.daily.owner.identity.blocked.facet = xung đột: tên đưa lên bản chính bị ẩn trong khía cạnh này

journal.cli.talent.daily.owner.identity.blocked.hidden = xung đột: thực thể đã ẩn nên tên không thay đổi

journal.cli.talent.daily.owner.identity.blocked.identity = xung đột: danh tính đưa lên bản chính bị ẩn

journal.cli.talent.daily.owner.identity.changed = xung đột: danh tính được đưa lên bản chính đã thay đổi sau khi chuẩn bị

journal.cli.talent.daily.owner.identity.deleted = xung đột: danh tính được đưa lên bản chính đã bị xóa sau khi chuẩn bị

journal.cli.talent.daily.owner.identity.disappeared = xung đột: danh tính đưa lên bản chính không còn

journal.cli.talent.daily.owner.identity.map.group.lost = xung đột: đề xuất đưa lên bản chính { $name } khớp { $directory }, nhưng đã mất nhóm ánh xạ danh tính

journal.cli.talent.daily.owner.identity.merged = xung đột: danh tính được đưa lên bản chính đã bị gộp đi sau khi chuẩn bị

journal.cli.talent.daily.owner.identity.moved = xung đột: danh tính được đưa lên bản chính đã bị chuyển sau khi chuẩn bị

journal.cli.talent.daily.owner.identity.unreadable = xung đột: đề xuất đưa lên bản chính { $name } tạo ra mã định danh thực thể { $slug }, nhưng không đọc được danh tính { $directory }

journal.cli.talent.daily.owner.merge.proposals.changed = xung đột: đề xuất gộp đã thay đổi sau khi chuẩn bị

journal.cli.talent.daily.owner.name.matches.multiple = xung đột: đề xuất đưa lên bản chính { $name } khớp { $count } danh tính theo tên

journal.cli.talent.daily.owner.no.usable.entity.id = xung đột: đề xuất đưa lên bản chính { $name } không có mã định danh thực thể dùng được

journal.cli.talent.daily.owner.owning.facet.changed.absent = xung đột: khía cạnh chứa mục này không còn tồn tại

journal.cli.talent.daily.owner.owning.facet.changed.invalid = xung đột: khía cạnh chứa mục này không có danh tính cố định hợp lệ

journal.cli.talent.daily.owner.owning.facet.changed.replaced = xung đột: khía cạnh chứa mục này đã bị thay thế sau khi chuẩn bị

journal.cli.talent.daily.owner.principal.grant.refused.exists = xung đột: nhật ký đã có chủ của nhật ký nên người này không được đánh dấu

journal.cli.talent.daily.owner.principal.grant.refused.name = xung đột: tên người chủ đã cấu hình không còn khớp với người này

journal.cli.talent.daily.owner.principal.settings = không đọc được cài đặt nhật ký nên người này không được đánh dấu là chủ của nhật ký

journal.cli.talent.daily.owner.promoted.entity.blocked.hidden = xung đột: thực thể được đưa lên bản chính đã ẩn

journal.cli.talent.daily.owner.promoted.entity.blocked.name = xung đột: thực thể được đưa lên bản chính { $name } đã ẩn

journal.cli.talent.daily.owner.relationship.changed = xung đột: quan hệ của đề xuất đưa lên bản chính đã thay đổi sau khi chuẩn bị

journal.cli.talent.daily.owner.relationship.occupied = xung đột: đề xuất đưa lên bản chính { $name } cần thư mục quan hệ { $relationship_dir }, nhưng thư mục này đã bị dùng

journal.cli.talent.daily.packet.absent = lần thử hàng ngày không có gói đã chốt

journal.cli.talent.daily.packet.digest = mã băm gói hàng ngày không khớp

journal.cli.talent.daily.packet.scope = phạm vi gói hàng ngày không khớp

journal.cli.talent.daily.packet.talent = mô-đun xử lý của gói hàng ngày không khớp

journal.cli.talent.daily.parse.entities = entities phải là mảng

journal.cli.talent.daily.parse.output = không phân tích cú pháp được đầu ra dạng JSON: { $error }

journal.cli.talent.daily.publication.plan = việc đặt vào vị trí cần kết quả đã tạo được giữ lại và đúng kế hoạch đã chuẩn bị

journal.cli.talent.daily.publication.record = thiếu bản ghi đặt vào vị trí

journal.cli.talent.daily.response.malformed = phản hồi hàng ngày đã giữ lại sai định dạng

journal.cli.talent.daily.retry.scope = phạm vi thử lại hàng ngày đã thay đổi

journal.cli.talent.daily.review.aliases = đề xuất đưa lên bản chính thiếu tên khác

journal.cli.talent.daily.review.eligibility = thiếu điều kiện xem lại đã chốt

journal.cli.talent.daily.review.hints = thiếu gợi ý xem lại đã chốt

journal.cli.talent.daily.review.inputs = thiếu đầu vào cho phép chạy xem lại đã chốt

journal.cli.talent.daily.review.merges = đầu ra xem lại thiếu danh sách gộp

journal.cli.talent.daily.review.name = đề xuất đã chốt thiếu tên

journal.cli.talent.daily.review.owner = thiếu trạng thái của người chủ cho lượt xem lại đã chốt

journal.cli.talent.daily.review.promotion = thiếu trạng thái của người chủ cho việc đưa lên bản chính đã chốt

journal.cli.talent.daily.review.promotion.changed = xung đột: trạng thái của người chủ cho việc đưa lên bản chính đã thay đổi sau khi chuẩn bị câu lệnh

journal.cli.talent.daily.review.promotions = đầu ra xem lại thiếu danh sách đưa lên bản chính

journal.cli.talent.daily.review.proposals = thiếu trạng thái đề xuất đã chốt

journal.cli.talent.daily.review.proposals.changed = xung đột: đề xuất gộp đã thay đổi sau khi chuẩn bị câu lệnh

journal.cli.talent.daily.review.type = đề xuất đã chốt thiếu loại

journal.cli.talent.daily.type = loại mô-đun xử lý không được hỗ trợ: { $kind }

journal.cli.talent.daily.validation.aliases = kiểm tra hợp lệ: đề xuất xem lại được đưa lên bản chính phải có mảng aliases

journal.cli.talent.daily.validation.json = kiểm tra hợp lệ: JSON { $shape } không hợp lệ: { $error }

journal.cli.talent.daily.validation.maintenance.missing = kiểm tra hợp lệ: thiếu phần chính của bảo trì

journal.cli.talent.daily.validation.maintenance.time = kiểm tra hợp lệ: phần chính của bảo trì phải có dạng HH:MM

journal.cli.talent.daily.validation.merges = kiểm tra hợp lệ: merges xem lại phải là mảng

journal.cli.talent.daily.validation.observer = kiểm tra hợp lệ: entities:entity_observer cần mảng entities

journal.cli.talent.daily.validation.promotions = kiểm tra hợp lệ: promotions xem lại phải là mảng

journal.cli.talent.daily.validation.suggest = kiểm tra hợp lệ: suggest entities phải là mảng

journal.cli.talent.daily.write.contract = quy ước ghi hàng ngày không được hỗ trợ cho { $talent }

journal.cli.talent.error.list.choice = cách dùng: { $syntax }{ $line_break }{ $program }: lỗi: đối số { $flag }: lựa chọn không hợp lệ: "{ $value }" (chọn từ { $choices })

journal.cli.talent.error.list.unknown = cách dùng: { $syntax }{ $line_break }{ $program }: lỗi: đối số không nhận diện được: { $arguments }

journal.cli.talent.error.list.value = cách dùng: { $syntax }{ $line_break }{ $program }: lỗi: đối số { $flag }: cần một đối số

journal.cli.talent.error.log.required = cách dùng: { $syntax }{ $line_break }{ $program }: lỗi: thiếu đối số bắt buộc: { $arguments }

journal.cli.talent.error.logs.count = cách dùng: { $syntax }{ $line_break }{ $program }: lỗi: đối số { $count_options }: giá trị số nguyên không hợp lệ: "{ $value }"

journal.cli.talent.error.logs.value = cách dùng: { $syntax }{ $line_break }{ $program }: lỗi: đối số { $flag }: cần một đối số

journal.cli.talent.error.passages.required = cách dùng: { $syntax }{ $line_break }{ $program }: lỗi: thiếu đối số bắt buộc: { $arguments }

journal.cli.talent.error.passages.unknown = cách dùng: { $syntax }{ $line_break }{ $program }: lỗi: đối số không nhận diện được: { $arguments }

journal.cli.talent.error.passages.value = cách dùng: { $syntax }{ $line_break }{ $program }: lỗi: đối số { $flag }: cần một đối số

journal.cli.talent.error.root.choice = cách dùng: { $syntax }{ $line_break }{ $program }: lỗi: đối số { $subcommand }: lựa chọn không hợp lệ: "{ $value }" (chọn từ { $choices })

journal.cli.talent.error.root.encoding = cách dùng: { $syntax }{ $line_break }{ $program }: lỗi: đối số không phải { $encoding } hợp lệ

journal.cli.talent.error.root.unknown = cách dùng: { $syntax }{ $line_break }{ $program }: lỗi: đối số không nhận diện được: { $arguments }

journal.cli.talent.error.show.required = cách dùng: { $syntax }{ $line_break }{ $program }: lỗi: thiếu đối số bắt buộc: { $arguments }

journal.cli.talent.error.show.unknown = cách dùng: { $syntax }{ $line_break }{ $program }: lỗi: đối số không nhận diện được: { $arguments }

journal.cli.talent.error.show.value = cách dùng: { $syntax }{ $line_break }{ $program }: lỗi: đối số { $flag }: cần một đối số

journal.cli.talent.facet.malformed = dữ liệu sai định dạng trong { $path }

journal.cli.talent.facet.malformed.line = dữ liệu sai định dạng trong { $path } tại dòng { $line }

journal.cli.talent.facet.object = khai báo khía cạnh không phải là đối tượng: { $path }

journal.cli.talent.floor.invalid.budget = thiếu hoặc không hợp lệ: { $budget }

journal.cli.talent.floor.mismatch = { $entries ->
    *[other] số lượng mục không khớp: đã phân tích cú pháp { $entries } mục nhưng có { $sources ->
        *[other] { $sources } nguồn mục
    }
}

journal.cli.talent.help.list = cách dùng: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $line_break }tùy chọn:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_12 }hiện trợ giúp này rồi thoát{ $line_break }{ $syntax_continuation_5 }{ $line_break }                        lọc theo loại lịch chạy{ $line_break }{ $syntax_continuation_7 }{ $line_break }                        lọc theo nguồn gốc{ $line_break }{ $indent_2 }{ $disabled_option }{ $gap_12 }gồm cả các câu lệnh đã tắt{ $line_break }{ $indent_2 }{ $json_option }{ $gap_16 }xuất dạng { $jsonl }

journal.cli.talent.help.log = cách dùng: { $syntax }{ $line_break }{ $line_break }đối số theo vị trí:{ $line_break }  { $id }mã định danh lần chạy{ $line_break }{ $line_break }tùy chọn:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_2 }hiện trợ giúp này rồi thoát{ $line_break }{ $indent_2 }{ $json_option }{ $gap_6 }xuất { $jsonl } thô{ $line_break }{ $indent_2 }{ $full_option }{ $gap_6 }mở rộng chi tiết sự kiện

journal.cli.talent.help.logs = cách dùng: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $line_break }đối số theo vị trí:{ $line_break }  { $agent }lọc theo một tác nhân cụ thể{ $line_break }{ $line_break }tùy chọn:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_12 }hiện trợ giúp này rồi thoát{ $line_break }{ $syntax_continuation_9 }{ $line_break }                        số lần chạy cần hiện (mặc định: 20){ $line_break }{ $indent_2 }{ $day_option }{ $gap_8 }chỉ hiện các lần chạy trong ngày này{ $line_break }{ $indent_2 }{ $daily_option }{ $gap_15 }chỉ hiện các lần chạy theo lịch hàng ngày{ $line_break }{ $indent_2 }{ $errors_option }{ $gap_14 }chỉ hiện các lần chạy lỗi{ $line_break }{ $indent_2 }{ $summary_option }{ $gap_13 }hiện bản tóm tắt theo nhóm

journal.cli.talent.help.passages = cách dùng: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }                           name{ $line_break }{ $line_break }sao chép chính xác các đoạn văn từ nguồn mà mô-đun xử lý hoạt động đọc.{ $line_break }một đơn vị nguồn ngắn được giữ nguyên không cần gọi mô hình; đơn vị dài hơn{ $line_break }cần một lượt hoàn thành để chọn phần sao chép. không có đoạn văn nào được ghi vào{ $line_break }nhật ký; mức dùng của lượt hoàn thành được ghi log như bình thường.{ $line_break }{ $line_break }đối số theo vị trí:{ $line_break }  { $name }tên mô-đun xử lý hoạt động, chẳng hạn work hoặc conversation{ $line_break }{ $line_break }tùy chọn:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_12 }hiện trợ giúp này rồi thoát{ $line_break }{ $indent_2 }{ $json_option }{ $gap_16 }xuất tài liệu đoạn văn dạng { $json }{ $line_break }{ $indent_2 }{ $day_option }{ $gap_8 }ngày của hoạt động{ $line_break }{ $indent_2 }{ $facet_option }{ $gap_10 }khía cạnh của hoạt động{ $line_break }{ $indent_2 }{ $activity_option }{ $gap_9 }mã định danh hoạt động

journal.cli.talent.help.root = cách dùng: { $syntax }{ $line_break }{ $line_break }kiểm tra cấu hình câu lệnh của mô-đun xử lý{ $line_break }{ $line_break }đối số theo vị trí:{ $line_break }{ $syntax_continuation_5 }{ $line_break }    { $list }liệt kê câu lệnh theo lịch chạy{ $line_break }    { $show }hiện chi tiết cho một câu lệnh cụ thể{ $line_break }    { $passages }sao chép đoạn văn nguồn từ nguồn của hoạt động{ $line_break }    { $logs }hiện log các lần chạy mô-đun xử lý gần đây{ $line_break }    { $log }hiện sự kiện của một lần chạy tác nhân{ $line_break }{ $line_break }tùy chọn:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_12 }hiện thông báo trợ giúp này rồi thoát{ $line_break }{ $indent_2 }{ $verbose_option }{ $gap_9 }bật đầu ra chi tiết{ $line_break }{ $indent_2 }{ $debug_option }{ $gap_11 }bật ghi log gỡ lỗi

journal.cli.talent.help.show = cách dùng: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }                           name{ $line_break }{ $line_break }đối số theo vị trí:{ $line_break }  { $name }tên câu lệnh{ $line_break }{ $line_break }tùy chọn:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_12 }hiện trợ giúp này rồi thoát{ $line_break }{ $indent_2 }{ $json_option }{ $gap_16 }xuất dạng { $jsonl }{ $line_break }{ $indent_2 }{ $prompt_option }{ $gap_14 }hiện đầy đủ ngữ cảnh câu lệnh (chế độ chạy thử){ $line_break }{ $indent_2 }{ $day_option }{ $gap_8 }ngày cho ngữ cảnh câu lệnh{ $line_break }{ $indent_2 }{ $segment_option }{ $gap_2 }đoạn cho câu lệnh chạy theo đoạn{ $line_break }{ $indent_2 }{ $facet_option }{ $gap_10 }khía cạnh cho câu lệnh nhiều khía cạnh{ $line_break }{ $indent_2 }{ $activity_option }{ $gap_9 }mã định danh hoạt động cho câu lệnh chạy theo hoạt động{ $line_break }{ $indent_2 }{ $query_option }{ $gap_10 }câu truy vấn mẫu cho tác nhân dùng công cụ{ $line_break }{ $indent_2 }{ $full_option }{ $gap_16 }hiện đầy đủ nội dung không cắt bớt

journal.cli.talent.hook.briefing.date.overflow = ngày của bản tóm tắt bị tràn số

journal.cli.talent.hook.briefing.failed = bước chuẩn bị bản tóm tắt buổi sáng gặp lỗi: { $error }

journal.cli.talent.hook.budget = yêu cầu đã chuẩn bị không vừa hạn mức đầu vào tối thiểu

journal.cli.talent.hook.daily.lookback = phạm vi lùi ngày theo lịch hàng ngày nằm ngoài { $range }

journal.cli.talent.hook.day.invalid = ngày không hợp lệ hoặc không phân tích cú pháp được: "{ $day }"

journal.cli.talent.hook.day.missing = thiếu ngày

journal.cli.talent.hook.document.stream = không phải đoạn nhập tài liệu

journal.cli.talent.hook.entity.minimum = gói thực thể cho { $entity } có ít nhất { $count } ký tự; tối đa là { $maximum }

journal.cli.talent.hook.entity.name = thiếu tên thực thể

journal.cli.talent.hook.entity.size = gói thực thể cho { $entity } có { $count } ký tự; tối đa là { $maximum }

journal.cli.talent.hook.facet.missing = thiếu khía cạnh

journal.cli.talent.hook.facet.read = không đọc được khía cạnh { $facet }: { $error }

journal.cli.talent.hook.facets.list = không liệt kê được các khía cạnh: { $error }

journal.cli.talent.hook.facts.size = ngữ cảnh dữ kiện về thực thể có { $count } ký tự; tối đa là { $maximum }

journal.cli.talent.hook.failure = hook { $phase } "{ $stage }" cho mô-đun xử lý "{ $talent }": { $detail }

journal.cli.talent.hook.identities.read = không đọc được danh tính thực thể: { $error }

journal.cli.talent.hook.identity.object = danh tính thực thể không phải là đối tượng: { $path }

journal.cli.talent.hook.lookup.control = thành phần đường dẫn không hợp lệ "{ $candidate }": tên chứa ký tự điều khiển

journal.cli.talent.hook.lookup.dotcomponent = thành phần đường dẫn không hợp lệ "{ $candidate }": { $dot } và { $parent } không phải tên hợp lệ

journal.cli.talent.hook.lookup.empty = thành phần đường dẫn không hợp lệ "{ $candidate }": tên rỗng

journal.cli.talent.hook.lookup.kind = { $path } không phải thư mục ({ $kind })

journal.cli.talent.hook.lookup.layout = bố cục trực tiếp cần luồng dữ liệu "{ $default_stream }", nhưng nhận { $stream }

journal.cli.talent.hook.lookup.rootorprefix = thành phần đường dẫn không hợp lệ "{ $candidate }": tên phải là một thành phần tương đối duy nhất

journal.cli.talent.hook.lookup.separator = thành phần đường dẫn không hợp lệ "{ $candidate }": tên chứa dấu phân cách đường dẫn

journal.cli.talent.hook.possible.no.prompt = mô-đun xử lý không có câu lệnh

journal.cli.talent.hook.resolution.absent = mục chưa rõ nghĩa đã giải quyết { $ambiguity } nêu thực thể { $entity } không có trong lần phân giải này

journal.cli.talent.hook.resolution.hidden = mục chưa rõ nghĩa đã giải quyết { $ambiguity } nêu thực thể đã ẩn { $entity }

journal.cli.talent.hook.review.changed = đầu vào xem lại đã thay đổi trong lúc chuẩn bị

journal.cli.talent.hook.stream.layout = bố cục trực tiếp cần luồng dữ liệu "{ $default_stream }", nhưng nhận "{ $stream }"

journal.cli.talent.hook.suggest.size = ngữ cảnh đề xuất thực thể có { $count } ký tự; tối đa là { $maximum }

journal.cli.talent.hook.suggestions.array = JSON đề xuất thiếu mảng { $entities }

journal.cli.talent.hook.suggestions.json = JSON đề xuất không hợp lệ trong { $path }: { $error }

journal.cli.talent.hook.suggestions.missing = thiếu tệp đề xuất: { $path }

journal.cli.talent.hook.sunday = ngày yêu cầu { $day } không phải chủ nhật

journal.cli.talent.hook.transcript.bytes = các byte bản chép lời không phải UTF-8 hợp lệ

journal.cli.talent.hook.transcript.read = không đọc được bản chép lời { $file }: { $error }

journal.cli.talent.hook.transcript.utf8 = bản chép lời { $file } không phải UTF-8: { $error }

journal.cli.talent.hook.week.incomplete = tuần kết thúc ngày { $end } chưa hết tính đến hôm nay { $today }

journal.cli.talent.last.age = { $age } trước

journal.cli.talent.last.age.duration = { $age } trước ({ $duration })

journal.cli.talent.list.empty = không tìm thấy câu lệnh nào khớp bộ lọc

journal.cli.talent.list.group.activity = hoạt động:

journal.cli.talent.list.group.cadence = nhịp chạy:

journal.cli.talent.list.group.daily = hàng ngày:

journal.cli.talent.list.group.segment = đoạn:

journal.cli.talent.list.group.unscheduled = không theo lịch:

journal.cli.talent.list.group.weekly = hàng tuần:

journal.cli.talent.list.header.last = lần chạy cuối

journal.cli.talent.list.header.name = tên

journal.cli.talent.list.header.tags = thẻ

journal.cli.talent.list.header.title = tiêu đề

journal.cli.talent.list.tag.disabled = đã tắt

journal.cli.talent.list.tag.fail = thất bại

journal.cli.talent.list.visible = { $count ->
    *[other] { $count } câu lệnh ({ $hidden } đã tắt bị ẩn, dùng { $disabled_flag })
}

journal.cli.talent.log.event.thinking = suy nghĩ

journal.cli.talent.log.event.tool = công cụ

journal.cli.talent.log.event.updated = đã cập nhật

journal.cli.talent.log.missing = không tìm thấy lần chạy mô-đun xử lý: { $run }

journal.cli.talent.log.tokens = { $result } [{ $input } vào/{ $output } ra]

journal.cli.talent.logs.day.invalid = định dạng { $day_flag } không hợp lệ: { $day }. cần { $day_format }.

journal.cli.talent.logs.total = tổng

journal.cli.talent.outcome.facet.write = FacetEntityWriteError: { $error }

journal.cli.talent.outcome.object = kết quả không phải đối tượng JSON

journal.cli.talent.outcome.observation.write = ObservationWriteError: { $error }

journal.cli.talent.outcome.observer.entities = entities không phải danh sách

journal.cli.talent.outcome.observer.parse = không phân tích cú pháp được kết quả dạng JSON

journal.cli.talent.outcome.review.arrays = kết quả thiếu các mảng cần có

journal.cli.talent.outcome.review.candidate = EntityReviewCandidateError: { $error }

journal.cli.talent.outcome.review.parse = JSON không hợp lệ

journal.cli.talent.passages.generate = đoạn văn nguồn không kết nối được tới generate: { $error }

journal.cli.talent.passages.generate.missing = đoạn văn nguồn không kết nối được tới generate: thiếu tệp chạy cùng cấp { $path }

journal.cli.talent.passages.generate.parent = đoạn văn nguồn không kết nối được tới generate: tệp chạy hiện tại không có thư mục cha

journal.cli.talent.passages.incomplete = một số đơn vị nguồn không có đoạn văn; xem kết quả của từng đơn vị

journal.cli.talent.passages.unavailable = không có đoạn văn nguồn: { $detail }

journal.cli.talent.passages.unit.failed = # đơn vị { $index } · { $kind } · không có đoạn văn: { $reason }

journal.cli.talent.passages.unit.failed.time = # đơn vị { $index } · { $kind } · { $time } · không có đoạn văn: { $reason }

journal.cli.talent.passages.unit.not.attempted = # đơn vị { $index } · { $kind } · chưa thử

journal.cli.talent.passages.unit.not.attempted.time = # đơn vị { $index } · { $kind } · { $time } · chưa thử

journal.cli.talent.passages.unit.passages = { $count ->
    *[other] # đơn vị { $index } · { $kind } · { $count } đoạn văn
}

journal.cli.talent.passages.unit.passages.time = { $count ->
    *[other] # đơn vị { $index } · { $kind } · { $time } · { $count } đoạn văn
}

journal.cli.talent.passages.verbatim = nguyên văn từ nguồn:

journal.cli.talent.path.absolute = đường dẫn nhật ký phải là đường dẫn tương đối

journal.cli.talent.path.backslash = đường dẫn nhật ký phải dùng dấu gạch chéo xuôi

journal.cli.talent.path.component = đường dẫn nhật ký chứa thành phần không hợp lệ

journal.cli.talent.path.day = ngày phải theo dạng { $day_format }

journal.cli.talent.path.empty = đường dẫn nhật ký không được rỗng

journal.cli.talent.path.escape = { $relative } thoát ra ngoài thư mục gốc của nhật ký (đã phân giải thành { $path })

journal.cli.talent.path.unreadable = đường dẫn nhật ký không đọc được

journal.cli.talent.prepare.configuration.name.declares.an.invalid.mobile.local.timeout = cấu hình "{ $name }" khai báo { $timeout } không hợp lệ

journal.cli.talent.prepare.invalid.config.must.have.type.day.or.prompt = cấu hình không hợp lệ: phải có { $type }, { $day } hoặc { $prompt }

journal.cli.talent.prepare.invalid.config.segment.or.span.requires.day = cấu hình không hợp lệ: { $segment } hoặc { $span } cần { $day }

journal.cli.talent.prepare.invalid.talent.type.kind = loại mô-đun xử lý không hợp lệ "{ $kind }"

journal.cli.talent.prepare.memory.incomplete = ngữ cảnh ký ức riêng tư chưa đầy đủ

journal.cli.talent.prepare.request.field.field.is.retired = trường yêu cầu "{ $field }" đã ngừng dùng

journal.cli.talent.prepare.request.overrides.field.for.talent.name.are.not.allowed = không được ghi đè "{ $field }" cho mô-đun xử lý "{ $name }" ({ $declared } != { $requested })

journal.cli.talent.prepare.request.overrides.for.field.are.not.allowed = không được ghi đè "{ $field }"; nhà cung cấp và mô hình suy nghĩ chỉ được cấu hình trong trang suy nghĩ

journal.cli.talent.prepare.request.overrides.for.field.are.not.allowed.budget = không được ghi đè "{ $field }"; hạn mức của mô-đun xử lý do chính mô-đun đó giữ

journal.cli.talent.prepare.segment.missing = { $count ->
    *[other] không tìm thấy thư mục đoạn: { $segments }
}

journal.cli.talent.prepare.talent.name.declares.field.in.frontmatter = mô-đun xử lý "{ $name }" khai báo "{ $field }" trong frontmatter; nhà cung cấp và mô hình suy nghĩ chỉ được cấu hình trong trang suy nghĩ

journal.cli.talent.prepare.talent.name.declares.outbound.approval.in.frontmatter = mô-đun xử lý "{ $name }" khai báo { $outbound_approval } trong frontmatter; trường này chỉ được đặt trong cấu hình khởi chạy, không được lấy từ định nghĩa mô-đun xử lý

journal.cli.talent.prepare.talent.name.not.found = không tìm thấy mô-đun xử lý "{ $name }"

journal.cli.talent.prepare.talent.request.missing.name = yêu cầu mô-đun xử lý thiếu tên

journal.cli.talent.preview.all.lines = (dùng { $full_flag } để xem đủ { $count } dòng)

journal.cli.talent.preview.banner = xem trước những gì mô-đun xử lý này sẽ gửi. cùng cách ghép như lần chạy thật; mô hình không được gọi.

journal.cli.talent.preview.effective = câu lệnh có hiệu lực cho: { $talent }

journal.cli.talent.preview.empty = (trống)

journal.cli.talent.preview.instruction = chỉ dẫn

journal.cli.talent.preview.no.day = chưa truyền ngày nên bản xem trước này không có các đoạn của ngày đó. truyền { $day_flag } { $day_format } để đưa vào.

journal.cli.talent.preview.omitted = { $count ->
    *[other] ... (đã bỏ qua { $count } dòng)
}

journal.cli.talent.preview.omitted.legacy = ... (đã bỏ qua { $count } dòng)

journal.cli.talent.preview.prestep = bản xem trước câu lệnh không ghép được mô-đun xử lý này: thiếu bước chuẩn bị bắt buộc.

journal.cli.talent.preview.recovery.choose.a.completed.owner.activity.not.an.anticipated.or.cogi = chọn một hoạt động đã hoàn tất của chủ của nhật ký, không phải bản ghi dự kiến hoặc cogitate.

journal.cli.talent.preview.recovery.choose.a.talent.configured.for.this.activity.kind = chọn mô-đun xử lý đã cấu hình cho loại hoạt động này.

journal.cli.talent.preview.recovery.choose.a.talent.that.loads.its.activity.s.sources = chọn mô-đun xử lý có tải nguồn của hoạt động.

journal.cli.talent.preview.recovery.choose.a.talent.that.reads.its.activity.source.without.a.pre = chọn mô-đun xử lý đọc nguồn hoạt động mà không cần bước chuẩn bị.

journal.cli.talent.preview.recovery.choose.a.talent.whose.required.pre.step.is.available.in.the = chọn mô-đun xử lý có bước chuẩn bị bắt buộc trong môi trường chạy gốc.

journal.cli.talent.preview.recovery.choose.a.talent.whose.schedule.is.activity = chọn mô-đun xử lý có lịch chạy là { $schedule }

journal.cli.talent.preview.recovery.choose.an.activity.id.stored.in.the.requested.day.and.facet = chọn mã định danh hoạt động có trong ngày và khía cạnh đã yêu cầu.

journal.cli.talent.preview.recovery.choose.an.activity.with.at.least.one.recorded.segment = chọn hoạt động có ít nhất một đoạn.

journal.cli.talent.preview.recovery.choose.either.activity.or.segment.not.both = chọn { $activity_flag } hoặc { $segment_flag }, không chọn cả hai.

journal.cli.talent.preview.recovery.correct.the.activity.preview.input.then.retry.detail = sửa đầu vào xem trước hoạt động rồi thử lại: { $detail }

journal.cli.talent.preview.recovery.correct.the.talent.configuration.detail = sửa cấu hình mô-đun xử lý: { $detail }

journal.cli.talent.preview.recovery.make.the.selected.activity.and.talent.eligible.then.retry = đảm bảo hoạt động và mô-đun xử lý đã chọn đều đủ điều kiện rồi thử lại.

journal.cli.talent.preview.recovery.make.the.selected.talent.eligible.then.retry = đảm bảo mô-đun xử lý đã chọn đủ điều kiện rồi thử lại.

journal.cli.talent.preview.recovery.pass.day.yyyymmdd.facet.name.and.activity.id = truyền { $day_flag } { $yyyymmdd }, { $facet_flag } { $name } và { $activity_flag } ID.

journal.cli.talent.preview.recovery.pass.day.yyyymmdd.with.activity = truyền { $day_flag } { $yyyymmdd } cùng với { $activity_flag }.

journal.cli.talent.preview.recovery.pass.facet.name.with.activity = truyền { $facet_flag } { $name } cùng với { $activity_flag }.

journal.cli.talent.preview.recovery.remove.duplicate.records.with.this.id.in.the.requested.day.a = gỡ các bản ghi trùng có mã định danh này trong ngày và khía cạnh đã yêu cầu.

journal.cli.talent.preview.recovery.repair.the.activity.span.so.every.segment.is.a.non.empty.str = sửa khoảng hoạt động để mọi đoạn đều là chuỗi không rỗng.

journal.cli.talent.preview.recovery.restore.a.readable.activity.record.file.then.retry.detail = khôi phục tệp bản ghi hoạt động đọc được rồi thử lại: { $detail }

journal.cli.talent.preview.recovery.restore.a.readable.segment.directory.then.retry.detail = khôi phục thư mục đoạn đọc được rồi thử lại: { $detail }

journal.cli.talent.preview.recovery.restore.readable.segment.directories.then.retry.detail = khôi phục các thư mục đoạn đọc được rồi thử lại: { $detail }

journal.cli.talent.preview.recovery.restore.the.selected.activity.segment.then.retry = khôi phục đoạn hoạt động đã chọn rồi thử lại.

journal.cli.talent.preview.skipped = mô-đun xử lý này sẽ không chạy: { $reason }

journal.cli.talent.show.body = phần nội dung:

journal.cli.talent.show.body.lines = { $count ->
    *[other] { $count } dòng
}

journal.cli.talent.show.hook = câu lệnh "{ $talent }" là câu lệnh hook và không thể chạy trực tiếp.

journal.cli.talent.show.missing = không tìm thấy câu lệnh: { $talent }

journal.cli.talent.show.missing.path = không tìm thấy câu lệnh: { $talent }{ $line_break }  đã tìm tại: { $path }

journal.cli.talent.show.variables = biến:

journal.cli.talent.startup.executable = mô-đun xử lý gặp lỗi: không kiểm tra được tệp chạy hiện tại: { $error }

journal.cli.talent.startup.package = mô-đun xử lý gặp lỗi: không tìm thấy gói { $package } đã cài

journal.cli.talent.work.duration = thời lượng nguồn Work không hợp lệ: { $error }

journal.cli.talent.work.duration.range = thời lượng nguồn Work nằm ngoài khoảng cho phép

journal.cli.talent.work.interval = khoảng nguồn Work không hợp lệ: { $error }

journal.cli.talent.work.interval.range = khoảng nguồn Work nằm ngoài khoảng cho phép

journal.cli.talent.work.key = đoạn nguồn Work không hợp lệ: { $segment }

journal.cli.talent.work.read = không đọc được kết quả đoạn Work: { $error }

journal.cli.talent.work.unavailable = đoạn nguồn Work không có sẵn: { $day }/{ $segment }

journal.cli.host.install.models.parakeet.not.used = nhật ký này không dùng Parakeet trên máy tính này nên không tải xuống. thêm { $force } để vẫn tải xuống.

journal.cli.talent.hook.week.arguments = dùng think --weekly với một ngày --day duy nhất.

journal.cli.talent.hook.week.changed = ngày đầu tuần đã thay đổi. kiểm tra quốc gia trong cài đặt trước khi chạy lại tác vụ hàng tuần.

journal.cli.talent.hook.week.repair = bản sửa hàng tuần này không còn đang chờ. kiểm tra trang đã lưu trước khi yêu cầu một bản sửa khác.

journal.cli.talent.hook.week.start = ngày { $day } nằm giữa chừng một tuần. dùng { $start } làm ngày đầu tiên hoặc kiểm tra quốc gia trong cài đặt.

journal.cli.talent.hook.week.unreadable = nhật ký của bạn không kiểm tra được tuần đã lưu cho ngày { $day }. kiểm tra các tệp trong reflections/weekly trước khi thử lại.

journal.cli.talent.hook.week.wait = nhật ký của bạn không cập nhật được tuần bắt đầu từ ngày { $day }. kiểm tra trang đã lưu và các bản sửa đang chờ trước khi thử lại.

journal.cli.journal.archive.argument = 不应出现的参数

journal.cli.journal.archive.day.exclusive = { $day_flag } 不能与 { $from_flag } 或 { $to_flag } 一起使用

journal.cli.journal.archive.day.invalid = { $token_day } 必须是有效的 { $token_yyyymmdd } 日期

journal.cli.journal.archive.day.required = { $day_flag } 必须提供 { $token_yyyymmdd }

journal.cli.journal.archive.encode.finish.body = 结束写入归档主体：{ $detail }

journal.cli.journal.archive.encode.finish.finalize = 归档收尾：{ $detail }

journal.cli.journal.archive.encode.member = 归档写入 { $member }：{ $detail }

journal.cli.journal.archive.encode.metadata = 无效的归档元数据 { $field } { $value }：{ $reason }

journal.cli.journal.archive.encode.source = 归档来源：{ $detail }

journal.cli.journal.archive.encode.write = 归档写入：{ $detail }

journal.cli.journal.archive.encode.writer = 无效的归档写入程序：{ $reason }

journal.cli.journal.archive.export.help = 用法：{ $syntax }{ $line_break }{ $line_break }为你的 journal 创建一个 { $token_zip }，包括设置和凭据。{ $line_break }处理日志、可重建的索引和缓存、锁和临时文件已排除。{ $line_break }使用日期筛选时，只包括所选日期。

journal.cli.journal.archive.export.help.v2 = 用法：{ $syntax }{ $line_break }{ $line_break }将你的 journal 导出为可迁移的 { $token_zip }，包括设置和凭据。{ $line_break }处理日志、可重建的搜索索引、缓存、锁文件和临时文件已排除。{ $line_break }使用 { $flag_without_processed_media } 时，已处理的音频和视频（包括导入的音频）已排除，而转写、摘要、照片、非媒体导入、留着的导入原始文件，以及未处理或失败的媒体仍包括在内。{ $line_break }使用日期筛选时，只包括所选日期（不包括设置、凭据、实体、分面或导入）。

journal.cli.journal.archive.exports.unsafe = 不安全的导出目录：{ $path }

journal.cli.journal.archive.fact.archive.output.contains.a.null.byte = 归档输出含有空字节

journal.cli.journal.archive.fact.archive.output.ends.with.a.separator = 归档输出以分隔符结尾

journal.cli.journal.archive.fact.archive.output.has.no.file.name = 归档输出没有文件名

journal.cli.journal.archive.fact.archive.output.has.no.parent = 归档输出路径没有父目录

journal.cli.journal.archive.fact.archive.output.must.be.one.file.name = 归档输出必须是一个文件名

journal.cli.journal.archive.fact.archive.output.parent.is.missing.or.unsafe = 归档输出的父目录缺失或不安全

journal.cli.journal.archive.fact.archive.output.path.is.not.valid.utf8 = 归档输出路径不是有效的 { $token_utf_8 }

journal.cli.journal.archive.fact.archive.output.uses.an.unsupported.prefix = 归档输出使用了不支持的前缀

journal.cli.journal.archive.fact.archive.parent.component.is.invalid = 归档路径的父目录组件无效

journal.cli.journal.archive.fact.block.device = 块设备

journal.cli.journal.archive.fact.character.device = 字符设备

journal.cli.journal.archive.fact.could.not.determine.writer.position = 无法确定写入程序位置

journal.cli.journal.archive.fact.could.not.read.writer.flags = 无法读取写入程序标志

journal.cli.journal.archive.fact.could.not.stat.writer = 无法通过 stat 检查写入程序

journal.cli.journal.archive.fact.directory = 目录

journal.cli.journal.archive.fact.fifo = 命名管道

journal.cli.journal.archive.fact.filesystem.root.is.not.a.directory = 文件系统根不是目录

journal.cli.journal.archive.fact.has.no.parent.directory = 没有父目录

journal.cli.journal.archive.fact.must.be.a.regular.file = 必须是普通文件

journal.cli.journal.archive.fact.must.be.empty = 必须为空

journal.cli.journal.archive.fact.must.be.opened.for.writing = 必须以写入方式打开

journal.cli.journal.archive.fact.must.be.positioned.at.the.start = 必须位于起始位置

journal.cli.journal.archive.fact.must.be.valid.utf8 = 必须是有效的 { $token_utf_8 }

journal.cli.journal.archive.fact.must.name.one.normal.file.leaf = 必须指定单个普通文件名

journal.cli.journal.archive.fact.must.not.be.opened.in.append.mode = 不得以追加模式打开

journal.cli.journal.archive.fact.must.resolve.to.an.absolute.path = 必须解析为绝对路径

journal.cli.journal.archive.fact.other = 其他

journal.cli.journal.archive.fact.regular.file = 普通文件

journal.cli.journal.archive.fact.relative.archive.output.requires.an.absolute.cwd = 归档输出路径为相对路径时，工作目录必须是绝对路径

journal.cli.journal.archive.fact.socket = 套接字

journal.cli.journal.archive.fact.symlink = 符号链接

journal.cli.journal.archive.fact.utf8.member.path.exceeds.zip.u16.byte.limit = { $token_utf_8 } 成员路径超出 { $token_zip } { $token_u16 } 字节上限

journal.cli.journal.archive.from.invalid = { $token_from } 必须是有效的 { $token_yyyymmdd } 日期

journal.cli.journal.archive.from.required = { $from_flag } 必须提供 { $token_yyyymmdd }

journal.cli.journal.archive.import.ambiguities = { $token_entities_ambiguities_jsonl } 处种类不匹配

journal.cli.journal.archive.import.appeared = { $relative } 在导入期间出现

journal.cli.journal.archive.import.busy = { $path } 处归档合并锁正忙：{ $detail }

journal.cli.journal.archive.import.cleanup = 清理解压内容 { $path } 失败：{ $detail }

journal.cli.journal.archive.import.compressed = { $count ->
   *[other] 归档文件 { $path } 为 { $bytes } 字节；上限是 { $maximum }
    }

journal.cli.journal.archive.import.coordinate = 导入计划中的段路径无效

journal.cli.journal.archive.import.directory.remains = 目录仍在

journal.cli.journal.archive.import.encrypted.extraction = 解压期间发现加密的归档条目：{ $entry }

journal.cli.journal.archive.import.encrypted.validation = 校验期间发现加密的归档条目：{ $entry }

journal.cli.journal.archive.import.entity = 实体 { $entity_id } 合并失败：{ $detail }

journal.cli.journal.archive.import.expanded = { $count ->
   *[other] 归档文件展开为 { $bytes } 字节；上限是 { $maximum }
    }

journal.cli.journal.archive.import.extract = 把 { $archive } 解压到 { $dir } 失败：{ $detail }

journal.cli.journal.archive.import.facet = 分面 { $facet } 合并失败：{ $detail }

journal.cli.journal.archive.import.handling = 处理 { $path } 时：{ $detail }

journal.cli.journal.archive.import.hidden.archive = 无法读取归档文件中哪些天的身体数据已隐藏，因此无法导入该归档文件

journal.cli.journal.archive.import.hidden.details = { $detail }；{ $warning }

journal.cli.journal.archive.import.hidden.target = 这个 journal 无法读取你隐藏了哪些天的身体数据，所以无法导入这个归档文件

journal.cli.journal.archive.import.hidden.warning = { $days ->
   *[other] { $days } 天的身体数据在归档文件里已隐藏，所以在这个 journal 里也已隐藏；你可以在身体页取消隐藏它们。
    }

journal.cli.journal.archive.import.invalid = 无效的归档文件 { $path }：{ $detail }

journal.cli.journal.archive.import.kind = { $relative } 处种类不匹配

journal.cli.journal.archive.import.legacy = 不支持 { $token_tgz } 或 { $token_tar_gz } 归档文件。如果它是旧的转移归档文件，就从它来自的 journal 把那一天重新导出为 { $token_zip }，再合并它，或者在较早的 { $token_2_x } 版本上把这个文件合并进一个新的空 journal，把那个 journal 导出为 { $token_zip }，再把那个 { $token_zip } 合并进你的 journal。

journal.cli.journal.archive.import.lock = { $path } 处归档合并锁失败：{ $detail }

journal.cli.journal.archive.import.log = { $path } 处决策日志写入失败：{ $detail }

journal.cli.journal.archive.import.magic = 无法识别归档文件魔数

journal.cli.journal.archive.import.marker = 归档文件的内容已在 journal 中，但之后更新 journal 的记录失败：{ $detail }

journal.cli.journal.archive.import.marker.day = { $day }：{ $detail }

journal.cli.journal.archive.import.merge = { $path } 处导入合并失败：{ $detail }

journal.cli.journal.archive.import.missing = 未找到归档文件：{ $path }

journal.cli.journal.archive.import.name = 非 { $token_utf_8 } 或缺少路径名

journal.cli.journal.archive.import.owner = 等待锁的持有者。只有确认 { $path } 处的锁持有者元数据已过时，才检查或移除它

journal.cli.journal.archive.import.path.encoding = { $path } 不是 { $token_utf_8 }

journal.cli.journal.archive.import.path.outside = { $path } 在 journal 之外

journal.cli.journal.archive.import.publish = 归档文件合并未完成：{ $detail }

journal.cli.journal.archive.import.redirect.entity = 这个 journal 已把 "{ $source_id }" 合并进 "{ $survivor }"，而且合并无法撤销，所以无法导入这个归档文件

journal.cli.journal.archive.import.redirect.facet = 这个 journal 有过一个名为 "{ $facet }" 的分面，它已被合并或重命名成另一个，现在这个名称指向那里，所以无法导入这个归档文件

journal.cli.journal.archive.import.segment = { $path } 处段合并失败：{ $detail }

journal.cli.journal.archive.import.segment.appeared = 导入期间，journal 中多出了一段内容

journal.cli.journal.archive.import.segment.changed = 导入期间，有一段内容被更改了

journal.cli.journal.archive.import.segment.symlink = 段中有符号链接

journal.cli.journal.archive.import.space = { $path } 可用空间不足：可用 { $available }，需要 { $required }

journal.cli.journal.archive.import.stage = { $path } 处暂存写入失败：{ $detail }

journal.cli.journal.archive.import.stage.changed = 归档暂存目录的父目录已更改

journal.cli.journal.archive.import.stopped = 导入已停止

journal.cli.journal.archive.import.symlink = 符号链接

journal.cli.journal.archive.import.traversal = 绝对路径或包含上级目录引用的路径

journal.cli.journal.archive.import.unambiguous = 无法唯一确定归档文件中的 journal 根目录

journal.cli.journal.archive.import.undo = { $detail }；撤销未完成：{ $failures }

journal.cli.journal.archive.import.undo.coordinate = 相对路径 { $relative }：{ $detail }

journal.cli.journal.archive.import.undo.restore = 恢复 { $relative }：{ $detail }

journal.cli.journal.archive.import.undo.rewrite = 重写标识映射：{ $detail }

journal.cli.journal.archive.import.undo.unlink = 移除 { $relative }：{ $detail }

journal.cli.journal.archive.import.unimplemented = import-sources: 未实现：{ $module }

journal.cli.journal.archive.import.unsafe.extraction = 解压期间不安全的归档条目：{ $entry }：{ $detail }

journal.cli.journal.archive.import.unsafe.validation = 校验期间不安全的归档条目：{ $entry }：{ $detail }

journal.cli.journal.archive.incomplete = { $committed } 已提交，{ $skipped } 已跳过，{ $failed } 失败

journal.cli.journal.archive.ios = 在 { $token_ios } 上不可用

journal.cli.journal.archive.merge.help = 用法：{ $syntax }

journal.cli.journal.archive.metadata.reason.invalid.calendar.date.or.time = 无效的日期或时间

journal.cli.journal.archive.metadata.reason.invalid.day = 无效的日

journal.cli.journal.archive.metadata.reason.invalid.hour = 无效的小时

journal.cli.journal.archive.metadata.reason.invalid.minute = 无效的分钟

journal.cli.journal.archive.metadata.reason.invalid.month = 无效的月

journal.cli.journal.archive.metadata.reason.invalid.second = 无效的秒

journal.cli.journal.archive.metadata.reason.must.contain.digits.in.numeric.positions = 数字位置必须包含数字

journal.cli.journal.archive.metadata.reason.must.not.be.empty = 不得为空

journal.cli.journal.archive.metadata.reason.must.not.contain.ascii.control.characters = 不得包含 ASCII 控制字符

journal.cli.journal.archive.metadata.reason.must.use.yyyy.mm.ddthh.mm.ssz = 必须使用 YYYY-MM-DDTHH:MM:SSZ

journal.cli.journal.archive.metadata.reason.second.must.be.in.seconds = 秒必须在 0..=59 内

journal.cli.journal.archive.metadata.reason.year.must.be.in.years = 年必须在 1980..=2107 内

journal.cli.journal.archive.negative.identity = 源标识为负

journal.cli.journal.archive.negative.size = 普通文件大小为负

journal.cli.journal.archive.offload.degraded = 警告：无法读取已移出本机媒体的完整记录。有些较早的录制文件可能只在你的备份里，不在这个 { $token_zip } 里。保留你的备份；在退役这个 journal 之前，先获取帮助。

journal.cli.journal.archive.offload.note = { $days ->
    *[other] 注意：{ $days } 天（{ $size }）的较早录制文件已移到你的备份里，不在这个 { $token_zip } 里。在你的 journal 中打开备份以查看或恢复它们。
}

journal.cli.journal.archive.omitted.media = { $files ->
   *[other] 已排除 { $size } 的已处理音频和视频（{ $files } 个文件）
    }

journal.cli.journal.archive.out.required = { $out_flag } 必须提供 { $token_path }

journal.cli.journal.archive.output.parent = 归档输出路径没有父目录

journal.cli.journal.archive.output.tree = 输出在已导出的 { $family } 树内

journal.cli.journal.archive.preview = 归档合并（日期：{ $days }）：0 项已提交，{ $skipped } 项已跳过，0 项失败。

journal.cli.journal.archive.publish.cleanup = 清理归档临时文件：{ $detail }

journal.cli.journal.archive.publish.createtemp = 创建归档临时文件：{ $detail }

journal.cli.journal.archive.publish.publish = 将归档文件保存到目标位置：{ $detail }

journal.cli.journal.archive.publish.syncdirectory = 同步归档目录：{ $detail }

journal.cli.journal.archive.publish.synctemp = 同步归档临时文件：{ $detail }

journal.cli.journal.archive.range = { $from_flag } 不得晚于 { $to_flag }

journal.cli.journal.archive.root.name = journal 根没有文件名

journal.cli.journal.archive.root.parent = journal 根目录没有父目录

journal.cli.journal.archive.scratch.name = 无法分配独占的归档临时文件

journal.cli.journal.archive.skipped = { $token_solstone_journal_archive_export }: 已跳过顶层条目：{ $skipped }

journal.cli.journal.archive.skipped.symlinks = { $count ->
   *[other] 注意：已跳过 { $count } 个符号链接（{ $paths }）；导出不跟随符号链接。
    }

journal.cli.journal.archive.skipped.symlinks.more = { $more ->
   *[other] 注意：已跳过 { $count } 个符号链接（{ $paths }，以及另外 { $more } 个）；导出不跟随符号链接。
    }

journal.cli.journal.archive.source.budget = 不支持的 journal 根 { $path }：归档来源超出支持的清点上限

journal.cli.journal.archive.source.changed = journal 来源在 { $member } 已更改

journal.cli.journal.archive.source.io.list.journal.directory = 列出 journal 目录：{ $detail }

journal.cli.journal.archive.source.io.list.journal.directory.member = 列出 journal 目录 { $member }：{ $detail }

journal.cli.journal.archive.source.io.member = { $operation } { $member }：{ $detail }

journal.cli.journal.archive.source.io.open.journal.directory.for.listing = 打开 journal 目录以便列出：{ $detail }

journal.cli.journal.archive.source.io.open.journal.directory.for.listing.member = 打开 journal 目录 { $member } 以列出其内容：{ $detail }

journal.cli.journal.archive.source.io.open.journal.directory.member = 打开 journal 目录 { $member }：{ $detail }

journal.cli.journal.archive.source.io.open.journal.file = 打开 journal 文件：{ $detail }

journal.cli.journal.archive.source.io.open.journal.file.member = 打开 journal 文件 { $member }：{ $detail }

journal.cli.journal.archive.source.io.open.retained.journal.root = 打开已保留的 journal 根：{ $detail }

journal.cli.journal.archive.source.io.open.retained.journal.root.member = 打开已保留的 journal 根 { $member }：{ $detail }

journal.cli.journal.archive.source.io.read.inventoried.file = 读取已清点的文件：{ $detail }

journal.cli.journal.archive.source.io.read.inventoried.file.member = 读取已清点的文件 { $member }：{ $detail }

journal.cli.journal.archive.source.io.read.regular.file.size = 读取普通文件大小：{ $detail }

journal.cli.journal.archive.source.io.read.regular.file.size.member = 读取普通文件大小 { $member }：{ $detail }

journal.cli.journal.archive.source.io.read.source.file.identity.member = 读取源文件标识 { $member }：{ $detail }

journal.cli.journal.archive.source.io.stat.inventoried.directory = 通过 stat 检查已清点的目录：{ $detail }

journal.cli.journal.archive.source.io.stat.inventoried.directory.member = 通过 stat 检查已清点的目录 { $member }：{ $detail }

journal.cli.journal.archive.source.io.stat.inventoried.file = 通过 stat 检查已清点的文件：{ $detail }

journal.cli.journal.archive.source.io.stat.inventoried.file.member = 通过 stat 检查已清点的文件 { $member }：{ $detail }

journal.cli.journal.archive.source.io.stat.journal.entry = 通过 stat 检查 journal 条目：{ $detail }

journal.cli.journal.archive.source.io.stat.journal.entry.member = 通过 stat 检查 journal 条目 { $member }：{ $detail }

journal.cli.journal.archive.source.io.stat.opened.inventoried.directory = 通过 stat 检查已打开且已清点的目录：{ $detail }

journal.cli.journal.archive.source.io.stat.opened.inventoried.directory.member = 通过 stat 检查已打开且已清点的目录 { $member }：{ $detail }

journal.cli.journal.archive.source.io.stat.opened.inventoried.file = 通过 stat 检查已打开且已清点的文件：{ $detail }

journal.cli.journal.archive.source.io.stat.opened.inventoried.file.member = 通过 stat 检查已打开且已清点的文件 { $member }：{ $detail }

journal.cli.journal.archive.source.io.stat.opened.journal.directory = 通过 stat 检查已打开的 journal 目录：{ $detail }

journal.cli.journal.archive.source.io.stat.opened.journal.directory.member = 通过 stat 检查已打开的 journal 目录 { $member }：{ $detail }

journal.cli.journal.archive.source.io.stat.opened.journal.file = 通过 stat 检查已打开的 journal 文件：{ $detail }

journal.cli.journal.archive.source.io.stat.opened.journal.file.member = 通过 stat 检查已打开的 journal 文件 { $member }：{ $detail }

journal.cli.journal.archive.source.missing = { $token_source } 不存在：{ $path }

journal.cli.journal.archive.source.regular = { $token_source } 必须是普通文件

journal.cli.journal.archive.source.required = 必须提供 { $token_source }

journal.cli.journal.archive.source.unsafe = 不安全的 journal 条目 { $member }：{ $kind }

journal.cli.journal.archive.source.windows.arm.recursive.namespace.witness = 启动递归命名空间见证：{ $detail }

journal.cli.journal.archive.source.windows.arm.recursive.namespace.witness.member = 启动递归命名空间见证 { $member }：{ $detail }

journal.cli.journal.archive.source.windows.borrow.admitted.journal.root = 借用已准入的 journal 根：{ $detail }

journal.cli.journal.archive.source.windows.borrow.admitted.journal.root.member = 借用已准入的 journal 根 { $member }：{ $detail }

journal.cli.journal.archive.source.windows.borrow.admitted.journal.root.namespace.watch = 借用已准入的 journal 根命名空间观察：{ $detail }

journal.cli.journal.archive.source.windows.borrow.admitted.journal.root.namespace.watch.member = 借用已准入的 journal 根命名空间观察 { $member }：{ $detail }

journal.cli.journal.archive.source.windows.cancel.recursive.namespace.witness = 取消递归命名空间见证：{ $detail }

journal.cli.journal.archive.source.windows.cancel.recursive.namespace.witness.member = 取消递归命名空间见证 { $member }：{ $detail }

journal.cli.journal.archive.source.windows.check.recursive.namespace.witness = 检查递归命名空间见证：{ $detail }

journal.cli.journal.archive.source.windows.check.recursive.namespace.witness.member = 检查递归命名空间见证 { $member }：{ $detail }

journal.cli.journal.archive.source.windows.create.recursive.namespace.witness.event = 创建递归命名空间见证事件：{ $detail }

journal.cli.journal.archive.source.windows.create.recursive.namespace.witness.event.member = 创建递归命名空间见证事件 { $member }：{ $detail }

journal.cli.journal.archive.source.windows.drain.recursive.namespace.witness = 排空递归命名空间见证：{ $detail }

journal.cli.journal.archive.source.windows.drain.recursive.namespace.witness.member = 排空递归命名空间见证 { $member }：{ $detail }

journal.cli.journal.archive.source.windows.list.retained.directory = 列出已保留的目录：{ $detail }

journal.cli.journal.archive.source.windows.list.retained.directory.member = 列出已保留的目录 { $member }：{ $detail }

journal.cli.journal.archive.source.windows.open.retained.relative.entry = 打开已保留的相对条目：{ $detail }

journal.cli.journal.archive.source.windows.open.retained.relative.entry.member = 打开已保留的相对条目 { $member }：{ $detail }

journal.cli.journal.archive.source.windows.parse.retained.directory.listing = 解析已保留的目录列表：{ $detail }

journal.cli.journal.archive.source.windows.parse.retained.directory.listing.member = 解析已保留的目录列表 { $member }：{ $detail }

journal.cli.journal.archive.source.windows.query.retained.entry.attributes = 查询已保留条目的属性：{ $detail }

journal.cli.journal.archive.source.windows.query.retained.entry.attributes.member = 查询已保留条目的属性 { $member }：{ $detail }

journal.cli.journal.archive.source.windows.query.retained.entry.identity = 查询已保留条目的标识：{ $detail }

journal.cli.journal.archive.source.windows.query.retained.entry.identity.member = 查询已保留条目的标识 { $member }：{ $detail }

journal.cli.journal.archive.source.windows.query.retained.entry.metadata = 查询已保留条目的元数据：{ $detail }

journal.cli.journal.archive.source.windows.query.retained.entry.metadata.member = 查询已保留条目的元数据 { $member }：{ $detail }

journal.cli.journal.archive.source.windows.query.retained.entry.type = 查询已保留条目的类型：{ $detail }

journal.cli.journal.archive.source.windows.query.retained.entry.type.member = 查询已保留条目的类型 { $member }：{ $detail }

journal.cli.journal.archive.source.windows.read.observed.file = 读取已观察文件：{ $detail }

journal.cli.journal.archive.source.windows.read.observed.file.member = 读取已观察文件 { $member }：{ $detail }

journal.cli.journal.archive.source.windows.reverify.retained.relative.directory.identity = 再次验证已保留的相对目录标识：{ $detail }

journal.cli.journal.archive.source.windows.reverify.retained.relative.directory.identity.member = 再次验证已保留的相对目录标识 { $member }：{ $detail }

journal.cli.journal.archive.source.windows.size.checked.read.buffer = 确定校验读取缓冲区的大小：{ $detail }

journal.cli.journal.archive.source.windows.size.checked.read.buffer.member = 确定校验读取缓冲区的大小 { $member }：{ $detail }

journal.cli.journal.archive.source.windows.trace.retained.relative.directory.listing.open = 追溯列出已保留相对目录时的打开操作：{ $detail }

journal.cli.journal.archive.source.windows.trace.retained.relative.directory.listing.open.member = 追溯列出已保留相对目录时的打开操作 { $member }：{ $detail }

journal.cli.journal.archive.source.windows.unsupported.arm.recursive.namespace.witness = 不支持的 journal 根 { $path }：启动递归命名空间见证

journal.cli.journal.archive.source.windows.unsupported.cancel.recursive.namespace.witness = 不支持的 journal 根 { $path }：取消递归命名空间见证

journal.cli.journal.archive.source.windows.unsupported.check.recursive.namespace.witness = 不支持的 journal 根 { $path }：检查递归命名空间见证

journal.cli.journal.archive.source.windows.unsupported.drain.recursive.namespace.witness = 不支持的 journal 根 { $path }：排空递归命名空间见证

journal.cli.journal.archive.source.windows.unsupported.wait.for.recursive.namespace.witness = 不支持的 journal 根 { $path }：等待递归命名空间见证

journal.cli.journal.archive.source.windows.wait.for.recursive.namespace.witness = 等待递归命名空间见证：{ $detail }

journal.cli.journal.archive.source.windows.wait.for.recursive.namespace.witness.member = 等待递归命名空间见证 { $member }：{ $detail }

journal.cli.journal.archive.space.overflow = 可用磁盘空间数值溢出

journal.cli.journal.archive.space.platform = 此平台不支持磁盘空间检查

journal.cli.journal.archive.summary = 归档合并：{ $committed } 项已提交，{ $skipped } 项已跳过，{ $failed } 项失败。

journal.cli.journal.archive.target.changed = 导出期间归档输出路径已更改：{ $path }

journal.cli.journal.archive.target.collision = 归档输出已存在：{ $path }

journal.cli.journal.archive.target.invalid = 无效的归档输出 { $path }：{ $reason }

journal.cli.journal.archive.target.io = { $operation } 对 { $path } 失败：{ $detail }

journal.cli.journal.archive.target.io.open.archive.output.filesystem.root = 为 { $path } 打开归档输出文件系统根失败：{ $detail }

journal.cli.journal.archive.target.io.open.archive.output.parent = 为 { $path } 打开归档输出的父目录失败：{ $detail }

journal.cli.journal.archive.target.io.retain.admitted.archive.output.parent = 为 { $path } 保留已准入的归档输出的父目录失败：{ $detail }

journal.cli.journal.archive.target.io.revalidate.admitted.archive.output.parent = 为 { $path } 重新验证已准入的归档输出的父目录失败：{ $detail }

journal.cli.journal.archive.target.io.stat.admitted.archive.output.parent = 为 { $path } 通过 stat 检查已准入的归档输出的父目录失败：{ $detail }

journal.cli.journal.archive.target.io.stat.archive.output.filesystem.root = 为 { $path } 通过 stat 检查归档输出文件系统根失败：{ $detail }

journal.cli.journal.archive.target.io.stat.archive.output.final.name = 为 { $path } 通过 stat 检查归档输出最终名称失败：{ $detail }

journal.cli.journal.archive.target.io.stat.archive.output.parent = 通过 stat 检查归档输出父目录失败，{ $path }：{ $detail }

journal.cli.journal.archive.target.io.stat.opened.archive.output.parent = 通过 stat 检查已打开归档输出的父目录失败，{ $path }：{ $detail }

journal.cli.journal.archive.target.io.stat.retained.archive.output.parent = 通过 stat 检查已保留归档输出的父目录失败，{ $path }：{ $detail }

journal.cli.journal.archive.target.unsafe = 归档输出是不安全的 { $kind }：{ $path }

journal.cli.journal.archive.target.windows.changed = 归档输出已更改：{ $path }

journal.cli.journal.archive.target.windows.io = 归档输出 { $path }：{ $detail }

journal.cli.journal.archive.target.windows.unsafe = 不安全的归档输出 { $path }：{ $reason }

journal.cli.journal.archive.temp.name = 无法分配唯一的归档临时名称

journal.cli.journal.archive.to.invalid = { $token_to } 必须是有效的 { $token_yyyymmdd } 日期

journal.cli.journal.archive.to.required = { $to_flag } 需要 { $token_yyyymmdd }

journal.cli.journal.archive.zero.write = 归档写入程序对非空写入返回了 0 字节

journal.cli.journal.facet.argument.ios = 在 { $platform } 上不可用

journal.cli.journal.facet.argument.unexpected = 不应出现的参数

journal.cli.journal.facet.content.unsafe = 不安全的分面内容：{ $path }

journal.cli.journal.facet.doctor.adopted.heading = 已接管的无主分面

journal.cli.journal.facet.doctor.adoption.failed = { $destination }（接管失败：{ $error }）

journal.cli.journal.facet.doctor.adoption.unmerged = { $folders_remaining ->
   *[other] { $destination }（接管失败：{ $error }；{ $unmerged } 未合并）
    }

journal.cli.journal.facet.doctor.argument.merge = { $merge_flag } 需要 { $adopt_flag }

journal.cli.journal.facet.doctor.collision.heading = 普通文件冲突

journal.cli.journal.facet.doctor.empty = 没有可报告的内容。

journal.cli.journal.facet.doctor.failed.heading = 处理失败的无主分面

journal.cli.journal.facet.doctor.fix.ios = { $fix_flag } 在 { $platform } 上不可用

journal.cli.journal.facet.doctor.folders.hidden = 名称以点开头的文件夹绝不会是分面，因此这些分面声明被忽略：{ $folders }

journal.cli.journal.facet.doctor.group.ambiguous = { $members }：名称与 { $facets } 相似；把文件夹重命名成其中一个，再带 { $adopt_flag } { $merge_flag } 运行

journal.cli.journal.facet.doctor.group.damaged = { $members }：名称与 { $facets } 相似，其 { $declaration } 需要先修复

journal.cli.journal.facet.doctor.help = 用法：{ $syntax }{ $line_break }{ $retire_syntax }

journal.cli.journal.facet.doctor.history.failed = 操作日志扫描失败：{ $error }

journal.cli.journal.facet.doctor.history.merged = { $name } 已合并到 { $destination }

journal.cli.journal.facet.doctor.history.recorded = 已从操作日志记录退役的分面名称：

journal.cli.journal.facet.doctor.history.renamed = { $name } 已重命名为 { $destination }

journal.cli.journal.facet.doctor.history.reused = 这些分面曾被重命名或合并掉，名称后来又给了新分面，因此使用这些名称的旧内容无法区分。没有更改：{ $names }

journal.cli.journal.facet.doctor.history.unknown = 操作日志提到这些名称，但没有去向：{ $names }。如果仍有内容使用其中一个名称，用 { $retire_arguments } 或 { $deleted_flag } 记录。

journal.cli.journal.facet.doctor.history.unrecorded = 操作日志显示已退役、但尚未记录的分面名称（带 { $fix_flag } 运行以记录）：

journal.cli.journal.facet.doctor.leftovers.failed = 无法读取合并残留：{ $error }

journal.cli.journal.facet.doctor.leftovers.kept = 分面合并留下的文件夹，可能存有某些文件的唯一副本。不要删除它们；带 { $fix_flag } 运行，把它们移到回收站：{ $folders }

journal.cli.journal.facet.doctor.leftovers.moved = 已把分面合并留下的文件夹原样移到回收站：{ $folders }

journal.cli.journal.facet.doctor.leftovers.safe = 来自已中断分面合并的残留文件夹，在没有合并正在运行时可以安全删除：{ $folders }

journal.cli.journal.facet.doctor.link.duplicate.open = { $facet }：'{ $id }' 被不止一个文件夹关联（{ $folders }）

journal.cli.journal.facet.doctor.link.duplicate.repaired = { $facet }：'{ $id }' 曾被不止一个文件夹关联（{ $folders }）

journal.cli.journal.facet.doctor.link.merged.open = { $folder_count ->
   *[other] { $facet }：'{ $id }' 已合并到 '{ $successor }'，文件夹 { $folders } 仍关联它
    }

journal.cli.journal.facet.doctor.link.merged.repaired = { $folder_count ->
   *[other] { $facet }：'{ $id }' 已合并到 '{ $successor }'，文件夹 { $folders } 曾关联它
    }

journal.cli.journal.facet.doctor.link.misnamed.open = { $facet }：'{ $id }' 由文件夹 { $folders } 关联，而不是名为 '{ $id }' 的文件夹

journal.cli.journal.facet.doctor.link.misnamed.repaired = { $facet }：'{ $id }' 曾由文件夹 { $folders } 关联，而不是名为 '{ $id }' 的文件夹

journal.cli.journal.facet.doctor.link.unreadable = { $facet }：文件夹 { $folders } 有一条无法读取或使用的关联

journal.cli.journal.facet.doctor.link.unreadable.check = { $facet }：文件夹 { $folders } 有一条无法读取或使用的关联；{ $fix_flag } 会保持原样

journal.cli.journal.facet.doctor.link.unreadable.undecided = { $facet }：文件夹 { $folders } 有一条无法读取或使用的关联（{ $fix_flag } 无法判断关联的是哪个实体，因此保持原样）

journal.cli.journal.facet.doctor.links.check = 待修复的实体关联（带 { $fix_flag } 运行可修复其中能处理的关联）：

journal.cli.journal.facet.doctor.links.check.failed = 实体关联检查失败：{ $error }

journal.cli.journal.facet.doctor.links.left = 保持原样的实体关联：

journal.cli.journal.facet.doctor.links.repair.failed = 实体关联修复失败：{ $error }

journal.cli.journal.facet.doctor.links.repaired = 已修复的实体关联：

journal.cli.journal.facet.doctor.links.rescan = 运行 '{ $rescan_command }' 以刷新索引。

journal.cli.journal.facet.doctor.lock.failed = 未取得分面锁：{ $error }

journal.cli.journal.facet.doctor.maintenance.heading = 合并提交后的维护失败

journal.cli.journal.facet.doctor.merge.collision = { $source } -> { $destination }：{ $path }（保留了 { $retained }）

journal.cli.journal.facet.doctor.merge.failed = { $source } -> { $destination }（合并在提交前失败：{ $error }）

journal.cli.journal.facet.doctor.merge.ios = 分面合并在 { $platform } 上不可用

journal.cli.journal.facet.doctor.merged.heading = 已合并的无主分面

journal.cli.journal.facet.doctor.merged.none = 未注册或合并任何无主分面。

journal.cli.journal.facet.doctor.merges.incomplete = 一个或多个无主分面合并已提交，但维护失败

journal.cli.journal.facet.doctor.orphans.count = { $count ->
   *[other] 找到 { $count } 个无主分面。带 { $adopt_flag } 运行以注册它们。
    }

journal.cli.journal.facet.doctor.orphans.heading = 无主分面：

journal.cli.journal.facet.doctor.orphans.held = 操作日志显示这些分面名称已退役，因此其文件夹未注册；带 { $fix_flag } 运行以记录：{ $folders }

journal.cli.journal.facet.doctor.orphans.none = 未找到无主分面。

journal.cli.journal.facet.doctor.orphans.retired = 这些文件夹的内容位于已合并或已重命名到另一分面的名称之下，因此未注册为分面；其中的文件留在原处：{ $folders }

journal.cli.journal.facet.doctor.queue.failed = 修复已完成，但其搜索更新无法排队：{ $error }

journal.cli.journal.facet.doctor.reference = - { $name }：{ $count }（{ $first } 至 { $last }）

journal.cli.journal.facet.doctor.references.command = 要恢复对其中一个分面的访问，运行：{ $retire_command }

journal.cli.journal.facet.doctor.references.failed = 引用扫描失败：{ $error }

journal.cli.journal.facet.doctor.references.missing = 段使用了这些分面名称，但这些分面并不存在，也未记录为已退役。访问范围仅限所选分面的智能体看不到这些内容；其他访问方式仍可看到：

journal.cli.journal.facet.doctor.registered.none = 没有无主分面被注册。

journal.cli.journal.facet.doctor.registration.failed = 已注册 { $slug }，但无法写入其记录：{ $error }

journal.cli.journal.facet.doctor.repair.failed = 无法修复退役的分面名称：{ $error }

journal.cli.journal.facet.doctor.repaired.count = { $repaired ->
   *[other] { $repaired } 个无主分面已修复。搜索索引正在补录。
    }

journal.cli.journal.facet.doctor.repaired.heading = 已修复的无主分面：

journal.cli.journal.facet.doctor.repairs.failed = 一个或多个无主分面修复失败

journal.cli.journal.facet.doctor.repairs.failed.count = { $repaired ->
   *[other] { $failed_orphans ->
       *[other] { $repaired } 个无主分面已修复；{ $failed_orphans } 个无主分面失败。运行 '{ $rescan_command }' 以刷新索引。
        }
    }

journal.cli.journal.facet.doctor.repairs.maintenance.count = { $repaired ->
   *[other] { $merges ->
       *[other] { $repaired } 个无主分面已修复；{ $merges } 次合并已提交，但提交后报告了维护失败。见上方“合并提交后的维护失败”。运行 '{ $rescan_command }' 以刷新索引。
        }
    }

journal.cli.journal.facet.doctor.retired.malformed = { $retired_path } 无法解析（{ $detail }）。带 { $fix_flag } 运行以重新构建；它预留的名称不会被释放。

journal.cli.journal.facet.doctor.retired.rebuilt = { $retired_path } 无法解析（{ $detail }）；已移到 { $path } 并重新构建。

journal.cli.journal.facet.doctor.retired.reserved = 这些名称无法追溯，已记为删除：{ $names }。

journal.cli.journal.facet.doctor.retired.unreadable = 无法读取 { $retired_path }（{ $detail }）。检查其权限；已保持原样。

journal.cli.journal.facet.doctor.search.failed = 搜索更新无法排队：{ $error }

journal.cli.journal.facet.doctor.search.queued = 搜索索引正在补录分面更改。

journal.cli.journal.facet.doctor.search.skipped = 搜索未更新，因为 { $retired_path } 还不能用。

journal.cli.journal.facet.doctor.twins.heading = 名称与你已有分面相似的文件夹：

journal.cli.journal.facet.doctor.twins.merge = 系统不会将这些文件夹注册为与现有分面并列的分面。带 { $adopt_flag } { $merge_flag } 运行可将它们并入现有分面。合并无法撤销；如果双方都有同一文件，将保留现有分面中的副本。

journal.cli.journal.facet.doctor.twins.preview = 要先预览合并某个文件夹会带入哪些内容：{ $merge_command } { $source } { $into_flag } { $destination } { $dry_run_flag }

journal.cli.journal.facet.doctor.unclear.heading = 保持原样的文件夹

journal.cli.journal.facet.doctor.variants.heading = 名称变体组：

journal.cli.journal.facet.doctor.variants.merge = 这些尚未注册。带 { $adopt_flag } { $merge_flag } 运行，把它们合并成一个。

journal.cli.journal.facet.doctor.variants.register = 带 { $adopt_flag } { $merge_flag } 运行，先把名称变体合并，再注册。

journal.cli.journal.facet.entry.unsafe = 不安全的分面条目：{ $path }

journal.cli.journal.facet.hidden.damaged = 无法读取 { $path } 处的隐藏名称，因此没有更改：{ $detail }

journal.cli.journal.facet.hidden.empty = 未给出名称

journal.cli.journal.facet.hidden.field.text = { $key } 不是文本

journal.cli.journal.facet.hidden.field.unknown = 未知字段 { $key }

journal.cli.journal.facet.hidden.names.list = { $names_field } 不是列表

journal.cli.journal.facet.hidden.row.empty = 名称为空

journal.cli.journal.facet.hidden.row.error = 名称 { $index }：{ $detail }

journal.cli.journal.facet.hidden.row.object = 不是对象

journal.cli.journal.facet.json.object = { $path } 不是 { $json_format } 对象

journal.cli.journal.facet.link.conflict = { $path } 在要合并的各文件夹里内容不同，因此没有合并

journal.cli.journal.facet.link.file.encoding = { $path } 不是 { $encoding } 文本

journal.cli.journal.facet.link.ids.exhausted = 笔记的 id 编号已用尽

journal.cli.journal.facet.link.invalid.name = '{ $name }' 不能用作实体 id

journal.cli.journal.facet.link.not.file = { $path } 是文件夹或链接，不是文件，因此没有合并

journal.cli.journal.facet.link.observation.corrupt = { $source } 中的观测值已损坏：{ $detail }

journal.cli.journal.facet.link.observation.malformed = { $source } 第 { $line } 行的观测值格式错误：{ $reason }

journal.cli.journal.facet.link.occupied = 文件夹 '{ $id }' 存有另一个实体，或无法读取

journal.cli.journal.facet.link.repair.destination = 合并目标分面中 '{ $id }' 的文件夹存有另一个实体，或无法读取，因此没有更改；运行 '{ $doctor_command }' 查看需要修复的内容

journal.cli.journal.facet.link.repair.named = '{ $facet }' 分面中 '{ $id }' 的文件夹存有另一个实体，或无法读取，因此没有更改；运行 '{ $doctor_command }' 查看需要修复的内容

journal.cli.journal.facet.link.successor.missing = 它所并入的实体未找到

journal.cli.journal.facet.log.action.queue = 操作日志的搜索更新无法排队：{ $error }

journal.cli.journal.facet.log.detections.queue = 分面检测未加入搜索队列 facet={ $facet } cause={ $error }

journal.cli.journal.facet.log.trash.unfinished = 回收站项 { $id }：已移动，稍后完成：{ $error }

journal.cli.journal.facet.merge.argument.confirm = 合并是永久的，无法撤销；先用 { $dry_run_flag } 检查，再带 { $yes_flag } 重新运行

journal.cli.journal.facet.merge.argument.dest = { $into_flag } 需要 { $destination_argument }

journal.cli.journal.facet.merge.argument.into = { $into_dest } 是必填参数

journal.cli.journal.facet.merge.argument.invalid = { $source_argument } 或 { $destination_argument } 无效

journal.cli.journal.facet.merge.argument.source = { $source_argument } 是必填参数

journal.cli.journal.facet.merge.cleanup.failed = 合并已完成，但无法移除残留文件夹：{ $error }；运行 '{ $repair_command }' 清理它们

journal.cli.journal.facet.merge.collisions.kept = 两个分面都有这些文件。'{ $destination }' 保留了自己的副本；'{ $source }' 里的副本仍保留，'{ $repair_command }' 会把它移到回收站：

journal.cli.journal.facet.merge.collisions.trashed = 两个分面都有这些文件。'{ $destination }' 保留了自己的副本；'{ $source }' 里的副本在回收站里：

journal.cli.journal.facet.merge.complete = 已将 '{ $source }' 合并到 '{ $destination }'。索引重新构建已完成。

journal.cli.journal.facet.merge.destination.absent = '{ $destination }' 不是分面

journal.cli.journal.facet.merge.destination.id = '{ $destination }' 还没有稳定 id；先运行 '{ $backfill_command }'

journal.cli.journal.facet.merge.destination.retired = '{ $destination }' 已记录为退役的分面名称；运行 '{ $doctor_command }' 查看详细信息

journal.cli.journal.facet.merge.detections.failed = 其检测未排队

journal.cli.journal.facet.merge.failed = 分面合并失败

journal.cli.journal.facet.merge.help = 用法：{ $syntax }

journal.cli.journal.facet.merge.preview.empty = 无。

journal.cli.journal.facet.merge.preview.entities = { $count ->
   *[other] { $count } 个实体在两个分面里都有关联；每个最终只留一条关联，并保留全部笔记。
    }

journal.cli.journal.facet.merge.preview.fields = '{ $destination }' 会保留自身值的实体字段（双方的值不同）：

journal.cli.journal.facet.merge.preview.files = 两个分面都有、且无法合并的文件。'{ $destination }' 会保留自己的副本，'{ $source }' 里的副本会进回收站：

journal.cli.journal.facet.merge.preview.heading = 试运行，没有更改。把 '{ $source }' 合并到 '{ $destination }' 会失去：

journal.cli.journal.facet.merge.preview.notes = { $count ->
   *[other] { $count } 条笔记会得到新编号，排在已有笔记之后。
    }

journal.cli.journal.facet.merge.preview.records = 因保留了另一条具有相同 id 的记录而将被丢弃的记录（每个 id 保留第一条，先读 '{ $destination }'）：

journal.cli.journal.facet.merge.preview.settings = '{ $source }' 的 { $declaration } 里的设置，不会被带过去。

journal.cli.journal.facet.merge.queue.failed = 修复已完成，但其搜索更新无法排队：{ $error }

journal.cli.journal.facet.merge.scratch.failed = 试运行无法移除临时副本 { $path }：{ $error }；没有其他更改，该文件夹可以删除

journal.cli.journal.facet.merge.source.absent = '{ $source }' 不是分面

journal.cli.journal.facet.merge.source.declared = '{ $source }' 是已声明的分面，不是无主文件夹

journal.cli.journal.facet.merge.source.only = '{ $source }' 是唯一未静音的分面，而 journal 至少要保留一个；先取消静音 '{ $destination }'

journal.cli.journal.facet.merge.source.retired = '{ $source }' 是已退役的分面名称

journal.cli.journal.facet.merge.trash.failed = 合并已完成，但被替换的文件无法移到回收站：{ $error }；它们仍被保留，'{ $repair_command }' 会把它们移到回收站

journal.cli.journal.facet.name.encoding = 分面名称不是 { $encoding }

journal.cli.journal.facet.name.unsafe = { $slug } 的分面声明不安全

journal.cli.journal.facet.notify.queue = 搜索更新无法排队：{ $error }

journal.cli.journal.facet.notify.search = 搜索未更新：{ $reason }

journal.cli.journal.facet.path.encoding = { $path } 不是 { $encoding }

journal.cli.journal.facet.path.plain = { $path } 不是普通路径

journal.cli.journal.facet.record.declaration.damaged = 分面声明已损坏：{ $detail }

journal.cli.journal.facet.record.declaration.exists = 分面声明已存在：{ $path }

journal.cli.journal.facet.record.declaration.invalid = 分面声明不是对象：{ $path }

journal.cli.journal.facet.record.declaration.missing = 缺少分面声明：{ $path }

journal.cli.journal.facet.record.declaration.unreadable = 无法读取分面声明：{ $detail }

journal.cli.journal.facet.record.id.duplicate = 磁盘上已存在此格式正确的分面标识符：{ $id }

journal.cli.journal.facet.record.id.entropy = 无法为标识符取得随机字节：{ $error }

journal.cli.journal.facet.record.id.exhausted = 生成唯一分面标识符时重试已用尽

journal.cli.journal.facet.record.link.invalid = 分面实体关联不是对象：{ $path }

journal.cli.journal.facet.record.malformed.activity = 无法读取 { $path } 第 { $line } 行的活动定义：{ $reason }

journal.cli.journal.facet.record.malformed.observation = { $source } 第 { $line } 行的观测值格式错误：{ $reason }

journal.cli.journal.facet.record.marker.invalid = 分面实体关联修复完成记号为空或格式错误：{ $path }

journal.cli.journal.facet.record.minimum = 分面 '{ $facet }' 是唯一已启用的分面；journal 至少要保留一个

journal.cli.journal.facet.record.missing.names = 缺少 { $names_field } 对象

journal.cli.journal.facet.record.name.retired = 分面名称 '{ $name }' 曾属于一个已合并或已重命名的分面，现在指向那个分面

journal.cli.journal.facet.record.not.object = 不是 { $json_format } 对象

journal.cli.journal.facet.record.reason.content = 应为对象，且内容是非空白字符串

journal.cli.journal.facet.record.reason.history = { $history_field } 字段无效

journal.cli.journal.facet.record.reason.id = { $id_field } 必须是无符号整数

journal.cli.journal.facet.record.reason.json = { $json_format } 无效

journal.cli.journal.facet.record.reason.object = 应为对象

journal.cli.journal.facet.record.reason.relation = 应为对象，且内容或关系是非空白字符串

journal.cli.journal.facet.record.reason.retired = { $retired_field } 字段无效

journal.cli.journal.facet.record.retired.conflict = 分面名称 '{ $name }' 已记录为退役，但结果不同

journal.cli.journal.facet.record.retired.damaged = 无法读取 { $retired_path }（{ $detail }）；运行 '{ $repair_command }'

journal.cli.journal.facet.record.source.snapshot = 快照

journal.cli.journal.facet.retire.argument = { $retire_flag } 需要 { $name_argument }，然后还要 { $into_facet } 或 { $deleted_flag }

journal.cli.journal.facet.retire.deleted = 已将 '{ $name }' 记录为已删除。搜索索引正在补录。

journal.cli.journal.facet.retire.encoding = 名称必须是 { $encoding }

journal.cli.journal.facet.retire.folder = '{ $name }' 是这个 journal 里的文件夹；只有已不存在的名称才能退役

journal.cli.journal.facet.retire.merged = 已将 '{ $name }' 记录为已合并到 '{ $target }'。搜索索引正在补录。

journal.cli.journal.facet.retire.name = '{ $name }' 不是分面名称

journal.cli.journal.facet.retire.target = '{ $target }' 不是带稳定 id 的分面；先运行 '{ $backfill_command }'

journal.cli.journal.facet.transaction.exists = 事务路径已存在：{ $path }

journal.cli.journal.facet.transaction.rollback = 事务失败并已回滚：{ $primary }

journal.cli.journal.facet.transaction.rollback.failed = 事务失败（{ $primary }）；回滚也失败（{ $rollback_error }）

journal.cli.journal.facet.trash.absent = 该项已不在回收站里

journal.cli.journal.facet.trash.busy = 该项正在恢复或抹掉

journal.cli.journal.facet.trash.io = 无法更改你的回收站：{ $error }

journal.cli.journal.facet.trash.missing = 你的 journal 里没有这样的 { $item }

journal.cli.journal.facet.trash.unfinished = 该项已进入回收站，journal 会完成剩余整理。

journal.cli.journal.facet.trash.unknown = 此构建无法恢复它

journal.cli.journal.help.desc.doctor = 检查 journal 状态和本机前置条件

journal.cli.journal.help.desc.down = 停止你的 journal

journal.cli.journal.help.desc.mcp = 连接编程智能体，并查看本机或远程 { $term } 连接途径

journal.cli.journal.help.desc.open = 在浏览器里打开你的 journal（例如：{ $example_cmd }）

journal.cli.journal.help.desc.setup = 在这台电脑上设置你的 journal

journal.cli.journal.help.desc.status = 显示你的 journal 是否存在，以及留着多少天的内容

journal.cli.journal.help.desc.up = 启动你的 journal 并等待就绪

journal.cli.journal.help.overview = { $invocation } - 这台电脑上的 journal{ $line_break }{ $line_break }用法：{ $syntax }{ $line_break }{ $line_break }{ $old_command } 已移到 '{ $invocation }'；本机 journal 操作使用该命令。{ $line_break }{ $line_break }本机命令：{ $line_break }{ $commands }{ $line_break }{ $line_break }进程命令：{ $line_break }{ $processes }{ $line_break }{ $line_break }journal 内命令：{ $line_break }{ $local }{ $line_break }{ $line_break }选项：{ $line_break }{ $indent_2 }{ $help_option }{ $gap_4 }显示此帮助{ $line_break }{ $syntax_continuation_17 }{ $line_break }{ $syntax_continuation_18 }

journal.cli.journal.help.path = usage: { $syntax }{ $line_break }{ $line_break }打印解析后的 journal 路径。

journal.cli.journal.help.root = usage: { $syntax }{ $line_break }{ $line_break }打印项目根目录。

journal.cli.journal.help.setup.copy = usage: { $syntax }

journal.cli.journal.help.status = usage: { $syntax }{ $line_break }{ $line_break }打印 journal 是否存在，以及有多少天。

journal.cli.journal.help.usage = 用法：{ $syntax }

journal.cli.journal.helper.inspect = { $code }: 无法查看原生 journal 可执行文件：{ $error }

journal.cli.journal.helper.missing.mac = { $code }: { $path }。重新安装 journal 应用。

journal.cli.journal.helper.missing.other = { $code }: { $path }。重新安装 { $package }。

journal.cli.journal.helper.mode.mac = { $code }: { $path }。重新安装 journal 应用。

journal.cli.journal.helper.mode.other = { $code }: { $path }。重新安装 { $package }。

journal.cli.journal.host.path.utf8 = 原生 journal 路径解析失败：解析得到的 journal 路径不是有效的 UTF-8

journal.cli.journal.host.status.absent = journal：{ $path }{ $line_break }来源：{ $source }{ $line_break }存在：否{ $line_break }天数：{ $days }

journal.cli.journal.host.status.directory = 原生 journal 状态失败：journal 根路径不是目录：{ $path }

journal.cli.journal.host.status.exists = journal：{ $path }{ $line_break }来源：{ $source }{ $line_break }存在：是{ $line_break }天数：{ $days }

journal.cli.journal.host.status.inspect = 原生 journal 状态失败：无法查看 { $path }：{ $error }

journal.cli.journal.host.status.mark = 标记：{ $mark }

journal.cli.journal.host.status.mark.unavailable = 目前不可用

journal.cli.journal.host.status.utf8 = 原生 journal 状态失败：解析得到的 journal 路径不是有效的 UTF-8

journal.cli.journal.indexer.argument.argument = 不应出现的参数

journal.cli.journal.indexer.argument.budget = { $budget_seconds_flag } 需要一个正数

journal.cli.journal.indexer.argument.drain = { $drain_flag } 需要 { $apply_flag }

journal.cli.journal.indexer.argument.duplicate = 不应出现或重复的参数

journal.cli.journal.indexer.argument.file = { $rescan_file_flag } 需要 { $path }

journal.cli.journal.indexer.argument.ios = 在 { $ios } 上不可用

journal.cli.journal.indexer.argument.missing.agent = { $agent_flag } 需要 { $agent }

journal.cli.journal.indexer.argument.missing.day = { $day_flag } 需要 { $day }

journal.cli.journal.indexer.argument.missing.day.from = { $day_from_flag } 需要 { $day }

journal.cli.journal.indexer.argument.missing.day.to = { $day_to_flag } 需要 { $day }

journal.cli.journal.indexer.argument.missing.facet = { $facet_flag } 需要 { $facet }

journal.cli.journal.indexer.argument.missing.limit = { $limit_flag } 需要一个非负整数

journal.cli.journal.indexer.argument.missing.offset = { $offset_flag } 需要一个非负整数

journal.cli.journal.indexer.argument.missing.stream = { $stream_flag } 需要 { $stream }

journal.cli.journal.indexer.argument.missing.top = { $top_flag } 需要一个非负整数

journal.cli.journal.indexer.argument.rescan.conflict = { $rescan_file_flag } 不能与 { $rescan_flag } 或 { $rescan_full_flag } 一起使用

journal.cli.journal.indexer.argument.unsupported = 不支持的文件

journal.cli.journal.indexer.build.building = 构建：正在构建

journal.cli.journal.indexer.build.complete = 构建：完成

journal.cli.journal.indexer.build.unknown = 构建：未知

journal.cli.journal.indexer.calendar.at = 行 { $line }：{ $reason }

journal.cli.journal.indexer.calendar.import = { $rel } 中的日历笔记已跳过：{ $error }

journal.cli.journal.indexer.calendar.line.repeat = 日历笔记第 { $line } 行重复了一个日程

journal.cli.journal.indexer.calendar.line.skip = 已跳过日历笔记第 { $line } 行：{ $reason }

journal.cli.journal.indexer.calendar.segment = 日历笔记已跳过：{ $rel } 不在段内

journal.cli.journal.indexer.calendar.settings = 一旦设置文件可读，就会列出 { $path } 中的日程：{ $error }

journal.cli.journal.indexer.calendar.source = 日历笔记只从日历数据流和日历导入中读取：{ $rel }

journal.cli.journal.indexer.calendar.unlisted = { $path } 中的日历笔记未列出：{ $reason }

journal.cli.journal.indexer.calendar.validation.account.must.be.a.string.or.null = { $account_field } 必须是字符串或 { $null_key }

journal.cli.journal.indexer.calendar.validation.all.day.must.be.true.or.false = { $all_day_field } 必须是 { $true_key } 或 { $false_key }

journal.cli.journal.indexer.calendar.validation.attendee.status.must.be.a.string.or.null = 参与者 { $status_field } 必须是字符串或 { $null_key }

journal.cli.journal.indexer.calendar.validation.attendee.you.must.be.true.or.false = 参与者 { $you_field } 必须是 { $true_key } 或 { $false_key }

journal.cli.journal.indexer.calendar.validation.attendees.must.be.an.array = { $attendees_field } 必须是数组

journal.cli.journal.indexer.calendar.validation.change.must.be.added.changed.or.removed = { $change_field } 必须是 { $added_changed_or_removed_key }

journal.cli.journal.indexer.calendar.validation.changed.at.falls.outside.the.segment.window = { $changed_at_field } 不在该段的时间范围内

journal.cli.journal.indexer.calendar.validation.changed.at.must.be.a.time.with.an.offset = { $changed_at_field } 必须是带时区偏移量的时间

journal.cli.journal.indexer.calendar.validation.each.attendee.must.be.an.object = 每个参与者必须是对象

journal.cli.journal.indexer.calendar.validation.end.cannot.be.read.as.a.date.or.time = { $end_field } 无法读取为日期或时间

journal.cli.journal.indexer.calendar.validation.end.is.before.start = { $end_field } 早于开始

journal.cli.journal.indexer.calendar.validation.end.must.be.a.string.or.null = { $end_field } 必须是字符串或 { $null_key }

journal.cli.journal.indexer.calendar.validation.event.and.occurrence.repeat.an.earlier.line = { $event_field } 和日程发生时间的组合与前面某行重复

journal.cli.journal.indexer.calendar.validation.event.must.be.a.non.empty.string = { $event_field } 必须是非空字符串

journal.cli.journal.indexer.calendar.validation.expanded.must.be.true.when.present = { $expanded_field } 存在时必须是 { $true_key }

journal.cli.journal.indexer.calendar.validation.field.missing = 缺少 { $key }

journal.cli.journal.indexer.calendar.validation.field.type = { $key } 必须是字符串或 { $null_input }

journal.cli.journal.indexer.calendar.validation.file.encoding = 文件不是 { $encoding }

journal.cli.journal.indexer.calendar.validation.file.holds.no.notes = 文件没有笔记

journal.cli.journal.indexer.calendar.validation.file.lines = 文件包含超过 5,000 条笔记

journal.cli.journal.indexer.calendar.validation.file.size = 文件超过 8 { $unit }

journal.cli.journal.indexer.calendar.validation.filename = 文件名必须是 { $prefix }，后接 64 位小写十六进制数字，再接 { $suffix }

journal.cli.journal.indexer.calendar.validation.import.must.be.a.non.empty.string = { $import_field } 必须是非空字符串

journal.cli.journal.indexer.calendar.validation.imported.at.must.be.a.time.with.an.offset = { $imported_at_key } 必须是带时区偏移量的时间

journal.cli.journal.indexer.calendar.validation.line.is.empty = 这一行是空的

journal.cli.journal.indexer.calendar.validation.line.is.not.a.json.object = 这一行不是 { $json_key } 对象

journal.cli.journal.indexer.calendar.validation.occurrence.cannot.be.read.as.a.date.or.time = { $occurrence_field } 无法读取为日期或时间

journal.cli.journal.indexer.calendar.validation.occurrence.must.be.a.string.or.null = { $occurrence_field } 必须是字符串或 { $null_key }

journal.cli.journal.indexer.calendar.validation.organizer.must.be.an.object.or.null = { $organizer_field } 必须是对象或 { $null_key }

journal.cli.journal.indexer.calendar.validation.person.field = { $what } { $key } 必须是字符串或 { $null_input }

journal.cli.journal.indexer.calendar.validation.segment.grid = 段必须在 journal 的网格上指定一个 300 秒窗口

journal.cli.journal.indexer.calendar.validation.segment.must.name.a.span.on.its.day = 段必须指定所属日期内的一个时段

journal.cli.journal.indexer.calendar.validation.start.and.end.must.be.dates.exactly.when.all.day.is.true = 当且仅当 { $all_day_field } 为 { $true_key } 时，{ $start_field } 和 { $end_field } 必须是日期

journal.cli.journal.indexer.calendar.validation.start.and.end.must.both.carry.an.offset.or.both.have.none = { $start_field } 和 { $end_field } 必须都带时区偏移量，或都不带

journal.cli.journal.indexer.calendar.validation.start.cannot.be.read.as.a.date.or.time = { $start_field } 无法读取为日期或时间

journal.cli.journal.indexer.calendar.validation.start.is.missing = 缺少 { $start_field }

journal.cli.journal.indexer.calendar.validation.version = { $v_field } 必须是 1

journal.cli.journal.indexer.chunker.activity = 不支持的桌面活动版本

journal.cli.journal.indexer.chunker.calendar = 日历笔记已跳过：{ $reason }

journal.cli.journal.indexer.chunker.lines = { $collapsed ->
   *[other] 索引时已合并 Markdown 中 { $collapsed } 个过长行的空白字符
    }

journal.cli.journal.indexer.classification.absent = 分类：数据库不存在

journal.cli.journal.indexer.classification.complete = 分类：已完成（已处理 { $processed }、未分类 { $unclassified }）

journal.cli.journal.indexer.classification.incomplete = 分类：游标 '{ $cursor }' 处的配套文件不完整（运行 '{ $repair }'）

journal.cli.journal.indexer.classification.mismatch = 分类：游标 '{ $cursor }' 处覆盖不一致（已处理 { $processed }、剩余 { $remaining }、缺少 { $missing }、未分类 { $unclassified }）

journal.cli.journal.indexer.classification.missing = { $missing ->
   *[other] 数据块分类覆盖不一致：缺少 { $missing } 行
    }

journal.cli.journal.indexer.classification.progress = 分类：进行中，游标 '{ $cursor }'（已处理 { $processed }、剩余 { $remaining }、缺少 { $missing }、未分类 { $unclassified }）

journal.cli.journal.indexer.classification.stall = 数据块分类回填已停滞：{ $err }

journal.cli.journal.indexer.classification.stalled = 分类：在 '{ $path }' 已停滞（已处理 { $processed }、剩余 { $remaining }、缺少 { $missing }、未分类 { $unclassified }）

journal.cli.journal.indexer.classification.unready = 分类：游标 '{ $cursor }' 处未就绪（运行 '{ $repair_command }'）

journal.cli.journal.indexer.database.absent = 索引：不存在

journal.cli.journal.indexer.database.files = 文件：磁盘上 { $discovered }、已索引 { $indexed }、最新 { $current }、已过时 { $stale }、缺少 { $missing }、失败 { $failed }、无主 { $orphaned }、保留到完整重新扫描 { $retained }、已不可索引但仍可搜到 { $ineligible_rows }、无法读取 { $unreadable }、不可索引 { $ineligible }

journal.cli.journal.indexer.database.present = 索引：存在

journal.cli.journal.indexer.database.sqlite = 不是 { $sqlite } 数据库

journal.cli.journal.indexer.database.unreadable = 索引：无法读取（{ $reason }）

journal.cli.journal.indexer.discovery.listing = glob 遍历失败：尝试读取 `{ $path }` 时出错：{ $error }

journal.cli.journal.indexer.discovery.pattern = 无效的通配模式：{ $error }

journal.cli.journal.indexer.discovery.prefix = 发现的路径 { $path } 不在根目录 { $root } 之下

journal.cli.journal.indexer.discovery.relative = 发现的路径不是有效的 { $encoding }：{ $path }

journal.cli.journal.indexer.discovery.root = glob 根目录不是有效的 { $encoding }：{ $path }

journal.cli.journal.indexer.drain.result = { $processed ->
   *[other] 已应用 { $processed } 项搜索更新；{ $failed } 项失败；{ $remaining } { $remaining ->
       *[other] 项仍在队列中。
    }
    }

journal.cli.journal.indexer.edge.blob = 边记录包含不支持的二进制值

journal.cli.journal.indexer.edge.day = 边的日期无效：{ $day }

journal.cli.journal.indexer.edge.dst = 边记录需要非空字符串 { $dst_field }

journal.cli.journal.indexer.edge.event = 事件时间戳超出 { $integer } 范围

journal.cli.journal.indexer.edge.integer = 边的整数字段 { $field } 超出 { $integer } 范围

journal.cli.journal.indexer.edge.json = 为 { $path } 解析边来源 { $json } 失败：{ $error }

journal.cli.journal.indexer.edge.kind = 未知的边种类：{ $kind }

journal.cli.journal.indexer.edge.path = 无效的观测值路径：{ $path }

journal.cli.journal.indexer.edge.payload = { $source } 的载荷必须是 { $json } 对象，实际为 { $value_type }

journal.cli.journal.indexer.edge.refresh = 跳过 { $rel } 的边刷新：{ $error }

journal.cli.journal.indexer.edge.relation = 观测值关系缺少 { $kind_field }

journal.cli.journal.indexer.edge.segment.day = 段的日期无效：{ $day }

journal.cli.journal.indexer.edge.segment.key = 无效的段键：{ $segment }

journal.cli.journal.indexer.edge.segment.time = 段时间戳超出 { $integer } 范围

journal.cli.journal.indexer.edge.src = 边记录需要非空字符串 { $src_field }

journal.cli.journal.indexer.edge.string = 无法对 { $field } 的 { $value_type } 类型值复现 { $python }

journal.cli.journal.indexer.edge.target = 观测值关系 { $target_field } 必须是非空字符串

journal.cli.journal.indexer.edge.type = { $source } 的边种类必须是字符串，实际为 { $value_type }

journal.cli.journal.indexer.edge.unsupported = 边字段 { $field } 不支持 { $value_type }

journal.cli.journal.indexer.error.file = rescan-file 失败：{ $detail }

journal.cli.journal.indexer.error.rebuild = 边重新构建失败：{ $detail }

journal.cli.journal.indexer.error.reset = 重置失败：{ $detail }

journal.cli.journal.indexer.error.scan = 扫描失败：{ $detail }

journal.cli.journal.indexer.files.activity.membership.insert = 为 { $rel } 插入活动成员关系失败：{ $error }

journal.cli.journal.indexer.files.activity.provenance.insert = 为 { $rel } 插入活动出处失败：{ $error }

journal.cli.journal.indexer.files.calendar.listing = 为 { $rel } 列出日历失败：{ $error }

journal.cli.journal.indexer.files.calendar.note.insert = 为 { $rel } 插入日历笔记失败：{ $error }

journal.cli.journal.indexer.files.chunk.group.offset.insert = 为 { $rel } 插入数据块组偏移失败：{ $error }

journal.cli.journal.indexer.files.chunk.insert = 为 { $rel } 插入数据块失败：{ $error }

journal.cli.journal.indexer.files.chunk.source.mapping = 为 { $rel } 映射数据块来源失败：{ $error }

journal.cli.journal.indexer.files.classification.insert = 为 { $rel } 插入分类失败：{ $error }

journal.cli.journal.indexer.files.content.read = 为 { $rel } 读取内容失败：{ $error }

journal.cli.journal.indexer.files.facet = 为 { $rel } 扫描分面声明失败：{ $error }

journal.cli.journal.indexer.files.hidden = { $rel } 暂时已排除在搜索之外：{ $cause }

journal.cli.journal.indexer.files.memory.chain.serialization = 为 { $rel } 序列化记忆链失败：{ $error }

journal.cli.journal.indexer.files.memory.missing = { $rel } 缺少已校验的记忆原始文件

journal.cli.journal.indexer.files.memory.origin.serialization = 为 { $rel } 序列化记忆来源失败：{ $error }

journal.cli.journal.indexer.files.memory.original.insert = 为 { $rel } 插入记忆原始文件失败：{ $error }

journal.cli.journal.indexer.files.memory.utf = { $rel } 的记忆原始文件不是 { $utf }：{ $error }

journal.cli.journal.indexer.files.partial = { $rel } 暂时已部分排除在搜索之外：{ $cause }

journal.cli.journal.indexer.files.screen.text.source.insert = 为 { $rel } 插入屏幕文字来源失败：{ $error }

journal.cli.journal.indexer.generation.locked = 索引代号：{ $generation }（此版本最多读到 { $known }；可写：否）

journal.cli.journal.indexer.generation.writable = 索引代号：{ $generation }（此版本最多读到 { $known }；可写：是）

journal.cli.journal.indexer.help.drain = 用法：{ $syntax }{ $line_break }应用已排队的搜索更新。{ $force_flag } 包含延迟的重试。{ $line_break }{ $budget_seconds_flag } 在 N 秒后停止处理队列。剩余不足 300 秒时，整个 journal 的更新不会开始，并留在队列中。

journal.cli.journal.indexer.help.main = 用法：{ $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $syntax_continuation_3 }{ $line_break }{ $syntax_continuation_4 }

journal.cli.journal.indexer.help.path = 用法：{ $syntax }

journal.cli.journal.indexer.help.status = 用法：{ $syntax }

journal.cli.journal.indexer.hidden.activity = 无法判断此活动是否已隐藏：无法读取 { $rel }：{ $error }

journal.cli.journal.indexer.hidden.damaged = 无法判断此活动是否已隐藏：{ $path } 有一行不是记录

journal.cli.journal.indexer.hidden.days = 无法判断哪些天的身体数据已隐藏：无法读取 { $path }

journal.cli.journal.indexer.hidden.trash = 无法判断 journal 正在重新创建什么：{ $error }

journal.cli.journal.indexer.hidden.week = 无法判断此周页面已排除什么：无法读取 { $path }

journal.cli.journal.indexer.hidden.weeks = 无法判断周页面已排除什么：无法读取 { $path }

journal.cli.journal.indexer.merge.commit = 索引正确，只是尚未合并整理：无法提交 { $fts } 合并索引段：{ $error }

journal.cli.journal.indexer.merge.failed = 索引正确，只是尚未合并整理：{ $fts } 合并索引段失败：{ $error }

journal.cli.journal.indexer.merge.start = 索引正确，只是尚未合并整理：无法启动 { $fts } 合并索引段事务：{ $error }

journal.cli.journal.indexer.migration.child = 段聚合迁移保留了 { $rel_segment }：子文件尚未更新到最新状态：{ $rel }

journal.cli.journal.indexer.migration.discovery = 段聚合迁移保留了 { $rel_segment }：talent 发现失败：{ $error }

journal.cli.journal.indexer.migration.files = 迁移后索引文件仍在：{ $paths }

journal.cli.journal.indexer.migration.mtime = 段聚合迁移保留了 { $rel_segment }：为 { $rel } 读取 mtime 失败：{ $error }

journal.cli.journal.indexer.migration.retained = 段聚合迁移保留了 { $rel }：{ $error }

journal.cli.journal.indexer.migration.unclassified = 段聚合迁移保留了 { $rel_segment }：未分类的 talent Markdown { $rel }

journal.cli.journal.indexer.original.incomplete = { $rel } 的记忆原始文件不完整：{ $state }

journal.cli.journal.indexer.original.retained = 无法检查 { $rel } 的记忆原始文件；已保留缓存索引：{ $state }

journal.cli.journal.indexer.original.state.absent = 不存在

journal.cli.journal.indexer.original.state.corrupt = 已损坏

journal.cli.journal.indexer.original.state.deleted = 已删除

journal.cli.journal.indexer.original.state.ready = 就绪

journal.cli.journal.indexer.original.state.staged = 已暂存

journal.cli.journal.indexer.original.state.unavailable = 不可用（{ $detail }）

journal.cli.journal.indexer.original.state.unready = 未就绪

journal.cli.journal.indexer.path.ready = 路径查找：就绪

journal.cli.journal.indexer.path.unready = 路径查找：未就绪

journal.cli.journal.indexer.progress.absent = 分类：不存在

journal.cli.journal.indexer.progress.complete = 分类：已完成

journal.cli.journal.indexer.progress.incomplete = 分类：不完整

journal.cli.journal.indexer.progress.stalled = 分类：在 { $path } 已停滞

journal.cli.journal.indexer.progress.unknown = 分类：在未知路径已停滞

journal.cli.journal.indexer.query.absent = journal 索引不存在：{ $path }

journal.cli.journal.indexer.query.column.agent = 智能体

journal.cli.journal.indexer.query.column.day = 日期

journal.cli.journal.indexer.query.column.facet = 分面

journal.cli.journal.indexer.query.empty = journal 索引为空：{ $path }

journal.cli.journal.indexer.query.error = { $command }: { $detail }

journal.cli.journal.indexer.query.input = stdin 读取失败：{ $error }

journal.cli.journal.indexer.query.locked = journal 索引已锁定（{ $path }）：{ $detail }

journal.cli.journal.indexer.query.more = … +{ $remaining } 条

journal.cli.journal.indexer.query.none = 未找到结果

journal.cli.journal.indexer.query.output = stdout 写入失败：{ $error }

journal.cli.journal.indexer.query.owner = 连接查询需要拥有者

journal.cli.journal.indexer.query.prompt = 搜索>

journal.cli.journal.indexer.query.showing = { $total ->
   *[other] 显示第 { $first } 至第 { $last } 条结果，共 { $total } 条
    }

journal.cli.journal.indexer.query.total =
    { $total ->
   *[other] 总计：{ $total } 个数据块
    }

journal.cli.journal.indexer.query.unreadable = journal 索引无法读取（{ $path }）：{ $detail }

journal.cli.journal.indexer.receipt.absent = 上次扫描：未保存

journal.cli.journal.indexer.receipt.full.finished = 上次扫描：完整扫描于 { $time }，已索引 { $indexed }，已移除 { $removed }，失败 { $failed }

journal.cli.journal.indexer.receipt.full.stopped = 上次扫描：完整扫描于 { $time } 停止：{ $error }

journal.cli.journal.indexer.receipt.light.finished = 上次扫描：轻量扫描于 { $time }，已索引 { $indexed }，已移除 { $removed }，失败 { $failed }

journal.cli.journal.indexer.receipt.light.stopped = 上次扫描：轻量扫描于 { $time } 停止：{ $error }

journal.cli.journal.indexer.rel.absolute = { $rel } 必须是相对于 journal 的 { $rel } 路径

journal.cli.journal.indexer.rel.backslash = { $rel } 必须使用 { $posix } 分隔符

journal.cli.journal.indexer.rel.empty = { $rel } 必须非空

journal.cli.journal.indexer.rel.invalidcomponent = { $rel } 不得包含空的、{ $current_component } 或 { $parent_component } 组件

journal.cli.journal.indexer.rel.trash = { $rel } 不得指向回收站

journal.cli.journal.indexer.scan.calendar.invites = 日历邀请尚未关联：{ $error }

journal.cli.journal.indexer.scan.connections = 这次重新扫描没有新增连接。运行 { $rebuild_command }，立即把仍在等待的连接更新到最新。

journal.cli.journal.indexer.scan.connections.failed = 未对照实体变更检查连接：{ $error }

journal.cli.journal.indexer.scan.deferred = 完整的搜索索引更新已在处理这些变更，因此本次检查未重复处理。运行 { $status_command } 查看详情。

journal.cli.journal.indexer.scan.edge.skip = 跳过 { $rel } 的边提取：{ $error }

journal.cli.journal.indexer.scan.failed = { $indexed ->
   *[other] 已索引 { $indexed } 个文件，已移除 { $removed }，已跳过 { $skipped }，失败 { $failed }
    }

journal.cli.journal.indexer.scan.failure = { $failed ->
   *[other] { $command }: { $failed } 项更新无法索引；见上方警告
    }

journal.cli.journal.indexer.scan.invalid.segment = 跳过 { $rel } 的边提取：无效的段键 { $segment }

journal.cli.journal.indexer.scan.mtime = 为 { $rel } 读取 mtime 失败：{ $error }

journal.cli.journal.indexer.scan.retained = { $count ->
   *[other] 轻量扫描为 { $day } 这一天保留了 { $count } 条已过时行：扫描未发现该日期的文件；用 { $full_flag } 重新运行以移除它们
    }

journal.cli.journal.indexer.scan.summary = { $indexed ->
   *[other] 已索引 { $indexed } 个文件，已移除 { $removed }，已跳过 { $skipped }
    }

journal.cli.journal.indexer.speaker.duplicate = 说话人边的转写重复了 { $field } { $sentence }，对应 { $composite_id }

journal.cli.journal.indexer.speaker.missing = { $composite_id } 缺少说话人边的转写

journal.cli.journal.indexer.speaker.unresolved = { $composite_id } 的说话人边转写尚未确定

journal.cli.journal.indexer.status.check = 上次搜索检查：{ $time }，已索引 { $indexed }，已移除 { $removed }

journal.cli.journal.indexer.status.check.absent = 上次搜索检查：未保存

journal.cli.journal.indexer.status.check.overdue = 上次搜索检查：已逾期，自那以后运行了但未完成

journal.cli.journal.indexer.status.failure = 失败：{ $reason }

journal.cli.journal.indexer.status.health = 状态：{ $state }（{ $description }）

journal.cli.journal.indexer.status.queued = 已排队：{ $queued }

journal.cli.journal.indexer.status.removals = 仍在等待的移除：{ $removals }

journal.cli.journal.indexer.status.wait.days = 最早排队：已等待 { $days } 天 { $hours } 小时

journal.cli.journal.indexer.status.wait.hours = 最早排队：已等待 { $hours } 小时 { $minutes } 分钟

journal.cli.journal.indexer.status.wait.minutes = 最早排队：已等待 { $minutes } 分钟

journal.cli.journal.indexer.status.wait.seconds = 最早排队：已等待 { $seconds } 秒

journal.cli.journal.indexer.store.admission = 为 { $operation } 准入索引写入程序失败：{ $cause }

journal.cli.journal.indexer.store.busy = { $operation } 的索引写入程序正忙：{ $cause }

journal.cli.journal.indexer.store.encoding = 路径不是有效的 { $encoding }：{ $path }

journal.cli.journal.indexer.store.generation = 搜索索引由较新版本的 { $brand } 写入（索引为第 { $found } 代；此版本最多读到 { $known }），因此此版本保持原样

journal.cli.journal.indexer.store.lookup.cause = { $lookup_command }: { $cause }

journal.cli.journal.indexer.store.missing = 文件未找到：{ $path }

journal.cli.journal.indexer.store.original = 无法检查 { $path } 处的记忆原始文件；已保留缓存索引；来源可读时再重试：{ $detail }

journal.cli.journal.indexer.store.outside = 文件在 journal 目录之外：{ $path }

journal.cli.journal.indexer.stream.json = 为 { $path } 处理数据流记号 { $syntax } 失败：{ $error }

journal.cli.journal.indexer.stream.path = 为 { $rel_segment } 取得数据流记号路径失败：{ $error }

journal.cli.journal.indexer.stream.read = 为 { $path } 读取数据流记号失败：{ $error }

journal.cli.journal.indexer.warning = 警告：{ $warning }

journal.cli.journal.init.already.done = 你的 journal 已设置完成。运行 { $cmd } 查看它。

journal.cli.journal.init.cancelled = 设置已取消。

journal.cli.journal.init.error.request = 设置请求失败：{ $message }

journal.cli.journal.init.error.utf8 = 传给 { $cmd } 的参数必须是有效的 UTF-8。

journal.cli.journal.init.finalized = 设置已完成。

journal.cli.journal.init.help = usage: { $cmd_flow }{ $line_break }       { $cmd_sub }{ $line_break }{ $line_break }不用打开浏览器，直接在终端设置一个新 journal。{ $line_break }{ $line_break }子命令：{ $line_break }  { $sub_status }    显示当前设置进度和标记{ $line_break }  { $sub_mark }      显示或重新生成一个标记提议{ $line_break }  { $sub_lock }      永久锁定标记提议{ $line_break }  { $sub_thinking }  保存思考选择（{ $choices }）{ $line_break }  { $sub_finalize }  完成设置（可选 { $flag_tz }）{ $line_break }{ $line_break }思考选择：{ $line_break }  { $tok_local }         在这台电脑上运行模型{ $line_break }  { $tok_byo }           使用你自己的模型{ $line_break }  { $tok_conf }  使用 confidential processing{ $line_break }  { $tok_later }         稍后选择{ $line_break }{ $line_break }选项：{ $line_break }  { $flag_accept }      锁定当前或新生成的标记提议{ $line_break }  { $flag_prop }  锁定指定的提议 ID{ $line_break }  { $flag_think }     选择思考方式（{ $choices }）{ $line_break }  { $flag_tz }     设置 IANA 时区名称{ $line_break }  { $flag_json }             打印机器可读输出

journal.cli.journal.init.mark.already.locked = 你的 journal 的标记已锁定，无法重新生成。

journal.cli.journal.init.mark.conflict = 那个标记提议已不再是当前的。运行 { $cmd } 查看当前提议 ID。

journal.cli.journal.init.mark.locked = 已锁定标记：{ $mark }

journal.cli.journal.init.mark.locked.mismatch = 你的 journal 的标记已锁定为另一个 ID（{ $current }）。

journal.cli.journal.init.noninteractive.mark = 你的 journal 的标记尚未锁定。传入 { $flag_a } 或 { $flag_b }，或先运行 { $cmd }。

journal.cli.journal.init.noninteractive.thinking = 尚未保存思考选项。传入 { $flag }。

journal.cli.journal.init.partial.mark.locked = 注意：你的 journal 的标记已永久锁定（{ $mark }）。

journal.cli.journal.init.prompt.mark = 锁定这个标记、重新生成一个，还是退出？{ $keys }：

journal.cli.journal.init.prompt.mark.invalid = 输入 { $lock } 以锁定、{ $regen } 以重新生成，或 { $quit } 以退出。

journal.cli.journal.init.prompt.thinking = 选择思考方式（{ $tok_local }、{ $tok_byo }、{ $tok_conf }、{ $tok_later }）：

journal.cli.journal.init.prompt.timezone = 时区（IANA 名称，按回车保留当前设置）：

journal.cli.journal.init.recovery.paused = 你的 journal 正暂停在恢复状态。运行 { $cmd } 查看它。

journal.cli.journal.init.status.done = 设置：已完成

journal.cli.journal.init.status.mark.locked = 标记（已锁定）：{ $mark }

journal.cli.journal.init.status.mark.proposed = 标记（提议）：{ $mark }

journal.cli.journal.init.status.mark.unavailable = 标记：目前不可用

journal.cli.journal.init.status.mark.uncommitted = 标记：尚未设置

journal.cli.journal.init.status.pending = 设置：未完成

journal.cli.journal.init.status.proposal = 提议 ID：{ $id }

journal.cli.journal.init.status.recovery = 设置：正暂停在恢复状态（{ $state }）

journal.cli.journal.init.status.thinking.saved = 思考：{ $choice }

journal.cli.journal.init.status.thinking.unset = 思考：尚未选择

journal.cli.journal.init.thinking.download.failed = 已保存思考选择 { $local }，但模型下载未能启动：{ $detail }

journal.cli.journal.init.thinking.label.byo = 你自己的模型

journal.cli.journal.init.thinking.label.confidential = confidential processing

journal.cli.journal.init.thinking.local.unavailable = 这台电脑不支持本地思考。任选其一：{ $tok_byo }（你自己的模型）、{ $tok_conf }（confidential processing）或 { $tok_later }。

journal.cli.journal.init.thinking.saved = 已保存思考选择：{ $choice }

journal.cli.journal.init.usage.flags.conflict = 只选 { $flag_a } 或 { $flag_b } 之一，不要两个都选。

journal.cli.journal.init.usage.invalid.thinking = 未知的思考选项“{ $choice }”。有效选项：{ $tok_local }、{ $tok_byo }（你自己的模型）、{ $tok_conf }（confidential processing）或 { $tok_later }。

journal.cli.journal.init.usage.missing.proposal = 传入来自 { $cmd } 的提议 ID。

journal.cli.journal.init.usage.missing.thinking = 选择一个思考选项：{ $tok_local }、{ $tok_byo }（你自己的模型）、{ $tok_conf }（confidential processing）或 { $tok_later }。

journal.cli.journal.init.usage.missing.value = 缺少 { $flag } 的值。

journal.cli.journal.init.usage.unknown = 无法识别用于 { $cmd } 的选项或参数：{ $arg }

journal.cli.journal.local.directory = 不是真实目录：{ $path }

journal.cli.journal.local.failure = { $invocation } { $token }: { $message }

journal.cli.journal.local.resolution.config = journal 定位失败：配置解码失败

journal.cli.journal.local.resolution.home = journal 定位失败：主目录不可用

journal.cli.journal.local.unknown = 未知的本机操作

journal.cli.journal.lock.argument = 意外的参数

journal.cli.journal.lock.failed = 无法清除仪表盘 PIN。重试。

journal.cli.journal.lock.help = 用法：{ $syntax }{ $line_break }{ $line_break }清除这个 journal 的仪表盘 PIN。

journal.cli.journal.lock.off = 仪表盘 PIN 已关闭。

journal.cli.journal.notify.error.facet = { $invocation }: 错误：不再支持 { $option }。把分面选择放进 { $action_flag }；例如 { $action_flag } { $example }。

journal.cli.journal.notify.error.integer = { $invocation }: 错误：参数 { $auto_dismiss_flag }：无效的整数值：'{ $value }'

journal.cli.journal.notify.error.message = { $invocation }: 错误：必须提供以下参数：{ $positional }

journal.cli.journal.notify.error.unknown = { $invocation }: 错误：无法识别的参数：{ $token }

journal.cli.journal.notify.error.value = { $invocation }: 错误：参数 { $option }：需要一个参数

journal.cli.journal.notify.failed = 发送通知失败（{ $channel } 是否正在运行？）

journal.cli.journal.notify.help = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }                  { $message_options }{ $line_break }{ $line_break }通过 { $channel } 发送通知{ $line_break }{ $line_break }位置参数：{ $line_break }{ $positional }通知内容{ $line_break }{ $line_break }选项：{ $line_break }{ $indent_2 }{ $help_option }{ $gap_12 }显示此帮助信息并退出{ $line_break }{ $indent_2 }{ $title_option }{ $gap_9 }通知标题{ $line_break }{ $indent_2 }{ $icon_option }{ $gap_11 }{ $icon_set } 图标名称（默认：{ $mailbox }）{ $line_break }{ $indent_2 }{ $event_option }{ $gap_9 }事件名称（默认：{ $default_show }）{ $line_break }{ $indent_2 }{ $action_option }{ $gap_7 }点按时打开的 URL 路径{ $line_break }{ $indent_2 }{ $app_option }{ $gap_13 }来源应用名称{ $line_break }{ $indent_2 }{ $badge_option }{ $gap_9 }角标文字或数字{ $line_break }{ $syntax_continuation_18 }{ $line_break }                        N 毫秒后自动关闭{ $line_break }{ $indent_2 }{ $no_dismiss_option }{ $gap_10 }使通知不可关闭{ $line_break }{ $indent_2 }{ $verbose_option }{ $gap_9 }启用详细输出{ $line_break }{ $indent_2 }{ $debug_option }{ $gap_11 }启用调试日志

journal.cli.journal.notify.sent = 通知已发送

journal.cli.journal.notify.utf8 = 原生 journal 通知失败：拥有者参数不是有效的 UTF-8

journal.cli.journal.process.admission = journal 进程准入失败：{ $detail }

journal.cli.journal.process.body = 原生 journal 进程启动失败：{ $token } 没有原生实现

journal.cli.journal.process.launch = 原生 journal 进程启动失败：{ $error }

journal.cli.journal.recovery.error.creds.field = 存储凭据文件缺少“{ $field }”字段，或该字段无效。

journal.cli.journal.recovery.error.creds.json = 无法将存储凭据文件读取为 { $json } 对象。

journal.cli.journal.recovery.error.creds.read = 无法读取存储凭据文件（{ $reason }）。

journal.cli.journal.recovery.error.key.cancelled = 已取消输入恢复密钥。

journal.cli.journal.recovery.error.key.empty = 恢复密钥不能为空。

journal.cli.journal.recovery.error.key.large = 输入的恢复密钥过长。

journal.cli.journal.recovery.error.key.read = 无法读取恢复密钥（{ $reason }）。

journal.cli.journal.recovery.error.key.tty = 没有可用于隐藏输入恢复密钥的交互式终端。传入 { $flag_a } 或 { $flag_b }。

journal.cli.journal.recovery.error.request = 恢复请求失败：{ $message }

journal.cli.journal.recovery.error.utf8 = 传给 { $cmd } 的参数必须是有效的 UTF-8。

journal.cli.journal.recovery.help = usage: { $cmd }{ $line_break }{ $line_break }在这台电脑上无需已配对设备，直接查看、重试或停止暂停的 journal 恢复。{ $line_break }{ $line_break }子命令：{ $line_break }  { $sub_status }  显示你的 journal 是否正暂停在恢复状态{ $line_break }  { $sub_retry }   重试待处理的恢复{ $line_break }  { $sub_stop }    停止进行中的恢复{ $line_break }{ $line_break }重试选项：{ $line_break }  { $flag_file }     从文件读取恢复密钥{ $line_break }  { $flag_stdin }           从标准输入读取恢复密钥{ $line_break }  { $flag_snap }              核对预期的快照 ID{ $line_break }  { $flag_sub }          核对预期的子树{ $line_break }  { $flag_byo }  从文件读取你自己的存储空间凭据{ $line_break }  { $flag_broker }       确认服务门户 URL 以刷新已保存的备份凭据{ $line_break }  { $flag_json }                         打印机器可读输出

journal.cli.journal.recovery.not.paused = 你的 journal 目前没有暂停在恢复状态。

journal.cli.journal.recovery.retry.accepted = 恢复已完成。

journal.cli.journal.recovery.retry.prompt = 恢复密钥：

journal.cli.journal.recovery.status.active.no = 进行中：否

journal.cli.journal.recovery.status.active.unknown = 进行中：未知

journal.cli.journal.recovery.status.active.yes = 进行中：是

journal.cli.journal.recovery.status.snapshot = 快照：{ $snapshot }

journal.cli.journal.recovery.status.source.byo = 来源：你自己的存储空间（{ $backend }，{ $repository }）

journal.cli.journal.recovery.status.source.hosted = 来源：加密备份（由 { $company } 运营）

journal.cli.journal.recovery.status.state = 恢复：{ $state }

journal.cli.journal.recovery.status.subtree = 子树：{ $subtree }

journal.cli.journal.recovery.stop.done = 恢复已停止。

journal.cli.journal.recovery.usage.key.argv = 用 { $flag_a }、{ $flag_b } 或不回显的提示传入恢复密钥，不要放在命令行参数中。

journal.cli.journal.recovery.usage.key.conflict = 只选 { $flag_a } 或 { $flag_b } 之一，不要两个都选。

journal.cli.journal.recovery.usage.missing.value = 缺少 { $flag } 的值。

journal.cli.journal.recovery.usage.unknown = 无法识别用于 { $cmd } 的选项或参数：{ $arg }

journal.cli.journal.resolution.config = 原生 journal 定位失败：配置解码失败

journal.cli.journal.resolution.home = 原生 journal 定位失败：主目录不可用

journal.cli.journal.root.inspect = 原生 journal 项目根目录定位失败：无法查看当前可执行文件：{ $error }

journal.cli.journal.root.package = 原生 journal 项目根目录定位失败：无法从 { $path } 找到 Git 检出的源码或已安装的 { $product } 软件包

journal.cli.sol.call.activities.day.invalid = 错误：无效的日期 '{ $value }'

journal.cli.sol.call.activities.day.missing = 错误：必须提供日期（作为参数传入，或设置 { $literal_1 }）。

journal.cli.sol.call.activities.empty = 未找到活动。

journal.cli.sol.call.activities.exists = 错误：活动已存在：{ $detail }

journal.cli.sol.call.activities.facet.missing = 错误：必须提供分面（作为参数传入，或设置 { $literal_1 }）。

journal.cli.sol.call.activities.facet.unknown = 错误：分面 '{ $facet }' 的活动未知：{ $activity_type }

journal.cli.sol.call.activities.kind.option = 错误：必须提供 { $literal_1 }。

journal.cli.sol.call.activities.kind.required = 错误：必须提供活动。

journal.cli.sol.call.activities.participation.array = 错误：{ $literal_1 } 必须为数组

journal.cli.sol.call.activities.participation.confidence = 错误：{ $literal_1 }[{ $index }] '{ $literal_2 }' 必须为数字

journal.cli.sol.call.activities.participation.context = 错误：{ $literal_1 }[{ $index }] '{ $literal_2 }' 必须为字符串

journal.cli.sol.call.activities.participation.name = 错误：{ $literal_1 }[{ $index }] 需要非空字符串 '{ $literal_2 }'

journal.cli.sol.call.activities.participation.object = 错误：{ $literal_1 }[{ $index }] 必须为对象

journal.cli.sol.call.activities.participation.role = 错误：{ $literal_1 }[{ $index }] 的角色 '{ $role }' 无效（必须是 ['{ $literal_2 }', '{ $literal_3 }', '{ $literal_4 }', '{ $literal_5 }'] 之一）

journal.cli.sol.call.activities.participation.source = 错误：{ $literal_1 }[{ $index }] 的来源 '{ $source }' 无效（必须是 ['{ $literal_2 }', '{ $literal_3 }', '{ $literal_4 }', '{ $literal_5 }', '{ $literal_6 }'] 之一）

journal.cli.sol.call.activities.patch.disallowed = 错误：不允许的更新字段：{ $fields }

journal.cli.sol.call.activities.patch.empty = 错误：更新载荷必须至少包含一个可修改字段。

journal.cli.sol.call.activities.range.options = 错误：{ $literal_1 } 与 { $literal_2 }/{ $literal_3 } 不兼容。

journal.cli.sol.call.activities.range.reversed = 错误：{ $literal_1 }（{ $end_day }）不得早于 { $literal_2 }（{ $start_day }）

journal.cli.sol.call.activities.segment.invalid = 错误：{ $literal_1 } '{ $segment }' 无效（应为 { $literal_2 }）

journal.cli.sol.call.activities.source.create = 错误：{ $literal_1 } 必须为 '{ $literal_2 }'。

journal.cli.sol.call.activities.source.list = 错误：{ $literal_1 } 必须为 '{ $literal_2 }' 或 '{ $literal_3 }'。

journal.cli.sol.call.activities.span.absent = 未找到活动：{ $span_id }

journal.cli.sol.call.activities.span.missing = 错误：缺少参数 '{ $literal_1 }'。

journal.cli.sol.call.activities.stdin.json = 错误：标准输入中的 { $literal_1 } 无效：{ $error }

journal.cli.sol.call.activities.stdin.object = 错误：标准输入应为 { $literal_1 } 对象。

journal.cli.sol.call.activities.title.option = 错误：必须提供 { $literal_1 }。

journal.cli.sol.call.activities.title.required = 错误：必须提供标题。

journal.cli.sol.call.body.coverage = 覆盖：{ $start } 至 { $end }

journal.cli.sol.call.body.day = 日期：{ $day }

journal.cli.sol.call.body.days = 天数：{ $days }

journal.cli.sol.call.body.entries = 条目：{ $count }

journal.cli.sol.call.body.imports = 导入：{ $imported }

journal.cli.sol.call.body.range = 时间范围：{ $start } 至 { $end }

journal.cli.sol.call.body.sources = 来源：{ $sources }

journal.cli.sol.call.body.unreadable = 无法读取身体应用的响应。

journal.cli.sol.call.facets.accepted = 已将候选分面 '{ $name_key }' 接受为 '{ $facet }'。

journal.cli.sol.call.facets.action = '{ $name_key }' 的 { $action } 结果：{ $result }

journal.cli.sol.call.facets.already.accepted = 候选分面 '{ $name_key }' 已接受。

journal.cli.sol.call.facets.already.dismissed = 候选分面 '{ $name_key }' 已关闭。

journal.cli.sol.call.facets.candidate = { $name }  [{ $status }]  count={ $count }  last={ $day }

journal.cli.sol.call.facets.dismissed = 已关闭候选分面 '{ $name_key }'。

journal.cli.sol.call.facets.empty = 未找到候选分面。

journal.cli.sol.call.thinking.attestation.expires = { $field_key }: { $value }

journal.cli.sol.call.thinking.attestation.observed = { $field_key }: { $value }

journal.cli.sol.call.thinking.attestation.reason = { $field_key }: { $value }

journal.cli.sol.call.thinking.attestation.state = { $field_key }: { $value }

journal.cli.sol.call.thinking.continuing = 操作在服务端继续；{ $literal_1 } 显示其进度。

journal.cli.sol.call.thinking.enabled = { $field_key }: { $value }

journal.cli.sol.call.thinking.ended = 操作已结束，未启用 confidential processing；检查 { $literal_1 }。

journal.cli.sol.call.thinking.lane = 当前途径：{ $lane }

journal.cli.sol.call.thinking.next = 下一步：{ $literal_1 }

journal.cli.sol.call.thinking.not.ready = 尚未就绪

journal.cli.sol.call.thinking.operation = 操作：{ $operation_phase }

journal.cli.sol.call.thinking.portal = 在浏览器中继续 { $arrow } { $url }

journal.cli.sol.call.thinking.provenance = { $field_key }: { $value }

journal.cli.sol.call.thinking.ready = 就绪

journal.cli.sol.call.thinking.subscribe = { $field_key }: { $url }

journal.cli.sol.call.transcripts.actionable = { $marker } 可执行：{ $literal_1 }

journal.cli.sol.call.transcripts.day.totals = { $day }  转写：{ $n_transcripts } 屏幕感知：{ $n_percepts }

journal.cli.sol.call.transcripts.full.raw = 错误：无法同时使用 { $literal_1 } 和 { $literal_2 }。

journal.cli.sol.call.transcripts.heading.percepts = 屏幕感知：

journal.cli.sol.call.transcripts.heading.transcripts = 转写：

journal.cli.sol.call.transcripts.length.integer = 错误：选项 { $literal_1 } 需要整数。

journal.cli.sol.call.transcripts.max.integer = 错误：选项 { $literal_1 } 需要整数。

journal.cli.sol.call.transcripts.month.empty = { $month } 没有数据。

journal.cli.sol.call.transcripts.none = （无）

journal.cli.sol.call.transcripts.pending = { $count ->
   *[other] { $indent }{ $start } - { $end }（{ $display_count } 段待处理，开始时间为 { $starts }）
    }

journal.cli.sol.call.transcripts.range.flags = 错误：无法混用 { $literal_1 }、{ $literal_2 } 和 { $literal_3 }/{ $literal_4 }。

journal.cli.sol.call.transcripts.segments.empty = 没有段。

journal.cli.sol.call.transcripts.source.flags = 错误：无法将 { $literal_1 }/{ $literal_2 } 与单独的来源旗标混用。

journal.cli.sol.call.transcripts.speakers.heading = { $day }/{ $stream }/{ $segment } 的说话人：

journal.cli.sol.call.transcripts.start.invalid = 错误：开始时间必须为 { $literal_1 }。

journal.cli.sol.call.transcripts.tag.owner = { $marker } 不可执行：{ $literal_1 }

journal.cli.sol.call.transcripts.total.days = { $count ->
   *[other] 合计：{ $display_count } 天有数据
    }

journal.cli.sol.call.transcripts.truncated = [已截断：共 { $total } 字节，{ $literal_1 } { $maximum }]

journal.cli.sol.call.transcripts.unknown.voice = 未知声音

journal.cli.sol.call.typer.error = 错误

journal.cli.sol.call.typer.missing.argument = 缺少参数 '{ $name }'。

journal.cli.sol.call.typer.missing.option = 缺少选项 '{ $option }'。

journal.cli.sol.call.typer.try = 试试 '{ $command } { $literal_1 }' 查看帮助。

journal.cli.sol.dispatch.unsupported.command = 不支持的命令。

journal.cli.sol.entities.accept.merge.candidate.accept.result.for = { $source_slug } -> { $target_slug } 的接受结果：{ $status }

journal.cli.sol.entities.accept.merge.candidate.accepted.merge.candidate = 已接受合并候选：{ $source_slug } -> { $target_slug }

journal.cli.sol.entities.accept.merge.candidate.merge.candidate.already.accepted = 合并候选已接受：{ $source_slug } -> { $target_slug }

journal.cli.sol.entities.accept.merge.candidate.merge.is.permanent = 合并 { $merge_id } 是永久的。

journal.cli.sol.entities.aka.added.alias.to = 已将别名 '{ $aka_value }' 添加到 '{ $resolved_name }'。

journal.cli.sol.entities.aka.alias.already.exists.for = 别名 '{ $aka_value }' 已用于 '{ $resolved_name }'。

journal.cli.sol.entities.aka.alias.is.the.first.word = 别名 '{ $aka_value }' 是 '{ $resolved_name }' 的第一个词（已跳过）。

journal.cli.sol.entities.ambiguities.error.status.must.be.open = 错误：{ $option_status } 必须为 open 或 resolved。

journal.cli.sol.entities.ambiguities.from = { $spacing_2 }来自：{ $sources }

journal.cli.sol.entities.ambiguities.no.entity.ambiguities.found = 未找到尚未确定的实体匹配。

journal.cli.sol.entities.ambiguities.scope.tier = { $ambiguity_id }{ $spacing_2 }{ $name }{ $spacing_2 }[{ $status }]{ $spacing_2 }scope={ $scope }{ $spacing_2 }tier={ $tier }

journal.cli.sol.entities.ambiguities.score = { $spacing_2 }- { $candidate } score={ $score }

journal.cli.sol.entities.attach.entity.already.attached = 实体 '{ $entity }' 已经关联。

journal.cli.sol.entities.attach.entity.attached = 实体 '{ $entity }' 已关联。

journal.cli.sol.entities.busy = 该实体目前正忙，无法更新。稍后再重试。

journal.cli.sol.entities.delete.approval = 删除会将该实体及其分面关联移到回收站；{ $option_erase } 会将其彻底抹掉。拥有者批准后，再带 { $option_yes } 运行一次。

journal.cli.sol.entities.delete.entity.erased = 已抹掉 '{ $entity_id }'。

journal.cli.sol.entities.delete.entity.error.wasn.t.deleted = 错误：'{ $entity_id }' 未删除：{ $reason }。

journal.cli.sol.entities.delete.failed.without.reason.error.wasn.t.deleted.it = 错误：'{ $entity_id }' 未删除。

journal.cli.sol.entities.detect.entity.detected.for = 已为 { $day } 检测到实体 '{ $entity_name }'。

journal.cli.sol.entities.dismiss.merge.candidate.dismiss.result.for = { $source_slug } -> { $target_slug } 的关闭结果：{ $status }

journal.cli.sol.entities.dismiss.merge.candidate.dismissed.merge.candidate = 已关闭合并候选：{ $source_slug } -> { $target_slug }

journal.cli.sol.entities.dismiss.merge.candidate.merge.candidate.already.dismissed = 合并候选已关闭：{ $source_slug } -> { $target_slug }

journal.cli.sol.entities.edge.resolution.error.error.entity.not.found = 错误：未找到实体 '{ $query }'。

journal.cli.sol.entities.edge.resolution.error.error.entity.not.found.did = 错误：未找到实体 '{ $query }'。你是指：{ $labels }

journal.cli.sol.entities.edge.resolution.without.query.empty.error.entity.entity.not.found = 错误：未找到实体 'entity'。

journal.cli.sol.entities.edge.resolution.without.query.suggestions.error.entity.entity.not.found = 错误：未找到实体 'entity'。你是指：{ $labels }

journal.cli.sol.entities.edges.unavailable = 连接目前不可用。

journal.cli.sol.entities.entity.error.error.entity.is.hidden = 错误：实体 '{ $name }' 已隐藏。

journal.cli.sol.entities.entity.error.error.entity.not.found = 错误：未找到实体 '{ $name }'。

journal.cli.sol.entities.entity.error.error.invalid.entity.type = 错误：实体类型 '{ $entity_type }' 无效。

journal.cli.sol.entities.entity.versions.merge = { $spacing_2 }merge={ $merge_id } ({ $description })

journal.cli.sol.entities.entity.versions.no.identity.history.for = { $entity } 没有身份历史。

journal.cli.sol.entities.entity.versions.unknown.no.identity.history.for.entity = 该实体没有身份历史。

journal.cli.sol.entities.error.without.name.hidden.error.entity.entity.is.hidden = 错误：实体 'entity' 已隐藏。

journal.cli.sol.entities.evidence.default.day.unknown.day = 日期未知

journal.cli.sol.entities.evidence.kind.missing.unknown = 未知

journal.cli.sol.entities.history.all.evidence.rows.for = { $quantity ->
   *[other] { $total } 条证据，对应 { $entity_id } <-> { $peer }：
    }

journal.cli.sol.entities.history.no.recorded.connection.history.between = { $entity_id } 与 { $peer } 之间没有已记录的连接历史。

journal.cli.sol.entities.history.no.visible.rows = { $quantity ->
   *[other] { $total } 条证据，对应 { $entity_id } <-> { $peer }（显示 0）：
    }

journal.cli.sol.entities.history.range.evidence.rows.for.showing = { $quantity ->
   *[other] { $total } 条证据，对应 { $entity_id } <-> { $peer }（显示 { $first }-{ $last }）：
    }

journal.cli.sol.entities.list.attached.attached.entities = { $quantity ->
   *[other] { $count } 个已关联的实体：
    }

journal.cli.sol.entities.list.detected.detected.for.entities = { $quantity ->
   *[other] { $day } 检测到 { $count } 个实体：
    }

journal.cli.sol.entities.list.hidden.hidden = { $spacing_2 }- { $name } 已隐藏（{ $entity_type }）：{ $description }

journal.cli.sol.entities.list.no.entities.found = 未找到实体。

journal.cli.sol.entities.list.visible.row = { $spacing_2 }- { $name }（{ $entity_type }）：{ $description }

journal.cli.sol.entities.merge.approval = 合并无法撤销。先不带 { $option_commit } 预览，拥有者批准后，再带 { $option_commit } { $option_yes } 运行一次。

journal.cli.sol.entities.merge.candidates.facet.detections.needs.last = { $source } -> { $target }{ $spacing_2 }[{ $status }]{ $spacing_2 }facet={ $facet }{ $spacing_2 }detections={ $detections }{ $spacing_2 }needs={ $needs }{ $spacing_2 }last={ $last }

journal.cli.sol.entities.merge.candidates.no.merge.candidates.found = 未找到合并候选。

journal.cli.sol.entities.merge.failure.default.error.operation.failed = 错误：操作失败

journal.cli.sol.entities.merge.preview.aliases.added = { $spacing_2 }已添加别名：{ $aliases }

journal.cli.sol.entities.merge.preview.emails.added = { $spacing_2 }已添加邮箱：{ $emails }

journal.cli.sol.entities.merge.preview.facet.links.moved.merged = { $spacing_2 }分面关联：{ $moved } 已移动，{ $merged } 已合并

journal.cli.sol.entities.merge.preview.merge.preview = 合并预览：

journal.cli.sol.entities.merge.preview.observations.moved = { $spacing_2 }已移动观察：{ $observations }

journal.cli.sol.entities.merge.preview.segment.update.errors = { $spacing_2 }段更新错误：{ $errors }

journal.cli.sol.entities.merge.preview.speaker.labels.updated.labels.corrections = { $quantity ->
   *[other] { $corrections_quantity ->
       *[other] { $spacing_2 }说话人标签已更新：{ $labels } 个标签，{ $corrections } 个更正
    }
    }

journal.cli.sol.entities.merge.preview.this.preview.covers.alias.and = { $spacing_2 }此预览涵盖别名和邮箱的添加；合并还可能更改分面关联、笔记、说话人标签和声音样本。

journal.cli.sol.entities.merge.preview.voice.samples.moved.added.total = { $spacing_2 }已移动声音样本：新增 { $added }，合计 { $total }

journal.cli.sol.entities.move.entity.error.facet.from.does.not = 错误：分面 '{ $from_facet }'（{ $option_from }）不存在。

journal.cli.sol.entities.move.entity.error.facet.to.does.not = 错误：分面 '{ $to_facet }'（{ $option_to }）不存在。

journal.cli.sol.entities.move.entity.moved.entity.from.to = 已将实体 '{ $entity_name }' 从 '{ $from_facet }' 移动到 '{ $to_facet }'。

journal.cli.sol.entities.neighbor.count = count={ $count }

journal.cli.sol.entities.neighbor.kinds = kinds={ $kinds }

journal.cli.sol.entities.neighbor.score = score={ $score }

journal.cli.sol.entities.network.all.recorded.connections.for = { $quantity ->
   *[other] { $total } 条已记录连接，对应 { $entity_id }：
    }

journal.cli.sol.entities.network.directed.both.directed.out.in = directed=out:{ $out_count }, in:{ $in_count }

journal.cli.sol.entities.network.directed.in.directed.in = directed=in:{ $in_count }

journal.cli.sol.entities.network.directed.out.directed.out = directed=out:{ $out_count }

journal.cli.sol.entities.network.limited.recorded.connections.for.showing = { $quantity ->
   *[other] { $total } 条已记录连接，对应 { $entity_id }（显示 { $shown }）：
    }

journal.cli.sol.entities.network.no.recorded.connections.for = { $entity_id } 没有已记录的连接。

journal.cli.sol.entities.network.seen.range.seen = seen={ $first }..{ $last }

journal.cli.sol.entities.network.seen.seen = seen={ $day }

journal.cli.sol.entities.observation.error.couldn.t.read.the.moments = 无法读取为 '{ $name }' 保存的时刻：文件第 { $line_str } 行无效。没有任何更改。

journal.cli.sol.entities.observations.newest.moments.for.in.newest.first = { $quantity ->
   *[other] '{ $name }' 在 '{ $facet }' 中的时刻共 { $total } 条，最新的在前：
    }

journal.cli.sol.entities.observations.nothing.with.yet = 还没有和 { $resolved_name } 相关的内容。

journal.cli.sol.entities.observations.oldest.moments.for.in.oldest.first = { $quantity ->
   *[other] '{ $name }' 在 '{ $facet }' 中的时刻共 { $total } 条，最早的在前：
    }

journal.cli.sol.entities.observations.partial.most.recent.showing.the.most.recent.of = 显示 '{ $name }' 的 { $total } 条时刻中最近的 { $shown } 条。加上 { $option_all } 可查看每一条。

journal.cli.sol.entities.observations.partial.oldest.showing.the.oldest.of.moments = 显示 '{ $name }' 的 { $total } 条时刻中最早的 { $shown } 条。加上 { $option_all } 可查看每一条。

journal.cli.sol.entities.observe.added.added.moments.for.in = { $quantity ->
   *[other] 已添加。'{ $name }' 在 '{ $facet }' 中的时刻共 { $count } 条。
    }

journal.cli.sol.entities.observe.your.journal.already.holds.that = 你的 journal 已有 '{ $resolved_name }' 的这一时刻。没有添加任何内容。

journal.cli.sol.entities.overview.all.network.overview.edges.across.entities = { $quantity ->
   *[other] { $entities_quantity ->
       *[other] 网络概览：{ $edges } 条边，跨 { $entities } 个实体：
    }
    }

journal.cli.sol.entities.overview.kinds = 种类：{ $kinds }

journal.cli.sol.entities.overview.limited.network.overview.edges.across.entities = { $quantity ->
   *[other] { $entities_quantity ->
       *[other] 网络概览：{ $edges } 条边，跨 { $entities } 个实体（显示 { $shown }）：
    }
    }

journal.cli.sol.entities.overview.no.recorded.connections.in.the = 边索引中没有已记录的连接。

journal.cli.sol.entities.overview.type = type={ $entity_type }

journal.cli.sol.entities.record.merge.candidate.merge.candidate.recorded = 已记录合并候选：{ $source } -> { $target }

journal.cli.sol.entities.record.merge.candidate.merge.candidate.updated.status = 已更新合并候选：{ $source } -> { $target }（状态：{ $status }）

journal.cli.sol.entities.resolve.ambiguity.group.error.missing.required.option.member = 错误：缺少必须提供的选项 { $option_member_id }

journal.cli.sol.entities.resolve.ambiguity.group.error.missing.required.option.revision = 错误：缺少必须提供的选项 { $option_revision }

journal.cli.sol.entities.resolve.ambiguity.group.refusing.to.resolve.this.ambiguity = 拒绝在没有 { $option_yes } 的情况下处理这项尚未确定的匹配组。

journal.cli.sol.entities.resolve.ambiguity.group.resolved.ambiguities.to = { $quantity ->
   *[other] 已将 { $count } 项待确认的匹配归到 { $entity_id }。
    }

journal.cli.sol.entities.resolve.ambiguity.refusing.to.resolve.this.ambiguity = 拒绝在没有 { $option_yes } 的情况下处理这项尚未确定的匹配。

journal.cli.sol.entities.resolve.ambiguity.resolved.to.at = 已于 { $resolved_at } 确认 { $ambiguity_id } 匹配到 { $entity_id }。

journal.cli.sol.entities.resolve.day.error.day.is.required.pass = 错误：必须提供日期（作为参数传入，或设置 { $literal_sol_day }）。

journal.cli.sol.entities.resolve.error.error.entity.is.hidden = 错误：实体 '{ $blocked_name }' 已隐藏。

journal.cli.sol.entities.resolve.error.error.entity.not.found.did = 错误：未找到实体 '{ $entity }'。你是指：{ $names }

journal.cli.sol.entities.resolve.error.error.entity.not.found.in = 错误：在分面 '{ $facet }' 中未找到实体 '{ $entity }'。

journal.cli.sol.entities.resolve.facet.error.facet.is.required.pass = 错误：必须提供分面（作为参数传入，或设置 { $literal_sol_facet }）。

journal.cli.sol.entities.restore.review.error.missing.required.option.ambiguity = 错误：缺少必须提供的选项 { $option_ambiguity_id }

journal.cli.sol.entities.restore.review.error.missing.required.option.facet = 错误：缺少必须提供的选项 { $option_facet }

journal.cli.sol.entities.restore.review.error.missing.required.option.source = 错误：缺少必须提供的选项 { $option_source_slug }

journal.cli.sol.entities.restore.review.error.missing.required.option.target = 错误：缺少必须提供的选项 { $option_target_slug }

journal.cli.sol.entities.restore.review.error.target.must.be.ambiguity = 错误：{ $literal_target } 必须为 ambiguity 或 merge_candidate

journal.cli.sol.entities.restore.review.refusing.to.restore.review.item = 拒绝在没有 { $option_yes } 的情况下恢复检查项。

journal.cli.sol.entities.restore.review.restored.review.item = 已恢复检查项 { $target }。

journal.cli.sol.entities.restore.version.refusing.to.restore.this.identity = 拒绝在没有 { $option_yes } 的情况下恢复此身份版本。

journal.cli.sol.entities.restore.version.restored.from.new.history.version = 已从 { $version_id } 恢复 { $entity_id }；新的历史版本为 { $version }。

journal.cli.sol.entities.review.review.items.ambiguity.card.s = { $quantity ->
   *[other] { $ambiguities_quantity ->
       *[other] { $candidates_quantity ->
           *[other] 检查项：{ $cards } 张待确认匹配卡片，{ $ambiguities } 项已搁置的待确认匹配，{ $candidates } 个搁置合并候选。
        }
    }
    }

journal.cli.sol.entities.search.activity.unreadable = 检测到的实体活动无法读取。运行 `{ $command }`，修复所报告的记录，然后重试。

journal.cli.sol.entities.search.entities = { $quantity ->
   *[other] { $count } 个实体：
    }

journal.cli.sol.entities.search.facets = { $spacing_4 }分面：{ $facets }

journal.cli.sol.entities.search.index.busy = 实体搜索在建立索引期间不可用。完成后重试。

journal.cli.sol.entities.search.index.stale = 实体搜索索引已过时。运行 `{ $command }` 后重试。

journal.cli.sol.entities.search.index.unavailable = 实体搜索索引不可用。运行 `{ $command }` 后重试。

journal.cli.sol.entities.sweep.review.completed.entity.review.sweep = 已完成实体批量检查。

journal.cli.sol.entities.sweep.review.refusing.to.run.review.sweep = 拒绝在没有 { $option_yes } 的情况下运行批量检查。

journal.cli.sol.entities.update.entity.updated = 实体 '{ $resolved_name }' 已更新。

journal.cli.sol.entities.update.entity.updated.for = 实体 '{ $entity }' 已为 { $day } 更新。

journal.cli.sol.health.activities.count = { $space_2 }{ $activities_count }: { $value }

journal.cli.sol.health.activities.user.edited = { $space_2 }{ $activities_user_edited }: { $value }

journal.cli.sol.health.activities.with.participation = { $space_2 }{ $activities_with_participation }: { $value }

journal.cli.sol.health.activities.with.story = { $space_2 }{ $activities_with_story }: { $value }

journal.cli.sol.health.argument.unexpected = 错误：不应出现的参数 { $token }。

journal.cli.sol.health.backlog.days = { $days_quantity ->
   *[other] { $space_3 }跨 { $days } 天
    }

journal.cli.sol.health.backlog.days.incomplete = { $days_quantity ->
   *[other] { $space_3 }跨 { $days } 天（状态不完整）
    }

journal.cli.sol.health.backlog.media.days = { $media_quantity ->
   *[other] { $days_quantity ->
       *[other] { $space_2 }{ $media } 段等待媒体处理，跨 { $days } 天
    }
    }

journal.cli.sol.health.backlog.media.days.incomplete = { $media_quantity ->
   *[other] { $days_quantity ->
       *[other] { $space_2 }至少 { $media } 段等待媒体处理，跨 { $days } 天（状态不完整）
    }
    }

journal.cli.sol.health.backlog.thinking.days = { $thinking_quantity ->
   *[other] { $days_quantity ->
       *[other] { $space_2 }{ $thinking } 段等待思考，跨 { $days } 天
    }
    }

journal.cli.sol.health.backlog.thinking.days.incomplete = { $thinking_quantity ->
   *[other] { $days_quantity ->
       *[other] { $space_2 }至少 { $thinking } 段等待思考，跨 { $days } 天（状态不完整）
    }
    }

journal.cli.sol.health.backlog.thinking.media.days = { $thinking_quantity ->
   *[other] { $media_quantity ->
       *[other] { $days_quantity ->
           *[other] { $space_2 }{ $thinking } 段等待思考，{ $media } 段等待媒体处理，跨 { $days } 天
        }
    }
    }

journal.cli.sol.health.backlog.thinking.media.days.incomplete = { $thinking_quantity ->
   *[other] { $media_quantity ->
       *[other] { $days_quantity ->
           *[other] { $space_2 }至少 { $thinking } 段等待思考，至少 { $media } 段等待媒体处理，跨 { $days } 天（状态不完整）
        }
    }
    }

journal.cli.sol.health.backlog.unavailable = { $space_2 }段分析状态不可用

journal.cli.sol.health.consumer = 使用方信号

journal.cli.sol.health.coverage.ratio = { $space_2 }{ $coverage_ratio }: { $value }

journal.cli.sol.health.facets.silent.past.day = { $space_2 }{ $facets_silent_24h }: { $value }

journal.cli.sol.health.facets.with.recent.capture = { $space_2 }{ $facets_with_recent_capture }: { $value }

journal.cli.sol.health.hours.total = { $space_2 }{ $hours_total }: { $value }

journal.cli.sol.health.hours.with.capture = { $space_2 }{ $hours_with_capture }: { $value }

journal.cli.sol.health.index = { $space_2 }search_index: { $state }（已过时 { $stale }，缺少 { $missing }，无主 { $orphaned }，失败 { $failed }）

journal.cli.sol.health.index.activity.at = { $space_2 }{ $index_activity_at }: { $value }

journal.cli.sol.health.intake = 接收

journal.cli.sol.health.last.segment.at = { $space_2 }{ $last_segment_at }: { $value }

journal.cli.sol.health.none = { $space_2 }无

journal.cli.sol.health.notes = 备注

journal.cli.sol.health.profile.entities.total = { $space_2 }{ $profile_entities_total }: { $value }

journal.cli.sol.health.range = 范围：{ $start } -> { $end }

journal.cli.sol.health.silent = 近期无接收内容的分面详细信息

journal.cli.sol.health.synthesis = 综合

journal.cli.sol.health.talent.degraded.outputs.past.day = { $space_2 }{ $talent_degraded_outputs_24h }: { $value }

journal.cli.sol.health.talent.run.failures.past.day = { $space_2 }{ $talent_run_failures_24h }: { $value }

journal.cli.sol.help.apps = 应用（{ $invocation }）：

journal.cli.sol.help.authority = 依据：{ $path }

journal.cli.sol.help.command.activities.create = 根据 { $argv } 旗标或从 { $stdin } 读取的 { $json } 创建一条新的合成活动记录。

journal.cli.sol.help.command.activities.get = 按 ID 获取一条活动记录。

journal.cli.sol.help.command.activities.list = 列出单日或指定日期范围内的活动记录（含起止日期）。

journal.cli.sol.help.command.activities.mute = 隐藏一条活动记录，但不删除它。

journal.cli.sol.help.command.activities.unmute = 恢复一条先前已隐藏的活动记录。

journal.cli.sol.help.command.activities.update = 通过 { $argv } 旗标或从 { $stdin } 读取的 { $json } 补丁更新一条活动记录。

journal.cli.sol.help.command.awareness.imports = 读取或更新导入进度记录。

journal.cli.sol.help.command.awareness.log = 向每日 awareness 日志追加一条。

journal.cli.sol.help.command.awareness.log.read = 读取每日 awareness 日志里的条目。

journal.cli.sol.help.command.awareness.status = 显示当前 awareness 状态。

journal.cli.sol.help.command.body.day = 显示一天的已导入身体数据。

journal.cli.sol.help.command.body.status = 显示已导入身体数据的状态。

journal.cli.sol.help.command.body.window = 显示指定时段内导入的身体相关信息。

journal.cli.sol.help.command.entities.accept.merge.candidate = 预览或接受一个已保存的实体合并候选。

journal.cli.sol.help.command.entities.aka = 给一个已关联实体添加别名。

journal.cli.sol.help.command.entities.ambiguities = 列出可供检查的实体解析里尚未确定的匹配。

journal.cli.sol.help.command.entities.attach = 把一个实体永久关联到一个分面。

journal.cli.sol.help.command.entities.delete = 把一个实体及其分面关联移到回收站；{ $erase_flag } 会立刻抹掉它。带上 { $erase_flag } 时，{ $from_backups_flag } 也会从你的备份里移除它，{ $not_from_backups_flag } 则把它留在那里。两者都不加时，由回收站设置决定。

journal.cli.sol.help.command.entities.detect = 在一个分面里为一天保存一个检测出的实体。

journal.cli.sol.help.command.entities.dismiss.merge.candidate = 关闭一个已保存的实体合并候选。

journal.cli.sol.help.command.entities.entity.history = 显示持久的身份版本（不是关系历史）。

journal.cli.sol.help.command.entities.history = 显示一对实体的已保存连接证据。

journal.cli.sol.help.command.entities.list = 列出一个分面的实体。

journal.cli.sol.help.command.entities.merge = 计划或提交一次 journal 实体合并。

journal.cli.sol.help.command.entities.merge.candidates = 列出已保存的实体合并候选。

journal.cli.sol.help.command.entities.move = 把一个实体从一个分面移到另一个分面。

journal.cli.sol.help.command.entities.network = 显示一个实体的一跳已保存连接。

journal.cli.sol.help.command.entities.observations = 列出一个已关联实体的观测值。

journal.cli.sol.help.command.entities.observe = 给一个已关联实体添加一条观测值。

journal.cli.sol.help.command.entities.overview = 显示已保存连接的全局概览。

journal.cli.sol.help.command.entities.record.merge.candidate = 保存一个提议的实体合并（来源变体 -> 规范目标）。

journal.cli.sol.help.command.entities.resolve.ambiguity = 确认待定的实体匹配，或更改已保存的匹配选择。

journal.cli.sol.help.command.entities.resolve.ambiguity.group = 解决一个实体候选的尚未确定匹配卡片组。

journal.cli.sol.help.command.entities.restore.review = 恢复一项搁置的检查项，或撤销一次自动选择。

journal.cli.sol.help.command.entities.restore.version = 恢复一个普通的身份版本。

journal.cli.sol.help.command.entities.review = 列出分组后的实体检查卡片和搁置项。

journal.cli.sol.help.command.entities.search = 按文本、类型、分面或活动搜索实体。

journal.cli.sol.help.command.entities.sweep.review = 按实体检查策略执行全量检查。

journal.cli.sol.help.command.entities.update = 更新一个实体的描述。

journal.cli.sol.help.command.facets.accept = 接受一个分面检查候选。

journal.cli.sol.help.command.facets.dismiss = 关闭一个分面检查候选。

journal.cli.sol.help.command.facets.list.candidates = 列出已保存的分面检查候选。

journal.cli.sol.help.command.health.for.range = 生成指定日期范围（含起止日期）的 journal 数据信任报告。

journal.cli.sol.help.command.health.full = 呈现一天的完整 journal 数据信任报告。

journal.cli.sol.help.command.health.pipeline = { $pipeline_module } 的轻量包装程序。journal 数据信任检查用 `{ $summary_verb }` / `{ $full_verb }` / `{ $for_range_verb }`。

journal.cli.sol.help.command.health.summary = 概述一天的 journal 数据信任信号。

journal.cli.sol.help.command.import.top.level = 通过 journal 导入媒体

journal.cli.sol.help.command.journal.agents = 列出一天可用的智能体输出。

journal.cli.sol.help.command.journal.facet.create = 创建新分面。{ $line_break }{ $line_break }{ $consent_flag } 在该分面的审计日志里记下拥有者已批准。智能体在{ $line_break }拥有者批准了智能体提议的更改后才传入此旗标；{ $line_break }如果更改是拥有者要求的，则不传入。它不改变所创建的内容。

journal.cli.sol.help.command.journal.facet.delete = 把一个分面及其中全部内容移到回收站，抹掉前可以恢复。{ $line_break }{ $line_break }必须提供 { $yes_flag }；没有它，命令会拒绝。每一次删除都记入{ $line_break }journal 的操作日志，并记为拥有者已批准，命令接受 { $consent_flag }，但此旗标不会改变{ $line_break }删除操作。

journal.cli.sol.help.command.journal.facet.mute = 静音一个分面（在默认列表里隐藏）。

journal.cli.sol.help.command.journal.facet.rename = 重命名一个分面。{ $line_break }{ $line_break }{ $consent_flag } 在该分面的审计日志里记下拥有者已批准。智能体在{ $line_break }拥有者批准了智能体提议的更改后才传入此旗标；{ $line_break }如果更改是拥有者要求的，则不传入。它不改变这次重命名。

journal.cli.sol.help.command.journal.facet.show = 显示分面摘要。

journal.cli.sol.help.command.journal.facet.unmute = 取消一个分面的静音（在默认列表里显示）。

journal.cli.sol.help.command.journal.facet.update = 更新分面配置。

journal.cli.sol.help.command.journal.facets = 列出分面。

journal.cli.sol.help.command.journal.import = 显示单次导入的完整元数据。

journal.cli.sol.help.command.journal.imports = 列出最近的导入及其元数据。

journal.cli.sol.help.command.journal.read = 读取一个智能体输出的完整内容。

journal.cli.sol.help.command.journal.retention.config = 显示或更新保留配置。

journal.cli.sol.help.command.journal.retention.list = 列出可以移除的原始媒体。

journal.cli.sol.help.command.journal.search = 搜索 journal 索引。{ $line_break }{ $line_break }用 2-4 个内容词，不用自然语言问句；疑问词{ $line_break }如 { $example_terms } 会在这个关键词/{ $bm25 } 索引里增加噪声。语法：{ $or_operator } 表示{ $line_break }任一术语，引号短语表示精确文本，{ $wildcard } 表示前缀匹配。{ $line_break }{ $n_flag }/{ $limit_flag } 是每天结果上限。结果按天分组，{ $line_break }最新的在前，每页最多 20 天。{ $offset_flag } 跳过若干天。{ $d_flag }/{ $day_flag } 是单独{ $line_break }的精确一天，不能和 { $day_from_flag } 或 { $day_to_flag } 合用。当整个 journal 里，{ $line_break }在其他过滤（分面、智能体、数据流、时间{ $line_break }桶）中没有任何一项匹配全部术语时，响应标为 { $relaxed }，那些{ $line_break }命中是更弱的匹配；该判断在日期过滤之前，所以空的一天或范围{ $line_break }并不表示该范围从未提到这些术语。放宽时先去掉术语，{ $line_break }再用 { $or_operator }，然后用 { $wildcard }。{ $json_flag } 不改变输出，{ $line_break }因为不管怎样都是 { $json }。{ $line_break }用 `{ $command }` 按上次编入索引的样子读取一条结果。三个字段都从同一条结果复制；不要把它的显示 id 当作文件路径。

journal.cli.sol.help.command.journal.storage.summary = 显示 journal 存储空间摘要。

journal.cli.sol.help.command.link.authorized.clients = 列出每个已授权客户端证书：指纹、标签、上次出现（扁平视图）。

journal.cli.sol.help.command.link.confirm = 为等待确认的链接核对 journal 的标记

journal.cli.sol.help.command.link.join = 用短码或配对链接加入一个 { $solstone }

journal.cli.sol.help.command.link.list = 打印每台已配对设备及其上次出现时间。

journal.cli.sol.help.command.link.local.network.close = 禁止你所在网络上的设备访问你的 journal。

journal.cli.sol.help.command.link.local.network.open = 允许你所在网络上的设备访问你的 journal。

journal.cli.sol.help.command.link.local.network.status = 显示你所在网络上的设备能否访问你的 journal。

journal.cli.sol.help.command.link.observer.pause = 暂停已链接的设备（还不可用）。

journal.cli.sol.help.command.link.pair = 启动一条配对链接，打印可供加入的凭据，可选等待。

journal.cli.sol.help.command.link.private.link.disable = 关闭专用网络。

journal.cli.sol.help.command.link.private.link.setup = 设置专用网络。

journal.cli.sol.help.command.link.private.link.status = 显示专用网络状态。

journal.cli.sol.help.command.link.serve = 通过本机链接桥接提供已配对的 journal

journal.cli.sol.help.command.link.set.label = 设置或清除已配对设备的拥有者标签。

journal.cli.sol.help.command.link.status = 报告登记状态、{ $listen_ws } 状态、正在使用的隧道数和中继端点。

journal.cli.sol.help.command.link.top.level.status = 显示链接状态以及检测到的远程 journal 版本

journal.cli.sol.help.command.link.unpair = 撤销已配对设备的访问权限。该设备下次重新连接会在 { $tls } 握手时失败。

journal.cli.sol.help.command.moved.navigate = 已移动到 `{ $command }`。

journal.cli.sol.help.command.settings.convey.status = 显示 { $convey } 网络和仪表盘 URL 状态。

journal.cli.sol.help.command.settings.identity.set = 更新 journal 拥有者身份。

journal.cli.sol.help.command.settings.identity.show = 显示 journal 身份配置。

journal.cli.sol.help.command.settings.keys.clear = 从 journal 配置里清除一个 API 密钥。

journal.cli.sol.help.command.settings.keys.set = 在 journal 配置里设置一个 API 密钥。

journal.cli.sol.help.command.settings.keys.show = 显示已配置 API 密钥的状态。

journal.cli.sol.help.command.settings.keys.validate = 验证全部已配置的 API 密钥，默认不保存验证结果。

journal.cli.sol.help.command.settings.processing.set = 设置延后处理模式和处理积压任务的时段。

journal.cli.sol.help.command.settings.processing.show = 显示实际生效的延后处理设置。

journal.cli.sol.help.command.settings.show = 显示 journal 设置摘要。

journal.cli.sol.help.command.settings.transcribe.set.backend = 设置转写后端。

journal.cli.sol.help.command.settings.transcribe.show = 显示转写后端配置。

journal.cli.sol.help.command.speakers.attribute.segment = 对单个段运行说话人归属（第 1-3 层）。{ $line_break }{ $line_break }用拥有者检测、基于结构的启发式规则{ $line_break }和声学声纹匹配，给每个句子分类。可选写入 { $labels_file }{ $line_break }并累积高置信度声纹。

journal.cli.sol.help.command.speakers.backfill = 对所有带嵌入向量的段运行说话人归属。{ $line_break }{ $line_break }按从旧到新处理段，以便逐步建立声纹。{ $line_break }跳过已有 { $labels_file } 的段（重新运行是安全的）。

journal.cli.sol.help.command.speakers.backfill.last.seen = 为现有声纹元数据行回填 { $last_seen_field }。

journal.cli.sol.help.command.speakers.backfill.resume = 继续一次已中断或已失败的说话人归属回填操作。

journal.cli.sol.help.command.speakers.backfill.status = 显示一次说话人归属回填操作的状态。

journal.cli.sol.help.command.speakers.bootstrap = 用只有一名说话人的段初始化声纹。{ $line_break }{ $line_break }扫描整个 journal，找出 { $speakers_file } 恰好列出{ $line_break }一个说话人的段。这些段里，所有非拥有者嵌入向量都属于该{ $line_break }说话人。保存为声纹时，用拥有者质心{ $line_break }扣除拥有者的声音成分。

journal.cli.sol.help.command.speakers.build.from.tags = 用已验证的手动拥有者标签构建拥有者声音质心。

journal.cli.sol.help.command.speakers.confirm.owner = 在浏览器里确认拥有者声音候选。{ $line_break }{ $line_break }原生 { $confirm_verb } 不保存质心。到浏览器的 { $speakers_page } 检查并确认候选。

journal.cli.sol.help.command.speakers.correct = 立刻更正一次说话人归属。

journal.cli.sol.help.command.speakers.day.segments = 列出一天里供检查说话人归属的段。

journal.cli.sol.help.command.speakers.detect = 运行拥有者声音候选检测。

journal.cli.sol.help.command.speakers.discover = 在各段里发现反复出现的未知说话人。

journal.cli.sol.help.command.speakers.dismiss.cluster = 关闭当前发现的一个聚类，使其不再出现在列表中。

journal.cli.sol.help.command.speakers.dismissals = 列出汇总后的说话人聚类关闭记录。

journal.cli.sol.help.command.speakers.identify = 识别一个已发现的未知说话人聚类。

journal.cli.sol.help.command.speakers.identify.operation = 显示一次已遮盖的说话人识别操作。

journal.cli.sol.help.command.speakers.identify.operations = 列出已遮盖的说话人识别操作。

journal.cli.sol.help.command.speakers.identify.undo = 撤销一次已提交的说话人识别操作。

journal.cli.sol.help.command.speakers.keep.separate.list = 列出汇总后的说话人保持分开断言。

journal.cli.sol.help.command.speakers.link.import = 把一个导入参与者名称作为别名关联到现有实体。

journal.cli.sol.help.command.speakers.merge.names = 把一个说话人名称变体合并进规范实体。

journal.cli.sol.help.command.speakers.owner.ready = 检查拥有者声音检测是否已准备好显示。

journal.cli.sol.help.command.speakers.presence = 显示与已发现的未知声音聚类中的说话人同在的人。

journal.cli.sol.help.command.speakers.propagate.correction = 预览或向指定范围应用说话人更正。{ $line_break }{ $line_break }反过来时用同一命令，并交换两个说话人 id。

journal.cli.sol.help.command.speakers.rebuild.owner = 用当前的手动拥有者标签重新构建拥有者声音质心。

journal.cli.sol.help.command.speakers.reject.owner = 拒绝显示的这批拥有者声音候选。

journal.cli.sol.help.command.speakers.repair = 修复非 { $person_type } 说话人污染，并且不从中重新学习。{ $line_break }{ $line_break }清查身份和声纹，移除非 { $person_type } 声纹污染，{ $line_break }再按当前状态用新的归属更新段标签。

journal.cli.sol.help.command.speakers.repair.resume = 继续一次已中断或已失败的说话人修复操作。

journal.cli.sol.help.command.speakers.repair.status = 显示一次说话人修复操作的状态。

journal.cli.sol.help.command.speakers.resolve.names = 用声纹相似度解析说话人名称变体。{ $line_break }{ $line_break }比较全部实体的声纹质心。余弦{ $line_break }相似度 > 0.90 的成对项标为同一个人。无歧义变体{ $line_break }（短名称是全名的第一个词）会自动合并：把{ $line_break }短名称作为别名加到规范实体上。

journal.cli.sol.help.command.speakers.seed.from.imports = 用带说话人归属转写的导入段建立初始声纹。{ $line_break }{ $line_break }扫描导入数据流，找出同时有 { $transcript_file }{ $line_break }（带说话人标签）和音频嵌入向量的段。按时间对齐，把每个嵌入向量对应到说话人，{ $line_break }把说话人匹配到现有实体，并把{ $line_break }嵌入向量存为声纹，并检查是否混入拥有者的声音。

journal.cli.sol.help.command.speakers.sentences = 列出一个说话人检查来源的句子 id。

journal.cli.sol.help.command.speakers.status = 以 { $json } 显示说话人子系统状态。

journal.cli.sol.help.command.speakers.suggest = 提示可检查或整理的说话人归属。

journal.cli.sol.help.command.speakers.tag.owner = 把一个句子标为拥有者的声音。

journal.cli.sol.help.command.speakers.wipe = 把 journal 里的每个说话人声音文件移到回收站。{ $line_break }{ $line_break }没有 { $commit_flag } 时，打印将要移动的内容报告。有{ $line_break }{ $commit_flag } 时，把段嵌入向量 NPZ、说话人标签与更正、{ $line_break }各实体声纹、拥有者质心、拥有者候选快照{ $line_break }和候选池移到回收站，抹掉前可以恢复。{ $line_break }{ $erase_flag } 则改为立刻抹掉。{ $line_break }{ $line_break }带上 { $erase_flag } 时，{ $from_backups_flag } 也会从你的备份里移除它们，{ $line_break }{ $not_from_backups_flag } 则把它们留在那里。两者都不加时，由回收站{ $line_break }设置决定。

journal.cli.sol.help.command.status.top.level = 显示 journal 网络状态。

journal.cli.sol.help.command.thinking.clear.local.endpoint = 清除 BYO 本机提供商端点。

journal.cli.sol.help.command.thinking.confidential.disable = 停用 confidential processing。

journal.cli.sol.help.command.thinking.confidential.enable = 启用 confidential processing。

journal.cli.sol.help.command.thinking.confidential.recheck = 再次检查 confidential processing。

journal.cli.sol.help.command.thinking.confidential.status = 显示 confidential processing 状态。

journal.cli.sol.help.command.thinking.keys.clear = 从 journal 配置里清除一个 AI 密钥。

journal.cli.sol.help.command.thinking.keys.set = 在 journal 配置里设置一个 AI 密钥。

journal.cli.sol.help.command.thinking.keys.show = 显示已配置 AI 密钥的状态。

journal.cli.sol.help.command.thinking.keys.validate = 验证已配置的 AI 密钥。

journal.cli.sol.help.command.thinking.local.availability = 显示本机模型是否可用。

journal.cli.sol.help.command.thinking.local.bootstrap = 启动本机模型设置。

journal.cli.sol.help.command.thinking.local.bootstrap.cancel = 取消本机模型设置。

journal.cli.sol.help.command.thinking.local.bootstrap.status = 显示本机设置状态。

journal.cli.sol.help.command.thinking.local.models = 列出本机模型。

journal.cli.sol.help.command.thinking.local.readiness = 显示本机提供商就绪情况。

journal.cli.sol.help.command.thinking.local.status = 显示本机提供商状态。

journal.cli.sol.help.command.thinking.providers.set.active = 设置用于全部思考的提供商和模型。

journal.cli.sol.help.command.thinking.providers.show = 显示提供商配置。

journal.cli.sol.help.command.thinking.set.local.endpoint = 设置 BYO 本机提供商端点。

journal.cli.sol.help.command.transcripts.read = 读取一天、一个段或一个时间范围的转写内容。

journal.cli.sol.help.command.transcripts.scan = 列出一天的转写覆盖范围。

journal.cli.sol.help.command.transcripts.segments = 列出一天的段。

journal.cli.sol.help.command.transcripts.speakers = 列出一个转写段的说话人更正行。

journal.cli.sol.help.command.transcripts.stats = 显示一个月里每日转写覆盖数量。

journal.cli.sol.help.command.usage = 用法：{ $syntax }

journal.cli.sol.help.computer = 这台电脑

journal.cli.sol.help.desc.about = 显示版本和 journal 构建信息

journal.cli.sol.help.desc.call = 调用 journal 应用 { $api_term }（供脚本和管理员使用）

journal.cli.sol.help.desc.import = 把文件或归档文件导入你的 journal

journal.cli.sol.help.desc.journal = 启动、停止、打开或查看这台电脑上的 journal

journal.cli.sol.help.desc.link = 把这台电脑作为设备与另一台电脑上的 journal 配对

journal.cli.sol.help.desc.mcp = 把编程智能体（{ $claude_code }、{ $codex }、{ $gemini_cli }）连接到你的 journal

journal.cli.sol.help.desc.skills = 管理本机编程智能体 skill 文件

journal.cli.sol.help.desc.status = 显示 journal 网络和配对状态

journal.cli.sol.help.desc.update = 检查并安装 { $solstone_name } 更新

journal.cli.sol.help.journal = 你的 journal

journal.cli.sol.help.operation = 操作：{ $operation }

journal.cli.sol.help.parameter = { $shape ->
    *[count] { $syntax } [数量]
    [multiple] { $syntax } [多个]
    [multiple_count] { $syntax } [多个, 数量]
    [required] { $syntax } [必须提供]
    [required_count] { $syntax } [必须提供, 数量]
    [required_multiple] { $syntax } [必须提供, 多个]
    [required_multiple_count] { $syntax } [必须提供, 多个, 数量]
    }

journal.cli.sol.help.parameter.default = { $shape ->
    *[plain] { $syntax } [默认：{ $default_value }]
    [count] { $syntax } [默认：{ $default_value }, 数量]
    [multiple] { $syntax } [默认：{ $default_value }, 多个]
    [multiple_count] { $syntax } [默认：{ $default_value }, 多个, 数量]
    [required] { $syntax } [必须提供, 默认：{ $default_value }]
    [required_count] { $syntax } [必须提供, 默认：{ $default_value }, 数量]
    [required_multiple] { $syntax } [必须提供, 默认：{ $default_value }, 多个]
    [required_multiple_count] { $syntax } [必须提供, 默认：{ $default_value }, 多个, 数量]
    }

journal.cli.sol.help.parameter.default.flag = { $shape ->
    *[plain] { $syntax } [默认：{ $default_value }, 旗标值：{ $flag_value }]
    [count] { $syntax } [默认：{ $default_value }, 旗标值：{ $flag_value }, 数量]
    [multiple] { $syntax } [默认：{ $default_value }, 旗标值：{ $flag_value }, 多个]
    [multiple_count] { $syntax } [默认：{ $default_value }, 旗标值：{ $flag_value }, 多个, 数量]
    [required] { $syntax } [必须提供, 默认：{ $default_value }, 旗标值：{ $flag_value }]
    [required_count] { $syntax } [必须提供, 默认：{ $default_value }, 旗标值：{ $flag_value }, 数量]
    [required_multiple] { $syntax } [必须提供, 默认：{ $default_value }, 旗标值：{ $flag_value }, 多个]
    [required_multiple_count] { $syntax } [必须提供, 默认：{ $default_value }, 旗标值：{ $flag_value }, 多个, 数量]
    }

journal.cli.sol.help.parameter.flag = { $shape ->
    *[plain] { $syntax } [旗标值：{ $flag_value }]
    [count] { $syntax } [旗标值：{ $flag_value }, 数量]
    [multiple] { $syntax } [旗标值：{ $flag_value }, 多个]
    [multiple_count] { $syntax } [旗标值：{ $flag_value }, 多个, 数量]
    [required] { $syntax } [必须提供, 旗标值：{ $flag_value }]
    [required_count] { $syntax } [必须提供, 旗标值：{ $flag_value }, 数量]
    [required_multiple] { $syntax } [必须提供, 旗标值：{ $flag_value }, 多个]
    [required_multiple_count] { $syntax } [必须提供, 旗标值：{ $flag_value }, 多个, 数量]
    }

journal.cli.sol.help.section.arguments = 参数：

journal.cli.sol.help.section.commands = 命令：

journal.cli.sol.help.section.options = 选项：

journal.cli.sol.help.title = { $solstone_name } - 你的 journal，来自命令行

journal.cli.sol.help.tools = 工具

journal.cli.sol.import.already.started = 已经启动{ $line_break }

journal.cli.sol.import.argument.media = 需要以下参数：media

journal.cli.sol.import.argument.unexpected = 不应出现的参数：{ $arguments }

journal.cli.sol.import.argument.unknown = 无法识别的参数：{ $token }

journal.cli.sol.import.duplicate.entries = { $entries_quantity ->
   *[other] { $solstone_import }: 已于 { $date } 导入（{ $entries } 个条目）；正在跳过
    }

journal.cli.sol.import.duplicate.entries.literal = { $solstone_import }: 已于 { $date } 导入（{ $entries } 个条目）；正在跳过{ $line_break }

journal.cli.sol.import.duplicate.entries.literal.unknown = { $solstone_import }: 已于未知日期导入（{ $entries } 个条目）；正在跳过{ $line_break }

journal.cli.sol.import.duplicate.entries.unknown = { $entries_quantity ->
   *[other] { $solstone_import }: 已于未知日期导入（{ $entries } 个条目）；正在跳过
    }

journal.cli.sol.import.duplicate.imported = { $solstone_import }: 已于 { $date } 导入；正在跳过{ $line_break }

journal.cli.sol.import.duplicate.imported.unknown = { $solstone_import }: 已于未知日期导入；正在跳过{ $line_break }

journal.cli.sol.import.duplicate.skipping = { $solstone_import }: 重复导入；正在跳过{ $line_break }

journal.cli.sol.import.duplicate.staged = { $solstone_import }: 已暂存为 { $import_id }；正在跳过{ $line_break }

journal.cli.sol.import.duplicate.staged.unknown = { $solstone_import }: 已暂存，标识未知；正在跳过{ $line_break }

journal.cli.sol.import.help = usage: { $solstone_import_h_timestamp_ti }{ $line_break }{ $line_break }通过 journal 导入媒体{ $line_break }

journal.cli.sol.import.host.option = `{ $option }` 只能在你的 journal 所在的设备上配合 `{ $solstone_journal_importer }` 使用。

journal.cli.sol.import.journal.unreachable = { $solstone_import }: 无法连接 journal。用 '{ $solstone_journal_up }' 启动它，然后重试。{ $line_break }

journal.cli.sol.import.notice.failed = 无法显示有关导入日期的提示：{ $error }

journal.cli.sol.import.queued = 已排队处理{ $line_break }

journal.cli.sol.import.response.malformed = { $solstone_import }: 无法读取 journal 响应{ $line_break }

journal.cli.sol.import.size.failed = 无法显示导入大小：{ $error }

journal.cli.sol.import.size.skipped = { $skipped } 已跳过{ $line_break }

journal.cli.sol.import.size.total = { $recordings_quantity ->
   *[other] { $recordings } 个录下的文件，跨 { $days_quantity ->
   *[other] { $days } 天
    }
    }

journal.cli.sol.import.stage.failed = { $solstone_import }: 暂存导入失败：{ $error }{ $line_break }

journal.cli.sol.import.staged.failed = { $solstone_import }: 已暂存 { $staged_path }，但处理没有排队：{ $error }{ $line_break }

journal.cli.sol.import.staged.malformed = { $solstone_import }: 已暂存 { $staged_path }，但处理没有排队：无法读取 journal 响应{ $line_break }

journal.cli.sol.import.staged.path = 已暂存 { $path }{ $line_break }

journal.cli.sol.import.staged.timestamp = 时间戳 { $timestamp }{ $line_break }

journal.cli.sol.import.staged.unreachable = { $solstone_import }: 已暂存 { $staged_path }，但处理没有排队：无法连接 journal{ $line_break }

journal.cli.sol.import.task.queued = 处理任务已排队 { $task_id }{ $line_break }

journal.cli.sol.import.task.started = 已经作为任务 { $task_id } 启动{ $line_break }

journal.cli.sol.import.usage.error = usage: { $solstone_import_h_timestamp_ti }{ $line_break }{ $line_break }通过 journal 导入媒体{ $line_break }{ $solstone_import }: 错误：{ $error }{ $line_break }

journal.cli.sol.journal.facet.delete.yes = 错误：删除分面必须提供 { $yes }。

journal.cli.sol.launcher.cycle.mac = { $solstone_name }: 检测到原生启动器符号链接循环。重新安装 journal 应用。

journal.cli.sol.launcher.cycle.unix = { $solstone_name }: 检测到原生启动器符号链接循环。重新安装 { $solstone_name } 和 { $sibling }。

journal.cli.sol.launcher.dangling.mac = { $solstone_name }: 原生启动器符号链接悬空：{ $path }。重新安装 journal 应用。

journal.cli.sol.launcher.dangling.unix = { $solstone_name }: 原生启动器符号链接悬空：{ $path }。重新安装 { $solstone_name } 和 { $sibling }。

journal.cli.sol.launcher.executable.mac = { $solstone_name }: 原生 { $sibling } 文件无法执行：{ $path }。重新安装 journal 应用。

journal.cli.sol.launcher.executable.unix = { $solstone_name }: 原生 { $sibling } 文件无法执行：{ $path }。重新安装 { $solstone_name } 和 { $sibling }。

journal.cli.sol.launcher.missing.mac = { $solstone_name }: 缺少原生 { $sibling } 可执行文件：{ $path }。重新安装 journal 应用。

journal.cli.sol.launcher.missing.unix = { $solstone_name }: 缺少原生 { $sibling } 可执行文件：{ $path }。重新安装 { $solstone_name } 和 { $sibling }。

journal.cli.sol.link.argument.expected = 参数 { $option }：需要一个参数

journal.cli.sol.link.argument.unrecognized = 无法识别的参数：{ $unknown }

journal.cli.sol.link.bundle.chain.empty = { $chain_pem } 不含证书

journal.cli.sol.link.bundle.chain.incomplete = { $chain_pem } 含有不完整的证书

journal.cli.sol.link.bundle.endpoint.ip = { $lan } 端点缺少 ip

journal.cli.sol.link.bundle.endpoint.port = { $lan } 端点的端口无效

journal.cli.sol.link.bundle.endpoints.list = { $peer_json } { $local_endpoints } 必须是列表

journal.cli.sol.link.bundle.endpoints.objects = { $peer_json } { $local_endpoints } 的条目必须是对象

journal.cli.sol.link.bundle.exists = 凭据路径已存在：{ $path }。若要重新配对，移除它后再运行。

journal.cli.sol.link.bundle.exists.spent = 凭据路径已存在：{ $path }。配对码现已用掉；生成一个新的，移除该路径后再运行。

journal.cli.sol.link.bundle.files.incomplete = 凭据包的文件不齐全

journal.cli.sol.link.bundle.files.missing = 缺少 { $pl } 套件文件：{ $paths }

journal.cli.sol.link.bundle.home.missing = 无法解析这台设备配对凭据的主目录。

journal.cli.sol.link.bundle.invalid = 标签 '{ $label }' 在 { $path } 的链接包无效：{ $error }。运行 `{ $solstone_link_join }` 以配对这台设备。

journal.cli.sol.link.bundle.multiple = 找到多个链接包：{ $labels }。传入 { $label } 以选择一个。

journal.cli.sol.link.bundle.none = 在 { $path } 下未找到链接包。运行 `{ $solstone_link_join }` 以配对这台设备。

journal.cli.sol.link.bundle.path.missing = 未找到 { $pl } 套件：{ $path }

journal.cli.sol.link.bundle.peer.invalid = 无效的 { $peer_json }，位于 { $path }：{ $error }

journal.cli.sol.link.confirm.done = 你的 journal 的标记已经确认。无需操作。{ $line_break }

journal.cli.sol.link.confirm.error = { $solstone_link_confirm }: 错误：{ $error }{ $line_break }

journal.cli.sol.link.confirm.help = usage: { $solstone_link_confirm_h_label_ }{ $line_break }{ $line_break }为正在等待该标记的链接确认 journal 的标记。{ $line_break }{ $line_break }选项：{ $line_break }{ $h_help }{ $space_5 }显示此帮助信息并退出{ $line_break }{ $label_label }{ $space_2 }链接包标签（默认使用唯一已配对的链接）{ $line_break }{ $mark_mark }{ $space_4 }你的 journal 的网络视图所显示标记的两个词。{ $line_break }{ $space_17 }没有终端可供询问时必须提供。{ $line_break }

journal.cli.sol.link.confirm.success = 已配对。{ $line_break }

journal.cli.sol.link.confirm.usage.error = usage: { $solstone_link_confirm_h_label_ }{ $line_break }{ $solstone_link_confirm }: 错误：{ $error }{ $line_break }

journal.cli.sol.link.held = 正在等待你确认你的 journal 的标记。在你确认之前，等待中的内容不会进入你的 journal。{ $line_break }准备好后，运行：{ $solstone_link_confirm } { $label_1 } { $label }{ $line_break }

journal.cli.sol.link.join.code.invalid = 配对码不符合可接受的形式。使用类似 { $https_go_solstone_app_p }… 的配对链接，取自 '{ $solstone_call_link_pair }'。

journal.cli.sol.link.join.code.malformed = 配对链接格式错误。使用配对输出中的完整 { $https_go_solstone_app_p }… 值。

journal.cli.sol.link.join.code.nonlocal = 配对链接指向的地址不在这台设备要连接的本地网络内。

journal.cli.sol.link.join.help = usage: { $solstone_link_join_h_home_home }{ $line_break }{ $label_label_mark_mark }{ $line_break }{ $line_break }选项：{ $line_break }{ $h_help }{ $space_5 }显示此帮助信息并退出{ $line_break }{ $home_home }{ $space_4 }接收端基址 { $url }{ $line_break }{ $code_code }{ $space_4 }配对链接 { $url }{ $line_break }{ $as_as_role }{ $space_3 }加入时使用的可选标签{ $line_break }{ $label_label }{ $space_2 }本机凭据标签（默认使用这台电脑的主机名）{ $line_break }{ $mark_mark }{ $space_4 }你的 journal 的网络视图所显示标记的两个词。{ $line_break }{ $space_17 }没有终端可供询问时必须提供。{ $line_break }

journal.cli.sol.link.join.invalid.role = 角色无效；应为其中之一：{ $phone }、{ $observer }{ $line_break }

journal.cli.sol.link.join.lock.error = { $solstone_link_join }: 错误：{ $err }{ $line_break }

journal.cli.sol.link.join.paired = 已配对。{ $line_break }凭据：{ $path }{ $line_break }

journal.cli.sol.link.join.pairing.unavailable = 链接配对通道不可用。{ $line_break }

journal.cli.sol.link.join.required.code = 以下参数必须提供：{ $code }

journal.cli.sol.link.join.response.large = 配对响应 { $local_endpoints } 过大。{ $line_break }

journal.cli.sol.link.join.target.host = 配对链接的目标缺少主机。

journal.cli.sol.link.join.target.port = 配对链接的目标缺少显式端口。

journal.cli.sol.link.join.usage.error = usage: { $solstone_link_join_h_home_home }{ $line_break }{ $label_label_mark_mark }{ $line_break }{ $solstone_link_join }: 错误：{ $error }{ $line_break }

journal.cli.sol.link.label.character = { $label } 只能包含字母、数字、'-'、'_' 和 '.'

journal.cli.sol.link.label.empty = { $label } 不能为空

journal.cli.sol.link.label.length = { $label } 不得超过 80 个字符

journal.cli.sol.link.label.separator = { $label } 不能包含路径分隔符

journal.cli.sol.link.label.start = { $label } 不能以 '.' 开头

journal.cli.sol.link.label.traversal = { $label } 不能包含 '..'

journal.cli.sol.link.mark.ask.identified = 这与你的 journal 一致吗？输入 { $yes } 或 { $no }：

journal.cli.sol.link.mark.ask.unavailable = 输入 { $continue } 仍然配对，或输入 { $cancel } 停止：

journal.cli.sol.link.mark.confirm.cancel = 配对已取消。从你的 journal 获取一条新的配对链接，准备好后再次运行 { $solstone_link_join }。{ $line_break }

journal.cli.sol.link.mark.confirm.mismatch = 未配对。{ $line_break }你说此标记与你的 journal 所显示的不一致，因此这台电脑未配对。你可能粘贴了错误的链接，也可能是别的地方出了问题。从你的 journal 获取一条新的配对链接并再次运行 { $solstone_link_join }，或发邮件给 { $support_solstone_app }，我们会帮忙。{ $line_break }

journal.cli.sol.link.mark.confirm.terminal = { $solstone_link_confirm } 无法在这里询问你的 journal 的标记。在终端中运行它，或用 { $mark_word_word } 给出标记的两个词。{ $line_break }

journal.cli.sol.link.mark.confirm.unavailable = 这台电脑无法得出 journal 的标记，因此无法核对你给出的词。正在等待你确认你的 journal 的标记。在你确认之前，等待中的内容不会进入你的 journal。在终端中运行 { $solstone_link_confirm }，由你自己决定。{ $line_break }

journal.cli.sol.link.mark.confirm.wrong = 未配对。{ $line_break }你给出的标记词与 journal 的标记不一致，因此这台电脑未配对。检查这些词，从你的 journal 获取一条新的配对链接并再次运行 { $solstone_link_join }。{ $line_break }

journal.cli.sol.link.mark.join.cancel = 配对已取消。这台电脑所保留的内容没有经此链接传到那个 journal。从你的 journal 获取一条新的配对链接，准备好后再次运行 { $solstone_link_join }。{ $line_break }

journal.cli.sol.link.mark.join.mismatch = 未配对。{ $line_break }你说此标记与你的 journal 所显示的不一致，因此这台电脑未配对，而且这台电脑所保留的内容没有经此链接传到那个 journal。你可能粘贴了错误的链接，也可能是别的地方出了问题。从你的 journal 获取一条新的配对链接并再次运行 { $solstone_link_join }，或发邮件给 { $support_solstone_app }，我们会帮忙。{ $line_break }

journal.cli.sol.link.mark.join.unverifiable = 无法核实。{ $line_break }这台电脑无法得出 journal 的标记，因此无法核对你给出的词。这台电脑未配对，而且这台电脑所保留的内容没有经此链接传到那个 journal。从你的 journal 获取一条新的配对链接，并在终端中运行 { $solstone_link_join }，由你自己决定。{ $line_break }

journal.cli.sol.link.mark.join.wrong = 未配对。{ $line_break }你给出的标记词与 journal 的标记不一致，因此这台电脑未配对，而且这台电脑所保留的内容没有经此链接传到那个 journal。检查这些词，从你的 journal 获取一条新的配对链接并再次运行 { $solstone_link_join }。{ $line_break }

journal.cli.sol.link.mark.prompt.identified = 还有一步：检查你的 journal 标记。{ $line_break }{ $line_break }{ $space_2 }你的 journal 标记：{ $spoken }{ $line_break }{ $line_break }你的 journal 会在网络视图里显示同一个标记。两边的标记应完全一致。{ $line_break }这和你的 journal 一致吗？输入 { $yes } 或 { $no }：{ $line_break }

journal.cli.sol.link.mark.prompt.unavailable = 还有一步：核对你的 journal 的标记。{ $line_break }{ $line_break }{ $space_2 }你的 journal 的标记：目前不可用{ $line_break }{ $line_break }无法核实。{ $line_break }这台电脑无法得出你的 journal 的标记，因此没有可比较的内容。只有在你确定该链接来自你的 journal 时，才输入 { $continue }。{ $line_break }输入 { $continue } 仍然配对，或输入 { $cancel } 停止：{ $line_break }

journal.cli.sol.link.mark.terminal.required = { $solstone_link_join } 无法在这里询问你的 journal 的标记。在终端中运行它，或用 { $mark_word_word } 给出标记的两个词。{ $line_break }

journal.cli.sol.link.mark.usage = 给出你的 journal 标记的两个词，例如 { $mark_bramble_quokka }。{ $line_break }

journal.cli.sol.link.pair.closed = 配对失败：可配对的时间已结束或已过期。生成新的配对码并重试。

journal.cli.sol.link.pair.enrollment = 中继拒绝了设备登记（{ $endpoint } { $http } { $status }）。

journal.cli.sol.link.pair.failed = 配对失败（{ $code }）。生成新的配对码并重试。

journal.cli.sol.link.pair.listener = 无法连接到配对服务。

journal.cli.sol.link.pair.rejected = 配对失败（{ $http } { $status }）：可配对的时间已结束，或此码已被使用。

journal.cli.sol.link.relay.abnormal = 中继连接异常关闭。重试，或在 { $lan_vpn } 上使用 { $direct }。

journal.cli.sol.link.relay.closed = 中继可配对的时间已结束。用新的配对码重新运行 { $solstone_link_join }。

journal.cli.sol.link.relay.offline = 中继报告你的 journal 已离线。启动 journal，或在 lan/vpn 上使用 { $direct }。

journal.cli.sol.link.relay.overflow = 中继暂时过载。重试，或在 { $lan_vpn } 上使用 { $direct }。

journal.cli.sol.link.relay.stalled = 中继连接已停滞。重试，或在 { $lan_vpn } 上使用 { $direct }。

journal.cli.sol.link.relay.unauthorized = 中继拒绝了此设备令牌。为此设备重新运行 { $solstone_link_join }。

journal.cli.sol.link.relay.unknown = 中继无法识别此 journal。重新运行 { $solstone_link_join }。

journal.cli.sol.link.relay.unpaid = 中继拒绝了连接。如果你可以直接连上你的 journal，切换到 { $direct }。

journal.cli.sol.link.relay.upgrade = 中继拒绝了 WebSocket 升级。检查 { $relay_url } 并重试。

journal.cli.sol.link.response.attestation = 配对响应缺少 { $home_attestation }

journal.cli.sol.link.response.cert = 配对响应缺少 { $client_cert }

journal.cli.sol.link.response.chain = 配对响应缺少 { $ca_chain }

journal.cli.sol.link.response.endpoints = 配对响应 { $local_endpoints } 必须是数组。

journal.cli.sol.link.response.instance = 配对响应缺少 { $instance_id }

journal.cli.sol.link.response.key = 配对响应缺少生成的客户端密钥

journal.cli.sol.link.serve.bind.failed = 无法绑定 { $value_127_0_0_1 }{ $port }：绑定失败

journal.cli.sol.link.serve.bind.in.use = 无法绑定 { $value_127_0_0_1 }{ $port }：地址已被占用。另一个 `{ $solstone_link_serve }` 或 Convey 可能已在使用该端口。

journal.cli.sol.link.serve.bridge.failed = 原生链接桥接在开始服务前设置失败。重新安装 { $solstone_core } 后重试。

journal.cli.sol.link.serve.credentials.invalid = 链接凭据无效。先运行 { $solstone_link_join }，再运行 { $solstone_link_serve }。

journal.cli.sol.link.serve.forward.direct = 正在将 { $value_127_0_0_1 }{ $port } -> { $mark } 经直接连接转发{ $line_break }

journal.cli.sol.link.serve.forward.direct.unnamed = 正在将 { $value_127_0_0_1 }{ $port } -> 你的 journal 经直接连接转发{ $line_break }

journal.cli.sol.link.serve.forward.either = 正在将 { $value_127_0_0_1 }{ $port } -> { $mark } 经直接连接或中继转发{ $line_break }

journal.cli.sol.link.serve.forward.either.unnamed = 正在将 { $value_127_0_0_1 }{ $port } -> 你的 journal 经直接连接或中继转发{ $line_break }

journal.cli.sol.link.serve.forward.relay = 正在将 { $value_127_0_0_1 }{ $port } -> { $mark } 仅经中继转发{ $line_break }

journal.cli.sol.link.serve.forward.relay.unnamed = 正在将 { $value_127_0_0_1 }{ $port } -> 你的 journal 仅经中继转发{ $line_break }

journal.cli.sol.link.serve.mark.unnamed = 此链接包没有 journal id，因此无法命名。重新运行 { $solstone_link_join }。{ $line_break }

journal.cli.sol.link.serve.policy.conflict = 参数 { $direct }：不能与参数 { $relay_only } 同时使用

journal.cli.sol.link.serve.port.invalid = 参数 { $port }：无效的整数值：'{ $value }'

journal.cli.sol.link.serve.port.range = { $port } 必须介于 1 和 65535 之间

journal.cli.sol.link.serve.runtime.unavailable = 原生链接运行时不可用。重新安装 { $solstone_core } 并重试。

journal.cli.sol.link.serve.unavailable = 链接服务通道不可用。{ $line_break }

journal.cli.sol.link.serve.usage.error = usage: { $solstone_link_serve_h_label_la }{ $line_break }{ $relay_url_relay_url_direct_rel }{ $line_break }{ $solstone_link_serve }: 错误：{ $error }{ $line_break }

journal.cli.sol.link.serve.warning = 警告：仅限受信任系统上的开发用途。{ $line_break }此桥接会让本机调用方以已配对拥有者的权限，完整访问 journal { $api }。{ $line_break }只在你信任此系统上所有正在运行的软件时运行它。

journal.cli.sol.link.sighting.certainty = { $line_break }{ $line_break }这不如直接连接那样确定。

journal.cli.sol.link.sighting.claim.unshown = 应答方：{ $space_2 }无法显示声称的身份（声称，未经核实）

journal.cli.sol.link.sighting.claimed = 应答方：{ $space_2 }{ $spoken }（声称，未经核实）

journal.cli.sol.link.sighting.direct = 在 { $addr } 发现未知 journal：

journal.cli.sol.link.sighting.journal = 你的 journal：{ $space_3 }{ $spoken }

journal.cli.sol.link.sighting.no.identity = 应答方：{ $space_2 }未出示身份

journal.cli.sol.link.sighting.relay = 通过中继发现未知 journal：

journal.cli.sol.link.sighting.reset = { $line_break }{ $line_break }如果你最近重置了你的 journal，重新配对此设备。

journal.cli.sol.link.status.error = { $solstone_link_status }: 错误：{ $error }{ $line_break }

journal.cli.sol.link.status.help = usage: { $solstone_link_status_h_label_l }{ $line_break }{ $line_break }显示链接状态以及观察到的远端 journal 版本。{ $line_break }{ $line_break }选项：{ $line_break }{ $h_help }{ $space_5 }显示此帮助信息并退出{ $line_break }{ $label_label }{ $space_2 }链接包标签（默认使用唯一已配对的链接）{ $line_break }

journal.cli.sol.link.status.label = 标签：{ $label }{ $line_break }

journal.cli.sol.link.status.live = 状态：{ $state }{ $line_break }

journal.cli.sol.link.status.persist.warning = 警告：连接变更可能尚未保存。保留你的凭据；先前状态可能仍在磁盘上。{ $line_break }

journal.cli.sol.link.status.stopped = 状态：已停止{ $line_break }

journal.cli.sol.link.status.usage.error = usage: { $solstone_link_status_h_label_l }{ $line_break }{ $solstone_link_status }: 错误：{ $error }{ $line_break }

journal.cli.sol.link.status.version.fresh = journal 版本：{ $version }{ $line_break }

journal.cli.sol.link.status.version.last = journal 版本：{ $version }（上次获知的版本）{ $line_break }

journal.cli.sol.link.status.version.unknown = journal 版本：未知{ $line_break }

journal.cli.sol.link.transport.credential = 链接凭据内容无效。为此设备重新运行 { $solstone_link_join }。

journal.cli.sol.link.transport.enroll.rejected = 中继登记被拒绝（{ $http } { $status }）。如果链接包证明已过时，重新运行 { $solstone_link_join }。

journal.cli.sol.link.transport.enrollment = 链接凭据或中继登记失败。如果重试无法解决，重新运行 { $solstone_link_join }。

journal.cli.sol.link.transport.framing = 提供服务时 { $spl } 数据流帧处理失败。重试；若持续出现，重新配对。

journal.cli.sol.link.transport.http = 无法解析经此链接传来的 journal 响应。更新两端或重试。

journal.cli.sol.link.transport.io = 提供服务时链接传输 I/O 失败。检查 journal 在 { $lan_vpn } 或中继上是否能连上，然后重试。

journal.cli.sol.link.transport.json = 无法解析中继或桥接的 { $json }。检查中继 { $url } 并重试。

journal.cli.sol.link.transport.no.endpoint = 没有可用的 journal 端点。重新运行 { $solstone_link_join }，或传入 { $relay_url }，除非有意使用 { $direct }。

journal.cli.sol.link.transport.not.paired = 缺少链接凭据。先运行 { $solstone_link_join }，再运行 { $solstone_link_serve }。

journal.cli.sol.link.transport.offset = 无法获取本机时区偏移量。检查系统时钟并重试。

journal.cli.sol.link.transport.pair.data = 已存储的配对数据无效。为此设备重新运行 { $solstone_link_join }。

journal.cli.sol.link.transport.refresh.rejected = 中继令牌刷新被拒绝（{ $http } { $status }）。为此设备重新运行 { $solstone_link_join }。

journal.cli.sol.link.transport.rejected = 已配对的 journal 拒绝了链接请求（{ $http } { $status }）。

journal.cli.sol.link.transport.tls = 安全链接握手失败。如果 journal 证书或配对已更改，重新运行 { $solstone_link_join }。

journal.cli.sol.link.unpaired.instructions = 此设备无法用已保存的配对连接到你的 journal。要再次配对，停止 '{ $solstone_link_serve }'，移除文件夹 { $path }，运行 '{ $solstone_link_join_code_new_pa }'，然后再次启动 '{ $solstone_link_serve }'。{ $line_break }

journal.cli.sol.moved = '{ $command }' 已移动到 '{ $journal_command } { $command }'；改为运行该命令。{ $line_break }（在这台电脑上运行 journal 的命令位于 '{ $journal_command }' 下；参见 '{ $journal_help }'。）

journal.cli.sol.moved.navigate = 已移动到 `{ $solstone_journal_navigate }`，请改为运行该命令。{ $line_break }

journal.cli.sol.profile.cadence = 互动周期：

journal.cli.sol.profile.description = 描述：{ $value }

journal.cli.sol.profile.detached = 已分离的分面：{ $detached_label }

journal.cli.sol.profile.entity.id = 实体 id：{ $value }

journal.cli.sol.profile.full.interactions = { $space_2 }近 30 天互动次数：{ $value }

journal.cli.sol.profile.full.interval = { $space_2 }平均间隔天数：{ $value }

journal.cli.sol.profile.full.last.seen = { $space_2 }上次出现：{ $value }

journal.cli.sol.profile.full.quiet = { $space_2 }沉寂天数：{ $value }

journal.cli.sol.profile.identity = { $name } · { $kind } · facets={ $facets } · self={ $self_value } · hidden={ $hidden }

journal.cli.sol.profile.interactions = 近 30 天互动次数：{ $value }

journal.cli.sol.profile.interval = 平均间隔天数：{ $value }

journal.cli.sol.profile.last.seen = 上次出现：{ $value }

journal.cli.sol.profile.name = 名称：{ $value }

journal.cli.sol.profile.not.found = 未找到档案：{ $name }

journal.cli.sol.profile.quiet = 沉寂天数：{ $value }

journal.cli.sol.profile.type = 类型：{ $value }

journal.cli.sol.resident.platform = 关闭信号在此平台上不可用

journal.cli.sol.resident.signal = 原生 { $solstone_name } 常驻进程的信号处理设置失败：{ $error }

journal.cli.sol.resident.startup = 原生 { $solstone_name } 常驻进程启动时刷新输出失败：{ $error }

journal.cli.sol.root.inspect = 原生 { $solstone_name } 项目根目录解析失败：无法检查当前可执行文件：{ $error }

journal.cli.sol.root.package = 原生 { $solstone_name } 项目根目录解析失败：无法从 { $path } 定位 Git 检出的源码或已安装的 { $solstone_name } 软件包

journal.cli.sol.skills.agent.invalid = { $skill_command }: 错误：不支持 { $agent_flag } { $agent }

journal.cli.sol.skills.agent.required = { $skill_command }: 错误：{ $agent_flag } 必须提供值

journal.cli.sol.skills.argument.invalid = { $skill_command }: 错误：无法识别的参数 { $argument }

journal.cli.sol.skills.bundle.linked = 随附的 skill 包含链接项或特殊项

journal.cli.sol.skills.cleanup.failed = 刷新用户 skill：已安装 { $path }；{ $backup } 处的旧 skill 清理失败：{ $error }

journal.cli.sol.skills.config.decode = journal 配置解码错误：{ $kind }

journal.cli.sol.skills.config.not.directory = { $path } 不是目录

journal.cli.sol.skills.copy.special = 用户 skill 树中不允许特殊文件

journal.cli.sol.skills.copy.symlink = 用户 skill 树中不允许符号链接

journal.cli.sol.skills.cwd.failed = { $solstone }: 原生 skill 的当前工作目录不可用：{ $error }。从可访问的目录运行此命令。

journal.cli.sol.skills.exe.current = 无法确定当前 exe：{ $error }

journal.cli.sol.skills.exe.parent = 当前 exe 没有父目录

journal.cli.sol.skills.file.utf = { $skill_file } 不是有效的 { $encoding }：{ $error }

journal.cli.sol.skills.home.absolute = 主目录必须是绝对路径

journal.cli.sol.skills.home.missing = { $solstone }: 原生 skill 的主目录不可用。将 { $home } 设为你的主目录。

journal.cli.sol.skills.identity.census = 无法读取安装身份清单：{ $detail }

journal.cli.sol.skills.identity.home.must.be.absolute = 主目录必须使用绝对路径

journal.cli.sol.skills.identity.installation.identity.is.unsupported.for.android = 在 Android 上不支持安装身份

journal.cli.sol.skills.identity.io.clone.namespace.directory = 克隆命名空间目录：{ $error }

journal.cli.sol.skills.identity.io.clone.namespace.registry = 克隆命名空间注册表：{ $error }

journal.cli.sol.skills.identity.io.open.home.directory = 打开主目录：{ $error }

journal.cli.sol.skills.identity.io.open.namespace.directory = 打开命名空间目录：{ $error }

journal.cli.sol.skills.identity.io.open.namespace.registry = 打开命名空间注册表：{ $error }

journal.cli.sol.skills.identity.io.read.namespace.registry = 读取命名空间注册表：{ $error }

journal.cli.sol.skills.identity.io.stat.storage.directory = 通过 stat 检查存储目录：{ $error }

journal.cli.sol.skills.identity.io.stat.storage.file = 通过 stat 检查存储文件：{ $error }

journal.cli.sol.skills.identity.namespace.entry.is.not.lowercase.hex = 命名空间条目不是小写十六进制

journal.cli.sol.skills.identity.namespace.registry.entries.limit = 命名空间注册表超过 1024 项

journal.cli.sol.skills.identity.namespace.registry.size.limit = 命名空间注册表超过 16 MiB

journal.cli.sol.skills.identity.path.escapes.its.absolute.root = 路径超出绝对根目录的范围

journal.cli.sol.skills.identity.path.must.be.absolute.and.nul.free = 路径必须使用绝对路径且不含 NUL

journal.cli.sol.skills.identity.root = 无法从 { $path } 推导根令牌：{ $detail }

journal.cli.sol.skills.identity.storage.directory.does.not.have.private.mode = 存储目录不具备模式 { $mode }

journal.cli.sol.skills.identity.storage.directory.is.not.owned.by.the.current.user = 此安装无法在当前电脑配置档下使用。

journal.cli.sol.skills.identity.storage.file.does.not.have.private.mode = 存储文件不具备模式 { $mode }

journal.cli.sol.skills.identity.storage.file.is.not.owned.by.the.current.user = 此安装无法在当前电脑配置档下使用。

journal.cli.sol.skills.install.done = 已安装 { $agent } { $skill } -> { $path }

journal.cli.sol.skills.journal.absolute = 所选 journal 必须是绝对路径

journal.cli.sol.skills.journal.resolved = 解析后的 journal 路径不是绝对路径

journal.cli.sol.skills.operation.error = 错误：{ $operation } { $path }: { $detail }

journal.cli.sol.skills.owner.base = 无法将 { $path } 用作你的主目录：{ $detail }

journal.cli.sol.skills.path.absolute = 路径必须是绝对路径

journal.cli.sol.skills.path.ancestor.absent = 未找到 { $path } 的现存上级目录

journal.cli.sol.skills.path.canonical = 规范化上级目录 { $path } 失败：{ $error }

journal.cli.sol.skills.path.inspect = 检查上级目录 { $path } 失败：{ $error }

journal.cli.sol.skills.path.overlap = 路径 { $path } 与受保护的 journal 重叠

journal.cli.sol.skills.path.resolved.overlap = 解析后的上级目录路径 { $path } 与受保护的 journal 重叠

journal.cli.sol.skills.payload.failed = { $solstone }: 原生 skill 载荷根目录不可用：{ $detail }。重新安装 { $solstone } 和 { $core }。

journal.cli.sol.skills.payload.project = 错误：预期在 { $path } 有项目 skill

journal.cli.sol.skills.payload.umbrella = 错误：预期在 { $skill_file } 有随附的总入口 skill（{ $path }）

journal.cli.sol.skills.project.agent = 错误：{ $agent_flag } { $agent } 不能与 { $project_flag } 一起使用；改用 { $all_option } 或 { $claude_option }

journal.cli.sol.skills.project.agent.v2 = 错误：{ $agent_flag } { $agent } 不能与 { $project_flag } 一起使用；改用 { $all_option }、{ $claude_option } 或 { $agents_option }

journal.cli.sol.skills.project.missing = 预期在 { $path } 有项目 skill

journal.cli.sol.skills.publish.rollback = 发布 skill 失败：{ $error }；恢复失败：{ $restore }；备份路径：{ $path }

journal.cli.sol.skills.registry.unknown = 安装注册表未知

journal.cli.sol.skills.remove.directory = 拒绝移除非目录

journal.cli.sol.skills.remove.done = 已移除 { $agent } { $skill } -> { $path }

journal.cli.sol.skills.remove.retired = 已移除 { $agent } { $skill }（已退役的产品 skill）-> { $path }

journal.cli.sol.skills.remove.stale = 已移除 { $agent } { $skill }（已过时）-> { $path }

journal.cli.sol.skills.remove.symlink = 拒绝移除非符号链接

journal.cli.sol.skills.replace.done = 已替换 { $agent } { $skill } -> { $path }

journal.cli.sol.skills.skip.absent = 已跳过 { $agent } { $skill }（没有可移除的内容）

journal.cli.sol.skills.skip.all = 未找到 AI 编程智能体配置目录，跳过 skill 注册

journal.cli.sol.skills.skip.config = 已跳过 { $agent }（配置目录不存在于 { $path }）

journal.cli.sol.skills.status.absent = { $agent } { $skill } 未安装

journal.cli.sol.skills.status.header = 智能体     skill                状态

journal.cli.sol.skills.status.installed = { $agent } { $skill } 已安装

journal.cli.sol.skills.subcommand.invalid = { $skill_command }: 错误：未知子命令 { $command_name }

journal.cli.sol.skills.subcommand.missing = { $skill_command }: 错误：缺少子命令

journal.cli.sol.skills.symlink.unsupported = 不支持创建符号链接

journal.cli.sol.skills.target.ineligible = 目标不符合安装条件

journal.cli.sol.skills.target.parent = 目标没有父目录

journal.cli.sol.skills.target.preserved = 目标路径与受保护的 journal 重叠，或已被保留

journal.cli.sol.skills.tree.directory = skill 树需要一个普通目录

journal.cli.sol.skills.tree.linked = 用户 skill 树中不允许链接项

journal.cli.sol.skills.tree.reference = 随附的 skill 参照副本须为目录，且其中的 { $skill_file } 须为普通文件

journal.cli.sol.skills.tree.special = 用户 skill 树中不允许特殊项

journal.cli.sol.skills.usage = 用法：{ $syntax }

journal.cli.sol.skills.warning.existing = 警告 { $agent } { $skill } -> { $path }（目标处的现有内容已保留）

journal.cli.sol.skills.warning.retired = 警告 { $agent } { $skill } -> { $path }（与已退役的 { $retired_skill } skill 不匹配；{ $path } 处的现有内容已保留）

journal.cli.sol.skills.warning.stale = 警告 { $agent } { $skill } -> { $path }（已过时目标处的现有内容已保留）

journal.cli.sol.skills.warnings = 警告：

journal.cli.sol.speakers.attribute.segment.accumulated.voiceprints = { $line_break }已累积声纹：

journal.cli.sol.speakers.attribute.segment.by.method = { $line_break }按方法：

journal.cli.sol.speakers.attribute.segment.embeddings = { $quantity ->
   *[other] { $spacing_2 }{ $entity_id }：{ $embeddings } 个嵌入向量
    }

journal.cli.sol.speakers.attribute.segment.resolved = 已解析：{ $spacing_2 }{ $resolved }

journal.cli.sol.speakers.attribute.segment.sentences = 句子：{ $count }

journal.cli.sol.speakers.attribute.segment.unmatched = 未匹配：{ $count }

journal.cli.sol.speakers.attribute.segment.wrote = { $line_break }已写入：{ $path }

journal.cli.sol.speakers.backfill.completed.count = 完成数量：{ $spacing_11 }{ $count }

journal.cli.sol.speakers.backfill.elapsed.s = 已用时间：{ $spacing_19 }{ $elapsed } 秒

journal.cli.sol.speakers.backfill.error.count = 错误数量：{ $spacing_15 }{ $count }

journal.cli.sol.speakers.backfill.errors.and.more = { $spacing_2 }…还有 { $count } 条

journal.cli.sol.speakers.backfill.failure.detail = 失败详情：{ $spacing_12 }{ $detail }

journal.cli.sol.speakers.backfill.failure.stage = 失败阶段：{ $spacing_13 }{ $stage }

journal.cli.sol.speakers.backfill.last.seen.entities.seen = 已发现的实体：{ $spacing_12 }{ $count }

journal.cli.sol.speakers.backfill.last.seen.pending.by.entity = { $line_break }按实体列出的待处理项：

journal.cli.sol.speakers.backfill.last.seen.rows.pending = 待处理行：{ $spacing_13 }{ $count }

journal.cli.sol.speakers.backfill.last.seen.rows.written = 已写入行：{ $spacing_13 }{ $count }

journal.cli.sol.speakers.backfill.last.seen.speaker.label.files.read = 已读取说话人标签文件：{ $count }

journal.cli.sol.speakers.backfill.last.seen.voiceprint.rows.scanned = 已扫描声纹行：{ $spacing_2 }{ $count }

journal.cli.sol.speakers.backfill.note.backfill.operation.has.immutable = 注意：回填操作 { $id } 带有不可变的选项。{ $line_break }要用兼容的设置继续，试试：{ $line_break }{ $spacing_2 }{ $command } { $option_operation_id } { $id } { $option_commit }{ $line_break }

journal.cli.sol.speakers.backfill.operation.id = 操作 ID：{ $spacing_14 }{ $op_id }

journal.cli.sol.speakers.backfill.pending.count = 待处理数量：{ $spacing_13 }{ $count }

journal.cli.sol.speakers.backfill.protected.skipped = 受保护（已跳过）：{ $spacing_7 }{ $count }

journal.cli.sol.speakers.backfill.selected.for.backfill = 已选入回填：{ $spacing_5 }{ $count }

journal.cli.sol.speakers.backfill.starting.speaker.attribution.backfill = 正在回填说话人归属…

journal.cli.sol.speakers.backfill.status = 状态：{ $spacing_20 }{ $status }

journal.cli.sol.speakers.backfill.total.planned.count = 计划合计数量：{ $spacing_7 }{ $count }

journal.cli.sol.speakers.backfill.total.segments.scanned = 已扫描段合计：{ $spacing_4 }{ $count }

journal.cli.sol.speakers.bootstrap.bootstrapping.voiceprints.from.single.speaker = 正在从单说话人段初始化声纹…

journal.cli.sol.speakers.bootstrap.stats.embeddings.saved = 已保存嵌入向量：{ $count }

journal.cli.sol.speakers.bootstrap.stats.embeddings.skipped.duplicate = 已跳过嵌入向量（重复）：{ $count }

journal.cli.sol.speakers.bootstrap.stats.embeddings.skipped.owner = 已跳过嵌入向量（拥有者）：{ $count }

journal.cli.sol.speakers.bootstrap.stats.entities.created = 已创建实体：{ $count }

journal.cli.sol.speakers.bootstrap.stats.segments.scanned = 已扫描段：{ $count }

journal.cli.sol.speakers.bootstrap.stats.single.speaker.segments = 单说话人段：{ $count }

journal.cli.sol.speakers.bootstrap.stats.top.speakers.by.embedding.count = 嵌入向量数量最多的说话人：

journal.cli.sol.speakers.bootstrap.stats.unique.speakers = 不同的说话人数：{ $count }

journal.cli.sol.speakers.build.from.tags.guidance = 指导：{ $guidance }

journal.cli.sol.speakers.build.from.tags.manual.tags = 手动标签：{ $tags }

journal.cli.sol.speakers.build.from.tags.next.step = 下一步：{ $step }

journal.cli.sol.speakers.build.from.tags.observed = 已观察到：{ $observed }

journal.cli.sol.speakers.build.from.tags.owner.centroid.already.confirmed = 拥有者质心已确认。

journal.cli.sol.speakers.build.from.tags.owner.centroid.confirmed.from.manual = 拥有者质心已根据手动标签确认 (principal: { $principal }, cluster_size: { $cluster_size })

journal.cli.sol.speakers.build.from.tags.owner.manual.tags.are.not = 拥有者的手动标签还没准备好。

journal.cli.sol.speakers.build.from.tags.reason = 原因：{ $reason }

journal.cli.sol.speakers.build.from.tags.threshold = 阈值：{ $threshold }

journal.cli.sol.speakers.confirm.owner.review.error.owner.voice.candidates.must = 错误：拥有者声音候选必须在浏览器中确认。{ $line_break }在 { $review_entry } 查看并确认

journal.cli.sol.speakers.correct.line.corrected = 已更正 { $day }/{ $stream_layout }/{ $stream }/{ $segment } #{ $sentence_id }：{ $new_speaker }

journal.cli.sol.speakers.day.segments.showing.of.segments.limit = { $quantity ->
    *[other] 显示 { $shown } 段，共 { $total } 段（上限 { $limit }）
}

journal.cli.sol.speakers.discover.cluster.samples.across.segments = { $quantity ->
    *[other] { $segments_quantity ->
        *[other] { $spacing_2 }聚类 { $cluster }：{ $samples } 个样本，跨 { $segments } 段
    }
}

journal.cli.sol.speakers.discover.found.unknown.speaker.cluster.s = { $quantity ->
    *[other] 找到 { $clusters } 个未知说话人聚类：{ $line_break }
}

journal.cli.sol.speakers.discover.no.recurring.unknown.speakers.found = 未找到反复出现的未知说话人。

journal.cli.sol.speakers.discover.sid = { $spacing_4 }- { $day }/{ $stream }/{ $segment } sid={ $sentence_id }: { $text }

journal.cli.sol.speakers.discovery.error.try.again = 重试

journal.cli.sol.speakers.discovery.warnings.warning = 警告：{ $reason_code }: { $message }

journal.cli.sol.speakers.discovery.warnings.warning.count = 警告：{ $reason_code }: { $message } count={ $count }

journal.cli.sol.speakers.errors.errors = { $line_break }错误（{ $count }）：

journal.cli.sol.speakers.follow.backfill.backfill.in.progress.status.completed = 回填正在进行：status={ $status_kind }, completed={ $completed }/{ $total }, pending={ $pending }

journal.cli.sol.speakers.follow.backfill.backfill.not.completed.status.to = { $line_break }回填未完成（状态：{ $status_kind }）。{ $line_break }要查看状态：{ $line_break }{ $spacing_2 }{ $command_1 } { $operation_id }{ $line_break }要继续：{ $line_break }{ $spacing_2 }{ $command } { $operation_id }{ $line_break }

journal.cli.sol.speakers.follow.repair.start.repair.in.progress.segments.repaired = 修复正在进行，目前已修复段：{ $count }

journal.cli.sol.speakers.follow.repair.start.repair.running = 修复正在运行：{ $operation_id }

journal.cli.sol.speakers.identify.error.inspect.operations.with.solstone.call = 查看操作：{ $command }

journal.cli.sol.speakers.identify.error.inspect.this.operation.with.solstone = 查看此操作：{ $command } { $operation_id }

journal.cli.sol.speakers.identify.error.retry.with.the.same.request = 用同一个 { $option_request_id } { $request_id } 重试。

journal.cli.sol.speakers.identify.name.required.usage = Usage: { $command } { $syntax }{ $line_break }试试 '{ $help_command }' 查看帮助。{ $line_break }{ $box_left } 错误 ─{ $box_top }{ $line_break }{ $box_edge } 无效值：必须提供 name 或 { $entity_option }          { $box_padding }{ $box_edge }{ $line_break }{ $box_bottom }{ $line_break }

journal.cli.sol.speakers.parse.stream.layout.option.error.invalid.value.for.stream = 错误：{ $option_stream_layout } 的值无效

journal.cli.sol.speakers.presence.candidate.meeting.unvoiced.screen.meeting.days.voice.no = { $spacing_2 }{ $name } ({ $entity }): screen={ $first_count }, meeting_days={ $second_count }, voice=no

journal.cli.sol.speakers.presence.candidate.meeting.voiced.screen.meeting.days.voice.yes = { $spacing_2 }{ $name } ({ $entity }): screen={ $first_count }, meeting_days={ $second_count }, voice=yes

journal.cli.sol.speakers.presence.candidate.mention.unvoiced.setting.speakers.voice.no = { $spacing_2 }{ $name } ({ $entity }): setting={ $first_count }, speakers={ $second_count }, voice=no

journal.cli.sol.speakers.presence.candidate.mention.voiced.setting.speakers.voice.yes = { $spacing_2 }{ $name } ({ $entity }): setting={ $first_count }, speakers={ $second_count }, voice=yes

journal.cli.sol.speakers.presence.cluster.statements.segments.conversations = { $quantity ->
    *[other] { $segments_quantity ->
        *[other] { $conversations_quantity ->
            *[other] 聚类 { $cluster }：{ $statements } 条发言、{ $segments } 段、{ $conversations } 个对话
}
}
}

journal.cli.sol.speakers.presence.cluster.was.not.found.run = 未找到聚类 { $cluster_id }。{ $line_break }运行 '{ $command }' 来生成有效的聚类 id。{ $line_break }

journal.cli.sol.speakers.presence.co.presence = { $line_break }共同在场：

journal.cli.sol.speakers.presence.evidence.complete = 证据：完整

journal.cli.sol.speakers.presence.evidence.gap.s = { $quantity ->
    *[other] 证据：{ $gaps } 段缺失
}

journal.cli.sol.speakers.presence.mentions = { $line_break }提及：

journal.cli.sol.speakers.presence.no.candidate.entities.found = 未找到候选实体。

journal.cli.sol.speakers.propagate.applied.applied.statements.in.segments = { $quantity ->
    *[other] { $segment_count_quantity ->
        *[other] 已将更正应用到 { $segment_count } 段中的 { $statement_count } 条发言
}
}

journal.cli.sol.speakers.propagate.errors = { $line_break }错误：

journal.cli.sol.speakers.propagate.nothing.else.would.change = 没有其他内容会改变。

journal.cli.sol.speakers.propagate.reverse.with.solstone.call.commit = 撤销：{ $command } { $operation } { $old_speaker } { $new_speaker } { $option_commit }

journal.cli.sol.speakers.propagate.would.change.would.change.statements.in.segments = { $quantity ->
    *[other] { $segment_count_quantity ->
        *[other] 将更正 { $segment_count } 段中 { $statement_count } 条发言的说话人归属
}
}

journal.cli.sol.speakers.rebuild.owner.guidance = 指导：{ $step }

journal.cli.sol.speakers.rebuild.owner.next.step = 下一步：{ $next_step }

journal.cli.sol.speakers.rebuild.owner.override.applied.true = 已应用改写：true

journal.cli.sol.speakers.rebuild.owner.owner.centroid.rebuild.did.not = 拥有者质心重建没有写入。

journal.cli.sol.speakers.rebuild.owner.owner.centroid.rebuilt.principal.cluster = 已重建拥有者质心 (principal: { $principal }, cluster_size: { $cluster_size })

journal.cli.sol.speakers.rebuild.owner.owner.centroid.unchanged.evidence.already = 拥有者质心未变；证据已经吻合。

journal.cli.sol.speakers.reject.owner.error.version.is.required = 错误：必须提供 { $option_version }。

journal.cli.sol.speakers.repair.check.status.advice.to.check.status.solstone.call = { $line_break }要查看状态：{ $line_break }{ $spacing_2 }{ $command } { $operation_id }{ $line_break }

journal.cli.sol.speakers.repair.dry.run.complete = 完成：{ $spacing_2 }{ $complete }

journal.cli.sol.speakers.repair.dry.run.entities.with.voiceprints.to.remove = { $line_break }有待移除声纹的实体：{ $entities }

journal.cli.sol.speakers.repair.dry.run.gaps.detected = { $line_break }检测到缺失（{ $gaps }）：

journal.cli.sol.speakers.repair.dry.run.mode.dry.run = 模式：{ $spacing_6 }试运行

journal.cli.sol.speakers.repair.dry.run.rows = { $quantity ->
    *[other] { $spacing_2 }- { $id }（{ $rows } 行）
}

journal.cli.sol.speakers.repair.dry.run.segments.to.repair = { $line_break }待修复段：{ $segments }

journal.cli.sol.speakers.repair.in.progress.status.advice = { $line_break }修复可能仍在 journal 中运行。不要再启动一次。{ $line_break }要查看状态：{ $line_break }{ $spacing_2 }{ $command } { $operation_id }{ $line_break }

journal.cli.sol.speakers.repair.refused.run.again = 解决之后，再次运行修复。

journal.cli.sol.speakers.repair.starting.speaker.contamination.repair = 正在修复说话人数据污染…

journal.cli.sol.speakers.repair.status.clean = 无污染：{ $spacing_5 }{ $clean }

journal.cli.sol.speakers.repair.status.last.failure = 上次失败：{ $stage }（{ $code }）

journal.cli.sol.speakers.repair.status.left.older.transcript = { $quantity ->
   *[other] 保持原样：{ $count } 段，其中你对说话人的回答属于较早的转写
    }

journal.cli.sol.speakers.repair.status.left.recording.unusable = { $quantity ->
   *[other] 保持原样：{ $count } 段，其中有文件或先前认定某个姓名指的是谁的选择无法使用
    }

journal.cli.sol.speakers.repair.status.left.rerun = 再次修复也不会改变这些。你的 journal 的日志列出了每一项及原因。

journal.cli.sol.speakers.repair.status.left.samples.unusable = { $quantity ->
   *[other] 保持原样：{ $count } 个声纹文件，修复无法编辑
    }

journal.cli.sol.speakers.repair.status.segments.repaired = 已修复段：{ $count }

journal.cli.sol.speakers.repair.status.status = 状态：{ $spacing_4 }{ $status }

journal.cli.sol.speakers.repair.stopped.advice.to.resume.solstone.call.speakers = { $line_break }要继续：{ $line_break }{ $spacing_2 }{ $command } { $operation_id }{ $line_break }

journal.cli.sol.speakers.report.only = 仅报告：加上 { $option_commit } 才会写入。{ $line_break }

journal.cli.sol.speakers.resolve.names.ambiguous = { $line_break }有歧义（{ $count }）：

journal.cli.sol.speakers.resolve.names.auto.merged = { $line_break }已自动合并（{ $count }）：

journal.cli.sol.speakers.resolve.names.entities.with.voiceprints = 有声纹的实体：{ $count }

journal.cli.sol.speakers.resolve.names.high.similarity.pairs = 高度相似的配对数：{ $count }

journal.cli.sol.speakers.resolve.names.kept.separate = { $line_break }已跳过，因为你选择保持分开（{ $count }）：

journal.cli.sol.speakers.resolve.names.merging.name.variants.can.t = 合并名称变体后无法撤销。先不带 { $option_commit } 查看报告，等拥有者同意后，再带 { $option_commit } { $option_yes } 运行。

journal.cli.sol.speakers.resolve.names.pairs.compared = 已比较的配对数：{ $count }

journal.cli.sol.speakers.resolve.names.resolving.speaker.name.variants = 正在解析说话人名称变体…

journal.cli.sol.speakers.seed.from.imports.seeding.voiceprints.from.import.segments = 正在从导入段初始化声纹…

journal.cli.sol.speakers.seed.from.imports.segments.with.speakers = 有说话人的段：{ $count }

journal.cli.sol.speakers.seed.from.imports.speakers.by.embedding.count = 按嵌入向量数量排列的说话人：

journal.cli.sol.speakers.seed.from.imports.unmatched.speakers = { $line_break }未匹配的说话人（{ $count }）：

journal.cli.sol.speakers.sentences.sentences.for = { $day }/{ $stream }/{ $segment }/{ $source } 的句子：

journal.cli.sol.speakers.tag.owner.owner.sentence.already.tagged = 拥有者句子已打标签：{ $day }/{ $stream_layout }/{ $stream }/{ $segment } #{ $sentence_id }

journal.cli.sol.speakers.tag.owner.tagged.owner.sentence = 已打标签的拥有者句子：{ $day }/{ $stream_layout }/{ $stream }/{ $segment } #{ $sentence_id }

journal.cli.sol.speakers.tag.owner.voice.saved.updating = 你的声音已保存。你的 journal 正在重新标记所有月份里的过去对话。

journal.cli.sol.speakers.tag.owner.voice.saved.waiting = 你的声音已保存。过去的对话会在一天内更新。

journal.cli.sol.speakers.tag.owner.voice.unsaved = 你的声音还没有保存。运行 { $command } 查看原因。

journal.cli.sol.speakers.wipe.couldn.t.erase.now.it = 现在无法抹掉；仍保留在回收站中

journal.cli.sol.speakers.wipe.erase.needs.commit = { $option_erase } 需要 { $option_commit }

journal.cli.sol.speakers.wipe.erased.erased = 已抹掉

journal.cli.sol.speakers.wipe.files.b = { $quantity ->
    *[other] { $label }：{ $files } 个文件（{ $bytes } B）
}

journal.cli.sol.speakers.wipe.in.the.trash = 在回收站中

journal.cli.sol.speakers.wipe.in.the.trash.erases = 在回收站中；将于 { $day } 抹掉

journal.cli.sol.speakers.wipe.total.files.b = { $quantity ->
    *[other] 合计{ $spacing_14 }：{ $files } 个文件（{ $bytes } B）
}

journal.cli.sol.unsupported = 不支持的原生 { $solstone_name } 命令。

journal.cli.sol.update.argument.automatic.conflict = { $automatic_flag } 和 { $unattended_flag } 只能与 { $json_flag } 一起使用

journal.cli.sol.update.argument.automatic.missing = { $automatic_flag } 需要 { $automatic_values }

journal.cli.sol.update.argument.automatic.value = { $automatic_flag } 接受 { $automatic_values }，而不是“{ $value }”

journal.cli.sol.update.argument.lane.missing = { $lane_flag } 需要一个值

journal.cli.sol.update.argument.lane.utf8 = { $lane_flag } 必须是有效的 { $encoding }

journal.cli.sol.update.argument.lane.value = 无效的发布途径“{ $lane }”；选择 { $lane_values }

journal.cli.sol.update.argument.mode.conflict.v2 = 只选 { $check_flag }、{ $hold_flag } 或 { $unhold_flag } 之一

journal.cli.sol.update.argument.unknown = 无法识别的旗标：{ $flag }

journal.cli.sol.update.argument.utf8 = 参数必须是有效的 { $encoding }

journal.cli.sol.update.argument.version.conflict = { $version_flag } 不能与 { $check_flag }、{ $hold_flag } 或 { $unhold_flag } 一起使用

journal.cli.sol.update.argument.version.format = 无效的版本格式“{ $version }”；必须是 { $version_format } 或 { $revision_format }

journal.cli.sol.update.argument.version.missing = { $version_flag } 需要一个值

journal.cli.sol.update.argument.version.numeric = 无效的版本格式“{ $version }”；各部分必须是数字

journal.cli.sol.update.argument.version.revision = “{ $version }”中的平台修订号无效；修订号必须是数字

journal.cli.sol.update.argument.version.utf8 = { $version_flag } 必须是有效的 { $encoding }

journal.cli.sol.update.argument.yes.conflict = { $yes_flag } 不能与 { $check_flag }、{ $hold_flag } 或 { $unhold_flag } 一起使用

journal.cli.sol.update.automatic.choice = 无法保存你的选择。

journal.cli.sol.update.automatic.home = 无法找到你的数据目录。

journal.cli.sol.update.automatic.ineligible = 此安装无法自行更新。自动更新适用于从 { $install_url } 安装的版本。

journal.cli.sol.update.automatic.ineligible.generic = 此安装无法自行更新。

journal.cli.sol.update.automatic.linux = { $automatic_command } 在 Linux 上可用。

journal.cli.sol.update.automatic.mixed = 如果只将 { $brand } 的一部分安装为系统软件包，就无法自动更新。要更新，请运行 { $update_command }。

journal.cli.sol.update.automatic.off = 自动更新已关闭。要更新，运行 { $update_command }。

journal.cli.sol.update.automatic.on = 自动更新已开启。你的 journal 从不会自行重启；新版本会在下次重启时启动。

journal.cli.sol.update.automatic.package.add = 从软件包安装。要通过系统的更新程序获取更新，添加 { $brand } 软件仓库：{ $package_url }

journal.cli.sol.update.automatic.prefix = 安装目录的名称无法写入服务文件。

journal.cli.sol.update.automatic.run = { $result ->
    [up-to-date] 自动更新：已是最新
    [installed] 自动更新：已安装新版本
    [off] 自动更新：自动更新已关闭
    [paused] 自动更新：两次尝试失败后已停止
    [held] 自动更新：更新已暂停
    [hold-unknown] 自动更新：无法读取更新暂停状态
    [offline] 自动更新：无法连接更新服务
    [metered] 自动更新：正在等待非按流量计费的连接
    [waiting-for-signed-installer] 自动更新：正在等待下一次发布
    [busy] 自动更新：另一个更新正在运行
    [not-eligible] 自动更新：此安装无法自行更新
    *[failed] 自动更新：更新没有成功（{ $code }）
}

journal.cli.sol.update.automatic.session = 无法设置每日更新检查。你的 systemd 用户会话可能没有在运行。

journal.cli.sol.update.automatic.status = { $choice ->
    [on] 自动更新：已开启
    [off] 自动更新：已关闭
    [unasked] 自动更新：尚未开启
    *[paused] 自动更新：两次尝试失败后已停止
}

journal.cli.sol.update.automatic.status.checked = { $choice ->
    [on] 自动更新：已开启 · 上次检查 { $date }
    [off] 自动更新：已关闭 · 上次检查 { $date }
    [unasked] 自动更新：尚未开启 · 上次检查 { $date }
    *[paused] 自动更新：两次尝试失败后已停止 · 上次检查 { $date }
}

journal.cli.sol.update.automatic.status.off.result = { $result ->
    [up-to-date] 自动更新：已关闭 · 已是最新
    [installed] 自动更新：已关闭 · 已安装新版本
    [off] 自动更新：已关闭 · 自动更新已关闭
    [paused] 自动更新：已关闭 · 两次尝试失败后已停止
    [held] 自动更新：已关闭 · 更新已暂停
    [hold-unknown] 自动更新：已关闭 · 无法读取更新暂停状态
    [offline] 自动更新：已关闭 · 无法连接更新服务
    [metered] 自动更新：已关闭 · 正在等待非按流量计费的连接
    [waiting-for-signed-installer] 自动更新：已关闭 · 正在等待下一次发布
    [busy] 自动更新：已关闭 · 另一个更新正在运行
    [not-eligible] 自动更新：已关闭 · 此安装无法自行更新
    *[failed] 自动更新：已关闭 · 更新没有成功（{ $code }）
}

journal.cli.sol.update.automatic.status.off.result.checked = { $result ->
    [up-to-date] 自动更新：已关闭 · 上次检查 { $date } · 已是最新
    [installed] 自动更新：已关闭 · 上次检查 { $date } · 已安装新版本
    [off] 自动更新：已关闭 · 上次检查 { $date } · 自动更新已关闭
    [paused] 自动更新：已关闭 · 上次检查 { $date } · 两次尝试失败后已停止
    [held] 自动更新：已关闭 · 上次检查 { $date } · 更新已暂停
    [hold-unknown] 自动更新：已关闭 · 上次检查 { $date } · 无法读取更新暂停状态
    [offline] 自动更新：已关闭 · 上次检查 { $date } · 无法连接更新服务
    [metered] 自动更新：已关闭 · 上次检查 { $date } · 正在等待非按流量计费的连接
    [waiting-for-signed-installer] 自动更新：已关闭 · 上次检查 { $date } · 正在等待下一次发布
    [busy] 自动更新：已关闭 · 上次检查 { $date } · 另一个更新正在运行
    [not-eligible] 自动更新：已关闭 · 上次检查 { $date } · 此安装无法自行更新
    *[failed] 自动更新：已关闭 · 上次检查 { $date } · 更新没有成功（{ $code }）
}

journal.cli.sol.update.automatic.status.on.result = { $result ->
    [up-to-date] 自动更新：已开启 · 已是最新
    [installed] 自动更新：已开启 · 已安装新版本
    [off] 自动更新：已开启 · 自动更新已关闭
    [paused] 自动更新：已开启 · 两次尝试失败后已停止
    [held] 自动更新：已开启 · 更新已暂停
    [hold-unknown] 自动更新：已开启 · 无法读取更新暂停状态
    [offline] 自动更新：已开启 · 无法连接更新服务
    [metered] 自动更新：已开启 · 正在等待非按流量计费的连接
    [waiting-for-signed-installer] 自动更新：已开启 · 正在等待下一次发布
    [busy] 自动更新：已开启 · 另一个更新正在运行
    [not-eligible] 自动更新：已开启 · 此安装无法自行更新
    *[failed] 自动更新：已开启 · 更新没有成功（{ $code }）
}

journal.cli.sol.update.automatic.status.on.result.checked = { $result ->
    [up-to-date] 自动更新：已开启 · 上次检查 { $date } · 已是最新
    [installed] 自动更新：已开启 · 上次检查 { $date } · 已安装新版本
    [off] 自动更新：已开启 · 上次检查 { $date } · 自动更新已关闭
    [paused] 自动更新：已开启 · 上次检查 { $date } · 两次尝试失败后已停止
    [held] 自动更新：已开启 · 上次检查 { $date } · 更新已暂停
    [hold-unknown] 自动更新：已开启 · 上次检查 { $date } · 无法读取更新暂停状态
    [offline] 自动更新：已开启 · 上次检查 { $date } · 无法连接更新服务
    [metered] 自动更新：已开启 · 上次检查 { $date } · 正在等待非按流量计费的连接
    [waiting-for-signed-installer] 自动更新：已开启 · 上次检查 { $date } · 正在等待下一次发布
    [busy] 自动更新：已开启 · 上次检查 { $date } · 另一个更新正在运行
    [not-eligible] 自动更新：已开启 · 上次检查 { $date } · 此安装无法自行更新
    *[failed] 自动更新：已开启 · 上次检查 { $date } · 更新没有成功（{ $code }）
}

journal.cli.sol.update.automatic.status.paused.result = { $result ->
    [up-to-date] 自动更新：两次尝试失败后已停止 · 已是最新
    [installed] 自动更新：两次尝试失败后已停止 · 已安装新版本
    [off] 自动更新：两次尝试失败后已停止 · 自动更新已关闭
    [paused] 自动更新：两次尝试失败后已停止 · 两次尝试失败后已停止
    [held] 自动更新：两次尝试失败后已停止 · 更新已暂停
    [hold-unknown] 自动更新：两次尝试失败后已停止 · 无法读取更新暂停状态
    [offline] 自动更新：两次尝试失败后已停止 · 无法连接更新服务
    [metered] 自动更新：两次尝试失败后已停止 · 正在等待非按流量计费的连接
    [waiting-for-signed-installer] 自动更新：两次尝试失败后已停止 · 正在等待下一次发布
    [busy] 自动更新：两次尝试失败后已停止 · 另一个更新正在运行
    [not-eligible] 自动更新：两次尝试失败后已停止 · 此安装无法自行更新
    *[failed] 自动更新：两次尝试失败后已停止 · 更新没有成功（{ $code }）
}

journal.cli.sol.update.automatic.status.paused.result.checked = { $result ->
    [up-to-date] 自动更新：两次尝试失败后已停止 · 上次检查 { $date } · 已是最新
    [installed] 自动更新：两次尝试失败后已停止 · 上次检查 { $date } · 已安装新版本
    [off] 自动更新：两次尝试失败后已停止 · 上次检查 { $date } · 自动更新已关闭
    [paused] 自动更新：两次尝试失败后已停止 · 上次检查 { $date } · 两次尝试失败后已停止
    [held] 自动更新：两次尝试失败后已停止 · 上次检查 { $date } · 更新已暂停
    [hold-unknown] 自动更新：两次尝试失败后已停止 · 上次检查 { $date } · 无法读取更新暂停状态
    [offline] 自动更新：两次尝试失败后已停止 · 上次检查 { $date } · 无法连接更新服务
    [metered] 自动更新：两次尝试失败后已停止 · 上次检查 { $date } · 正在等待非按流量计费的连接
    [waiting-for-signed-installer] 自动更新：两次尝试失败后已停止 · 上次检查 { $date } · 正在等待下一次发布
    [busy] 自动更新：两次尝试失败后已停止 · 上次检查 { $date } · 另一个更新正在运行
    [not-eligible] 自动更新：两次尝试失败后已停止 · 上次检查 { $date } · 此安装无法自行更新
    *[failed] 自动更新：两次尝试失败后已停止 · 上次检查 { $date } · 更新没有成功（{ $code }）
}

journal.cli.sol.update.automatic.status.unasked.result = { $result ->
    [up-to-date] 自动更新：尚未开启 · 已是最新
    [installed] 自动更新：尚未开启 · 已安装新版本
    [off] 自动更新：尚未开启 · 自动更新已关闭
    [paused] 自动更新：尚未开启 · 两次尝试失败后已停止
    [held] 自动更新：尚未开启 · 更新已暂停
    [hold-unknown] 自动更新：尚未开启 · 无法读取更新暂停状态
    [offline] 自动更新：尚未开启 · 无法连接更新服务
    [metered] 自动更新：尚未开启 · 正在等待非按流量计费的连接
    [waiting-for-signed-installer] 自动更新：尚未开启 · 正在等待下一次发布
    [busy] 自动更新：尚未开启 · 另一个更新正在运行
    [not-eligible] 自动更新：尚未开启 · 此安装无法自行更新
    *[failed] 自动更新：尚未开启 · 更新没有成功（{ $code }）
}

journal.cli.sol.update.automatic.status.unasked.result.checked = { $result ->
    [up-to-date] 自动更新：尚未开启 · 上次检查 { $date } · 已是最新
    [installed] 自动更新：尚未开启 · 上次检查 { $date } · 已安装新版本
    [off] 自动更新：尚未开启 · 上次检查 { $date } · 自动更新已关闭
    [paused] 自动更新：尚未开启 · 上次检查 { $date } · 两次尝试失败后已停止
    [held] 自动更新：尚未开启 · 上次检查 { $date } · 更新已暂停
    [hold-unknown] 自动更新：尚未开启 · 上次检查 { $date } · 无法读取更新暂停状态
    [offline] 自动更新：尚未开启 · 上次检查 { $date } · 无法连接更新服务
    [metered] 自动更新：尚未开启 · 上次检查 { $date } · 正在等待非按流量计费的连接
    [waiting-for-signed-installer] 自动更新：尚未开启 · 上次检查 { $date } · 正在等待下一次发布
    [busy] 自动更新：尚未开启 · 上次检查 { $date } · 另一个更新正在运行
    [not-eligible] 自动更新：尚未开启 · 上次检查 { $date } · 此安装无法自行更新
    *[failed] 自动更新：尚未开启 · 上次检查 { $date } · 更新没有成功（{ $code }）
}

journal.cli.sol.update.catalogue.download = 无法获取发布清单。

journal.cli.sol.update.catalogue.key = 此构建中的发布密钥无法读取。

journal.cli.sol.update.catalogue.lane = 未知发布途径：{ $lane }

journal.cli.sol.update.catalogue.latest = 最新发布标记的格式错误。

journal.cli.sol.update.catalogue.pin = 发布清单指定了另一个发布密钥。

journal.cli.sol.update.catalogue.release = 发布清单与所请求的发布版本不符。

journal.cli.sol.update.catalogue.schema.bad.catalogue.revision = 发布清单无效：修订号错误。

journal.cli.sol.update.catalogue.schema.bad.desktop.version = 发布清单无效：桌面版本错误。

journal.cli.sol.update.catalogue.schema.bad.installer = 发布清单无效：安装程序错误。

journal.cli.sol.update.catalogue.schema.bad.version = 发布清单无效：版本错误。

journal.cli.sol.update.catalogue.schema.installer.in.an.unsupported.schema = 发布清单无效：安装程序使用不受支持的结构定义。

journal.cli.sol.update.catalogue.schema.key.id = 发布清单无效：密钥标识无效。

journal.cli.sol.update.catalogue.schema.no.journal.version = 发布清单无效：没有 journal 版本。

journal.cli.sol.update.catalogue.schema.no.version = 发布清单无效：没有版本。

journal.cli.sol.update.catalogue.schema.not.json = 发布清单无效：不是 JSON。

journal.cli.sol.update.catalogue.schema.unsupported.protocol = 发布清单无效：不支持的协议。

journal.cli.sol.update.catalogue.schema.unsupported.schema = 发布清单无效：不支持的结构定义。

journal.cli.sol.update.catalogue.signature = 发布清单未通过签名检查。

journal.cli.sol.update.catalogue.version = 请求的平台版本无效。

journal.cli.sol.update.help.v2 = usage: { $syntax }{ $line_break }{ $line_break }更新你已安装的 { $brand } journal 和应用。{ $line_break }{ $line_break }选项：{ $line_break }{ $indent_2 }{ $check_option }{ $gap_6 }检查是否有可用更新，而不改动任何内容{ $line_break }{ $indent_2 }{ $json_option }{ $gap_7 }以 JSON 格式输出结果{ $line_break }{ $indent_2 }{ $lane_option }{ $gap_7 }使用的发布途径（{ $lane_values }）{ $line_break }{ $indent_2 }{ $version_option }{ $gap_4 }要安装的指定目标版本{ $line_break }{ $indent_2 }{ $hold_option }{ $gap_7 }暂停更新，使后续更新不会安装它们{ $line_break }{ $indent_2 }{ $unhold_option }{ $gap_5 }解除更新暂停{ $line_break }{ $indent_2 }{ $yes_option }{ $gap_8 }自动同意无人值守更新提示{ $line_break }{ $indent_2 }{ $automatic_option }{ $gap_2 }{ $automatic_values }：你的 journal 是否每天自动更新{ $line_break }{ $indent_2 }{ $help_option }{ $gap_7 }显示此帮助信息

journal.cli.sol.update.receipt.claimed.twice = 组件 { $component } 被目录树回执和软件包回执同时认领

journal.cli.sol.update.receipt.duplicate.roles = journal 组件和 cli 组件都已写入

journal.cli.sol.update.receipt.incomplete = 安装回执不完整或不支持。用原来的安装程序恢复它。

journal.cli.sol.update.receipt.key.duplicate = 重复的键 { $key }

journal.cli.sol.update.receipt.key.outside = 键在配置段之外

journal.cli.sol.update.receipt.line.invalid = 格式错误的行：{ $line }

journal.cli.sol.update.receipt.line.pair = 不是 key=value

journal.cli.sol.update.receipt.native.file = 原生 { $receipt_file } 不是普通文件

journal.cli.sol.update.receipt.native.malformed = 原生 { $receipt_file } 格式错误：{ $detail }

journal.cli.sol.update.receipt.native.route = 原生回执途径必须为 tree

journal.cli.sol.update.receipt.native.schema = 原生回执 { $schema_field } 必须为 1

journal.cli.sol.update.receipt.native.version = 已安装版本与回执 { $journal_field } 不符

journal.cli.sol.update.receipt.package.file = 软件包 { $config_file } 不是普通文件

journal.cli.sol.update.receipt.package.malformed = 软件包 { $config_file } 格式错误：{ $detail }

journal.cli.sol.update.receipt.section.duplicate = 重复的配置段 [{ $section }]

journal.cli.sol.update.receipt.section.key.duplicate = 重复的键 { $key }，位于配置段 [{ $section }]

journal.cli.sol.update.receipt.section.unclosed = 配置段标题未闭合

journal.cli.sol.update.receipt.section.unknown = { $config_file } 中有无法识别的配置段：{ $section }

journal.cli.sol.update.receipt.unrecorded = 这个 journal 是从软件包安装的，没有用 { $brand } 安装程序，所以 { $update_command } 还不能更新它。运行一次 { $install_command }。它会把已安装文件与已签名的发行版本核对，之后 { $update_command } 会更新它。

journal.cli.sol.update.receipt.user.file = 用户级 { $config_file } 不是普通文件

journal.cli.sol.update.receipt.user.malformed = 用户级 { $config_file } 格式错误：{ $detail }

journal.cli.sol.update.report.available = 有可用更新。

journal.cli.sol.update.report.available.package.add = 有可用更新。从软件包安装。要通过系统的更新程序获取更新，添加 { $brand } 软件仓库：{ $package_url }

journal.cli.sol.update.report.available.package.configured = 有可用更新。从软件包安装。更新经由系统的更新程序进行。

journal.cli.sol.update.report.catalogue.invalid = 所选发布的元数据无效。

journal.cli.sol.update.report.checkout = 这份副本来自 Git 检出的源码。安装已发布的 journal 才能更新。

journal.cli.sol.update.report.current = 你的 journal 已是最新。

journal.cli.sol.update.report.current.package.add = 你的 journal 已是最新。从软件包安装。要通过系统的更新程序获取更新，添加 { $brand } 软件仓库：{ $package_url }

journal.cli.sol.update.report.current.package.configured = 你的 journal 已是最新。从软件包安装。更新经由系统的更新程序进行。

journal.cli.sol.update.report.held = 更新已暂停。运行 { $unhold_command } 以解除暂停。

journal.cli.sol.update.report.hold.changed = 无法读取更新暂停状态。没有改动。

journal.cli.sol.update.report.hold.off = 更新已不再暂停。

journal.cli.sol.update.report.hold.on = 更新已暂停。

journal.cli.sol.update.report.hold.save = 无法保存更新暂停状态。检查你的数据目录权限。

journal.cli.sol.update.report.hold.unreadable = 无法读取更新暂停状态。

journal.cli.sol.update.report.install.directory = 无法识别安装目录。

journal.cli.sol.update.report.installer.arguments = 安装程序参数无效。

journal.cli.sol.update.report.installer.failed = 安装未成功。用原来的安装程序恢复此安装。

journal.cli.sol.update.report.installer.fetch = 无法获取安装程序。

journal.cli.sol.update.report.installer.run = 无法运行安装程序。

journal.cli.sol.update.report.installer.tookover = 已更新你的 journal。现在它用 { $brand } 安装程序就地更新。

journal.cli.sol.update.report.installer.updated = 已更新你的 journal。

journal.cli.sol.update.report.linux = { $update_command } 在 Linux 上可用。

journal.cli.sol.update.report.mode = 此模式不是更新。

journal.cli.sol.update.report.owner.unknown = 无法识别这份 { $brand } 是如何安装的。用安装它的安装程序来更新。

journal.cli.sol.update.report.unknown = 更新状态未知。

journal.cli.sol.update.summary.failure = { $code }: { $message }

journal.cli.sol.update.summary.hold.held = 暂停：已暂停

journal.cli.sol.update.summary.hold.unheld = 暂停：未暂停

journal.cli.sol.update.summary.hold.unknown = 暂停：未知

journal.cli.sol.update.summary.journal = journal：{ $value }

journal.cli.sol.update.summary.lane = 发布途径：{ $value }

journal.cli.sol.update.summary.platform = 平台：{ $value }

journal.cli.sol.update.summary.route = 途径：{ $value }

journal.cli.sol.update.summary.target = 可用：{ $available }（journal { $journal }）

journal.cli.sol.usage = 用法：{ $syntax }

journal.cli.sol.link.join.code.insecure = 此链接的中继地址未使用 HTTPS。从你的 journal 获取新的配对链接。

journal.cli.sol.link.join.scope = { $join } 和 { $confirm } 仅使用较旧的连接。使用来自你的 journal 的旧版应用配对链接。
journal.cli.journal.init.help.v2 = usage: { $cmd_flow }{ $line_break }       { $cmd_sub }{ $line_break }{ $line_break }不用打开浏览器，直接在终端设置一个新 journal。{ $line_break }{ $line_break }子命令：{ $line_break }  { $sub_status }    显示当前设置进度、名字和标记{ $line_break }  { $sub_name }      保存你的 journal 对你的称呼{ $line_break }  { $sub_mark }      显示或重新生成一个标记提议{ $line_break }  { $sub_lock }      永久锁定标记提议{ $line_break }  { $sub_thinking }  保存思考选择（{ $choices }）{ $line_break }  { $sub_finalize }  完成设置（可选 { $flag_name }、{ $flag_tz }）{ $line_break }{ $line_break }思考选择：{ $line_break }  { $tok_local }         在这台电脑上运行模型{ $line_break }  { $tok_byo }           使用你自己的模型{ $line_break }  { $tok_conf }  使用 confidential processing{ $line_break }  { $tok_later }         稍后选择{ $line_break }{ $line_break }选项：{ $line_break }  { $flag_name }          设置你的 journal 对你的称呼{ $line_break }  { $flag_accept }      锁定当前或新生成的标记提议{ $line_break }  { $flag_prop }  锁定指定的提议 ID{ $line_break }  { $flag_think }     选择思考方式（{ $choices }）{ $line_break }  { $flag_tz }     设置 IANA 时区名称{ $line_break }  { $flag_json }             打印机器可读输出
journal.cli.journal.init.name.error.invalid = 用纯文本输入你的名字。
journal.cli.journal.init.name.error.path = 输入名字，不要输入文件路径。
journal.cli.journal.init.name.error.placeholder = 输入你日常使用的名字，不要输入通用标签。你的 journal 用它来区分你和他人。
journal.cli.journal.init.name.error.required = 输入你希望你的 journal 使用的名字。
journal.cli.journal.init.name.saved = 已保存名字：{ $name }
journal.cli.journal.init.noninteractive.name = 尚未确认名字。先传入 { $flag } 或运行 { $cmd }。
journal.cli.journal.init.prompt.name.default = 你的名字 [{ $default }]（按回车保留）：
journal.cli.journal.init.prompt.name.required = 你的名字（名或常用称呼）：
journal.cli.journal.init.status.name.confirmed = 名字：{ $name }
journal.cli.journal.init.status.name.suggested = 名字：尚未确认（建议：{ $name }）
journal.cli.journal.init.status.name.unset = 名字：尚未设置
journal.cli.journal.init.usage.missing.name = 在 { $cmd } 后传入一个名字（例如：{ $example }）。
journal.cli.sol.help.command.link.open = 在浏览器中打开已提供服务的 journal
journal.cli.sol.link.open.error = { $solstone_link_open }: 错误：{ $error }{ $line_break }
journal.cli.sol.link.open.failed = 无法从 { $solstone_link_serve } 获取浏览器链接。重试。{ $line_break }
journal.cli.sol.link.open.help = usage: { $solstone_link_open_usage }{ $line_break }{ $line_break }在浏览器中打开你已提供服务的 journal。{ $line_break }{ $line_break }位置参数：{ $line_break }{ $path_arg }{ $space_13 }要打开的页面（默认：{ $slash }）{ $line_break }{ $line_break }选项：{ $line_break }{ $h_help }{ $space_5 }显示此帮助信息并退出{ $line_break }{ $label_label }{ $space_2 }链接包标签（默认使用唯一已配对的链接）{ $line_break }
journal.cli.sol.link.open.manual = 在 30 秒内用浏览器打开此链接。此链接仅可使用一次：{ $line_break }{ $url }{ $line_break }
journal.cli.sol.link.open.manual.open = 用浏览器打开此链接：{ $line_break }{ $url }{ $line_break }
journal.cli.sol.link.open.old.serve = 此链接正由较旧版本提供服务。重启 { $solstone_link_serve } 后重试。{ $line_break }
journal.cli.sol.link.open.opened = 已在浏览器中打开你的 journal。{ $line_break }
journal.cli.sol.link.open.path.invalid = { $path } 必须以 { $slash } 开头
journal.cli.sol.link.open.stopped = 此链接当前未在提供服务。先用 { $solstone_link_serve } 启动，再重试。{ $line_break }
journal.cli.sol.link.open.unverified = 无法确认你的账户正在为此链接提供服务，因此未请求浏览器链接。{ $line_break }
journal.cli.sol.link.open.usage.error = usage: { $solstone_link_open_usage }{ $line_break }{ $solstone_link_open }: 错误：{ $error }{ $line_break }
journal.cli.sol.link.serve.endpoint.failed = 无法为此链接创建私有端点，因此 { $solstone_link_serve } 未启动。过一会儿再试。
journal.cli.sol.link.serve.endpoint.in.use = 此链接已有另一个 { $solstone_link_serve } 正在运行。停止它后重试。
journal.cli.sol.link.serve.help.access = usage: { $solstone_link_serve_h_label_la }{ $line_break }{ $relay_url_relay_url_direct_rel }{ $open_usage }{ $line_break }{ $line_break }选项：{ $line_break }{ $h_help }{ $space_12 }显示此帮助信息并退出{ $line_break }{ $label_label }{ $space_9 }链接包标签{ $line_break }{ $port_port }{ $space_11 }用于提供服务的回环端口（默认：5015）{ $line_break }{ $relay_url_relay_url }{ $line_break }{ $space_24 }覆盖中继 { $url }{ $line_break }{ $direct }{ $space_14 }仅限直连：通过直接连接连上 journal，{ $line_break }{ $space_24 }绝不使用中继。当你的 journal 可直接{ $line_break }{ $space_24 }连上（同一网络/VPN）时使用，以避免{ $line_break }{ $space_24 }依赖中继。{ $line_break }{ $relay_only }{ $space_10 }仅限中继：通过中继连上 journal，{ $line_break }{ $space_24 }绝不使用直接连接。当不得尝试直接连接时{ $line_break }{ $space_24 }使用，即使你的 journal 可以在本机{ $line_break }{ $space_24 }直接连上。{ $line_break }{ $open }{ $space_16 }开放访问：此电脑上的任何账户都可以{ $line_break }{ $space_24 }使用该端口。不加此选项时，{ $line_break }{ $space_24 }{ $solstone_link_serve } 仅响应你的账户：{ $line_break }{ $space_24 }{ $solstone } 命令通过私有端点访问，{ $line_break }{ $space_24 }浏览器通过 { $solstone_link_open } 访问。{ $line_break }
journal.cli.sol.link.serve.private = 此端口仅响应你的账户。要在浏览器中打开你的 journal，运行 { $solstone_link_open }。
journal.cli.sol.link.status.access.open = 访问权限：此电脑上的任何账户；私有端点位于 { $endpoint }{ $line_break }
journal.cli.sol.link.status.access.private = 访问权限：仅你的账户，位于 { $endpoint }{ $line_break }
journal.cli.sol.link.status.unverified = 状态：未验证：其私有端点上有东西，但无法确认是否属于你{ $line_break }

journal.cli.journal.recovery.retry.storage.needed = 这次恢复会从你自己的存储空间复制，但你的 journal 没有存储凭据。在浏览器中打开你的 journal 并输入这些凭据；或者把开始恢复时用的存储详细信息放进一个 JSON 文件（包含 `repository`、`backend` 和 `credentials`），再用 `--byo-credentials-file` 和该文件路径重新运行此命令。

journal.cli.journal.archive.stopped.try.again = 重试；如果再次停止，获取帮助。

journal.cli.sol.call.thinking.key.set = 已设置密钥

journal.cli.journal.help.overview.v3 = { $invocation } - 这台电脑上的 journal{ $line_break }{ $line_break }用法：{ $syntax }{ $line_break }{ $line_break }常用命令：{ $line_break }{ $common }{ $line_break }{ $line_break }本机与维护命令：{ $line_break }{ $local }{ $line_break }{ $line_break }服务与流水线命令：{ $line_break }{ $processes }{ $line_break }{ $line_break }选项：{ $line_break }{ $indent_2 }{ $help_option }{ $gap_4 }显示此帮助{ $line_break }{ $indent_2 }{ $version_option }{ $gap_1 }显示版本{ $line_break }{ $indent_2 }{ $verbose_option }{ $gap_1 }启用详细模式

journal.cli.journal.facet.retire.trashed = '{ $name }' 在回收站里；在设置里恢复它，或者先抹掉它，再让这个名称退役

journal.cli.sol.import.host.guidance.v2 = 不支持 `{ $auto } { $guidance }`。改用 `{ $timestamp }`。

journal.cli.sol.journal.retention.older = 正在运行的 journal 版本低于此命令，因此未作任何更改。在运行该 journal 的电脑上重启它，然后重试。如果再次看到此提示，说明那台电脑上的版本也较旧，在那台电脑上更新 { $brand } 并再次重启 journal。

journal.cli.sol.skills.setup.warning.fix = 如果想在那里使用 { $brand } 的版本，先将 { $paths } 移到别处，然后运行 { $command }

journal.cli.sol.skills.setup.warning.message = 已保留 { $paths } 处原有的内容

journal.cli.sol.skills.status.conflict = { $agent } { $skill } 冲突

journal.cli.sol.skills.status.outdated = { $agent } { $skill } 已过时

journal.cli.sol.skills.warning.conflict = 警告 { $agent } { $skill } -> { $path }（已保留现有链接；如果想改用 { $brand } 的版本，先将 { $path } 移到别处，然后运行 { $command }）

journal.cli.sol.skills.warning.uninstall.conflict = 警告 { $agent } { $skill } -> { $path }（指向其他位置；已保留）

journal.cli.journal.archive.import.hidden.choices = 你在归档文件中隐藏的地点或名称，在这里也已隐藏。

journal.cli.journal.archive.import.hidden.partial = 归档文件中的部分地点或名称现已在此处隐藏。

journal.cli.journal.archive.space.floor = 此副本可能会让 journal 的可用空间不足。导出仍会继续运行。

journal.cli.journal.archive.space.short = 你选择的磁盘可能放不下此副本。导出仍会继续运行。

journal.cli.sol.health.backlog.checking = 正在检查哪些段仍需处理…

journal.cli.sol.health.backlog.refresh = 上次对段的检查是 { $age }开始的。正在再次检查…

journal.cli.sol.health.index.checking = 正在检查搜索…

journal.cli.sol.health.index.refresh = 上次对搜索的检查是 { $age }开始的。正在再次检查…

journal.cli.sol.speakers.voice.changed = 这个声音已发生变化。再运行一次 `solstone call speakers presence { $cluster_id }`。

journal.cli.sol.speakers.voice.code = 声音代码

journal.cli.sol.speakers.voice.empty = 这个声音没有可用的样本。

journal.cli.sol.speakers.voice.required = 运行 `solstone call speakers presence { $cluster_id }`，然后带上 `--lines-digest CODE` 重试命名或关闭这个声音。

journal.cli.sol.settings.region.help = 使用 { $flag } 并传入两位 ISO 国家/地区代码（例如 { $example } 或 { $kosovo }）。使用 { $reset } 即可重新跟随 journal 所在电脑的设置。

journal.cli.sol.settings.region.unconfirmed = 无法确认国家/地区。使用 { $command } 检查。如果国家/地区没有更改，更新你的 journal 后仅重试更改国家/地区。

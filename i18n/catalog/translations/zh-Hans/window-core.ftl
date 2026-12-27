journal.setup.cancel.admission = 无法锁定安装程序启动流程

journal.setup.cancel.attempt = 无法读取本次安装的信息

journal.setup.cancel.busy = 安装程序仍持有安装锁

journal.setup.cancel.changed = 安装尝试已更改

journal.setup.cancel.failed = 取消失败

journal.setup.cancel.identity = 安装程序身份不可用

journal.setup.cancel.owner = 无法找到或读取安装程序的控制记录

journal.setup.cleanup.legacy.log = 旧版日志别名清理失败：{ $error }

journal.setup.cleanup.retired.support = 已停用的支持门户状态清理失败：{ $error }

journal.setup.doctor.blocked = doctor 的必检项未通过

journal.setup.doctor.failed.status = doctor 已完成，状态为 { $status }

journal.setup.doctor.incomplete = doctor JSONL 数据流结束时没有 { $event }

journal.setup.doctor.silent = doctor 已有 { $seconds } 秒没有报告进度

journal.setup.doctor.timeout = doctor 在 { $seconds } 秒后超时

journal.setup.doctor.unreadable = doctor JSON 解析失败

journal.setup.downloads.cancel = 取消

journal.setup.downloads.cancelled = 已取消

journal.setup.downloads.complete = 就绪

journal.setup.downloads.error = 下载失败。重试。

journal.setup.downloads.idle = 未开始

journal.setup.downloads.progress = 正在下载…

journal.setup.downloads.retry = 重试

journal.setup.downloads.speech = 语音识别

journal.setup.downloads.thinking = 本机思考

journal.setup.drive.unsupported = 你的 journal 无法在这个磁盘上运行，因为这个磁盘无法按你的 journal 需要的方式保存文件。为你的 journal 使用 mac 格式的磁盘。

journal.setup.fits.app = 在你选择的每台设备上运行，并收下你分享给它的内容。所有这些都会进入你的 journal。

journal.setup.fits.app.term = { $platform_name } 应用

journal.setup.fits.journal.computer = 保存在运行你的 journal 的电脑上，存入的内容都会留在这里。

journal.setup.fits.journal.phone = 保存在这台手机上，存入的内容都会留在这里。

journal.setup.fits.thinking = 帮助你的 journal 理解它保存的内容。你可以在下面选择在哪里思考，也可以稍后再选。

journal.setup.fits.thinking.term = 思考

journal.setup.fits.title = 如何组合在一起

journal.setup.folder.change = 更改文件夹

journal.setup.folder.continue = 继续

journal.setup.folder.help = 你的 journal 在这台电脑上的保存位置。

journal.setup.folder.title = journal 文件夹

journal.setup.footer.computer = 你的 journal 保存在这台电脑上。思考会按你选择的方式进行。

journal.setup.footer.phone = 你的 journal 保存在这台手机上。思考使用你选择的选项。

journal.setup.heading = 你的 journal

journal.setup.help.text = 卡住了，或者有问题？

journal.setup.identity.ca.invalid = 无效的本机 CA：{ $detail }

journal.setup.identity.ca.randomness.unavailable = 系统 CSPRNG 不可用

journal.setup.identity.foreign = 无法验证这次安装。{ $paragraph }详细信息：{ $error }{ $paragraph }这台电脑上的命令行工具或后台支持是由另一次 { $platform } 安装设置的，因此没有任何改动。

journal.setup.identity.invalid = 无效的本机链接状态：{ $detail }

journal.setup.identity.io.error = { $path }: { $error }

journal.setup.identity.locations = 无法验证这次安装。{ $paragraph }详细信息：{ $error }{ $paragraph }设置恢复位置不可用：{ $location_error }

journal.setup.identity.lock.timeout = 无法在 { $seconds } 秒内获取 { $path } 的锁

journal.setup.identity.mark.asset.invalid = 无效的标记资源：{ $detail }

journal.setup.identity.mark.jid.invalid = 无效的 journal ID：{ $detail }

journal.setup.identity.no.candidate = 没有已暂存的链接身份候选

journal.setup.identity.program.folder = 重新安装或卸载会移除这个程序文件夹。在它之外选择 journal 的位置。如果你的 journal 已经在里面，退出 journal 应用。如果设置已经完成，运行 `solstone journal service stop`，然后运行 `solstone journal service uninstall`，并等待它成功。在重新安装或卸载之前，把整个 journal 文件夹移到程序文件夹之外，然后用 `solstone journal setup --accept-existing-journal --journal "D:\journal"` 选择它的新位置，把 D:\journal 替换为它的新位置。

journal.setup.identity.recover = 无法验证这次安装。{ $paragraph }详细信息：{ $error }{ $paragraph }要恢复，停止服务，移除这次安装的设置产物，并再次运行 `{ $setup }`：{ $stop_service }{ $steps }{ $paragraph }你的 journal 本身没有被改动。这些都不留着你的记忆。

journal.setup.identity.spki.invalid = 无效的 journal SPKI：{ $detail }

journal.setup.identity.state.ca.bundle.is.not.a.directory = 无效的本机链接状态：CA 证书包应为目录

journal.setup.identity.state.candidate.ca.is.not.a.directory = 无效的本机链接状态：候选 CA 不是目录

journal.setup.identity.state.candidate.cert.pem = 无效的本机链接状态：{ $candidate_cert }: { $error }

journal.setup.identity.state.candidate.directory = 无效的本机链接状态：候选目录：{ $error }

journal.setup.identity.state.candidate.private.pem = 无效的本机链接状态：{ $candidate_key }: { $error }

journal.setup.identity.state.cert.pem = 无效的本机链接状态：{ $cert_file }: { $error }

journal.setup.identity.state.identity.directory = 无效的本机链接状态：身份目录：{ $error }

journal.setup.identity.state.private.pem = 无效的本机链接状态：{ $key_file }: { $error }

journal.setup.identity.state.state.instance.id.does.not.match.the.ca.public.key = 无效的本机链接状态：状态 { $identity_key } 与 CA 公钥不匹配

journal.setup.identity.state.state.json = 无效的本机链接状态：{ $state_file }: { $error }

journal.setup.identity.state.state.json.instance.id.is.missing = 无效的本机链接状态：{ $state_file } { $identity_key } 缺失

journal.setup.identity.state.state.json.locked.at.is.missing = 无效的本机链接状态：{ $state_file } { $locked_key } 缺失

journal.setup.identity.state.state.json.must.be.an.object = 无效的本机链接状态：{ $state_file } 必须是对象

journal.setup.identity.uncertain = 无法验证这次安装。{ $paragraph }详细信息：{ $error }{ $paragraph }设置无法判断命令行工具或后台支持属于哪一次安装。把它们留在原处，并把这些详细信息包含在支持请求中。

journal.setup.identity.windows = 无法验证这次安装。{ $paragraph }详细信息：{ $error }{ $paragraph }要恢复，先运行 `{ $uninstall }`。如果失败，就停在这里，并把这些详细信息包含在支持请求中。如果成功，在 { $shell } 中运行这些命令，然后再次运行 `{ $setup }`：{ $commands }{ $paragraph }你的 journal 本身没有被改动。这些都不留着你的记忆。

journal.setup.installer.cleanup.failed = 安装程序准入清理失败：{ $error }

journal.setup.installer.control.timed.out = 安装程序控制超时

journal.setup.installer.control.unavailable = 安装程序控制不可用

journal.setup.installer.directory.unavailable = 安装程序目录不可用

journal.setup.installer.exited = 安装程序在准入之前退出（{ $code }）

journal.setup.installer.identity.unavailable = 安装程序身份不可用

journal.setup.installer.job.authority = 无法获取安装程序的作业对象控制句柄

journal.setup.installer.job.cleanup = 安装程序作业对象清理失败：{ $error }

journal.setup.installer.lease.busy = 安装程序的安装锁正忙

journal.setup.installer.process.identity.invalid = 安装程序进程身份无效

journal.setup.installer.process.identity.unavailable = 安装程序进程身份不可用

journal.setup.installer.process.observation.unavailable = 无法核验安装程序进程

journal.setup.installer.registry.unavailable = 无法读取安装程序登记记录

journal.setup.installer.still.running = 安装程序仍在运行

journal.setup.installer.stopped = 安装程序已停止

journal.setup.installer.timed.out = 安装程序准入超时

journal.setup.installer.tree.not.reaped = 进程树未回收：{ $reason }; survivors={ $survivors }

journal.setup.journal.aborted = 首次设置已停止

journal.setup.journal.existing = { $setup }: 无法在非交互模式下继续 - { $path } 已包含 journal 数据。{ $line }设置不会自动认领已有的 journal。{ $paragraph }用其中之一重试：{ $indent }{ $accept }{ $indent }{ $new }{ $paragraph }改用交互模式：{ $indent }{ $verb }{ $paragraph }运行 { $explain } 以查看完整步骤列表。

journal.setup.journal.existing.installer = { $setup }: 无法在非交互模式下继续 - { $path } 已包含 journal 数据。{ $line }设置不会自动认领已有的 journal。{ $paragraph }用其中之一重试：{ $indent }{ $accept }{ $indent }{ $new }{ $paragraph }改用交互模式：{ $indent }{ $verb }{ $paragraph }在以上任一方式之后，再次运行同一个 { $installer } 命令以完成安装。{ $paragraph }运行 { $explain } 以查看完整步骤列表。

journal.setup.journal.path.file = 期望 { $path } 处为目录；得到的是普通文件。用 { $option } 重新运行。

journal.setup.login.help = 登录运行 journal 的电脑后自动启动。

journal.setup.login.label = 登录时启动你的 journal

journal.setup.mark.error = 无法加载你的 journal 标记。重试。

journal.setup.mark.help = 你的 journal 的唯一标记。你配对的手机或其他电脑也会显示它，以便你检查。

journal.setup.mark.permanence = 继续后，这个标记就会永久用于你的 journal。

journal.setup.mark.title = 你的 journal 标记

journal.setup.mark.try.another = 换一个

journal.setup.name.error.invalid = 以纯文本输入你的名字。

journal.setup.name.error.path = 输入名字，而不是文件路径。

journal.setup.name.error.placeholder = 输入你常用的名字，而不是通用标签。你的 journal 会用这个名字把你和其他人区分开。

journal.setup.name.error.required = 输入你希望你的 journal 使用的名字。

journal.setup.name.help = 你的 journal 会在摘要和转写中使用这个名字，并用它来分辨哪个声音是你的。你可以随时在设置里更改。

journal.setup.name.label = 你的名字

journal.setup.name.placeholder = 名字，或你常用的称呼

journal.setup.refusal.action.is.required = action 为必填

journal.setup.refusal.attempt.id.is.required = { $attempt_id_value } 为必填

journal.setup.refusal.bad.request = 错误请求

journal.setup.refusal.choice.is.required = choice 为必填

journal.setup.refusal.choose.local.thinking.before.starting.its.download = 在开始下载之前选择本机思考

journal.setup.refusal.choose.thinking.before.finishing.setup = 在完成设置之前选择思考

journal.setup.refusal.clear.your.own.endpoint.first.to.run.the.bundled.local.model = 先清除你自己的模型地址，才能运行内置的本机模型。

journal.setup.refusal.conflict = 冲突

journal.setup.refusal.forbidden = 禁止访问

journal.setup.refusal.identity.proposal.conflict = 身份提议冲突

journal.setup.refusal.internal.server.error = 内部服务器错误

journal.setup.refusal.invalid.timezone = 无效的时区

journal.setup.refusal.journal.id.already.locked = journal id 已锁定

journal.setup.refusal.journal.id.must.be.locked.before.setup.can.finish = journal id 必须在设置完成前锁定

journal.setup.refusal.lane.must.be.one.of.byo.confidential.local = 途径必须是以下之一：{ $byo_value }, confidential, local

journal.setup.refusal.local.thinking.is.not.available.on.your.journal.s.computer = 运行你的 journal 的电脑无法使用本机思考。

journal.setup.refusal.malformed.json.request = json 请求格式错误

journal.setup.refusal.malformed.lock.request = 锁定请求格式错误

journal.setup.refusal.not.found = 未找到

journal.setup.refusal.owner.identity.failed = 无法保存你的 journal 拥有者资料

journal.setup.refusal.proposal.id.is.required = { $proposal_id_value } 为必填

journal.setup.refusal.retention.days.must.be.a.positive.integer = retention_days 必须是正整数

journal.setup.refusal.retry.continues.the.same.backup.restore = 重试会继续同一次备份恢复。

journal.setup.refusal.service.unavailable = 服务不可用

journal.setup.refusal.settings.lock.unavailable = 设置锁不可用

journal.setup.refusal.settings.read.failed = 设置读取失败

journal.setup.refusal.settings.write.failed = 设置写入失败

journal.setup.refusal.setup.routes.require.a.localhost.connection = 设置路由需要 localhost 连接

journal.setup.refusal.setup.target.use.was.refused = 无法使用所选设置位置

journal.setup.refusal.speech.recognition.needs.repair = 语音识别需要修复

journal.setup.refusal.the.restore.didn.t.complete = 恢复没有完成

journal.setup.refusal.thinking.choice.is.required.before.setup.can.finish = 选好思考方式后才能完成设置

journal.setup.refusal.thinking.download.could.not.start = 思考下载未能开始

journal.setup.refusal.this.journal.is.still.being.restored.and.isn.t.ready.to.finish.setup = 这个 journal 仍在恢复，还没准备好完成设置。

journal.setup.refusal.this.journal.is.still.being.restored.and.isn.t.ready.to.use = 这个 journal 仍在恢复，还没准备好使用。

journal.setup.refusal.this.journal.isn.t.ready.to.use = 这个 journal 还没准备好使用。

journal.setup.refusal.unknown.action = 未知操作

journal.setup.refusal.unknown.thinking.choice = 未知的思考选项

journal.setup.refusal.whole.journal.restore.is.pending = 整个 journal 的恢复待处理

journal.setup.refusal.your.journal.s.identity.couldn.t.be.set.up = 无法设置你的 journal 的身份。

journal.setup.refusal.your.journal.settings.could.not.be.read = 无法读取你的 journal 设置

journal.setup.refusal.your.thinking.choice.changed.review.it.before.trying.again = 你的思考选项已更改；重试前先检查

journal.setup.refusal.your.thinking.settings.changed.open.thinking.to.choose.what.to.use = 你的思考设置已更改；打开思考以选择要使用的内容

journal.setup.service.failed = 服务启动失败（退出码 { $status }）

journal.setup.speech.cannot.start = 语音识别安装未能开始

journal.setup.speech.check.progress = 过一会儿检查语音进度。

journal.setup.speech.retry.unavailable = 语音重试不可用。

journal.setup.speech.starting = 正在启动语音识别安装

journal.setup.speech.unavailable = 重试不可用

journal.setup.step.exit = { $step } 步骤以退出码 { $status } 退出

journal.setup.step.failed = 步骤失败

journal.setup.step.timeout = { $step } 步骤在 { $seconds } 秒后超时

journal.setup.step.warning = 步骤警告

journal.setup.thinking.change = 更改

journal.setup.thinking.check.unknown = 无法检查本机设置。

journal.setup.thinking.choose.later = 等你准备好，再选择思考。在此之前，你的 journal 会保存全部内容。

journal.setup.thinking.default.line = 在你的 journal 的电脑上 · { $size }

journal.setup.thinking.later = 稍后决定

journal.setup.thinking.size.unknown = 下载大小不可用

journal.setup.welcome.body = { $platform_name } 应用收下你分享给它的内容，并且所有这些都会进入你的 journal。

journal.setup.welcome.title = 欢迎使用 { $platform_name }。

journal.setup.wrapper.legacy = 服务仍通过 { $path } 启动

journal.setup.wrapper.legacy.retry = 服务通过 { $path } 启动后，设置会移除那个包装程序。

journal.setup.wrapper.provision = 无法在 { $path } 创建 { $command } 包装程序（{ $kind }：{ $error }）

journal.setup.wrapper.provision.remedy = 修复 ~/.local/bin 的权限并重新运行 `solstone journal setup`，或直接从运行时调用 solstone

journal.setup.wrapper.retire.failed = 无法移除旧版本的命令行工具：{ $error }

journal.setup.wrapper.retry = 设置会在下次运行时重试。

journal.window.access.notice.removed.body = 这一项不再有访问权限。

journal.window.access.notice.still.body = 这一项仍有访问权限。

journal.window.body.accessible.name.body.views = 身体视图

journal.window.body.accessible.name.close = 关闭

journal.window.body.accessible.name.days.your.journal.holds.body.data = 你的 journal 留着身体数据的那些天

journal.window.body.accessible.name.empty.day = 空的一天

journal.window.body.button.label.delete = 删除

journal.window.body.count.day = { $quantity ->
   *[other] { $count } 天
    }

journal.window.body.count.entry = { $quantity ->
   *[other] { $count } 个条目
    }

journal.window.body.count.interval = { $quantity ->
    *[other] { $count } 段

}

journal.window.body.count.reading = { $quantity ->
   *[other] { $count } 个读数
    }

journal.window.body.date.clock.afternoon = 下午 { $hour }:{ $minute }

journal.window.body.date.clock.morning = 上午 { $hour }:{ $minute }

journal.window.body.date.clock.range = { $first_clock }–{ $last_clock }

journal.window.body.date.full = { $year }年{ $month }{ $slot1 }{ $day }日{ $slot2 }

journal.window.body.date.month.year = { $year }年{ $slot1 }{ $month }

journal.window.body.date.time.before = { $date }{ $slot1 }{ $time }

journal.window.body.date.with.clock = { $year }年{ $slot2 }{ $month }{ $slot1 }{ $day }日{ $slot3 }{ $time }

journal.window.body.day.invalid = 无法使用这个日期。

journal.window.body.day.invalid.detail = 无效的日期

journal.window.body.day.nearby.with.data = 相邻的有数据日期：{ $nearby_days }

journal.window.body.document.dated = 此日期：{ $name } { $value }

journal.window.body.document.dated.list = { $quantity ->
    *[other] { $source } 在此日期的每日文档：{ $leading } 和 { $last }

}

journal.window.body.document.dated.one = { $quantity ->
    *[other] { $source } 在此日期的每日文档：{ $last }

}

journal.window.body.document.experience.continuing.generic = 经历仍在继续：{ $name }，{ $start } 到 { $end }

journal.window.body.document.experience.continuing.generic.recorder = 经历仍在继续：{ $name }，{ $start } 到 { $end }（{ $recorder }）

journal.window.body.document.experience.continuing.named = { $kind } 仍在继续：{ $name }，{ $start } 到 { $end }

journal.window.body.document.experience.continuing.named.recorder = { $kind } 仍在继续：{ $name }，{ $start } 到 { $end }（{ $recorder }）

journal.window.body.document.experience.generic = 经历：{ $name }，{ $start } 到 { $end }

journal.window.body.document.experience.generic.recorder = 经历：{ $name }，{ $start } 到 { $end }（{ $recorder }）

journal.window.body.document.experience.generic.recorder.words = 经历：{ $name }，{ $start } 到 { $end }（{ $recorder }）：{ $words }

journal.window.body.document.experience.generic.words = 经历：{ $name }，{ $start } 到 { $end }：{ $words }

journal.window.body.document.experience.named = { $kind }：{ $name }，{ $start } 到 { $end }

journal.window.body.document.experience.named.recorder = { $kind }：{ $name }，{ $start } 到 { $end }（{ $recorder }）

journal.window.body.document.experience.named.recorder.words = { $kind }：{ $name }，{ $start } 到 { $end }（{ $recorder }）：{ $words }

journal.window.body.document.experience.named.words = { $kind }：{ $name }，{ $start } 到 { $end }：{ $words }

journal.window.body.document.heading = { $year }年{ $month }{ $day }日（{ $weekday }）的身体数据

journal.window.body.document.heading.raw = { $day } 的身体数据

journal.window.body.document.tally.count.plain.at = { $quantity ->
    *[other] { $name }：{ $count } 段，{ $start }

}

journal.window.body.document.tally.count.plain.count = { $quantity ->
    *[other] { $name }：{ $count } 段

}

journal.window.body.document.tally.count.plain.range = { $quantity ->
    *[other] { $name }：{ $count } 段，{ $start } 到 { $end }

}

journal.window.body.document.tally.count.recorder.at = { $quantity ->
    *[other] { $name }：{ $count } 段，{ $start }（{ $recorder }）

}

journal.window.body.document.tally.count.recorder.count = { $quantity ->
    *[other] { $name }：{ $count } 段（{ $recorder }）

}

journal.window.body.document.tally.count.recorder.range = { $quantity ->
    *[other] { $name }：{ $count } 段，{ $start } 到 { $end }（{ $recorder }）

}

journal.window.body.document.tally.count.value.plain.at = { $quantity ->
    *[other] { $name }：{ $value }，{ $count } 段，{ $start }

}

journal.window.body.document.tally.count.value.plain.count = { $quantity ->
    *[other] { $name }：{ $value }，{ $count } 段

}

journal.window.body.document.tally.count.value.plain.range = { $quantity ->
    *[other] { $name }：{ $value }，{ $count } 段，{ $start } 到 { $end }

}

journal.window.body.document.tally.count.value.recorder.at = { $quantity ->
    *[other] { $name }：{ $value }，{ $count } 段，{ $start }（{ $recorder }）

}

journal.window.body.document.tally.count.value.recorder.count = { $quantity ->
    *[other] { $name }：{ $value }，{ $count } 段（{ $recorder }）

}

journal.window.body.document.tally.count.value.recorder.range = { $quantity ->
    *[other] { $name }：{ $value }，{ $count } 段，{ $start } 到 { $end }（{ $recorder }）

}

journal.window.body.document.tally.logged.owner.at = { $quantity ->
    *[other] { $name }：{ $count } 个条目，{ $start }（由拥有者录入）

}

journal.window.body.document.tally.logged.owner.count = { $quantity ->
    *[other] { $name }：{ $count } 个条目（由拥有者录入）

}

journal.window.body.document.tally.logged.owner.range = { $quantity ->
    *[other] { $name }：{ $count } 个条目，{ $start } 到 { $end }（由拥有者录入）

}

journal.window.body.document.tally.logged.owner.recorder.at = { $quantity ->
    *[other] { $name }：{ $count } 个条目，{ $start }（由拥有者在 { $recorder } 中录入）

}

journal.window.body.document.tally.logged.owner.recorder.count = { $quantity ->
    *[other] { $name }：{ $count } 个条目（由拥有者在 { $recorder } 中录入）

}

journal.window.body.document.tally.logged.owner.recorder.range = { $quantity ->
    *[other] { $name }：{ $count } 个条目，{ $start } 到 { $end }（由拥有者在 { $recorder } 中录入）

}

journal.window.body.document.tally.logged.plain.at = { $quantity ->
    *[other] { $name }：{ $count } 个条目，{ $start }

}

journal.window.body.document.tally.logged.plain.count = { $quantity ->
    *[other] { $name }：{ $count } 个条目

}

journal.window.body.document.tally.logged.plain.range = { $quantity ->
    *[other] { $name }：{ $count } 个条目，{ $start } 到 { $end }

}

journal.window.body.document.tally.logged.recorder.at = { $quantity ->
    *[other] { $name }：{ $count } 个条目，{ $start }（由 { $recorder } 记录）

}

journal.window.body.document.tally.logged.recorder.count = { $quantity ->
    *[other] { $name }：{ $count } 个条目（由 { $recorder } 记录）

}

journal.window.body.document.tally.logged.recorder.range = { $quantity ->
   *[other] { $name }：{ $count } 个条目，{ $start } 至 { $end }（由 { $recorder } 记录）

}

journal.window.body.document.tally.reading.plain.at = { $quantity ->
   *[other] { $name }：{ $count } 个读数，{ $start }

}

journal.window.body.document.tally.reading.plain.count = { $quantity ->
   *[other] { $name }：{ $count } 个读数

}

journal.window.body.document.tally.reading.plain.range = { $quantity ->
   *[other] { $name }：{ $count } 个读数，{ $start } 至 { $end }

}

journal.window.body.document.tally.reading.recorder.at = { $quantity ->
   *[other] { $name }：{ $count } 个读数，{ $start }（{ $recorder }）

}

journal.window.body.document.tally.reading.recorder.count = { $quantity ->
   *[other] { $name }：{ $count } 个读数（{ $recorder }）

}

journal.window.body.document.tally.reading.recorder.range = { $quantity ->
   *[other] { $name }：{ $count } 个读数，{ $start } 至 { $end }（{ $recorder }）

}

journal.window.body.document.tally.reading.value.plain.at = { $quantity ->
   *[other] { $name }：{ $value }，{ $count } 个读数，{ $start }

}

journal.window.body.document.tally.reading.value.plain.count = { $quantity ->
   *[other] { $name }：{ $value }，{ $count } 个读数

}

journal.window.body.document.tally.reading.value.plain.range = { $quantity ->
   *[other] { $name }：{ $value }，{ $count } 个读数，{ $start } 至 { $end }

}

journal.window.body.document.tally.reading.value.recorder.at = { $quantity ->
   *[other] { $name }：{ $value }，{ $count } 个读数，{ $start }（{ $recorder }）

}

journal.window.body.document.tally.reading.value.recorder.count = { $quantity ->
   *[other] { $name }：{ $value }，{ $count } 个读数（{ $recorder }）

}

journal.window.body.document.tally.reading.value.recorder.range = { $quantity ->
   *[other] { $name }：{ $value }，{ $count } 个读数，{ $start } 至 { $end }（{ $recorder }）

}

journal.window.body.document.tally.stage.plain.at = { $quantity ->
   *[other] 睡眠阶段 { $name }：{ $count } 段，{ $start }

}

journal.window.body.document.tally.stage.plain.count = { $quantity ->
   *[other] 睡眠阶段 { $name }：{ $count } 段

}

journal.window.body.document.tally.stage.plain.range = { $quantity ->
   *[other] 睡眠阶段 { $name }：{ $count } 段，{ $start } 至 { $end }

}

journal.window.body.document.tally.stage.recorder.at = { $quantity ->
   *[other] 睡眠阶段 { $name }：{ $count } 段，{ $start }（{ $recorder }）

}

journal.window.body.document.tally.stage.recorder.count = { $quantity ->
   *[other] 睡眠阶段 { $name }：{ $count } 段（{ $recorder }）

}

journal.window.body.document.tally.stage.recorder.range = { $quantity ->
   *[other] 睡眠阶段 { $name }：{ $count } 段，{ $start } 至 { $end }（{ $recorder }）

}

journal.window.body.document.tally.stage.value.plain.at = { $quantity ->
   *[other] 睡眠阶段 { $name }：{ $value }，{ $count } 段，{ $start }

}

journal.window.body.document.tally.stage.value.plain.count = { $quantity ->
   *[other] 睡眠阶段 { $name }：{ $value }，{ $count } 段

}

journal.window.body.document.tally.stage.value.plain.range = { $quantity ->
   *[other] 睡眠阶段 { $name }：{ $value }，{ $count } 段，{ $start } 至 { $end }

}

journal.window.body.document.tally.stage.value.recorder.at = { $quantity ->
   *[other] 睡眠阶段 { $name }：{ $value }，{ $count } 段，{ $start }（{ $recorder }）

}

journal.window.body.document.tally.stage.value.recorder.count = { $quantity ->
   *[other] 睡眠阶段 { $name }：{ $value }，{ $count } 段（{ $recorder }）

}

journal.window.body.document.tally.stage.value.recorder.range = { $quantity ->
   *[other] 睡眠阶段 { $name }：{ $value }，{ $count } 段，{ $start } 至 { $end }（{ $recorder }）

}

journal.window.body.document.words.owner = 拥有者原话：{ $words }

journal.window.body.document.words.source = 来源原话：{ $words }

journal.window.body.empty.workouts.import.resources = 如果你的 journal 运行在电脑上，你也可以在导入视图导入 Apple Health 导出文件，或从那台电脑的命令行导入 Oura 数据。{ $docs_link_start }了解身体数据导入{ $docs_link_end }。

journal.window.body.error.day.detail = 无效的日期

journal.window.body.error.day.invalid = 无法使用这个日期。

journal.window.body.error.hidden.body = 请求正文必须是 JSON 对象

journal.window.body.error.hidden.days.empty = 日期必须至少指定一天

journal.window.body.error.hidden.days.list = 日期必须是日期列表

journal.window.body.error.hidden.hidden = 是否隐藏必须是 true 或 false

journal.window.body.error.hidden.unreadable = 你的 journal 无法读取你隐藏了哪些天。

journal.window.body.error.hidden.unreadable.detail = 已隐藏的身体数据日期无法读取

journal.window.body.error.hidden.unsaved = 这项更改无法保存。

journal.window.body.error.invalid.request = 其中一个值无法使用。

journal.window.body.error.limit.integer = 上限必须是整数

journal.window.body.error.limit.minimum = 上限必须至少为 1

journal.window.body.error.month.invalid = 无效的月份

journal.window.body.error.unreadable = 身体视图无法读取你的 journal。

journal.window.body.error.window.bounds = 时间窗口需要有效的 from 和 to ISO 时间戳。

journal.window.body.error.window.order = 时间窗口的结束必须晚于开始。

journal.window.body.error.window.span = { $quantity ->
   *[other] 时间窗口跨度不得超过 { $maximum_days } 天。

}

journal.window.body.experience.continuing.generic = 经历持续中

journal.window.body.experience.continuing.named = { $experience_kind } 持续中

journal.window.body.experience.fallback = 经历

journal.window.body.grid.empty = {$date}{ $slot1 }· 这里没有内容

journal.window.body.grid.held = {$date}{ $slot1 }· 留在较早的导入中

journal.window.body.grid.held.month = {$date}{ $slot1 }· 在较早的导入所留着的月份里

journal.window.body.grid.hidden = {$date}{ $slot1 }· 你隐藏了这一天

journal.window.body.grid.source.all = { $date } · { $slot1 }、{ $slot2 } 和 { $slot3 }

journal.window.body.grid.source.apple = { $date } · { $slot1 }

journal.window.body.grid.source.apple.oura = { $date } · { $slot1 } 和 { $slot2 }

journal.window.body.grid.source.apple.strava = { $date } · { $slot1 } 和 { $slot2 }

journal.window.body.grid.source.list = { $date } · { $sources }

journal.window.body.grid.source.oura = { $date } · { $slot1 }

journal.window.body.grid.source.oura.strava = { $date } · { $slot1 } 和 { $slot2 }

journal.window.body.grid.source.strava = { $date } · { $slot1 }

journal.window.body.hide.copy.grid.foot.striped.days.are.ones.you.hid = 带条纹的日期是你隐藏的。

journal.window.body.hide.copy.hide.failed.couldn.t.hide.this.day.nothing = 无法隐藏这一天。没有任何改动。

journal.window.body.hide.copy.hide.hide.this.day = 隐藏这一天

journal.window.body.hide.copy.mark.head.you.hid.this.day.s.body = 你隐藏了这一天的身体数据

journal.window.body.hide.copy.mark.line1.it.s.still.in.your.journal = 它仍在你的 journal 里，而且你再次导入或同步时，它仍会保持隐藏。

journal.window.body.hide.copy.mark.line2.search.and.the.activities.page.leave = 搜索和活动视图不会显示它，已连接的智能体也无法访问它。这一天开始的夜间数据也会一并隐藏，包括午夜之后的部分。

journal.window.body.hide.copy.mark.unhide.unhide.this.day = 取消隐藏这一天

journal.window.body.hide.copy.no.answer.your.journal.didn.t.answer = 你的 journal 没有响应

journal.window.body.hide.copy.receipt.message.it.stays.hidden.when.you.import = 你再次导入或同步时，它仍会保持隐藏。

journal.window.body.hide.copy.receipt.no.search.search.and.connected.agents.may.still = 搜索和已连接的智能体仍可能找到它。

journal.window.body.hide.copy.try.again.try.again = 重试

journal.window.body.hide.copy.unhide.failed.couldn.t.unhide.this.day.nothing = 无法取消隐藏这一天。没有任何改动。

journal.window.body.hide.copy.unhide.unhide = 取消隐藏

journal.window.body.hide.copy.unreadable.your.journal.can.t.read.which = 你的 journal 无法读取你隐藏了哪些日期，所以这里会显示每一天，你也无法更改隐藏设置。在恢复读取前，搜索和已连接的智能体都不会访问你的任何身体数据。

journal.window.body.hide.data.from.day = 隐藏 { $day } 的身体数据

journal.window.body.hide.data.receipt = { $day } 的身体数据已隐藏。

journal.window.body.hide.previous.day.carryover = 来自 { $hidden_day_link }（你隐藏的一天）的夜晚或体能训练的其余部分，在这里也会隐藏。

journal.window.body.import.again.apple.health = 重新导入一份新的 Apple Health 导出文件，即可补入这一天的数据。

journal.window.body.import.again.dexcom = 目前没有适用于 Dexcom Clarity 的导入器，所以它保持原样。

journal.window.body.import.again.oura = 从你的 Oura 账户重新导入，即可补入这一天的数据。

journal.window.body.import.old.day = 较早的一次{ $slot1 }{$source}{ $slot2 }导入留着这一天的身体数据，已保存但这里不读取。{ $slot3 }{$action}

journal.window.body.import.old.listing = {$source}{ $slot1 }从{ $slot2 }{$span}，已保存但这里不读取。{ $slot3 }{$action}

journal.window.body.import.old.month = 较早的一次{ $slot1 }{$source}{ $slot2 }导入留着{ $slot3 }{$month} 的身体数据，已保存但这里不读取，所以这一页不显示。{ $slot4 }{$action}

journal.window.body.import.progress.running.days = { $total_quantity ->
   *[other] { $done_quantity ->
      *[other] 仍在运行：{ $total_days } 天中的 { $done_days } 天已处理。
   }

}

journal.window.body.import.progress.running.empty = 仍在运行，还没有保存任何内容。

journal.window.body.import.progress.running.entries = { $quantity ->
   *[other] 仍在运行：目前已读取 { $entry_count } 个条目。

}

journal.window.body.import.progress.stopped.days = { $total_quantity ->
   *[other] { $done_quantity ->
      *[other] 中途停止：{ $total_days } 天中的 { $done_days } 天已处理。
   }

}

journal.window.body.import.progress.stopped.empty = 中途停止，还没有保存任何内容。

journal.window.body.import.progress.stopped.entries = { $quantity ->
   *[other] 中途停止：目前已读取 { $entry_count } 个条目。

}

journal.window.body.import.span.counted.days = { $quantity ->
   *[other] { $first } 至 { $last }，{ $count } 天

}

journal.window.body.import.span.counted.months = { $quantity ->
   *[other] { $first } 至 { $last }（{ $count } 个月）

}

journal.window.body.import.span.month = {$month}{ $slot1 }（按月）

journal.window.body.import.span.unknown = 未知时段

journal.window.body.link.label.body.overview = 身体概览 →

journal.window.body.link.label.body.overview.variant2 = ← 身体概览

journal.window.body.link.label.body.overview.variant3 = 身体概览

journal.window.body.logged.who.by = 你，在{ $slot1 }{$source} 里

journal.window.body.logged.who.you = 你

journal.window.body.message.it.may.already.be.back.in = 它可能已经回到你的 journal 里了。重新加载以检查。

journal.window.body.message.it.may.already.be.erased.reload = 它可能已经被抹掉了。重新加载以检查。

journal.window.body.message.it.may.already.be.in.the = 它可能已经在回收站里了。重新加载以检查。

journal.window.body.message.it.s.back.in.your.journal = 它已回到你的 journal 里。

journal.window.body.message.it.s.in.the.trash.you = 它在回收站里。你可以从那里重试。

journal.window.body.message.it.s.still.in.the.trash = 它仍在回收站里。你可以从那里重试。

journal.window.body.message.it.s.still.in.your.journal = 它仍在你的 journal 里。

journal.window.body.section.heading.counts = 数量

journal.window.body.section.heading.earlier.imports.kept.but.not.read = 较早的导入，已保存但这里不读取

journal.window.body.section.heading.every.day.held = 留着的每一天

journal.window.body.section.heading.for.this.date = 这一日期

journal.window.body.section.heading.imports = 导入

journal.window.body.section.heading.logged = 记录

journal.window.body.section.heading.readings = 读数

journal.window.body.section.heading.sources.held = 留着的来源

journal.window.body.section.heading.strava = Strava

journal.window.body.sleep.stage = 睡眠阶段{ $slot1 }{$stage}

journal.window.body.status.text.couldn.t.load.body.day = 无法加载这一天的身体数据

journal.window.body.status.text.couldn.t.load.your.body.data = 无法加载你的身体数据

journal.window.body.strava.commute = 通勤

journal.window.body.strava.distance = {$distance}{ $slot1 }公里

journal.window.body.strava.duration.hours = {$hours}{ $slot1 }小时

journal.window.body.strava.duration.minutes = {$minutes}{ $slot1 }分钟

journal.window.body.strava.duration.time = {$hours}{ $slot1 }小时{ $slot2 }{$minutes}{ $slot3 }分钟

journal.window.body.strava.elevation = 累计爬升{ $slot1 }{$metres}{ $slot2 }米

journal.window.body.strava.energy = {$value}{ $slot1 }千卡

journal.window.body.strava.heart = 心率平均{ $slot1 }{$average}，最高{ $slot2 }{$maximum}{ $slot3 }次/分

journal.window.body.strava.heart.average = 心率平均{ $slot1 }{$value}{ $slot2 }次/分

journal.window.body.strava.heart.maximum = 心率最高{ $slot1 }{$value}{ $slot2 }次/分

journal.window.body.strava.manual = 手动记录

journal.window.body.strava.moving.hours = 移动用时 { $hours } 小时

journal.window.body.strava.moving.minutes = 移动用时 { $minutes } 分钟

journal.window.body.strava.moving.time = 移动用时 { $hours } 小时 { $minutes } 分钟

journal.window.body.strava.power = 功率平均{ $slot1 }{$average}{ $slot2 }瓦，加权{ $slot3 }{$weighted}{ $slot4 }瓦

journal.window.body.strava.power.average = 功率平均{ $slot1 }{$value}{ $slot2 }瓦

journal.window.body.strava.power.weighted = 功率加权{ $slot1 }{$value}{ $slot2 }瓦

journal.window.body.strava.workout = 体能训练

journal.window.body.title.couldn.t.erase.that.workout = 无法抹掉那次体能训练

journal.window.body.title.couldn.t.move.that.to.the = 无法把它移到回收站

journal.window.body.title.couldn.t.recover.that.workout = 无法恢复那次体能训练

journal.window.body.title.delete.this.workout = 删除这次体能训练？

journal.window.body.title.erase.this.workout.now = 立即抹掉这次体能训练？

journal.window.body.title.moved.to.the.trash = 已移到回收站

journal.window.body.title.workout.erased.from.your.journal = 体能训练已从你的 journal 抹掉

journal.window.body.title.workout.recovered = 体能训练已恢复

journal.window.body.title.your.journal.didn.t.answer = 你的 journal 没有响应

journal.window.body.visible.text.nothing.for.this.day = 这一天没有内容。

journal.window.body.visible.text.part.of.this.day.couldn.t = 这一天有一部分无法读取。

journal.window.body.visible.text.strava = · Strava

journal.window.body.visible.text.strava.variant2 = Strava

journal.window.body.window.explanation.your.body.brought.into.your.journal = 把你的身体数据带进你的 journal。

journal.window.body.window.state.text.loading.body.data = 正在加载身体数据…

journal.window.body.window.state.text.loading.body.day = 正在加载这一天的身体数据…

journal.window.body.workout.copy.again.importing.a.strava.download.again.brings = 再次导入 Strava 下载文件会把这次体能训练带回来。你隐藏的日期在再次导入时仍会保持隐藏。

journal.window.body.workout.copy.back.back = 返回

journal.window.body.workout.copy.cancel.cancel = 取消

journal.window.body.workout.copy.erase.now.erase.now = 立即抹掉

journal.window.body.workout.copy.move.to.trash.move.to.trash = 移到回收站

journal.window.body.workout.copy.open.trash.open.trash = 打开回收站

journal.window.body.workout.copy.reach.it.leaves.your.journal.now.and = 这次体能训练现在就会从你的 journal 中移除，无法恢复。

journal.window.body.workout.copy.reach.it.leaves.your.journal.now.and.variant2 = 这次体能训练现在会从你的 journal 中移到回收站，之后会被抹掉。在抹掉之前可以恢复。

journal.window.body.workout.copy.recover.recover = 恢复

journal.window.body.workout.copy.stays.activities.summaries.and.entities.made.from = journal 其他位置根据这次体能训练生成的活动、摘要和实体不会被抹掉，仍可能提到这次训练。

journal.window.body.workout.copy.stays.activities.summaries.and.entities.made.from.variant2 = journal 其他位置根据这次体能训练生成的活动、摘要和实体会保留下来，仍可能提到这次训练。

journal.window.body.workout.delete.name = 删除 { $workout_name }

journal.window.body.workout.strava.additional.count = { $quantity ->
   *[other] 更多来自 Strava · { $count }

}

journal.window.body.workout.strava.figures = Strava 的数值：{ $figures }

journal.window.calendar.note.added = 已添加日程

journal.window.calendar.note.added.titled = 已添加日程：{ $title }

journal.window.calendar.note.attendee.owner = { $name }，你

journal.window.calendar.note.attendee.pair = { $attendees }；{ $attendee }

journal.window.calendar.note.attendee.status = { $name }（{ $status }）

journal.window.calendar.note.calendar = 日历：{ $calendar }

journal.window.calendar.note.calendar.account = 日历：{ $calendar }（{ $account }）

journal.window.calendar.note.changed = 已更改日程

journal.window.calendar.note.changed.titled = 已更改日程：{ $title }

journal.window.calendar.note.date = { $year }年{ $month }{ $day }日（{ $weekday }）

journal.window.calendar.note.invited = 受邀：{ $attendees }

journal.window.calendar.note.invited.more = { $remaining ->
   *[other] 受邀：{ $attendees }；另有 { $remaining } 人

}

journal.window.calendar.note.notes = 笔记：{ $notes }

journal.window.calendar.note.recorded = 记录时间：{ $date }，{ $time }（{ $offset }）

journal.window.calendar.note.removed = 已移除日程

journal.window.calendar.note.removed.titled = 已移除日程：{ $title }

journal.window.calendar.note.repeats = 重复：{ $repeats }

journal.window.calendar.note.when.across.days = 时间：{ $start_date }，{ $start_time } 至 { $end_date }，{ $end_time }

journal.window.calendar.note.when.across.days.zoned = 时间：{ $start_date }，{ $start_time } 至 { $end_date }，{ $end_time }（{ $zone }）

journal.window.calendar.note.when.all.day = 时间：{ $date }，全天

journal.window.calendar.note.when.all.days = 时间：{ $start_date } 至 { $end_date }，全天

journal.window.calendar.note.when.same.day = 时间：{ $date }，{ $start_time } 至 { $end_time }

journal.window.calendar.note.when.same.day.zoned = 时间：{ $date }，{ $start_time } 至 { $end_time }（{ $zone }）

journal.window.calendar.note.when.time = 时间：{ $date }，{ $time }

journal.window.calendar.note.when.time.zoned = 时间：{ $date }，{ $time }（{ $zone }）

journal.window.calendar.note.where = 地点：{ $location }

journal.window.chrome.connection.connecting = 正在连接…

journal.window.chrome.connection.delayed = 部分功能可能延迟

journal.window.chrome.connection.reconnecting = 连接已断开。正在重新连接

journal.window.chrome.console.action.clear = 清除

journal.window.chrome.console.action.close = 关闭

journal.window.chrome.console.action.send = 发送

journal.window.chrome.console.action.send.all = 发送给支持

journal.window.chrome.console.action.show.details = 显示详细信息

journal.window.chrome.console.detail.location.label = 位置

journal.window.chrome.console.detail.message.label = 消息

journal.window.chrome.console.detail.stack.label = 调用栈

journal.window.chrome.console.empty = 这次会话没有系统消息。

journal.window.chrome.console.heading = 系统消息

journal.window.chrome.console.link.label = 系统消息

journal.window.chrome.console.reporting.off = 发送报告已关闭。

journal.window.chrome.console.summary.load.failed = 无法加载这一页的一部分。

journal.window.chrome.console.summary.request.failed = 无法完成这个请求。

journal.window.chrome.console.summary.unexpected = 这一页有些内容没有正常工作。

journal.window.chrome.console.tab.all = 全部

journal.window.chrome.console.tab.errors = 错误

journal.window.chrome.console.tab.info = 信息

journal.window.chrome.console.tab.warnings = 警告

journal.window.chrome.day.zones.all = 这一天的时间使用 { $zones }

journal.window.chrome.day.zones.part = 这一天的部分时间使用 { $zones }

journal.window.chrome.log.read.failed = 无法读取那份日志。重新加载后再试。

journal.window.chrome.reload.hint = 重新加载后重试。

journal.window.chrome.report.action.cancel = 取消

journal.window.chrome.report.action.send = 继续前往支持

journal.window.chrome.report.app.label = 应用

journal.window.chrome.report.button.label = 报告此项

journal.window.chrome.report.default.subject = 仪表盘错误

journal.window.chrome.report.error.code.label = 错误代码

journal.window.chrome.report.privacy.note = 你将在支持网站上描述这个问题。你在那里发送表单之前，不会有任何内容离开这个 journal。

journal.window.chrome.report.recent.label = 最近的错误日志行

journal.window.chrome.report.route.label = 页面

journal.window.chrome.report.title = 检查这份报告

journal.window.chrome.retry = 重试

journal.window.chrome.section.error = 无法加载这个部分

journal.window.chrome.still.working = 仍在进行…

journal.window.chrome.unknown.error = 出了点问题。重新加载后再试。

journal.window.chrome.view.status.document.title = { $view ->
        [agents] 智能体 - journal
        [activities] 活动 - journal
        [backup] 备份 - journal
        [body] 身体 - journal
        [curation] 建议 - journal
        [entities] 实体 - journal
        [health] 状态 - journal
        [home] 今天 - journal
        [import] 导入 - journal
        [map] 地图 - journal
        [more] 更多 - journal
        [network] 网络 - journal
        [search] 搜索 - journal
        [settings] 设置 - journal
        [sources] 来源 - journal
        [speakers] 说话人 - journal
        [stats] 统计 - journal
        [support] 支持 - journal
        [thinking] 思考 - journal
        [transcripts] 转写 - journal
        [year] 年 - journal
       *[other] { $fallback_label } - journal
    }

journal.window.chrome.zone.time = { $label } 时间

journal.window.content.action.heading = ### { $action }，由 { $actor }

journal.window.content.action.parameters = **参数：**

journal.window.content.action.source = **来源：** { $source }

journal.window.content.action.talent = **talent：** [{ $id }](/app/thinking/#runs/run/{ $id })

journal.window.content.action.time = **时间：** { $time }

journal.window.content.action.unknown = 未知

journal.window.content.activity.field.activity = - 活动：{ $value }

journal.window.content.activity.field.day = - 日期：{ $value }

journal.window.content.activity.field.description = - 描述：{ $value }

journal.window.content.activity.field.details = - 详细信息：{ $value }

journal.window.content.activity.field.facet = - 分面：{ $value }

journal.window.content.activity.field.kind = - 种类：{ $value }

journal.window.content.activity.field.level = - 最近一次有交互的段的活动级别：{ $value }

journal.window.content.activity.field.time = - 时间：{ $value }

journal.window.content.activity.hidden = - 已隐藏：是

journal.window.content.activity.omitted = 并非与这项活动一起保存的全部内容都放进了这个条目。完整的活动记录里有全部内容。

journal.window.content.activity.role.attendee = - 参与者：{ $names }

journal.window.content.activity.role.heard = - 对话中：{ $names }

journal.window.content.activity.role.mentioned = - 被提及：{ $names }

journal.window.content.activity.role.other = - 参与情况：{ $names }

journal.window.content.activity.role.visible = - 屏幕上：{ $names }
journal.window.content.activity.role.photo = - 来自照片：{ $names }
journal.window.content.activity.role.camera = - 来自相机：{ $names }

journal.window.content.activity.saved.relation = 已保存的关系：{ $value }

journal.window.content.activity.topics = 主题：{ $topics }

journal.window.content.activity.untitled = 无标题活动

journal.window.content.body.attribution = 按 { $source } 的记录

journal.window.content.body.attribution.from = 按 { $source } 的记录，来自 { $by }

journal.window.content.body.attribution.values = { $attribution }：{ $values }

journal.window.content.body.heading = ## { $source } { $kind }：{ $label }

journal.window.content.body.kind.default = 经历

journal.window.content.body.span = { $start } 到 { $end }

journal.window.content.browser.app.paused = solstone 应用已暂停

journal.window.content.browser.context = 上下文：{ $details }

journal.window.content.browser.duration.d = { $days } 天

journal.window.content.browser.duration.dh = { $days } 天 { $hours } 小时

journal.window.content.browser.duration.h = { $hours } 小时

journal.window.content.browser.duration.hm = { $hours } 小时 { $minutes } 分钟

journal.window.content.browser.duration.m = { $minutes } 分钟

journal.window.content.browser.duration.s = { $seconds } 秒

journal.window.content.browser.language = 语言 { $lang }

journal.window.content.browser.media.playing = 正在播放媒体

journal.window.content.browser.media.playing.muted = 正在播放媒体，已静音

journal.window.content.browser.page.default = 浏览器页面

journal.window.content.browser.tab.age = 标签页至少已打开 { $duration }

journal.window.content.browser.tab.background = 后台标签页

journal.window.content.browser.tab.front = 前台标签页

journal.window.content.browser.tab.front.focused = 前台标签页，窗口已聚焦

journal.window.content.browser.tab.front.unfocused = 前台标签页，窗口未聚焦

journal.window.content.chat.speaker.assistant = 助手

journal.window.content.chat.speaker.human = 人

journal.window.content.chat.speaker.unknown = 未知

journal.window.content.chat.speaker.you = 你

journal.window.content.chat.turn = **{ $speaker }：** { $text }

journal.window.content.desktop.activity.field.app = 应用：{ $value }

journal.window.content.desktop.activity.field.app.id = app_id: { $value }

journal.window.content.desktop.activity.field.capability = 能力：{ $value }

journal.window.content.desktop.activity.field.cwd = cwd: { $value }

journal.window.content.desktop.activity.field.end = end_ms: { $value }

journal.window.content.desktop.activity.field.exe = exe: { $value }

journal.window.content.desktop.activity.field.kind = 种类：{ $value }

journal.window.content.desktop.activity.field.method = 方法：{ $value }

journal.window.content.desktop.activity.field.pane.title = pane_title: { $value }

journal.window.content.desktop.activity.field.path = 路径：{ $value }

journal.window.content.desktop.activity.field.session = 会话：{ $value }

journal.window.content.desktop.activity.field.start = start_ms: { $value }

journal.window.content.desktop.activity.field.state = 状态：{ $value }

journal.window.content.desktop.activity.field.status = 可用状态：{ $value }

journal.window.content.desktop.activity.field.stream = 数据流：{ $value }

journal.window.content.desktop.activity.field.title = 标题：{ $value }

journal.window.content.desktop.activity.field.url = 链接：{ $value }

journal.window.content.desktop.activity.field.window = 窗口：{ $value }

journal.window.content.desktop.activity.heading = 桌面活动

journal.window.content.document.absent = 本文档未说明

journal.window.content.document.asset.unnamed = 未命名资产

journal.window.content.document.detail.applies = 适用于：{ $value }

journal.window.content.document.detail.timing = 时机：{ $value }

journal.window.content.document.party.unnamed = 未命名当事人

journal.window.content.document.section.assets = 资产和财产

journal.window.content.document.section.conditions = 条件和触发条件

journal.window.content.document.section.dates = 重要日期

journal.window.content.document.section.overview = 概览

journal.window.content.document.section.parties = 当事人和角色

journal.window.content.document.section.provisions = 关键条款

journal.window.content.document.section.summary = 摘要

journal.window.content.entity.aka = **别名：** { $items }

journal.window.content.entity.description.none = *（没有可用的描述）*

journal.window.content.entity.name.unnamed = 未命名

journal.window.content.entity.tags = **标签：** { $items }

journal.window.content.entity.type.unknown = 未知

journal.window.content.event.created = **创建于：** { $date }

journal.window.content.event.heading.occurred = ### { $kind }：{ $title }

journal.window.content.event.heading.planned = ### 计划的 { $kind }：{ $title }

journal.window.content.event.participants.occurred = **参与者：** { $names }

journal.window.content.event.participants.planned = **预计参与者：** { $names }

journal.window.content.event.time.occurred = **发生时间：** { $start }

journal.window.content.event.time.occurred.range = **发生时间：** { $start } - { $end }

journal.window.content.event.time.scheduled = **安排时间：** { $start }

journal.window.content.event.time.scheduled.range = **安排时间：** { $start } - { $end }

journal.window.content.event.type.default = 事件

journal.window.content.import.attendees = 参与者：{ $attendees }

journal.window.content.import.book.by = ## { $book }，{ $author } 著

journal.window.content.import.book.unknown = 未知的书

journal.window.content.import.duration.min = { $minutes } 分钟

journal.window.content.import.event.untitled = 无标题日程

journal.window.content.import.links = 链接：{ $links }

journal.window.content.import.loc = 位置 { $location }

journal.window.content.import.location = 位置：{ $location }

journal.window.content.import.note.line = 笔记：{ $content }

journal.window.content.import.note.untitled = 无标题笔记

journal.window.content.import.page = 第 { $page } 页

journal.window.content.import.tags = 标签：{ $tags }

journal.window.content.objects.class.bird = 鸟

journal.window.content.objects.class.bottle = 瓶子

journal.window.content.objects.class.bowl = 碗

journal.window.content.objects.class.car = 汽车

journal.window.content.objects.class.cell.phone = 手机

journal.window.content.objects.class.cup = 杯子

journal.window.content.objects.class.laptop = 笔记本电脑

journal.window.content.objects.class.person = 人

journal.window.content.objects.class.tie = 领带

journal.window.content.objects.class.truck = 卡车

journal.window.content.objects.class.tv = 电视

journal.window.content.objects.count = { $name } ×{ $count }

journal.window.content.objects.line = **物体：** { $summary }

journal.window.content.observation.observed = - { $content }（测到：{ $day }）

journal.window.content.possible.name = 可能的名称：{ $name }

journal.window.content.protected.video.body = 一个 { $service } 窗口在屏幕上停留了大约 { $duration }，其间接收（屏幕和音频）已暂停。

journal.window.content.protected.video.body.app = 一个 { $service } 窗口在 { $app } 中停留了大约 { $duration }，其间接收（屏幕和音频）已暂停。

journal.window.content.protected.video.body.app.title = 一个 { $service } 窗口在 { $app } 中，标题为“{ $title }”，停留了大约 { $duration }，其间接收（屏幕和音频）已暂停。

journal.window.content.protected.video.body.title = 一个 { $service } 窗口在屏幕上，标题为“{ $title }”，停留了大约 { $duration }，其间接收（屏幕和音频）已暂停。

journal.window.content.protected.video.heading = ## 受保护的视频：{ $service }

journal.window.content.protected.video.minutes = { $quantity ->
   *[other] { $quantity } 分钟

}

journal.window.content.raw.screen.category = **类别：** { $category }

journal.window.content.raw.screen.meeting = **会议**（{ $platform }）

journal.window.content.raw.screen.participants = **参与者：**

journal.window.content.raw.screen.share = **屏幕共享：**

journal.window.content.raw.screen.share.by = **{ $presenter } 的屏幕共享：**

journal.window.content.raw.screen.unknown = 未知

journal.window.content.raw.screen.unknown.title = 未知

journal.window.content.screen.entities.heading = ## 实体

journal.window.content.screen.entities.none = 未说明

journal.window.content.screen.entity.default = 实体

journal.window.content.workout.calories = { $kcal } 千卡

journal.window.content.workout.distance = { $km } 公里

journal.window.content.workout.duration.h = { $hours } 小时

journal.window.content.workout.duration.hm = { $hours } 小时 { $minutes } 分钟

journal.window.content.workout.duration.m = { $minutes } 分钟

journal.window.content.workout.elapsed = 已用时 { $duration }

journal.window.content.workout.elevation = 累计爬升 { $m } 米

journal.window.content.workout.flag.commute = 通勤

journal.window.content.workout.flag.manual = 手动记录

journal.window.content.workout.heading = ## Strava 体能训练：{ $name }

journal.window.content.workout.hr.avg = 平均心率 { $avg } 次/分

journal.window.content.workout.hr.avg.max = 平均心率 { $avg } 次/分，最高 { $max } 次/分

journal.window.content.workout.hr.max = 最高心率 { $max } 次/分

journal.window.content.workout.more = 更多来自 Strava：

journal.window.content.workout.moving = 移动用时 { $duration }

journal.window.content.workout.name.default = 体能训练

journal.window.content.workout.power.avg = 平均功率 { $avg } W

journal.window.content.workout.power.avg.weighted = 平均功率 { $avg } W，加权 { $weighted } W

journal.window.content.workout.power.weighted = 加权功率 { $weighted } W

journal.window.content.workout.recorded = 按 Strava 的记录：{ $details }

journal.window.content.workout.started = 开始于 { $time }

journal.window.dashboard.lock.delete = 删除

journal.window.dashboard.lock.demo = 要公开展示这个仪表盘，先准备一份不带 PIN 的单独 journal 副本。

journal.window.dashboard.lock.enter = 确认

journal.window.dashboard.lock.forgot = 忘记 PIN？

journal.window.dashboard.lock.heading = 你的 journal 仪表盘已锁定

journal.window.dashboard.lock.import.hint = 解锁后会打开你的导入视图。

journal.window.dashboard.lock.memories = 你的记忆会留在你的 journal 中。

journal.window.dashboard.lock.now = 锁定

journal.window.dashboard.lock.now.hint = 立即锁定仪表盘

journal.window.dashboard.lock.prompt = 输入你的 journal PIN

journal.window.dashboard.lock.prompt.switched = 输入这个 journal 的 PIN

journal.window.dashboard.lock.recover = 在你的 journal 所在的设备上，打开 journal 应用并选择“清除仪表盘 PIN”。如果你的 journal 在电脑上，可以在那里运行这条命令。

journal.window.dashboard.lock.retry = 重试

journal.window.dashboard.lock.retry.detail = 检查与你的 journal 的连接后重试。

journal.window.dashboard.lock.switched = 这不是之前在这里的 journal。只有想打开这一个时，才输入 PIN。

journal.window.dashboard.lock.switched.check = 输入 PIN 之前，先确认这是哪个 journal。

journal.window.dashboard.lock.unavailable = 连不上你的 journal

journal.window.dashboard.lock.wait = 输错次数过多。稍等后再试。

journal.window.dashboard.lock.wrong = PIN 有误。再试一次。

journal.window.home.accessible.name.days.of.the.week = 一周的各天

journal.window.home.accessible.name.originals.pages = 原始文件页面

journal.window.home.accessible.name.which.day = 哪一天

journal.window.home.account.tab.today = 今天

journal.window.home.account.tab.yesterday = 昨天

journal.window.home.action.all.of.todays.activities = 今天的全部活动 →

journal.window.home.action.all.of.yesterdays.activities = 昨天的全部活动

journal.window.home.action.check.status = 检查状态

journal.window.home.action.copy = 复制

journal.window.home.action.how.this.was.written = 这是怎么写成的 →

journal.window.home.action.open.experiences = 打开经历

journal.window.home.action.open.it = 打开它 →

journal.window.home.action.open.your.week = 打开你的这一周 →

journal.window.home.action.see.health = 查看运行状况 →

journal.window.home.action.see.status = 查看状态 →

journal.window.home.action.see.the.run = 查看这次运行 →

journal.window.home.action.undo = 撤销

journal.window.home.action.what.it.fixes = 修复了什么 ↗

journal.window.home.activity.source.browser = 来自你的浏览器

journal.window.home.activity.source.browser.named = 来自你的浏览器（{ $device }）

journal.window.home.activity.source.computer = 来自你的电脑

journal.window.home.activity.source.computer.named = 来自你的电脑（{ $device }）

journal.window.home.activity.source.ipad = 来自你的 ipad

journal.window.home.activity.source.ipad.named = 来自你的 ipad（{ $device }）

journal.window.home.activity.source.iphone = 来自你的 iphone

journal.window.home.activity.source.iphone.named = 来自你的 iphone（{ $device }）

journal.window.home.activity.source.mac = 来自你的 mac

journal.window.home.activity.source.mac.named = 来自你的 mac（{ $device }）

journal.window.home.activity.source.phone = 来自你的手机

journal.window.home.activity.source.phone.named = 来自你的手机（{ $device }）

journal.window.home.activity.source.phrase = 来自你的{ $slot1 }{ $kind }

journal.window.home.activity.source.phrase.named = 来自你的{ $slot1 }{ $kind }{ $slot2 }（{ $device }）

journal.window.home.activity.source.tablet = 来自你的平板电脑

journal.window.home.activity.source.tablet.named = 来自你的平板电脑（{ $device }）

journal.window.home.activity.source.terminal = 来自你的终端

journal.window.home.activity.source.terminal.named = 来自你的终端（{ $device }）

journal.window.home.activity.source.watch = 来自你的手表

journal.window.home.activity.source.watch.named = 来自你的手表（{ $device }）

journal.window.home.activity.title.fallback = 无标题活动

journal.window.home.attention.agent.errors.count = { $quantity ->
   *[other] 今天 { $count } 个智能体错误。问问发生了什么

}

journal.window.home.attention.heading = 等你处理

journal.window.home.attention.import.complete = 导入已完成。

journal.window.home.body.account.mindfulness = 正念

journal.window.home.body.account.sleep = 睡眠

journal.window.home.body.activity.line = { $arrangement ->
       *[untimed-no-distance-no-source-intact] { $activity }。
        [untimed-no-distance-no-source-part-removed] { $activity }，其中一部分已移除。
        [untimed-no-distance-logged-intact] { $activity }，由你记录。
        [untimed-no-distance-logged-part-removed] { $activity }，由你记录，其中一部分已移除。
        [untimed-no-distance-recorded-intact] { $activity }，来自 { $source_names }。
        [untimed-no-distance-recorded-part-removed] { $activity }，来自 { $source_names }，其中一部分已移除。
        [untimed-distance-no-source-intact] { $activity }，{ $distance }。
        [untimed-distance-no-source-part-removed] { $activity }，{ $distance }，其中一部分已移除。
        [untimed-distance-logged-intact] { $activity }，{ $distance }，由你记录。
        [untimed-distance-logged-part-removed] { $activity }，{ $distance }，由你记录，其中一部分已移除。
        [untimed-distance-recorded-intact] { $activity }，{ $distance }，来自 { $source_names }。
        [untimed-distance-recorded-part-removed] { $activity }，{ $distance }，来自 { $source_names }，其中一部分已移除。
        [start-no-distance-no-source-intact] { $activity }，开始于 { $started_at }。
        [start-no-distance-no-source-part-removed] { $activity }，开始于 { $started_at }，其中一部分已移除。
        [start-no-distance-logged-intact] { $activity }，开始于 { $started_at }，由你记录。
        [start-no-distance-logged-part-removed] { $activity }，开始于 { $started_at }，由你记录，其中一部分已移除。
        [start-no-distance-recorded-intact] { $activity }，开始于 { $started_at }，来自 { $source_names }。
        [start-no-distance-recorded-part-removed] { $activity }，开始于 { $started_at }，来自 { $source_names }，其中一部分已移除。
        [start-distance-no-source-intact] { $activity }，开始于 { $started_at }，{ $distance }。
        [start-distance-no-source-part-removed] { $activity }，开始于 { $started_at }，{ $distance }，其中一部分已移除。
        [start-distance-logged-intact] { $activity }，开始于 { $started_at }，{ $distance }，由你记录。
        [start-distance-logged-part-removed] { $activity }，开始于 { $started_at }，{ $distance }，由你记录，其中一部分已移除。
        [start-distance-recorded-intact] { $activity }，开始于 { $started_at }，{ $distance }，来自 { $source_names }。
        [start-distance-recorded-part-removed] { $activity }，开始于 { $started_at }，{ $distance }，来自 { $source_names }，其中一部分已移除。
        [range-no-distance-no-source-intact] { $activity }，{ $started_at } 到 { $ended_at }。
        [range-no-distance-no-source-part-removed] { $activity }，{ $started_at } 到 { $ended_at }，其中一部分已移除。
        [range-no-distance-logged-intact] { $activity }，{ $started_at } 到 { $ended_at }，由你记录。
        [range-no-distance-logged-part-removed] { $activity }，{ $started_at } 到 { $ended_at }，由你记录，其中一部分已移除。
        [range-no-distance-recorded-intact] { $activity }，{ $started_at } 到 { $ended_at }，来自 { $source_names }。
        [range-no-distance-recorded-part-removed] { $activity }，{ $started_at } 到 { $ended_at }，来自 { $source_names }，其中一部分已移除。
        [range-distance-no-source-intact] { $activity }，{ $started_at } 到 { $ended_at }，{ $distance }。
        [range-distance-no-source-part-removed] { $activity }，{ $started_at } 到 { $ended_at }，{ $distance }，其中一部分已移除。
        [range-distance-logged-intact] { $activity }，{ $started_at } 到 { $ended_at }，{ $distance }，由你记录。
        [range-distance-logged-part-removed] { $activity }，{ $started_at } 到 { $ended_at }，{ $distance }，由你记录，其中一部分已移除。
        [range-distance-recorded-intact] { $activity }，{ $started_at } 到 { $ended_at }，{ $distance }，来自 { $source_names }。
        [range-distance-recorded-part-removed] { $activity }，{ $started_at } 到 { $ended_at }，{ $distance }，来自 { $source_names }，其中一部分已移除。
    }

journal.window.home.body.time.with.day = { $day }{ $slot1 }{ $time }{ $slot2 }

journal.window.home.briefing.expected.time = 昨天的内容通常在上午 10 点前写好。

journal.window.home.briefing.late.hour.count = { $quantity ->
   *[other] 晚了 { $hours } 小时。

}

journal.window.home.briefing.written.timestamp = 写于 { $written_at }

journal.window.home.button.label.show.all = 显示全部 →

journal.window.home.button.label.try.again = 重试

journal.window.home.connections.events.count = { $quantity ->
   *[other] { $count } 个事件

}

journal.window.home.connections.evidence.transcription = 转写为“{ $label }”

journal.window.home.connections.horizon.day = 根据在同一地点停留的时段得出的关联，最早追溯到 { $day }。

journal.window.home.connections.horizon.earlier.days = { $quantity ->
   *[other] 更早的 { $earlier_days } 天仍在你的 journal 里；这些关联还没有建立。

}

journal.window.home.connections.mentions.count = { $quantity ->
   *[other] 你的 journal 里提到了 { $count } 个名字

}

journal.window.home.connections.moments.count = { $quantity ->
    *[other] { $count } 个时刻

}

journal.window.home.connections.moments.recent.count = { $quantity ->
   *[other] { $count } 个时刻 · 最近是 { $day }

}

journal.window.home.device.last.added.day = { $quantity ->
   *[other] { $name } 上的 solstone 应用上次向你的 journal 添加内容是 { $count } 天前。

}

journal.window.home.device.last.added.hour = { $quantity ->
   *[other] { $name } 上的 solstone 应用上次向你的 journal 添加内容是 { $count } 小时前。

}

journal.window.home.device.last.added.minute = { $quantity ->
   *[other] { $name } 上的 solstone 应用上次向你的 journal 添加内容是 { $count } 分钟前。

}

journal.window.home.device.last.added.month = { $quantity ->
   *[other] { $name } 上的 solstone 应用上次向你的 journal 添加内容是 { $count } 个月前。

}

journal.window.home.device.last.added.second = { $quantity ->
   *[other] { $name } 上的 solstone 应用上次向你的 journal 添加内容是 { $count } 秒前。

}

journal.window.home.device.last.added.week = { $quantity ->
   *[other] { $name } 上的 solstone 应用上次向你的 journal 添加内容是 { $count } 周前。

}

journal.window.home.device.paired = 在{ $slot1 }{ $name }{ $slot2 }上的 solstone 应用已配对。

journal.window.home.device.paired.awaiting = 在{ $slot1 }{ $name }{ $slot2 }上的 solstone 应用已配对。你分享给它的内容大约每 5 分钟送到你的 journal。

journal.window.home.disclosure.label.what.this.summary.covers = 这份摘要涵盖的内容

journal.window.home.download.speech.progress = 正在下载语音模型 · { $downloaded_gb } GB，共 { $total_gb } GB

journal.window.home.download.thinking.progress = 正在下载本机模型 · { $downloaded_gb } GB，共 { $total_gb } GB

journal.window.home.first.segment.arrived = 你的第一段来自{ $slot1 }{ $time }，已经到了。

journal.window.home.first.segment.pending = 你的第一段来自{ $slot1 }{ $time }，已经到了。思考还没处理到这一段。

journal.window.home.first.segment.read = 你的第一段来自{ $slot1 }{ $time }，已经到了，而且思考已经读过它。

journal.window.home.health.age.just.now = 刚刚

journal.window.home.health.attention.count = { $quantity ->
   *[other] { $count } 件事需要你处理

}

journal.window.home.health.awaiting.first.headline = 你的其中一台设备上的 solstone 应用还没有向你的 journal 添加任何内容。

journal.window.home.health.backlog.day.needs.help = journal 中有一天的处理需要帮忙。

journal.window.home.health.device.age = { $device }（{ $age }）

journal.window.home.health.device.setup = 设置一台 →

journal.window.home.health.device.sources = { $device }（{ $sources }）

journal.window.home.health.devices.view = 查看设备 →

journal.window.home.health.empty.registry.headline = 还没有设备在运行 solstone 应用。设置一台，开始使用你的 journal。

journal.window.home.health.no.eligible.headline = 你的设备目前都没有把 solstone 应用设置成可以向你的 journal 添加内容。

journal.window.home.health.not.yet.active.headline = solstone 应用正在向你的 journal 添加内容。

journal.window.home.health.quiet.devices = { $quantity ->
   *[other] 有 { $count } 台设备最近没有向你的 journal 添加内容：{ $devices }。

}

journal.window.home.health.quiet.elapsed.day = { $quantity ->
   *[other] { $device } 已经 { $count } 天没有向你的 journal 添加内容。

}

journal.window.home.health.quiet.elapsed.hour = { $quantity ->
   *[other] { $device } 已经 { $count } 小时没有向你的 journal 添加内容。

}

journal.window.home.health.quiet.elapsed.just.now = { $device } 刚刚向你的 journal 添加了内容。

journal.window.home.health.quiet.elapsed.minute = { $quantity ->
   *[other] { $device } 已经 { $count } 分钟没有向你的 journal 添加内容。

}

journal.window.home.health.quiet.elapsed.month = { $quantity ->
   *[other] { $device } 已经 { $count } 个月没有向你的 journal 添加内容。

}

journal.window.home.health.quiet.elapsed.second = { $quantity ->
   *[other] { $device } 已经 { $count } 秒没有向你的 journal 添加内容。

}

journal.window.home.health.quiet.elapsed.week = { $quantity ->
   *[other] { $device } 已经 { $count } 周没有向你的 journal 添加内容。

}

journal.window.home.health.quiet.one.unknown = { $device }{ $slot1 }最近没有向你的 journal 添加内容。

journal.window.home.health.ready = 一切正常

journal.window.home.health.residue.headline = 现在没有事情需要你处理。

journal.window.home.health.unavailable.headline = 你的设备状态目前不清楚。

journal.window.home.health.unnamed.idle.issue = 你的其中一台设备上的 solstone 应用最近没有向你的 journal 添加任何内容。

journal.window.home.health.upload.devices = { $quantity ->
   *[other] 你的 journal 无法接受来自 { $count } 台设备的上传：{ $devices }。

}

journal.window.home.held.activity.safety.check = 活动处理因安全检查而暂留。

journal.window.home.held.all.safety.check = 全部已排队的工作因安全检查而暂留。

journal.window.home.held.daily.safety.check = 每日处理因安全检查而暂留。

journal.window.home.held.flush.safety.check = 活动收尾处理因安全检查而暂留。

journal.window.home.held.queued.safety.check = 已排队的处理因安全检查而暂留。

journal.window.home.held.search.safety.check = 搜索更新因安全检查而暂留。

journal.window.home.held.segment.safety.check = 段处理因安全检查而暂留。

journal.window.home.held.weekly.safety.check = 每周回顾因安全检查而暂留。

journal.window.home.integrity.incomplete.days = { $quantity ->
   *[other] 完整性检查共需检查 { $total } 天，检查了 { $checked } 天后停止。

}

journal.window.home.integrity.incomplete.unreadable = { $quantity ->
   *[other] 完整性检查期间有 { $count } 天无法读取。

}

journal.window.home.integrity.issue.checksum.mismatch = { $quantity ->
   *[other] 有 { $count } 个原始文件在磁盘上发生了更改。

}

journal.window.home.integrity.issue.damaged.core = { $quantity ->
   *[other] 有 { $count } 个 journal 记录文件无法读取。

}

journal.window.home.integrity.issue.damaged.transcript = { $quantity ->
   *[other] 有 { $count } 个已保存的转写或日志文件含有损坏的行。

}

journal.window.home.integrity.issue.heal.recurrence = 你的 journal 本周已不得不自我修复不止一次。

journal.window.home.integrity.issue.low.disk = 你的 journal 所在位置的空间所剩不多。

journal.window.home.integrity.issue.missing.original = { $quantity ->
   *[other] 有 { $count } 段缺少原始文件，且没有删除记录。

}

journal.window.home.integrity.issue.quarantined.ingest = { $quantity ->
   *[other] 有 { $count } 个传入文件已暂放。

}

journal.window.home.integrity.issue.search = 搜索无法完成更新。

journal.window.home.integrity.issue.search.check.overdue = 每日搜索检查最近没有完成。

journal.window.home.integrity.issue.search.edges.failed = 供搜索使用的关联更新无法完成。

journal.window.home.integrity.issue.search.newer.generation = 搜索需要较新版本的 journal 才能更新。

journal.window.home.integrity.issue.search.prune.guarded = 搜索仍留着已移除日期的条目。

journal.window.home.integrity.issue.search.repeated.rebuild = 搜索本周已不得不重新构建不止一次。

journal.window.home.integrity.issue.zero.byte = { $quantity ->
   *[other] 有 { $count } 个原始文件在磁盘上是空的。

}

journal.window.home.integrity.not.checked.yet = 还没有运行过完整性检查。

journal.window.home.integrity.unavailable = 无法读取最近一次完整性检查。

journal.window.home.languages.unsupported.body = 我们很重视{ $language }，正在努力实现完整支持。这里的按钮和菜单不会随你的 journal 语言设置变化；从 journal 应用打开此视图，或在 linux 上运行 "solstone journal open" 时，它们会跟随你的电脑语言。将{ $language }语音转写成文字还没准备好，所以这类转写内容无法阅读。

journal.window.home.languages.unsupported.heading = solstone 现在有{ $language }版了

journal.window.home.languages.unsupported.tell = 我们想知道哪些对你有用，哪些还不行。随时可以在支持页面用“创建报告”告诉我们。

journal.window.home.link.label.all.connections = 全部关联 →

journal.window.home.link.label.cancel.on.the.thinking.page = 在思考页取消 →

journal.window.home.link.label.check.journal.status = 检查 journal 状态 →

journal.window.home.link.label.check.system.health = 检查系统运行状况 →

journal.window.home.link.label.health = 运行状况 →

journal.window.home.link.label.name.voices.in.speakers = 在说话人页命名声音 →

journal.window.home.link.label.other.agents.and.pairing.codes = 其他智能体和配对码 →

journal.window.home.link.label.pair.a.device = 配对设备 →

journal.window.home.link.label.try.again.on.the.thinking.page = 在思考页重试 →

journal.window.home.narrative.coverage.batch.counts = { $segment_quantity ->
    *[other] 涵盖本次更新中 { $batch_segments } 个条目里的 { $processed_segments } 个，以及 { $batch_activities } 项{ $activity_quantity ->
        *[other] 活动
    }里的 { $processed_activities } 项。
}

journal.window.home.narrative.coverage.clock = 这是你的 journal 处理它们的时间，不是它们发生的时间。

journal.window.home.narrative.coverage.overlap = 条目可能重叠；这不是全天摘要。

journal.window.home.narrative.coverage.started = 包含自 { $start_time } 以来处理的条目。

journal.window.home.narrative.updated.timestamp = 更新于 { $updated_at }

journal.window.home.needs.device.one = { $name }{ $slot1 }连不上你的 journal。

journal.window.home.needs.devices.named = { $quantity ->
   *[other] 有 { $count } 台设备连不上你的 journal：{ $names }。

}

journal.window.home.needs.devices.unnamed = { $quantity ->
   *[other] 有 { $count } 台设备连不上你的 journal。

}

journal.window.home.needs.devices.unnamed.count = { $quantity ->
   *[other] { $count } 台未命名设备

}

journal.window.home.needs.sources.failing = 你的其中一台设备上的 solstone 应用向你的 journal 添加{ $slot1 }{ $sources }{ $slot2 }时遇到了问题。

journal.window.home.needs.voice.candidate.ready = 你的 journal 可能找到了你的声音。播放几个样本，说说是不是你。

journal.window.home.needs.voice.damaged = 无法读取你保存的声音。到说话人页移除后，重新教 journal 识别你的声音。

journal.window.home.needs.voice.declined.template = 你的声音还没有设置好。你的 journal 会在{ $slot1 }{ $date }之后再查找，你也可以现在教它。

journal.window.home.needs.voice.needs.more.audio = 你的声音还没有设置好。你的 journal 每天查找它，你也可以现在教它。

journal.window.home.needs.voice.next.look.date = { $month }{ $slot2 }{ $day }日{ $slot1 }（{ $weekday }）

journal.window.home.needs.voice.too.short.or.mixed = 你的声音还没有设置好。到目前为止，你说过的话大多很短，或和其他声音混在一起，所以教它最有帮助。

journal.window.home.needs.voice.unusable = 无法根据现有内容设置你的声音。在说话人页教它。

journal.window.home.night.briefing.not.written = 昨天还没有写好。

journal.window.home.night.gap.additional = { $quantity ->
   *[other] …还有 { $count } 次没有完成。

}

journal.window.home.night.gap.runs.failed = { $quantity ->
   *[other] 有 { $count } 次 { $label } 运行没有完成。

}

journal.window.home.night.gap.runs.failed.briefing = { $quantity ->
   *[other] 有 { $count } 次每日简报运行没有完成。

}

journal.window.home.night.gap.runs.failed.documents = { $quantity ->
   *[other] 有 { $count } 次文档运行没有完成。

}

journal.window.home.night.gap.runs.lost = { $quantity ->
   *[other] 有 { $count } 次 { $label } 运行未能启动。

}

journal.window.home.night.gap.runs.lost.briefing = { $quantity ->
   *[other] 有 { $count } 次每日简报运行未能启动。

}

journal.window.home.night.gap.runs.lost.documents = { $quantity ->
   *[other] 有 { $count } 次文档运行未能启动。

}

journal.window.home.night.notes.not.written = 昨天的笔记没有全部写好。

journal.window.home.night.processing.did.not.finish = 有些夜间处理没有完成。

journal.window.home.night.review.did.not.finish = 夜间检查没有完成。

journal.window.home.night.status.unavailable = 昨天的处理状态不可用。

journal.window.home.night.work.did.not.finish = 有些夜间工作没有完成。

journal.window.home.originals.bulk.limit = 一次最多选择 { $selection_limit } 项。没有删除任何内容。

journal.window.home.originals.bulk.selection.count = { $quantity ->
   *[other] 已选 { $selected_count } 项

}

journal.window.home.originals.bulk.selection.over.cap = 已选 { $selected_count } 项。一次操作最多涵盖 { $selection_limit } 项。

journal.window.home.originals.card.page.total = { $quantity ->
   *[other] 本页：{ $original_count } 个原始文件 · { $size }

}

journal.window.home.originals.confirm.bulk.delete.first = 这会删除 { $original_count } 个原始文件。

journal.window.home.originals.confirm.bulk.delete.third = 其他内容不会一并删除。

journal.window.home.originals.confirm.bulk.trash.third = 它们会在回收站里等待，然后回收站会抹掉它们，空间也会随之释放。

journal.window.home.originals.confirm.bulk.trash.until.erase.first = 这会把 { $original_count } 个原始文件移到回收站。

journal.window.home.originals.confirm.bulk.trash.until.erase.fourth = 在那之前你可以恢复它们。

journal.window.home.originals.confirm.bulk.trash.until.erase.third = { $days_quantity ->
   *[other] 回收站会在 { $retention_days } 天后抹掉它们，空间也会在那时释放。

}

journal.window.home.originals.confirm.delete.action = { $quantity ->
   *[other] 删除它们

}

journal.window.home.originals.confirm.delete.default.stream.first = { $quantity ->
   *[other] 这会删除来自 { $date_and_time } 的 { $original_count } 个原始文件。

}

journal.window.home.originals.confirm.delete.heading = { $quantity ->
   *[other] 删除所选原始文件？

}

journal.window.home.originals.confirm.delete.named.stream.first = { $quantity ->
   *[other] 这会删除来自 { $date_and_time } · { $stream_name } 的 { $original_count } 个原始文件。

}

journal.window.home.originals.confirm.delete.named.stream.fourth = 无法撤销。

journal.window.home.originals.confirm.delete.named.stream.second = 你的备份里有一份副本，无法从这里检查。

journal.window.home.originals.confirm.delete.named.stream.third = { $quantity ->
   *[other] 其他内容不会一并删除。

}

journal.window.home.originals.confirm.mixed.delete.first = { $quantity ->
   *[other] 将要删除的原始文件，已由你的备份复制到了设备之外。

}

journal.window.home.originals.confirm.mixed.delete.third = { $quantity ->
   *[other] 删除操作无法撤销。

}

journal.window.home.originals.confirm.mixed.summary = 这会删除这些原始文件中的 { $deleted_count } 个，并把 { $trashed_count } 个移到回收站。其他内容不会一并删除或移入回收站。

journal.window.home.originals.confirm.mixed.trash.first = { $quantity ->
   *[other] 移到回收站的部分会在那里等待，之后由回收站抹掉，空间也会随之释放。
}

journal.window.home.originals.confirm.mixed.trash.until.erase.first = { $quantity ->
   *[other] 将移到回收站的部分会在 { $days_quantity ->
      *[other] { $retention_days } 天
   }后被抹掉，空间也会在那时释放。
}

journal.window.home.originals.confirm.trash.named.stream.third = { $quantity ->
   *[other] 移到回收站的原始文件会在那里等待，之后由回收站抹掉，空间也会随之释放。
}

journal.window.home.originals.confirm.trash.until.erase.default.stream.first = { $quantity ->
   *[other] 这会把来自 { $date_and_time } 的 { $original_count } 个原始文件移到回收站。

}

journal.window.home.originals.confirm.trash.until.erase.named.stream.first = { $quantity ->
   *[other] 这会把来自 { $date_and_time } · { $stream_name } 的 { $original_count } 个原始文件移到回收站。

}

journal.window.home.originals.confirm.trash.until.erase.named.stream.fourth = { $quantity ->
   *[other] 在那之前你可以恢复原始文件。
}

journal.window.home.originals.confirm.trash.until.erase.named.stream.third = { $quantity ->
   *[other] 回收站会在 { $days_quantity ->
      *[other] { $retention_days } 天
   }后抹掉移入的原始文件，空间也会在那时释放。
}

journal.window.home.originals.copy.bulk.clear = 清除选择

journal.window.home.originals.copy.bulk.delete = 删除所选

journal.window.home.originals.copy.bulk.keep = 保留所选

journal.window.home.originals.copy.bulk.select.all = 选择本页

journal.window.home.originals.copy.card.empty = 没有事情在等你。

journal.window.home.originals.copy.card.loading = 正在加载原始文件…

journal.window.home.originals.copy.card.subhead = 已标记待删除的原始音频和视频，以及删除未完成而留下的内容。在你说可以之前，这里标记的内容不会被删除。

journal.window.home.originals.copy.card.support = 联系支持寻求帮助

journal.window.home.originals.copy.card.too.large = 这项的删除详情太大，无法在这里检查。

journal.window.home.originals.copy.card.unavailable = 无法加载这个列表。

journal.window.home.originals.copy.confirm.cancel = 取消

journal.window.home.originals.copy.confirm.go.trash = 移到回收站

journal.window.home.originals.copy.confirm.recover.body = 这会完成每一个中途停止的删除。还没删除的原始文件会回到它的段里。其余的保持已删除，你的保留设置标记的那些在回收站里。

journal.window.home.originals.copy.confirm.recover.go = 完成删除

journal.window.home.originals.copy.confirm.recover.heading = 要完成已停止的删除吗？

journal.window.home.originals.copy.done.clause.halted = 它停在了那里。

journal.window.home.originals.copy.done.clause.nothing.deleted = 没有删除任何内容。

journal.window.home.originals.copy.done.declined.failed = 无法把它从列表中去掉，所以它还在。没有删除任何内容。

journal.window.home.originals.copy.done.declined.unknown = 没有删除任何内容。不清楚它是否还在列表上。

journal.window.home.originals.copy.done.kept.offload = 暂时保留。下次备份之后它会再出现。

journal.window.home.originals.copy.done.kept.policy = 暂时保留。这部分列表下次重建时，它会再出现。

journal.window.home.originals.copy.done.open.trash = 打开回收站

journal.window.home.originals.copy.done.recover.failed = 无法完成它们。剩下的仍在那里。

journal.window.home.originals.copy.done.recover.unknown = 完成操作在能确认结果之前就停了。不清楚完成了什么。

journal.window.home.originals.copy.done.recovered = 先前停止的那些删除现在已经完成。

journal.window.home.originals.copy.done.recovered.leftover = 有一些已经完成。至少还有一个已停止的删除仍在等待。

journal.window.home.originals.copy.done.recovered.none = 没有剩下要完成的了。

journal.window.home.originals.copy.done.unknown = 删除在能确认结果之前就停了。不清楚删除了什么、没删除什么。

journal.window.home.originals.copy.failed.badge = 没有完成

journal.window.home.originals.copy.failed.body = 你开始的一次删除中途停了。完成它会把还没删除的原始文件放回去，其余的保持已删除。

journal.window.home.originals.copy.failed.finish = 完成删除

journal.window.home.originals.copy.operation.completed = 删除已完成。

journal.window.home.originals.copy.operation.held = 删除还没有完全完成。

journal.window.home.originals.copy.operation.record.unavailable = 删除记录不可用。

journal.window.home.originals.copy.operation.refused = 删除没有开始。

journal.window.home.originals.copy.operation.running = 删除正在进行。

journal.window.home.originals.copy.operation.stop = 停止删除

journal.window.home.originals.copy.operation.stop.pending = 正在请求停止。

journal.window.home.originals.copy.operation.stopping = 已请求停止。正在等待这项工作完成。

journal.window.home.originals.copy.operation.submitting = 正在发送你的删除请求。

journal.window.home.originals.copy.operation.unavailable = 无法检查当前结果。

journal.window.home.originals.copy.operation.unknown = 不清楚删除了什么、没删除什么。

journal.window.home.originals.copy.page.selection = 选择适用于本页，换页时会清除。

journal.window.home.originals.copy.row.delete = 删除原始文件

journal.window.home.originals.copy.row.keep = 暂时保留

journal.window.home.originals.heading.count = { $quantity ->
   *[other] 原始文件 · { $count } 项

}

journal.window.home.originals.page.item.range = 第 { $first_item }–{ $last_item } 项，共 { $total_items } 项

journal.window.home.originals.receipt.deleted = { $quantity ->
   *[other] 已删除 { $original_count } 个原始文件。

}

journal.window.home.originals.receipt.kept = { $quantity ->
   *[other] 暂时保留了 { $original_count } 个。

}

journal.window.home.originals.receipt.moved.to.trash = { $quantity ->
   *[other] 已把 { $original_count } 个原始文件移到回收站。

}

journal.window.home.originals.receipt.none.deleted = { $quantity ->
   *[other] 无法删除所选原始文件。没有删除任何内容。

}

journal.window.home.originals.receipt.not.kept = { $quantity ->
   *[other] 还有 { $remaining_count } 个无法从列表中去掉，所以它们还留着。

}

journal.window.home.originals.receipt.not.removed = { $quantity ->
   *[other] 还有 { $remaining_count } 个无法删除。

}

journal.window.home.originals.receipt.refused.named = { $original_name }：{ $reason }

journal.window.home.originals.receipt.refused.reason = { $reason }

journal.window.home.originals.receipt.space.after.erase = { $quantity ->
   *[other] 将在 { $erase_day } 抹掉，空间也会在那时释放。你也可以在回收站里提前抹掉。
}

journal.window.home.originals.receipt.space.without.erase.day = { $quantity ->
   *[other] 从回收站抹掉时，空间会释放。
}

journal.window.home.originals.row.contents.count = { $quantity ->
   *[other] { $original_count } 个原始文件 · { $size }

}

journal.window.home.originals.row.copied.by.backup = { $quantity ->
   *[other] { $original_count } 个原始文件已由你的备份复制到设备之外。

}

journal.window.home.originals.row.copied.by.backup.detail = { $quantity ->
   *[other] 没有办法检查它们是否还在那里。

}

journal.window.home.originals.row.identity.stream = { $date_and_time } · { $stream_name }

journal.window.home.originals.row.marked.by.retention = { $quantity ->
   *[other] { $original_count } 个原始文件已由你的保留设置标记。

}

journal.window.home.originals.row.marked.by.retention.detail = 这部分列表每天重建。

journal.window.home.originals.row.nothing.else.goes = { $quantity ->
   *[other] 其他内容不会一并移除。

}

journal.window.home.originals.selection.label = { $checkbox } 选择此项

journal.window.home.response.briefing.invalid = 简报响应格式错误

journal.window.home.response.pulse.failed = 无法加载 Pulse

journal.window.home.response.pulse.invalid = Pulse 响应格式错误

journal.window.home.response.yesterday.failed = 无法加载昨天。

journal.window.home.section.heading.connections = 关联

journal.window.home.section.heading.getting.started = 开始使用

journal.window.home.section.heading.next = 下一个

journal.window.home.section.heading.your.week = 你的一周

journal.window.home.security.device = 在{ $slot1 }{ $device }{ $slot2 }上的 solstone 应用缺少一项安全修复。将其更新到{ $slot3 }{ $version }{ $slot4 }或更高版本。

journal.window.home.security.journal = 你的 journal 缺少一项安全修复。将其更新到{ $slot1 }{ $version }{ $slot2 }或更高版本。

journal.window.home.security.unnamed.device = 你的其中一台设备上的 solstone 应用缺少一项安全修复。将其更新到 { $version } 或更高版本。

journal.window.home.setup.action.choose = 选择 →

journal.window.home.setup.action.finish = 完成 →

journal.window.home.setup.agent.choose.connector = 在{ $slot1 }{ $agent } 里，选择

journal.window.home.setup.agent.description = 让{ $slot1 }{ $agent }{ $slot2 }或其他智能体读取你的 journal。

journal.window.home.setup.phone.download = 前往{ $slot1 }{ $site }，在手机上安装 solstone，然后与你的 journal 配对。

journal.window.home.setup.speech.package.repair = 修复或重新安装 journal 应用，然后重新启动你的 journal。

journal.window.home.shape.duplicates.count = { $quantity ->
   *[other] { $count } 个可能的重复项

}

journal.window.home.shape.heading = 可以整理了

journal.window.home.shape.originals.count = { $quantity ->
   *[other] { $count } 个原始文件待检查

}

journal.window.home.shape.suggestions.count = { $quantity ->
   *[other] { $count } 条建议待检查

}

journal.window.home.shape.voice.candidate = 检查这是不是你的声音

journal.window.home.shape.voice.teach = 教 journal 识别你的声音

journal.window.home.status.backup.attention = 加密备份需要处理。

journal.window.home.status.backup.auth.failed = 备份密钥无法打开你的备份目的地。在状态中检查备份。

journal.window.home.status.device.active = { $device } · { $relative }

journal.window.home.status.device.awaiting = { $device } · 尚未添加内容

journal.window.home.status.device.quiet = { $device } · 已有 { $age } 未上传

journal.window.home.status.device.turned.away = { $device } · 已拒收上传

journal.window.home.status.devices.awaiting.count = { $quantity ->
   *[other] { $count } 台设备尚未添加任何内容
}

journal.window.home.status.devices.none = 还没有已配对的设备。

journal.window.home.status.devices.pair = 配对设备

journal.window.home.status.headline.quiet = 目前都安静

journal.window.home.status.headline.ready.empty = 你的 journal 已就绪

journal.window.home.status.headline.uncertain = 现在无法确认全部情况。

journal.window.home.status.import.action = 检查并确认

journal.window.home.status.import.more.count = { $quantity ->
   *[other] 还有 { $count } 个

}

journal.window.home.status.import.ready = { $source } · 可以检查了

journal.window.home.status.import.swept.note = 等待中的副本到达一小时后，你的 journal 会将其移除。

journal.window.home.status.import.waiting.note = 开始之前可以检查了。

journal.window.home.status.search.attention = 搜索需要处理。

journal.window.home.status.service.restarting = { $service } 不断停止并重新启动。

journal.window.home.status.service.stopped = { $service } 已停止，而且没有自行重新启动。

journal.window.home.status.transcripts.today = 在记忆中查看今天

journal.window.home.text.backup.status.is.unavailable = 备份状态不可用。

journal.window.home.text.no.time.measured = 没有测到时间

journal.window.home.text.originals.the.list.couldn.t.be = 原始文件 · 无法加载列表。

journal.window.home.text.queued.work.status.is.unavailable = 已排队工作的状态不可用。

journal.window.home.text.service.status.is.unavailable = 服务状态不可用。

journal.window.home.text.the.backup.key.couldn.t.open = 备份密钥无法打开你的备份目的地。在运行状况中检查备份。

journal.window.home.time.ago.day = { $quantity ->
       *[other] { $count } 天前
    }

journal.window.home.time.ago.hour = { $quantity ->
       *[other] { $count } 小时前
    }

journal.window.home.time.ago.minute = { $quantity ->
       *[other] { $count } 分钟前
    }

journal.window.home.time.ago.month = { $quantity ->
       *[other] { $count } 个月前
    }

journal.window.home.time.ago.second = { $quantity ->
       *[other] { $count } 秒前
    }

journal.window.home.time.ago.week = { $quantity ->
       *[other] { $count } 周前
    }

journal.window.home.today.activity.count = { $quantity ->
   *[other] { $activity_count } 个活动

}

journal.window.home.today.activity.preview.count = { $quantity ->
   *[other] { $activity_count } 个活动中的 { $preview_count } 个

}

journal.window.home.today.duration.hour.and.minute.count = { $quantity ->
   *[other] { $hours } 小时 { $minute_quantity ->
      *[other] { $minutes } 分钟
   }

}

journal.window.home.today.duration.hour.count = { $quantity ->
   *[other] { $hours } 小时

}

journal.window.home.today.duration.minute.count = { $quantity ->
   *[other] { $minutes } 分钟

}

journal.window.home.today.experiences.note = 今天的经历会在这一天结束后归到一起。

journal.window.home.today.facets.measured.count = { $quantity ->
   *[other] 每个分面中的时间 · 已为 { $activity_count } 个活动中的 { $measured_count } 个测量

}

journal.window.home.visible.text.add.your.phone = 添加你的手机

journal.window.home.visible.text.and.authenticate = 并验证身份。

journal.window.home.visible.text.choose.another.way.when.you.re = 你准备好后再选另一种方式。在那之前，你的 journal 留着全部内容。

journal.window.home.visible.text.connect.an.agent = 连接智能体

journal.window.home.visible.text.connections.are.unavailable.right.now = 关联现在不可用。

journal.window.home.visible.text.connections.found.in.your.journal = 在你的 journal 里找到的关联

journal.window.home.visible.text.couldn.t.be.written.out = 起无法转写。

journal.window.home.visible.text.downloading.the.local.model = 正在下载本机模型

journal.window.home.visible.text.downloading.the.speech.model = 正在下载语音模型

journal.window.home.visible.text.from = 从

journal.window.home.visible.text.from.your.devices.and.apps = 来自你的设备和应用

journal.window.home.visible.text.hasn.t.been.written.out.yet = 起还没有转写。

journal.window.home.visible.text.it.appears.here.as.text = 它会在这里显示为文本。

journal.window.home.visible.text.leave.out.of.this.week = 从本周排除

journal.window.home.visible.text.left.out.of.this.week = 已从本周排除 ·

journal.window.home.visible.text.loading.your.week = 正在加载你的这一周…

journal.window.home.visible.text.next = 下一个

journal.window.home.visible.text.no.direct.connections.yet = 还没有直接关联。

journal.window.home.visible.text.no.named.connections.yet = 还没有已命名的关联。

journal.window.home.visible.text.no.speech.was.found.in.the = 没有发现语音，这段开始于

journal.window.home.visible.text.nothing.from.yesterday.to.write.up = 昨天没有可写成文稿的内容。

journal.window.home.visible.text.nothing.from.yesterday.was.written.up = 昨天的内容还没写成文稿。

journal.window.home.visible.text.nothing.with.sound.has.reached.your = 还没有带声音的内容送到你的 journal。在 solstone 应用里打开麦克风来试这项。

journal.window.home.visible.text.often.around.events.only = 常在一起，仅来自共同场合

journal.window.home.visible.text.on.your.calendar.only = 仅在你的日历上

journal.window.home.visible.text.on.your.journal.s.computer.run = 在你的 journal 的电脑上运行：

journal.window.home.visible.text.only.this.week.changes.the.memory = 只有本周会改变。这条记忆仍留在你的 journal 里。

journal.window.home.visible.text.opens.where.it.came.from.so = 打开它的来源，以便你检查。

journal.window.home.visible.text.previous = 上一个

journal.window.home.visible.text.say.a.sentence.out.loud = 大声说一句话

journal.window.home.visible.text.some.source.material.was.unavailable = 部分来源材料不可用：

journal.window.home.visible.text.speech.from = 语音从

journal.window.home.visible.text.the.local.model.didn.t.finish = 本机模型没有下载完成。

journal.window.home.visible.text.the.segment.from = 这段从

journal.window.home.visible.text.the.speech.model.didn.t.finish = 语音模型没有下载完成。

journal.window.home.visible.text.then.type = 然后输入

journal.window.home.visible.text.this.isn.t.right = 这不对

journal.window.home.visible.text.try.again = 重试

journal.window.home.visible.text.waiting.for.the.next.segment.this = 正在等待下一段。这可能需要几分钟。

journal.window.home.visible.text.was.written.out = 起已转写。

journal.window.home.visible.text.what.this.summary.covers.wasn.t = 这份摘要涵盖的内容没有和它一起保存。

journal.window.home.visible.text.yesterday.is.being.written.up = 正在整理昨天的内容…

journal.window.home.visible.text.your.journal.keeps.everything.until.you = 你的 journal 留着全部内容，直到你这么做。

journal.window.home.vitals.last.check.timestamp = 上次检查：{ $checked_at }。

journal.window.home.vitals.last.known = 上次已知：{ $slot1 }{ $issue }

journal.window.home.vitals.last.reached.timestamp = 上次于 { $last_reached_at } 送到你的 journal

journal.window.home.week.card.empty = 本周没有内容在显示。

journal.window.home.week.card.first.choose = 你选定思考发生的位置之后，你的第一份每周回顾才会到来。

journal.window.home.week.card.first.due.friday = 你的第一份每周回顾会在星期五到来。

journal.window.home.week.card.first.due.monday = 你的第一份每周回顾会在星期一到来。

journal.window.home.week.card.first.due.saturday = 你的第一份每周回顾会在星期六到来。

journal.window.home.week.card.first.due.sunday = 你的第一份每周回顾会在星期日到来。

journal.window.home.week.card.first.due.thursday = 你的第一份每周回顾会在星期四到来。

journal.window.home.week.card.first.due.tuesday = 你的第一份每周回顾会在星期二到来。

journal.window.home.week.card.first.due.wednesday = 你的第一份每周回顾会在星期三到来。

journal.window.home.week.card.next.choose = 你选定思考发生的位置之后，你的下一份每周回顾才会到来。

journal.window.home.week.card.next.due.friday = 你的下一份每周回顾会在星期五到来。

journal.window.home.week.card.next.due.monday = 你的下一份每周回顾会在星期一到来。

journal.window.home.week.card.next.due.saturday = 你的下一份每周回顾会在星期六到来。

journal.window.home.week.card.next.due.sunday = 你的下一份每周回顾会在星期日到来。

journal.window.home.week.card.next.due.thursday = 你的下一份每周回顾会在星期四到来。

journal.window.home.week.card.next.due.tuesday = 你的下一份每周回顾会在星期二到来。

journal.window.home.week.card.next.due.wednesday = 你的下一份每周回顾会在星期三到来。

journal.window.home.week.card.unchecked = 无法检查你的这一周。

journal.window.home.week.cell.accessible.left.out = { $weekday } { $day }，在你的 journal 里，这一页没有记忆

journal.window.home.week.cell.accessible.memory = { $weekday } { $day }，这一天的一条记忆

journal.window.home.week.cell.accessible.not.ready = { $weekday } { $day }，没有及时准备好

journal.window.home.week.cell.accessible.nothing.shared = { $weekday } { $day }，你的 journal 里没有内容

journal.window.home.week.cell.accessible.unknown = { $weekday } { $day }，{ $legacy_space }

journal.window.home.week.cell.accessible.unreadable = { $weekday } { $day }，无法读取

journal.window.home.week.day.activities.summary = { $quantity ->
   *[other] 这一天的活动（{ $count }）

}

journal.window.home.week.day.long.friday = 星期五

journal.window.home.week.day.long.monday = 星期一

journal.window.home.week.day.long.saturday = 星期六

journal.window.home.week.day.long.sunday = 星期日

journal.window.home.week.day.long.thursday = 星期四

journal.window.home.week.day.long.tuesday = 星期二

journal.window.home.week.day.long.wednesday = 星期三

journal.window.home.week.day.open.activities = 在活动中打开

journal.window.home.week.day.short.fri = 周五

journal.window.home.week.day.short.mon = 周一

journal.window.home.week.day.short.sat = 周六

journal.window.home.week.day.short.sun = 周日

journal.window.home.week.day.short.thu = 周四

journal.window.home.week.day.short.tue = 周二

journal.window.home.week.day.short.wed = 周三

journal.window.home.week.day.short.with.number = { $weekday }{ $slot1 }{ $day }

journal.window.home.week.days.heading = 逐日

journal.window.home.week.days.unreadable = 有些来自{ $slot1 }{ $days }{ $slot2 }的内容无法读取。

journal.window.home.week.days.unready = { $quantity ->
   *[other] { $days } 没有及时准备好。

}

journal.window.home.week.end = 这一周就是这样。

journal.window.home.week.intro.empty = 这一页上没有本周的内容。

journal.window.home.week.intro.memories = { $quantity ->
   *[other] 你的这一周，{ $count } 天各有一条记忆。

}

journal.window.home.week.leave.out.apply.failed = 无法排除这项。没有任何改动。

journal.window.home.week.leave.out.undo.failed = 无法恢复这项。没有任何改动。

journal.window.home.week.left.out.unreadable = 你排除的记忆无法检查，所以现在显示全部内容。

journal.window.home.week.load.failed = 无法加载这一周。重新加载后再试。

journal.window.home.week.menu.accessible.name = 针对{ $slot1 }{ $day }的更多

journal.window.home.week.month.april = 4月

journal.window.home.week.month.august = 8月

journal.window.home.week.month.december = 12月

journal.window.home.week.month.february = 2月

journal.window.home.week.month.january = 1月

journal.window.home.week.month.july = 7月

journal.window.home.week.month.june = 6月

journal.window.home.week.month.march = 3月

journal.window.home.week.month.may = 5月

journal.window.home.week.month.november = 11月

journal.window.home.week.month.october = 10月

journal.window.home.week.month.september = 9月

journal.window.home.week.navigation.next = { $week } →

journal.window.home.week.navigation.previous = ← { $week }

journal.window.home.week.navigation.today = 今天

journal.window.home.week.peek.briefing = 来自{ $slot1 }{ $day }的每日简报

journal.window.home.week.peek.moment = 打开那个时刻 →

journal.window.home.week.peek.thinking = 在思考中打开 →

journal.window.home.week.said.heading = 你说的

journal.window.home.week.said.leave.out.scope = 只有本周会改变。你说的话仍留在你的 journal 里。

journal.window.home.week.said.open = 打开你说这话的地方 →

journal.window.home.week.said.unreadable = 无法读取“你说的”列表。

journal.window.home.week.source.link = 来源

journal.window.home.week.title.current = { $month }{ $slot1 }{ $day }日{ $slot2 }这一周

journal.window.home.week.title.with.year = { $year }年{ $slot3 }{ $month }{ $slot1 }{ $day }日{ $slot2 }这一周

journal.window.home.week.unreadable.current = { $month }{ $slot1 }{ $day }日{ $slot2 }这一周{ $slot3 }无法读取。

journal.window.home.week.unreadable.with.year = { $year }年{ $slot3 }{ $month }{ $slot1 }{ $day }日{ $slot2 }这一周无法读取。

journal.window.home.welcome.first.week.framing = 你的 journal 留着的大部分内容，大约一周后会变得有用，那时你的 journal 里有足够多天的内容来显示规律。目前，已经在发生的是：

journal.window.home.window.explanation.backup.status.is.unavailable.right.now = 备份状态现在不可用。

journal.window.home.window.explanation.choose.where.the.thinking.happens = 选择思考发生的位置

journal.window.home.window.explanation.couldn.t.bring.this.back.nothing = 无法恢复这项。没有任何改动。

journal.window.home.window.explanation.couldn.t.leave.this.out.nothing = 无法排除这项。没有任何改动。

journal.window.home.window.explanation.couldn.t.refresh.narrative.showing.last = 无法刷新叙述。显示上次已知状态。

journal.window.home.window.explanation.couldn.t.refresh.service.status.showing = 无法刷新服务状态。显示上次已知状态。

journal.window.home.window.explanation.finish.setting.up.confidential.processing = 完成 confidential processing 的设置

journal.window.home.window.explanation.finish.setting.up.local.thinking = 完成本机思考的设置

journal.window.home.window.explanation.finish.setting.up.your.own.model = 完成你自己的模型设置

journal.window.home.window.explanation.queued.work.status.is.unavailable.right = 已排队工作的状态现在不可用。

journal.window.home.window.explanation.reload.to.try.again = 重新加载后重试。

journal.window.home.window.explanation.service.status.is.unavailable.right.now = 服务状态现在不可用。

journal.window.home.window.explanation.this.is.where.your.day.comes = 这里汇总你这一天发生的事，把它们写下来，并列出涉及的人和事。你分享给 solstone 应用的内容陆续进入 journal 后，这里的各部分也会陆续显示。

journal.window.home.window.explanation.time.in.each.facet = 每个分面中的时间

journal.window.home.window.explanation.yesterday.shows.here.once.confidential.processing = 设置好 confidential processing 后，这里会显示昨天的内容。

journal.window.home.window.explanation.yesterday.shows.here.once.local.thinking = 设置好本机思考后，这里会显示昨天的内容。

journal.window.home.window.explanation.yesterday.shows.here.once.you.choose = 选好在哪里思考后，这里会显示昨天的内容。

journal.window.home.window.explanation.yesterday.shows.here.once.your.own = 设置好你自己的模型后，这里会显示昨天的内容。

journal.window.home.window.explanation.yesterday.shows.here.the.morning.after = 有内容进入你的 journal 后，第二天早上这里就会显示前一天的内容。

journal.window.home.window.explanation.your.first.day.shows.here.by = journal 度过第一个晚上后，第一天的内容会在上午 10 点前显示在这里。

journal.window.home.window.explanation.your.journal.s.computer.can.t = 你的 journal 所在的电脑无法运行本机思考

journal.window.home.yesterday.activities.heading = 活动

journal.window.home.yesterday.experiences.heading = 经历

journal.window.items.action.clear.filter = 清除过滤

journal.window.items.action.show.all = 显示全部

journal.window.items.audio.player.label = 录音音频

journal.window.items.count.pages = { $quantity ->
   *[other] { $count } 页
    }

journal.window.items.empty.action.import = 打开导入

journal.window.items.empty.action.sources = 打开来源

journal.window.items.empty.filter = 这里没有匹配这个过滤条件的内容。

journal.window.items.empty.folder.kind.off = { $folder } 的{ $kind }已关闭。在那台设备的 solstone 应用中为这个文件夹开启{ $kind }。

journal.window.items.empty.journal.body = 来自你的文件夹、导入和设备的文档、笔记、转写、照片和截图在进入你的 journal 后就会显示在这里。

journal.window.items.empty.journal.heading = 还没有可按类别浏览的内容

journal.window.items.empty.kind = 你的 journal 里还没有{ $kind }。

journal.window.items.empty.scope.kind = 来自 { $scope } 的内容里还没有{ $kind }。

journal.window.items.empty.sub = “{ $sub }”下还没有任何内容。

journal.window.items.error.item = 无法加载这项内容。

journal.window.items.error.list = 无法加载内容。

journal.window.items.filter.label = 过滤内容

journal.window.items.filter.placeholder = 按标题、文件或预览过滤

journal.window.items.import.generic = 导入的文件

journal.window.items.kind.documents = 文档

journal.window.items.kind.notes = 笔记

journal.window.items.kind.photos = 照片

journal.window.items.kind.screenshots = 截图

journal.window.items.kind.transcripts = 转写

journal.window.items.list.label = 内容列表

journal.window.items.loading = 正在加载内容…

journal.window.items.loading.detail = 正在加载内容…

journal.window.items.notice.degraded = 目前无法读取部分内容，因此这个列表可能不完整。

journal.window.items.notice.scope.missing = 那个文件夹或导入已不在列表中。

journal.window.items.photo.untitled = 照片

journal.window.items.reader.ai.description = 生成的描述

journal.window.items.reader.choose = 选择一项内容，在这里阅读。

journal.window.items.reader.close = 关闭

journal.window.items.reader.jump.to = 跳至

journal.window.items.reader.merged.fallback = 这个条目里的多项内容无法拆开，因此在这里一并显示。

journal.window.items.reader.no.description = 这张图像还没有保存任何描述。

journal.window.items.reader.open.day = 在记忆中打开

journal.window.items.reader.open.photo.day = 打开这一天

journal.window.items.reader.screen.text = 这张截图里的文字

journal.window.items.reader.truncated = 这项内容较大，这里只显示开头部分。在记忆视图中打开它即可查看其余内容。

journal.window.items.response.error.invalid.item = 无法识别该内容地址。

journal.window.items.response.error.invalid.kind = 无法识别该内容类别。

journal.window.items.response.error.invalid.scope = 无法识别该来源过滤条件。

journal.window.items.response.error.item.not.found = 该内容已不在你的 journal 中。

journal.window.items.response.error.owner.required = 此视图仅供 journal 拥有者使用。

journal.window.items.retry = 重试

journal.window.items.scope.all = 全部

journal.window.items.scope.group.folders = 文件夹

journal.window.items.scope.group.imports = 导入

journal.window.items.scope.label = 来源

journal.window.items.show.more = 显示更多（剩余 { $remaining } 项）

journal.window.items.source.email = 邮件

journal.window.items.source.import = 导入

journal.window.items.source.obsidian = Obsidian

journal.window.items.source.photos = 照片图库

journal.window.items.source.recording = 录音

journal.window.items.source.screenshots = 截图

journal.window.items.sub.all = 全部

journal.window.items.sub.audio = 音频

journal.window.items.sub.devices = 设备

journal.window.items.sub.folders = 文件夹

journal.window.items.sub.imported = 已导入

journal.window.items.sub.obsidian = Obsidian

journal.window.items.sub.pdf = PDF

journal.window.items.sub.text = 文本

journal.window.items.sub.text.transcripts = 文字转写

journal.window.items.sub.word.other = Word 及其他

journal.window.items.subtitle = 你的 journal 中的全部文档、笔记、转写、照片和截图。

journal.window.items.tabs.kind.label = 内容类别

journal.window.items.tabs.sub.label = 在类别内过滤

journal.window.items.title = 内容

journal.window.loading.activities = 正在加载活动…

journal.window.loading.agents = 正在加载智能体…

journal.window.loading.backup = 正在加载备份…

journal.window.loading.day = 正在加载这一天…

journal.window.loading.entities = 正在加载实体…

journal.window.loading.facets = 正在加载分面…

journal.window.loading.health = 正在加载运行状况…

journal.window.loading.home = 正在加载你的一天…

journal.window.loading.import = 正在加载导入…

journal.window.loading.map = 正在加载地图…

journal.window.loading.more = 正在加载更多…

journal.window.loading.network = 正在加载设备…

journal.window.loading.profile = 正在加载资料…

journal.window.loading.records = 正在加载记录…

journal.window.loading.search = 正在加载搜索…

journal.window.loading.settings = 正在加载设置…

journal.window.loading.sources = 正在加载来源…

journal.window.loading.speakers = 正在加载说话人…

journal.window.loading.stats = 正在加载统计…

journal.window.loading.status = 正在加载状态…

journal.window.loading.support = 正在加载支持…

journal.window.loading.thinking = 正在加载思考设置…

journal.window.loading.transcripts = 正在加载转写…

journal.window.loading.year = 正在加载全年视图…

journal.window.more.agents.count = { $quantity ->
       *[other] { $count } 个已连接
    }

journal.window.more.coverage.start = 自 { $date } 起

journal.window.more.entities.count = { $quantity ->
       *[other] { $count } 个已保存
    }

journal.window.more.field.label.filter.views = 过滤视图

journal.window.more.field.placeholder.type.to.filter.views = 输入以过滤视图

journal.window.more.group.runs = 它如何运行

journal.window.more.group.shape = 由你整理的内容

journal.window.more.imports.count = { $quantity ->
       *[other] { $count } 次导入
    }

journal.window.more.items.count = { $quantity ->
   *[other] { $count } 项内容
    }

journal.window.more.page.heading.more = 更多

journal.window.more.pin.status.action.pin = { $view ->
        [agents] 把智能体固定到侧栏
        [activities] 把活动固定到侧栏
        [backup] 把备份固定到侧栏
        [body] 把身体固定到侧栏
        [curation] 把建议固定到侧栏
        [entities] 把实体固定到侧栏
        [health] 把状态固定到侧栏
        [home] 把今天固定到侧栏
        [import] 把导入固定到侧栏
        [map] 把地图固定到侧栏
        [more] 把更多固定到侧栏
        [network] 把网络固定到侧栏
        [search] 把搜索固定到侧栏
        [settings] 把设置固定到侧栏
        [sources] 把来源固定到侧栏
        [speakers] 把说话人固定到侧栏
        [stats] 把统计固定到侧栏
        [support] 把支持固定到侧栏
        [thinking] 把思考固定到侧栏
        [transcripts] 把转写固定到侧栏
        [year] 把年固定到侧栏
       *[other] 把 { $view_name } 固定到侧栏
    }

journal.window.more.pin.status.action.unpin = { $view ->
        [agents] 把智能体从侧栏取消固定
        [activities] 把活动从侧栏取消固定
        [backup] 把备份从侧栏取消固定
        [body] 把身体从侧栏取消固定
        [curation] 把建议从侧栏取消固定
        [entities] 把实体从侧栏取消固定
        [health] 把状态从侧栏取消固定
        [home] 把今天从侧栏取消固定
        [import] 把导入从侧栏取消固定
        [map] 把地图从侧栏取消固定
        [more] 把更多从侧栏取消固定
        [network] 把网络从侧栏取消固定
        [search] 把搜索从侧栏取消固定
        [settings] 把设置从侧栏取消固定
        [sources] 把来源从侧栏取消固定
        [speakers] 把说话人从侧栏取消固定
        [stats] 把统计从侧栏取消固定
        [support] 把支持从侧栏取消固定
        [thinking] 把思考从侧栏取消固定
        [transcripts] 把转写从侧栏取消固定
        [year] 把年从侧栏取消固定
       *[other] 把 { $view_name } 从侧栏取消固定
    }

journal.window.more.review.count = { $quantity ->
       *[other] { $count } 个待检查
    }

journal.window.more.suggestions.pending = { $count }{ $slot1 }个待检查

journal.window.more.text.no.devices.yet = 还没有设备

journal.window.more.text.none.yet = 还没有

journal.window.more.text.not.set.up.yet = 还没有设置

journal.window.more.text.nothing.to.review = 没有要检查的内容

journal.window.more.text.nothing.yet = 还没有

journal.window.more.tooltip.always.in.the.side.rail = 始终在侧栏中

journal.window.more.visible.text.couldn.t.save.that.try.again = 无法保存这项。重试。

journal.window.more.visible.text.every.view.your.journal.has.what = 你的 journal 的每个视图：各自显示什么，以及内容从哪里来。

journal.window.more.visible.text.no.views.match.that = 没有匹配的视图。

journal.window.more.window.explanation.fix.and.tidy.what.it.keeps = 修正并整理它保存的内容

journal.window.more.window.explanation.set.it.up.and.keep.it = 设置它，并让它保持运行

journal.window.more.window.explanation.what.your.journal.keeps = 你的 journal 保存的内容

journal.window.more.window.explanation.your.days.as.your.journal.holds = 你的 journal 留下的每一天

journal.window.pin.offer.action.pin = { $view ->
        [body] 固定身体视图
        [map] 固定地图
        [speakers] 固定说话人
       *[other] 固定 { $view_name }
    }

journal.window.pin.offer.body.text = 你的 journal 的身体视图中现在有条目了。

journal.window.pin.offer.experiences.text = 你的 journal 现在有经历了。

journal.window.pin.offer.import.apple.text = 你的 Apple Health 导出文件已在身体视图中添加条目。

journal.window.pin.offer.import.strava.text = 你的 Strava 导出文件已在身体视图中添加条目。

journal.window.pin.offer.items.text = 你的 journal 现在有可按类别浏览的内容了。

journal.window.pin.offer.map.location.text = 现在可以在地图中查看你的 journal 里的位置数据了。

journal.window.pin.offer.map.text = 你的 journal 现在在地图里有地点了。

journal.window.pin.offer.not.now = 暂不

journal.window.pin.offer.open.body = 打开身体视图

journal.window.pin.offer.pinned = { $view ->
        [body] 身体视图已固定。
        [map] 地图已固定。
        [speakers] 说话人已固定。
       *[other] { $view_name } 已固定。
    }

journal.window.pin.offer.speakers.named.text = 现在可以在说话人视图中查看 journal 里的声音了。

journal.window.pin.offer.speakers.text = 你的 journal 的说话人视图里现在有未命名的声音。

journal.window.pin.offer.undo = 撤销

journal.window.search.agent.action = 操作

journal.window.search.agent.activity = 活动

journal.window.search.agent.audio = 音频

journal.window.search.agent.audio.transcript = 音频转写

journal.window.search.agent.body = 身体

journal.window.search.agent.brief = 简报

journal.window.search.agent.browser = 浏览器

journal.window.search.agent.calendar = 日历

journal.window.search.agent.conversation.transcript = 对话转写

journal.window.search.agent.describe = 描述

journal.window.search.agent.desktop.activity = 桌面活动

journal.window.search.agent.document.transcript = 文档转写

journal.window.search.agent.documents = 文档

journal.window.search.agent.entity.attached = 来自你的 journal 的人和项目

journal.window.search.agent.entity.detected = 来自你的 journal 的人和项目

journal.window.search.agent.event = 日程

journal.window.search.agent.event.transcript = 事件转写

journal.window.search.agent.flow = 流程

journal.window.search.agent.granola = granola

journal.window.search.agent.image.transcript = 图像转写

journal.window.search.agent.import = 导入

journal.window.search.agent.imported = 已导入

journal.window.search.agent.location = 位置

journal.window.search.agent.memory = 记忆

journal.window.search.agent.morning.briefing = 晨间简报

journal.window.search.agent.note.transcript = 笔记转写

journal.window.search.agent.objects = 物体

journal.window.search.agent.observation = 来自你的 journal 的人和项目

journal.window.search.agent.possible.names = 可能的名称

journal.window.search.agent.protected.video = 受保护的视频

journal.window.search.agent.pulse = pulse

journal.window.search.agent.reflection = 回顾

journal.window.search.agent.screen = 屏幕

journal.window.search.agent.screen.text = 屏幕文字

journal.window.search.agent.screenshot.transcript = 截图转写

journal.window.search.agent.sense = 内容段分析

journal.window.search.agent.session.review = 会话检查

journal.window.search.agent.story = 故事

journal.window.search.agent.topics = 主题

journal.window.search.banner.absent = 你的 journal 还没有构建搜索索引。

journal.window.search.banner.absent.waiting = { $waiting_quantity ->
       *[other] 你的 journal 还没有构建搜索索引（{ $waiting } 个条目等待中）。
    }

journal.window.search.banner.behind = 搜索还没有跟上你的 journal，所以有些结果可能已过时。

journal.window.search.banner.behind.changes = { $changes_quantity ->
       *[other] 搜索正在补录 { $changes } 项更改，所以有些结果可能还不是最新的。
    }

journal.window.search.banner.build.action = 构建搜索索引

journal.window.search.banner.failing = 搜索索引有问题，所以结果可能不完整或不可用。

journal.window.search.banner.open.status = 打开“状态”

journal.window.search.banner.rebuilding = 正在构建搜索索引…

journal.window.search.banner.rebuilding.progress = 正在构建搜索索引…（{ $discovered } 个条目中已索引 { $indexed } 个）

journal.window.search.banner.rebuilding.waiting = { $waiting_quantity ->
       *[other] 正在构建搜索索引…（{ $waiting } 个条目等待中）
    }

journal.window.search.banner.unreadable = 无法读取搜索索引，所以搜索现在不可用。

journal.window.search.banner.update.action = 立即更新

journal.window.search.banner.update.busy = 正在更新…

journal.window.search.banner.update.failed = 无法开始搜索索引更新。重试。

journal.window.search.count.results.across.days = { $match_quantity ->
       *[other] { $day_quantity ->
           *[other] { $match_count } 条匹配结果，分布在 { $day_count } 天。
       }
    }

journal.window.search.count.results.shown.for.day = { $match_quantity ->
       *[other] { $shown_quantity ->
           *[other] 显示这一天 { $match_count } 条匹配结果中的前 { $shown_count } 条。
       }
    }

journal.window.search.date.from = 从

journal.window.search.date.invalid = 结束日期必须在开始日期当天或之后。

journal.window.search.date.range = 日期范围

journal.window.search.date.through = 至

journal.window.search.entry.as.indexed = 上次索引时

journal.window.search.entry.close = 关闭条目

journal.window.search.entry.loading = 正在加载条目…

journal.window.search.entry.open = 阅读匹配的条目

journal.window.search.entry.reindexed = 这个文件在你搜索之后又被索引了一次，所以可能与结果不一致

journal.window.search.entry.stored.record = 已保存的记录

journal.window.search.glow.label = glow
journal.window.search.glow.modality.front = 前置摄像头
journal.window.search.glow.modality.rear = 后置摄像头
journal.window.search.glow.modality.typed = 键入
journal.window.search.glow.open = 打开 glow
journal.window.search.heading = 搜索你的 journal

journal.window.search.hit.names = 名称

journal.window.search.link.agents = 在智能体中打开

journal.window.search.link.day = 打开那一天 →

journal.window.search.link.entity = 打开实体

journal.window.search.link.map = 在地图上打开

journal.window.search.link.transcript = 在记忆中打开

journal.window.search.link.week = 打开那一周 →

journal.window.search.message.assistant = 助手

journal.window.search.message.everyone = 所有人

journal.window.search.message.meta = { $sender } 发给 { $recipients }

journal.window.search.message.meta.subject = { $base } · { $subject }

journal.window.search.message.sender.subject = { $sender } · { $subject }

journal.window.search.message.unknown = 未知

journal.window.search.message.you = 你

journal.window.search.paging.accessible.name = 搜索结果页

journal.window.search.paging.day = 这一天的更多结果

journal.window.search.paging.first = 回到首批结果

journal.window.search.paging.newer = 较新的匹配日期

journal.window.search.paging.older = 较早的匹配日期

journal.window.search.query.label = 词或短语

journal.window.search.query.placeholder = 你想找什么？

journal.window.search.query.submit = 搜索

journal.window.search.response.agent.name = 智能体名称不能为空，也不能包含路径

journal.window.search.response.date.format = { $field }{ $slot1 }必须是 { $slot2 }

journal.window.search.response.date.real = { $field }{ $slot1 }必须是真实存在的日期

journal.window.search.response.date.reverse = { $slot1 } 必须 <= { $slot2 }

journal.window.search.response.day.format = { $slot1 } 必须是 { $slot2 }

journal.window.search.response.entry.absent = 这个条目已不在索引中。重新搜索以刷新结果。

journal.window.search.response.entry.invalid = 无效的条目引用

journal.window.search.response.entry.large = 这个条目太长，无法在这里显示。

journal.window.search.response.file.not.found = 那个文件不可用。

journal.window.search.response.file.read.failed = 无法读取那个文件。

journal.window.search.response.filter.agent = 没有名为{ $slot1 }{ $name } 的智能体。智能体：{ $slot2 }{ $available }

journal.window.search.response.filter.facet = 没有名为{ $slot1 }{ $name } 的分面。分面：{ $slot2 }{ $available }

journal.window.search.response.index.read.detail = 无法读取搜索索引。重试。

journal.window.search.response.invalid.day = 无法使用这个日期。

journal.window.search.response.invalid.path = 那个路径无法使用。

journal.window.search.response.invalid.value = 其中一个值无法使用。

journal.window.search.response.read.agent.absent = 那一天没有找到那种输出

journal.window.search.response.read.bound = 用于 { $slot3 } 读取时，{ $slot1 } 必须是 { $slot2 }

journal.window.search.response.read.entity = 实体结果没有可读取的文件

journal.window.search.response.read.entry.fields = 已索引条目需要同一次搜索结果中的 { $slot1 }、{ $slot2 } 和 { $slot3 }

journal.window.search.response.read.failed = 无法读取 journal 文件

journal.window.search.response.read.file.absent = 未找到 journal 文件

journal.window.search.response.read.mixed.entry = 已索引条目不能与 { $slot1 }、{ $slot2 } 或 { $slot3 } 组合

journal.window.search.response.read.mixed.file = { $slot1 } 不能与 { $slot2 }、{ $slot3 } 或 { $slot4 } 组合

journal.window.search.response.read.required = 需要 { $slot1 } 或 { $slot2 }

journal.window.search.response.read.suffix = 读取路径之前，先去掉搜索结果的 { $slot1 } 后缀

journal.window.search.response.search.failed = 现在无法搜索你的 journal。

journal.window.search.response.segment.invalid = 无效的段标识

journal.window.search.status.details = 详细信息

journal.window.search.status.empty.query = 输入词语或短语来搜索你的 journal。

journal.window.search.status.entry.failed = 无法打开这个条目。{ $slot1 }{ $detail }

journal.window.search.status.entry.failure.details = 无法打开这个条目。{ $detail } { $diagnostic }

journal.window.search.status.entry.failure.retry = 无法打开这个条目。重试。

journal.window.search.status.entry.failure.retry.diagnostic = 无法打开这个条目。重试。{ $diagnostic }

journal.window.search.status.failure.index.absent = 无法搜索你的 journal：你的 journal 还没有搜索索引。

journal.window.search.status.failure.index.empty = 无法搜索你的 journal：还没有已索引的内容。

journal.window.search.status.failure.index.locked = 无法搜索你的 journal：搜索索引现在正忙。

journal.window.search.status.failure.index.unreadable = 无法搜索你的 journal：无法读取搜索索引。

journal.window.search.status.failure.retry = 无法搜索你的 journal。重试。

journal.window.search.status.index.rebuilding = 搜索正在重新构建，所以较早的日期暂时可能缺失。

journal.window.search.status.initial = 搜索你的整个 journal。用引号括起“精确短语”，或在上方缩小日期范围，以便更快得到结果。

journal.window.search.status.loading = 正在搜索你的 journal…

journal.window.search.status.narrow = 再输入几个词来缩小匹配范围。

journal.window.search.status.none = 没有匹配。少用几个词，或扩大日期范围。

journal.window.search.status.progress = 仍在搜索…{ $slot1 }{ $seconds }{ $slot2 }秒。

journal.window.search.status.progress.all.days = 仍在搜索…{ $slot1 }{ $seconds }{ $slot2 }秒。只搜索一天通常快得多。

journal.window.search.status.relaxed = 没有内容与你的精确搜索匹配，所以这些是更宽泛的匹配。

journal.window.search.status.retry = 重试

journal.window.search.status.search.failed.other = 无法搜索你的 journal。{ $slot1 }{ $detail }

journal.window.shared.api.authentication.required = 需要身份验证

journal.window.shared.api.malformed.response = 服务器响应格式错误

journal.window.shared.api.request.failed = 刚才没有成功，稍后重试。

journal.window.shared.api.request.failed.http = 请求失败（HTTP{ $slot1 }{ $http_status }）

journal.window.shared.api.window.explanation.couldn.t.finish.that.request = 无法完成这个请求。

journal.window.shared.app.disclosure.label.show.details = 显示详细信息

journal.window.shared.app.label.try.now = 立即重试

journal.window.shared.app.notice.background.task = { $app_name }{ $slot1 }后台任务

journal.window.shared.app.notification.segments = { $count }{ $slot1 }段

journal.window.shared.app.notification.title = 通知

journal.window.shared.app.request.failed = 刚才没有成功，稍后重试。

journal.window.shared.write.unconfirmed = 未能确认你做的一项更改。它可能已经完成，重试前先检查一下。

journal.window.shared.write.not.sent = 你做的一项更改没有保存。重试。

journal.window.shared.write.again.question = 这里之前的一项更改可能已经生效，也可能稍后生效。仍要进行新的更改吗？

journal.window.shared.write.again.action = 进行新的更改

journal.window.shared.app.visible.text.click.to.copy = （点按以复制）

journal.window.shared.app.visible.text.copied = （已复制）

journal.window.shared.app.visible.text.reason.code = 原因代码：

journal.window.shared.app.visible.text.reference = 参考：

journal.window.shared.app.visible.text.server.reason = 服务器原因：

journal.window.shared.app.visible.text.still.working = 仍在进行…

journal.window.shared.app.visible.text.time = 时间：

journal.window.shared.app.window.explanation.also.remove.it.from.your.backups = 也从你的备份中移除它

journal.window.shared.app.window.explanation.also.remove.them.from.your.backups = 也从你的备份中移除它们

journal.window.shared.app.window.explanation.backup.is.paused.so.this.happens = 备份已暂停，所以这会在你继续备份后发生。

journal.window.shared.app.window.explanation.couldn.t.load.this.section = 无法加载这个部分

journal.window.shared.app.window.explanation.couldn.t.reach.your.journal.some = 连不上你的 journal。一些后台更新已暂停。

journal.window.shared.app.window.explanation.reload.to.try.again = 重新加载后重试。

journal.window.shared.app.window.explanation.removing.it.from.your.backups.next = 接下来会从你的备份中移除它。

journal.window.shared.app.window.explanation.removing.it.from.your.backups.once = 你继续备份之后，会从你的备份中移除它。

journal.window.shared.app.window.explanation.removing.them.from.your.backups.next = 接下来会从你的备份中移除它们。

journal.window.shared.app.window.explanation.removing.them.from.your.backups.once = 你继续备份之后，会从你的备份中移除它们。

journal.window.shared.app.window.explanation.then.restoring.your.journal.from.a = 这样，从备份恢复你的 journal 也无法找回它。你的备份会留下，其中的其他一切也还在。

journal.window.shared.app.window.explanation.then.restoring.your.journal.from.a.variant2 = 这样，从备份恢复你的 journal 也无法找回它们。你的备份会留下，其中的其他一切也还在。

journal.window.shared.app.window.explanation.your.journal.couldn.t.check.your = 你的 journal 刚才无法检查你的备份，所以这次让备份保持原样。要一并从备份中移除，稍后再抹掉它。

journal.window.shared.console.link.message.count = { $quantity ->
       *[other] 系统消息（{ $count }）
    }

journal.window.shared.console.link.unread.count = { $quantity ->
       *[other] 系统消息，{ $count } 条未读
    }

journal.window.shared.console.snapshot.message.count = { $quantity ->
       *[other] { $count } 条系统消息的快照
    }

journal.window.shared.date.format.day.time = { $day }{ $slot1 }{ $time }

journal.window.shared.date.format.duration.hour.and.minute.count = { $quantity ->
       *[other] { $hours } 小时 { $minutes_quantity ->
           *[other] { $minutes } 分钟
       }
    }

journal.window.shared.date.format.duration.hour.count = { $quantity ->
    *[other] { $hours } 小时

}

journal.window.shared.date.format.duration.minute.and.second.count = { $quantity ->
    *[other] { $minutes } 分钟 { $seconds_quantity ->
        *[other] { $seconds } 秒
    }

}

journal.window.shared.date.format.duration.minute.count = { $quantity ->
    *[other] { $minutes } 分钟

}

journal.window.shared.date.format.duration.second.count = { $quantity ->
    *[other] { $seconds } 秒

}

journal.window.shared.date.format.duration.unavailable = 时长不可用

journal.window.shared.date.format.import.audio = 音频

journal.window.shared.date.format.import.document = 文档

journal.window.shared.date.format.import.ics = 日历

journal.window.shared.date.format.import.image = 图像

journal.window.shared.date.format.import.journal.archive = 另一个 journal

journal.window.shared.date.format.import.obsidian = 笔记

journal.window.shared.date.format.imported.source.label = { $source_name }{ $slot1 }· 已导入

journal.window.shared.date.format.lane.byo = 你自己的模型

journal.window.shared.date.format.lane.default = 处理

journal.window.shared.date.format.lane.local = 本机思考

journal.window.shared.date.format.lane.spp = confidential processing

journal.window.shared.date.format.months.since.apr = 4月

journal.window.shared.date.format.months.since.aug = 8月

journal.window.shared.date.format.months.since.dec = 12月

journal.window.shared.date.format.months.since.feb = 2月

journal.window.shared.date.format.months.since.jan = 1月

journal.window.shared.date.format.months.since.jul = 7月

journal.window.shared.date.format.months.since.jun = 6月

journal.window.shared.date.format.months.since.mar = 3月

journal.window.shared.date.format.months.since.may = 5月

journal.window.shared.date.format.months.since.nov = 11月

journal.window.shared.date.format.months.since.oct = 10月

journal.window.shared.date.format.months.since.sep = 9月

journal.window.shared.date.format.source.browser = 你的浏览器

journal.window.shared.date.format.source.phone = 你的手机

journal.window.shared.date.format.source.terminal = 你的终端

journal.window.shared.date.format.source.unknown = 来源未知

journal.window.shared.date.format.source.watch = 你的手表

journal.window.shared.date.format.time.unavailable = 时间不可用

journal.window.shared.date.nav.accessible.name.change.date.level = 更改日期层级

journal.window.shared.date.nav.accessible.name.go.to.today = 转到今天

journal.window.shared.date.nav.accessible.name.next = 下一个

journal.window.shared.date.nav.accessible.name.next.day = 下一天

journal.window.shared.date.nav.accessible.name.previous = 上一个

journal.window.shared.date.nav.accessible.name.previous.day = 上一天

journal.window.shared.date.nav.cell.date.and.count = { $day_label }，{ $quantity_label }

journal.window.shared.date.nav.days.counting = 仍在统计天数…

journal.window.shared.date.nav.days.loading = 正在加载日期…

journal.window.shared.date.nav.index.failed.day.count = { $quantity ->
    *[other] 有 { $count } 天未能统计。仍在尝试。
}

journal.window.shared.date.nav.months.label.april = 4月

journal.window.shared.date.nav.months.label.august = 8月

journal.window.shared.date.nav.months.label.december = 12月

journal.window.shared.date.nav.months.label.february = 2月

journal.window.shared.date.nav.months.label.january = 1月

journal.window.shared.date.nav.months.label.july = 7月

journal.window.shared.date.nav.months.label.june = 6月

journal.window.shared.date.nav.months.label.march = 3月

journal.window.shared.date.nav.months.label.may = 5月

journal.window.shared.date.nav.months.label.november = 11月

journal.window.shared.date.nav.months.label.october = 10月

journal.window.shared.date.nav.months.label.september = 9月

journal.window.shared.date.nav.months.loading = 正在加载月份…

journal.window.shared.date.nav.visible.text.pick.a.day = 选择一天

journal.window.shared.date.nav.visible.text.today = 今天

journal.window.shared.date.nav.visible.text.try.again = 重试

journal.window.shared.date.nav.week.current = 本周

journal.window.shared.date.nav.week.headline.month.day = { $month }{ $slot1 }{ $day }日{ $slot2 }这一周

journal.window.shared.date.nav.week.option.month.day = { $month }{ $slot1 }{ $day }日{ $slot2 }这一周

journal.window.shared.date.nav.week.previous = 上周

journal.window.shared.date.nav.window.explanation.couldn.t.load.which.days.have = 无法加载哪些天有内容。

journal.window.shared.date.nav.window.explanation.couldn.t.load.which.months.have = 无法加载哪些月有内容。

journal.window.shared.day.grid.calendar.year = { $year }{ $slot1 }年日历

journal.window.shared.day.grid.cell.date.and.count = { $day_label }：{ $quantity_label }

journal.window.shared.day.grid.cell.date.and.pending.count = { $day_label }：{ $quantity_label }，汇总待完成

journal.window.shared.day.grid.range.cleared = 范围已清除

journal.window.shared.day.grid.visible.text.less = 更少

journal.window.shared.day.grid.visible.text.more = 更多

journal.window.shared.day.grid.visible.text.none = 无

journal.window.shared.day.grid.visible.text.open = 打开 →

journal.window.shared.day.grid.visible.text.pending.rollup = 汇总待完成

journal.window.shared.day.grid.visible.text.yes = 是

journal.window.shared.diagnostic.console.reason.code = 原因代码

journal.window.shared.diagnostic.console.server.reason = 服务器原因

journal.window.shared.diagnostic.console.visible.text.http = · HTTP

journal.window.shared.error.handler.window.explanation.couldn.t.load.part.of.this = 无法加载这一页的一部分。

journal.window.shared.error.handler.window.explanation.navigation.aborted.a.read = 导航中止了一次读取：

journal.window.shared.error.handler.window.explanation.something.on.this.page.didn.t = 这一页有些内容没有正常工作。

journal.window.shared.gate.drawer.audio.recordings.count = { $quantity ->
    *[other] 带音频的录音：{ $count }

}

journal.window.shared.gate.drawer.manual.tags.count = { $quantity ->
    *[other] 你提供的语音样本：{ $count }

}

journal.window.shared.gate.drawer.median.length = 长度中位数

journal.window.shared.gate.drawer.open.label = 为什么还不行？

journal.window.shared.gate.drawer.statement.median.required.seconds = 语句时长中位数 { $observed } 秒，需要 { $minimum } 秒

journal.window.shared.gate.drawer.statement.median.seconds = 语句时长中位数 { $observed } 秒

journal.window.shared.gate.drawer.statement.median.unavailable = 语句时长中位数不适用

journal.window.shared.gate.drawer.statement.median.unavailable.required.seconds = 语句时长中位数不适用，需要 { $minimum } 秒

journal.window.shared.gate.drawer.statements.observed.and.required.count = { $quantity ->
    *[other] 到目前为止有 { $observed } 句较长的话，需要 { $minimum_quantity ->
        *[other] { $minimum }
    }

}

journal.window.shared.gate.drawer.statements.observed.count = { $quantity ->
    *[other] 到目前为止有 { $observed } 句较长的话

}

journal.window.shared.gate.drawer.threshold = 需要 { $threshold }

journal.window.shared.gate.drawer.window.explanation.pick.longer.statements.when.you.teach = 教 journal 识别你的声音时，选长一些的话。

journal.window.shared.gate.drawer.window.explanation.pick.statements.where.only.you.are = 选只有你一个人在说话的片段。

journal.window.shared.gate.drawer.window.explanation.teach.a.few.more.of.your = 再教 journal 识别几句你说过的较长的话。

journal.window.shared.gate.drawer.window.explanation.voice.pattern.is.still.too.spread = 这些语音样本的声音特征还不够一致

journal.window.shared.gate.drawer.window.explanation.you.ve.taught.enough.to.save = 教给 journal 的语音样本已足够，可以保存你的声音了。

journal.window.shared.import.item.dated.label = { $label } · { $date }

journal.window.shared.entity.type.person = 人

journal.window.shared.entity.type.company = 公司

journal.window.shared.entity.type.project = 项目

journal.window.shared.entity.type.tool = 工具

journal.window.shared.entity.type.place = 地点

journal.window.shared.entity.type.other = 其他

journal.window.shared.import.item.kind.conversation = 对话

journal.window.shared.import.item.kind.document = 文档

journal.window.shared.import.item.kind.message = 消息

journal.window.shared.import.item.kind.messages = 消息

journal.window.shared.import.item.kind.note = 笔记

journal.window.shared.import.item.kind.photo = 照片

journal.window.shared.import.item.kind.screenshot = 截图

journal.window.shared.import.item.kind.social = 社交媒体

journal.window.shared.import.item.kind.transcript = 转写

journal.window.shared.import.item.label = { $kind } · { $source }

journal.window.shared.import.item.source.chatgpt = ChatGPT

journal.window.shared.import.item.source.claude = Claude

journal.window.shared.import.item.source.email = 电子邮件

journal.window.shared.import.item.source.evernote = Evernote

journal.window.shared.import.item.source.facebook = Facebook

journal.window.shared.import.item.source.gemini = Gemini

journal.window.shared.import.item.source.imported = 已导入

journal.window.shared.import.item.source.linkedin = LinkedIn

journal.window.shared.import.item.source.mem = Mem

journal.window.shared.import.item.source.obsidian = Obsidian

journal.window.shared.import.item.source.pdf = PDF

journal.window.shared.import.item.text.unavailable = 没有可用文本

journal.window.shared.mount.workspace.button.label.try.again = 重试

journal.window.shared.mount.workspace.section.heading.couldn.t.load.this.section = 无法加载这个部分

journal.window.shared.move.opening.view = 正在打开“{ $view }”视图…

journal.window.shared.move.opening.place = 正在打开{ $place }…

journal.window.shared.move.failed.view = 无法打开“{ $view }”视图

journal.window.shared.move.failed.place = 无法打开{ $place }

journal.window.shared.move.reload.question = 你的 journal 已更新，因此打开所选视图会重新加载当前页面。这里未保存的内容都会丢失。仍要打开吗？

journal.window.shared.move.reload.action = 打开

journal.window.shared.change.not.saved = 这次操作没有完成。连接到你的 journal 后，请再做一次。


journal.window.shared.question.visible.text.cancel = 取消

journal.window.shared.question.visible.text.name = 名称

journal.window.shared.report.error.journal.version = journal{ $slot1 }{ $version }

journal.window.shared.report.error.status.text.your.versions = 你的版本

journal.window.shared.report.error.window.explanation.nothing.leaves.this.journal.until.you = 在你于支持网站发送表单之前，不会有任何内容离开这个 journal。

journal.window.shared.shell.boot.accessible.name.about = 关于

journal.window.shared.shell.boot.accessible.name.connecting = 正在连接

journal.window.shared.shell.boot.button.label.try.again = 重试

journal.window.shared.shell.boot.section.heading.couldn.t.load.this.section = 无法加载这个部分

journal.window.shared.shell.boot.tooltip.connecting = 正在连接

journal.window.shared.shell.boot.visible.text.more = 更多

journal.window.shared.shell.boot.visible.text.reload.to.try.again = 重新加载后重试。

journal.window.shared.shell.boot.window.explanation.no.system.messages.this.session = 这次会话没有系统消息。

journal.window.shared.shell.boot.window.explanation.sending.reports.is.off = 发送报告已关闭。

journal.window.shared.status.pane.accessible.label.browser.notifications.enabled = 已启用浏览器通知

journal.window.shared.status.pane.accessible.label.enable.browser.notifications = 启用浏览器通知

journal.window.shared.status.pane.accessible.label.notifications.blocked.update.in.browser.settings = 通知已被阻止。在浏览器设置中更改

journal.window.shared.status.pane.age.elapsed.day = { $quantity ->
       *[other] { $count } 天前
    }

journal.window.shared.status.pane.age.elapsed.hour = { $quantity ->
       *[other] { $count } 小时前
    }

journal.window.shared.status.pane.age.elapsed.minute = { $quantity ->
       *[other] { $count } 分钟前
    }

journal.window.shared.status.pane.age.elapsed.month = { $quantity ->
       *[other] { $count } 个月前
    }

journal.window.shared.status.pane.age.elapsed.second = { $quantity ->
       *[other] { $count } 秒前
    }

journal.window.shared.status.pane.age.elapsed.week = { $quantity ->
       *[other] { $count } 周前
    }

journal.window.shared.status.pane.automatic.decline = 不用了

journal.window.shared.status.pane.automatic.enable = 打开

journal.window.shared.status.pane.automatic.held = 更新已暂留

journal.window.shared.status.pane.automatic.installs = 自动安装

journal.window.shared.status.pane.automatic.paused = 自动更新在两次没有奏效的尝试后已停止。

journal.window.shared.status.pane.automatic.retry = 重试

journal.window.shared.status.pane.automatic.updates = 自动更新

journal.window.shared.status.pane.capture.device.attention = { $device } 需要处理

journal.window.shared.status.pane.capture.last.reached.day = 它添加的内容自 { $since_day } 起没有送到你的 journal。

journal.window.shared.status.pane.capture.more.need.attention = { $quantity ->
    *[other] 以及另外 { $count } 台需要处理

}

journal.window.shared.status.pane.capture.rejected.upload.count = { $quantity ->
    *[other] { $count } 次上传被拒收。

}

journal.window.shared.status.pane.connected.elapsed.day = { $quantity ->
    *[other] 已连接 { $count } 天

}

journal.window.shared.status.pane.connected.elapsed.hour = { $quantity ->
    *[other] 已连接 { $count } 小时

}

journal.window.shared.status.pane.connected.elapsed.minute = { $quantity ->
    *[other] 已连接 { $count } 分钟

}

journal.window.shared.status.pane.connected.elapsed.month = { $quantity ->
    *[other] 已连接 { $count } 个月

}

journal.window.shared.status.pane.connected.elapsed.second = { $quantity ->
    *[other] 已连接 { $count } 秒

}

journal.window.shared.status.pane.connected.elapsed.week = { $quantity ->
    *[other] 已连接 { $count } 周

}

journal.window.shared.status.pane.connection.just.now = 刚刚已连接

journal.window.shared.status.pane.rejected.elapsed.day = { $quantity ->
    *[other] 上次拒收是在 { $count } 天前

}

journal.window.shared.status.pane.rejected.elapsed.hour = { $quantity ->
    *[other] 上次拒收是在 { $count } 小时前

}

journal.window.shared.status.pane.rejected.elapsed.minute = { $quantity ->
    *[other] 上次拒收是在 { $count } 分钟前

}

journal.window.shared.status.pane.rejected.elapsed.month = { $quantity ->
    *[other] 上次拒收是在 { $count } 个月前

}

journal.window.shared.status.pane.rejected.elapsed.second = { $quantity ->
    *[other] 上次拒收是在 { $count } 秒前

}

journal.window.shared.status.pane.rejected.elapsed.week = { $quantity ->
    *[other] 上次拒收是在 { $count } 周前

}

journal.window.shared.status.pane.security.device.update.version = { $device_name } 上的 solstone 应用缺少一项安全修复（更新到 { $fixed_version }）。

journal.window.shared.status.pane.security.journal.update.version = 你的 journal 缺少一项安全修复（更新到 { $fixed_version }）。

journal.window.shared.status.pane.security.restart = 重新启动你的 journal

journal.window.shared.status.pane.security.unnamed.device.update.version = 你的一台设备上的 solstone 应用缺少一项安全修复（更新到 { $fixed_version }）。

journal.window.shared.status.pane.status.text.a.device.isn.t.reaching.your = 有一台设备连不上你的 journal。

journal.window.shared.status.pane.status.text.a.device.needs.attention = 有一台设备需要处理

journal.window.shared.status.pane.status.text.update.or.restart.it.on.that = 在那台设备上更新或重新启动它，然后一次有效的上传会清除此项。

journal.window.shared.status.pane.tooltip.browser.notifications.enabled = 已启用浏览器通知

journal.window.shared.status.pane.tooltip.enable.browser.notifications = 启用浏览器通知

journal.window.shared.status.pane.tooltip.notifications.blocked.update.in.browser.settings = 通知已被阻止。在浏览器设置中更改

journal.window.shared.status.pane.update.just.now = 刚刚更新

journal.window.shared.status.pane.updated.elapsed.day = { $quantity ->
    *[other] { $count } 天前更新

}

journal.window.shared.status.pane.updated.elapsed.hour = { $quantity ->
    *[other] { $count } 小时前更新

}

journal.window.shared.status.pane.updated.elapsed.minute = { $quantity ->
    *[other] { $count } 分钟前更新

}

journal.window.shared.status.pane.updated.elapsed.month = { $quantity ->
    *[other] { $count } 个月前更新

}

journal.window.shared.status.pane.updated.elapsed.second = { $quantity ->
    *[other] { $count } 秒前更新

}

journal.window.shared.status.pane.updated.elapsed.week = { $quantity ->
    *[other] { $count } 周前更新

}

journal.window.shared.status.pane.version.current.up.to.date = v{ $current_version } · 已是最新

journal.window.shared.status.pane.version.package.repository.link = 已通过软件包安装。要通过你的系统的更新程序获取更新，添加 solstone 软件仓库：{ $repository_link }

journal.window.shared.status.pane.version.unknown.up.to.date = 版本未知 · 已是最新

journal.window.shared.status.pane.version.update.available = v{ $current_version } · { $notice_start }有可用更新（v{ $available_version }）{ $notice_end }

journal.window.shared.status.pane.version.update.installed = v{ $current_version } · v{ $installed_version } 已安装，并在你的 journal 下次启动时开始运行

journal.window.shared.status.pane.visible.text.a.security.update.is.installed.restart = 一项安全更新已安装。重新启动你的 journal 以完成它。

journal.window.shared.status.pane.visible.text.couldn.t.check.for.security.updates = 无法检查安全更新。

journal.window.shared.status.pane.visible.text.device.status.is.unavailable.right.now = 设备状态目前不可用。

journal.window.shared.status.pane.visible.text.devices.are.adding.to.your.journal = 设备正在向你的 journal 添加内容

journal.window.shared.status.pane.visible.text.hide.details = 隐藏详细信息

journal.window.shared.status.pane.visible.text.just.now = 刚刚

journal.window.shared.status.pane.visible.text.no.devices.are.running.the.solstone = 还没有设备在运行 solstone 应用。设置一台，开始使用你的 journal。

journal.window.shared.status.pane.visible.text.no.messages.yet = 还没有消息

journal.window.shared.status.pane.visible.text.no.notifications.held.back = 没有暂留的通知

journal.window.shared.status.pane.visible.text.no.notifications.yet = 还没有通知

journal.window.shared.status.pane.visible.text.nothing.held.back.nothing.new = 没有暂留的，也没有新的

journal.window.shared.status.pane.visible.text.show.details = 显示详细信息

journal.window.shared.status.pane.visible.text.solstone.app.install.linux.packages = solstone.app/install#linux-packages

journal.window.shared.status.pane.visible.text.under.a.minute = 不到一分钟

journal.window.shared.status.pane.visible.text.unknown = 未知

journal.window.shared.status.pane.visible.text.view.device.health = 查看设备运行状况 →

journal.window.shared.status.pane.visible.text.view.device.status = 查看设备状态 →

journal.window.shared.status.pane.window.explanation.a.device.hasn.t.added.to = 有一台设备最近没有向你的 journal 添加内容。

journal.window.shared.status.pane.window.explanation.a.device.needs.attention = 有一台设备需要处理

journal.window.shared.status.pane.window.explanation.installed.from.a.package.updates.come = 已通过软件包安装。更新通过你的系统的更新程序获取。

journal.window.shared.status.pane.window.explanation.installs.on.a.connection.that.isn = 在不按流量计费的连接上安装

journal.window.shared.status.pane.window.explanation.once.a.day.your.journal.and = 你的 journal 和 solstone 应用每天检查一次新版本，并在后台安装。你的 journal 从不会自行重新启动。

journal.window.shared.status.pane.window.explanation.once.a.day.your.journal.checks = 你的 journal 每天检查一次新版本，并在后台安装。它从不会自行重新启动。

journal.window.shared.status.pane.window.explanation.update.your.journal.automatically = 自动更新你的 journal？

journal.window.shared.status.pane.window.explanation.what.it.adds.isn.t.reaching = 它添加的内容送不到你的 journal。

journal.window.shared.websocket.label.a.device.hasn.t.added.recently = 有一台设备最近没有添加内容

journal.window.shared.websocket.label.a.device.needs.attention = 有一台设备需要处理

journal.window.shared.websocket.label.attention = 需处理

journal.window.shared.websocket.label.can.t.confirm = 无法确认

journal.window.shared.websocket.label.connecting = 正在连接

journal.window.shared.websocket.label.disconnected = 已断开连接

journal.window.shared.websocket.label.going.in = 正在接收

journal.window.shared.websocket.label.no.devices.connected = 没有已连接的设备

journal.window.shared.websocket.label.reconnect.now = 立即重新连接

journal.window.shared.websocket.label.show.details = 显示详细信息

journal.window.shared.websocket.message.last.reconnect.attempt.failed = 上一次重新连接尝试失败。

journal.window.shared.websocket.message.live.updates.connected = 实时更新已连接

journal.window.shared.websocket.message.reconnecting.some.features.may.be.delayed = 正在重新连接。部分功能可能会延迟

journal.window.shared.websocket.modal.action.try.now = 立即重试

journal.window.shared.websocket.modal.action.trying = 正在重试…

journal.window.shared.websocket.modal.helper.long = 仍在尝试。检查你的 journal 是否正在运行，以及网络是否正常。

journal.window.shared.websocket.modal.offline.helper = 恢复在线后会自动重试。

journal.window.shared.websocket.modal.offline.status = 这台设备已离线

journal.window.shared.websocket.modal.sr.lost = 连接已断开。正在重新连接到你的 journal。

journal.window.shared.websocket.modal.sr.offline = 这台设备已离线。恢复在线后会重试。

journal.window.shared.websocket.modal.sr.reconnected = 已重新连接到你的 journal。

journal.window.shared.websocket.modal.sr.still.trying = 仍在尝试重新连接到你的 journal。

journal.window.shared.websocket.modal.status.trying = 正在尝试 · 第 { $attempt } 次尝试

journal.window.shared.websocket.modal.status.waiting = { $quantity ->
       *[other] { $seconds } 秒后重试 · 已尝试 { $attempts } 次
    }

journal.window.shared.websocket.modal.title = 正在重新连接到你的 journal

journal.window.shared.websocket.reconnect.failed.history = 上一次重新连接尝试失败。最近的尝试：{ $attempt_times }

journal.window.shared.websocket.reconnect.failed.no.history = 上一次重新连接失败。还没有重新连接的记录。

journal.window.shared.websocket.title.connection.lost = 连接已断开

journal.window.shared.websocket.title.reconnected = 已重新连接

journal.window.shell.badge.attention = （{ $count } 个需要处理）

journal.window.shell.badge.review = （{ $count } 个待检查）

journal.window.shell.badge.uncertain = （状态未确认）

journal.window.shell.connecting = 正在连接…

journal.window.shell.error.pinned.must.be.a.boolean = pinned 必须是布尔值

journal.window.shell.error.pins.request.must.be.an.object = pins 请求必须是对象

journal.window.shell.error.that.view.can.t.be.pinned = 这个视图无法固定

journal.window.shell.error.the.pins.request.could.not.be.read = 无法读取 pins 请求

journal.window.shell.error.unknown.view = 未知视图

journal.window.shell.error.view.must.be.a.string = view 必须是字符串

journal.window.shell.error.your.settings.couldn.t.be.read = 无法读取你的设置。

journal.window.shell.guard.authorization.revoked = 那台已配对设备的访问权限已撤销，因此无法使用。

journal.window.shell.guard.authorization.revoked.detail = 已撤销配对设备的访问权限

journal.window.shell.guard.authorization.unavailable.detail = 已配对设备的授权不可用

journal.window.shell.guard.authorization.unavailable.mac = 你的 journal 无法检查哪些设备与它配对。如果这种情况持续出现，在你的 journal 运行的那台 mac 上，从 journal 应用的 journal 菜单打开管理员终端，并运行 `{ $slot1 }`。

journal.window.shell.guard.authorization.unavailable.other = 你的 journal 无法检查哪些设备与它配对。如果这种情况持续出现，在你的 journal 运行的那台电脑上运行 `{ $slot1 }`。

journal.window.shell.guard.form.denied = 你的 journal 拒绝了这个请求，因为它不是由你的 journal 自己的页面发出的。

journal.window.shell.guard.form.detail = 更改状态的请求需要 { $slot1 }

journal.window.shell.guard.host.denied = 你的 journal 的 Web 应用只能在运行它的电脑上，从 { $slot1 }、{ $slot2 } 或 { $slot3 } 打开。

journal.window.shell.guard.host.detail = 主机不被允许

journal.window.shell.guard.origin.detail = 跨源请求

journal.window.shell.guard.read.only = 这个 journal 是只读的。

journal.window.shell.guard.site.denied = 你的 journal 的 Web 应用拒绝了这个请求，因为它来自另一个网站。

journal.window.shell.guard.site.detail = 跨站请求

journal.window.shell.last.message = 上一条消息：

journal.window.shell.loading = 正在加载…

journal.window.shell.notifications.empty = 还没有通知

journal.window.shell.notifications.enable = 启用浏览器通知

journal.window.shell.notifications.label = 通知

journal.window.shell.notifications.quiet = 静默通知

journal.window.shell.notifications.quiet.explanation = 后台服务中未作为通知显示的错误。

journal.window.shell.notifications.recent = 最近的通知

journal.window.shell.pin.error.invalid = 这项设置无法保存，因为有一个值无效。

journal.window.shell.pin.error.save = 无法保存你的设置。

journal.window.shell.presentation.banner = 正在演示 · 按 Shift+P 退出

journal.window.shell.rail.group.keeps = 你的 journal

journal.window.shell.rail.group.runs = 运行

journal.window.shell.rail.group.shape = 整理

journal.window.shell.redirect.instruction = 你应该会被自动重定向到目标 URL：{ $destination_link }。如果没有，点按链接。

journal.window.shell.redirect.title = 正在重定向…

journal.window.shell.settings.read.failed = 无法读取你的设置。

journal.window.shell.skip.to.workspace = 跳到工作区

journal.window.shell.state = 状态：

journal.window.shell.status = 状态

journal.window.shell.status.details = journal 状态详细信息

journal.window.shell.status.silent.devices = { $count }{ $slot1 }台设备最近没有添加过

journal.window.shell.technical.details = 技术详细信息

journal.window.shell.title = journal

journal.window.shell.update.link = 如何更新你的 journal

journal.window.shell.uptime = 运行时间：

journal.window.shell.version = 版本

journal.window.shell.version.unknown = 版本未知

journal.window.shell.views = 视图

journal.window.status.report.failed = 状态报告失败

journal.window.status.report.unavailable = 状态报告不可用

journal.window.tiles.err.assetcorrupt = 这张卡片保存的某个文件与其校验和不匹配。

journal.window.tiles.err.assettoolarge = 这张卡片里的某个文件过大，无法添加。

journal.window.tiles.err.blobsizemismatch = 这张卡片中的某个文件大小与所列不一致，因此未添加。

journal.window.tiles.err.cidmismatch = 这张卡片与其校验和不匹配，因此未添加。

journal.window.tiles.err.didresolutionfailed = 你的 journal 无法查到该卡片地址的发布者。

journal.window.tiles.err.duplicatetile = 这张卡片已在你的 journal 里。

journal.window.tiles.err.invalidaturi = 这不是有效的公开卡片地址。

journal.window.tiles.err.invalidcar = 这不是有效的 .tile 文件。

journal.window.tiles.err.invaliddrisl = 无法读取这张卡片的元数据。

journal.window.tiles.err.invalidpath = 这张卡片列出了无效的文件路径，因此未添加。

journal.window.tiles.err.invalidrootmime = 这张卡片的起始页不是 HTML，因此未添加。

journal.window.tiles.err.invalidstate = 当前无法对这张卡片执行该操作。

journal.window.tiles.err.libraryquotaexceeded = 你的 journal 中的卡片数量已达上限。先移除一张卡片，再添加新的。

journal.window.tiles.err.makermismatch = 智能体只能为其推荐的卡片建议更新。

journal.window.tiles.err.manifestcidmismatch = 这张卡片的标头与其校验和不匹配，因此未添加。

journal.window.tiles.err.missingresource = 这张卡片缺少所列文件，因此未添加。

journal.window.tiles.err.missingroot = 这张卡片缺少起始页，因此未添加。

journal.window.tiles.err.packagetoolarge = 这张卡片过大，无法添加。

journal.window.tiles.err.payloadtoolarge = 该消息对卡片视图来说过大。

journal.window.tiles.err.pdsfetchfailed = 你的 journal 暂时无法下载该卡片。稍后重试。

journal.window.tiles.err.registrycorrupt = 你的 journal 无法读取其卡片列表。该文件保持原样。

journal.window.tiles.err.reservedpath = 这张卡片使用了保留的文件路径，因此未添加。

journal.window.tiles.err.sessionlimit = 你的 journal 上打开的卡片过多。关闭一张未使用的卡片，或稍后再试。

journal.window.tiles.err.sessionnotfound = 这个卡片视图已结束。重新打开该卡片即可继续。

journal.window.tiles.err.ssrfblocked = 因为该地址不指向标准的公开 HTTPS 地址，你的 journal 已将其拒绝。

journal.window.tiles.err.storeunavailable = 你的 journal 无法读取或保存这张卡片的数据。

journal.window.tiles.err.tilenotfound = 在你的 journal 里未找到该卡片。

journal.window.tiles.err.toomanyresources = 这张卡片包含过多文件，无法添加。

journal.window.tiles.err.unreferencedblock = 这张卡片包含未列出的额外数据，因此未添加。

journal.window.tiles.err.unsupportedheader = 这张卡片包含不受支持的标头，因此未添加。

journal.window.tiles.err.wasmhint = 这张卡片似乎使用了 WebAssembly，而卡片视图不支持该功能。

journal.window.view.activities.date.count = { $quantity ->
    *[other] { $count } 个活动

}

journal.window.view.activities.date.none = 没有活动

journal.window.view.activities.date.one = 活动

journal.window.view.activities.date.other = 活动

journal.window.view.activities.description = 你每天做的事，按分面排列

journal.window.view.activities.label = 活动

journal.window.view.activities.source = 由你的 journal 根据你分享的内容写成

journal.window.view.agents.description = 连接智能体，由它在你选择的范围内阅读并搜索你的 journal

journal.window.view.agents.label = 智能体

journal.window.view.agents.source = 你连接的智能体

journal.window.view.backup.description = 你的 journal 的一份加密副本，只有你能读取

journal.window.view.backup.label = 备份

journal.window.view.backup.source = 你自己的存储空间，或由 { $slot1 } 运营的存储空间

journal.window.view.body.date.count = { $quantity ->
   *[other] { $count } 个读数

}

journal.window.view.body.date.none = 没有读数

journal.window.view.body.date.one = 读数

journal.window.view.body.date.other = 读数

journal.window.view.body.description = 睡眠、体能训练和心脏相关读数

journal.window.view.body.label = 身体

journal.window.view.body.source = 来自你已连接的来源和导入内容

journal.window.view.curation.description = 你的 journal 建议的更改，供你接受或跳过

journal.window.view.curation.label = 建议

journal.window.view.curation.source = 你的 journal 在工作时提出的建议

journal.window.view.entities.description = 你的 journal 留着的人、公司、项目、工具和地点，供你编辑、合并或隐藏

journal.window.view.entities.label = 实体

journal.window.view.entities.source = 你的 journal 在它所留着的内容里找到的名称

journal.window.view.experiences.date.count = { $quantity ->
   *[other] { $count } 段经历

}

journal.window.view.experiences.description = 从你的活动中归纳出的值得回顾的经历与时刻

journal.window.view.experiences.label = 经历

journal.window.view.experiences.source = 由你的 journal 从你的活动归组而成，或由你发起

journal.window.view.export.description = 把你的 journal 打包成 ZIP，以便保存或移到另一台电脑。

journal.window.view.export.label = 导出

journal.window.view.export.source = 当前这个 journal 里的全部内容

journal.window.view.health.description = 查看处理进度、设备和错误，了解 journal 是否跟得上。

journal.window.view.health.label = 运行状况

journal.window.view.health.source = 你的 journal 自己的检查

journal.window.view.home.description = 今天和昨天的文字回顾，以及 journal 需要你处理的事项。

journal.window.view.home.label = 今天

journal.window.view.home.source = 由你的 journal 根据其中的全部内容写成

journal.window.view.import.description = 导入聊天、日历、笔记、音频和体能训练

journal.window.view.import.label = 导入

journal.window.view.import.source = 你导入的文件

journal.window.view.items.description = 你的 journal 中的全部文档、笔记、转写、照片和截图

journal.window.view.items.label = 内容

journal.window.view.items.source = 来自你的文件夹、导入和设备

journal.window.view.map.date.count = { $quantity ->
   *[other] { $count } 条记录

}

journal.window.view.map.date.none = 没有位置

journal.window.view.map.date.one = 记录

journal.window.view.map.date.other = 记录

journal.window.view.map.description = 你逐日所在的位置，以及你命名的地点

journal.window.view.map.label = 地图

journal.window.view.map.source = 在手机上开启定位后，位置数据来自手机上的 solstone 应用。

journal.window.view.more.label = 更多

journal.window.view.network.description = 配对手机或电脑，以及你的设备如何连上你的 journal

journal.window.view.network.label = 网络

journal.window.view.network.source = 你的设备

journal.window.view.notifications.description = 阅读保存在你的 journal 里的每周回顾、访问通知和警告。

journal.window.view.notifications.label = 通知

journal.window.view.notifications.source = 来自你的 journal，包括提醒已关闭时

journal.window.view.search.description = 在你的 journal 里的任何地方查找词语和短语

journal.window.view.search.label = 搜索

journal.window.view.search.source = 你的 journal 留着的全部内容

journal.window.view.settings.description = 你的资料、密钥、转写、存储空间和分面

journal.window.view.settings.label = 设置

journal.window.view.sources.description = 你的设备上次向你的 journal 添加内容的时间。

journal.window.view.sources.label = 来源

journal.window.view.sources.source = 你已配对的设备

journal.window.view.speakers.date.count = { $quantity ->
    *[other] { $count } 段

}

journal.window.view.speakers.date.none = 没有内容段

journal.window.view.speakers.date.one = 段

journal.window.view.speakers.date.other = 段

journal.window.view.speakers.description = 音频里有哪些声音：教 journal 识别你的声音、给其他声音命名、修正发言归属

journal.window.view.speakers.label = 说话人

journal.window.view.speakers.source = 你分享的音频里的声音

journal.window.view.stats.description = 你的 journal 留着多少，以及它完成了多少处理

journal.window.view.stats.label = 统计

journal.window.view.stats.source = 你的 journal 自己的计数

journal.window.view.status.label = 状态

journal.window.view.support.description = 提交报告，或查看已提交报告的进展

journal.window.view.support.label = 支持

journal.window.view.thinking.description = 思考进行的地方，以及每一次运行

journal.window.view.thinking.label = 思考

journal.window.view.thinking.source = 在你的 journal 的电脑上，在由 { $slot1 } 运营的 confidential processing 上，或使用你自己的模型

journal.window.view.transcripts.date.count = { $quantity ->
    *[other] { $count } 段

}

journal.window.view.transcripts.date.none = 没有内容段

journal.window.view.transcripts.date.one = 段

journal.window.view.transcripts.date.other = 段

journal.window.view.transcripts.description = 按时间查看说过的话和屏幕上的内容，并收听对应的音频

journal.window.view.transcripts.label = 转写

journal.window.view.transcripts.source = 来自 solstone 应用通过你的麦克风和屏幕接收的内容，以及你导入的内容

journal.window.view.year.description = 一次看全年：每一天，以及按周排列的每个地点和名称

journal.window.view.year.label = 年

journal.window.view.year.source = 根据你的 journal 留着的内容计数

journal.window.year.copy.days.days = 天

journal.window.year.copy.days.lede.location = 每一格是一天，颜色对应该天的位置记录数量。

journal.window.year.copy.days.lede.activities = 每一格是一天，颜色对应该天的活动数量。

journal.window.year.copy.days.lede.experiences = 每一格是一天，颜色对应该天的经历数量。

journal.window.year.copy.empty.action.see.your.sources = 查看你的来源

journal.window.year.copy.empty.detail.once.your.journal.has.activities.places = 当 journal 有了某一天的活动、地点或名称，这里就会显示那一年的内容。

journal.window.year.copy.empty.nothing.here.yet = 这里还没有内容。

journal.window.year.copy.error.this.didn.t.load = 这个未能加载。

journal.window.year.copy.find.find.a.place.or.a.name = 查找地点或名称

journal.window.year.copy.layer.label.what.to.count = 要计数的内容

journal.window.year.copy.names.unavailable.names.aren.t.listed.your.journal = 名称未列出：你的 journal 无法检查要排除哪些。

journal.window.year.copy.other.names.other.names = 其他名称

journal.window.year.copy.peek.hint.choose.a.row.or.a.week = 选择一行，或选择该行中的一周，查看对应的日期。

journal.window.year.copy.places.places = 你地图上的地点

journal.window.year.copy.places.unavailable.places.aren.t.listed.the.place = 地点未列出：随你的 journal 附带的地点名称无法读取。

journal.window.year.copy.retry.try.again = 重试

journal.window.year.copy.step.label.other.years = 其他年份

journal.window.year.copy.switch.label.how.to.see.this.year = 如何查看这一年

journal.window.year.copy.threads.lede.each.row.is.a.place.or = 每一行是你的 journal 找到的地点或名称，按出现天数从多到少排列。每一条是一周，颜色表示这个地点或名称在那一周出现了多少天。

journal.window.year.copy.threads.threads = 脉络

journal.window.year.copy.title.year = 年

journal.window.year.copy.week.after.the.later.week.with.days.on = 这一行中接下来有记录的一周

journal.window.year.copy.week.before.the.earlier.week.with.days.on = 这一行中前一个有记录的周

journal.window.year.days.empty = { $year } 年没有这类内容。

journal.window.year.months.label.apr = 4月

journal.window.year.months.label.aug = 8月

journal.window.year.months.label.dec = 12月

journal.window.year.months.label.feb = 2月

journal.window.year.months.label.jan = 1月

journal.window.year.months.label.jul = 7月

journal.window.year.months.label.jun = 6月

journal.window.year.months.label.mar = 3月

journal.window.year.months.label.may = 5月

journal.window.year.months.label.nov = 11月

journal.window.year.months.label.oct = 10月

journal.window.year.months.label.sep = 9月

journal.window.year.source.or.date.unit.label.activities = 活动

journal.window.year.source.or.date.unit.label.activity = 活动

journal.window.year.source.or.date.unit.label.experience = 经历

journal.window.year.source.or.date.unit.label.experiences = 经历

journal.window.year.source.or.date.unit.label.location = 位置

journal.window.year.source.or.date.unit.label.no.activities = 没有活动

journal.window.year.source.or.date.unit.label.no.experiences = 没有经历

journal.window.year.source.or.date.unit.label.no.location = 没有位置

journal.window.year.source.or.date.unit.label.record = 记录

journal.window.year.source.or.date.unit.label.records = 记录

journal.window.year.thread.cell.week.days = { $days_quantity ->
   *[other] { $thread_name }，{ $week_start } 这一周：{ $days_count } 天

}

journal.window.year.thread.days.in.year = { $days_quantity ->
   *[other] { $year } 年有 { $days_count } 天，从 { $first_day } 到 { $last_day }，跨越 { $weeks_quantity ->
      *[other] { $weeks_count } 周。
   }

}

journal.window.year.thread.empty = { $year } 年没有地点或名称。

journal.window.year.thread.find.empty = { $year } 年没有叫这个名称的内容。

journal.window.year.thread.group.name.count = { $total_quantity ->
   *[other] { $total_count } 个名称

}

journal.window.year.thread.group.place.count = { $total_quantity ->
   *[other] { $total_count } 个地点

}

journal.window.year.thread.jump.to.first.day = 从 { $first_day } 开始

journal.window.year.thread.list.empty = { $year } 年没有列出任何内容。

journal.window.year.thread.week.day.links = { $days_quantity ->
   *[other] 这一周的 { $days_count } 天：{ $day_links }

}

journal.window.year.thread.week.range = { $start_day } 到 { $end_day } 这一周

journal.window.year.threads.show.more = 显示更多（还剩 { $remaining } 项）

journal.window.year.type.labels.company.companies = 公司

journal.window.year.type.labels.organization.organizations = 组织

journal.window.year.type.labels.person.people = 人

journal.window.year.type.labels.place.named.places = 你的 journal 里出现过的地点

journal.window.year.type.labels.project.projects = 项目

journal.window.year.type.labels.tool.tools = 工具

journal.window.year.view.empty = { $year } 年没有可在这里显示的内容。

journal.window.year.year.invalid = 无法使用这个年份。

journal.window.year.year.invalid.detail = 无效的年份，应为 YYYY
journal.window.chrome.portal.english.notice = 服务门户中的合同步骤为英语。如果你有问题，在 support.solstone.app 提问。


journal.window.home.languages.pilot.local.heading = { $language }语音已准备好在你的 journal 所在的电脑上试用

journal.window.home.languages.pilot.local.body.model.only = 你现在可以在你的 journal 所在的电脑上以本机试点方式试用{ $language }语音转写。如果尚未安装且允许自动下载，你的 journal 所在的电脑会为设定为{ $language }的等待中或新录音下载约 { $model_size } 的语音模型文件以及本机语音辅助程序。confidential processing 不支持转写{ $language }。

journal.window.home.languages.pilot.local.body.total = 你现在可以在你的 journal 所在的电脑上以本机试点方式试用{ $language }语音转写。如果尚未安装且允许自动下载，你的 journal 所在的电脑会为设定为{ $language }的等待中或新录音下载约 { $total_size } 的语音文件。confidential processing 不支持转写{ $language }。
journal.window.home.languages.pilot.local.body.zero.extra = 你现在可以在你的 journal 所在的电脑上以本机试点方式试用{ $language }语音转写。{ $language }会使用那里已有的语音文件，无需额外下载。confidential processing 不支持转写{ $language }。
journal.window.home.languages.pilot.local.body.no.estimate = 你现在可以在你的 journal 所在的电脑上以本机试点方式试用{ $language }语音转写。前往转写设置查看你的 journal 所在的电脑是否需要下载语音文件。confidential processing 不支持转写{ $language }。

journal.window.home.languages.pilot.local.action = 打开转写设置

journal.window.home.languages.pilot.local.tell = 我们想知道哪些对你有用，哪些还不行。随时可以在支持页面用“创建报告”告诉我们。

journal.window.home.languages.pilot.hosted.unavailable.heading = confidential processing 不支持{ $language }语音

journal.window.home.languages.pilot.hosted.unavailable.body = 你的 journal 所在的电脑上已提供{ $language }本机试点。设定为{ $language }的音频会留在你的 journal 里等待，不会被发送出去。在思考页将音频转写切换到你的 journal 所在的电脑，即可试用该本机试点。

journal.window.home.languages.pilot.hosted.unavailable.action = 打开思考

journal.window.home.languages.pilot.hosted.unavailable.tell = 我们想知道哪些对你有用，哪些还不行。随时可以在支持页面用“创建报告”告诉我们。

journal.window.health.speech.packs.row.title = { $language }语音文件

journal.window.health.speech.packs.state.downloading = 正在下载{ $language }语音文件

journal.window.health.speech.packs.state.downloading.received.only = 正在下载{ $language }语音文件（已下载 { $received }）

journal.window.health.speech.packs.state.verifying = 正在检查{ $language }语音文件

journal.window.health.speech.packs.state.offline = 等待重试{ $language }下载

journal.window.health.speech.packs.state.metered = 按流量计费的网络上已暂停{ $language }下载

journal.window.health.speech.packs.state.manual = 未安装{ $language }语音文件

journal.window.health.speech.packs.state.suppressed = 已为此 journal 关闭{ $language }语音文件

journal.window.health.speech.packs.state.low.disk = 磁盘空间不足，无法安装{ $language }语音文件

journal.window.health.speech.packs.state.failed = { $language }语音设置未能完成

journal.window.health.speech.packs.state.update.failed = { $language }语音文件正常运行中（更新未能完成）

journal.window.health.speech.packs.state.update.metered = { $language }语音文件正常运行中（按流量计费的网络上已暂停更新）

journal.window.health.speech.packs.state.hosted.unavailable = confidential processing 不支持转写{ $language }

journal.window.health.speech.packs.state.target.unsupported = 你的 journal 所在的电脑无法运行本机{ $language }转写

journal.window.health.speech.packs.state.unsupported.language = { $language }转写不可用

journal.window.health.speech.packs.state.unknown = 无法检查{ $language }语音文件

journal.window.health.speech.packs.state.unknown.generic = 无法检查语音文件

journal.window.health.speech.packs.explanation.offline = 你的 journal 所在的电脑无法连上 updates.solstone.app。目前已保存 { $saved }；它会自动重试。

journal.window.health.speech.packs.explanation.offline.zero.saved = 你的 journal 所在的电脑无法连上 updates.solstone.app。它会自动重试。

journal.window.health.speech.packs.explanation.metered = 自动下载会在按流量计费的连接上暂停。连接到不按流量计费的网络后，你的 journal 所在的电脑会为设定为{ $language }的等待中或新录音下载{ $language }语音文件，你也可以在转写设置中开始下载。

journal.window.health.speech.packs.explanation.manual = 此 journal 已关闭自动下载语音包。在转写设置中安装{ $language }。

journal.window.health.speech.packs.explanation.suppressed = 此 journal 的语音包（{ $language }）已移除或取消。在转写设置中安装它，或在记忆视图中更改等待中录音的语言。

journal.window.health.speech.packs.explanation.low.disk = 你的 journal 所在的电脑需要约 { $required } 可用空间（当前可用 { $free }）。在那里腾出空间，然后在转写设置中重试。

journal.window.health.speech.packs.explanation.failed = 打开转写设置以重试。

journal.window.health.speech.packs.explanation.update.failed = 已安装的{ $language }语音文件仍正常转写。打开转写设置以重试更新。

journal.window.health.speech.packs.explanation.update.metered = 已安装的{ $language }语音文件仍正常转写。打开转写设置以在按流量计费的连接上下载更新，或等待不按流量计费的网络。

journal.window.health.speech.packs.explanation.hosted.unavailable.can.local = 等待中的音频会留在你的 journal 里，不会被发送出去。在思考页将音频转写切换到你的 journal 所在的电脑，即可试用{ $language }本机试点。

journal.window.health.speech.packs.explanation.hosted.unavailable.no.local = 等待中的音频会留在你的 journal 里，不会被发送出去。

journal.window.health.speech.packs.explanation.unsupported.language = 此版本尚未提供{ $language }转写。等待中的录音会留在你的 journal 里。

journal.window.health.speech.packs.explanation.unknown = 目前无法读取{ $language }的本机状态。

journal.window.health.speech.packs.explanation.unknown.generic = 目前无法读取本机语音文件状态。

journal.window.health.speech.packs.waiting = { $count ->
   *[other] { $count } 段录音等待中
}

journal.window.health.speech.packs.open.transcripts = 在记忆中查看

journal.window.health.speech.packs.open.settings = 打开转写设置

journal.window.health.speech.packs.open.thinking = 打开思考
journal.window.health.ocr.packs.explanation.failed = 打开资料设置以重试。
journal.window.health.ocr.packs.explanation.low.disk = 你的 journal 所在的电脑需要约 { $required } 可用空间（当前可用 { $free }）。在那里腾出空间，然后在资料设置中重试。
journal.window.health.ocr.packs.explanation.low.disk.unknown.free = 无法检查你的 journal 所在的电脑上的可用空间；需要约 { $required } 可用空间。检查那里的可用空间，然后在资料设置中重试。
journal.window.health.ocr.packs.explanation.offline = 你的 journal 所在的电脑无法连上 updates.solstone.app。目前已保存 { $saved }；它会自动重试。
journal.window.health.ocr.packs.explanation.offline.manual = 目前已保存 { $saved }。等你的 journal 所在的电脑恢复在线后，打开资料设置重试。
journal.window.health.ocr.packs.explanation.offline.manual.zero.saved = 等你的 journal 所在的电脑恢复在线后，打开资料设置重试。
journal.window.health.ocr.packs.explanation.offline.zero.saved = 你的 journal 所在的电脑无法连上 updates.solstone.app。它会自动重试。
journal.window.health.ocr.packs.explanation.unknown = 目前无法读取{ $language }的本机状态。
journal.window.health.ocr.packs.explanation.waiting.metered = 当你的 journal 所在的电脑使用按流量计费的连接时，自动下载会暂停。将其连接到不按流量计费的网络后，在资料设置中开始下载，或在那里选择“仍然下载”。
journal.window.health.ocr.packs.open.settings = 打开资料设置
journal.window.health.ocr.packs.row.title = { $language }屏幕和 PDF 文字文件
journal.window.health.ocr.packs.state.downloading = 正在下载{ $language }屏幕和 PDF 文字文件
journal.window.health.ocr.packs.state.downloading.received.only = 正在下载{ $language }屏幕和 PDF 文字文件（已下载 { $received }）
journal.window.health.ocr.packs.state.failed = { $language }屏幕和 PDF 文字下载未能完成
journal.window.health.ocr.packs.state.low.disk = 没有足够的可用空间存放{ $language }屏幕和 PDF 文字文件
journal.window.health.ocr.packs.state.offline = 等待重试{ $language }文字下载
journal.window.health.ocr.packs.state.offline.manual = 无法连上 updates.solstone.app 以获取{ $language }文字文件
journal.window.health.ocr.packs.state.unknown = 无法检查{ $language }屏幕和 PDF 文字文件
journal.window.health.ocr.packs.state.verifying = 正在检查{ $language }屏幕和 PDF 文字文件
journal.window.health.ocr.packs.state.waiting.metered = 按流量计费的网络上已暂停{ $language }文字下载
journal.window.home.originals.back.today = 返回今天
journal.window.home.originals.card.items.total = { $quantity ->
   *[other] { $total_count } 项待检查
}
journal.window.home.originals.page.title = 待检查的原始文件
journal.window.loading.memories = 正在加载记忆…
journal.window.loading.threads = 正在加载脉络…
journal.window.view.atmosphere.description = 将你的 journal 设为你的 Atmosphere 个人数据服务器，或连接现有账户。
journal.window.view.atmosphere.label = Atmosphere
journal.window.view.atmosphere.source = 你的 journal 和公开的 Atmosphere 目录
journal.window.view.memories.description = 你的 journal 中某天的照片、对话和地点
journal.window.view.memories.label = 记忆
journal.window.view.memories.source = 来自你的设备和导入内容

journal.window.home.visible.text.say.something.next = 。说点什么，它就会出现在下一段里。
journal.window.items.error.more = 无法加载更多项。重试。
journal.window.search.glow.modality.tapped = 轻点
journal.window.shared.app.label.disable = 停用
journal.window.shared.import.item.source.apple.journal = Apple“手记”
journal.window.shared.import.item.source.apple.notes = 备忘录
journal.window.shared.import.item.source.day.one = Day One
journal.window.shared.import.item.source.daylio = Daylio
journal.window.shared.import.item.source.google.keep = Google Keep
journal.window.shared.import.item.source.old.blogs = 旧博客
journal.window.shared.status.pane.post.failed = 无法完成该操作。重试。
journal.window.shared.status.pane.security.device.update.generic = { $device_name } 上的 solstone 应用缺少一项安全修复。
journal.window.shared.status.pane.security.journal.update.generic = 你的 journal 缺少一项安全修复。
journal.window.shared.status.pane.security.unnamed.device.update.generic = 你有一台设备上的 solstone 应用缺少一项安全修复。
journal.window.year.days.scroll.earlier = 向左滚动查看更早的月份

journal.setup.recovery.check = 检查恢复状态
journal.setup.recovery.checking = 正在检查恢复状态…
journal.setup.recovery.continue = 继续恢复
journal.setup.recovery.credentials.incomplete = 输入两项存储凭据。
journal.setup.recovery.credentials.update = 更新存储凭据
journal.setup.recovery.details = 恢复详细信息
journal.setup.recovery.key.hide = 隐藏密钥
journal.setup.recovery.key.label = 恢复密钥
journal.setup.recovery.key.required = 输入你的恢复密钥。
journal.setup.recovery.key.show = 显示密钥
journal.setup.recovery.region = 区域（可选）
journal.setup.recovery.restoring = 正在恢复你的 journal…
journal.setup.recovery.result.unread = 无法读取恢复结果。检查恢复状态。
journal.setup.recovery.secret.hide = 隐藏密钥
journal.setup.recovery.secret.show = 显示密钥
journal.setup.recovery.stop = 停止恢复
journal.setup.recovery.stop.unread = 无法读取停止结果。检查恢复状态。
journal.setup.recovery.unavailable = 无法使用恢复记录，因此你的 journal 还没准备好。获取帮助，并在此之前让备份保持原样：它可能留着你的 journal 的唯一副本。
journal.setup.recovery.unfinished = 恢复尚未完成。输入你的恢复密钥以继续。
journal.setup.restore.application.key.id = 应用密钥 ID
journal.setup.restore.back = 改为新建 journal
journal.setup.restore.choose = 选择备份
journal.setup.restore.door = 从备份恢复
journal.setup.restore.explanation = 你的 journal 会以你选择的备份作为起点。
journal.setup.restore.find = 查找备份
journal.setup.restore.finding = 正在查找你的备份…
journal.setup.restore.heading = 恢复你的 journal
journal.setup.restore.latest = · 最新
journal.setup.restore.none = 该位置没有 journal 备份。
journal.setup.restore.older = 显示更早的备份
journal.setup.restore.reason.integrity.failed = 这份备份未通过完整性检查，可能已损坏，所以你的 journal 还没准备好使用。改为新建 journal，或访问 { $support } 获取帮助。
journal.setup.restore.reason.integrity.unverified = 你的 journal 已复制完成，但随后的检查无法确认备份是否完好，因此你的 journal 尚未准备就绪。重试，或改为新建 journal。
journal.setup.restore.reason.space = 可用空间不足，无法进行这次恢复，因此未做任何更改。腾出一些空间后重试。
journal.setup.restore.reason.stopped = 恢复在中途停止，所以你的 journal 还没准备好使用。重试，或改为新建 journal。
journal.setup.restore.start = 恢复你的 journal
journal.setup.restore.starting = 正在启动恢复…
journal.setup.thinking.requirements = 要求
journal.window.search.transactions.only = 仅显示交易

journal.setup.recovery.unfinished.storage = 恢复尚未完成。输入你的恢复密钥和两项存储凭据以继续。

journal.window.body.empty.choice.apple = 导入 Apple Health 导出文件

journal.window.body.empty.choice.garmin = 连接 Garmin

journal.window.body.empty.choice.oura = 连接 Oura

journal.window.body.empty.choice.strava = 导入 Strava 下载文件

journal.window.body.empty.computer = Apple Health、Oura 和 Garmin 需要运行在电脑上的 journal。

journal.window.body.empty.lead = 这里还没有内容。迁入你的体能训练和其他身体数据：

journal.window.home.narrative.coverage.day = { $activity_quantity ->
   *[other] 基于今天的 { $count } 项活动生成。
    }

journal.window.home.narrative.coverage.day.since = { $activity_quantity ->
   *[other] 基于今天的 { $count } 项活动，以及你的 journal 自 { $start_time } 以来处理的内容生成。
    }

journal.window.home.originals.group.delete.heading = 删除来自 { $group_name } 的原始文件？

journal.window.home.originals.group.delete.permanent = { $quantity ->
   *[other] { $original_count } 个原始文件（{ $size }）会立即删除，不经过回收站。
    }

journal.window.home.originals.group.delete.rest = 文字、笔记和其他所有内容都会保留。

journal.window.home.originals.group.delete.trash = { $quantity ->
   *[other] { $original_count } 个原始文件（{ $size }）会移到回收站。
    }

journal.window.home.originals.group.heading = 按月份和设备

journal.window.home.originals.group.keep.backup = 你的备份复制过的原始文件，会在下次备份后重新出现在这个列表中。

journal.window.home.originals.group.keep.count = { $quantity ->
   *[other] { $original_count } 个原始文件（{ $size }）会留在原处。
    }

journal.window.home.originals.group.keep.heading = 暂时保留来自 { $group_name } 的原始文件？

journal.window.home.originals.group.keep.retention = 由保留设置标记的原始文件，会在列表下次重建时重新出现（每天一次）。

journal.window.home.originals.group.left.count = { $quantity ->
   *[other] 还剩 { $original_count } 个原始文件。
    }

journal.window.home.originals.group.left.none = 这里没有剩下需要决定的内容。

journal.window.home.originals.group.left.out = { $quantity ->
   *[other] { $recording_count } 个录下的文件不在此范围内，需要单独检查。
    }

journal.window.home.originals.group.nothing.done = 没有删除任何内容，也没有从列表中移除任何内容。

journal.window.home.originals.group.one.by.one = 逐个查看

journal.window.home.originals.group.open = 只显示这些

journal.window.home.originals.group.progress.delete = { $quantity ->
   *[other] 正在删除：目前已完成 { $done_count }/{ $original_count } 个原始文件。
    }

journal.window.home.originals.group.progress.keep = { $quantity ->
   *[other] 正在保留：目前已完成 { $done_count }/{ $original_count } 个原始文件。
    }

journal.window.home.originals.group.show.all = 显示全部原始文件

journal.window.home.originals.group.show.more = 再显示 { $group_count } 组

journal.window.home.originals.group.stay.open = 完成前保持此页面在前台显示。如果离开此页面或切换到别处，操作会停止。

journal.window.home.originals.group.stop = 停止

journal.window.home.originals.group.stopped.changed = 操作已停止，因为其中有内容在你确认后发生了变化。

journal.window.home.originals.group.stopped.days = 操作已停止，因为原始文件在回收站中的保留天数在你确认后发生了变化。

journal.window.home.originals.group.stopped.hidden = 操作已停止，因为此页面已不在前台显示。

journal.window.home.originals.group.stopped.left = { $group_name }：离开此页面时操作已停止。它可能已经完成了当时正在处理的原始文件。下面列出的是剩下的部分。

journal.window.home.originals.group.stopped.look = 单独检查这一项：

journal.window.home.originals.group.stopped.notkept = 操作已停止，因为其中部分内容无法从列表中移除。

journal.window.home.originals.group.stopped.owner = 你停止了操作。

journal.window.home.originals.group.stopped.partial = 操作已停止，因为其中一项没有按预期完成。

journal.window.home.originals.group.stopped.refused = 无法开始处理下一批原始文件。可能有其他东西正在使用这些原始文件，例如备份，或你在另一个窗口中打开的 journal。

journal.window.home.originals.group.stopped.unknown = 操作已停止，因为无法确定最后一批内容的结果。

journal.window.home.originals.group.stopped.unread = 操作已停止，因为无法读取下一批内容。

journal.window.home.originals.group.stopping = 正在停止。正在等待当前这批处理完成。

journal.window.home.originals.group.unfinished = { $quantity ->
   *[other] 有 { $recording_count } 个录下的文件未删除完成。你可以从下方列表继续完成。
    }

journal.window.home.originals.group.unread = 无法读取这些原始文件。没有删除任何内容。

journal.window.home.originals.group.wait = 正在执行删除操作。完成后可以继续删除或保留其他内容。

journal.window.home.originals.receipt.placed.unknown = { $quantity ->
   *[other] { $original_count } 个原始文件已删除或移到回收站。无法读取回收站，因此不确定属于哪一种。
    }

journal.window.home.originals.row.says.described = 描述：{ $words }

journal.window.home.originals.row.says.heard = 听到：“{ $words }”

journal.window.home.originals.row.says.not.read = 尚未读取，因此没有可显示的文字。

journal.window.home.originals.row.says.nothing.heard = 未检测到语音。

journal.window.home.originals.row.says.nothing.shown = 屏幕上未发现文字。

journal.window.home.originals.row.says.private = 你选择排除了这项内容，因此没有可显示的文字。

journal.window.home.originals.row.says.shown = 屏幕上：“{ $words }”

journal.window.home.originals.row.says.unreadable = 文字无法读取。

journal.window.home.week.days.no.memory = 这一页没有{ $days }的记忆。

journal.window.home.week.days.nothing.shared = 你的 journal 里没有{ $days }的内容。

journal.window.items.filters.toggle = 过滤

journal.window.items.filters.toggle.on = 过滤：已开启

journal.window.items.reader.imported = 导入于{ $day }

journal.window.items.screenshot.untitled = 截图

journal.window.shared.list.next = { $items }、{ $next }

journal.window.shared.list.and = { $leading } 和 { $last }

journal.window.year.thread.group.came.up.once = 仅在某一天出现过

journal.window.year.thread.group.seen.once = 仅出现一次

journal.setup.restore.reason.configuration.unconfirmed = 你的 journal 已恢复，但无法确认备份设置。打开你的 journal，检查加密备份是否已开启。

journal.window.body.workout.trash.recovers.until.when = { $when ->
    [today] 除非你恢复，否则今天抹掉。
    [tomorrow] 除非你恢复，否则明天抹掉。
   *[date] 除非你恢复，否则将于 { $erase_day } 抹掉。
    }

journal.window.shared.day.grid.range.first = 范围自 { $start_day } 开始。选择最后一天。

journal.window.shared.day.grid.range.last = 结束自 { $start_day } 开始的范围

journal.window.shared.day.grid.range.shown = 显示 { $first_day } 至 { $last_day }

journal.window.shared.diagnostic.console.context = 上下文

journal.window.shared.diagnostic.console.reference = 参考码

journal.window.shared.diagnostic.console.time = 时间

journal.window.shared.gate.drawer.not.measured = 暂无

journal.window.shared.gate.drawer.seconds = { $seconds } 秒

journal.window.shared.gate.drawer.statements = 发言

journal.window.shared.status.pane.visible.text.update.status.unknown = 无法确认是否有更新

journal.window.shell.connection.details = 连接详细信息

journal.window.home.originals.copy.done.declined.gone = 你选择的那一项已不在列表上了。它可能已被删除或保留。

journal.window.home.originals.copy.done.declined.gone.some = 你选择的项中有一些已不在列表上了，因此没有做任何更改。从剩余内容中重新选择。

journal.window.search.response.segment.several.folders = 匹配 { $segment } 的段不止一个：{ $folders }。按 { $slot1 } 读取其中某个文件夹里的文件。

journal.window.search.response.segment.several.streams = 匹配 { $segment } 的段不止一个：{ $folders }。使用 { $slot1 }（{ $streams }）选择其中一个，或按 { $slot2 } 读取其中某个文件夹里的文件。

journal.window.search.response.stream.misplaced = { $slot1 } 需要配合 { $slot2 } 使用，且不能与 { $slot3 } 同时使用

journal.window.shared.app.window.explanation.your.journal.couldn.t.check.your.many = 你的 journal 刚才无法检查你的备份，所以这次让备份保持原样。要一并从备份中移除这些项，稍后再抹掉它们。

journal.window.view.activities.keywords = 活动, 天, 日历, 分面, 做过, 会议, 日程

journal.window.view.agents.keywords = 智能体, claude, chatgpt, mcp, 连接, solstone.me, ai, 助手, 访问, 权限, 隐私

journal.window.view.atmosphere.keywords = Atmosphere, Bluesky, PDS, AT Protocol, 用户名, handle, solstone.me, Spaces, 个人数据服务器

journal.window.view.backup.keywords = 备份, 恢复, 密钥, 加密, 副本, 恢复密钥, 云端

journal.window.view.body.keywords = 身体, 健康, 睡眠, 体能训练, 锻炼, strava, oura, apple, 心率, 步数, 体重, 健身

journal.window.view.curation.keywords = 建议, 整理, 检查, 重复, 重复项, 合并

journal.window.view.entities.keywords = 实体, 人, 人物, 名称, 名字, 公司, 项目, 工具, 联系人, 地点

journal.window.view.experiences.keywords = 经历, 故事, 精彩, 时刻, 天, 活动, 值得记下

journal.window.view.export.keywords = 导出, zip, 下载, 移动, 迁移, 可携带, 副本

journal.window.view.health.keywords = 运行状况, 状态, 健康, 错误, 处理, 运行, 问题, 故障, 慢, 更新, 版本

journal.window.view.home.keywords = 今天, 主页, 昨天, 简报, 晨间简报, 本周, 周

journal.window.view.import.keywords = 导入, 上传, chatgpt, claude, gemini, 日历, 笔记, strava, 文件, 添加

journal.window.view.items.keywords = 内容, 文档, 笔记, pdf, 照片, 截图, 转写, 文件夹, 导入, 文件, 图像, 图片

journal.window.view.map.keywords = 地图, 位置, 地点, 在哪, 哪里, gps, 旅行, 行程, 停留

journal.window.view.memories.date.holds = 有条目

journal.window.view.memories.keywords = 记忆, 转写, 天, 时间线, 照片, 对话, 地点, 音频, 屏幕, 录音, 说过, 听到, 听

journal.window.view.network.keywords = 网络, 设备, 配对, 手机, 电脑, 专用, 链接, 二维码, qr, 无线局域网, wifi, wi-fi, 互联网, 连接, 平板电脑

journal.window.view.notifications.keywords = 通知, 提醒, 警告, 历史

journal.window.view.search.keywords = 搜索, 查找, 找回, 找, 查看

journal.window.view.settings.keywords = 设置, 资料, 分面, 密钥, 存储, 保留, 转写, 密码, 登录, 语言, 时区, 隐私, 删除, 回收站, 日志

journal.window.view.sources.keywords = 来源, 设备, 音频, 屏幕, 已添加, 麦克风, 相机, 电子邮件, 邮箱, 浏览器, 手机, 隐私

journal.window.view.speakers.keywords = 说话人, 声音, 谁, 说过, 发言

journal.window.view.stats.keywords = 统计, 用量, 词元, tokens, 磁盘, 小时, 数字, 存储空间

journal.window.view.support.keywords = 支持, 帮助, 报告, 错误, bug, 问题, 联系, 提问

journal.window.view.thinking.keywords = 思考, 模型, ai, 处理, 本机, claude, gemini, gpt, 运行, chatgpt, api 密钥, 隐私

journal.window.view.year.keywords = 年, 全年, 日历, 地点, 人, 名称, 名字, 周

journal.window.shared.app.timeout.stalled = 响应已开始，但连续 { $seconds } 秒没有再收到更多内容。
journal.window.shared.app.timeout.waiting = { $seconds } 秒内没有收到响应。
journal.window.shared.app.window.explanation.checking.the.trash.for.originals = 正在检查回收站中是否有原始文件…
journal.window.shared.app.window.explanation.couldn.t.check.the.trash.for = 无法检查回收站中是否有原始文件，因此还不能抹掉这一项。
journal.window.shared.app.window.explanation.removal.from.your.backups.also.includes = 从备份中移除时，也会一并移除这些已损坏的原始文件在移入回收站之前的副本。这些副本中可能包含最后一份完好的副本。
journal.window.shared.app.window.explanation.the.damaged.originals.stay.in.the.trash = 这些已损坏的原始文件会留在回收站里，直到抹掉日期。一旦它们所属的段被抹掉，就无法恢复。

journal.window.home.today.nothing.written.yet = 今天还没有生成文稿。随着这一天推进，你的 journal 会陆续补充。

journal.window.home.today.summary.not.written.yet = 今天的摘要还没生成。

journal.window.items.reader.photo.text = 照片里的文字

journal.window.items.reader.small.copy = 小尺寸副本

journal.window.shared.date.format.source.agent = 你的智能体

journal.window.shared.date.format.source.computer = 你的电脑

journal.window.shared.date.format.source.device = 你的设备

journal.window.shared.date.format.source.ipad = 你的 ipad

journal.window.shared.date.format.source.iphone = 你的 iphone

journal.window.shared.date.format.source.mac = 你的 mac

journal.window.shared.date.format.source.named = { $source }（{ $name }）

journal.window.shared.date.format.source.obsidian.notes = Obsidian 笔记

journal.window.shared.date.format.source.tablet = 你的平板电脑

journal.window.shared.date.format.source.with.kind = { $source } · { $kind }

journal.window.activity.type.meeting = 会议

journal.window.activity.type.coding = 编程

journal.window.activity.type.browsing = 浏览

journal.window.activity.type.email = 邮件

journal.window.activity.type.messaging = 即时通讯

journal.window.activity.type.ai.conversation = AI 对话

journal.window.activity.type.writing = 写作

journal.window.activity.type.reading = 阅读

journal.window.activity.type.video = 视频

journal.window.activity.type.media = 媒体

journal.window.activity.type.gaming = 游戏

journal.window.activity.type.social = 社交

journal.window.activity.type.planning = 规划

journal.window.activity.type.productivity = 效率

journal.window.activity.type.terminal = 终端

journal.window.activity.type.design = 设计

journal.window.activity.type.music = 音乐

journal.window.activity.type.idle = 空闲

journal.window.activity.type.workout = 体能训练

journal.window.activity.type.sleep = 睡眠

journal.window.activity.type.mindfulness = 正念

journal.window.activity.type.nap = 小睡

journal.window.body.label.night = 夜间睡眠

journal.window.body.label.nap = 小睡

journal.window.body.label.session = 正念练习时段

journal.window.body.label.long.sleep = 长睡眠

journal.window.body.label.late.nap = 傍晚小睡

journal.window.body.label.workout = 体能训练

journal.window.body.stage.asleep.core = 核心睡眠

journal.window.body.stage.asleep.deep = 深度睡眠

journal.window.body.stage.asleep.light = 浅度睡眠

journal.window.body.stage.asleep.rem = 快速眼动睡眠

journal.window.body.stage.asleep.unspecified = 睡眠（阶段未注明）

journal.window.body.stage.asleep = 睡眠中

journal.window.body.stage.awake = 清醒

journal.window.body.stage.in.bed = 卧床

journal.window.body.metric.heart.rate = 心率

journal.window.body.metric.resting.heart.rate = 静息心率

journal.window.body.metric.walking.heart.rate.average = 步行平均心率

journal.window.body.metric.hrv.sdnn = 心率变异性 SDNN

journal.window.body.metric.hrv = 心率变异性

journal.window.body.metric.overnight.hrv = 夜间心率变异性

journal.window.body.metric.blood.glucose = 血糖

journal.window.body.metric.oxygen.saturation = 血氧饱和度

journal.window.body.metric.spo2 = 血氧 SpO2

journal.window.body.metric.daily.spo2 = 每日血氧 SpO2

journal.window.body.metric.respiratory.rate = 呼吸频率

journal.window.body.metric.blood.pressure.systolic = 收缩压

journal.window.body.metric.blood.pressure.diastolic = 舒张压

journal.window.body.metric.body.temperature = 体温

journal.window.body.metric.basal.body.temperature = 基础体温

journal.window.body.metric.body.mass = 体重

journal.window.body.metric.weight = 体重

journal.window.body.metric.body.fat.percentage = 体脂率

journal.window.body.metric.vo2.max = 最大摄氧量

journal.window.body.metric.step.count = 步数

journal.window.body.metric.distance.walking.running = 步行与跑步距离

journal.window.body.metric.distance.cycling = 骑行距离

journal.window.body.metric.distance.swimming = 游泳距离

journal.window.body.metric.flights.climbed = 已爬楼层

journal.window.body.metric.headache = 头痛

journal.window.body.metric.dietary.water = 饮水量

journal.window.body.metric.dietary.caffeine = 咖啡因摄入

journal.window.body.metric.dietary.energy.consumed = 膳食能量摄入

journal.window.body.metric.daily.readiness = 每日准备度

journal.window.body.metric.daily.sleep = 每日睡眠

journal.window.body.metric.daily.movement = 每日身体活动

journal.window.body.metric.daily.stress = 每日压力

journal.window.body.metric.daily.resilience = 每日恢复力

journal.window.body.metric.cardiovascular.age = 心血管年龄

journal.window.body.metric.daily.summary = 每日摘要

journal.window.body.metric.sleep.scores = 睡眠评分

journal.window.body.metric.hydration = 补水

journal.window.body.metric.fitness.age = 体能年龄

journal.window.body.metric.menstrual.cycle.summary = 月经周期摘要

journal.window.body.metric.menstrual.cycle.day = 月经周期单日记录

journal.window.body.metric.nutrition = 营养

journal.setup.welcome.speech.waits = 将{ $language }语音转成文字还没准备好，所以你所有的录音文件都会先留在那里。等这项功能在你的 journal 中就绪后，它们会自动转写。

journal.window.body.hide.copy.check = 检查

journal.window.body.hide.copy.no.answer.hide.day = { $day } 的身体数据可能已经隐藏。

journal.window.body.hide.copy.no.answer.unhide.day = { $day } 的身体数据可能已经取消隐藏。

journal.window.body.hide.data.not.hidden = { $day } 的身体数据未隐藏。

journal.window.health.speech.packs.explanation.not.offered.yet = 录音文件会保留并等待。等{ $language }转写在你的 journal 中就绪后，它们会自动转写。

journal.window.home.languages.waits.body = 我们很重视{ $language }，正在努力实现完整支持。这里的按钮和菜单不会随你的 journal 语言设置变化；从 journal 应用打开此视图，或在 linux 上运行 "solstone journal open" 时，它们会跟随你的电脑语言。将{ $language }语音转写成文字还没准备好，所以新的录音文件会留在你的 journal 里。等这项功能在你的 journal 中就绪后，它们会自动转写。

journal.window.home.originals.row.preview = 查看这一刻

journal.window.more.dock.pins = 底栏显示最先固定的两个视图。

journal.window.more.unfinished.heading = 从上次停下的地方继续

journal.window.more.unfinished.position = { $at }/{ $of }

journal.window.shared.change.page.over = 刚才的操作没有提交成功，此页面已无法保存。先复制你想保留的内容，再重新打开页面。

journal.window.shared.leave.action = 离开

journal.window.shared.leave.page.question = 打开此项会重新加载页面，未完成的内容将会丢失。仍要打开吗？

journal.window.shared.leave.question = 现在离开的话，未完成的内容将会丢失。仍要离开吗？

journal.window.shared.look.person.empty = 你的 journal 里没有关于 { $person_name } 的详细信息，或者该名称已被合并或删除。

journal.window.shared.return.label = 返回{ $view }

journal.window.shared.return.position = { $position }/{ $total }

journal.window.shared.typed.discard = 丢弃输入的内容

journal.window.shared.typed.unsaved = 你在这里输入了以下内容，但尚未保存：{ $text }

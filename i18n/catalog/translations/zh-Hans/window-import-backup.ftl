journal.window.backup.age.backup.failed.clock = 备份尝试失败 · { $recorded_at }

journal.window.backup.age.backup.failed.day = { $quantity ->
       *[other] 备份尝试在 { $count } 天前失败
    }

journal.window.backup.age.backup.failed.hour = { $quantity ->
       *[other] 备份尝试在 { $count } 小时前失败
    }

journal.window.backup.age.backup.failed.minute = { $quantity ->
       *[other] 备份尝试在 { $count } 分钟前失败
    }

journal.window.backup.age.backup.failed.month = { $quantity ->
       *[other] 备份尝试在 { $count } 个月前失败
    }

journal.window.backup.age.backup.failed.second = { $quantity ->
       *[other] 备份尝试在 { $count } 秒前失败
    }

journal.window.backup.age.backup.failed.week = { $quantity ->
       *[other] 备份尝试在 { $count } 周前失败
    }

journal.window.backup.age.elapsed.clock = { $recorded_at }

journal.window.backup.age.elapsed.day = { $quantity ->
       *[other] { $count } 天前
    }

journal.window.backup.age.elapsed.hour = { $quantity ->
       *[other] { $count } 小时前
    }

journal.window.backup.age.elapsed.minute = { $quantity ->
       *[other] { $count } 分钟前
    }

journal.window.backup.age.elapsed.month = { $quantity ->
       *[other] { $count } 个月前
    }

journal.window.backup.age.elapsed.second = { $quantity ->
       *[other] { $count } 秒前
    }

journal.window.backup.age.elapsed.week = { $quantity ->
       *[other] { $count } 周前
    }

journal.window.backup.capacity.gb = { $amount } { $unit }

journal.window.backup.capacity.gib = { $amount } { $unit }

journal.window.backup.capacity.mb = { $amount } { $unit }

journal.window.backup.capacity.mib = { $amount } { $unit }

journal.window.backup.consent.destination.backup.only.days = { $days_quantity ->
       *[other] 你的 journal 有 { $days } 天的内容（{ $backup_size }）只存在于那份备份中。
    }

journal.window.backup.consent.teardown.backup.only.days = { $days_quantity ->
       *[other] 你的备份保存着较早原始文件的唯一副本（{ $days } 天，{ $backup_size }），所以你的 journal 暂时不会删除这份备份。先恢复这些文件，再回来关闭并删除你的备份。
    }

journal.window.backup.consent.teardown.hosted.backup.only.days = { $days_quantity ->
       *[other] 你的备份保存着较早原始文件的唯一副本（{ $days } 天，{ $backup_size }），所以你的 journal 暂时不会删除这份备份。先恢复这些文件，再回来关闭并删除你的备份。在这里删除这份备份，不会改变服务门户里的任何内容。
    }

journal.window.backup.copy.action.labels.backup.now = 立即备份

journal.window.backup.copy.action.labels.cancel = 取消

journal.window.backup.copy.action.labels.change.destination = 更改目的地

journal.window.backup.copy.action.labels.check.cleanup = 再次检查

journal.window.backup.copy.action.labels.cleanup.blocked = 未能确认一项 journal 任务已经停止。这项任务必须停止，备份操作才能继续。

journal.window.backup.copy.action.labels.cleanup.checking = 正在检查备份是否可用

journal.window.backup.copy.action.labels.cleanup.contended = 过一会儿再次检查。

journal.window.backup.copy.action.labels.cleanup.waiting = 备份操作正在等待

journal.window.backup.copy.action.labels.confirm.rotated.key = 确认新密钥

journal.window.backup.copy.action.labels.enable = 打开备份

journal.window.backup.copy.action.labels.finish.cleanup = 完成备份停止操作

journal.window.backup.copy.action.labels.finish.task = 完成任务停止操作

journal.window.backup.copy.action.labels.finishing.cleanup = 正在停止备份…

journal.window.backup.copy.action.labels.finishing.task = 正在停止任务…

journal.window.backup.copy.action.labels.pause = 暂停备份

journal.window.backup.copy.action.labels.resume = 继续备份

journal.window.backup.copy.action.labels.rotate.key = 替换恢复密钥

journal.window.backup.copy.action.labels.save.destination = 保存目的地

journal.window.backup.copy.action.labels.save.retention = 保存这些数量

journal.window.backup.copy.action.labels.start = 开始使用

journal.window.backup.copy.action.labels.teardown = 关闭并删除备份

journal.window.backup.copy.action.labels.try.again = 重试

journal.window.backup.copy.action.labels.understand = 我理解

journal.window.backup.copy.action.labels.view.key = 查看恢复密钥

journal.window.backup.copy.brand.lock = 你的 journal 始终是私密的，而且只属于你。

journal.window.backup.copy.confirm.escape = 再次查看密钥

journal.window.backup.copy.confirm.prompt = 输入你刚刚记下的恢复密钥。

journal.window.backup.copy.destination.edit.checking = 正在检查目的地…

journal.window.backup.copy.destination.edit.confirm.action = 使用新目的地

journal.window.backup.copy.destination.edit.confirm.days.unavailable = 现在无法查看有多少天的 journal 内容只存在于那份备份中。

journal.window.backup.copy.destination.edit.confirm.lead = 你现有的备份会留在原处，不会被改动。一旦切换，你的 journal 就不会再备份到那里，也不会从那里恢复。

journal.window.backup.copy.destination.edit.confirm.title = 备份到新的地方？

journal.window.backup.copy.destination.edit.keep.hint = 两项都留空，以保留你现在使用的凭据。

journal.window.backup.copy.destination.edit.lead = 更改备份库、凭据，或两者都改。你的恢复密钥保持不变。

journal.window.backup.copy.destination.edit.no.change = 那已经是你的目的地。

journal.window.backup.copy.destination.edit.partial.credentials = 两项都填写，或两项都留空以保留你现在使用的凭据。

journal.window.backup.copy.destination.edit.refusals.auth.failed = 目的地拒绝了凭据，所以没有保存任何内容。检查凭据并重试。

journal.window.backup.copy.destination.edit.refusals.bucket.not.found = 这些凭据无法按这个名称打开存储桶，所以没有保存任何内容。检查备份库里的存储桶名称。

journal.window.backup.copy.destination.edit.refusals.destination.unchanged = 那已经是你的目的地。

journal.window.backup.copy.destination.edit.refusals.locked = 那里的备份正忙，所以没有保存任何内容。稍后重试。

journal.window.backup.copy.destination.edit.refusals.repository.key.refused = 那里已经有一份你的恢复密钥无法打开的备份，所以没有保存任何内容。另选一个目的地。

journal.window.backup.copy.destination.edit.refusals.timeout = 目的地没有及时响应，所以没有保存任何内容。检查备份库和凭据，然后重试。

journal.window.backup.copy.destination.edit.refusals.unreachable = 未能打开目的地，所以没有保存任何内容。检查备份库和凭据，然后重试。

journal.window.backup.copy.destination.edit.saved.credentials = 已保存。新的凭据可以打开你的备份。

journal.window.backup.copy.destination.edit.saved.existing = 已保存。你的 journal 能打开那里已有的备份存储，因此会使用它。保存时不会检查其中是否有完整副本，所以请保留你拥有的其他副本。

journal.window.backup.copy.destination.edit.saved.new = 已保存。那里还没有备份，所以你的 journal 设置了一份新的。

journal.window.backup.copy.destination.field.labels.access.key.id = 访问密钥 ID

journal.window.backup.copy.destination.field.labels.b2.application.key = 应用密钥

journal.window.backup.copy.destination.field.labels.b2.key.id = 密钥 ID

journal.window.backup.copy.destination.field.labels.backend = 存储类型

journal.window.backup.copy.destination.field.labels.repository = 备份库

journal.window.backup.copy.destination.field.labels.secret.access.key = 秘密访问密钥

journal.window.backup.copy.destination.modes.byo.desc = 你的存储桶，你的凭据。默认。

journal.window.backup.copy.destination.modes.byo.note = 备份始终不经过 { $slot1 }。

journal.window.backup.copy.destination.modes.byo.title = 你自己的

journal.window.backup.copy.destination.modes.hosted.cta = 设置备份 →

journal.window.backup.copy.destination.modes.hosted.desc = { $slot1 } 为你运营备份在设备之外的部分。

journal.window.backup.copy.destination.modes.hosted.note = { $slot1 } 只会留存加密副本。副本会先在你的设备上加密，再发出去。

journal.window.backup.copy.destination.modes.hosted.title = 由 { $slot1 } 运营

journal.window.backup.copy.destination.object.lock.summary = 存储桶设置说明

journal.window.backup.copy.destination.object.lock.warning = 不要在存储桶上启用 Compliance 模式的 Object Lock。它与备份清理和锁清理冲突。如果需要不可变，使用 Governance 模式。

journal.window.backup.copy.destination.reason.labels.auth.failed = 目的地拒绝了密钥或凭据。检查目的地详细信息，然后重试。

journal.window.backup.copy.destination.reason.labels.bucket.not.found = 这些凭据无法按这个名称打开存储桶。检查备份库用的是存储桶名称，而不是存储密钥的名称。如果存储桶还不存在，先到你的存储提供商那里创建。

journal.window.backup.copy.destination.reason.labels.locked = 目的地正忙。稍后重试。

journal.window.backup.copy.destination.reason.labels.repo.exists = 目的地能连上，而且已经设置好。

journal.window.backup.copy.destination.reason.labels.repo.missing = 目的地能连上，但还需要设置。

journal.window.backup.copy.destination.reason.labels.timeout = 目的地响应时间过长。稍后重试。

journal.window.backup.copy.destination.reason.labels.unreachable = 连不上目的地。检查备份位置，然后重试。

journal.window.backup.copy.destination.repository.hint = 你的存储桶所用的 restic 备份库，例如 { $slot1 }

journal.window.backup.copy.educate.stakes = 恢复需要两样东西：你的恢复密钥，以及你的存储详细信息或登录服务门户。如果丢失恢复密钥，没有人能恢复你的备份。就连 { $slot1 } 也不能。

journal.window.backup.copy.error.intro = 未能完成此操作。重试；如果再次发生，获取帮助。

journal.window.backup.copy.hosted.location.detail.summary = 确切的存储位置

journal.window.backup.copy.hosted.location.label = { $slot1 } 运营的存储空间

journal.window.backup.copy.hosted.manage.label = 在服务门户里管理你的备份 →

journal.window.backup.copy.hosted.open.portal = 打开服务门户

journal.window.backup.copy.hosted.setup.hint = 这会设置由 { $slot1 } 运营的加密备份。在打开的服务门户里完成开启，然后回到这里。你的 journal 留在你的设备上；只有加密副本会送到 { $slot2 } 运营的存储空间，而且 { $slot3 } 永远不能读取它。

journal.window.backup.copy.intro.bullets.item1 = 在离开你的设备之前，已在设备上加密

journal.window.backup.copy.intro.bullets.item2 = 始终可选

journal.window.backup.copy.intro.bullets.item3 = 随时删除

journal.window.backup.copy.intro.optional = 你的 journal 在你的设备上；备份是可选的。

journal.window.backup.copy.intro.steps = 你将保存恢复密钥，然后选择加密备份存放的位置。恢复需要这把密钥，再加一样：你的存储详细信息，或在 { $slot1 } 运营你的存储时登录服务门户。

journal.window.backup.copy.intro.subtitle = 在安全的地方为你的 journal 制作一份加密副本。只有你能读取它。

journal.window.backup.copy.intro.title = 加密备份

journal.window.backup.copy.key.clipboard.caveat = 复制会把恢复密钥放到剪贴板。保存之后清除剪贴板。

journal.window.backup.copy.key.continue = 继续

journal.window.backup.copy.key.copy.failed = 未能复制恢复密钥。继续之前，把它保存到文件，或写下来。

journal.window.backup.copy.key.copy.label = 复制

journal.window.backup.copy.key.pm.caution = 只把恢复密钥存放在你信任的密码管理器里。{ $slot1 } 不推荐具体哪一个。

journal.window.backup.copy.key.save.failed = 未能保存恢复密钥。继续之前，复制它或写下来。

journal.window.backup.copy.key.save.key = 保存恢复密钥

journal.window.backup.copy.key.theft.honesty = 任何持有你的恢复密钥的人都能读取备份里的全部内容。像主密码一样保管它。

journal.window.backup.copy.management.destructive.action = 关闭并删除备份

journal.window.backup.copy.management.destructive.caption = 这会删除你的加密备份，并停止新的备份。你的 journal 保持原样。

journal.window.backup.copy.management.pause.caption = 这会停止备份、抽查、清理和媒体移出本机，直到你继续。你的备份、密钥和历史保持原样。

journal.window.backup.copy.management.pause.title = 暂停备份

journal.window.backup.copy.management.paused.body = 在你继续之前不会进行备份。你的备份保持原样。

journal.window.backup.copy.management.paused.hosted.note = 暂停不会关闭服务门户里的加密备份。

journal.window.backup.copy.management.paused.title = 备份已暂停

journal.window.backup.copy.management.retention.hint = 你的 journal 会保留每小时、每天、每周和每月最新的一份副本，上限为这些数量。清理可以移除其余副本。

journal.window.backup.copy.management.retention.labels.daily = 每天

journal.window.backup.copy.management.retention.labels.hourly = 每小时

journal.window.backup.copy.management.retention.labels.monthly = 每月

journal.window.backup.copy.management.retention.labels.weekly = 每周

journal.window.backup.copy.management.rotate.confirm.action = 替换密钥

journal.window.backup.copy.management.rotate.confirm.body = 离开之前，在下一个屏幕上保存并确认新密钥。替换旧密钥后，在下一次备份完成之前，新旧密钥都无法在新电脑上恢复你的 journal。如果备份已暂停，继续备份即可生成一次备份。

journal.window.backup.copy.management.rotate.confirm.cancel = 保留当前密钥

journal.window.backup.copy.management.rotate.confirm.title = 替换你的恢复密钥？

journal.window.backup.copy.management.rotate.key.caption = 替换密钥后，旧密钥将无法用于恢复你的备份；在这里创建新密钥不需要旧密钥。现有备份保持完好，下一次备份只会添加新增内容。如果先前的存储位置留有备份，保留当时使用的密钥。

journal.window.backup.copy.management.rotate.key.summary = 替换你的恢复密钥

journal.window.backup.copy.management.status.labels.backup.attempt.unknown = 最近一次备份尝试未知。

journal.window.backup.copy.management.status.labels.backup.history.note = 这是过去的结果。它不能确认当前备份目的地里存了什么，也不能确认是否已经验证过。

journal.window.backup.copy.management.status.labels.backup.history.unknown = 上次成功的备份未知。

journal.window.backup.copy.management.status.labels.destination = 你的备份存放的位置

journal.window.backup.copy.management.status.labels.disabled = 关

journal.window.backup.copy.management.status.labels.enabled = 开

journal.window.backup.copy.management.status.labels.last.backup = 最近一次备份尝试

journal.window.backup.copy.management.status.labels.last.prune = 上次清理

journal.window.backup.copy.management.status.labels.last.successful.backup = 上次成功的备份

journal.window.backup.copy.management.status.labels.last.verification = 上次抽查

journal.window.backup.copy.management.status.labels.not.available = 还不可用

journal.window.backup.copy.management.status.labels.not.yet = 还没有

journal.window.backup.copy.management.status.labels.retention = 保留多少份副本

journal.window.backup.copy.management.status.labels.setup = 设置你的恢复密钥

journal.window.backup.copy.management.teardown.cancel.action = 保留备份

journal.window.backup.copy.management.teardown.confirm.action = 删除备份

journal.window.backup.copy.management.teardown.confirm.prompt = 输入 delete 以确认

journal.window.backup.copy.management.teardown.gate.hosted.unavailable.lead = 你的 journal 未能检查是否有较早的原始文件只存在于这份备份里。删除任何内容前，它会再次检查；如果发现可能只存在于这份备份里的原始文件，或者仍然无法检查，它就会停止。否则，这会永久删除你的加密备份，并停止新的备份。你的 journal 保持原样。在这里删除这份备份，不会改变服务门户里的任何内容。

journal.window.backup.copy.management.teardown.gate.hosted.zero.lead = 这会永久删除你的加密备份，并停止新的备份。你的 journal 保持原样。在这里删除这份备份，不会改变服务门户里的任何内容。

journal.window.backup.copy.management.teardown.gate.unavailable.lead = 你的 journal 未能检查是否有较早的原始文件只存在于这份备份里。删除任何内容前，它会再次检查；如果发现可能只存在于这份备份里的原始文件，或者仍然无法检查，它就会停止。否则，这会删除你的加密备份，并停止新的备份，不过旧版本或锁定的副本可能会留在你的存储提供商那里，直到你在那里清除它们。你的 journal 保持原样。

journal.window.backup.copy.management.teardown.gate.zero.lead = 这会删除你的加密备份，并停止新的备份，但较早的版本或已锁定的副本可能会留在你的存储提供商那里，直到你在那里清除它们。你的 journal 保持原样。

journal.window.backup.copy.management.teardown.hosted.done = 备份已关闭并已删除。在服务门户里管理加密备份。

journal.window.backup.copy.management.teardown.restore.first.action = 先恢复较早的原始文件

journal.window.backup.copy.offload.action.error = 媒体移出本机未能完成此操作。重试；如果再次发生，获取帮助。

journal.window.backup.copy.offload.actions.check.preparation = 检查准备情况

journal.window.backup.copy.offload.actions.disable = 关闭媒体移出本机

journal.window.backup.copy.offload.actions.enable = 打开媒体移出本机

journal.window.backup.copy.offload.actions.prepare = 准备副本

journal.window.backup.copy.offload.actions.restore.day = 恢复这一天

journal.window.backup.copy.offload.actions.review.originals = 检查原始文件

journal.window.backup.copy.offload.actions.save = 保存上限

journal.window.backup.copy.offload.backup.only.label = 只保存在备份里

journal.window.backup.copy.offload.disable.note = 停止列出可供移除的较早原始文件。已经在备份里的较早原始文件会留在原处。

journal.window.backup.copy.offload.enable.hint = 选择在备份抽查通过后，允许有多少较早的媒体移出你的 journal 所在电脑。

journal.window.backup.copy.offload.help.budget.gb = 在较早的已备份原始文件列入待移除列表前，你的 journal 所在电脑上用于原始媒体（音频、视频和屏幕帧）的最大空间。

journal.window.backup.copy.offload.help.floor.gb = 你的 journal 所在磁盘上要保留的最小可用空间。

journal.window.backup.copy.offload.invalid.limits = 为每个上限输入一个正数，然后再次保存。

journal.window.backup.copy.offload.labels.budget.gb = 原始媒体上限

journal.window.backup.copy.offload.labels.budget.short = 上限

journal.window.backup.copy.offload.labels.days = 已移出本机的天数

journal.window.backup.copy.offload.labels.device.free = 可用空间

journal.window.backup.copy.offload.labels.device.total = 总空间

journal.window.backup.copy.offload.labels.floor.gb = 可用空间下限

journal.window.backup.copy.offload.labels.floor.short = 下限

journal.window.backup.copy.offload.labels.known = 目前已计数

journal.window.backup.copy.offload.labels.last.completed = 上次完成

journal.window.backup.copy.offload.labels.last.offload = 上次移出本机

journal.window.backup.copy.offload.labels.last.restore = 上次恢复

journal.window.backup.copy.offload.labels.last.verify = 上次抽查

journal.window.backup.copy.offload.labels.raw.media = 你的 journal 所在电脑上的原始媒体

journal.window.backup.copy.offload.labels.under.one.mb = 不到 1 { $slot1 }

journal.window.backup.copy.offload.labels.under.one.mib = 不到 1 { $slot1 }

journal.window.backup.copy.offload.messages.degraded = 备份内容的记录有一部分未能读取。这些天留着的内容可能比显示的更多。

journal.window.backup.copy.offload.messages.empty.days = 还没有移出本机的媒体。

journal.window.backup.copy.offload.messages.incomplete = 部分媒体合计不可用。

journal.window.backup.copy.offload.messages.saved = 已保存

journal.window.backup.copy.offload.not.ready = 使用媒体移出本机之前，先打开加密备份并确认你的恢复密钥。

journal.window.backup.copy.offload.paused.enable.note = 继续备份才能打开媒体移出本机。

journal.window.backup.copy.offload.paused.note = 媒体移出本机已随备份一起暂停。在你继续之前，不会有媒体离开你的 journal 所在电脑。

journal.window.backup.copy.offload.preparation.checking = 正在检查准备情况…

journal.window.backup.copy.offload.preparation.failed = 准备需要处理。查看最近一次移出本机的结果。

journal.window.backup.copy.offload.preparation.finished = 查看最近一次移出本机的结果，以及建议移除的原始文件。

journal.window.backup.copy.offload.preparation.pending = 最终结果还不可用。再次检查。

journal.window.backup.copy.offload.preparation.unavailable = 现在未能确认准备情况。开始下一次之前，再次检查。

journal.window.backup.copy.offload.prepare.hint = 准备加密副本以供检查。在原始文件视图中选择要移除哪些原始文件。

journal.window.backup.copy.offload.reason.unavailable = 原因在这里不可用。

journal.window.backup.copy.offload.restore.reason.labels.archive.unbound = 你的 journal 无法确认有些文件在哪个备份中，因此没有恢复这些文件。

journal.window.backup.copy.offload.restore.reason.labels.auth.failed = 你的 journal 使用的密钥无法打开你的备份。

journal.window.backup.copy.offload.restore.reason.labels.backup.not.ready = 你的备份尚未设置，因此无法从中恢复任何内容。

journal.window.backup.copy.offload.restore.reason.labels.failed = 媒体恢复在完成前停止了。

journal.window.backup.copy.offload.restore.reason.labels.insufficient.free.space = 你的 journal 所在电脑在恢复媒体之前需要更多可用空间。

journal.window.backup.copy.offload.restore.reason.labels.ledger.degraded = 备份内容的记录有一部分无法读取，因此你的 journal 无法判断要恢复什么。

journal.window.backup.copy.offload.restore.reason.labels.legacy.read.failed = 你的 journal 较早版本所移出本机的媒体，其备份副本未能读取，因此没有恢复。

journal.window.backup.copy.offload.restore.reason.labels.legacy.review.held = 你的 journal 较早版本所移出本机的媒体未能对照你的备份检查，因此没有恢复。

journal.window.backup.copy.offload.restore.reason.labels.legacy.verification.failed = 你的 journal 较早版本所移出本机的媒体，其备份副本与记录不符，因此没有恢复。

journal.window.backup.copy.offload.restore.reason.labels.locked = 你的 journal 或备份正忙，因此媒体恢复已停止。过几分钟重试；如果再次发生，获取帮助。

journal.window.backup.copy.offload.restore.reason.labels.missing.file.after.restore = 媒体恢复已完成，但仍然缺少一个文件。

journal.window.backup.copy.offload.restore.reason.labels.nothing.to.restore = 这一天没有可恢复的内容。

journal.window.backup.copy.offload.restore.reason.labels.repo.missing = 你的 journal 在目的地找不到你的备份。

journal.window.backup.copy.offload.restore.reason.labels.restore.conflict = 有些媒体本该在的位置上已经有了另一个文件，因此保留了已在那里的文件，没有恢复备份副本。

journal.window.backup.copy.offload.restore.reason.labels.restore.held = 你的 journal 无法继续进行媒体恢复。

journal.window.backup.copy.offload.restore.reason.labels.restore.not.published = 这次有些媒体未能放回你的 journal，其位置上也没有放入任何内容，稍后重试。

journal.window.backup.copy.offload.restore.reason.labels.segment.missing = 有些文件所属的录制文件已不在你的 journal 中，因此没有恢复这些文件。

journal.window.backup.copy.offload.restore.reason.labels.timeout = 你的备份响应时间过长，因此媒体恢复已停止。

journal.window.backup.copy.offload.restore.reason.labels.verification.failed = 恢复的媒体校验和与备份中的校验和不一致。

journal.window.backup.copy.offload.restore.report.dispositions.already.present = 已在你的 journal 中

journal.window.backup.copy.offload.restore.report.dispositions.conflict = 已保留现有文件

journal.window.backup.copy.offload.restore.report.dispositions.published = 已恢复

journal.window.backup.copy.offload.restore.report.dispositions.unattempted = 未尝试

journal.window.backup.copy.offload.restore.report.dispositions.unverified = 结果未确认

journal.window.backup.copy.offload.restore.report.files = 文件结果

journal.window.backup.copy.offload.restore.report.held = 仍需要处理

journal.window.backup.copy.offload.result.labels.error = 失败

journal.window.backup.copy.offload.result.labels.ok = 已完成

journal.window.backup.copy.offload.result.labels.partial = 部分完成

journal.window.backup.copy.offload.result.labels.skipped = 未运行

journal.window.backup.copy.offload.result.labels.stalled = 未能完成

journal.window.backup.copy.offload.result.labels.unknown = 结果不可用

journal.window.backup.copy.offload.stakes = 在此之后，你的备份留着较早那些天的唯一副本。如果丢失恢复密钥，没有人能恢复它们。就连 { $slot1 } 也不能。

journal.window.backup.copy.offload.stakes.v2 = 媒体移出本机会在原始文件视图中列出较早的原始文件。在你在那里批准前，不会从你的 journal 所在电脑移除任何内容。在那之后，你的加密备份留着唯一的副本，而且只有你的恢复密钥能打开它。

journal.window.backup.copy.offload.stall.reason.labels.archive.failed = 媒体移出本机无法将较早的原始文件添加到你的备份。

journal.window.backup.copy.offload.stall.reason.labels.backup.failing = 加密备份需要有一份最近成功的副本，媒体移出本机才能运行。

journal.window.backup.copy.offload.stall.reason.labels.backup.not.ready = 加密备份需要先完成设置，媒体移出本机才能运行。

journal.window.backup.copy.offload.stall.reason.labels.confirm.failed = 媒体移出本机无法确认备份中的内容。

journal.window.backup.copy.offload.stall.reason.labels.confirm.tool.failed = 媒体移出本机无法读取你的备份。

journal.window.backup.copy.offload.stall.reason.labels.locked = 媒体移出本机正在等待备份维护完成。

journal.window.backup.copy.offload.stall.reason.labels.unexpected.error = 发生意外情况，媒体移出本机已停止。

journal.window.backup.copy.offload.stall.reason.labels.verification.failed = 上次备份抽查失败。媒体移出本机会等待一次通过的抽查。

journal.window.backup.copy.offload.stall.reason.labels.verification.missing = 备份抽查需要先通过，媒体移出本机才能开始。

journal.window.backup.copy.offload.stall.reason.labels.verification.overdue = 备份抽查已逾期。媒体移出本机会等待一次新的抽查。

journal.window.backup.copy.offload.stalled.lead = 移出本机未能完成。

journal.window.backup.copy.offload.title = 媒体移出本机

journal.window.backup.copy.offload.unavailable.lead = 现在无法读取移出本机的状态。

journal.window.backup.copy.offload.unsupported = 此 journal 无法使用媒体移出本机。

journal.window.backup.copy.offload.verification.integrity.failed = 这份备份副本未通过完整性检查，可能已损坏。

journal.window.backup.copy.operation.reason.labels.auth.failed = 这把恢复密钥没能解开备份。先检查密钥，再检查目的地详细信息。

journal.window.backup.copy.operation.reason.labels.backup.busy = 另一个备份任务正在运行。过一会儿重试。

journal.window.backup.copy.operation.reason.labels.backup.not.confirmed = 打开备份之前，先确认你的恢复密钥。

journal.window.backup.copy.operation.reason.labels.backup.only.held = 你的备份留着你的一部分媒体的唯一副本，所以没有做任何备份更改。先恢复全部内容，然后重试。

journal.window.backup.copy.operation.reason.labels.backup.only.unplaced = 你的备份留着一些较早媒体的唯一副本，这些媒体无法与你的 journal 中的录制文件匹配，因此无法恢复，也没有对备份做任何更改。如果你的 journal 被移动或复制过，把缺失的那些天放回去，然后重试。

journal.window.backup.copy.operation.reason.labels.backup.operation.failed = 未能完成此操作。重试；如果再次发生，获取帮助。

journal.window.backup.copy.operation.reason.labels.backup.paused = 备份已暂停。先继续，然后重试。

journal.window.backup.copy.operation.reason.labels.backup.unavailable = 连不上备份服务。先启动它，然后重试。

journal.window.backup.copy.operation.reason.labels.body.rebuild.failed = 你的 journal 已恢复，但未能从中重建你的身体数据历史。这次恢复没有完成收尾。

journal.window.backup.copy.operation.reason.labels.broker.error = 加密备份没有返回可用的设置。稍后重试。

journal.window.backup.copy.operation.reason.labels.broker.unreachable = 连不上加密备份。先检查你的连接，然后重试。

journal.window.backup.copy.operation.reason.labels.cleanup.pending = 未能确认备份任务已经停止。其他备份操作正在等待。

journal.window.backup.copy.operation.reason.labels.destination.unsupported = 你的备份设置不完整，因此你的 journal 连不上它，也没有对备份做任何更改。针对此问题获取帮助。

journal.window.backup.copy.operation.reason.labels.expired = 批准耗时过长。重试。

journal.window.backup.copy.operation.reason.labels.failed = 未能完成此操作。重试；如果再次发生，获取帮助。

journal.window.backup.copy.operation.reason.labels.hosted.entitlement.inactive = 先在服务门户里打开加密备份，然后重试。

journal.window.backup.copy.operation.reason.labels.incomplete = 这次备份操作没有完成。你可以重试。

journal.window.backup.copy.operation.reason.labels.integrity.failed = 你的 journal 已恢复，但这份备份副本未通过完整性检查，可能已损坏。

journal.window.backup.copy.operation.reason.labels.integrity.unverified = 你的 journal 已恢复，但随后的检查无法确认备份是否完好。

journal.window.backup.copy.operation.reason.labels.invalid.config.value = 使用非负整数，然后再次保存。

journal.window.backup.copy.operation.reason.labels.invalid.key = 这把恢复密钥没能解开备份。从你保存的副本重新输入密钥。

journal.window.backup.copy.operation.reason.labels.invalid.operation.for.state = 先完成当前的备份设置步骤，然后重试。

journal.window.backup.copy.operation.reason.labels.invalid.request.value = 检查目的地详细信息，然后重试。

journal.window.backup.copy.operation.reason.labels.locked = 目的地正忙。稍后重试。

journal.window.backup.copy.operation.reason.labels.malformed = 未能读取响应。先更新你的 journal，然后重试。

journal.window.backup.copy.operation.reason.labels.missing.required.field = 先填写必填字段，然后重试。

journal.window.backup.copy.operation.reason.labels.network.error = 连不上服务门户。先检查你的连接，然后重试。

journal.window.backup.copy.operation.reason.labels.offload.record.unavailable = 关于哪些媒体已移出本机并存入备份的记录缺失或无法读取，所以没有做任何备份更改。如果你的 journal 被移动或复制过，把 health 文件夹放回去，然后重试。

journal.window.backup.copy.operation.reason.labels.recovery.key.mismatch = 这和你的恢复密钥不一致。从你保存的副本重新输入密钥。

journal.window.backup.copy.operation.reason.labels.repo.missing = 在该目的地没有找到备份库。

journal.window.backup.copy.operation.reason.labels.repository.unsupported = 备份库必须以 { $slot1 } 或 { $slot2 } 开头，与你选择的存储类型一致（例如 { $slot3 } 或 { $slot4 }）。

journal.window.backup.copy.operation.reason.labels.restore.prepare.expired = 批准耗时过长。重试。

journal.window.backup.copy.operation.reason.labels.snapshot.catalog.invalid = 无法读取备份列表，或该备份已不在列表中。再试一次。

journal.window.backup.copy.operation.reason.labels.snapshot.selection.ambiguous = 匹配到不止一个备份，因此没有恢复。再试一次。

journal.window.backup.copy.operation.reason.labels.storage.unreached = 关闭并删除你的备份已停止，这次尝试没有删除任何内容。重试；如果仍然停止，检查你的网络连接和备份存储空间。

journal.window.backup.copy.operation.reason.labels.teardown.tool.unavailable = 你的 journal 自带的备份程序无法使用，因此没有对备份做任何更改。重启你的 journal 所在电脑，然后重试。如果仍不行，重新安装你的 journal。

journal.window.backup.copy.operation.reason.labels.timeout = 目的地响应时间过长。稍后重试。

journal.window.backup.copy.phase.labels.cleanup.pending = 备份需要处理

journal.window.backup.copy.phase.labels.degraded = 已恢复，但未验证

journal.window.backup.copy.phase.labels.done = 完成

journal.window.backup.copy.phase.labels.empty = 还没有设置

journal.window.backup.copy.phase.labels.error = 未能完成

journal.window.backup.copy.phase.labels.loading = 正在加载…

journal.window.backup.copy.phase.labels.refused = 恢复不可用

journal.window.backup.copy.phase.labels.restoring = 正在恢复你的 journal…

journal.window.backup.copy.phase.labels.rotating = 正在生成新的恢复密钥…

journal.window.backup.copy.phase.labels.setting.up = 正在设置你的备份…

journal.window.backup.copy.phase.labels.tearing.down = 正在先检查，然后关闭…

journal.window.backup.copy.restore.expectation = 大规模恢复可能需要一段时间。恢复进行时，你可以让这个页面保持打开。

journal.window.backup.copy.restore.hosted.byo.desc = 你自己带来的存储空间，用你提供的凭据访问。

journal.window.backup.copy.restore.hosted.choose.lane = 你要恢复的加密副本在哪里？

journal.window.backup.copy.restore.hosted.errors.auth.failed = 这把恢复密钥没能解开备份。先检查密钥，然后重新登录。

journal.window.backup.copy.restore.hosted.errors.cancelled = 恢复已取消。你可以重试。

journal.window.backup.copy.restore.hosted.key.label = 你的恢复密钥

journal.window.backup.copy.restore.hosted.key.reassurance = 这个 journal 使用你的密钥，并且从不把它发送给 { $slot1 }。

journal.window.backup.copy.restore.hosted.operated.desc = 由 { $slot1 } 运营的存储空间，通过服务门户访问。

journal.window.backup.copy.restore.hosted.popup.preflight.failed = 登录窗口没有打开。重试，并检查浏览器是否拦截了它。

journal.window.backup.copy.restore.hosted.primary = 登录以恢复 →

journal.window.backup.copy.restore.hosted.state.b = 正在等待你在服务门户里批准恢复…

journal.window.backup.copy.restore.hosted.state.b.refused.hosted.backup.expired = 加密备份停止满 30 天后，{ $slot1 } 删除了那份副本。

journal.window.backup.copy.restore.hosted.state.b.refused.no.hosted.backup = { $slot1 } 没有为你使用的这项登录留着加密副本。

journal.window.backup.copy.restore.hosted.status.retryable = 出了点问题。你可以重试。

journal.window.backup.copy.service.name = 加密备份

journal.window.backup.copy.status.last.backup.never.run = 你的 journal 所在电脑上没有已完成的备份记录

journal.window.backup.detail.bin.directory = 当前可执行文件不在 { $bin_directory } 目录中

journal.window.backup.detail.bin.parent = 当前可执行文件没有父目录

journal.window.backup.detail.package.root = 未找到安装包的根目录

journal.window.backup.detail.path.line.break = journal 路径含有换行

journal.window.backup.erasure.paused.count = { $things_quantity ->
       *[other] { $things } 项已抹掉的内容会等待从你的备份中移除，直到你继续。
    }

journal.window.backup.erasure.running.count = { $things_quantity ->
       *[other] 正在从你的备份中移除 { $things } 项已抹掉的内容…
    }

journal.window.backup.link.label.backup.details.in.health = 运行状况中的备份详细信息 →

journal.window.backup.link.label.backup.details.in.status = 状态中的备份详细信息 →

journal.window.backup.link.label.open.export = 打开导出

journal.window.backup.notice.failure.auth.failed = 你的 journal 的密钥无法解开备份目的地里的备份。打开备份进行检查。

journal.window.backup.notice.failure.binding.invalid = 你的 journal 与加密备份的关联被拒绝。打开备份查看详细信息。

journal.window.backup.notice.failure.broker.unreachable = 连不上加密备份。打开备份查看详细信息。

journal.window.backup.notice.failure.hosted.entitlement.inactive = 加密备份未在服务门户中打开。打开备份查看详细信息。

journal.window.backup.notice.failure.locked = 你的备份目的地正忙于备份维护。打开备份查看详细信息。

journal.window.backup.notice.failure.rclone.unavailable = 加密备份在你的 journal 运行的地方缺少它需要的一部分。打开备份查看详细信息。

journal.window.backup.notice.failure.repo.missing = 在你的备份目的地没有找到备份。打开备份进行检查。

journal.window.backup.notice.failure.repository.unsupported = 你的备份设置中的备份库与它的存储空间不一致。打开备份进行更改。

journal.window.backup.notice.failure.restic.unavailable = 在你的 journal 运行的地方，加密备份无法运行。打开备份查看详细信息。

journal.window.backup.notice.failure.timeout = 最近一次尝试超时了。打开备份查看详细信息。

journal.window.backup.notice.failure.unknown = 最近一次尝试因错误停止。打开备份查看详细信息。

journal.window.backup.notice.recovery.complete = 最近一次备份尝试已完成。打开备份查看详细信息。

journal.window.backup.notice.recovery.incomplete = 最近一次备份尝试已完成，但你的 journal 有一部分无法读取。打开备份查看详细信息。

journal.window.backup.notice.title.cleared = 备份已恢复正常

journal.window.backup.notice.title.raised = 备份一直失败

journal.window.backup.offload.capacity.suggested = 建议：{ $suggested_size }

journal.window.backup.offload.days.show.all = { $days_quantity ->
       *[other] 显示全部 { $days } 天
    }

journal.window.backup.offload.restore.capacity.expectation = 正在从你的备份恢复 { $restore_size }。大规模恢复可能需要一段时间。

journal.window.backup.offload.restore.day.accessible.name = 恢复这一天：{ $day }

journal.window.backup.offload.restore.effects = { $files_quantity ->
    *[other] 恢复的文件：{ $files } · 添加到你的 journal 所在电脑：{ $size }
}

journal.window.backup.response.backup.refusal.a.backup.can.t.start.because = 备份无法开始，因为你的 journal 的后台服务没有运行。重启你的 journal 所在电脑，然后重试。如果问题仍在，获取帮助。

journal.window.backup.response.backup.refusal.a.backup.couldn.t.be.set = 未能在那里设置备份。没有保存任何内容。

journal.window.backup.response.backup.refusal.a.required.field.is.missing = 缺少必填字段。

journal.window.backup.response.backup.refusal.backup.can.t.be.turned.on = 在你确认恢复密钥之前，无法打开备份。

journal.window.backup.response.backup.refusal.detail.backup.is.disabled = 备份已停用

journal.window.backup.response.backup.refusal.detail.backup.is.off = 备份已关闭

journal.window.backup.response.backup.refusal.detail.backup.is.paused = 备份已暂停

journal.window.backup.response.backup.refusal.detail.backup.keys.are.missing = 缺少备份密钥

journal.window.backup.response.backup.refusal.detail.configure.a.destination.first = 先配置目的地

journal.window.backup.response.backup.refusal.detail.hosted.backup.has.no.destination.to = 托管备份没有可更改的目的地

journal.window.backup.response.backup.refusal.detail.invalid.region = 区域无效

journal.window.backup.response.backup.refusal.detail.media.offload.is.not.available.on = 此 journal 无法使用媒体移出本机

journal.window.backup.response.backup.refusal.detail.no.recovery.key.yet = 还没有恢复密钥

journal.window.backup.response.backup.refusal.detail.nothing.was.saved = 没有保存任何内容

journal.window.backup.response.backup.refusal.detail.own.storage.backup.isn.t.on = 备份到你自己的存储空间的功能未开启

journal.window.backup.response.backup.refusal.detail.repository.must.start.with.the.backend = 备份库必须以存储类型的名称开头

journal.window.backup.response.backup.refusal.detail.unsupported.backend = 不支持的存储类型

journal.window.backup.response.backup.refusal.one.of.those.values.couldn.t = 其中一个值无法使用。

journal.window.backup.response.backup.refusal.restore.couldn.t.start = 恢复无法开始。

journal.window.backup.response.backup.refusal.that.action.isn.t.available.in = 这个操作在当前状态下不可用。

journal.window.backup.response.backup.refusal.that.day.couldn.t.be.used = 无法使用这个日期。

journal.window.backup.response.backup.refusal.that.didn.t.match.your.recovery = 这和你的恢复密钥不一致。

journal.window.backup.response.backup.refusal.that.request.didn.t.finish = 那个请求没有完成。

journal.window.backup.response.backup.refusal.that.s.a.different.repository.confirm = 那是另一个备份库。确认这次更改才能使用它。

journal.window.backup.response.backup.refusal.that.s.already.your.destination = 那已经是你的目的地。

journal.window.backup.response.backup.refusal.that.setting.couldn.t.be.saved = 这项设置无法保存，因为有一个值无效。

journal.window.backup.response.backup.refusal.the.restore.from.encrypted.backup.couldn = 未能准备从加密备份进行的恢复。

journal.window.backup.response.backup.refusal.the.restore.from.encrypted.backup.didn = 从加密备份进行的恢复没有完成。

journal.window.backup.response.backup.refusal.this.journal.already.has.a.hosted = 这个 journal 已关联由 sol pbc 运营的加密备份。

journal.window.backup.response.destination.result.message.a.backup.there.doesn.t.open = 那里的备份无法用这个 journal 的密钥打开

journal.window.backup.response.destination.result.message.backup.destination.is.reachable.and.needs = 备份目的地能连上，需要设置

journal.window.backup.response.destination.result.message.backup.repository.is.reachable = 备份库能连上

journal.window.backup.response.destination.result.message.could.not.reach.the.backup.destination = 连不上备份目的地

journal.window.backup.response.destination.result.message.repository.is.locked.try.again.shortly = 备份库已锁定；稍后重试

journal.window.backup.response.destination.result.message.repository.password.was.rejected = 备份库密码被拒绝

journal.window.backup.response.destination.result.message.the.destination.rejected.the.credentials = 目的地拒绝了凭据

journal.window.backup.response.destination.result.message.these.credentials.can.t.open.a = 这些凭据无法打开该名称的存储桶

journal.window.backup.response.detail.missing.field = 缺少{ $slot1 }{ $name }

journal.window.backup.response.detail.missing.request.body = 缺少请求正文

journal.window.backup.response.hosted.restore.handoff.refusal.detail.a.hosted.restore.handoff.is.already = 已经在准备一个托管恢复交接。

journal.window.backup.response.hosted.restore.handoff.refusal.detail.that.hosted.restore.handoff.capability.has = 该托管恢复交接能力已过期。

journal.window.backup.response.hosted.restore.handoff.refusal.detail.that.hosted.restore.handoff.capability.is = 该托管恢复交接能力无效。

journal.window.backup.response.hosted.restore.handoff.refusal.detail.that.hosted.restore.handoff.is.not = 该托管恢复交接还没为这一步准备好。

journal.window.backup.response.hosted.restore.handoff.refusal.detail.the.hosted.restore.handoff.is.no = 该托管恢复交接已不再是当前的。

journal.window.backup.response.offload.change.partial = 媒体移出本机的更改未能完成；重试前先重新加载。

journal.window.backup.response.pause.message = 备份已暂停。先继续。

journal.window.backup.response.storage.retention.result.your.b2.bucket.only.hides.deleted = 你的 B2 存储桶只隐藏已删除的文件，除非有一条针对整个存储桶的生命周期规则把它们移除，所以这份备份的副本会留在那里，直到你添加这样一条规则，或你自己删除它们。

journal.window.backup.response.storage.retention.result.your.bucket.can.lock.files.against = 你的存储桶可以把文件锁定为禁止删除，所以这份备份的副本会留在那里，直到锁定结束，并且你删除那些版本，或你的提供商自己的规则移除它们。

journal.window.backup.response.storage.retention.result.your.journal.couldn.t.check.whether = 你的 journal 未能检查你的存储空间是否保留已删除的文件，所以检查你的存储桶的版本控制、生命周期和锁定设置，确认这份备份已经不在。

journal.window.backup.response.storage.retention.result.your.storage.keeps.earlier.versions.of = 你的存储空间会保留已删除文件的较早版本，所以这份备份的副本会留在你的存储桶里，直到你删除那些版本，或你的提供商自己的规则移除它们。

journal.window.backup.response.tool.manifest.invalid = 你的 journal 的安装有一部分已损坏；重新安装你的 journal。

journal.window.backup.response.tool.manifest.missing = 你的 journal 的安装有一部分缺失；重新安装你的 journal。

journal.window.backup.response.tool.member.unreadable = 你的 journal 的安装有一部分无法读取；如果一直这样，重新安装你的 journal。

journal.window.backup.response.tool.package.mismatch = 你的 journal 的安装不一致；如果你刚更新过，重启你的 journal，否则重新安装它。

journal.window.backup.response.tool.restart.update = 重启你的 journal 以完成更新。

journal.window.backup.response.tool.screen.ocr.unavailable = 这台电脑上屏幕文字识别不可用。

journal.window.backup.response.tool.unsafe.path = 你的 journal 的安装有一部分不正确；重新安装你的 journal。

journal.window.backup.response.tool.unsupported.location = 这份 journal 副本不是从已安装的安装包运行的，所以无法检查它的文件。

journal.window.backup.response.tool.wrong.product = 这里安装的不是 journal；重新安装你的 journal。

journal.window.backup.response.tool.wrong.target = 你的 journal 是为另一种电脑构建的；重新安装适用于这台电脑的版本。

journal.window.backup.status.activity.active.label = { $operation_kind ->
    [setup] 正在设置备份
    [rotate] 正在更改恢复密钥
    [stop] 正在关闭备份
    [restore] 正在恢复
    [prepare] 正在准备副本
   *[approve] 正在批准归档
    }

journal.window.backup.status.activity.active.sentence = { $operation_kind ->
    [setup] 正在设置备份。
    [rotate] 正在更改恢复密钥。
    [stop] 正在关闭备份。
    [restore] 正在恢复。
    [prepare] 正在准备副本。
   *[approve] 正在批准归档。
    }

journal.window.backup.status.activity.cancelled.label = { $operation_kind ->
    [setup] 已取消设置备份
    [rotate] 已取消更改恢复密钥
    [stop] 已取消关闭备份
    [restore] 已取消恢复
    [prepare] 已取消准备副本
   *[approve] 已取消批准归档
    }

journal.window.backup.status.activity.cancelled.sentence = { $operation_kind ->
    [setup] 已取消设置备份。
    [rotate] 已取消更改恢复密钥。
    [stop] 已取消关闭备份。
    [restore] 已取消恢复。
    [prepare] 已取消准备副本。
   *[approve] 已取消批准归档。
    }

journal.window.backup.status.activity.cancelling.label = { $operation_kind ->
    [setup] 正在取消设置备份
    [rotate] 正在取消更改恢复密钥
    [stop] 正在取消关闭备份
    [restore] 正在取消恢复
    [prepare] 正在取消准备副本
   *[approve] 正在取消批准归档
    }

journal.window.backup.status.activity.cancelling.sentence = { $operation_kind ->
    [setup] 正在取消设置备份。
    [rotate] 正在取消更改恢复密钥。
    [stop] 正在取消关闭备份。
    [restore] 正在取消恢复。
    [prepare] 正在取消准备副本。
   *[approve] 正在取消批准归档。
    }

journal.window.backup.status.activity.cleanup.label = { $operation_kind ->
    [setup] 设置备份等待清理
    [rotate] 更改恢复密钥等待清理
    [stop] 关闭备份等待清理
    [restore] 恢复等待清理
    [prepare] 准备副本等待清理
   *[approve] 批准归档等待清理
    }

journal.window.backup.status.activity.cleanup.sentence = { $operation_kind ->
    [setup] 设置备份等待清理。
    [rotate] 更改恢复密钥等待清理。
    [stop] 关闭备份等待清理。
    [restore] 恢复等待清理。
    [prepare] 准备副本等待清理。
   *[approve] 批准归档等待清理。
    }

journal.window.backup.status.activity.completed.label = { $operation_kind ->
    [setup] 设置备份已完成
    [rotate] 更改恢复密钥已完成
    [stop] 关闭备份已完成
    [restore] 恢复已完成
    [prepare] 准备副本已完成
   *[approve] 批准归档已完成
    }

journal.window.backup.status.activity.degraded.label = { $operation_kind ->
    [setup] 设置备份已完成，但有问题
    [rotate] 更改恢复密钥已完成，但有问题
    [stop] 关闭备份已完成，但有问题
    [restore] 恢复已完成，但有问题
    [prepare] 准备副本已完成，但有问题
   *[approve] 批准归档已完成，但有问题
    }

journal.window.backup.status.activity.degraded.sentence = { $operation_kind ->
    [setup] 设置备份已完成，但有问题。
    [rotate] 更改恢复密钥已完成，但有问题。
    [stop] 关闭备份已完成，但有问题。
    [restore] 恢复已完成，但有问题。
    [prepare] 准备副本已完成，但有问题。
   *[approve] 批准归档已完成，但有问题。
    }

journal.window.backup.status.activity.failed.label = { $operation_kind ->
    [setup] 设置备份未能完成
    [rotate] 更改恢复密钥未能完成
    [stop] 关闭备份未能完成
    [restore] 恢复未能完成
    [prepare] 准备副本未能完成
   *[approve] 批准归档未能完成
    }

journal.window.backup.status.activity.failed.sentence = { $operation_kind ->
    [setup] 设置备份未能完成。
    [rotate] 更改恢复密钥未能完成。
    [stop] 关闭备份未能完成。
    [restore] 恢复未能完成。
    [prepare] 准备副本未能完成。
   *[approve] 批准归档未能完成。
    }

journal.window.backup.status.activity.refused.label = { $operation_kind ->
    [setup] 设置备份无法开始
    [rotate] 更改恢复密钥无法开始
    [stop] 关闭备份无法开始
    [restore] 恢复无法开始
    [prepare] 准备副本无法开始
   *[approve] 批准归档无法开始
    }

journal.window.backup.status.activity.refused.sentence = { $operation_kind ->
    [setup] 设置备份无法开始。
    [rotate] 更改恢复密钥无法开始。
    [stop] 关闭备份无法开始。
    [restore] 恢复无法开始。
    [prepare] 准备副本无法开始。
   *[approve] 批准归档无法开始。
    }

journal.window.backup.status.activity.subscription.label = { $operation_kind ->
    [setup] 设置备份等待在服务门户完成
    [rotate] 更改恢复密钥等待在服务门户完成
    [stop] 关闭备份等待在服务门户完成
    [restore] 恢复等待在服务门户完成
    [prepare] 准备副本等待在服务门户完成
   *[approve] 批准归档等待在服务门户完成
    }

journal.window.backup.status.activity.subscription.sentence = { $operation_kind ->
    [setup] 设置备份等待在服务门户完成。
    [rotate] 更改恢复密钥等待在服务门户完成。
    [stop] 关闭备份等待在服务门户完成。
    [restore] 恢复等待在服务门户完成。
    [prepare] 准备副本等待在服务门户完成。
   *[approve] 批准归档等待在服务门户完成。
    }

journal.window.backup.status.attempt.earlier.setup = 最近一次有记录的尝试使用了不同的目的地或不同的凭据来保存备份。

journal.window.backup.status.backup.off = 备份已关闭。

journal.window.backup.status.backup.off.superseded = 备份已关闭。你的 journal 的另一个副本接管了加密备份。

journal.window.backup.status.check.result.date.known.label = { $outcome ->
    [completed] 已完成，{ $recorded_at }
    [failed] 失败，{ $recorded_at }
    [never-recorded] 没有已完成的尝试记录，{ $recorded_at }
   *[could-not-run] 无法运行，{ $recorded_at }
    }

journal.window.backup.status.check.result.date.known.sentence = { $outcome ->
    [completed] 已完成，{ $recorded_at }。
    [failed] 失败，{ $recorded_at }。
    [never-recorded] 没有已完成的尝试记录，{ $recorded_at }。
   *[could-not-run] 无法运行，{ $recorded_at }。
    }

journal.window.backup.status.check.result.date.unknown.label = { $outcome ->
    [completed] 已完成，日期未知
    [failed] 失败，日期未知
    [never-recorded] 没有已完成的尝试记录，日期未知
   *[could-not-run] 无法运行，日期未知
    }

journal.window.backup.status.check.result.date.unknown.sentence = { $outcome ->
    [completed] 已完成，日期未知。
    [failed] 失败，日期未知。
    [never-recorded] 没有已完成的尝试记录，日期未知。
   *[could-not-run] 无法运行，日期未知。
    }

journal.window.backup.status.copy.setup = { $state ->
    [current] 制作这份备份副本时使用了你当前的目的地和凭据。
    [earlier] 制作这份备份副本时使用了不同的目的地或不同的凭据。
   *[unknown] 你的 journal 无法判断这份副本是否使用了你当前的目的地和凭据。
    }

journal.window.backup.status.fact.last.check = 最近一次抽查

journal.window.backup.status.fact.last.success = 最近一次成功的备份副本

journal.window.backup.status.fact.latest.attempt = 最近一次尝试

journal.window.backup.status.fact.name = 备份

journal.window.backup.status.fact.off = 关

journal.window.backup.status.fact.on = 开

journal.window.backup.status.fact.operation = 操作

journal.window.backup.status.last.attempt.completed.date = 你上次备份完成于 { $completed_at }。

journal.window.backup.status.outcome.unknown = 未知

journal.window.backup.status.paused.label.date = 由你暂停，{ $paused_at }

journal.window.backup.status.paused.on.date = 你在 { $paused_at } 暂停了备份。

journal.window.backup.status.schedule.configuration = { $state ->
    [scheduled] 已安排自动备份。
    [off] 没有安排自动备份。
   *[unknown] 自动备份的时间表未知。
    }

journal.window.backup.status.visible.text.technical.details = 技术详细信息

journal.window.backup.status.window.explanation.another.copy.of.your.journal.took = 你的 journal 的另一个副本接管了加密备份。

journal.window.backup.status.window.explanation.backup.is.on.the.latest.attempt = 备份已开启。最近一次尝试未知。

journal.window.backup.status.window.explanation.backup.status.is.unavailable.right.now = 备份状态现在不可用。

journal.window.backup.status.window.explanation.encrypted.backup.can.t.reach.storage = 加密备份无法从你的 journal 所在电脑连上存储空间。

journal.window.backup.status.window.explanation.encrypted.backup.can.t.run.on = 加密备份无法在你的 journal 所在电脑上运行。

journal.window.backup.status.window.explanation.encrypted.backup.couldn.t.be.reached = 连不上加密备份。

journal.window.backup.status.window.explanation.encrypted.backup.didn.t.return.usable = 你的 journal 无法获取备份所需的设置。

journal.window.backup.status.window.explanation.encrypted.backup.isn.t.turned.on = 加密备份未在服务门户中打开。

journal.window.backup.status.window.explanation.it.ran.out.of.time = 它超时了。

journal.window.backup.status.window.explanation.paused.by.you.date.isn.t = 由你暂停，日期未知

journal.window.backup.status.window.explanation.some.of.your.journal.couldn.t = 你的 journal 有一部分无法读取，所以已保存的副本不完整。

journal.window.backup.status.window.explanation.the.backup.key.couldn.t.open = 备份密钥无法打开目的地中的备份。

journal.window.backup.status.window.explanation.the.backup.lock.was.already.held = 你的备份被另一个备份任务或中途中断的备份任务锁定了。

journal.window.backup.status.window.explanation.the.backup.tool.stopped.for.a = 备份工具停止了，但没有给出原因。

journal.window.backup.status.window.explanation.the.backup.tool.stopped.with.an = 备份工具因错误停止了。

journal.window.backup.status.window.explanation.the.last.recorded.backup.spot.check = 最近一次有记录的备份抽查失败。

journal.window.backup.status.window.explanation.the.latest.recorded.backup.attempt.failed = 最近一次有记录的备份尝试失败。

journal.window.backup.status.window.explanation.the.latest.recorded.backup.copy.is = 最近一次有记录的备份副本不完整。

journal.window.backup.status.window.explanation.the.reason.wasn.t.recorded = 没有记录原因。

journal.window.backup.status.window.explanation.the.repository.in.your.backup.settings = 你的备份设置中的备份库不是以 { $slot1 } 或 { $slot2 } 开头来匹配它的存储类型，所以备份已停止。把目的地改为以 { $slot3 } 或 { $slot4 } 开头的备份库

journal.window.backup.status.window.explanation.these.are.recorded.results.they.don = 这是你的 journal 记录的内容，并不是对备份的新检查。

journal.window.backup.status.window.explanation.this.computer.can.t.set.up = 你的 journal 所在电脑无法设置或恢复加密备份。

journal.window.backup.status.window.explanation.this.computer.s.link.to.encrypted = 你的 journal 与加密备份的关联被拒绝。

journal.window.backup.status.window.explanation.you.paused.backup.the.date.isn = 你暂停了备份。日期未知。

journal.window.backup.status.window.explanation.your.backup.destination.couldn.t.be = 找不到你的备份目的地。

journal.window.backup.storage.user.backend = 你自己的存储空间 · { $storage_backend }

journal.window.backup.verification.parts.checked = { $parts_quantity ->
       *[other] 已检查你的备份的 { $parts } 个部分中的 1 个。
    }

journal.window.backup.verification.parts.checked.all = 本周已检查你的全部备份。

journal.window.backup.visible.text.checking.backup.status = 正在检查备份状态…

journal.window.backup.visible.text.loading.backup.settings = 正在加载备份设置…

journal.window.backup.visible.text.need.a.one.time.portable.zip = 需要一次性便携 ZIP，而不是持续备份？

journal.window.backup.visible.text.older.files.moved.off.this.computer = 较旧的文件已移出你的 journal 所在电脑。你的完整备份也包括仍在那里的文件。

journal.window.backup.window.explanation.a.backup.waits.until.this.finishes = 当前操作完成后，备份才会开始。你可以离开这个页面。

journal.window.export.action.prepare.full = 准备完整副本

journal.window.export.action.prepare.light = 准备不含已处理媒体的副本

journal.window.export.breakdown.always.excluded = 处理日志、可重建的搜索索引、缓存、锁文件、临时文件已排除。

journal.window.export.breakdown.col.category = 类别

journal.window.export.breakdown.col.size = 大小

journal.window.export.breakdown.col.status = 在此副本中

journal.window.export.breakdown.counting = 正在计数…

journal.window.export.breakdown.external.note = 你选择不保留原始文件的来源，包含你的 journal 提取的内容以及引用。

journal.window.export.breakdown.intro = 只有当你的 journal 已有某个录下的文件的转写或描述，或已确认其中没有内容时，才能将其排除。

journal.window.export.breakdown.offloaded.amount = { $size } · { $days }

journal.window.export.breakdown.offloaded.note = 未存储在这个 journal 里；移出本机记录和备份设置留在 ZIP 里

journal.window.export.breakdown.offloaded.title = 已经只在备份里

journal.window.export.breakdown.processed.note = { $files }，包含导入的音频 · 转写和描述会保留

journal.window.export.breakdown.processed.title = 已处理的音频和视频

journal.window.export.breakdown.rest.note = { $files } · 转写、摘要、照片、留着的导入原始文件、设置和凭据

journal.window.export.breakdown.rest.title = 其余全部

journal.window.export.breakdown.status.backup = 只在备份里

journal.window.export.breakdown.status.included = 已包含

journal.window.export.breakdown.status.none = 无

journal.window.export.breakdown.status.omitted = 已排除

journal.window.export.breakdown.status.unreadable = 记录无法读取

journal.window.export.breakdown.summary = 包含了什么、排除了什么

journal.window.export.breakdown.unknown = 未知

journal.window.export.breakdown.unprocessed.note = { $files } · 尚未处理、处理失败，或由你的 journal 的检查保留

journal.window.export.breakdown.unprocessed.title = 其他音频和视频

journal.window.export.browser.hint = 无论把这份副本保存到哪里，大约都需要 { $size } 的可用空间。

journal.window.export.browser.started.body = 你的浏览器或应用会处理文件保存到哪里，以及何时完成。如果它停下，就在那里继续，或在这份副本仍就绪时再次选择“下载副本”。

journal.window.export.browser.started.title = 下载已开始

journal.window.export.busy.other = 另一台设备正在准备或下载一份你的 journal 的副本。等它完成后重试。

journal.window.export.cancelled.body = 已移除不完整的副本，并在 { $drive } 上释放了空间。

journal.window.export.cancelled.title = 准备已取消

journal.window.export.check.again = 再次检查

journal.window.export.days.count = { $count ->
   *[other] { $count } 天
    }

journal.window.export.days.formatted = { $quantity ->
       *[other] { $count } 天
    }

journal.window.export.disambig.backup = 备份：按计划持续生成的加密副本。在备份页设置或恢复。

journal.window.export.disambig.export = 导出：这个 journal 的一次性可转移的 ZIP 文件，包括你的设置和凭据。

journal.window.export.disambig.merge = 合并：把另一个 journal 的日期内容、实体、分面和导入记录并入当前 journal，且不更改当前 journal 的设置和连接。从导入视图开始。

journal.window.export.disambig.summary = 导出、备份，还是合并？

journal.window.export.drive.journal = 你的 journal 所在磁盘

journal.window.export.drive.label.journal = journal 磁盘

journal.window.export.drive.label.temp = journal 的临时磁盘

journal.window.export.drive.temp = 你的 journal 的临时磁盘

journal.window.export.err.checksum.action = 再次保存

journal.window.export.err.checksum.body = 下载的文件校验和不符，所以该位置已有的文件未改动。再次保存。

journal.window.export.err.checksum.title = 保存的文件未通过 journal 的校验

journal.window.export.err.copy.unconfirmed.action = 检查当前副本

journal.window.export.err.copy.unconfirmed.body = 无法确认这仍是同一份准备好的副本，所以未完成的保存已清除，该位置已有的文件也未改动。再次保存之前，先检查当前副本。

journal.window.export.err.copy.unconfirmed.title = 无法确认这份准备好的副本

journal.window.export.err.dest.write.body = 磁盘已断开或拒绝写入。重新连接磁盘并再次保存到那里，或选择其他位置。

journal.window.export.err.dest.write.title = 未能完成写入所选磁盘

journal.window.export.err.erased.body = 有些内容已从回收站永久抹掉，所以较早准备的副本已移除。准备好后再准备一份新副本。

journal.window.export.err.erased.title = 从回收站抹掉之后，准备好的副本已移除

journal.window.export.err.expired.action = 准备新副本

journal.window.export.err.expired.body = 这份副本闲置了 24 小时，已被移除以释放空间。准备好后再准备一份新副本。

journal.window.export.err.expired.title = 准备好的副本已过期

journal.window.export.err.generic.body = 准备过程被打断了，因此没有保留不完整的 ZIP。重试；如果再次中断，获取帮助。

journal.window.export.err.generic.title = 未能准备这份副本

journal.window.export.err.no.space.action = 选择不含已处理媒体

journal.window.export.err.no.space.macos = 已移除不完整的副本，并释放了空间。试一份不含已处理媒体的副本，或从你的 mac 上的 journal 应用的管理员终端直接导出到外置磁盘。

journal.window.export.err.no.space.macos.light = 已移除不完整的副本，并释放了空间。在 { $drive } 上腾出空间，或从你的 mac 上的 journal 应用的管理员终端直接导出到外置磁盘。

journal.window.export.err.no.space.other = 已移除不完整的副本，并释放了空间。试一份不含已处理媒体的副本，或从你的 journal 所在电脑的终端直接导出到外置磁盘。

journal.window.export.err.no.space.other.light = 已移除不完整的副本，并释放了空间。在 { $drive } 上腾出空间，或从你的 journal 所在电脑的终端直接导出到外置磁盘。

journal.window.export.err.no.space.title = { $drive } 空间已用完

journal.window.export.err.revoked.body = 你的 journal 已不再允许这台设备连接，所以传输停止了，准备好的副本也已移除。重新配对这台设备，然后准备一份新副本。

journal.window.export.err.revoked.title = 这台设备连不上你的 journal

journal.window.export.err.source.changed.action = 再次准备

journal.window.export.err.source.changed.body = 打包完成之前，你的 journal 里有内容变了，所以没有保留不完整的 ZIP。再次准备。

journal.window.export.err.source.changed.title = 打包时你的 journal 有变动

journal.window.export.files.count = { $count ->
   *[other] { $count } 个文件
    }

journal.window.export.files.formatted = { $quantity ->
       *[other] { $count } 个文件
    }

journal.window.export.measuring.initial = 正在统计你的 journal。规模较大时可能需要一段时间。

journal.window.export.mode.full.label = 完整副本

journal.window.export.mode.full.restore = 恢复这份副本会让你的 journal 回到现在的样子，包括播放和重新处理这个 journal 里录下的文件。

journal.window.export.mode.full.summary = 目前这个 journal 里的全部内容：按日保存的内容、摘要、实体、分面、转写、原始音频和视频、照片、导入记录、设置和凭据。

journal.window.export.mode.group.label = 副本模式

journal.window.export.mode.light.label = 不含已处理媒体

journal.window.export.mode.light.restore = 除非你的备份里也有被排除的内容，否则无法播放或重新处理它们。

journal.window.export.mode.light.summary = 排除你的 journal 已处理过的音频和视频。其余内容全部保留，包括你的设置和凭据。

journal.window.export.mode.needs.space = 需要更多空间

journal.window.export.mode.savings = 排除 { $size } 的已处理音频和视频

journal.window.export.move.step1 = 保存或下载这份副本，并确认它已完成（更新后的 solstone 应用会在你使用“保存副本”时验证它；否则检查 SHA-256 校验和）。

journal.window.export.move.step2 = 启动新 journal 之前，先停止旧的。不要同时运行新旧两个。

journal.window.export.move.step3 = 在新电脑上解压这个 ZIP，设置 journal 时选择那个文件夹，并检查最近几天，以及网络和备份状态。

journal.window.export.move.step4 = 新 journal 运行正常之后，删除临时 ZIP，并退役旧副本。

journal.window.export.move.summary = 要把你的 journal 迁到一台新电脑？

journal.window.export.offload.degraded.body = 有些较早的录制文件可能只在你的备份里，不在这个 ZIP 里。保留你的备份；在退役这个 journal 之前，先获取帮助。

journal.window.export.offload.degraded.title = 无法读取已移出本机媒体的完整记录

journal.window.export.offload.healthy.body = 已移出本机的录制文件（{ $size }）不在这个 journal 里，也不会在这个 ZIP 里。你的备份设置和移出本机记录会包含在内，所以只要你有备份和恢复密钥，恢复后的 journal 仍能取回那些天。

journal.window.export.offload.healthy.link = 先从备份恢复这些天

journal.window.export.offload.healthy.title = { $days }的较早录制文件只在你的备份里

journal.window.export.offload.paused.body = 已移出本机的录制文件（{ $size }）不在这个 journal 里，也不会在这个 ZIP 里。你的备份目前已暂停，所以在退役这个 journal 之前，先继续或检查备份。

journal.window.export.offload.paused.title = { $days }的较早录制文件只在你已暂停的备份里

journal.window.export.offload.unreachable.body = 已移出本机的录制文件（{ $size }）不在这个 journal 里，也不会在这个 ZIP 里。因为现在连不上你的备份，在退役这个 journal 之前先检查备份。

journal.window.export.offload.unreachable.title = { $days }的较早录制文件只在你连不上的备份里

journal.window.export.open.backup = 打开备份

journal.window.export.preparing.background = 你的 journal 在后台准备这份副本。你可以关闭此窗口或离开此页，准备好后再回来。

journal.window.export.preparing.cancel = 取消准备

journal.window.export.preparing.cancelling = 正在取消并释放空间…

journal.window.export.preparing.full = 正在准备你的完整副本

journal.window.export.preparing.light = 正在准备你的副本（不含已处理媒体）

journal.window.export.preparing.progress = { $done } / { $total } 已打包 · { $files_done } / { $files_total }

journal.window.export.preparing.scanning = 打包前正在检查你的 journal…

journal.window.export.preparing.verifying = 正在检查准备好的副本…

journal.window.export.ready.changed.body = 你仍可以下载这份副本，或丢弃它以准备一份新的。

journal.window.export.ready.changed.title = 准备好这份副本之后，你的 journal 已有变动

journal.window.export.ready.checksum.copied = 已复制

journal.window.export.ready.checksum.copy = 复制校验和

journal.window.export.ready.contents.full = 包含：{ $days }、{ $files }、这个 journal 里的原始音频和视频、照片、留着的导入、设置和凭据。

journal.window.export.ready.contents.light = 包含：{ $days }、{ $files }、转写、摘要、照片、留着的导入、未处理媒体、设置和凭据。已排除：{ $omitted_size } 的已处理音频和视频（{ $omitted_files }）。

journal.window.export.ready.contents.summary = 检查这份副本里有什么

journal.window.export.ready.credentials = 这份副本包含你的设置和凭据。把保存的文件当作私钥一样对待，保存之后就丢弃准备好的副本。闲置 24 小时后，未使用的副本会自动移除。

journal.window.export.ready.discard = 丢弃副本

journal.window.export.ready.discard.active = 一次下载正在进行。先停止传输，或等它完成后再丢弃。

journal.window.export.ready.discard.keep = 保留

journal.window.export.ready.discard.prompt = 丢弃这份准备好的副本，并释放 { $size }（在 { $drive } 上）？

journal.window.export.ready.discarded.body = 已在 { $drive } 上释放 { $size }。

journal.window.export.ready.discarded.title = 已丢弃准备好的副本

journal.window.export.ready.download = 下载副本

journal.window.export.ready.meta = { $mode } · { $size } · 准备于 { $when }

journal.window.export.ready.save = 保存副本…

journal.window.export.ready.title = 副本已就绪

journal.window.export.space.both.macos = { $drive } 有 { $free } 可用。即使是较小的副本，准备时大约也需要 { $light }。在 { $drive } 上腾出空间，或从你的 mac 上的 journal 应用的管理员终端直接导出到外置磁盘。

journal.window.export.space.both.other = { $drive } 有 { $free } 可用。即使是较小的副本，准备时大约也需要 { $light }。在 { $drive } 上腾出空间，或从你的 journal 所在电脑的终端直接导出到外置磁盘。

journal.window.export.space.both.title = { $drive } 可用空间不足

journal.window.export.space.choose.another = 选择其他位置

journal.window.export.space.cli.macos = 在运行你的 journal 的 mac 上，打开 journal 应用里的 journal 菜单，选择“打开管理员终端”，然后运行（这会直接写到外置磁盘，不会在你的 journal 所在电脑上再暂存第二份副本）：

journal.window.export.space.cli.other = 在运行你的 journal 的电脑上，从终端运行（这会直接写到外置磁盘，不会在你的 journal 所在电脑上再暂存第二份副本）：

journal.window.export.space.cli.summary = 直接导出到外置磁盘

journal.window.export.space.device.desktop.body = 这份副本是 { $needed }，该磁盘可用 { $free }。另选一个磁盘，或准备一份不含已处理媒体的副本（{ $light }）。

journal.window.export.space.device.desktop.body.light = 这份副本是 { $needed }，该磁盘可用 { $free }。另选一个可用空间更大的磁盘。

journal.window.export.space.device.desktop.title = 所选磁盘可用空间不足

journal.window.export.space.device.mobile.body = 这份副本是 { $needed }，这台设备可用 { $free }。选择不含已处理媒体的副本（{ $light }），保存到外置磁盘，或从电脑下载。

journal.window.export.space.device.mobile.body.light = 这份副本是 { $needed }，这台设备可用 { $free }。腾出空间，保存到外置磁盘，或从电脑下载。

journal.window.export.space.device.mobile.title = 这台设备可用空间不足

journal.window.export.space.ok = { $drive }：可用 { $free } · 准备这份副本大约需要 { $needed }

journal.window.export.space.switch.light = 改用不含已处理媒体

journal.window.export.space.tight.macos = 准备完整副本需要 { $drive } 上约 { $needed } 的空间，目前可用 { $free }。你可以在这里准备一份不含已处理媒体的副本（{ $light }），或从你的 mac 上的 journal 应用的管理员终端把完整副本直接写到外置磁盘。

journal.window.export.space.tight.other = 准备完整副本需要 { $drive } 上约 { $needed } 的空间，目前可用 { $free }。你可以在这里准备一份不含已处理媒体的副本（{ $light }），或从你的 journal 所在电脑的终端把完整副本直接写到外置磁盘。

journal.window.export.space.tight.title = { $drive } 的可用空间不足以准备完整副本

journal.window.export.subtitle = 准备一份你的 journal 的可转移的 ZIP 文件，以便留着或迁到另一台电脑。

journal.window.export.title = 导出

journal.window.export.transfer.awake = 保存期间，这台电脑会保持唤醒状态。

journal.window.export.transfer.cancel = 取消保存

journal.window.export.transfer.cleanup.body = 你保存的副本已通过验证。移除准备好的副本会释放磁盘空间，并移除凭据的额外副本。

journal.window.export.transfer.cleanup.discard = 丢弃准备好的副本

journal.window.export.transfer.cleanup.keep = 保留 24 小时

journal.window.export.transfer.cleanup.title = 现在释放 { $size }（在 { $drive } 上）？

journal.window.export.transfer.destination = 目的地：{ $dest }

journal.window.export.transfer.handed.body = 到“文件”应用里确认已经保存完成，然后在这里丢弃准备好的副本以释放空间。

journal.window.export.transfer.handed.provider.body = 到该位置确认已经保存完成，然后在这里丢弃准备好的副本以释放空间。

journal.window.export.transfer.handed.provider.title = 副本已交到你选择的位置

journal.window.export.transfer.handed.title = 副本已交给“文件”

journal.window.export.transfer.mobile.keep.open = 较大的传输进行时，保持 solstone 应用打开，或暂停并稍后继续。

journal.window.export.transfer.pause = 暂停

journal.window.export.transfer.paused.body = 目前已保存 { $done } / { $total }。进度留在这台设备上，会从停下的地方继续。

journal.window.export.transfer.paused.disconnected = 与你的 journal 失去了连接。重新连上之后，选择“继续传输”。

journal.window.export.transfer.paused.relay = 已切换到中继。离开本地网络后，较大的传输会更久。

journal.window.export.transfer.paused.title = 传输已暂停

journal.window.export.transfer.progress.lan = { $done } / { $total } · { $rate } · 经本地网络

journal.window.export.transfer.progress.plain = { $done } / { $total }

journal.window.export.transfer.progress.relay = { $done } / { $total } · { $rate } · 经中继

journal.window.export.transfer.resume = 继续传输

journal.window.export.transfer.reveal.explorer = 在文件资源管理器中显示

journal.window.export.transfer.reveal.files = 在“文件”中显示

journal.window.export.transfer.reveal.finder = 在访达中显示

journal.window.export.transfer.rolling = 传输进行期间，这份副本保持就绪。

journal.window.export.transfer.saved.body = 已保存 { $size }，并对照你的 journal 的校验和完成了验证。

journal.window.export.transfer.saved.title = 副本已保存并验证

journal.window.export.transfer.saving.computer = 正在保存到这台电脑

journal.window.export.transfer.saving.device = 正在保存到这台设备

journal.window.export.transfer.saving.mac = 正在保存到这台 mac

journal.window.export.transfer.verifying = 正在检查已保存的文件…

journal.window.handoff.sme.already.enabled.detail = solstone.me 已开启

journal.window.handoff.sme.consent.link.prepare.failed.detail = 无法开始开启 solstone.me。重试。

journal.window.handoff.sme.outcome.guidance.expired = 大约 15 分钟内，这项请求未获允许。准备好后重新打开 solstone.me。

journal.window.handoff.sme.outcome.guidance.local.error = 这台电脑未能完成打开 solstone.me。重试。

journal.window.handoff.sme.outcome.guidance.malformed = services.solstone.app 的回复不是这台电脑所预期的。过一会儿重试。

journal.window.handoff.sme.outcome.guidance.needs.subscription = 在服务门户里完成打开，然后回来重新打开 solstone.me。

journal.window.handoff.sme.outcome.guidance.network.error = 连不上 services.solstone.app。检查这台电脑的连接，然后重试。

journal.window.handoff.sme.outcome.guidance.revoked = 准备好后重试。

journal.window.handoff.spl.outcome.guidance.expired = 此启用链接已不再有效。重新开始一次启用流程。

journal.window.handoff.spl.outcome.guidance.local.error = 未能写入本地服务状态。检查 journal 的权限，然后重试。

journal.window.handoff.spl.outcome.guidance.malformed = 无法理解服务的响应。更新 solstone，然后重试。

journal.window.handoff.spl.outcome.guidance.network.error = 连不上这项服务。检查网络访问，然后重试。

journal.window.handoff.spl.outcome.guidance.pending = 请求完成前，保持批准页打开。

journal.window.handoff.spl.outcome.guidance.relay.identity.conflict = 这个 journal 已经用另一个身份设置过。联系支持以重置它，然后重试。

journal.window.handoff.spl.outcome.guidance.relay.rotation.unsupported = 这个 journal 的安全密钥已更改，暂时还不能自动重新注册。联系支持。

journal.window.handoff.spl.outcome.guidance.relay.unavailable = 专用网络服务现在不可用。过一会儿重试。

journal.window.handoff.spl.outcome.guidance.revoked = 未授予同意。准备好后重新开始设置。

journal.window.handoff.spl.private.link.already.enabled.detail = 你的专用网络已开启

journal.window.handoff.spl.private.link.consent.link.prepare.failed.detail = 未能准备同意链接

journal.window.handoff.spl.relay.rejected.with.status = 中继未能完成你的专用网络的设置（错误 { $http_status }）。

journal.window.handoff.spp.expired = confidential processing 未开启。用来打开它的链接过期了，你还没有在浏览器里做完。重新打开以从头开始。

journal.window.handoff.spp.local.error = confidential processing 未开启。你的 journal 未能保存这项设置。重新打开。

journal.window.handoff.spp.malformed = confidential processing 未开启。服务门户发来了你的 journal 无法读取的回复。重新打开。如果一直这样，更新你的 journal。

journal.window.handoff.spp.network.error = confidential processing 未开启。你的 journal 连不上服务门户。检查你的 journal 所在电脑上的连接，然后重新打开。

journal.window.handoff.spp.not.verified = 硬件证明尚未验证。验证完成前，思考一直被阻止。

journal.window.handoff.spp.pending = 在浏览器里完成打开。

journal.window.handoff.spp.revoked = confidential processing 未开启。准备好后重新打开。

journal.window.import.accessible.label.notebook = 笔记本

journal.window.import.accessible.name.choose.file.to.upload = 选择要上传的文件

journal.window.import.accessible.name.close = 关闭

journal.window.import.accessible.name.filter.by.month = 按月过滤

journal.window.import.answer.yes = 是

journal.window.import.apple.export.too.large = 这个导出大于 4.3 { $slot1 }，已超过此页能上传的上限。改为运行：{ $slot2 }

journal.window.import.apple.words.cancel.cancel = 取消

journal.window.import.apple.words.keeps.running.this.keeps.running.if.you.close = 关闭此页后它仍会继续运行。较长的历史可能需要一小时或更久。

journal.window.import.apple.words.reading.reading.your.export = 正在读取你的导出…

journal.window.import.body.facet.apple.ask.make.body = 为你的体能训练、睡眠和其他身体数据建立身体分面？

journal.window.import.body.facet.apple.ask.named = 把你的体能训练、睡眠和其他身体数据归入你命名为 { $facet_name } 的分面？

journal.window.import.body.facet.apple.ask.unmute = 你的身体分面已静音。为你的体能训练、睡眠和其他身体数据取消静音？

journal.window.import.body.facet.apple.files.named = 这会把此导出中的全部内容归入 { $facet_name }，包括已列在活动视图上的内容。预览会显示其中最多可能移动多少项。

journal.window.import.body.facet.apple.no.means = 如果你选否，新的体能训练和睡眠不会列在活动视图上，仅限某些分面的智能体也看不到它们。搜索和身体视图仍会显示它们。

journal.window.import.body.facet.apple.none.hint = 此次导入中的新体能训练和睡眠不会列在活动视图上，仅限某些分面的智能体也看不到它们。搜索和身体视图仍会显示它们。

journal.window.import.body.facet.shared.answer.failed = 未能保存你的回答。重试。

journal.window.import.body.facet.shared.ask.make.body = 为你的体能训练建立身体分面？

journal.window.import.body.facet.shared.ask.named = 把你的体能训练归入你命名为 { $facet_name } 的分面？

journal.window.import.body.facet.shared.ask.unmute = 你的身体分面已静音。为你的体能训练取消静音？

journal.window.import.body.facet.shared.files.named = 这会把此次下载中的每项体能训练归入 { $facet_name }，包括已列在活动视图上的内容。预览会说明其中有多少项会移动。

journal.window.import.body.facet.shared.heading = 分面

journal.window.import.body.facet.shared.no = 否

journal.window.import.body.facet.shared.no.means = 如果你选否，新的体能训练不会列在活动视图上，也不会从中识别出人物或事物，仅限某些分面的智能体也看不到它们。搜索和身体视图仍会显示它们。

journal.window.import.body.facet.shared.none.hint = 此次导入中的新体能训练不会列在活动视图上，也不会从中识别出人物或事物，仅限某些分面的智能体也看不到它们。搜索和身体视图仍会显示它们。

journal.window.import.body.facet.shared.none.option = 无分面

journal.window.import.body.facet.shared.offer.changed = 你看过之后分面问题变了，所以没有保存你的回答。卡片现在显示目前的情况。

journal.window.import.body.facet.shared.this.import = 此次导入的分面

journal.window.import.body.facet.shared.unanswered = 先回答分面问题，然后再次预览。

journal.window.import.body.facet.shared.yes = 是

journal.window.import.body.history.busy = { $reason }{ $slot1 }等它完成后，再次导入该导出。

journal.window.import.body.history.carried = 在完成前停止了。由你在{ $slot1 }{ $time } 的导入继续处理。

journal.window.import.body.history.carried.running = 在完成前停止了。由你在{ $slot1 }{ $time } 的导入继续处理，目前正在运行。

journal.window.import.body.history.followed.done = 在完成前停止了。你在{ $slot1 }{ $time }{ $slot2 }的导入在它之后运行了。

journal.window.import.body.history.followed.running = 在完成前停止了。你在{ $slot1 }{ $time }{ $slot2 }的导入正在运行。

journal.window.import.body.history.partly.saved.many = 你的 journal 有 { $count }{ $slot1 }个部分没有保存完成。再次导入任一 { $slot2 } 导出时，会重试它们。

journal.window.import.body.history.partly.saved.one = 你的 journal 有 1 个部分没有保存完成。再次导入任一 { $slot1 } 导出时，会重试它。

journal.window.import.body.history.partly.saved.unknown = 你的 journal 有些部分没有保存完成。再次导入任一 { $slot1 } 导出时，会重试它们。

journal.window.import.body.history.stopped.default = 它在完成前停止了。再次导入该导出以完成。

journal.window.import.body.history.time.label = { $month }{ $slot1 }{ $day }日，{ $slot2 }{ $clock }

journal.window.import.body.label.didnt.start = 未能开始

journal.window.import.body.label.failed = 未导入

journal.window.import.body.label.partly.saved = 部分已保存

journal.window.import.body.label.saved = 已保存

journal.window.import.body.label.stopped = 已停止

journal.window.import.body.phase.words.place.sorting.what.it.read = 正在整理读到的内容

journal.window.import.body.phase.words.repair.checking.what.an.earlier.import.left = 正在检查先前导入留下的内容

journal.window.import.body.phase.words.retry.trying.again.what.didn.t.save = 正在重试未保存的内容

journal.window.import.body.phase.words.scan.reading.your.export = 正在读取你的导出

journal.window.import.body.phase.words.write.saving = 正在保存

journal.window.import.body.status.reason.busy = 另一个 { $slot1 } 导入正在运行，所以这次没有开始。

journal.window.import.body.status.reason.disk.full = 你的 journal 所在电脑上的磁盘在完成前就满了。

journal.window.import.body.status.reason.export.incomplete = 这个导出看起来不完整，所以没有保存其中任何内容。从 { $slot1 } 重新导出，再导入新副本。

journal.window.import.body.status.reason.export.too.large = 这个导出解压后会超过 68.7 { $slot1 }，这是一次导入最多能读取的大小。

journal.window.import.body.status.reason.export.unreadable = 无法读取这个导出。从 { $slot1 } 重新导出，再导入新副本。

journal.window.import.body.status.reason.facet = 为它选择的分面已静音或不在了，所以没有导入任何内容。

journal.window.import.body.status.reason.go.ahead = 没有你的允许，所以没有导入任何内容。

journal.window.import.body.status.reason.no.room = 运行你的 journal 的电脑没有足够的可用空间来启动它，所以没有导入任何内容。腾出空间，然后再次导入这份导出。

journal.window.import.body.status.reason.not.started = 它没有启动，所以没有导入任何内容。

journal.window.import.body.status.reason.not.this.import = 这次导入没有留着那份导出，所以没有导入任何内容。

journal.window.import.body.status.reason.other = 它在完成前停止了。

journal.window.import.body.status.reason.permission = journal 未被允许打开这份导出。

journal.window.import.body.status.reason.preview.again = 分面、时区或导出在预览之后变了，所以没有导入任何内容。从 { $slot1 } 卡片再次导入这份导出。

journal.window.import.body.status.reason.whole.export = 一次 { $slot1 } 导入总会读取整份导出，所以没有导入任何内容。

journal.window.import.body.status.reason.windows.not.saving = 你的 journal 连续有太多部分无法保存，所以它停止了。

journal.window.import.body.status.stop.disk = { $reason }{ $slot1 }腾出空间，然后再次导入这份导出。

journal.window.import.body.status.stop.resume = { $reason }{ $slot1 }再次导入这份导出以完成。

journal.window.import.body.status.upload.limit.mac = 这份导出大于 4.3 { $slot1 }，这是此页面能上传的最大值。改为在 journal 应用的 journal 菜单里选择打开管理员终端，然后运行：{ $slot2 }

journal.window.import.body.status.upload.limit.other = 这份导出大于 4.3 { $slot1 }，这是此页面能上传的最大值。改为在运行你的 journal 的电脑的终端里运行：{ $slot2 }

journal.window.import.bulk.keep.file = 保留这个文件的副本

journal.window.import.bulk.keep.zip = 保留整个 { $slot1 } 的副本

journal.window.import.bulk.paused = 较早日期的处理已暂停。这些日子会等待你继续处理。

journal.window.import.bulk.thoughts.zero = 0 次思考

journal.window.import.button.label.check.status = 检查状态

journal.window.import.button.label.choose.folder = 选择文件夹

journal.window.import.button.label.next = 下一步

journal.window.import.button.label.prev = 上一步

journal.window.import.button.label.preview.import = 预览导入

journal.window.import.button.label.validate = 验证

journal.window.import.catalog.empty = 没有与“{ $query }”匹配的导入器。

journal.window.import.catalog.facets.aria = 按类别过滤导入器

journal.window.import.catalog.heading = 从应用或导出文件导入

journal.window.import.catalog.reset = 显示全部导入器

journal.window.import.catalog.search.aria = 搜索导入器

journal.window.import.catalog.search.clear = 清除搜索

journal.window.import.catalog.search.placeholder = 搜索应用或格式…

journal.window.import.column.heading.entries = 条目

journal.window.import.column.heading.file = 文件

journal.window.import.column.heading.imported.at = 导入时间

journal.window.import.column.heading.imported.to = 导入到

journal.window.import.column.heading.source = 来源

journal.window.import.column.heading.status = 状态

journal.window.import.consent.import.removal.erasenow.erase.now = 立即抹掉

journal.window.import.consent.import.removal.found.detected.entities.drop.it.too.and = 识别出的实体也会去掉它，来自它的任何声音样本都会离开你的已知声音。你正在照管的实体会留下，你的 journal 写下的关于它们的内容仍可能提到它。

journal.window.import.consent.import.removal.found.detected.entities.drop.it.too.and.variant2 = 识别出的实体也会去掉它，来自它的任何声音样本都会离开你的已知声音。你正在照管的实体不会被抹掉，你的 journal 写下的关于它们的内容仍可能提到它。

journal.window.import.consent.import.removal.foundmany.detected.entities.drop.them.too.and = 识别出的实体也会去掉它们，来自它们的任何声音样本都会离开你的已知声音。你正在照管的实体会留下，你的 journal 写下的关于它们的内容仍可能提到它们。

journal.window.import.consent.import.removal.foundmany.detected.entities.drop.them.too.and.variant2 = 识别出的实体也会去掉它们，来自它们的任何声音样本都会离开你的已知声音。你正在照管的实体不会被抹掉，你的 journal 写下的关于它们的内容仍可能提到它们。

journal.window.import.consent.import.removal.lead.this.erases.the.import.s.own = 这会抹掉仅归这次导入的内容：

journal.window.import.consent.import.removal.lead.this.moves.the.import.s.own = 这会移走仅归这次导入的内容：

journal.window.import.consent.import.removal.movetotrash.move.to.trash = 移到回收站

journal.window.import.consent.import.removal.ownmany.this.erases.each.import.s.own = 这会抹掉每次导入专有的内容段、保留下来的原始文件，以及导入历史中对应的记录。

journal.window.import.consent.import.removal.ownmany.this.moves.each.import.s.own = 这会移走每次导入专有的内容段、保留下来的原始文件，以及导入历史中对应的记录。

journal.window.import.consent.import.removal.reach.it.leaves.your.journal.now.and = 它现在会离开你的 journal，而且无法恢复。

journal.window.import.consent.import.removal.reach.it.leaves.your.journal.now.and.variant2 = 它现在会离开你的 journal，在回收站里等待，然后被抹掉。在那之前你可以恢复它。

journal.window.import.consent.import.removal.reachmany.they.leave.your.journal.now.and = 它们现在会离开你的 journal，而且无法恢复。

journal.window.import.consent.import.removal.reachmany.they.leave.your.journal.now.and.variant2 = 它们现在会离开你的 journal，在回收站里等待，然后被抹掉。在那之前你可以逐个恢复它们。

journal.window.import.consent.import.removal.sharedset.some.of.what.they.brought.in = 它们导入的一部分内容可能会留下，因为你的 journal 先前已通过另一次导入收到这部分内容。它仍归那次导入。

journal.window.import.consent.import.removal.sharedset.some.of.what.they.brought.in.variant2 = 它们导入的一部分内容可能会留下，而且不会被抹掉，因为你的 journal 先前已通过另一次导入收到这部分内容。它仍归那次导入。

journal.window.import.consent.import.removal.sharedunknown.some.of.what.it.brought.in = 它导入的一部分内容可能会留下，因为你的 journal 先前已通过另一次导入收到这部分内容。它仍归那次导入。

journal.window.import.consent.import.removal.sharedunknown.some.of.what.it.brought.in.variant2 = 它导入的一部分内容可能会留下，而且不会被抹掉，因为你的 journal 先前已通过另一次导入收到这部分内容。它仍归那次导入。

journal.window.import.consent.import.removal.stays.activities.made.from.it.drop.it = 由这次导入生成的活动会立即去掉这次导入的内容，相关日期和周次的文稿也会从搜索结果中移除。接下来，你的 journal 会用你选择的思考方式，根据剩余内容重新撰写这些文稿。

journal.window.import.consent.import.removal.staysbody.activities.summaries.and.entities.made.from = 在你的 journal 的其他地方，由它生成的活动、摘要和实体不会被抹掉，而且仍可能提到它。

journal.window.import.consent.import.removal.staysbody.activities.summaries.and.entities.made.from.variant2 = 在你的 journal 的其他地方，由它生成的活动、摘要和实体会留在原地，而且仍可能提到它。

journal.window.import.consent.import.removal.staysbodymany.activities.summaries.and.entities.made.from = 在你的 journal 的其他地方，由它们生成的活动、摘要和实体不会被抹掉，而且仍可能提到它们。

journal.window.import.consent.import.removal.staysbodymany.activities.summaries.and.entities.made.from.variant2 = 在你的 journal 的其他地方，由它们生成的活动、摘要和实体会留在原地，而且仍可能提到它们。

journal.window.import.consent.import.removal.staysmany.activities.made.from.them.drop.them = 由这些导入生成的活动会立即去掉这些导入的内容，相关日期和周次的文稿也会从搜索结果中移除。接下来，你的 journal 会用你选择的思考方式，根据剩余内容重新撰写这些文稿。

journal.window.import.consent.import.removal.title.delete.this.import = 删除这次导入？

journal.window.import.consent.import.removal.title.erase.this.import.now = 立即抹掉这次导入？

journal.window.import.consent.import.removal.tooknothing.everything.it.brought.in.stays.and = 它导入的全部内容都会留下，而且不会被抹掉，因为你的 journal 先前已通过另一次导入收到这些内容。它们仍归那次导入。

journal.window.import.consent.import.removal.tooknothing.everything.it.brought.in.stays.because = 它导入的全部内容都会留下，因为你的 journal 先前已通过另一次导入收到这些内容。它们仍归那次导入。

journal.window.import.consent.removal.again.apple.health.erase = 每份 Apple Health 导出都留着你的全部历史，所以再次导入一份会把这次抹掉的内容带回来。

journal.window.import.consent.removal.again.apple.health.move = 每份 Apple Health 导出都留着你的全部历史，所以再次导入一份会把这次删除的内容带回来。

journal.window.import.consent.removal.again.oura.erase = Oura 同步会跳过这次抹掉的内容。重新请求同步这些内容原先涵盖的日期，就能把它们带回来。

journal.window.import.consent.removal.again.oura.move = Oura 同步会跳过这次删除的内容。重新请求同步这些内容原先涵盖的日期，就能把它们带回来。

journal.window.import.consent.removal.again.strava.erase = 再次导入一份 Strava 下载会把这次抹掉的体能训练带回来。

journal.window.import.consent.removal.again.strava.move = 再次导入一份 Strava 下载会把这次删除的体能训练带回来。

journal.window.import.consent.removal.multiple.erase = { $quantity ->
   *[other] 立即抹掉 { $import_count } 次导入？
    }

journal.window.import.consent.removal.multiple.move = { $quantity ->
   *[other] 删除 { $import_count } 次导入？
    }

journal.window.import.consent.removal.storage.total = 总大小：{ $storage }

journal.window.import.content.fallback.activity.numbered = 活动 { $number }

journal.window.import.content.fallback.audio = 音频导入

journal.window.import.content.fallback.conversation.numbered = 对话 { $number }

journal.window.import.content.fallback.conversation.segment = 对话段

journal.window.import.content.fallback.event.untitled = 无标题日程

journal.window.import.content.fallback.image = 图像导入

journal.window.import.content.fallback.note = 笔记

journal.window.import.content.month.heading.count = { $quantity ->
   *[other] { $year }年{ $month }，{ $count } 项
    }

journal.window.import.content.speaker.assistant = 助手

journal.window.import.content.speaker.human = 人

journal.window.import.content.speaker.unknown = 未知

journal.window.import.content.speaker.you = 你

journal.window.import.content.type.audio = 音频

journal.window.import.content.type.conversation = 聊天

journal.window.import.content.type.document = 文档

journal.window.import.content.type.event = 日程

journal.window.import.content.type.highlight.group = 高亮

journal.window.import.content.type.image = 图像

journal.window.import.content.type.note = 笔记

journal.window.import.content.type.pdf = pdf

journal.window.import.day.one.conflicts = 存在冲突版本的条目

journal.window.import.day.one.damaged = 无法读取的附件

journal.window.import.day.one.files = 你的 journal 无法读取这个 { $slot2 } 中的文件。重新导出一份 { $slot1 } 文件再试。

journal.window.import.day.one.future = 日期在今天之后的条目

journal.window.import.day.one.identity = 没有 { $slot1 } ID 的条目

journal.window.import.day.one.invalid = 你的 journal 无法读取这份导出中的条目。重新导出一份 { $slot1 } 文件再试。

journal.window.import.day.one.matched = 已在你的 journal 中的条目

journal.window.import.day.one.missing = 导出中缺失的附件

journal.window.import.day.one.removed = 你之前已移除的条目

journal.window.import.day.one.saved = 你的 journal 无法判断某条 { $slot1 } 条目保存在哪里。

journal.window.import.day.one.size = 这份导出太大，无法读取。改用小一点的 { $slot1 } 导出再试。

journal.window.import.day.one.unlinked = 没有对应条目的文件

journal.window.import.day.one.unplaced = 没有可用日期的条目

journal.window.import.day.one.unsupported = 格式不被你的 journal 支持的附件

journal.window.import.day.one.verify = 你的 journal 无法验证这份导出中的一个附件。

journal.window.import.day.one.version = 你的 journal 可以读取 1.0 格式版本的 { $slot1 } { $slot2 } 导出。

journal.window.import.daylio.added = { $count ->
   *[other] 已添加 { $count } 条。
    }

journal.window.import.daylio.choice.add = 将 { $sample } 作为单独条目添加

journal.window.import.daylio.choice.edit = 用这条 Daylio 条目更新 { $sample }

journal.window.import.daylio.choice.include = 导入 { $sample }

journal.window.import.daylio.choice.keep = 保留 journal 中已有的 { $sample } 条目

journal.window.import.daylio.choice.keep.on = 将此条目保留在 { $when }

journal.window.import.daylio.choice.move.to = 将此条目移到 { $when }

journal.window.import.daylio.choice.omit = 排除 { $sample }

journal.window.import.daylio.choice.replace = 将 { $sample } 移到这个预览所示的时间。

journal.window.import.daylio.conflict = 那些日期已更改。没有写入任何内容。

journal.window.import.daylio.days = { $count ->
   *[other] { $count } 天。
    }

journal.window.import.daylio.edited = { $count ->
   *[other] 已更新 { $count } 条。
    }

journal.window.import.daylio.fold.ask = { $when } 出现了两次。你指的是哪一次？

journal.window.import.daylio.fold.earlier = 较早的那一次

journal.window.import.daylio.fold.later = 较晚的那一次

journal.window.import.daylio.interrupted = 导入在完成前停止了。文件仍在这里，可以重试。

journal.window.import.daylio.kept = 原始文件留在你的 journal 中。

journal.window.import.daylio.moved = { $count ->
   *[other] 已移动 { $count } 条。
    }

journal.window.import.daylio.page = 页

journal.window.import.daylio.review.add = { $count ->
   *[other] 待添加 { $count } 条。
    }

journal.window.import.daylio.review.move = { $count ->
   *[other] 待移动 { $count } 条。
    }

journal.window.import.daylio.review.omit = { $count ->
   *[other] 待排除 { $count } 条。
    }

journal.window.import.daylio.review.update = { $count ->
   *[other] 待更新 { $count } 条。
    }

journal.window.import.daylio.row.date = 条目 { $record } 中的日期无法读取。

journal.window.import.daylio.row.fields = 条目 { $record } 的列数与 CSV 标题行不同。

journal.window.import.daylio.row.gap = 在所选时区中，夏令时调整跳过了条目 { $record } 里的时间。

journal.window.import.daylio.row.time = 条目 { $record } 中的时间无法读取。

journal.window.import.daylio.selection = 你有一项导入选择已不可用。检查你的选择后重试。

journal.window.import.daylio.skipped = { $count ->
   *[other] 已排除 { $count } 条。
    }

journal.window.import.daylio.stale = 此预览已与你的 journal 不再一致。重新检查这次导入。

journal.window.import.daylio.unchanged = 没有添加新条目。

journal.window.import.daylio.zone = 时区

journal.window.import.daylio.zone.unknown = 无法识别时区 { $zone }。

journal.window.import.detail.content.attendees = { $quantity ->
   *[other] { $count } 个参与者
    }

journal.window.import.detail.content.duration.minutes = { $minutes } 分钟

journal.window.import.detail.content.highlights = { $quantity ->
   *[other] { $count } 条高亮
    }

journal.window.import.detail.content.messages = { $quantity ->
   *[other] { $count } 条消息
    }

journal.window.import.detail.content.summary.count = { $quantity ->
   *[other] { $source_name }，{ $count } 项
    }

journal.window.import.detail.count.entities = { $quantity ->
   *[other] { $count } 个实体
    }

journal.window.import.detail.count.entries = { $quantity ->
   *[other] { $count } 个条目
    }

journal.window.import.detail.count.files = { $quantity ->
   *[other] { $count } 个文件
    }

journal.window.import.detail.duration.completed.day = { $quantity ->
   *[other] 用时 { $count } 天
    }

journal.window.import.detail.duration.completed.hour = { $quantity ->
   *[other] 用时 { $count } 小时
    }

journal.window.import.detail.duration.completed.minute = { $quantity ->
   *[other] 用时 { $count } 分钟
    }

journal.window.import.detail.duration.completed.short = 不到 1 分钟就完成了

journal.window.import.detail.duration.elapsed.day = { $quantity ->
   *[other] { $count } 天
    }

journal.window.import.detail.duration.elapsed.hour = { $quantity ->
   *[other] { $count } 小时
    }

journal.window.import.detail.duration.elapsed.minute = { $quantity ->
   *[other] { $count } 分钟
    }

journal.window.import.detail.duration.elapsed.short = 不到一分钟

journal.window.import.detail.heading.timestamp = 导入：{ $date } · { $clock_time }

journal.window.import.detail.merge.body.days.hidden = { $quantity ->
   *[other] 归档文件里有 { $count } 天的身体数据已隐藏，所以在这个 journal 里也已隐藏。
    }

journal.window.import.detail.merge.clock.hours = { $quantity ->
   *[other] { $count } 小时的 { $source } 可能会显示在错误的时间：它们的保存时区与这个 journal 为 { $source } 留着的时区不同。
    }

journal.window.import.detail.merge.clock.under.hour = 不到 1 小时的 { $source } 可能会显示在错误的时间：它的保存时区与这个 journal 为 { $source } 留着的时区不同。

journal.window.import.detail.merge.copied = { $quantity ->
   *[other] { $count } 项已复制
    }

journal.window.import.detail.merge.errored = { $quantity ->
   *[other] { $count } 项出错
    }

journal.window.import.detail.merge.links.left.out = { $quantity ->
   *[other] { $count } 个实体关联已排除
    }

journal.window.import.detail.merge.owner.collision = 这个 journal 属于 { $journal_owner }，导入的 journal 把 { $archive_owner } 标为拥有者。这个 journal 的拥有者没有改变；另一个人已作为普通实体被导入。

journal.window.import.detail.merge.owner.collision.staged = 这个 journal 属于 { $journal_owner }，导入的 journal 把 { $archive_owner } 标为拥有者。这个 journal 的拥有者没有改变；另一个人的详细信息已暂留，没有被添加。

journal.window.import.detail.merge.skipped = { $quantity ->
   *[other] { $count } 项已跳过
    }

journal.window.import.detail.merge.staged = { $quantity ->
       *[other] { $count } 个实体已暂留，未添加
    }

journal.window.import.detail.merge.staged.omitted = { $quantity ->
       *[other] 另有 { $count } 个暂留的实体
    }

journal.window.import.detail.preview.other.units = { $count } { $unit }

journal.window.import.detail.preview.pages.unavailable = { $quantity ->
   *[other] { $count } 页无法提取
    }

journal.window.import.detail.preview.recordings = { $recording_quantity ->
   *[other] { $day_quantity ->
       *[other] { $recordings } 段，跨 { $days } 天
    }
}

journal.window.import.detail.provenance.importer = { $source_type } 导入器

journal.window.import.detail.provenance.processed = 处理完成时间：{ $finished_at }

journal.window.import.drop.already.imported = 已在你的 journal 中。

journal.window.import.drop.analyzing = 正在检查 { $filename }…

journal.window.import.drop.aria = 拖放文件以导入

journal.window.import.drop.choose = 选择文件…

journal.window.import.drop.clear = 清除

journal.window.import.drop.confirm.cta = 确认详情

journal.window.import.drop.continue.cta = 继续使用 { $source }

journal.window.import.drop.error.generic = 无法读取这个文件。再试一次。

journal.window.import.drop.fallback = { $source } · { $filename }

journal.window.import.drop.heading = 将文件拖放到这里

journal.window.import.drop.open.existing = 打开已有导入

journal.window.import.drop.override.error = 无法切换导入器。再试一次。

journal.window.import.drop.override.label = 导入器不对？

journal.window.import.drop.override.saving = 正在切换导入器…

journal.window.import.drop.paste = 粘贴文本

journal.window.import.drop.recognized = 已识别 { $source } · { $filename }

journal.window.import.drop.review.cta = 导入前先检查

journal.window.import.drop.subtitle = Day One、Google Takeout、ChatGPT、PDF、音频或图像。你的 journal 会自动识别它是什么。

journal.window.import.drop.sync.prompt.ics.body = 你可以从 iphone、ipad 或 android 上的 solstone 应用持续导入日历日程，也可以只导入一次这个文件。

journal.window.import.drop.sync.prompt.ics.heading = 持续导入日历日程，还是只导入一次这个文件？

journal.window.import.drop.sync.prompt.ics.once = 仅导入一次这个文件

journal.window.import.drop.sync.prompt.ics.sync = 在来源中查看日历

journal.window.import.field.label.context = 上下文

journal.window.import.field.label.date = 日期

journal.window.import.field.label.keep.originals = 保留原始文件

journal.window.import.field.label.manifest.filename = 清单文件名

journal.window.import.field.label.source = 来源

journal.window.import.field.label.time.zone.in.recording.filenames = 录音文件名里的时区

journal.window.import.field.placeholder.e.g.paste.from.notes.app = 例如从笔记应用粘贴

journal.window.import.field.placeholder.e.g.rae.lunch.with.joe = 例如 rae 和 joe 吃午饭

journal.window.import.field.placeholder.e.g.weekly.planning = 例如每周计划

journal.window.import.field.placeholder.paste.text.here = 在这里粘贴文本…

journal.window.import.field.placeholder.search.items = 搜索项…

journal.window.import.guide.apple.health.line1 = 获取你的 { $slot1 } 导出

journal.window.import.guide.apple.health.line11 = 导入之前

journal.window.import.guide.apple.health.line13 = 这次导入会读取体能训练、睡眠、正念时长、心率和其他读数，步数和距离之类的每日合计，以及食物和症状之类的已保存的条目。导出里的其他内容都会被排除，摘要会写明它跳过的其他种类的记录。这些内容保存在你的 journal 文件夹里，所以这个文件夹复制到哪里，它们就到哪里，而且如果你使用加密备份，其中也会包含它们。导出本身在导入之后不会被保留。

journal.window.import.guide.apple.health.line15 = 再次导入同一份导出只会带回你删除的内容，更新的导出还会添加新内容。你在身体视图中隐藏过的日期会保持隐藏。

journal.window.import.guide.apple.health.line3.v2 = 在你的 iphone 上，打开**健康**应用

journal.window.import.guide.apple.health.line4.v2 = 轻点**摘要**，然后轻点右上角的头像或姓名首字母

journal.window.import.guide.apple.health.line5.v2 = 轻点**导出所有健康数据**，然后轻点**导出**。很长的历史可能要等一会儿，所以让应用保持打开，直到它完成

journal.window.import.guide.apple.health.line6 = 把 { $slot1 } 发送到你要用来上传的设备。用 { $slot2 } 发到 mac，或保存到“文件”再复制过来，两种都可以

journal.window.import.guide.apple.health.line7 = 在这里上传

journal.window.import.guide.apple.health.line9 = 如果导出几乎马上就完成，而且文件很小，那就是没有成功。重新导出一次。

journal.window.import.guide.apple.journal.line1 = 获取你的 { $slot1 } 导出

journal.window.import.guide.apple.journal.line11 = 再次导入同一份导出会跳过已经在这里的条目、照片和录音，较新的导出会添加新的或有变化的内容。导出文件本身不会在导入后保留。

journal.window.import.guide.apple.journal.line3.v2 = 在你的 iphone 或 ipad 上，打开**设置**，轻点 **App**，轻点**手记**，再轻点**导出所有手记**，然后将 { $slot1 } 文件夹保存到**文件**应用中。

journal.window.import.guide.apple.journal.line4.v2 = 在你的 mac 上，打开**手记**，选择**文件 > 导出**，并保存 { $slot1 } 文件夹。

journal.window.import.guide.apple.journal.line5 = 将 { $slot1 } 文件夹压缩为 .zip 以在此上传，或通过 iphone、ipad 或 mac 上的 solstone 应用导入该文件夹。

journal.window.import.guide.apple.journal.line7 = 导入前说明

journal.window.import.guide.apple.journal.line9 = 这项导入会读取你的条目、提示、心情、地点、体能训练卡片、照片和语音录音。语音录音会在后台转写。要包含 HEIC 照片，通过 iphone、ipad 或 mac 上的 solstone 应用导入该文件夹，应用会在照片进入你的 journal 前将其转为 JPEG。直接上传 .zip 会跳过 HEIC 照片，并告知你排除了多少张。

journal.window.import.guide.chatgpt.line1 = 导出你的 { $slot1 } 历史

journal.window.import.guide.chatgpt.line3 = 打开 [{ $slot1 }]({ $slot2 })

journal.window.import.guide.chatgpt.line4 = 点按左下角的头像图标

journal.window.import.guide.chatgpt.line5 = 选择 { $slot1 }

journal.window.import.guide.chatgpt.line6 = 前往 { $slot1 }

journal.window.import.guide.chatgpt.line7 = 点按 { $slot1 }

journal.window.import.guide.chatgpt.line8 = 你会收到一封带下载链接的电子邮件。这可能需要几分钟

journal.window.import.guide.chatgpt.line9 = 从电子邮件里下载 { $slot1 } 文件

journal.window.import.guide.claude.line1 = 导出你的 { $slot1 } 历史

journal.window.import.guide.claude.line3 = 打开 [{ $slot1 }]({ $slot2 })

journal.window.import.guide.claude.line4 = 点按左下角的头像图标

journal.window.import.guide.claude.line5 = 选择 { $slot1 }

journal.window.import.guide.claude.line6 = 在边栏里选择 { $slot1 }，然后滚动到 { $slot2 } 部分

journal.window.import.guide.claude.line7 = 点按 { $slot1 }

journal.window.import.guide.claude.line8 = 你会收到一封带下载链接的电子邮件

journal.window.import.guide.claude.line9 = 从电子邮件里下载 { $slot1 } 文件

journal.window.import.guide.day.one.copy = 保留原始文件会保存整个 { $slot1 }，包括所选日期范围之外的条目。

journal.window.import.guide.day.one.export = 在 { $slot1 } 中将 journal 导出为 { $slot2 }，并包含你想导入的媒体。保持导出文件为压缩包。

journal.window.import.guide.day.one.review = 你的 journal 检查完 { $slot1 } 后，选择一个日期范围，就能看到这次导入会更改多少天。

journal.window.import.guide.daylio.export = 在 { $slot1 } 中打开 { $slot2 }，进入 { $slot3 }，然后选择 { $slot4 }。

journal.window.import.guide.daylio.media = 照片和语音备忘留在 { $slot1 } 中。{ $slot2 } 只包含文本格式的条目。

journal.window.import.guide.daylio.share = 将该文件分享给 solstone 应用，或在这里选择它。

journal.window.import.guide.daylio.title = 获取你的 { $slot1 } 导出

journal.window.import.guide.facebook.download = 文件准备好后，{ $slot1 } 会通知你。尽快下载，因为链接会过期。

journal.window.import.guide.facebook.encrypted = 端到端加密的 { $slot1 } 聊天在另一份下载中。这里无法导入那个 { $slot2 }。

journal.window.import.guide.facebook.format = 格式选择 { $slot1 }，日期范围选择所有时间。它们可能预设为其他选项。

journal.window.import.guide.facebook.left = 你的 journal 会保留帖子和相册中照片的小尺寸副本；如果你愿意，也会保留聊天中照片的小尺寸副本。这项导入不包括视频、{ $slot1 } 语音消息或原尺寸照片。

journal.window.import.guide.facebook.open = 在 { $slot1 } 中打开设置，找到导出你的信息的选项。选择导出到你的设备。

journal.window.import.guide.facebook.several = 如果你收到不止一个 { $slot1 }，先从包含你的帖子或聊天的那个开始。开始导入前，你可以把只有照片和视频的那些添加进去。

journal.window.import.guide.facebook.sign.in = 导入后，你的 journal 不会保留这个 { $slot1 }。你下载的那份可能含有已保存的 { $slot2 } 登录信息，所以完成后把它删除。

journal.window.import.guide.gemini.line1 = 导出你的 { $slot1 } 历史

journal.window.import.guide.gemini.line10 = 准备好后下载 { $slot1 } 文件

journal.window.import.guide.gemini.line3 = 前往 [{ $slot1 }]({ $slot2 })

journal.window.import.guide.gemini.line4 = 点按 { $slot1 }

journal.window.import.guide.gemini.line5 = 向下滚动，只选择 { $slot1 }

journal.window.import.guide.gemini.line6 = 点按 { $slot1 }，然后取消选择除 { $slot2 } 以外的全部内容

journal.window.import.guide.gemini.line7 = 点按 { $slot1 }，然后向下滚动并点按 { $slot2 }

journal.window.import.guide.gemini.line8 = 选择 { $slot1 }，文件类型 { $slot2 }，以及你偏好的大小

journal.window.import.guide.gemini.line9 = 点按 { $slot1 }。这可能需要几分钟到几小时，取决于你的历史

journal.window.import.guide.ics.line1 = { $slot1 }

journal.window.import.guide.ics.line10 = 在边栏里选择要导出的日历

journal.window.import.guide.ics.line11 = 前往 { $slot1 }

journal.window.import.guide.ics.line12 = 保存 { $slot1 } 文件

journal.window.import.guide.ics.line13 = 在这里上传

journal.window.import.guide.ics.line15 = { $slot1 }

journal.window.import.guide.ics.line17 = 打开 [{ $slot1 } 日历]({ $slot2 })

journal.window.import.guide.ics.line18 = 前往 { $slot1 }

journal.window.import.guide.ics.line19 = 选择 { $slot1 }

journal.window.import.guide.ics.line20 = 在 { $slot1 } 下，选择日历并选择 { $slot2 }

journal.window.import.guide.ics.line21 = 点按 { $slot1 } 链接以下载

journal.window.import.guide.ics.line22 = 在这里上传 { $slot1 } 文件

journal.window.import.guide.ics.line3 = 打开 [{ $slot1 } 设置]({ $slot2 })

journal.window.import.guide.ics.line4 = 点按 { $slot1 }。这会下载一个 { $slot2 } 文件，里面是每个日历的 { $slot3 } 文件

journal.window.import.guide.ics.line5 = 在这里上传 { $slot1 } 文件

journal.window.import.guide.ics.line7 = { $slot1 }

journal.window.import.guide.ics.line9 = 在你的 Mac 上打开 { $slot1 } 应用

journal.window.import.guide.journal.archive.line1 = 移动 journal

journal.window.import.guide.journal.archive.line3 = 在要移动的 journal 上，打开它的导入页面。

journal.window.import.guide.journal.archive.line4 = 选择 { $slot1 }，然后选择 { $slot2 }。

journal.window.import.guide.journal.archive.line5 = 把下载的 { $slot1 } 带到这个 journal。

journal.window.import.guide.journal.archive.line6 = 在这里上传 { $slot1 }，选择 { $slot2 } 以检查其中包含哪些日期的内容，然后选择 { $slot3 } 来合并它。

journal.window.import.guide.journal.archive.line8 = 如果另一个 journal 在另一台电脑上，先从那个 journal 的导入页面下载它的 { $slot1 }，再在这里上传。

journal.window.import.guide.journal.archive.v2.heading = 合并另一个 journal 的导出

journal.window.import.guide.journal.archive.v2.intro = 合并会向这个 journal 添加内容，无法撤销这次合并。

journal.window.import.guide.journal.archive.v2.note = 这个 .zip 文件是你的 journal 的可读副本。合并完成后，从“下载”文件夹移除这个文件。

journal.window.import.guide.journal.archive.v2.step1 = 在另一个 journal 上打开导出，准备一份完整的 .zip 副本。

journal.window.import.guide.journal.archive.v2.step2 = 把那个 .zip 文件带到这台电脑，并在下方上传。

journal.window.import.guide.journal.archive.v2.step3 = 选择预览以检查它包含的内容，然后确认，把它合并到这个 journal。

journal.window.import.guide.linkedin.also = 这项导入还会导入你的文章、推荐信和职业档案，以及你发过消息的聊天。

journal.window.import.guide.linkedin.choose = 选择较大的数据归档，然后提交请求。较小的选项不包含你的帖子、评论和回应。

journal.window.import.guide.linkedin.discard = 导入后，你的 journal 不会保留这个 { $slot1 }。你下载的那份可能仍含有你的消息和账户详细信息，所以完成后把它删除。

journal.window.import.guide.linkedin.download = 收到那封电子邮件后，尽快下载 { $slot1 }。链接在 72 小时后失效。

journal.window.import.guide.linkedin.left = 它不会导入照片、视频或消息中发送的文件。

journal.window.import.guide.linkedin.open = 在电脑上打开 { $slot1 } 的数据隐私设置，找到获取你的数据副本的选项。

journal.window.import.guide.linkedin.wait = { $slot1 } 可能会在几分钟内发送一封电子邮件，并在最晚两天后再发送一封。等待第二封，其中包含全部内容。

journal.window.import.guide.mem.open = 在电脑上的 { $slot1 } 中打开设置，选择“{ $slot2 }”，然后选择“{ $slot3 }”。

journal.window.import.guide.mem.choose = 选择“{ $slot1 }”并开始导出。

journal.window.import.guide.mem.download = 准备好后，下载 { $slot1 } 并原样导入。不要解压。

journal.window.import.guide.mem.also = 每条笔记都会放在你在 { $slot1 } 中创建它的那一天，并带上所属合集的名称。它的图片也放在同一天。会议转录在笔记正文中，或在笔记链接的文本文件中时，会一并导入。

journal.window.import.guide.mem.left = 录音、PDF 和其他文件暂时还不能导入。要保留你的录音，请再导出一次并选中录音，然后保存好那个 { $slot1 }。

journal.window.import.guide.mem.discard = 导入后，你的 journal 会删除它的 { $slot1 } 副本。保留你下载的那份。{ $slot2 } 将于 2027年1月15日关闭，之后你无法再导出。

journal.window.import.guide.step.number = 步骤 { $step_number }

journal.window.import.guide.strava.line1 = 获取你的 { $slot1 } 下载

journal.window.import.guide.strava.line10 = 这份下载可能很大，因为它包含你的照片和其他内容。这次导入只打开其中的体能训练列表，{ $slot1 }。如果你不想上传其余部分，就解压它，只上传那个文件。

journal.window.import.guide.strava.line12 = 导入之前

journal.window.import.guide.strava.line14 = 这些体能训练保存在你的 journal 文件夹里，所以这个文件夹复制到哪里，它们就到哪里，而且如果你使用加密备份，其中也会包含它们。导入之后，你的 { $slot1 } 下载本身不会被保留。

journal.window.import.guide.strava.line3 = 在电脑上登录 strava.com。{ $slot1 } 只在网站上提供下载，不在应用里

journal.window.import.guide.strava.line4 = 把指针移到右上角你的名字上，然后选择 { $slot1 }

journal.window.import.guide.strava.line5 = 选择 { $slot1 }，然后选择 { $slot2 }（在 { $slot3 } 下）

journal.window.import.guide.strava.line6 = 选择 { $slot1 }

journal.window.import.guide.strava.line7 = { $slot1 } 会通过电子邮件发给你一个链接。这可能需要几小时。下载 { $slot2 } 文件

journal.window.import.guide.strava.line8 = 在这里上传

journal.window.import.handoff.busy = 应用仍在添加文件。过一会儿重试。

journal.window.import.handoff.cancelled = 未选择文件

journal.window.import.handoff.date = 选择一个日期，或留空，让你的 journal 来选择。

journal.window.import.handoff.delivered = { $name } 已送到你的 journal

journal.window.import.handoff.device = 来自 { $device }

journal.window.import.handoff.health.expiry = 在一小时内检查这份导出，赶在你的 journal 移除待处理副本之前。

journal.window.import.handoff.health.review = 检查 Apple Health 导入

journal.window.import.handoff.health.unavailable = 无法打开这份导出。重新选择它以检查。

journal.window.import.handoff.notebook = 笔记本名称（可选）

journal.window.import.handoff.origin.android = 来自用于 android 的 solstone 应用

journal.window.import.handoff.origin.browser = 来自你的浏览器

journal.window.import.handoff.origin.cli = 来自命令行

journal.window.import.handoff.origin.desktop = 来自一台电脑

journal.window.import.handoff.origin.ios = 来自用于 iphone 和 ipad 的 solstone 应用

journal.window.import.handoff.origin.linux = 来自用于 linux 的 solstone 应用

journal.window.import.handoff.origin.macos = 来自用于 mac 的 solstone 应用

journal.window.import.handoff.origin.mobile = 来自一台移动设备

journal.window.import.handoff.origin.windows = 来自用于 windows 的 solstone 应用

journal.window.import.handoff.refused = 应用无法添加这个文件。重试。

journal.window.import.handoff.sending = 正在发送 { $name }

journal.window.import.handoff.waiting = 等待发送 { $name }

journal.window.import.history.archive.left.out = { $quantity ->
   *[other] { $count } 个录音已排除
    }

journal.window.import.history.archive.processing = { $quantity ->
   *[other] { $count } 项等待处理
    }

journal.window.import.history.archive.rejected = { $quantity ->
   *[other] { $count } 个部分已拒绝
    }

journal.window.import.history.archive.remaining = { $quantity ->
   *[other] { $count } 项待保存
    }

journal.window.import.history.archive.saved = { $quantity ->
   *[other] { $count } 个部分已保存
    }

journal.window.import.history.archive.unavailable = { $quantity ->
   *[other] { $count } 项不可用
    }

journal.window.import.history.count.entries.unknown = { $import_quantity ->
   *[other] { $imports } 次导入，数量不可用。
}

journal.window.import.history.count.summary = { $import_quantity ->
   *[other] { $entry_quantity ->
       *[other] { $imports } 次导入，{ $entries } 个条目。
    }
}

journal.window.import.history.load.more.count = { $total_quantity ->
   *[other] { $shown_quantity ->
       *[other] 加载更多（已显示 { $shown_count } / { $total_count }）
    }
}

journal.window.import.history.stalled.import = 已停滞：10 分钟内没有更新。导入 ID：{ $import_id }。

journal.window.import.import.delete.copy.back.back = 返回

journal.window.import.import.delete.copy.bodyunknown.the.body.data.it.brought.in = 它导入的身体数据

journal.window.import.import.delete.copy.busy.this.is.already.being.moved.or = 这项内容正在移到回收站或被抹掉。等一分钟再重新加载查看。

journal.window.import.import.delete.copy.cancel.cancel = 取消

journal.window.import.import.delete.copy.delete.delete = 删除

journal.window.import.import.delete.copy.done.done = 完成

journal.window.import.import.delete.copy.eraseimporting.this.wasn.t.erased.because.it = 这项内容仍在导入，因此没有被抹掉。导入完成后重试。

journal.window.import.import.delete.copy.eraseother.this.wasn.t.erased.try.again = 这项内容未能抹掉。重试。

journal.window.import.import.delete.copy.hideday.a.day.you.hide.on.the = 在身体视图中隐藏的日期，再次导入或同步时仍会保持隐藏。

journal.window.import.import.delete.copy.importing.this.wasn.t.moved.because.it = 这项内容仍在导入，因此没有移到回收站。导入完成后重试。

journal.window.import.import.delete.copy.message.it.may.already.be.back.in = 它可能已经回到你的 journal 里了。重新加载以检查。

journal.window.import.import.delete.copy.message.it.may.already.be.erased.reload = 它可能已经被抹掉了。重新加载以检查。

journal.window.import.import.delete.copy.message.it.may.already.be.in.the = 它可能已经在回收站里了。重新加载以检查。

journal.window.import.import.delete.copy.message.it.s.back.in.your.journal = 它已回到你的 journal 里。

journal.window.import.import.delete.copy.message.it.s.in.the.trash.you = 它在回收站里。你可以从那里重试。

journal.window.import.import.delete.copy.message.it.s.still.in.the.trash = 它仍在回收站里。你可以从那里重试。

journal.window.import.import.delete.copy.message.it.s.still.in.your.journal = 它仍在你的 journal 里。

journal.window.import.import.delete.copy.message.they.may.already.be.back.in = 它们可能已经回到你的 journal 里了。重新加载以检查。

journal.window.import.import.delete.copy.message.they.may.already.be.erased.reload = 它们可能已经被抹掉了。重新加载以检查。

journal.window.import.import.delete.copy.message.they.may.already.be.in.the = 它们可能已经在回收站里了。重新加载以检查。

journal.window.import.import.delete.copy.message.they.re.back.in.your.journal = 它们已回到你的 journal 里。

journal.window.import.import.delete.copy.message.they.re.still.in.the.trash = 它们仍在回收站里。你可以从那里重试。

journal.window.import.import.delete.copy.oneunknown.any.of.its.segments.waiting.in = 这次导入中已单独移到回收站的内容段，也会随这次导入一起抹掉。

journal.window.import.import.delete.copy.opentrash.open.trash = 打开回收站

journal.window.import.import.delete.copy.originalunknown.any.original.file.it.kept = 它留着的任何原始文件

journal.window.import.import.delete.copy.other.this.wasn.t.moved.try.again = 这项内容未能移到回收站。重试。

journal.window.import.import.delete.copy.recover.recover = 恢复

journal.window.import.import.delete.copy.row.its.row.in.your.import.history = 导入历史中对应的记录

journal.window.import.import.delete.copy.segmentsunknown.the.segments.it.brought.in = 它导入的段

journal.window.import.import.delete.copy.select.select = 选择

journal.window.import.import.delete.copy.selectall.select.all = 全选

journal.window.import.import.delete.copy.title.couldn.t.erase.those = 无法抹掉那些导入

journal.window.import.import.delete.copy.title.couldn.t.move.that.to.the = 无法把它移到回收站

journal.window.import.import.delete.copy.title.couldn.t.move.those.to.the = 无法把它们移到回收站

journal.window.import.import.delete.copy.title.couldn.t.recover.those = 无法恢复那些导入

journal.window.import.import.delete.copy.title.moved.to.the.trash = 已移到回收站

journal.window.import.import.delete.copy.title.your.journal.didn.t.answer = 你的 journal 没有响应

journal.window.import.import.delete.copy.workoutsunknown.the.workouts.it.brought.in = 它导入的体能训练

journal.window.import.import.source.names.audio.archive.audio.archive = 音频存档

journal.window.import.import.source.names.audio.audio.folder = 音频文件夹

journal.window.import.import.source.names.document.document = 文档

journal.window.import.import.source.names.ics.calendar = 日历

journal.window.import.import.source.names.image.image = 图像

journal.window.import.import.source.names.journal.archive.journal = journal

journal.window.import.import.source.names.quick.quick.import = 快速导入

journal.window.import.import.source.names.recording.meeting.audio = 会议音频

journal.window.import.import.source.names.text.text = 文本

journal.window.import.import.view.choose.the.time.zone.in.the = 选择录音文件名里的时区，或输入清单文件名。

journal.window.import.import.view.could.not.read.the.archive.size = 无法读取归档文件的大小

journal.window.import.import.view.could.not.read.the.import.size = 无法读取导入的大小

journal.window.import.import.view.import.failed = 导入失败

journal.window.import.import.view.import.status.unavailable = 导入状态不可用

journal.window.import.import.view.import.unconfirmed = 导入未确认

journal.window.import.import.view.nothing.new = 没有新内容

journal.window.import.import.view.path.not.found = 找不到路径

journal.window.import.import.view.please.enter.the.path.to.your = 请输入你的文件夹路径。

journal.window.import.import.view.please.select.a.file.to.import = 请选择要导入的文件。

journal.window.import.import.view.recordings.saved = 导入已保存

journal.window.import.import.view.recordings.saved.processing.continues = 录音文件已保存；处理仍在继续

journal.window.import.import.view.validation.failed = 验证失败

journal.window.import.journal.archive.confirm.action = 合并到 journal

journal.window.import.journal.archive.confirm.body.days = { $days_quantity ->
   *[other] 会把 { $days } 天的内容、人员、分面和导入记录加入这个 journal。这次合并不能撤销，也不能作为一次导入移除，而且这个 journal 的设置、连接和备份保持原样。
    }

journal.window.import.journal.archive.confirm.body.generic = 会把按日保存的内容、人员、分面和导入记录加入这个 journal。这次合并不能撤销，也不能作为一次导入移除，而且这个 journal 的设置、连接和备份保持原样。

journal.window.import.journal.archive.confirm.cancel = 保持分开

journal.window.import.journal.archive.confirm.title = 把这份导出合并到你的 journal？

journal.window.import.journal.archive.start.merge = 开始合并

journal.window.import.keep.description = 从 Google Takeout 导出数据中导入你的 Google Keep 笔记、清单、附件和 Blogger 博客

journal.window.import.keep.guide = 在 Google Takeout 中选择 Keep、Blogger 或两者并导出为 ZIP。在这里选择该 ZIP 文件，检查将导入哪些内容。对于 Keep 笔记，你还可以选择是否保留附件的副本。

journal.window.import.keep.name = Google Takeout

journal.window.import.keep.pick = 选择你的 Google Takeout ZIP

journal.window.import.label.source.obsidian = { $slot1 }

journal.window.import.label.source.oura = { $slot1 }

journal.window.import.label.source.plaud = { $slot1 }

journal.window.import.link.label.back.to.imports = ← 返回导入

journal.window.import.link.label.back.to.sources = ← 返回来源

journal.window.import.link.label.browse.by.kind = 按种类浏览

journal.window.import.link.label.browse.what.was.imported = 浏览已导入的内容 →

journal.window.import.link.label.choose.a.source = 选择来源 →

journal.window.import.link.label.download.this.journal = 下载这个 journal

journal.window.import.link.label.import.another.source = 导入另一个来源

journal.window.import.link.label.open.export = 打开导出

journal.window.import.link.label.see.it.in.the.body.app = 在身体视图中查看 →

journal.window.import.link.label.see.when.your.devices.last.added.something = 查看你的设备上次添加内容的时间 →

journal.window.import.link.label.view.imported.content = 查看已导入的内容

journal.window.import.option.label.all.months = 全部月份

journal.window.import.option.label.all.sources = 所有来源

journal.window.import.option.label.choose.a.time.zone = 选择时区

journal.window.import.owner.desc.import.from.any.source.above = 从上面的任意来源导入。

journal.window.import.owner.heading.couldn.t.load.your.import.history = 无法加载你的导入历史

journal.window.import.owner.heading.no.imports.match.this.filter = 没有符合这个过滤器的导入

journal.window.import.owner.heading.no.imports.yet = 还没有导入

journal.window.import.owner.message.check.your.import.history.before.trying = 重试前先检查你的导入历史。

journal.window.import.owner.title.upload.interrupted = 上传已中断

journal.window.import.ox.detail.add.zip.adding = 正在添加那个 { $slot1 } 中的照片…

journal.window.import.ox.detail.add.zip.button = 添加另一个 { $slot1 }

journal.window.import.ox.detail.add.zip.done = 你已为此次导入添加了一个包含照片的 { $slot1 }。

journal.window.import.ox.detail.add.zip.hint = { $slot2 } 可能会把一次导出拆分成多个 { $slot1 }。开始导入前，请在这里添加其中只包含照片和视频的文件。

journal.window.import.ox.detail.back.to.imports = 返回导入

journal.window.import.ox.detail.checking = 正在检查 { $name } 里有什么…

journal.window.import.ox.detail.context.hint = 简短说明这是什么，以便以后更容易找到

journal.window.import.ox.detail.context.label = 上下文（可选）

journal.window.import.ox.detail.discard.body = 这会从你的 journal 移除尚未开始导入的文件。还没有导入任何内容。

journal.window.import.ox.detail.discard.button = 丢弃等待中的副本

journal.window.import.ox.detail.discard.cancel = 取消

journal.window.import.ox.detail.discard.confirm = 丢弃

journal.window.import.ox.detail.discard.title = 丢弃这个等待中的副本？

journal.window.import.ox.detail.expired.badge = 已过期

journal.window.import.ox.detail.expired.body = 这个等待中的副本过了一小时仍未开始，已被移除。

journal.window.import.ox.detail.expired.recovery = 如果你从 solstone 应用添加了它，在那里打开导入再次发送，或返回导入重新选择文件。

journal.window.import.ox.detail.expiry.note = 如果你离开时还没有开始，你的 journal 会在一小时后移除等待中的副本。

journal.window.import.ox.detail.facet.label = 这些应该归入哪个分面？

journal.window.import.ox.detail.found.heading = 你的 journal 找到的内容

journal.window.import.ox.detail.keep.originals.hint = 适用于这次导入以及以后同类的导入。关闭时，上传的副本在读取之后会从你的 journal 移除；更早的导入保持原样。

journal.window.import.ox.detail.no.facet = 无分面

journal.window.import.ox.detail.nothing.new = 这个文件没有新内容可导入。

journal.window.import.ox.detail.space.available = 大约需要 { $need } · 你的 journal 所在位置有 { $free } 可用

journal.window.import.ox.detail.space.insufficient = 你的 journal 所在位置没有足够的可用空间来导入。在那里腾出空间，然后重试。

journal.window.import.ox.detail.try.preview.again = 再次预览

journal.window.import.ox.discard.already.started = 导入已经开始或已处理

journal.window.import.ox.discard.import.active = 导入正在进行

journal.window.import.ox.discard.import.locked = 导入已锁定

journal.window.import.ox.discard.journal.busy = journal 正忙

journal.window.import.ox.discard.metadata.unverified = 无法验证导入元数据

journal.window.import.ox.discard.not.waiting = 导入不再等待开始

journal.window.import.ox.history.review.link = 检查并确认

journal.window.import.ox.status.ready.to.review = 可以检查了

journal.window.import.ox.tray.attention.badge = 需要处理

journal.window.import.ox.tray.attention.remove = 在 solstone 应用里打开“导入”以移除它。

journal.window.import.ox.tray.attention.retryable = 在 solstone 应用里打开“导入”以重试或移除。

journal.window.import.ox.tray.completed.summary = 已完成 · { $summary }

journal.window.import.ox.tray.heading = 来自这台设备

journal.window.import.ox.tray.in.journal = 在你的 journal 里

journal.window.import.ox.tray.in.journal.stage = 在你的 journal 里 · { $stage }

journal.window.import.ox.tray.review.action = 检查并确认

journal.window.import.ox.tray.review.detail = 已保存在你的 journal 里。预览并确认后即可开始。

journal.window.import.ox.tray.review.heading = 等待你检查

journal.window.import.ox.tray.sending.device = 正在从你的 { $device } 发送…

journal.window.import.ox.tray.sending.generic = 正在发送到你的 journal…

journal.window.import.ox.tray.view.import = 查看导入

journal.window.import.ox.tray.waiting = 在 solstone 应用里等待

journal.window.import.preview.apple.daily.totals = { $quantity ->
   *[other] { $count } 项每日合计
    }

journal.window.import.preview.apple.daily.totals.label = { $quantity ->
   *[other] 每日合计
    }

journal.window.import.preview.apple.left.out = { $quantity ->
   *[other] { $count } 种其他数据已排除，名称见摘要
    }

journal.window.import.preview.apple.logged = { $quantity ->
   *[other] { $count } 条已保存的条目
    }

journal.window.import.preview.apple.logged.label = { $quantity ->
   *[other] 已保存的条目
    }

journal.window.import.preview.apple.mindful = { $quantity ->
   *[other] { $count } 次正念练习
    }

journal.window.import.preview.apple.mindful.label = { $quantity ->
   *[other] 正念练习
    }

journal.window.import.preview.apple.move.listed = { $quantity ->
   *[other] 选是，最多可以把已列在活动视图上的 { $count } 条记录移到这次导入的分面
}

journal.window.import.preview.apple.nights = { $quantity ->
   *[other] { $count } 晚睡眠记录（根据各睡眠阶段整理）
    }

journal.window.import.preview.apple.nights.label = { $quantity ->
   *[other] 睡眠记录（根据各睡眠阶段整理）
    }

journal.window.import.preview.apple.readings = { $quantity ->
   *[other] { $count } 个读数
    }

journal.window.import.preview.apple.readings.label = { $quantity ->
   *[other] 读数
    }

journal.window.import.preview.apple.workouts = { $quantity ->
   *[other] { $count } 次体能训练
    }

journal.window.import.preview.apple.workouts.label = { $quantity ->
   *[other] 体能训练
    }

journal.window.import.preview.archive.days = { $quantity ->
   *[other] { $count } 天
    }

journal.window.import.preview.archive.left.out = { $quantity ->
   *[other] { $count } 项已排除
    }

journal.window.import.preview.archive.recording.bytes = { $quantity ->
   *[other] { $count } 字节的录音数据
    }

journal.window.import.preview.archive.saved = { $quantity ->
   *[other] { $count } 个音频部分已保存
    }

journal.window.import.preview.archive.source.files = { $quantity ->
   *[other] { $count } 个源文件
    }

journal.window.import.preview.date.range = { $first_date } 到 { $last_date }

journal.window.import.preview.skipped = { $quantity ->
   *[other] { $count } 项已跳过
    }

journal.window.import.preview.storage.available = 大约需要 { $needed } 可用空间，现有 { $free } 可用

journal.window.import.preview.workouts.move.listed = { $quantity ->
   *[other] 已列在活动视图上的 { $count } 次体能训练会从 { $sources } 移到这次导入的分面
}

journal.window.import.progress.archive.left.out = { $quantity ->
   *[other] { $count } 项已排除
    }

journal.window.import.progress.archive.processed = { $quantity ->
   *[other] { $count } 项已处理
    }

journal.window.import.progress.archive.processing = { $quantity ->
   *[other] { $count } 项等待处理
    }

journal.window.import.progress.archive.remaining = { $quantity ->
   *[other] { $count } 项仍待保存
    }

journal.window.import.progress.archive.saved = { $quantity ->
   *[other] { $count } 个音频部分已保存
    }

journal.window.import.progress.body.days = 第 { $days_done } 天，共 { $days_total } 天

journal.window.import.progress.completed.pages = { $quantity ->
   *[other] 已部分提取（{ $count } 页不可用）
    }

journal.window.import.progress.completed.time = 用时 { $elapsed_time }

journal.window.import.progress.count.entities = { $quantity ->
   *[other] { $count } 个实体
    }

journal.window.import.progress.count.entities.found = { $quantity ->
   *[other] 找到 { $count } 个实体
    }

journal.window.import.progress.count.entries = { $quantity ->
   *[other] { $count } 个条目
    }

journal.window.import.progress.date.end = 到 { $last_date }

journal.window.import.progress.date.start = 从 { $first_date }

journal.window.import.progress.items.ratio = { $total_quantity ->
   *[other] { $processed }/{ $total } 项
    }

journal.window.import.progress.reading.source = 正在读取 { $source }…

journal.window.import.progress.repeat.document = 导入另一个文档

journal.window.import.progress.repeat.image = 导入另一张图像

journal.window.import.progress.stage.saving = 正在保存…

journal.window.import.progress.thinking.held = { $quantity ->
   *[other] { $count } 项暂留 · { $health_link_start }在状态中检查{ $health_link_end }
}

journal.window.import.progress.thinking.held.status = { $quantity ->
   *[other] { $count } 项暂留 · { $health_link_start }在状态里检查{ $health_link_end }
    }

journal.window.import.progress.thinking.ready = { $total_quantity ->
   *[other] { $ready } / { $total } 段可以找到
    }

journal.window.import.progress.thinking.unreadable = { $quantity ->
   *[other] { $count } 项无法检查
    }

journal.window.import.progress.thinking.waiting = { $quantity ->
   *[other] { $count } 项等待中
    }

journal.window.import.progress.time.elapsed = 已用时 { $elapsed_time }

journal.window.import.progress.time.hours.minutes = { $hours } 小时 { $minutes } 分钟

journal.window.import.progress.time.minutes.seconds = { $minutes } 分钟 { $seconds } 秒

journal.window.import.progress.time.seconds = { $seconds } 秒

journal.window.import.progress.time.stage.total = { $stage_time }（合计 { $total_time }）

journal.window.import.removal.date.imported = 导入于{ $day }

journal.window.import.removal.items.body.day = { $day } 的身体数据

journal.window.import.removal.items.body.span = { $first_day } 到 { $last_day } 的身体数据

journal.window.import.removal.items.originals = { $quantity ->
   *[other] 它留着的 { $original_count } 个原始文件
    }

journal.window.import.removal.items.segment.day = { $quantity ->
   *[other] { $segment_count } 段，来自 { $day }
    }

journal.window.import.removal.items.segment.span = { $quantity ->
   *[other] { $segment_count } 段，从 { $first_day } 到 { $last_day }
    }

journal.window.import.removal.items.workout.day = { $quantity ->
   *[other] { $workout_count } 次体能训练，来自 { $day }
    }

journal.window.import.removal.items.workout.span = { $quantity ->
   *[other] { $workout_count } 次体能训练，从 { $first_day } 到 { $last_day }
    }

journal.window.import.removal.receipt.erased.import = 导入已从你的 journal 抹掉

journal.window.import.removal.receipt.erased.imports = { $quantity ->
   *[other] 已从你的 journal 抹掉 { $import_count } 次导入
    }

journal.window.import.removal.receipt.gone.more = { $quantity ->
   *[other] 另有 { $no_longer_listed } 项已不再列出。
    }

journal.window.import.removal.receipt.import.erase.failed = 未能抹掉那次导入

journal.window.import.removal.receipt.import.recover.failed = 未能恢复那次导入

journal.window.import.removal.receipt.marked = { $quantity ->
   *[other] { $marked_count } 项未能移动，已在下方标出。
    }

journal.window.import.removal.receipt.moved.imports = { $quantity ->
   *[other] 已把 { $import_count } 次导入移到回收站
    }

journal.window.import.removal.receipt.none.erased.note = { $quantity ->
   *[other] 在下方或回收站里找它们。
    }

journal.window.import.removal.receipt.none.gone = { $quantity ->
   *[other] 它们已不再列在这里。
    }

journal.window.import.removal.receipt.none.still = { $quantity ->
   *[other] { $still_listed } 项仍在你的 journal 里，已在下方标出。
    }

journal.window.import.removal.receipt.others.gone = { $quantity ->
   *[other] 其他的已不再列在这里。
    }

journal.window.import.removal.receipt.part.erased.note = { $quantity ->
   *[other] 其他的未能抹掉。在下方或回收站里找它们。
    }

journal.window.import.removal.receipt.part.recovered.note = { $quantity ->
   *[other] 其他的仍在回收站里。你可以从那里重试。
    }

journal.window.import.removal.receipt.partial.erase = { $quantity ->
   *[other] { $completed_quantity ->
       *[other] 已抹掉 { $completed_count } / { $import_count }
    }
    }

journal.window.import.removal.receipt.partial.move = { $quantity ->
   *[other] { $completed_quantity ->
       *[other] 已把 { $completed_count } / { $import_count } 移到回收站
    }
    }

journal.window.import.removal.receipt.partial.recover = { $quantity ->
   *[other] { $completed_quantity ->
       *[other] 已恢复 { $completed_count } / { $import_count }
    }
    }

journal.window.import.removal.receipt.recovered.import = 导入已恢复

journal.window.import.removal.receipt.recovered.imports = { $quantity ->
   *[other] 已恢复 { $import_count } 次导入
    }

journal.window.import.removal.receipt.still = { $quantity ->
   *[other] { $still_listed } 项未能移动，仍在你的 journal 里，已在下方标出。
    }

journal.window.import.removal.shared.erase = { $quantity ->
   *[other] 有 { $shared_days } 天的内容会保留其中一部分，不会抹掉：你的 journal 先前已通过另一次导入收到这部分内容，所以它仍归那次导入。
    }

journal.window.import.removal.shared.move = { $quantity ->
   *[other] 有 { $shared_days } 天的内容会保留其中一部分：你的 journal 先前已通过另一次导入收到这部分内容，所以它仍归那次导入。
    }

journal.window.import.removal.waiting.many.imports = { $quantity ->
   *[other] 来自这些导入、已单独移到回收站的 { $waiting_segments } 段内容，也会随这些导入一起抹掉。
    }

journal.window.import.removal.waiting.one.import = { $quantity ->
   *[other] 来自这次导入、已单独移到回收站的 { $waiting_segments } 段内容，也会随这次导入一起抹掉。
    }

journal.window.import.response.apple.insufficient.space = 这次导入大约需要{ $slot1 }{ $need }{ $slot2 }可用空间，而这块磁盘按系统报告有{ $slot3 }{ $free }{ $slot4 }可用空间。腾出大约{ $slot5 }{ $difference }，然后开始。

journal.window.import.response.apple.journal.heic.skipped = { $quantity ->
   *[other] 已排除 { $count } 张 HEIC 照片。通过 iphone、ipad 或 mac 上的 solstone 应用导入该文件夹即可包含 HEIC 照片。
}

journal.window.import.response.error.a.required.field.is.missing = 缺少必填字段。

journal.window.import.response.error.add.already.there = 那个 { $slot1 } 中的照片已经添加过了。

journal.window.import.response.error.add.encrypted.chats = 那个 { $slot1 } 是单独下载的文件，里面是你的加密聊天，目前还无法导入。

journal.window.import.response.error.add.holds.records = 那个 { $slot1 } 含有帖子、聊天或其他活动记录，因此必须单独导入。其中属于此次导入的照片无法添加。

journal.window.import.response.error.add.no.space = 运行你的 journal 的电脑没有足够的可用空间来添加那个 { $slot1 }。腾出一些空间，然后重新添加。

journal.window.import.response.error.add.none.wanted = 那个 { $slot1 } 中没有与你选择导入的帖子和聊天相关的照片。

journal.window.import.response.error.add.not.waiting = 没有添加那个 { $slot1 }，因为此次导入已在别处启动、放弃或更改。返回你的导入列表查看当前情况。

journal.window.import.response.error.add.several.folders = 那个 { $slot1 } 中包含多次下载的内容，因此没有添加任何内容。请按 { $slot2 } 提供的原样添加每个 { $slot1 }。

journal.window.import.response.error.add.too.large = 加上那个 { $slot1 }，这次要导入的数据量就太大了。在这里缩短日期范围后重新添加那个 { $slot1 }，或用现有内容开始导入。

journal.window.import.response.error.add.unreadable = 无法读取那个 { $slot1 } 或其中所需的照片。重新下载，然后在这里添加。

journal.window.import.response.error.could.not.read.progress = 无法读取导入进度

journal.window.import.response.error.one.of.those.values.couldn.t = 其中一个值无法使用。

journal.window.import.response.error.something.changed.so.choose.the.source = 有变化，所以重新选择来源。

journal.window.import.response.error.that.action.isn.t.available.in = 这个操作在当前状态下不可用。

journal.window.import.response.error.that.archive.couldn.t.be.previewed = 无法预览那个归档文件。

journal.window.import.response.error.that.delete.couldn.t.be.read = 无法读取删除请求，因此没有删除任何内容。

journal.window.import.response.error.that.file.is.too.large.to = 那个文件太大，无法导入。

journal.window.import.response.error.that.file.isn.t.available = 那个文件不可用。

journal.window.import.response.error.that.import.couldn.t.be.moved = 那次导入未能移动，所以没有删除任何内容。

journal.window.import.response.error.that.import.couldn.t.be.started = 那次导入无法开始，因为它已经存在。

journal.window.import.response.error.that.import.isn.t.in.your = 那次导入不在你的 journal 里。

journal.window.import.response.error.that.import.metadata.couldn.t.be = 那次导入的元数据未能更新。

journal.window.import.response.error.that.import.metadata.couldn.t.be.variant2 = 无法读取那次导入的元数据。

journal.window.import.response.error.that.imported.content.couldn.t.be = 无法读取那次导入的内容。

journal.window.import.response.error.the.import.could.not.be.prepared = 未能准备这次导入。

journal.window.import.response.error.there.are.no.files.to.bring = 没有可导入的文件。

journal.window.import.response.error.there.is.nothing.new.in.this = 这个来源里没有新内容可导入。

journal.window.import.response.error.there.s.nothing.to.browse.for = 这次导入没有可浏览的内容。

journal.window.import.response.error.this.export.is.over.gb.in = 这份导出超过 2 { $slot1 }。在 { $slot2 } 里重新导出，分成更小的部分。

journal.window.import.response.error.this.import.can.t.be.deleted = 这次导入不能在这里删除。

journal.window.import.response.error.this.import.has.already.started = 这次导入已经开始。

journal.window.import.response.error.this.import.or.its.source.wasn = 找不到这次导入或它的来源，所以重新选择来源。

journal.window.import.response.error.this.import.s.source.or.date = 这次导入的来源或日期无效。

journal.window.import.response.error.this.journal.couldn.t.be.exported = 未能导出这个 journal。

journal.window.import.response.error.this.looks.like.a.strava.download = 这看起来像一份 { $slot1 } 下载，所以你的 journal 没有留着它。使用 { $slot2 } 卡片，这样只会读取你的体能训练。

journal.window.import.response.error.your.journal.can.t.open.heic = 你的 journal 无法直接打开 { $slot1 } 或 { $slot2 } 照片。通过你的手机或电脑上的 solstone 应用添加它，或先把它转换成 { $slot3 }。

journal.window.import.response.error.your.journal.couldn.t.finish.that = 你的 journal 未能完成删除。重新加载以查看结果。

journal.window.import.response.error.your.journal.couldn.t.move.that = 你的 journal 未能将这项内容移到回收站，因此没有删除任何内容。

journal.window.import.response.error.your.journal.s.background.service.isn = 你的 journal 的后台服务没有运行。启动它，然后重试。

journal.window.import.response.evernote.count.attachment = { $quantity ->
   *[other] { $count } 个附件
    }

journal.window.import.response.evernote.count.note = { $quantity ->
   *[other] { $count } 条笔记
    }

journal.window.import.response.evernote.empty = 这份导出没有笔记。

journal.window.import.response.evernote.ended.empty = 这份导出提前结束。导入了 0 条笔记。

journal.window.import.response.evernote.finish.already.in.journal = 这些笔记已经在你的 journal 里。

journal.window.import.response.evernote.finish.attachments = { $quantity ->
   *[other] { $count } 个附件随它们一起导入。
    }

journal.window.import.response.evernote.finish.attachments.single.note = { $quantity ->
   *[other] { $count } 个附件随它一起导入。
    }

journal.window.import.response.evernote.finish.brought.in = { $quantity ->
   *[other] 导入了 { $count } 条笔记。
    }

journal.window.import.response.evernote.finish.brought.in.both = { $new_part } { $changed_part }

journal.window.import.response.evernote.finish.brought.in.changed = { $quantity ->
   *[other] 已导入 { $count } 条现有笔记的更改。
    }

journal.window.import.response.evernote.finish.dated.after.today = { $quantity ->
   *[other] 有 { $count } 条笔记的日期在今天之后，已被排除。
    }

journal.window.import.response.evernote.finish.ended.early = { $quantity ->
   *[other] 这份导出提前结束。导入了 { $count } 条笔记。
    }

journal.window.import.response.evernote.finish.no.date = { $quantity ->
   *[other] 有 { $count } 条笔记没有日期，已被排除。
    }

journal.window.import.response.evernote.notebook = 同名的笔记会留在一起。

journal.window.import.response.evernote.preview.dated = { $notes }，从 { $first } 到 { $last }。{ $attachments }。

journal.window.import.response.evernote.preview.encrypted = { $quantity ->
   *[other] 有 { $count } 条笔记含有加密部分，只有这些加密部分会跳过。
    }

journal.window.import.response.evernote.preview.undated = { $notes }。{ $attachments }。

journal.window.import.response.evernote.type = 这个文件不是 { $slot1 } 导出。

journal.window.import.response.originals.read = 未能加载这个选项。

journal.window.import.response.originals.unknown.source = 未知导入来源

journal.window.import.response.originals.write = 未能保存这个选项。重试。

journal.window.import.response.preview.apple.go.ahead = 保存 { $slot1 } 导出需要你的确认，所以没有导入其中的任何内容。{ $slot2 }{ $where }：{ $slot3 }{ $slot4 }

journal.window.import.response.preview.apple.other.records = { $slot1 } 记录

journal.window.import.response.preview.archive.other.files = 其他归档文件

journal.window.import.response.preview.embedded.body = { $slot1 } 导出和 { $slot2 } 数据要由电脑上的 journal 导入，所以没有导入任何内容。

journal.window.import.response.preview.force.day = 注意：这个文件的日期是{ $slot1 }{ $fileday }，上一次导入用的是{ $slot2 }{ $previous }。这次 { $slot3 } 导入将使用{ $slot4 }{ $planned }。不会移动现有的段。{ $slot5 }

journal.window.import.response.removal.set.failed = 你的 journal 无法把它移到回收站。

journal.window.import.response.removal.set.held = { $reason }。

journal.window.import.response.removal.set.not.allowed = 这次导入不能在这里删除。

journal.window.import.response.removal.set.unreadable = 这次导入有一部分未能读取，所以没有删除其中的任何内容

journal.window.import.scope.audio.video = 音频或视频

journal.window.import.scope.blog.export = 博客导出

journal.window.import.scope.calendar.file = 日历文件

journal.window.import.scope.desktop.export.zip = 导出 ZIP · 最好在电脑上

journal.window.import.scope.document.file = 文档

journal.window.import.scope.export.csv = 导出 CSV

journal.window.import.scope.export.zip = 导出 ZIP

journal.window.import.scope.export.zip.csv = 导出 ZIP 或 CSV

journal.window.import.scope.export.zip.json = 导出 ZIP 或 JSON

journal.window.import.scope.image.file = 图像

journal.window.import.scope.local.folder = 本地文件夹

journal.window.import.scope.notebook.file = 笔记本文件

journal.window.import.scope.paste.text = 粘贴文本

journal.window.import.section.heading.confirm.import.details = 确认导入详细信息

journal.window.import.section.heading.import.history = 导入历史

journal.window.import.section.heading.quick.import = 快速导入

journal.window.import.section.heading.sync.sources = 同步来源

journal.window.import.selection.additional = { $quantity ->
       *[other] 以及另外 { $additional_count } 项
    }

journal.window.import.selection.count = { $quantity ->
       *[other] 已选择 { $selected_count } 项
    }

journal.window.import.selection.file.name = 选择 { $file_name }

journal.window.import.source.apple.health.description = 从 { $slot1 } 导出导入你的体能训练、睡眠和读数

journal.window.import.source.apple.health.name = { $slot1 }

journal.window.import.source.apple.health.upload.prompt = 从你的 iphone 上的“健康”App 上传 export.zip

journal.window.import.source.apple.journal.description = 从 { $slot1 } 导出导入条目、照片和语音录音

journal.window.import.source.apple.journal.name = { $slot1 }

journal.window.import.source.apple.journal.upload.prompt = 从你的 iphone、ipad 或 mac 上传 { $slot1 }

journal.window.import.source.apple.notes.name = { $slot1 }

journal.window.import.source.audio.archive.description = 导入 { $slot1 } 录音文件，并带上原来的录制时间

journal.window.import.source.audio.archive.name = 音频存档

journal.window.import.source.audio.archive.upload.prompt = 粘贴你的录音文件夹的完整路径

journal.window.import.source.blog.description = 把旧博客里的文章和评论导入你的 journal

journal.window.import.source.blog.name = 旧博客

journal.window.import.source.blog.upload.prompt = 选择你的博客导出文件

journal.window.import.source.chatgpt.description = 从 { $slot1 } 导入你的对话历史

journal.window.import.source.chatgpt.name = { $slot1 }

journal.window.import.source.chatgpt.upload.prompt = 上传你的 { $slot1 } 导出 { $slot2 } 文件

journal.window.import.source.claude.description = 从 { $slot1 } 导入你的对话历史

journal.window.import.source.claude.name = { $slot1 }

journal.window.import.source.claude.upload.prompt = 上传你的 { $slot1 } 导出 { $slot2 } 文件

journal.window.import.source.day.one.description = 来自 { $slot1 } journal 的条目与附件

journal.window.import.source.day.one.name = { $slot1 }

journal.window.import.source.day.one.upload.prompt = 从 { $slot1 } { $slot2 } 导出中选择 { $slot3 } 文件

journal.window.import.source.daylio.choose = 选择你的 { $slot1 } { $slot2 } 文件

journal.window.import.source.daylio.description = 导入你在 { $slot1 } 中保存的心情、活动和笔记

journal.window.import.source.daylio.name = { $slot1 }

journal.window.import.source.document.description = 导入 { $slot1 } 文档

journal.window.import.source.document.name = 文档

journal.window.import.source.document.upload.prompt = 上传 { $slot1 } 文件

journal.window.import.source.evernote.description = 从 { $slot1 } 导出导入笔记

journal.window.import.source.evernote.name = { $slot1 }

journal.window.import.source.evernote.upload.prompt = 上传 { $slot1 } 导出

journal.window.import.source.facebook.description = 来自 { $slot1 } 导出的帖子、评论、活动和聊天

journal.window.import.source.facebook.name = { $slot1 }

journal.window.import.source.facebook.upload.prompt = 从你的 { $slot1 } 导出中选择 { $slot2 } 文件

journal.window.import.source.gemini.description = 从 Google { $slot1 } 导入你的活动历史

journal.window.import.source.gemini.name = { $slot1 }

journal.window.import.source.gemini.upload.prompt = 上传你的 { $slot1 } { $slot2 } 文件

journal.window.import.source.ics.description = 从 { $slot1 }、{ $slot2 } 或 { $slot3 } 导入日程

journal.window.import.source.ics.name = 日历

journal.window.import.source.ics.upload.prompt = 上传你的 { $slot1 } 文件或 { $slot2 } 导出

journal.window.import.source.image.description = 添加照片或截图，让模型描述其中的内容

journal.window.import.source.image.name = 图像

journal.window.import.source.image.upload.prompt = 上传图像（{ $slot1 }、{ $slot2 }、{ $slot3 }、{ $slot4 }）

journal.window.import.source.journal.archive.description = 从另一个 journal 导入完整的 journal 导出

journal.window.import.source.journal.archive.name = journal

journal.window.import.source.journal.archive.upload.prompt = 上传你的 journal 导出 { $slot1 } 文件

journal.window.import.source.linkedin.description = 来自 { $slot1 } 导出的帖子、评论、好友、活动和消息

journal.window.import.source.linkedin.name = { $slot1 }

journal.window.import.source.linkedin.upload.prompt = 从你的 { $slot2 } 导出中选择 { $slot1 } 文件

journal.window.import.source.mem.name = { $slot1 }

journal.window.import.source.mem.description = 来自 { $slot1 } 导出的笔记和图片

journal.window.import.source.mem.upload.prompt = 从你的 { $slot2 } 导出中选择 { $slot1 } 文件

journal.window.import.source.quick.description = 粘贴文本或拖放任意文件以快速导入

journal.window.import.source.quick.name = 快速导入

journal.window.import.source.quick.upload.prompt = 粘贴文本或拖放文件

journal.window.import.source.recording.description = 导入会议或对话的音频

journal.window.import.source.recording.name = 会议音频

journal.window.import.source.recording.upload.prompt = 上传音频、视频或图像文件

journal.window.import.source.strava.description = 从 { $slot1 } 下载文件中导入你的体能训练

journal.window.import.source.strava.name = { $slot1 }

journal.window.import.source.strava.upload.prompt = 上传你的 { $slot1 } 下载 { $slot2 }，或只上传其中的 { $slot3 }

journal.window.import.stage.names.audio.segmenting.splitting.audio = 正在拆分音频…

journal.window.import.stage.names.cleanup.finishing.up = 正在收尾…

journal.window.import.stage.names.detection.detecting.content.type = 正在检测内容类型…

journal.window.import.stage.names.entities.merging.entities = 正在合并实体…

journal.window.import.stage.names.execution.reading.the.import = 正在读取导入内容…

journal.window.import.stage.names.facets.merging.facets = 正在合并分面…

journal.window.import.stage.names.importing.reading.the.import = 正在读取导入内容…

journal.window.import.stage.names.imports.copying.prior.imports = 正在复制先前的导入…

journal.window.import.stage.names.indexing.building.search.index = 正在构建搜索索引…

journal.window.import.stage.names.initialization.preparing = 正在准备…

journal.window.import.stage.names.processing.processing.entries = 正在处理条目…

journal.window.import.stage.names.segmenting.preparing.segments = 正在准备段…

journal.window.import.stage.names.segments.merging.segments = 正在合并段…

journal.window.import.stage.names.transcribing.transcribing.audio = 正在转写音频…

journal.window.import.stage.names.transcription.transcribing.audio = 正在转写音频…

journal.window.import.stage.names.writing.writing.to.journal = 正在写入 journal…

journal.window.import.status.completed = 已完成

journal.window.import.status.conflict.already.imported = 你已经导入过这个文件。如果删除了其中一部分，从回收站恢复那一部分，或删除整个导入并再次导入这个文件。

journal.window.import.status.conflict.already.started = 这次导入已经开始。在你的导入里查看进度。

journal.window.import.status.conflict.changed = 这次导入已更改。刷新页面并重试。

journal.window.import.status.error.failed = 导入失败

journal.window.import.status.error.never.completed = 导入从未完成

journal.window.import.status.error.unavailable = 导入状态不可用

journal.window.import.status.error.unconfirmed = 未能确认这次导入已经完成。

journal.window.import.status.error.with.stage = { $error }（{ $stage }）

journal.window.import.status.failed = 失败

journal.window.import.status.pending = 等待中

journal.window.import.status.running = 正在运行

journal.window.import.status.stage.execution = 处理文件

journal.window.import.status.stage.finalization = 收尾

journal.window.import.status.stage.interrupted = 已中断

journal.window.import.status.stage.publication = 保存到你的 journal

journal.window.import.status.stage.storage = 检查已保存的状态

journal.window.import.status.stage.timeout = 已超时

journal.window.import.status.status.unavailable = 状态不可用

journal.window.import.status.stopped = 已停止

journal.window.import.status.text.any.supported.file = 任意受支持的文件

journal.window.import.status.text.failed = 失败

journal.window.import.status.text.paste.the.full.path.to.your = 粘贴你的文件夹的完整路径

journal.window.import.status.text.please.provide.a.file.or.paste = 请提供文件或粘贴文本

journal.window.import.status.text.select.a.file.to.import = 选择要导入的文件

journal.window.import.status.text.the.date.is.required.before.starting = 开始导入之前必须提供日期。

journal.window.import.status.text.unknown.error = 未知错误

journal.window.import.status.text.validation.failed = 验证失败

journal.window.import.status.unconfirmed = 未确认

journal.window.import.strings.activities.activities = 活动

journal.window.import.strings.artifact.paths.artifact.paths = 产物路径

journal.window.import.strings.body.didnt.start.didn.t.start = 未能开始

journal.window.import.strings.body.failed.not.brought.in = 未导入

journal.window.import.strings.body.partly.saved.partly.saved = 部分已保存

journal.window.import.strings.body.stopped.stopped = 已停止

journal.window.import.strings.check.status.check.status = 检查状态

journal.window.import.strings.checking.status.checking.status = 正在检查状态…

journal.window.import.strings.collision.title.owner.identity.differs.between.journals = 不同 journal 之间的拥有者身份不一致

journal.window.import.strings.completed.at.completed.at = 完成时间

journal.window.import.strings.completed.completed = 已完成

journal.window.import.strings.created.files.created.files = 已创建的文件

journal.window.import.strings.date.range.date.range = 日期范围

journal.window.import.strings.date.source.date.source = 日期来源

journal.window.import.strings.date.source.fallback.import.time.no.date.in.photo = 导入时间（照片里没有日期）

journal.window.import.strings.date.source.owner.chosen.by.you = 由你选择

journal.window.import.strings.date.source.photo.from.photo = 来自照片

journal.window.import.strings.decisions.decisions = 决定

journal.window.import.strings.delete.import.delete.this.import = 删除这次导入

journal.window.import.strings.detected.time.detected.time = 检测到的时间

journal.window.import.strings.drawer.unavailable.drawer.renderer.unavailable = 详情面板不可用

journal.window.import.strings.entities.entities = 实体

journal.window.import.strings.entries.entries = 条目

journal.window.import.strings.error.error = 错误

journal.window.import.strings.facets.facets = 分面

journal.window.import.strings.failed.at.failed.at = 失败时间

journal.window.import.strings.failed.failed = 失败

journal.window.import.strings.failed.line.failed.while.processing = 处理过程中失败

journal.window.import.strings.failed.stage.failed.stage = 失败阶段

journal.window.import.strings.file.file = 文件

journal.window.import.strings.file.size.file.size = 文件大小

journal.window.import.strings.files.created.files.created = 已创建的文件

journal.window.import.strings.files.files = 文件

journal.window.import.strings.has.gaps.contains.gaps = 包含缺失的段

journal.window.import.strings.image.description.gap.detail.image.saved.without.visual.description = 图像已保存，但没有视觉描述

journal.window.import.strings.import.time.import.time = 导入时间

journal.window.import.strings.imports.imports = 导入

journal.window.import.strings.merge.highlights.merge.highlights = 合并要点

journal.window.import.strings.merge.summary.merge.summary = 合并摘要

journal.window.import.strings.mime.type.mime.type = MIME 类型

journal.window.import.strings.not.started.not.started = 未开始

journal.window.import.strings.nothing.to.import.nothing.to.import = 没有可导入的内容

journal.window.import.strings.original.file.original.file = 原始文件

journal.window.import.strings.pending.pending = 等待中

journal.window.import.strings.photo.fallback.notice.no.date.in.photo.placed.at = 照片里没有日期 · 按导入时间放置

journal.window.import.strings.preparing.preview.preparing.preview = 正在准备预览…

journal.window.import.strings.preview.failed.couldn.t.prepare.a.preview.try = 未能准备预览。重试。

journal.window.import.strings.preview.import.preview.import = 预览导入

journal.window.import.strings.processing.facts.processing.facts = 处理信息

journal.window.import.strings.processing.processing = 正在处理…

journal.window.import.strings.profile.link.review.profile.settings = 检查资料设置

journal.window.import.strings.raw.payload.raw.payload = 原始载荷

journal.window.import.strings.running.running = 正在运行

journal.window.import.strings.saved.saved = 已保存

journal.window.import.strings.segments.segments = 段

journal.window.import.strings.setting.setting = 情境

journal.window.import.strings.source.source = 来源

journal.window.import.strings.staged.entities.staged.entities = 暂留、未添加的实体

journal.window.import.strings.staging.staging = 暂存

journal.window.import.strings.start.import.start.import = 开始导入

journal.window.import.strings.start.unconfirmed.couldn.t.confirm.whether.the.import = 未能确认导入是否已开始。在做其他操作之前先检查状态。

journal.window.import.strings.start.unknown.detail.this.file.is.saved.but.its = 这个文件已保存，但其历史未确认导入是否已开始。

journal.window.import.strings.start.unknown.start.status.unknown = 开始状态未知

journal.window.import.strings.starting.starting = 正在启动…

journal.window.import.strings.status.failed.couldn.t.load.the.import.s = 未能加载这次导入的状态。再次检查。

journal.window.import.strings.status.unavailable.import.status.unavailable = 导入状态不可用

journal.window.import.strings.summary.errors.summary.errors = 摘要中的错误

journal.window.import.strings.target.day.target.day = 目标日期

journal.window.import.strings.unavailable.pages.unavailable.pages = 页面不可用

journal.window.import.strings.unconfirmed.explanation.this.import.couldn.t.be.confirmed = 未能确认这次导入已经完成。

journal.window.import.strings.unconfirmed.import.unconfirmed = 导入未确认

journal.window.import.strings.untimed.transcript = 这个文件里没有找到各轮发言的时间，所以它按导入的开始时间归为一段，每一行都按原文保留。如果你的转写用 journal 还不能读取的方式标记时间，{ $ask_start }联系我们添加支持{ $ask_end }。

journal.window.import.strings.upload.facts.upload.facts = 上传信息

journal.window.import.strings.uploaded.at.uploaded.at = 上传时间

journal.window.import.strings.view.day.view.that.day = 查看那一天

journal.window.import.switcher.lede = 你选择导入的文件和导出。

journal.window.import.switcher.review.sr = （{ $count } 项可以检查了）

journal.window.import.transfer.action.cancel = 取消

journal.window.import.transfer.browser.note = 在它完成之前，保持这个页面打开。如果它停止了，在这个浏览器里再次选择同一个文件，就会从停下的地方继续。

journal.window.import.transfer.checking = { $filename } · 正在检查完整文件

journal.window.import.transfer.detail.progress = { $filename } · { $sent } / { $total }（{ $percent }%）

journal.window.import.transfer.discard.action = 丢弃上传

journal.window.import.transfer.discard.body.device = 这会丢弃已上传到你的 journal 的 { $sent } 数据，因此你需要重新开始上传。你的 { $device } 上不会有任何更改。

journal.window.import.transfer.discard.body.empty = 这会停止这次上传，因此你需要重新开始。你的设备上不会有任何更改。

journal.window.import.transfer.discard.body.generic = 这会丢弃已上传到你的 journal 的 { $sent } 数据，因此你需要重新开始上传。你的设备上不会有任何更改。

journal.window.import.transfer.discard.keep.paused = 保留已暂停的上传

journal.window.import.transfer.discard.keep.uploading = 继续上传

journal.window.import.transfer.discard.title = 丢弃这次上传？

journal.window.import.transfer.error.expired = 这次未完成的导入已不再处于打开状态。重试以重新开始。

journal.window.import.transfer.error.integrity = 文件没有完整送达。再发送一次。

journal.window.import.transfer.error.no.space = 现在没有足够空间存放这个 { $total } 的文件。在你的 journal 所在的位置腾出空间，或取消未完成的导入，然后重试。

journal.window.import.transfer.paused.device.detail = { $filename } · { $sent } / { $total } · 从你的 { $device } 继续发送时会从这里继续

journal.window.import.transfer.paused.device.heading = 已暂停 · 来自你的 { $device }

journal.window.import.transfer.paused.generic.detail = { $filename } · { $sent } / { $total } · 继续发送时会从这里继续

journal.window.import.transfer.paused.generic.heading = 已暂停 · 来自已配对的设备

journal.window.import.transfer.paused.other.browser.detail = { $filename } · { $sent } / { $total } · 在那个浏览器里再次选择同一个文件，即可从这里继续

journal.window.import.transfer.paused.other.browser.heading = 已暂停 · 来自浏览器

journal.window.import.transfer.paused.retrying.detail = { $filename } · { $sent } / { $total } · 这个页面保持打开时会继续尝试

journal.window.import.transfer.paused.this.browser.detail = { $filename } · { $sent } / { $total } · 在这个浏览器里再次选择同一个文件，即可从这里继续

journal.window.import.transfer.paused.this.browser.heading = 已暂停 · 来自这个浏览器

journal.window.import.transfer.receiving.browser = 正在从浏览器接收

journal.window.import.transfer.receiving.device = 正在从你的 { $device } 接收

journal.window.import.transfer.receiving.generic = 正在从已配对的设备接收

journal.window.import.transfer.sending.this.browser = 正在从这个浏览器发送

journal.window.import.unit.record = 条

journal.window.import.unit.records = 条

journal.window.import.upload.accepted.formats = 接受 { $formats }

journal.window.import.upload.duplicate.running = 这次导入已在进行中。

journal.window.import.upload.duplicate.running.named = 这次导入已在进行中，标识为 { $import_id }。

journal.window.import.upload.duplicate.saved = 这个文件已暂存。

journal.window.import.upload.duplicate.saved.named = 这个文件已暂存，标识为 { $import_id }。

journal.window.import.upload.saved.named = { $name }：已保存

journal.window.import.upload.saved.setup.unconfirmed = { $name }：已保存，但未能确认导入是否已准备好。再次选择它之前，先检查你的导入。

journal.window.import.visible.text.a.short.note.about.what.this = 简短说明这是什么，以便以后更容易找到

journal.window.import.visible.text.checking.import = 正在检查导入…

journal.window.import.visible.text.completed = 已完成

journal.window.import.visible.text.configure.and.start = 选项

journal.window.import.visible.text.contains.gaps = 包含缺失的段

journal.window.import.visible.text.content = 内容

journal.window.import.visible.text.couldn.t.check.status.reload.to = 未能检查状态。重新加载以重试。

journal.window.import.visible.text.couldn.t.load.import.details = 未能加载导入详细信息。

journal.window.import.visible.text.couldn.t.load.more.imports = 未能加载更多导入。

journal.window.import.visible.text.couldn.t.load.this.choice.reopen = 未能加载这个选项。重新打开这次导入以重试。

journal.window.import.visible.text.couldn.t.save.this.choice.try = 未能保存这个选项。重试。

journal.window.import.visible.text.date.range = 日期范围：

journal.window.import.visible.text.drop.a.file.here.or.choose = 拖放文件到这里，或选择文件

journal.window.import.visible.text.duration = 用时：

journal.window.import.visible.text.entities.seeded = 已写入实体：

journal.window.import.visible.text.entries.written = 已写入条目：

journal.window.import.visible.text.error = 错误：

journal.window.import.visible.text.error.loading.content = 加载内容出错

journal.window.import.visible.text.error.loading.content.variant2 = 加载内容出错

journal.window.import.visible.text.folder.saved.but.import.setup.could = 文件夹已保存，但未能确认导入是否已准备好。再次选择它之前，先检查你的导入。

journal.window.import.visible.text.import.id = 导入 ID：

journal.window.import.visible.text.leave.this.empty.to.use.recording = 留空则使用录音文件名。清单和它的录音文件必须一起放在所选文件夹里。清单可以指定自己的时间。

journal.window.import.visible.text.loading = 正在加载…

journal.window.import.visible.text.loading.content = 正在加载内容…

journal.window.import.visible.text.loading.imports = 正在加载导入…

journal.window.import.visible.text.no.content.available = 没有可用内容

journal.window.import.visible.text.no.creation.date.was.found.in = 这个文件里没有找到创建日期。选择它的日期，或保留上传日期。

journal.window.import.visible.text.no.items.found = 未找到任何项

journal.window.import.visible.text.optional = （可选）

journal.window.import.visible.text.original.saved.description.unavailable = 已保存原始内容（描述不可用）

journal.window.import.visible.text.overview = 概览

journal.window.import.visible.text.overview.unavailable = 概览不可用

journal.window.import.visible.text.paste.text.or.drop.a.file = 粘贴文本或拖放文件。写入前你会确认日期。

journal.window.import.visible.text.preparing.preview = 正在准备预览…

journal.window.import.visible.text.preview.import = 预览导入

journal.window.import.visible.text.preview.then.merge.your.archive = 先预览，再合并你的归档文件

journal.window.import.visible.text.preview.your.recordings = 预览你的录音

journal.window.import.visible.text.progress = 进度

journal.window.import.visible.text.ready.to.sync.recordings.into.your = 已准备好把录音同步到你的 journal。

journal.window.import.visible.text.saving.folder.this.can.take.a = 正在保存文件夹… 文件夹很大时可能需要一段时间。

journal.window.import.visible.text.select.this.tab.to.browse.imported = 选择这个标签页以浏览已导入的内容

journal.window.import.visible.text.stalled = 已停滞

journal.window.import.visible.text.stalled.no.updates.in.minutes = 已停滞：10 分钟内没有更新。

journal.window.import.visible.text.start.import = 开始导入

journal.window.import.visible.text.starting = 正在启动

journal.window.import.visible.text.status.unavailable = 状态不可用

journal.window.import.visible.text.still.working = 仍在进行…

journal.window.import.visible.text.the.zip.includes.your.settings.and = 这个 ZIP 包含你的设置和凭据。处理日志、可重建的索引和缓存、锁文件和临时文件不包括在内。合并会保留接收方 journal 的设置和连接。

journal.window.import.visible.text.this.import.could.not.be.confirmed = 这次导入无法确认。再次选择它之前，先检查你的导入。

journal.window.import.visible.text.this.import.couldn.t.be.confirmed = 未能确认这次导入已经完成。

journal.window.import.visible.text.this.pdf.uses.its.own.dates = 这个 { $slot1 } 使用自己的日期。你可以为这个文件选择一个日期。

journal.window.import.visible.text.to.take.a.copy.out.of.this.journal = 要从这个 journal 取出一份副本，在导出页准备。

journal.window.import.visible.text.turn.this.on.if.you.want = 适用于这次导入以及以后同类的导入。关闭时，上传的副本在读取之后会从你的 journal 移除；更早的导入保持原样。

journal.window.import.visible.text.unconfirmed = 未确认

journal.window.import.visible.text.unknown.import.source = 未知导入来源

journal.window.import.visible.text.upload.your.file = 上传你的文件

journal.window.import.visible.text.uploading.your.file.keep.this.page = 正在上传你的文件… 完成前保持这个页面打开。

journal.window.import.visible.text.validate = 验证

journal.window.import.visible.text.validating = 正在验证

journal.window.import.waiting.heading = 等待你检查

journal.window.import.waiting.review = 检查

journal.window.import.window.explanation.could.not.preview.this.import = 无法预览这次导入

journal.window.import.window.explanation.failed.to.save.import = 保存导入失败

journal.window.import.window.explanation.failed.to.save.import.settings = 保存导入设置失败

journal.window.import.window.explanation.failed.to.start.import = 开始导入失败

journal.window.import.window.explanation.malformed.import.history.response = 导入历史响应格式错误

journal.window.import.window.explanation.stalled.no.updates.in.minutes = 已停滞：10 分钟内没有更新

journal.window.import.window.explanation.thinking.progress.is.unavailable = 思考进度不可用

journal.window.ingest.notice.app.newer = 它的 solstone 应用比你的 journal 新。更新你的 journal。

journal.window.ingest.notice.app.older = 它的 solstone 应用对你的 journal 来说太旧。更新它上面的 solstone 应用。

journal.window.ingest.notice.cleared.named = 你的 journal 又在接收来自 { $device_name } 的上传

journal.window.ingest.notice.cleared.unnamed = 你的 journal 又在接收来自你的其中一台设备的上传

journal.window.ingest.notice.raised.named = 你的 journal 正在拒绝来自 { $device_name } 的上传

journal.window.ingest.notice.raised.unnamed = 你的 journal 正在拒绝来自你的其中一台设备的上传

journal.window.ingest.notice.tmux.newer = 它上面的 solstone for tmux 比你的 journal 新。更新你的 journal。

journal.window.ingest.notice.tmux.older = 它上面的 solstone for tmux 对你的 journal 来说太旧。更新 solstone for tmux。

journal.window.link.absent = 它不在你的 journal 里。

journal.window.link.back = ← 返回

journal.window.link.heading = 无法打开这个来源

journal.window.link.invalid = 你的 journal 不会打开这个链接。

journal.window.link.open.journal = 打开你的 journal

journal.window.link.read.error = 你的 journal 无法检查这个来源。

journal.window.link.try.again = 重试

journal.window.link.unsupported = 你的 journal 无法显示这种来源。

journal.window.link.wrong.journal.detail = 它可能是给另一个 journal 的，或者链接可能已经变了。

journal.window.link.wrong.journal.heading = 这个链接无法在这里打开。

journal.window.stored.attachment.entry.numbered.audio = { $title }（录音 { $index }）

journal.window.stored.attachment.entry.numbered.pdf = { $title }（PDF { $index }）

journal.window.stored.attachment.entry.numbered.video = { $title }（视频 { $index }）

journal.window.stored.body.summary.activities.no.facet = { $quantity ->
   *[other] 其中 { $count } 项体能训练、夜间睡眠或正念练习未列在活动视图上，因为你的 journal 的这些部分没有分面。
}

journal.window.stored.body.summary.activities.refreshed = { $quantity ->
   *[other] 其中 { $count } 项体能训练、夜间睡眠和正念练习在这次导入中更改了时间或类型，现在按更新后的时间或类型显示。
}

journal.window.stored.body.summary.activities.refused = 有些体能训练、夜间睡眠或正念练习无法显示在 { $facets } 下。下次导入会重试。

journal.window.stored.body.summary.activities.shown = { $quantity ->
   *[other] 其中 { $count } 项体能训练、夜间睡眠和正念练习现在显示在各自的日期上。
}

journal.window.stored.body.summary.counts.base = { $written } 已写入，{ $unchanged } 未更改，{ $unreadable } 无法读取并保持原样。

journal.window.stored.body.summary.counts.stayed = { $written } 已写入，{ $unchanged } 未更改，{ $stayed_deleted } 仍为已删除，{ $unreadable } 无法读取并保持原样。

journal.window.stored.body.summary.deferred = { $quantity ->
   *[other] { $source } 把 { $count } 个条目改到了午夜前后的另一天；你的 journal 保留最初保存的那些时间。
}

journal.window.stored.body.summary.earlier.waiting = { $quantity ->
   *[other] 更早的 { $count } 项 Strava 体能训练还无法更新，因此在更新完成前，它们可能与这次导入新增的内容并排显示两次。
}

journal.window.stored.body.summary.entries.stayed.deleted = { $quantity ->
   *[other] 未添加 { $count } 个条目，因为你删除了它们所属的 journal 部分。
}

journal.window.stored.body.summary.facet.chosen = 新条目归入 { $facet } 分面。

journal.window.stored.body.summary.facet.none = 这次导入没有选择分面。没有分面的条目，能读取你整个 journal 的智能体可以读取，仅限所选分面的智能体则不能。

journal.window.stored.body.summary.facets.another = 另一个分面

journal.window.stored.body.summary.facets.earlier.only = 更早的一次归档

journal.window.stored.body.summary.facets.many = 你的 { $rest } 和 { $last } 分面

journal.window.stored.body.summary.facets.one = 你的 { $facet } 分面

journal.window.stored.body.summary.facets.with.earlier = { $named } 和更早的一次归档

journal.window.stored.body.summary.heading = # { $source } 导入

journal.window.stored.body.summary.held.back.reading = { $quantity ->
   *[other] 未添加 { $count } 项读数，因为无法读取它们所属的 journal 部分。
}

journal.window.stored.body.summary.hole.converging = - { $endpoint }，{ $place }：此后在 Oura 中已有更改，journal 尚未把它移到新的时间；再次请求这一天的导入会完成这次移动

journal.window.stored.body.summary.hole.deferred = - { $endpoint }，{ $place }：Oura 把此项改到了午夜前后的另一天；你的 journal 保留最初保存的时间

journal.window.stored.body.summary.hole.held.back = - { $endpoint }，{ $place }：尚未添加：它可能已经在无法读取的 journal 部分里；再次请求这一天的导入会重试

journal.window.stored.body.summary.hole.moved.far = - { $endpoint }，{ $place }：Oura 把此项移动了超过一天；你的 journal 把它留在最初保存的位置

journal.window.stored.body.summary.hole.record.refused = - { $endpoint }，{ $place }：无法在它的那一天显示；再次请求这一天的导入会重试

journal.window.stored.body.summary.hole.unreadable = - { $endpoint }，{ $place }：无法读取它所属的 journal 部分；再次请求这一天的导入会重试

journal.window.stored.body.summary.joined.hidden = { $quantity ->
   *[other] { $count } 条记录并入了你已隐藏的体能训练，因此它们也被隐藏。
}

journal.window.stored.body.summary.kept.facet = { $quantity ->
   *[other] 你的 journal 有 { $count } 个部分已经带有更早一次导入的分面，因此这次导入新增的内容在该分面下也可以读取。
}

journal.window.stored.body.summary.kept.unfiled = 一些更早的条目仍然没有分面。只有能读取你整个 journal 的智能体才能读取它们。

journal.window.stored.body.summary.listed.moved = { $quantity ->
   *[other] 已列在活动视图上的 { $count } 条记录从 { $facets } 移到了这次导入的分面。
}

journal.window.stored.body.summary.listed.over.none.none.shown = { $quantity ->
   *[other] 已列出的都没有移动：本来会有 { $count } 条记录移动，而没有向你展示任何一条。
}

journal.window.stored.body.summary.listed.over.none.shown = { $quantity ->
   *[other] 已列出的都没有移动：本来会有 { $count } 条记录移动，而告知你的是 { $shown }。
}

journal.window.stored.body.summary.listed.over.some.none.shown = { $quantity ->
   *[other] 其余已列出的内容留在原处：总共本来会有 { $count } 条记录移动，而没有向你展示任何一条。
}

journal.window.stored.body.summary.listed.over.some.shown = { $quantity ->
   *[other] 其余已列出的内容留在原处：总共本来会有 { $count } 条记录移动，而告知你的是 { $shown }。
}

journal.window.stored.body.summary.metric.daily.activity = 每日活动

journal.window.stored.body.summary.metric.daily.cardiovascular.age = 心血管年龄

journal.window.stored.body.summary.metric.daily.readiness = 准备度

journal.window.stored.body.summary.metric.daily.resilience = 韧性

journal.window.stored.body.summary.metric.daily.sleep = 睡眠评分

journal.window.stored.body.summary.metric.daily.spo2 = 血氧

journal.window.stored.body.summary.metric.daily.stress = 压力

journal.window.stored.body.summary.metric.heartrate = 心率

journal.window.stored.body.summary.metric.rest.mode.period = 休息时段

journal.window.stored.body.summary.metric.ring.configuration = 戒指详细信息

journal.window.stored.body.summary.metric.session = 练习

journal.window.stored.body.summary.metric.sleep.time = 建议就寝时间

journal.window.stored.body.summary.metric.tags = 标签

journal.window.stored.body.summary.metric.vo2.max = VO2 max

journal.window.stored.body.summary.metric.workout = 体能训练

journal.window.stored.body.summary.moved = { $quantity ->
   *[other] { $source } 此后更改了 { $count } 个条目的时间；journal 现在按新的时间显示它们。
}

journal.window.stored.body.summary.moved.far = { $quantity ->
   *[other] { $source } 把 { $count } 个条目移动了超过一天；你的 journal 把它们留在最初保存的位置。
}

journal.window.stored.body.summary.oura.days.heartrate = { $from } 至 { $to }

journal.window.stored.body.summary.oura.days.other = Oura 的日期 { $from } 至 { $to }

journal.window.stored.body.summary.oura.empty = - { $endpoint }：空：{ $days } 没有内容

journal.window.stored.body.summary.oura.failed = - { $endpoint }：失败：{ $error }

journal.window.stored.body.summary.oura.failed.part.way = - { $endpoint }：中途失败：已完整读取到 { $through }，然后 { $error }

journal.window.stored.body.summary.oura.read.entries = { $quantity ->
   *[other] - { $endpoint }：已读取：{ $count } 个条目，{ $days }
}

journal.window.stored.body.summary.oura.read.heartrate = { $quantity ->
   *[other] - { $endpoint }：已读取：{ $count } 项读数，{ $days }
}

journal.window.stored.body.summary.oura.refusal.documented = 这需要 "{ $scope }" 权限；要把它导入，重新连接 Oura 并允许该权限

journal.window.stored.body.summary.oura.refusal.named = Oura 表示这需要 { $scopes } 权限；要把它导入，重新连接 Oura 并允许该权限

journal.window.stored.body.summary.oura.refusal.not.named = Oura 没有说明这需要哪项权限

journal.window.stored.body.summary.oura.refusal.said = Oura 说：{ $detail }

journal.window.stored.body.summary.oura.refused = - { $endpoint }：已拒绝：{ $why }

journal.window.stored.body.summary.oura.refused.part.way = - { $endpoint }：中途拒绝：已完整读取到 { $through }，然后 { $why }

journal.window.stored.body.summary.oura.through.day = Oura 的日期 { $day }

journal.window.stored.body.summary.overlapping.nights = 这次导入里有 { $count } 个 Oura 夜间睡眠与另一晚重叠。每一晚都按 Oura 给出的样子保留，所以如果 Oura 把改过的一晚另记为一晚新的，两晚都会显示。

journal.window.stored.body.summary.placed.zone = 日期和时间按时区 { $zone } 确定。

journal.window.stored.body.summary.refiled = { $quantity ->
   *[other] 你的 journal 有 { $count } 个部分原先已有记录，这些记录现在改归这个分面，而不再归它们原来的分面。
}

journal.window.stored.body.summary.replaced = 这次导入在完成之前被后来的一次取代了。

journal.window.stored.body.summary.retained.revisions = { $quantity ->
   *[other] { $count } 个已更新的条目仍留在 { $facets } 下，也就是它们原先归入的地方。
}

journal.window.stored.body.summary.section.couldnt.be.read = ## 无法读取

journal.window.stored.body.summary.section.from.oura = ## 来自 Oura

journal.window.stored.body.summary.section.held.back = ## 暂留

journal.window.stored.body.summary.section.held.back.intro = 尚未添加：每一项都可能已经在无法读取的 journal 部分里。下次导入会重试。

journal.window.stored.body.summary.section.not.read = ## 未读取

journal.window.stored.body.summary.section.not.saved.yet = ## 尚未保存

journal.window.stored.body.summary.section.not.written.in.full = ## 未完整写入

journal.window.stored.body.summary.section.not.written.in.full.intro = Oura 已返回这些内容，journal 无法全部写入。

journal.window.stored.body.summary.section.read = ## 已读取

journal.window.stored.body.summary.split.rows = { $quantity ->
   *[other] { $count } 个新条目与同一时间跨度里更早的条目分开保存，因此各自保留自己的分面。
}

journal.window.stored.body.summary.stage.end.before.start = 结束早于开始

journal.window.stored.body.summary.stage.row.too.large = 太大，无法保留

journal.window.stored.body.summary.stage.span.too.long = 覆盖的时间跨度太长

journal.window.stored.body.summary.stage.time = 没有 journal 能读取的时间

journal.window.stored.body.summary.stage.type = 没有 journal 能读取的类型

journal.window.stored.body.summary.strava.added.and.updated = { $quantity ->
   *[other] { $added }，{ $updated } 项体能训练自上次导入以来有更改，并已更新到最新。
}

journal.window.stored.body.summary.strava.added.count = { $quantity ->
   *[other] { $count } 项体能训练已添加
}

journal.window.stored.body.summary.strava.added.none = 没有新的体能训练。

journal.window.stored.body.summary.strava.added.only = { $quantity ->
   *[other] { $count } 项体能训练已添加。
}

journal.window.stored.body.summary.strava.conversion.moves.open = { $quantity ->
   *[other] { $count } 条记录还无法完成移动。你的 journal 下次启动时会重试，之后你可以编辑它们。
}

journal.window.stored.body.summary.strava.conversion.no.workout = { $quantity ->
   *[other] { $count } 条更早的记录保持未改，因为你的 journal 无法确认它们属于哪些体能训练。
}

journal.window.stored.body.summary.strava.conversion.waiting = 一些更早的体能训练还无法更新。你的 journal 下次启动时会重试。

journal.window.stored.body.summary.strava.facet.chosen = 你为这次导入选择了 { $facet } 分面。

journal.window.stored.body.summary.strava.facet.chosen.none = 你为这次导入选择了不设分面：没有分面的体能训练不会列在活动视图上，不会由此产生人或物，仅限某些分面的智能体也看不到它。搜索和身体视图仍会显示它。

journal.window.stored.body.summary.strava.facet.default = 新的体能训练归入 { $facet } 分面，也就是你为 Strava 导入选择的那个。

journal.window.stored.body.summary.strava.facet.unset = 新的体能训练没有分面，因为这次导入没有选择，Strava 导入也没有设置，或者已设置的那个已静音或已不存在：没有分面的体能训练不会列在活动视图上，不会由此产生人或物，仅限某些分面的智能体也看不到它。搜索和身体视图仍会显示它。

journal.window.stored.body.summary.strava.filed = { $quantity ->
   *[other] { $count } 项体能训练现在归入 { $facet }。
}

journal.window.stored.body.summary.strava.filed.one.moved = 1 项体能训练现在归入 { $facet }。它是从另一个分面移来的。

journal.window.stored.body.summary.strava.filed.some.moved = { $quantity ->
   *[other] { $count } 项体能训练现在归入 { $facet }。其中 { $moved } 项是从另一个分面移来的。
}

journal.window.stored.body.summary.strava.kept.filed = { $quantity ->
   *[other] { $count } 项体能训练仍留在 { $facet } 下，也就是它们原先归入的地方。
}

journal.window.stored.body.summary.strava.kept.sensed = { $quantity ->
   *[other] { $count } 次体能训练留在原处，因为它们已经列在活动视图上。
}

journal.window.stored.body.summary.strava.kept.unreadable = { $quantity ->
   *[other] { $count } 次体能训练留在原处，因为你的 journal 无法读取它们那一天活动视图上列出的内容。再次导入会重试。
}

journal.window.stored.body.summary.strava.listed.moved = { $quantity ->
   *[other] { $count } 项体能训练从 { $facets } 移到了这次导入的分面。
}

journal.window.stored.body.summary.strava.listed.over.none.shown = { $quantity ->
   *[other] 已归入的都没有移动：本来会有 { $count } 项体能训练移动，而没有向你展示任何一条。
}

journal.window.stored.body.summary.strava.listed.over.shown = { $quantity ->
   *[other] 已归入的都没有移动：本来会有 { $count } 项体能训练移动，而告知你的是 { $shown }。
}

journal.window.stored.body.summary.strava.names.cached = { $quantity ->
   *[other] { $count } 项体能训练的文字已在更早的导入中读取。
}

journal.window.stored.body.summary.strava.names.created = { $quantity ->
   *[other] 从你的体能训练中添加了 { $count } 个人和物。
}

journal.window.stored.body.summary.strava.names.elsewhere = { $quantity ->
   *[other] 未读取 { $count } 项体能训练的文字，因为另一个导入正在读取体能训练的文字。你再次导入时会读取它们。
}

journal.window.stored.body.summary.strava.names.failed = { $quantity ->
   *[other] 有 { $count } 项体能训练无法读取，再次导入会重试。
}

journal.window.stored.body.summary.strava.names.none.created = 这次没有添加任何人或物。

journal.window.stored.body.summary.strava.names.promotion.unavailable = 这次无法添加任何人或物，因为你的 journal 无法读取你的分面。再次导入会重试。

journal.window.stored.body.summary.strava.names.read = { $quantity ->
   *[other] 已读取 { $count } 项体能训练自己的文字，以找出它们提到的人和装备。
}

journal.window.stored.body.summary.strava.names.set.aside = { $quantity ->
   *[other] 未读取 { $count } 项体能训练的文字，因为它们归在已静音或已不存在的分面下。该分面再次开启后会读取，或者某次导入把它们归到另一个分面时也会读取。
}

journal.window.stored.body.summary.strava.names.store.unavailable = 你的 journal 无法打开或保存从你的体能训练中记下的内容，因此这次并未读取或添加其中的每一个人或每一件装备。再次导入会重试。

journal.window.stored.body.summary.strava.names.waiting.lane = { $quantity ->
   *[other] 这次未读取 { $count } 项体能训练的文字：尚未设置可以读取它们的思考，设置好并且你再次导入后会读取。
}

journal.window.stored.body.summary.strava.names.waiting.no.condition = { $quantity ->
   *[other] 这次未读取 { $count } 项体能训练的文字：你的 journal 要等待处理窗口，而目前没有设置，等有了处理窗口并且你再次导入后会读取。
}

journal.window.stored.body.summary.strava.names.waiting.settings = { $quantity ->
   *[other] 这次未读取 { $count } 项体能训练的文字：无法读取你的 journal 的设置，你再次导入时会读取这些文字。
}

journal.window.stored.body.summary.strava.names.waiting.stopped = { $quantity ->
   *[other] 这次未读取 { $count } 项体能训练的文字：你再次导入时会读取。
}

journal.window.stored.body.summary.strava.names.waiting.window = { $quantity ->
   *[other] 这次未读取 { $count } 项体能训练的文字：等到你在处理窗口期间导入时会读取。
}

journal.window.stored.body.summary.strava.records.no.facet = { $quantity ->
   *[other] { $count } 次体能训练没有分面，因此不会列在活动视图上。
}

journal.window.stored.body.summary.strava.records.refused = 这次不是每一次体能训练都能列在活动视图上。再次导入会重试。

journal.window.stored.body.summary.strava.records.written = { $quantity ->
   *[other] { $count } 次体能训练新列在各自那一天的活动视图上。
}

journal.window.stored.body.summary.strava.replaced = { $quantity ->
   *[other] { $count } 项体能训练已重新放到正确的时间，你的 journal 较早的版本曾把它们放在错误的时间。
}

journal.window.stored.body.summary.strava.section.activities = ## 活动

journal.window.stored.body.summary.strava.section.facet = ## 分面

journal.window.stored.body.summary.strava.section.people.and.gear = ## 人和装备

journal.window.stored.body.summary.strava.updated.only = { $quantity ->
   *[other] 没有新的体能训练，{ $updated } 项体能训练自上次导入以来有更改，并已更新到最新。
}

journal.window.stored.body.summary.took.facet = { $quantity ->
   *[other] 你的 journal 的 { $count } 个部分各自采用了 Oura 移入该部分的条目的分面，因此其中的内容可以在该分面下读取。
}

journal.window.stored.body.summary.unsure.bullet = { $quantity ->
   *[other] - { $endpoint }：{ $count } 项未添加；journal 无法判断它们是否在你从 { $days } 删除的内容里
}

journal.window.stored.body.summary.windows.count = { $quantity ->
   *[other] 你的 journal 的 { $count } 个部分
}

journal.window.stored.daylio.activities.line = { $daylio } 中的活动 · { $activities }

journal.window.stored.daylio.field = { $name }：{ $value }

journal.window.stored.daylio.mood.line = { $daylio } 中的心情 · { $mood }

journal.window.stored.document.calls.count = { $quantity ->
   *[other] { $count } 次模型调用
}

journal.window.stored.document.date = **日期：** { $date }（{ $source }）

journal.window.stored.document.engine.unknown = 未知

journal.window.stored.document.extraction = **提取：** { $engine }；{ $text_layer } 文字层，{ $model_extracted } 模型提取，{ $unavailable } 页不可用（共 { $pages }）；{ $image_described } 图片已描述；{ $model_calls }

journal.window.stored.document.extraction.recognized = **提取：** { $engine }；{ $text_layer } 文字层，{ $recognized } 文字已识别，{ $model_extracted } 模型提取，{ $unavailable } 页不可用（共 { $pages }）；{ $image_described } 图片已描述；{ $model_calls }

journal.window.stored.document.marker.image.description = > [图片描述：由模型生成]

journal.window.stored.document.marker.image.description.raster = > [图片描述：由模型生成；原始文件：{ $path }]

journal.window.stored.document.marker.image.description.unavailable.no.raster = > [图片描述不可用：{ $reason }；无法生成页面图片]

journal.window.stored.document.marker.image.description.unavailable.raster = > [图片描述不可用：{ $reason }；页面图片保留在 { $path }]

journal.window.stored.document.marker.image.description.unavailable.stripped = > [图片描述不可用：{ $reason }]

journal.window.stored.document.marker.model.extracted = > [模型从页面图片提取，可能包含错误]

journal.window.stored.document.marker.model.extracted.raster = > [模型从页面图片提取，可能包含错误；原始文件：{ $path }]

journal.window.stored.document.marker.page.text.unavailable.no.raster = > [页面文字不可用：{ $reason }；无法生成页面图片]

journal.window.stored.document.marker.page.text.unavailable.raster = > [页面文字不可用：{ $reason }；页面图片保留在 { $path }]

journal.window.stored.document.marker.page.text.unavailable.stripped = > [页面文字不可用：{ $reason }]

journal.window.stored.document.page.heading = ## 第 { $page } 页

journal.window.stored.document.pages = **页数：** { $count }

journal.window.stored.document.pages.count = { $quantity ->
   *[other] { $count } 页
}

journal.window.stored.document.type = **类型：** 文档

journal.window.stored.document.worker.warnings = **工作进程警告：**

journal.window.stored.event.all.day.multi = { $quantity ->
   *[other] **{ $date }**（{ $days } 天）
}

journal.window.stored.event.all.day.single = **{ $date }**（全天）

journal.window.stored.event.preview.all.day = 全天

journal.window.stored.event.preview.days = { $quantity ->
   *[other] { $days } 天
}

journal.window.stored.event.repeats = 重复：{ $rule }

journal.window.stored.event.rrule.count = { $quantity ->
   *[other] { $base }，{ $count } 次
}

journal.window.stored.event.rrule.daily = 每天

journal.window.stored.event.rrule.every.days = 每 { $interval } 天

journal.window.stored.event.rrule.every.months = 每 { $interval } 个月

journal.window.stored.event.rrule.every.weeks = 每 { $interval } 周

journal.window.stored.event.rrule.every.years = 每 { $interval } 年

journal.window.stored.event.rrule.in.months = { $base }，在 { $months }

journal.window.stored.event.rrule.month.apr = 4月

journal.window.stored.event.rrule.month.aug = 8月

journal.window.stored.event.rrule.month.dec = 12月

journal.window.stored.event.rrule.month.feb = 2月

journal.window.stored.event.rrule.month.jan = 1月

journal.window.stored.event.rrule.month.jul = 7月

journal.window.stored.event.rrule.month.jun = 6月

journal.window.stored.event.rrule.month.mar = 3月

journal.window.stored.event.rrule.month.may = 5月

journal.window.stored.event.rrule.month.nov = 11月

journal.window.stored.event.rrule.month.oct = 10月

journal.window.stored.event.rrule.month.sep = 9月

journal.window.stored.event.rrule.monthly = 每月

journal.window.stored.event.rrule.on.days = { $base }，在{ $days }

journal.window.stored.event.rrule.on.monthday = { $base }，在 { $days } 日

journal.window.stored.event.rrule.until = { $base }，直到 { $until }

journal.window.stored.event.rrule.weekday.fri = 周五

journal.window.stored.event.rrule.weekday.mon = 周一

journal.window.stored.event.rrule.weekday.sat = 周六

journal.window.stored.event.rrule.weekday.sun = 周日

journal.window.stored.event.rrule.weekday.thu = 周四

journal.window.stored.event.rrule.weekday.tue = 周二

journal.window.stored.event.rrule.weekday.wed = 周三

journal.window.stored.event.rrule.weekly = 每周

journal.window.stored.event.rrule.yearly = 每年

journal.window.stored.event.timed.duration = **{ $when }**（{ $minutes } 分钟）

journal.window.stored.event.where = 地点：{ $location }

journal.window.stored.event.with = 参与人：{ $names }

journal.window.stored.evernote.attachment.missing = 此导出中缺少一个附件。

journal.window.stored.evernote.attachment.oversized = 有一个附件超过 25 MB，因此未包含在内。

journal.window.stored.evernote.attachment.unmatched = 有一个附件与这条笔记不符，因此未包含在内。

journal.window.stored.evernote.author = 作者：{ $author }

journal.window.stored.evernote.encrypted = 这条笔记中在 Evernote 里加密的部分没有导入。

journal.window.stored.evernote.tags = 标签：{ $tags }

journal.window.stored.evernote.task.due = { $title }，到期 { $due }

journal.window.stored.evernote.url = 链接：{ $url }

journal.window.stored.image.caption = **图注：**

journal.window.stored.image.date = **日期：** { $date }

journal.window.stored.image.description.header = > [图像说明：由模型生成]

journal.window.stored.image.description.unavailable = > 不可用：{ $reason }

journal.window.stored.image.dimensions = **尺寸：** { $width }×{ $height }

journal.window.stored.image.entry.numbered = { $title }（照片 { $index }）

journal.window.stored.image.entry.untitled = { $source } · { $date }

journal.window.stored.image.format = **格式：** { $format }

journal.window.stored.image.type = **类型：** 图像

journal.window.import.takeoutphotos.action.cancel = 取消导入
journal.window.import.takeoutphotos.action.confirm = { $quantity ->
   *[other] 导入 { $display } 张照片
}
journal.window.import.takeoutphotos.action.confirmremaining = { $quantity ->
   *[other] 导入剩余 { $display } 张照片
}
journal.window.import.takeoutphotos.action.finish = 完成导入
journal.window.import.takeoutphotos.action.tryagain = 重试
journal.window.import.takeoutphotos.action.viewimport = 查看这次导入
journal.window.import.takeoutphotos.back = 返回导入
journal.window.import.takeoutphotos.cancelled.heading = 导入已取消
journal.window.import.takeoutphotos.cancelled.nomore = 不会再有照片导入。你的导出文件留在原处。
journal.window.import.takeoutphotos.cancelled.none = 没有向你的 journal 添加任何内容。你的导出文件留在原处。
journal.window.import.takeoutphotos.checked = { $quantity ->
   *[other] 已就地检查 { $display } 张照片。
}
journal.window.import.takeoutphotos.confirmed.body = 已确认。你电脑上的 solstone 应用现在可以导入所选照片了。返回 solstone 应用查看进度。你的导出文件留在原处，作为你的主副本。
journal.window.import.takeoutphotos.confirmed.bodydevice = 已确认。{ $device } 上的 solstone 应用现在可以导入所选照片了。返回 solstone 应用查看进度。你的导出文件留在原处，作为你的主副本。
journal.window.import.takeoutphotos.confirmed.heading = 正在导入你的 Google Takeout 照片
journal.window.import.takeoutphotos.confirmed.waitingclaim = 正在等待 solstone 应用开始导入照片。
journal.window.import.takeoutphotos.fromdevice = 来自 { $device }
journal.window.import.takeoutphotos.heading = 检查 Google Takeout 照片
journal.window.import.takeoutphotos.heading.finish = 完成 Google Takeout 照片导入
journal.window.import.takeoutphotos.heading.resuming = 确认剩余的 Google Takeout 照片
journal.window.import.takeoutphotos.idle.body = 先在你电脑上的 solstone 应用中打开“导入”开始扫描，再从那里打开检查链接。
journal.window.import.takeoutphotos.idle.heading = 没有等待检查的 Google Takeout 照片
journal.window.import.takeoutphotos.leftout.ambiguous = 日期或匹配不明确
journal.window.import.takeoutphotos.leftout.busymoments = 同一时刻拍摄的多余照片
journal.window.import.takeoutphotos.leftout.footer = 对于已排除的任何项，journal 都不会保留照片内容。你的导出文件保持原样。
journal.window.import.takeoutphotos.leftout.localdups = 这份导出中的重复副本
journal.window.import.takeoutphotos.leftout.localdupsnote = 导出内多余的副本已在本机合并
journal.window.import.takeoutphotos.leftout.neardups = 近似重复照片
journal.window.import.takeoutphotos.leftout.noise = 其他已排除的照片
journal.window.import.takeoutphotos.leftout.other = 其他已排除的项
journal.window.import.takeoutphotos.leftout.outsiderange = 不在所选日期范围内
journal.window.import.takeoutphotos.leftout.rejected = 在回收站中或已排除
journal.window.import.takeoutphotos.leftout.screenshots = 截图
journal.window.import.takeoutphotos.leftout.shared = 共享照片
journal.window.import.takeoutphotos.leftout.sharednote = 你未收藏的共享照片或伴侣共享照片
journal.window.import.takeoutphotos.leftout.trigger = { $quantity ->
   *[other] 已排除 { $display } 项
}
journal.window.import.takeoutphotos.leftout.uncertain = 来源或详细信息不确定
journal.window.import.takeoutphotos.leftout.undated = 没有拍摄日期
journal.window.import.takeoutphotos.leftout.undatednote = 没有可靠拍摄日期的项会保持排除
journal.window.import.takeoutphotos.leftout.unreadable = 无法读取的项
journal.window.import.takeoutphotos.leftout.unsupportedformat = 不受支持格式的照片
journal.window.import.takeoutphotos.leftout.unsupportedformatnote = JPEG 和 PNG 以外的格式，例如 HEIC
journal.window.import.takeoutphotos.leftout.videos = 视频
journal.window.import.takeoutphotos.localdups = { $quantity ->
   *[other] 这份导出中有 { $display } 份重复副本已在本机合并。
}
journal.window.import.takeoutphotos.pinnedrange = 日期范围沿用你之前的选择：{ $range }。
journal.window.import.takeoutphotos.range.all = 全部
journal.window.import.takeoutphotos.range.allsince = 全部（自 { $earliest } 起）
journal.window.import.takeoutphotos.range.empty = 此日期范围内没有所选照片。选择更大的范围即可导入照片。
journal.window.import.takeoutphotos.range.heading = 要导入哪些日期
journal.window.import.takeoutphotos.range.oneyear = 过去一年
journal.window.import.takeoutphotos.range.sixmonths = 过去 6 个月
journal.window.import.takeoutphotos.range.thirtydays = 过去 30 天
journal.window.import.takeoutphotos.recap.leftout = { $quantity ->
   *[other] 所选照片中有 { $display } 张此前已在你的 journal 里排除，仍保持排除。
}
journal.window.import.takeoutphotos.recap.matched = { $quantity ->
   *[other] 所选照片中有 { $display } 张匹配到你的 journal 里已有的照片，已保持关联。
}
journal.window.import.takeoutphotos.recap.received = { $quantity ->
   *[other] 已有 { $display } 张照片到达你的 journal，并会留在那里。
}
journal.window.import.takeoutphotos.recap.suppressed = { $quantity ->
   *[other] 所选照片中有 { $display } 张此前已从你的 journal 移除，仍保持排除。
}
journal.window.import.takeoutphotos.resuming.lostack = 所选照片在你的 journal 里均已有记录。确认即可完成这次导入，不再发送更多照片。
journal.window.import.takeoutphotos.resuming.remaining = { $quantity ->
   *[other] 还有 { $display } 张照片待导入。
}
journal.window.import.takeoutphotos.stale.body = 这次检查可能已完成、已取消或已过期。在你电脑上的 solstone 应用中打开“导入”，开始扫描或重新扫描。
journal.window.import.takeoutphotos.stale.heading = 此检查链接已失效
journal.window.import.takeoutphotos.stalenotice = 这次检查已有变化，下方显示的是最新数量。
journal.window.import.takeoutphotos.summary.plain = { $quantity ->
   *[other] 你的 journal 选出了 { $display } 张值得记住的照片。
}
journal.window.import.takeoutphotos.summary.single = { $quantity ->
   *[other] 你的 journal 选出了 { $display } 张值得记住的照片（{ $date }）。
}
journal.window.import.takeoutphotos.summary.span = 你的 journal 选出了 { $display } 张值得记住的照片（{ $earliest } 至 { $latest }）。
journal.window.import.takeoutphotos.tgznote = 确认后，TGZ 归档文件还需要在你的电脑上再做一次本机读取。
journal.window.import.takeoutphotos.thinkingnotsetup = 思考尚未设置。这些照片现在仍可导入，并等待描述。
journal.window.import.takeoutphotos.unavailable.body = 你的 journal 还不支持检查 Google Takeout 照片。更新你的 journal，然后在你电脑上的 solstone 应用中打开“导入”开始扫描。
journal.window.import.takeoutphotos.unavailable.heading = 更新你的 journal 即可检查 Google Takeout 照片
journal.window.import.takeoutphotos.units.days = { $quantity ->
   *[other] { $display } 天
}
journal.window.import.takeoutphotos.units.gloss = 每张新照片会生成一次描述，方便你搜索。如果你的 journal 匹配到已有的完全相同副本，会在照片到达时直接关联，而不添加新副本。较早的日期会按从新到旧的顺序处理，排在近期日期之后。你的导出文件留在原处，作为你的主副本。
journal.window.import.takeoutphotos.units.heading = 这次导入将处理的内容
journal.window.import.takeoutphotos.units.photos = { $quantity ->
   *[other] { $display } 张照片
}
journal.window.import.takeoutphotos.units.segments = { $quantity ->
   *[other] 约 { $display } 段
}
journal.window.import.takeoutphotos.units.thoughts = { $quantity ->
   *[other] 约 { $display } 次思考
}
journal.window.import.takeoutphotos.unreadableskipped = { $quantity ->
   *[other] 扫描期间有 { $display } 项无法读取，已跳过。
}
journal.window.import.takeoutphotos.unsupportedskipped = { $quantity ->
   *[other] 扫描期间跳过了 { $display } 张不受支持格式的照片。
}
journal.window.import.takeoutphotos.updateerror = 连不上你的 journal，无法更新这次检查。重试。
journal.window.import.status.stage.detect = 检查文件
journal.window.import.status.stage.unknown = 处理
journal.window.import.strings.stage.stage = 阶段
journal.window.import.status.failed.line.execution = 处理文件时失败
journal.window.import.status.failed.line.publication = 保存到你的 journal 时失败
journal.window.import.status.unconfirmed.line.publication = 未能确认已保存到你的 journal
journal.window.import.status.unconfirmed.line.finalization = 未能确认已完成
journal.window.import.status.failed.line.timeout = 在完成前已超时
journal.window.import.status.unconfirmed.line.timeout = 超时且未能确认
journal.window.import.status.unconfirmed.line.interrupted = 在完成前已中断
journal.window.import.status.unavailable.line.storage = 无法检查已保存的状态
journal.window.import.status.failed.line.detect = 检查文件时失败
journal.window.import.detail.failed.lead.execution = 这次导入在处理文件时失败了。
journal.window.import.detail.failed.lead.publication = 这次导入在保存到你的 journal 时失败了。
journal.window.import.detail.unconfirmed.lead.publication = 你的 journal 未能确认这次导入是否已保存完成。
journal.window.import.detail.unconfirmed.lead.finalization = 你的 journal 未能确认这次导入是否已完成。
journal.window.import.detail.failed.lead.timeout = 这次导入在完成前已超时。
journal.window.import.detail.unconfirmed.lead.timeout = 这次导入在你的 journal 能确认它已完成前就已超时。
journal.window.import.detail.unconfirmed.lead.interrupted = 这次导入在完成前被中断了。
journal.window.import.detail.unavailable.lead.storage = 你的 journal 无法检查这次导入已保存的状态。
journal.window.import.detail.failed.lead.detect = 这次导入在检查文件时失败了。
journal.window.import.detail.failed.lead.generic = 这次导入在处理时失败了。
journal.window.import.detail.outcome.next.execution = 检查文件能否正常打开且格式受支持，并在重新导入前检查你的 journal。
journal.window.import.detail.outcome.next.detect = 检查文件能否正常打开且格式受支持，然后再尝试重新导入。
journal.window.import.detail.outcome.next.publication.failed = 检查你的 journal 是否有可用空间，并在重新导入前检查这个文件里的内容是否已经存在。
journal.window.import.detail.outcome.next.check.before.reimport = 在重新导入前，先检查你的 journal，看看这个文件里的内容是否已经存在。
journal.window.import.detail.outcome.next.timeout = 在重试前，先检查你的 journal，看看这个文件里的内容是否已经存在。
journal.window.import.detail.outcome.next.interrupted = 这次导入进行期间，你的 journal 可能重启过。在重新导入前，先检查这个文件里的内容是否已经存在。
journal.window.import.detail.outcome.next.reload.or.check = 重新加载此页面，或检查你的 journal，看看这个文件里的内容是否已经存在。
journal.window.import.detail.outcome.next.failed.generic = 检查这个文件和你的 journal，然后再尝试重新导入。
journal.window.import.link.label.view.import.details = 查看导入详细信息
journal.window.backup.history.details = 关于这次备份
journal.window.backup.verification.passed = 在已检查的数据中未发现问题

journal.window.import.history.label.added = 添加时间

journal.window.backup.copy.operation.reason.labels.backup.running = 有一项备份任务正在运行，因此没有关闭或删除任何内容。等它完成后重试。

journal.window.backup.copy.operation.reason.labels.teardown.not.started = 无法开始关闭并删除你的备份。没有对备份做任何更改。重试；如果仍无法开始，获取帮助。

journal.window.backup.copy.operation.reason.labels.teardown.partial = 关闭并删除你的备份中途停止了，部分或全部备份可能已被删除。如果备份仍处于开启状态，重试以完成。如果再次停止，获取帮助。

journal.window.import.detail.merge.entities.created = { $quantity ->
   *[other] 创建了 { $count } 个
    }

journal.window.import.detail.merge.entities.merged = { $quantity ->
   *[other] 合并了 { $count } 个
    }

journal.window.import.detail.merge.facets.created = { $quantity ->
   *[other] 创建了 { $count } 个
    }

journal.window.import.detail.merge.facets.merged = { $quantity ->
   *[other] 合并了 { $count } 个
    }

journal.window.import.detail.merge.imports.copied = { $quantity ->
   *[other] { $count } 项已复制
    }

journal.window.import.detail.merge.imports.skipped = { $quantity ->
   *[other] { $count } 项已跳过
    }

journal.window.stored.body.summary.retained.unfiled = { $quantity ->
   *[other] { $count } 个已更新的条目仍未归入分面。
    }

journal.window.stored.body.summary.strava.kept.unfiled = { $quantity ->
   *[other] { $count } 项体能训练仍未归入分面。
    }

journal.window.stored.event.rrule.nth.fri = { $position ->
    [first] 第一个星期五
    [second] 第二个星期五
    [third] 第三个星期五
    [fourth] 第四个星期五
    [fifth] 第五个星期五
   *[last] 最后一个星期五
    }

journal.window.stored.event.rrule.nth.mon = { $position ->
    [first] 第一个星期一
    [second] 第二个星期一
    [third] 第三个星期一
    [fourth] 第四个星期一
    [fifth] 第五个星期一
   *[last] 最后一个星期一
    }

journal.window.stored.event.rrule.nth.sat = { $position ->
    [first] 第一个星期六
    [second] 第二个星期六
    [third] 第三个星期六
    [fourth] 第四个星期六
    [fifth] 第五个星期六
   *[last] 最后一个星期六
    }

journal.window.stored.event.rrule.nth.sun = { $position ->
    [first] 第一个星期日
    [second] 第二个星期日
    [third] 第三个星期日
    [fourth] 第四个星期日
    [fifth] 第五个星期日
   *[last] 最后一个星期日
    }

journal.window.stored.event.rrule.nth.thu = { $position ->
    [first] 第一个星期四
    [second] 第二个星期四
    [third] 第三个星期四
    [fourth] 第四个星期四
    [fifth] 第五个星期四
   *[last] 最后一个星期四
    }

journal.window.stored.event.rrule.nth.tue = { $position ->
    [first] 第一个星期二
    [second] 第二个星期二
    [third] 第三个星期二
    [fourth] 第四个星期二
    [fifth] 第五个星期二
   *[last] 最后一个星期二
    }

journal.window.stored.event.rrule.nth.wed = { $position ->
    [first] 第一个星期三
    [second] 第二个星期三
    [third] 第三个星期三
    [fourth] 第四个星期三
    [fifth] 第五个星期三
   *[last] 最后一个星期三
    }

journal.window.stored.event.rrule.on.nth = { $base }，在{ $days }

journal.window.backup.copy.destination.edit.refusals.setup.cut.short = 那里之前的设置中途中断，无法完成，因此没有保存任何内容。改用存储桶里的空文件夹。

journal.window.backup.copy.destination.existing.action = 使用这份备份

journal.window.backup.copy.destination.existing.back = 输入其他目的地

journal.window.backup.copy.destination.existing.lead = 你的 journal 在那里已有一份备份。如果使用它，新副本会添加到其中的现有副本里。

journal.window.backup.copy.destination.existing.saved = 已保存。你的 journal 在那里已有一份备份，因此打开备份时会向你确认。

journal.window.backup.copy.destination.existing.shared = 如果另一台电脑上的 journal 副本也备份到那里，两台电脑会共享同一份备份：在任意一台上关闭并删除备份，都会把两台的备份一并删除。

journal.window.backup.copy.destination.existing.title = 使用那里已有的备份？

journal.window.backup.copy.destination.in.use.saved = 打开备份会使用你已保存的目的地：

journal.window.backup.copy.destination.in.use.unsaved = 打开备份前先保存此目的地，或清空这些字段以使用你已保存的目的地：

journal.window.backup.copy.destination.in.use.unsaved.first = 打开备份前先保存此目的地。

journal.window.backup.copy.destination.reason.labels.repository.key.refused = 那里已经有备份，你的恢复密钥无法打开它。选择另一个目的地。

journal.window.backup.copy.destination.reason.labels.setup.cut.short = 那里之前的设置中途中断，无法完成。改用存储桶里的空文件夹。

journal.window.backup.copy.operation.reason.labels.backup.changed = 运行期间你的备份或 journal 发生了变化，因此这次尝试没有删除任何内容。再试一次。

journal.window.backup.copy.operation.reason.labels.backup.unread = 你的 journal 无法从自身记录判断媒体移出本机把哪些内容移到了备份中，也无法查看你的备份来确认，因此这次尝试没有删除任何内容。再试一次；如果仍这样停止，检查网络连接和备份存储。

journal.window.backup.copy.operation.reason.labels.portal.error = 服务门户未返回你的 journal 可用的结果。稍后重试。

journal.window.backup.copy.operation.reason.labels.restored.unconfirmed = 你的 journal 已恢复，但无法确认备份设置。检查加密备份是否已开启。

journal.window.backup.offload.restore.unreadable.file = 无法从你的备份读取

journal.window.backup.offload.restore.unreadable.files = { $files_quantity ->
   *[other] 有 { $files } 个录制文件无法从你的备份读取。
    }

journal.window.backup.offload.restore.unreadable.heading = 未能恢复全部内容

journal.window.backup.offload.restore.unreadable.step = 选择“恢复这一天”重试。如果仍未能全部恢复，获取帮助。在全部恢复前，让备份保持原样：不要关闭它或更改目的地。它可能留着未恢复内容的唯一副本。

journal.window.backup.response.backup.refusal.your.destination.changed.since = 自从向你确认以来，你的备份目的地已更改，因此没有开启，也没有保存。

journal.window.backup.response.destination.result.message.saved.without.being.checked = 已保存，但未检查：备份程序未能启动

journal.window.backup.response.destination.result.message.your.journal.already.has.a.backup = 你的 journal 在那里已有一份备份

journal.window.backup.status.check.unfinished.date.known = 未能完成，{ $recorded_at }

journal.window.backup.status.check.unfinished.date.unknown = 未能完成，日期未知

journal.window.backup.status.check.unfinished.weekly.date.known = 未能完成，{ $recorded_at }。你的 journal 每周会再检查一次。

journal.window.backup.status.check.unfinished.weekly.date.unknown = 未能完成，日期未知。你的 journal 每周会再检查一次。

journal.window.backup.status.last.attempt.completed.next.due = { $state ->
    [passed] 你上次备份完成于 { $completed_at }。下一次原定于 { $due_at }，目前尚未完成。
   *[ahead] 你上次备份完成于 { $completed_at }。下一次计划于 { $due_at }。
    }

journal.window.backup.status.no.message = 这一次没有保存错误消息。

journal.window.backup.status.schedule.next.due = { $state ->
    [passed] 下一次备份原定于 { $due_at }，目前尚未完成。
   *[ahead] 下一次备份计划于 { $due_at }。
    }

journal.window.backup.status.step.check.cannot.finish = 抽查一直未能完成。这不代表你的备份已损坏，但还是针对此问题获取帮助。

journal.window.backup.status.step.check.computer.online = 检查你的 journal 所在电脑是否在线。如果在线，获取帮助。

journal.window.backup.status.step.check.not.explained = 较早版本的 journal 没有保存这次抽查失败的原因，因此无法说明你的备份是否损坏。如果下一次每周抽查通过，这条警告就会消失。如果之后仍在，获取帮助。

journal.window.backup.status.step.check.storage = 如果你的存储或凭据已更改，在备份中选择“更改目的地”。其他情况获取帮助。

journal.window.backup.status.step.find.storage = 检查你的存储桶和文件夹是否还在。如果已移动，在备份中选择“更改目的地”。如果已消失，先获取帮助，再设置新的备份。

journal.window.backup.status.step.get.help = 针对此问题获取帮助。

journal.window.backup.status.step.key.is.kept = 这个密钥由你的 journal 自行保存。它不是你的恢复密钥，因此你无需检查或更换。针对此问题获取帮助。

journal.window.backup.status.step.leave.damaged = 抽查发现备份副本已损坏。针对此问题获取帮助，并在此之前让备份保持原样：不要关闭它或更改目的地。如需单独保存 journal 中仍在的内容，可以导出。

journal.window.backup.status.step.leave.replaced.storage = 这次抽查针对的是你之前使用的存储。一些较早的原始文件可能只留在那里，因此让它保持原样，并针对此问题获取帮助。

journal.window.backup.status.step.link.again = 如果这是你 journal 的旧副本，停止它，不要关联。否则，打开备份并选择“设置备份”重新关联。如果 sol pbc 不再留着你的旧备份，这会开始新的备份。如果关联再次被拒绝，获取帮助。

journal.window.backup.status.step.moved.computer = 如果你已把 journal 移到另一台电脑，这里无需处理。如果你想从这台电脑备份，或者不知道还有另一个副本，重新设置备份前先获取帮助。

journal.window.backup.status.step.reload = 重新加载此页面重试。如果问题仍在，获取帮助。

journal.window.backup.status.step.restart.computer = 重启你的 journal 所在电脑。如果问题仍在，获取帮助。

journal.window.backup.status.step.stay.online = 在备份完成前让你的 journal 保持在线。如果仍超时，获取帮助。

journal.window.backup.status.step.try.by.hand = 在备份中选择“立即备份”重试。如果再次出现，获取帮助。

journal.window.backup.status.step.turn.on.in.portal = 在那里打开它，备份就会自行继续。加密备份停止 30 天后，sol pbc 会删除它保存的备份。

journal.window.backup.status.step.turn.on.in.portal.then.try = 在那里打开它，然后在备份中选择“立即备份”。加密备份停止 30 天后，sol pbc 会删除它保存的备份。

journal.window.backup.status.step.wait = 你的 journal 会自行重试。如果问题仍在，获取帮助。

journal.window.backup.teardown.question.again = 你的 journal 发现的内容与你先前确认的不一致，因此请再核对一次。备份里有些内容可能在别处都没有。这次尝试没有删除任何内容。

journal.window.backup.teardown.question.copies = { $files_quantity ->
   *[other] 媒体移出本机已将 { $files } 个较早的原始文件（{ $details }）复制到你的备份中，你的 journal 无法将其与仍有的录制文件对应起来。
    }

journal.window.backup.teardown.question.details.day = { $size }，上传于 { $date }

journal.window.backup.teardown.question.details.range = { $size }，上传于 { $first } 至 { $last }

journal.window.backup.teardown.question.details.undated = { $size }，上传日期未知

journal.window.backup.teardown.question.keep = 删除备份也会把这些内容一并删除。你的 journal 无法从备份中恢复它们，因此先全部恢复也保不住。要保留它们，就保留备份。如果只是想停止新的备份而不删除任何内容，改为暂停备份。

journal.window.backup.teardown.question.lead = 备份里有些内容可能在别处都没有，因此你的 journal 停下来向你确认。这次尝试没有删除任何内容。

journal.window.backup.teardown.question.others = { $backups_quantity ->
   *[other] 你的备份存储里还有 { $backups } 份你的 journal 无法识别的备份（{ $details }）。
    }

journal.window.backup.teardown.question.size.unknown = 大小未知

journal.window.backup.teardown.question.unlooked = 你的 journal 无法查看你的整个备份，因此那里可能还有它不知道的内容。

journal.window.export.offload.unconfirmed.body = 已移出本机的录制文件（{ $size }）不在这个 journal 里，也不会在这个 ZIP 里。你的 journal 无法确认备份能否恢复它们。在退役这个 journal 之前，先打开备份并尝试恢复它们。

journal.window.export.offload.unconfirmed.title = 无法确认 { $days }的较早录制文件能否恢复

journal.window.export.ready.meta.dated = { $mode } · { $size } · 准备于 { $day } { $time }

journal.window.export.sized.counting.again = 统计于 { $measured_at } · { $days } · { $files }。正在重新统计。

journal.window.export.sized.on.date = 统计于 { $measured_at } · { $days } · { $files }

journal.window.import.removal.receipt.erase.when.many = { $when ->
    [today] 除非你恢复，否则它们将在今天抹掉。
    [tomorrow] 除非你恢复，否则它们将在明天抹掉。
   *[date] 除非你恢复，否则它们将于 { $erase_day } 抹掉。
    }

journal.window.import.removal.receipt.erase.when.one = { $when ->
    [today] 除非你恢复，否则今天抹掉。
    [tomorrow] 除非你恢复，否则明天抹掉。
   *[date] 除非你恢复，否则将于 { $erase_day } 抹掉。
    }

journal.window.backup.copy.destination.edit.refusals.access = 存储拒绝了访问，因此没有保存任何内容。检查存储桶名称，并确认这些凭据在该存储桶中有读取、写入和删除权限。

journal.window.backup.copy.destination.edit.refusals.backup.key.refused = 存储接受了这些凭据，但你的 journal 自己的密钥无法打开那里的备份，因此没有保存任何内容。针对此问题获取帮助。

journal.window.backup.copy.destination.reason.labels.access = 存储拒绝了访问。检查存储桶名称，并确认这些凭据在该存储桶中有读取、写入和删除权限。

journal.window.backup.copy.destination.reason.labels.credentials.refused = 目的地拒绝了凭据。检查它们并重试。

journal.window.backup.copy.management.rotate.failed.changing = 更换为新恢复密钥未能完成。选择“查看恢复密钥”并保存新密钥，同时保留旧密钥。再次替换密钥，即可用同一把新密钥完成更换。如果仍不行，获取帮助。

journal.window.backup.copy.management.rotate.failed.replaced = 选择“查看恢复密钥”并保存显示的密钥。这就是你现在的恢复密钥；用它完成一次备份后，即可用于恢复。

journal.window.backup.copy.management.rotate.failed.unchanged = 你的恢复密钥未被替换。保留你之前保存的密钥。

journal.window.backup.copy.management.status.labels.last.prune.failed = 未能完成

journal.window.backup.copy.offload.restore.reason.labels.destination.admission.failed = 你的 journal 无法打开你的备份。

journal.window.backup.copy.offload.restore.reason.labels.hosted.entitlement.inactive = 加密备份未在服务门户中打开，因此媒体恢复已停止。

journal.window.backup.copy.offload.restore.reason.labels.segment.identity = 你的 journal 无法将有些文件匹配到它的任何录制文件，因此没有恢复这些文件。

journal.window.backup.copy.operation.reason.labels.backup.setup.changed = 在新恢复密钥更换完成前，你的备份设置发生了变化，因此再次替换密钥无法完成此操作。选择“查看恢复密钥”并保存新密钥，同时保留旧密钥，然后获取帮助。

journal.window.backup.copy.operation.reason.labels.destination.changed = 运行期间你的备份设置发生了变化，因此已停止。重试。

journal.window.backup.copy.operation.reason.labels.journal.busy = 你的 journal 的另一项更改仍在运行。稍后重试。

journal.window.backup.copy.operation.reason.labels.pds.recovery.bound = 无法替换你的恢复密钥，因为你的 journal 的个人数据服务器依赖它。

journal.window.backup.copy.operation.reason.labels.recovery.key.refused = 你的 journal 现有的恢复密钥无法打开这份备份，因此无法在这里替换密钥。针对此问题获取帮助。

journal.window.backup.copy.operation.reason.labels.teardown.unknown = 你的 journal 无法确认关闭进行到了哪一步，因此部分或全部备份可能已被删除。重启你的 journal，然后再次打开备份页。如果备份仍处于开启状态，重试以完成。

journal.window.backup.offload.restore.step.again = 没有从你的备份中移除任何内容。重试；如果再次发生，获取帮助。

journal.window.backup.offload.restore.step.conflict = 如果 journal 中的文件不是你想要的那个，获取帮助。在此之前，让备份保持原样。

journal.window.backup.offload.restore.step.keep = 针对此问题获取帮助。在此之前，让备份保持原样：不要关闭它或更改目的地。它可能留着未恢复内容的唯一副本。

journal.window.backup.offload.restore.step.online = 没有从你的备份中移除任何内容。检查你的 journal 所在电脑是否在线，然后重试。如果再次发生，获取帮助。

journal.window.backup.offload.restore.step.portal = 在服务门户中打开它，然后重试。加密备份停止 30 天后，sol pbc 会删除其保存的备份。

journal.window.backup.offload.restore.step.restart = 没有从你的备份中移除任何内容。重启你的 journal，然后重试。如果再次发生，获取帮助。

journal.window.backup.offload.restore.step.space = 没有从你的备份中移除任何内容。在你的 journal 所在电脑上腾出一些可用空间，然后重试。如果再次发生，获取帮助。

journal.window.backup.offload.stopped.step.daily = 在备份中的副本完成检查前，它不会移除原始文件。它会每天重试。如果问题仍在，获取帮助。

journal.window.backup.offload.stopped.step.once = 在备份中的副本完成检查前，它不会移除原始文件。如果再次发生，获取帮助。

journal.window.backup.response.destination.result.message.the.destination.refused.access = 目的地拒绝访问

journal.window.backup.restored.aside = { $files_quantity ->
    *[other] 恢复你的 journal 时移出另存了 { $files } 个无法匹配到录制文件的文件。它们可能是你想找回的录制文件，也可能是你已抹掉内容的副本。
}

journal.window.backup.restored.aside.step = { $files_quantity ->
    *[other] 获取帮助以放回或移除它们。
}

journal.window.backup.restored.aside.stored = { $files_quantity ->
    *[other] 你的备份存储中可能也还留着它们。
}

journal.window.backup.restored.hide = 隐藏此提示

journal.window.backup.restored.untold = { $files_quantity ->
    *[other] 恢复你的 journal 时，有 { $files } 个文件没有恢复过来，你的 journal 无法判断它们是不是有意移除的。获取帮助以查找这些文件，在查找完成前一直保留你的备份存储：它们可能仍在那里。
}

journal.window.backup.restored.untold.unknown = 恢复你的 journal 时，无法检查是否有文件缺失。获取帮助以查找缺失的文件，在查找完成前一直保留你的备份存储：它们可能仍在那里。

journal.window.export.err.busy.body = 另一份副本正在准备或下载中。完成后重试。

journal.window.export.err.busy.title = 另一份副本正在处理中

journal.window.export.err.download.body = 准备好的 ZIP 已不在或无法读取。准备一份新副本；如果再次发生，获取帮助。

journal.window.export.err.download.title = 无法下载这份副本

journal.window.import.consent.removal.never.started.many = 它们从未开始，因此没有向你的 journal 导入任何内容。

journal.window.import.consent.removal.never.started.one = 它从未开始，因此没有向你的 journal 导入任何内容。

journal.window.import.consent.removal.never.started.own.erase = 这会抹掉这些导入各自保留的所有原始文件，以及它们在导入历史中的记录。

journal.window.import.consent.removal.never.started.own.move = 这会把这些导入各自保留的所有原始文件，以及它们在导入历史中的记录移到回收站。

journal.window.import.detail.audio.gap.part = 录音的 { $start } 到 { $end } 处

journal.window.import.detail.audio.gap.recording = { $recorded } 的录音的 { $start } 到 { $end } 处

journal.window.import.detail.audio.gap.said = { $quantity ->
    *[other] 有 { $count } 段录音的部分内容无法读取，因此没有进入你的 journal。其余部分已在其中。
}

journal.window.import.detail.audio.gap.step.app = 如果原始文件仍在 { $app } 中，在那里播放以查看缺少的内容。你的 journal 不会再重试。

journal.window.import.detail.audio.gap.step.file = 如果你还留着原始文件，播放它以查看缺少的内容。你的 journal 不会再重试。

journal.window.import.detail.details.label = 详细信息

journal.window.import.history.count.imports = { $import_quantity ->
    *[other] { $imports } 次导入
}

journal.window.import.import.delete.copy.waits.erase = 这项没有抹掉，因为另一次导入或删除仍在运行。完成后重试。

journal.window.import.import.delete.copy.waits.move = 这项没有移走，因为另一次导入或删除仍在运行。完成后重试。

journal.window.import.removal.date.added = 添加于 { $day }

journal.window.import.import.delete.copy.originals.go.many = 这些导入所含各段在回收站里的原始媒体，也会随这些导入一并抹掉。

journal.window.import.import.delete.copy.originals.go.one = 这次导入所含各段在回收站里的原始媒体，也会随这次导入一并抹掉。

journal.window.import.import.delete.copy.originals.stay.many = 这些导入所含各段中已损坏的原始文件，会留在回收站里直到各自的抹掉日期。这些导入一旦抹掉，就无法再恢复这些原始文件。

journal.window.import.import.delete.copy.originals.stay.one = 这次导入所含各段中已损坏的原始文件，会留在回收站里直到各自的抹掉日期。这次导入一旦抹掉，就无法再恢复这些原始文件。

journal.window.import.import.delete.copy.shared.note = 这次导入已保留，因为它的一个条目（{ $day } { $time }）在你的 journal 里的记录已损坏。该条目与另一次导入共享，可能是仅剩的副本。在记忆视图中删除该条目，然后重试。

journal.window.import.leave.file.question = 你选择的文件尚未导入。现在离开的话，需要重新选择它。仍要离开吗？

journal.window.backup.offload.storage.elsewhere = 你的 journal 将 { $dates } 的部分录制内容备份到了较早的存储中。保留该存储。如果能切回该存储，你可以尝试在那里恢复这些录制内容。

journal.window.backup.offload.storage.restore = 你的 journal 会尝试恢复当前所用备份中的录制内容。

journal.window.backup.offload.storage.skipped = 你的 journal 备份到较早存储中的部分录制内容未能恢复。

journal.window.backup.offload.storage.unknown = 你的 journal 无法判断 { $dates } 的部分录制内容保存在哪份备份中。在确认之前，保留所有较早的备份存储。

journal.window.backup.offload.storage.elsewhere.days = { $days_quantity ->
    *[other] 你的 journal 将 { $days } 个不同日期的部分录制内容备份到了较早的存储中。保留该存储。如果能切回该存储，你可以尝试在那里恢复这些录制内容。
}

journal.window.backup.offload.storage.unknown.days = { $days_quantity ->
    *[other] 你的 journal 无法判断 { $days } 个不同日期的部分录制内容保存在哪份备份中。在确认之前，保留所有较早的备份存储。
}

journal.window.import.ox.detail.document.choice = 这个文件不是你的 journal 能识别的导出文件。你仍可以把它作为文档导入，以便阅读和搜索。

journal.window.backup.linked.chronicle = 因为 chronicle 是链接的文件夹，所以备份已停止。备份无法包含其中的内容。

journal.window.backup.linked.folders = 上次备份保存了指向这些文件夹的链接，但排除了其中的内容：{ $folders }

journal.window.import.detail.merge.choices.hidden = 你在归档文件中隐藏的地点或名称，在这里也已隐藏。

journal.window.backup.copy.action.labels.confirm.key = 确认密钥

journal.window.backup.copy.management.rotate.confirm.leak = 已经打开或复制过你备份的人，仍然能读取自己复制的内容。如果对方还能访问备份的存储位置，就能读取其余内容以及之后的每一次新备份，还可能把备份全部删除。

journal.window.backup.copy.management.rotate.confirm.leak.hosted = 任何能以你的身份登录服务门户的人，都能访问备份的存储位置。如果其他人也可能登录，先在那里阻止对方登录，再替换密钥。因为登录验证码会发送到你的邮箱，确保只有你能打开邮箱。然后，在门户中移除不属于你的电子邮件地址或通行密钥，并退出所有其他设备的登录。如果无法移除其中某一项，仍然要替换密钥并获取帮助。即使你在执行这些步骤之前已经替换过，现在也要替换密钥。已经打开过你备份的人，在接下来的最多 3 天内仍可能访问备份的存储位置，并可能在下一次备份中发现你的新密钥。如果有人可能已经打开过备份，3 天后再替换一次密钥。

journal.window.backup.copy.management.rotate.confirm.leak.own = 要阻止对方访问你的存储空间，先完成密钥替换并保存新密钥。然后，在存储提供商处创建新凭据，通过“更改目的地”在这里填入新凭据，并立即在提供商处删除旧凭据。

journal.window.backup.copy.management.rotate.confirm.leak.title = 如果其他人可能持有你的旧密钥，仅替换密钥可能不够

journal.window.backup.copy.management.rotate.confirm.leak.wait = 先完成这项更改。完成后，你可以在这里查看如何阻止他人访问你的存储空间。

journal.window.backup.copy.management.rotate.failed.left = 因为备份设置已更改或无法检查，没有替换你的恢复密钥。再次选择“替换恢复密钥”，先阅读其中的说明。如果再次发生这种情况，获取帮助。

journal.window.backup.copy.management.rotate.left.at = 先前存储位置“{ $where }”的密钥更改始终未完成。

journal.window.backup.copy.management.rotate.left.body = 你可以在这里替换密钥。如果先前的备份仍然存在，替换密钥后，你的 journal 会放弃它：无法再使用该备份，新密钥也无法打开它，但持有旧密钥的人仍然可以打开。如果可能还需要它，先获取帮助。

journal.window.backup.copy.management.rotate.left.earlier = 先前存储位置的密钥更改始终未完成。

journal.window.backup.copy.management.rotate.left.hosted = 先前那份由 sol pbc 运营的加密备份中，密钥更改始终未完成。

journal.window.backup.copy.management.rotate.left.refused = 你的 journal 无法备份到此存储位置，因此未保存任何内容。这里可能存在需要旧恢复密钥的备份，或者无法完成检查。重试，或选择其他存储桶或文件夹。如果仍无法解决，获取帮助。

journal.window.backup.copy.management.rotate.left.refused.enable = 你的 journal 无法备份到此存储位置。这里存有你替换恢复密钥时 journal 放弃的备份。选择其他存储桶或文件夹。

journal.window.backup.copy.management.rotate.left.refused.hosted = 你的 journal 无法切回先前那份由 sol pbc 运营的加密备份，或者无法完成检查。重试；如果仍无法解决，获取帮助。

journal.window.entities.accessible.label.dismiss = 关闭

journal.window.entities.accessible.name.close = 关闭

journal.window.entities.accessible.name.entity.folders = 实体文件夹

journal.window.entities.accessible.name.search.detected.entities = 搜索检测到的实体

journal.window.entities.accessible.name.search.entities = 搜索实体

journal.window.entities.accessible.name.search.entity.cards = 搜索实体卡片

journal.window.entities.accessible.name.sort.entities = 为实体排序

journal.window.entities.button.detail.reattach = 重新添加

journal.window.entities.button.label.attach.to.facet = 关联到分面

journal.window.entities.button.label.cancel = 取消

journal.window.entities.button.label.detach = 排除

journal.window.entities.button.label.hide = 隐藏

journal.window.entities.button.label.next = 下一个

journal.window.entities.button.label.previous = 上一个

journal.window.entities.button.label.save.changes = 保存更改

journal.window.entities.column.heading.description = 描述

journal.window.entities.column.heading.name = 名称

journal.window.entities.connections.calendar.last.day = { $day }

journal.window.entities.connections.evidence.show.more = { $shown_quantity ->
    *[other] 显示 { $shown } 项，共 { $total_quantity ->
        *[other] { $total }
    } 项。显示更多
}

journal.window.entities.connections.row.attendance = { $total_quantity ->
    *[other] 在 { $total } 个场合共同出现 · { $day }
}

journal.window.entities.connections.row.direct = { $total_quantity ->
        *[other] { $total } 个条目 · { $day }
    }

journal.window.entities.connections.summary = { $direct_quantity ->
    *[other] { $direct } 项有直接证据 · { $shared_quantity ->
        *[other] { $shared }
    } 项仅来自共同出现的场合
}

journal.window.entities.connections.summary.with.calendar = { $direct_quantity ->
    *[other] { $direct } 项有直接证据 · { $shared_quantity ->
        *[other] { $shared }
    } 项仅来自共同出现的场合 · { $calendar_quantity ->
        *[other] { $calendar }
    } 项仅来自你的日历
}

journal.window.entities.connections.you.calendar.latest = 仅在你的日历上 · 最近 { $day }

journal.window.entities.copy.cards.empty = 这个分面里还没有实体。把下面想留下的加星，或者自己添加一个。

journal.window.entities.copy.conn.ambiguous = 这可能匹配不止一个实体。

journal.window.entities.copy.conn.calendar.only = 仅来自日历

journal.window.entities.copy.conn.empty = 还没有关联记录。这个实体与其他人或事物一起出现时，这里就会显示关联。

journal.window.entities.copy.conn.events.only = 仅来自共同出现

journal.window.entities.copy.conn.evidence.caption = 这背后的条目：证据，不是结论

journal.window.entities.copy.conn.evidence.failed = 无法加载这些条目。重试。

journal.window.entities.copy.conn.evidence.more = 显示 { $slot1 } 项，共 { $slot2 } 项。显示更多

journal.window.entities.copy.conn.evidence.view.entity = 查看实体 →

journal.window.entities.copy.conn.horizon = 根据同处一地的时段得出的关联只回溯到 { $slot1 }。更早的 { $slot2 } 天仍在你的 journal 里；这些关联还没有建立。

journal.window.entities.copy.conn.horizon.one = 根据同处一地的时段得出的关联只回溯到 { $slot1 }。更早的 1 天仍在你的 journal 里；这些关联还没有建立。

journal.window.entities.copy.conn.index.action = 检查系统运行状况 →

journal.window.entities.copy.conn.index.status.action = 检查 journal 状态 →

journal.window.entities.copy.conn.index.unavailable = 关联现在不可用。

journal.window.entities.copy.conn.kind.chip.words.mentioned = 提及

journal.window.entities.copy.conn.kind.words.attended.with = 日程

journal.window.entities.copy.conn.kind.words.co.present = 同处一地

journal.window.entities.copy.conn.kind.words.created = 创建

journal.window.entities.copy.conn.kind.words.family.of = 家人

journal.window.entities.copy.conn.kind.words.knows = 认识

journal.window.entities.copy.conn.kind.words.mentioned = 提到

journal.window.entities.copy.conn.kind.words.messaged.with = 发过消息

journal.window.entities.copy.conn.kind.words.other = 相关

journal.window.entities.copy.conn.kind.words.party.of = 当事方

journal.window.entities.copy.conn.kind.words.reports.to = 汇报给

journal.window.entities.copy.conn.kind.words.scheduled.with = 已安排

journal.window.entities.copy.conn.kind.words.spoke.with = 交谈过

journal.window.entities.copy.conn.kind.words.uses = 使用

journal.window.entities.copy.conn.kind.words.works.at = 就职于

journal.window.entities.copy.conn.kind.words.works.with = 共事

journal.window.entities.copy.conn.label.fallbacks.co.present = 同处一地的时段

journal.window.entities.copy.conn.label.fallbacks.mentioned = 在对话中出现

journal.window.entities.copy.conn.label.fallbacks.spoke.with = 一次对话

journal.window.entities.copy.conn.load.failed = 无法加载关联。重试。

journal.window.entities.copy.conn.row.meta = { $slot1 } 个时刻 · { $slot2 }

journal.window.entities.copy.conn.row.meta.attendance = 共同出现 { $slot1 } 次 · { $slot2 }

journal.window.entities.copy.conn.row.meta.one = 1 个时刻 · { $slot1 }

journal.window.entities.copy.conn.row.meta.one.attendance = 共同出现 1 次 · { $slot1 }

journal.window.entities.copy.conn.row.meta.scheduled = { $slot1 }

journal.window.entities.copy.conn.source.words.calendar = 日历上的日程

journal.window.entities.copy.conn.source.words.co.presence = 共同的时刻

journal.window.entities.copy.conn.source.words.document = 文档

journal.window.entities.copy.conn.source.words.event.legacy = 日历上较早的日程

journal.window.entities.copy.conn.source.words.mention = 对话

journal.window.entities.copy.conn.source.words.messaging = 消息

journal.window.entities.copy.conn.source.words.participation = 活动记录

journal.window.entities.copy.conn.source.words.speaker = 对话

journal.window.entities.copy.conn.summary = { $slot1 } 项有直接证据 · { $slot2 } 项仅来自共同出现

journal.window.entities.copy.conn.summary.calendar = { $slot1 } 项仅来自你的日历

journal.window.entities.copy.conn.with.you.eyebrow = 与你

journal.window.entities.copy.conn.with.you.failed = 现在无法检查你自己和这个实体之间的历史。

journal.window.entities.copy.conn.with.you.toggle = 查看条目 ›

journal.window.entities.copy.detach.confirm = 将 { $slot1 } 排除在 { $slot2 } 之外？它仍在你的 journal 里，你可以随时重新添加。

journal.window.entities.copy.detach.done = 已排除在 { $slot1 } 之外。{ $slot2 } 仍在你的 journal 里。

journal.window.entities.copy.detach.find.action = 在你的 journal 里查找 →

journal.window.entities.copy.detach.reattach.action = 重新添加 →

journal.window.entities.copy.detected.all.hidden = 这里最近检测到的都已隐藏。

journal.window.entities.copy.detected.empty = 这里还没有内容。随着你往 journal 里添加内容，这里会显示人、地点和事物。

journal.window.entities.copy.detected.hidden.badge = 已隐藏

journal.window.entities.copy.detected.hidden.count = { $slot1 } 个名称在 { $slot2 } 中已隐藏

journal.window.entities.copy.detected.hidden.count.one = 1 个名称在 { $slot1 } 中已隐藏

journal.window.entities.copy.detected.hidden.heading = 在 { $slot1 } 中已隐藏

journal.window.entities.copy.detected.hidden.last = 最近检测到 { $slot1 }

journal.window.entities.copy.detected.hidden.lede = 已隐藏的名称会留在你的 journal 里，无论再次出现多少次，都仍会隐藏。在这里检测到该名称的记录不会出现在搜索结果里，已连接的智能体也无法访问这些记录。你的 journal 不会把该名称加入这个分面。

journal.window.entities.copy.detected.hidden.show = 显示已隐藏

journal.window.entities.copy.detected.hidden.stop.show = 停止显示已隐藏

journal.window.entities.copy.detected.hide.action = 隐藏 { $slot1 }（仅在 { $slot2 } 中）

journal.window.entities.copy.detected.hide.done = { $slot1 } 已在 { $slot2 } 中隐藏。

journal.window.entities.copy.detected.hide.done.detail = 无论再次出现多少次，这个名称仍会保持隐藏。

journal.window.entities.copy.detected.hide.failed = 无法隐藏 { $slot1 }。没有任何改动。

journal.window.entities.copy.detected.hide.no.search = 搜索和已连接的智能体仍可能在这个分面里找到该名称的检测记录。

journal.window.entities.copy.detected.hide.try.again = 重试

journal.window.entities.copy.detected.still.hidden = { $slot1 } 仍然匹配 { $slot2 }（已隐藏的实体）。

journal.window.entities.copy.detected.still.hidden.open = 打开 { $slot1 }

journal.window.entities.copy.detected.unhide = 取消隐藏

journal.window.entities.copy.detected.unhide.failed = 无法取消隐藏 { $slot1 }。没有任何改动。

journal.window.entities.copy.detected.unreadable = 这里无法显示检测结果。你的 journal 无法读取你在这个分面里隐藏了哪些名称。

journal.window.entities.copy.faces.busy = 你的 journal 正在处理人脸数据，所以没有任何改动。

journal.window.entities.copy.faces.change = 更改头像

journal.window.entities.copy.faces.changed = 页面加载后，这项内容发生了变化，因此未能撤销。

journal.window.entities.copy.faces.chosen.alt = { $slot1 } 的头像

journal.window.entities.copy.faces.confirmed.lede = 你为 { $slot1 } 选择了这个头像。

journal.window.entities.copy.faces.disabled = 头像建议已关闭，所以没有任何改动。

journal.window.entities.copy.faces.dismissed.lede = 你选择不为 { $slot1 } 设置头像。如果发现其他可能是 { $slot2 } 的人脸，这里可能会显示。

journal.window.entities.copy.faces.done.chosen = 已为 { $slot1 } 保存头像。

journal.window.entities.copy.faces.done.dismissed = { $slot1 } 没有头像。

journal.window.entities.copy.faces.done.rejected = 好，那个不是 { $slot1 }。

journal.window.entities.copy.faces.face.alt = { $slot1 } 当天会议里的一张人脸，可能是 { $slot2 }

journal.window.entities.copy.faces.facet.hint = 为 { $slot1 } 选择头像

journal.window.entities.copy.faces.failed = 未能保存。

journal.window.entities.copy.faces.from.day = 来自 { $slot1 } 当天的会议

journal.window.entities.copy.faces.gone = 那张人脸已经不可用。

journal.window.entities.copy.faces.heading = 头像

journal.window.entities.copy.faces.load.failed = 无法加载这些人脸。

journal.window.entities.copy.faces.merge.reason = 你的会议里的人脸表明，这几个可能是同一个人。

journal.window.entities.copy.faces.none = 这些都不是

journal.window.entities.copy.faces.not.them = 不是 { $slot1 }

journal.window.entities.copy.faces.possible.lede = 这些来自你的会议的人脸可能是 { $slot1 }。在你选定之前，都不会被使用。

journal.window.entities.copy.faces.possible.title = 为 { $slot1 } 选择头像

journal.window.entities.copy.faces.refresh = 刷新

journal.window.entities.copy.faces.remove = 不使用头像

journal.window.entities.copy.faces.retry = 重试

journal.window.entities.copy.faces.see.others = 另选一个

journal.window.entities.copy.faces.settings.link = 在设置中打开头像建议

journal.window.entities.copy.faces.show.again = 撤销

journal.window.entities.copy.faces.source.anchored = 在姓名旁边

journal.window.entities.copy.faces.source.box = 在对方的视频卡片里

journal.window.entities.copy.faces.stale = 页面加载后，这项内容发生了变化，所以没有保存。

journal.window.entities.copy.faces.suggested.badge = 建议

journal.window.entities.copy.faces.suggested.lede = 你的 journal 从你的会议录像中选出了这张人脸。你同意之前，这只是一项建议。

journal.window.entities.copy.faces.suggested.lede.photos = 你的 journal 从你的会议里选了这个头像。在你同意之前，这只是一个建议。

journal.window.entities.copy.faces.suggested.title = 这是 { $slot1 } 吗？

journal.window.entities.copy.faces.unconfirmed.alt = 会议里的一张人脸，可能是 { $slot1 }，未确认

journal.window.entities.copy.faces.unconfirmed.badge = 未确认

journal.window.entities.copy.faces.undo = 撤销

journal.window.entities.copy.faces.undone = 已撤销。

journal.window.entities.copy.faces.use = 使用这个头像

journal.window.entities.copy.faces.yes = 是，使用这个头像

journal.window.entities.copy.grid.clear.range = 清除范围

journal.window.entities.copy.grid.day.one = 天

journal.window.entities.copy.grid.day.other = 天

journal.window.entities.copy.grid.default.day = 最近一天：{ $slot1 }

journal.window.entities.copy.grid.lede = { $slot1 } 个{ $slot2 }，跨 { $slot3 } { $slot4 }

journal.window.entities.copy.grid.range = { $slot1 } – { $slot2 }

journal.window.entities.copy.grid.show.all = 显示全部 { $slot1 } 个{ $slot2 }

journal.window.entities.copy.grid.title = 笔记分布

journal.window.entities.copy.grid.unit.none = 还没有

journal.window.entities.copy.grid.unit.one = 笔记

journal.window.entities.copy.grid.unit.other = 笔记

journal.window.entities.copy.hide.pane.help = 把这个实体移到已隐藏列表后，你可以在那里取消隐藏。已保存的笔记和在各分面中检测到该名称的记录不会出现在搜索结果中，已连接的智能体也无法访问这些内容。

journal.window.entities.copy.obs.disclosure = 显示最近的 { $slot1 } 条，共 { $slot2 } 条笔记

journal.window.entities.copy.obs.empty = 还没有与 { $slot1 } 相关的内容。

journal.window.entities.copy.obs.heading = 笔记

journal.window.entities.copy.obs.load.failed = 无法加载这些笔记。重试 →

journal.window.entities.copy.obs.source.link.title = 查看这一天

journal.window.entities.copy.scope.empty.action = 显示你的整个 journal

journal.window.entities.copy.scope.empty.body = 随着你的 journal 在这个分面里保存与人、地点或项目有关的信息，这里就会显示相应的实体。

journal.window.entities.copy.scope.empty.title = { $slot1 } 里还没有内容。

journal.window.entities.copy.scope.facet.missing = 那个分面已经不在你的 journal 里了，所以这里是你的整个 journal。

journal.window.entities.copy.scope.showing = 显示

journal.window.entities.copy.trust.action.failed = 那次实体更改没有完成。

journal.window.entities.copy.trust.heading = 合并与别名

journal.window.entities.copy.trust.history.change = { $slot1 } → { $slot2 }

journal.window.entities.copy.trust.history.empty = 还没有可用的身份历史。

journal.window.entities.copy.trust.history.heading = 版本历史

journal.window.entities.copy.trust.history.suggested.by = 由 { $slot1 } 建议

journal.window.entities.copy.trust.history.summary = { $slot1 } · { $slot2 } · { $slot3 }

journal.window.entities.copy.trust.identity.none = 没有先前的身份

journal.window.entities.copy.trust.identity.summary = { $slot1 } · { $slot2 } · 别名：{ $slot3 }

journal.window.entities.copy.trust.load.failed = 无法加载合并详细信息。重试。

journal.window.entities.copy.trust.merge.action = 预览合并

journal.window.entities.copy.trust.merge.confirm = 把 { $slot1 } 合并到 { $slot2 }？合并无法撤销。

journal.window.entities.copy.trust.merge.confirm.action = 确认合并

journal.window.entities.copy.trust.merge.done = 已合并。

journal.window.entities.copy.trust.merge.label = 合并到

journal.window.entities.copy.trust.preview.counts = 新增的声音样本：{ $slot1 } · 合并后的样本：{ $slot2 } · 被合并名称下的笔记：{ $slot3 } · 更改的说话人标签：{ $slot4 } · 更改的活动记录：{ $slot5 }

journal.window.entities.copy.trust.preview.summary = 新增的别名：{ $slot1 } · 新增的电子邮件地址：{ $slot2 }

journal.window.entities.copy.trust.restore.action = 恢复这个版本

journal.window.entities.copy.trust.restore.confirm = 恢复这个版本中的身份？当前身份会留在历史里。

journal.window.entities.copy.trust.suggestion.summary = { $slot1 } → { $slot2 } · { $slot3 }

journal.window.entities.copy.trust.suggestions.empty = 没有未处理的合并建议涉及这个实体。

journal.window.entities.copy.trust.suggestions.heading = 未处理的合并建议

journal.window.entities.copy.voice.changed = 那个样本已更改。移除前先刷新列表。

journal.window.entities.copy.voice.empty = 没有为这个人保存声音样本。

journal.window.entities.copy.voice.error = 无法读取或更改那些声音样本。重试。

journal.window.entities.copy.voice.heading = 声音样本

journal.window.entities.copy.voice.loading = 正在加载声音样本…

journal.window.entities.copy.voice.more = 显示更多

journal.window.entities.copy.voice.open = 打开录音文件

journal.window.entities.copy.voice.owner.notice = 你的声音在说话人页单独管理，与其他人的声音样本分开。

journal.window.entities.copy.voice.owner.open.speakers = 打开说话人

journal.window.entities.copy.voice.remove = 移除

journal.window.entities.copy.voice.remove.cancel = 保留样本

journal.window.entities.copy.voice.remove.confirm = 移除样本

journal.window.entities.copy.voice.remove.last.confirm = 移除最后一个样本

journal.window.entities.copy.voice.remove.title = 移除这个声音样本？

journal.window.entities.copy.voice.retry = 重试

journal.window.entities.curation.browse.bridge.add = 添加线索

journal.window.entities.curation.browse.bridge.empty = { $facet_name } 里还没有名称。

journal.window.entities.curation.browse.bridge.listed = { $quantity ->
    *[other] 这些名称里有 { $count } 个是线索，帮助把时刻归入 { $facet_name }。
}

journal.window.entities.curation.browse.bridge.review = 检查线索

journal.window.entities.curation.browse.bridge.shared = 还没有来自 { $facet_name } 的名称被用作线索。

journal.window.entities.curation.browse.bridge.why = 查看原因

journal.window.entities.curation.facets.add.back = 重新添加

journal.window.entities.curation.facets.add.back.tip.none = 把 { $entity_name } 重新添加到 { $facet_name }

journal.window.entities.curation.facets.add.back.tip.notes = { $quantity ->
    *[other] 恢复 { $count } 条来自 { $facet_name } 的已保存笔记
}

journal.window.entities.curation.facets.add.context = 添加上下文

journal.window.entities.curation.facets.add.submit = 添加

journal.window.entities.curation.facets.add.trigger = + 添加到分面

journal.window.entities.curation.facets.clue.pill = 用于 { $facet_name } 的线索

journal.window.entities.curation.facets.clues.link = 线索列表

journal.window.entities.curation.facets.context.placeholder = 关于 { $entity_name } 和这个分面的关系的可选笔记

journal.window.entities.curation.facets.edit.context = 编辑上下文

journal.window.entities.curation.facets.keep.out = 排除

journal.window.entities.curation.facets.kept.out.label = 排除于：

journal.window.entities.curation.facets.move = 移动到…

journal.window.entities.curation.facets.none.active = 当前不在任何分面中。

journal.window.entities.curation.facets.subtitle = { $entity_name } 在你的 journal 里的归属。如果某个分面把 { $entity_name } 用作该分面的前 20 个线索之一，下面会标出。

journal.window.entities.curation.lifecycle.delete.button = 删除

journal.window.entities.curation.lifecycle.delete.desc = 把 { $entity_name } 和任何已保存的笔记移到回收站。在被抹掉之前，你可以恢复它们。如果这个名称在以后再次出现，你的 journal 可以再次检测到它。要避免这种情况，改用“隐藏”。

journal.window.entities.curation.lifecycle.delete.hide.instead = 改为隐藏

journal.window.entities.curation.lifecycle.delete.title = 删除到回收站

journal.window.entities.curation.lifecycle.heading = 隐藏或删除

journal.window.entities.curation.lifecycle.hidden.banner = { $entity_name } 已隐藏。在你取消隐藏 { $entity_name } 之前，关于 { $entity_name } 的已保存笔记和在各分面中检测到该名称的记录不会出现在搜索结果或线索中，已连接的智能体也无法访问这些内容。

journal.window.entities.curation.lifecycle.hide.button = 隐藏

journal.window.entities.curation.lifecycle.hide.desc = 把 { $entity_name } 从所有分面和线索中移除。关于 { $entity_name } 的已保存笔记和在各分面中检测到该名称的记录不会出现在搜索结果中，已连接的智能体也无法访问这些内容。你的 journal 不会恢复该名称，也不会在这些分面里显示它。你可以随时在已隐藏列表中取消隐藏 { $entity_name }。

journal.window.entities.curation.lifecycle.hide.title = 从你的 journal 隐藏

journal.window.entities.curation.lifecycle.unhide.button = 取消隐藏

journal.window.entities.curation.notes.add.facet.label = 在

journal.window.entities.curation.notes.add.placeholder = 写一条关于 { $entity_name } 的笔记，让你的 journal 记住这件事

journal.window.entities.curation.notes.add.submit = 保存笔记

journal.window.entities.curation.notes.add.trigger = + 添加笔记

journal.window.entities.curation.notes.edit.cancel = 取消

journal.window.entities.curation.notes.edit.helper = 每日更新不会覆盖你编辑过的笔记。重新读取较早日期的内容也不会恢复原来的措辞。

journal.window.entities.curation.notes.edit.save = 保存

journal.window.entities.curation.notes.edited.tag = 已编辑

journal.window.entities.curation.notes.error.hide = 无法隐藏笔记。重试。

journal.window.entities.curation.notes.error.move = 无法移动笔记。重试。

journal.window.entities.curation.notes.error.restore = 无法恢复笔记。重试。

journal.window.entities.curation.notes.error.save = 无法保存笔记。重试。

journal.window.entities.curation.notes.filter.all = 全部（{ $count }）

journal.window.entities.curation.notes.hidden.restore = 恢复

journal.window.entities.curation.notes.hidden.summary = { $quantity ->
    *[other] { $count } 条已隐藏笔记
}

journal.window.entities.curation.notes.hide.toast = 这条笔记已隐藏，不会出现在笔记列表、搜索结果或线索中。

journal.window.entities.curation.notes.hide.undo = 撤销

journal.window.entities.curation.notes.menu.edit = 编辑

journal.window.entities.curation.notes.menu.hide = 隐藏笔记

journal.window.entities.curation.notes.menu.label = 笔记操作

journal.window.entities.curation.notes.menu.move = 移动到…

journal.window.entities.curation.notes.move.effect = 把这条笔记移到 { $to_facet }。如果 { $entity_name } 还不在 { $to_facet } 里，也会把这个名称添加到那里。

journal.window.entities.curation.notes.move.heading = 把这条笔记移到

journal.window.entities.delete.all.items.gone = { $removed_quantity ->
    *[other] 这里已不再列出所选项。
}

journal.window.entities.delete.couldn.t.erase.that = 无法抹掉那个实体

journal.window.entities.delete.couldn.t.recover.that = 无法恢复那个实体

journal.window.entities.delete.detail.action.help = { $action_start }删除{ $action_end } { $description_start }会把这个实体移到回收站，在被抹掉之前你可以恢复它。{ $description_end }

journal.window.entities.delete.erased.from.your.journal = { $total_quantity ->
    *[other] 已从你的 journal 抹掉 { $total } 个实体
}

journal.window.entities.delete.erased.of = { $processed_quantity ->
    *[other] 已抹掉 { $processed } 个，共 { $total_quantity ->
        *[other] { $total }
    } 个
}

journal.window.entities.delete.facet.many.its.place.and.notes.in = { $facets_quantity ->
        *[other] 在 { $facets } 个分面中的归属和笔记
    }

journal.window.entities.delete.gone.more.many.more.are.no.longer.listed = { $gone_quantity ->
    *[other] 另外 { $gone } 个不再列在这里。
}

journal.window.entities.delete.items.find.after.failed.erase = { $remaining_quantity ->
    *[other] 在下面或回收站里查找。
}

journal.window.entities.delete.many.delete.entities = { $total_quantity ->
    *[other] 删除 { $total } 个实体？
}

journal.window.entities.delete.many.erase.entities.now = { $total_quantity ->
    *[other] 立即抹掉 { $total } 个实体？
}

journal.window.entities.delete.marked.many.couldn.t.be.moved.and = { $remaining_quantity ->
    *[other] { $remaining } 个无法移动，已在下面标出。
}

journal.window.entities.delete.more.and.more = { $more_quantity ->
    *[other] 以及另外 { $more } 个
}

journal.window.entities.delete.moved.of.to.the = { $processed_quantity ->
    *[other] 已把 { $processed } 个移到回收站，共 { $total_quantity ->
        *[other] { $total }
    } 个
}

journal.window.entities.delete.moved.to.the.trash = { $total_quantity ->
    *[other] 已把 { $total } 个实体移到回收站
}

journal.window.entities.delete.none.still.many.are.still.in.your.journal = { $remaining_quantity ->
    *[other] 还有 { $remaining } 项仍在你的 journal 里，并已在下方标出。
}

journal.window.entities.delete.noun.erased.from.your.journal = 实体已从你的 journal 抹掉

journal.window.entities.delete.other.items.gone = { $other_quantity ->
    *[other] 其余的不再列在这里。
}

journal.window.entities.delete.partial.items.not.erased = { $remaining_quantity ->
    *[other] 其余的没有被抹掉。在下面或回收站里查找。
}

journal.window.entities.delete.partial.items.not.recovered = { $remaining_quantity ->
    *[other] 其余的仍在回收站里。你可以从那里重试。
}

journal.window.entities.delete.pick.label.select.name = 选择 { $entity_name }

journal.window.entities.delete.recovered.count = { $total_quantity ->
    *[other] 已恢复 { $total } 个实体
}

journal.window.entities.delete.recovered.of = { $processed_quantity ->
    *[other] 已恢复 { $processed } 个，共 { $total_quantity ->
        *[other] { $total }
    } 个
}

journal.window.entities.delete.recovered.one = 实体已恢复

journal.window.entities.delete.selected.selected = { $selected_quantity ->
    *[other] 已选择 { $selected } 个
}

journal.window.entities.delete.still.many.couldn.t.be.moved.and = { $remaining_quantity ->
    *[other] 有 { $remaining } 项未能移到回收站，仍留在你的 journal 里，并已在下方标出。
}

journal.window.entities.detail.aliases.other.names = 别名：{ $aliases }

journal.window.entities.detail.facets.count = { $facets_quantity ->
    *[other] { $facets } 个分面
}

journal.window.entities.detail.hero.clue.title = 这个名称有助于将时刻归入 { $facet }。

journal.window.entities.detail.id.description = 这个名称看起来像 ID。

journal.window.entities.detail.last.mentioned.date = 最近提到：{ $day }

journal.window.entities.detail.last.mentioned.full.day = 最近提到：{ $day }

journal.window.entities.detail.last.message.date = 最近消息：{ $day }

journal.window.entities.detail.last.spoke.or.met.date = 最近说过话或见过面：{ $day }

journal.window.entities.detected.hidden.heading = 在 { $facet_name } 中已隐藏

journal.window.entities.detected.hidden.in.facet = { $hidden_quantity ->
    *[other] { $hidden } 个名称已在 { $facet_name } 中隐藏
}

journal.window.entities.detected.hidden.last.detected = 最近检测到 { $day }

journal.window.entities.detected.hidden.reappeared = { $entity_name } 仍然匹配 { $matched_name }，这是一个已隐藏的实体。

journal.window.entities.detected.hidden.reappeared.open = 打开 { $matched_name }

journal.window.entities.detected.hide.action = 在 { $facet_name } 中隐藏 { $entity_name }

journal.window.entities.detected.hide.done = { $entity_name } 已在 { $facet_name } 中隐藏。

journal.window.entities.detected.hide.failed = 无法隐藏 { $entity_name }。没有任何更改。

journal.window.entities.detected.page.range = { $total_quantity ->
    *[other] 显示 { $first }–{ $last }，共 { $total } 个检测到的实体
}

journal.window.entities.detected.unhide.failed = 无法取消隐藏 { $entity_name }。没有任何更改。

journal.window.entities.edit.type.leave.person.warning = 把此条目的类型从“人”改为其他类型，会关闭自动说话人匹配和头像的人脸匹配。已保存的样本会留在你的 journal 里，改回“人”后仍可使用。

journal.window.entities.entity.delete.copy.again.if.your.journal.finds.it.again = 如果以后你的 journal 再次找到这个名称，会把它添加为新实体。

journal.window.entities.entity.delete.copy.again.many.any.of.them.your.journal.finds = 你的 journal 以后再次找到其中任何一个，都会把它添加为一个新实体。

journal.window.entities.entity.delete.copy.back.back = 返回

journal.window.entities.entity.delete.copy.busy.something.else.is.changing.it.right = 现在有别的操作正在更改这项内容。一分钟后重试。

journal.window.entities.entity.delete.copy.busy.something.else.is.changing.this.right = 现在有别的操作正在更改这项内容，所以这一项没有被移动。一分钟后重试。

journal.window.entities.entity.delete.copy.busy.something.else.is.changing.this.right.variant2 = 现在有别的操作正在更改这项内容，所以这一项没有被抹掉。一分钟后重试。

journal.window.entities.entity.delete.copy.button.delete = 删除

journal.window.entities.entity.delete.copy.cancel.cancel = 取消

journal.window.entities.entity.delete.copy.delete.delete = 删除

journal.window.entities.entity.delete.copy.details.its.details.and.version.history = 详细信息和版本历史

journal.window.entities.entity.delete.copy.done.done = 完成

journal.window.entities.entity.delete.copy.erase.now.erase.now = 立即抹掉

journal.window.entities.entity.delete.copy.facet.one.its.place.and.notes.in.facet = 在 1 个分面中的归属和笔记

journal.window.entities.entity.delete.copy.facet.unknown.its.place.and.notes.in.each = 在各分面中的归属和笔记

journal.window.entities.entity.delete.copy.gone.it.s.no.longer.in.your = 这项内容已不在你的 journal 里。

journal.window.entities.entity.delete.copy.last.facet.your.journal.needs.at.least.one = 你的 journal 至少需要一个未静音的分面。

journal.window.entities.entity.delete.copy.lead.this.erases.the.entity.s.own = 这会抹掉这个实体自己的：

journal.window.entities.entity.delete.copy.lead.this.moves.the.entity.s.own = 这会移动这个实体自己的：

journal.window.entities.entity.delete.copy.move.to.trash.move.to.trash = 移到回收站

journal.window.entities.entity.delete.copy.open.trash.open.trash = 打开回收站

journal.window.entities.entity.delete.copy.other.this.wasn.t.erased.try.again = 这项内容未能抹掉。重试。

journal.window.entities.entity.delete.copy.other.this.wasn.t.moved.try.again = 这项内容未能移到回收站。重试。

journal.window.entities.entity.delete.copy.own.many.this.erases.each.one.s.own = 这会抹掉每个实体自己的详细信息、版本历史、在各分面中的归属和笔记，以及你的 journal 留着的关于它们声音的内容，如有。

journal.window.entities.entity.delete.copy.own.many.this.moves.each.one.s.own = 这会移动每个实体自己的详细信息、版本历史、在各分面中的归属和笔记，以及你的 journal 留着的关于它们声音的内容，如有。

journal.window.entities.entity.delete.copy.principal.this.is.you.so.it.can = 这是你，你自己的实体无法删除。

journal.window.entities.entity.delete.copy.reach.it.leaves.your.journal.now.and = 这个实体现在会离开你的 journal，而且无法恢复。

journal.window.entities.entity.delete.copy.reach.it.leaves.your.journal.now.and.variant2 = 这个实体现在会离开你的 journal，在回收站里等待抹掉。在那之前，你可以恢复这个实体。

journal.window.entities.entity.delete.copy.reach.many.they.leave.your.journal.now.and = 它们现在会离开你的 journal，而且无法恢复。

journal.window.entities.entity.delete.copy.reach.many.they.leave.your.journal.now.and.variant2 = 它们现在会离开你的 journal，在回收站里等待，然后被抹掉。在那之前你可以逐个恢复它们。

journal.window.entities.entity.delete.copy.record.damaged.your.journal.couldn.t.update.its = 你的 journal 无法更新它的实体记录。没有任何内容被移动。

journal.window.entities.entity.delete.copy.record.damaged.your.journal.couldn.t.update.its.variant2 = 你的 journal 无法更新它的实体记录。没有任何内容被抹掉。

journal.window.entities.entity.delete.copy.record.damaged.your.journal.couldn.t.update.its.variant3 = 你的 journal 无法更新它的实体记录，所以没有移动这一项。

journal.window.entities.entity.delete.copy.record.damaged.your.journal.couldn.t.update.its.variant4 = 你的 journal 无法更新它的实体记录，所以没有抹掉这一项。

journal.window.entities.entity.delete.copy.recover.recover = 恢复

journal.window.entities.entity.delete.copy.select.all.page.select.all.on.this.page = 全选本页

journal.window.entities.entity.delete.copy.select.all.select.all = 全选

journal.window.entities.entity.delete.copy.select.select = 选择

journal.window.entities.entity.delete.copy.stays.many.transcripts.summaries.and.activities.elsewhere.in = 你的 journal 里其他地方的转写、摘要和活动不会被抹掉，并且仍可能提到它们。

journal.window.entities.entity.delete.copy.stays.many.transcripts.summaries.and.activities.elsewhere.in.variant2 = 你的 journal 里其他地方的转写、摘要和活动仍留在原处，并且仍可能提到它们。

journal.window.entities.entity.delete.copy.stays.transcripts.summaries.and.activities.elsewhere.in = 你的 journal 里其他地方的转写、摘要和活动不会被抹掉，并且仍可能提到这个名称。

journal.window.entities.entity.delete.copy.stays.transcripts.summaries.and.activities.elsewhere.in.variant2 = 你的 journal 里其他地方的转写、摘要和活动仍留在原处，并且仍可能提到这个名称。

journal.window.entities.entity.delete.copy.voice.unknown.what.your.journal.keeps.about.its = 已保存的声音，如有

journal.window.entities.entity.delete.copy.voice.what.your.journal.keeps.about.its = 已保存的声音

journal.window.entities.faces.chosen.alt = { $entity_name } 的头像

journal.window.entities.faces.confirmed.lede = 你为 { $entity_name } 选择了这张头像。

journal.window.entities.faces.dismissed.lede = 你选择不为 { $entity_name } 设置头像。如果以后发现其他可能是 { $entity_name } 的人脸，这里可能会显示。

journal.window.entities.faces.done.chosen = 已为 { $entity_name } 保存头像。

journal.window.entities.faces.done.dismissed = { $entity_name } 没有头像。

journal.window.entities.faces.done.rejected = 好，这个不是 { $entity_name }。

journal.window.entities.faces.face.alt = 来自 { $day } 的会议中可能是 { $entity_name } 的一张人脸

journal.window.entities.faces.facet.hint = 为 { $entity_name } 选择头像

journal.window.entities.faces.from.day = 来自 { $day } 的会议

journal.window.entities.faces.from.photo.day = 来自 { $day } 的照片

journal.window.entities.faces.meeting.alt.photos = 来自 { $day } 的会议中可能是 { $entity_name } 的一张头像

journal.window.entities.faces.not.them = 不是 { $entity_name }

journal.window.entities.faces.photo.alt = 来自 { $day } 的照片中可能是 { $entity_name } 的一张头像

journal.window.entities.faces.possible.lede = 这些来自你的会议的人脸可能是 { $entity_name }。在你选定一个之前，都不会使用。

journal.window.entities.faces.possible.lede.photos = 这些来自你的会议或照片的头像可能是 { $entity_name }。在你选定一个之前，都不会使用。

journal.window.entities.faces.possible.title = 为 { $entity_name } 选择头像

journal.window.entities.faces.suggested.title = 这是 { $entity_name } 吗？

journal.window.entities.faces.unconfirmed.alt = 会议中可能是 { $entity_name } 的一张人脸，未确认

journal.window.entities.faces.unconfirmed.alt.photos = 会议或照片中可能是 { $entity_name } 的一张头像，未确认

journal.window.entities.facet.detach.confirm = 把 { $entity_name } 排除在 { $facet_name } 之外？你的 journal 里不会移除任何内容，你可以随时把 { $entity_name } 重新添加回来。

journal.window.entities.facet.detach.confirm.many = { $total_quantity ->
        *[other] 把 { $total } 个实体排除在 { $facet_name } 之外？你的 journal 里不会移除任何内容，你可以随时重新添加。
    }

journal.window.entities.facet.detach.done = 已排除在 { $facet_name } 之外。{ $entity_name } 仍在你的 journal 里。

journal.window.entities.facet.detach.set.done = { $total_quantity ->
        *[other] 已把 { $total } 个实体排除在 { $facet_name } 之外。你的 journal 里没有移除任何内容。
    }

journal.window.entities.facet.detach.set.none = 无法将任何所选项排除在 { $facet_name } 之外。

journal.window.entities.facet.detach.set.part = { $total_quantity ->
        *[other] 已把 { $done } 个实体（共 { $total } 个）排除在 { $facet_name } 之外。
    }

journal.window.entities.facet.detach.set.still = { $remaining_quantity ->
        *[other] { $remaining } 个未更改，且仍处于选中状态，你可以重试。
    }

journal.window.entities.facet.empty.heading = { $facet_name } 里还没有内容。

journal.window.entities.facet.membership.list = 在 { $leading_facets } 和 { $final_facet } 中

journal.window.entities.facet.membership.single = 在 { $facet_name } 中

journal.window.entities.field.label.alternative.names.akas = 别名（又称）

journal.window.entities.field.label.description = 描述

journal.window.entities.field.label.name = 名称

journal.window.entities.field.label.type = 类型

journal.window.entities.field.placeholder.alias1.alias2.alias3 = 别名1, 别名2, 别名3

journal.window.entities.field.placeholder.e.g.lead.engineer.on.the = 例如，该项目的首席工程师、销售的主要联系人…

journal.window.entities.field.placeholder.enter.description = 输入描述…

journal.window.entities.field.placeholder.search.entities = 搜索实体…

journal.window.entities.field.placeholder.type.a.name.to.find.it = 输入名称以找到它

journal.window.entities.folder.all = 全部

journal.window.entities.folder.companies = 组织

journal.window.entities.folder.duplicates = 可能的重复项

journal.window.entities.folder.hidden = 已隐藏

journal.window.entities.folder.other = 其他

journal.window.entities.folder.people = 人

journal.window.entities.folder.projects = 项目

journal.window.entities.folder.places = 地点

journal.window.entities.places.folder.note = 在你的 journal 里出现过的地点，不管你当时是否在那里。

journal.window.entities.connections.came.up.word = 在相同条目中

journal.window.entities.connections.came.up.you = 与你出现在相同条目中

journal.window.entities.connections.came.up.disclosure = { $names_quantity ->
   *[other] { $names } 个在相同条目中出现的名称
}

journal.window.entities.folder.tools = 工具

journal.window.entities.heading.couldn.t.load.entities = 无法加载实体

journal.window.entities.heading.that.search.couldn.t.be.run = 无法运行该搜索

journal.window.entities.heading.this.entity.couldn.t.be.loaded = 无法加载这个实体

journal.window.entities.hide.already.absent.count = { $existing_quantity ->
    *[other] { $existing } 个此前已隐藏或已不在。
}

journal.window.entities.hide.detail.action.help = { $action_start }隐藏{ $action_end } { $description_start }会把这个实体移到已隐藏列表，你可以在那里取消隐藏。已保存的笔记和在各分面中检测到该名称的记录不会出现在搜索结果中，已连接的智能体也无法访问这些内容。{ $description_end }

journal.window.entities.hide.done.count = { $hidden_quantity ->
    *[other] 已隐藏 { $hidden } 个实体。
}

journal.window.entities.hide.partial = { $remaining_quantity ->
    *[other] 已隐藏 { $hidden_quantity ->
        *[other] { $hidden }
    } 个，共 { $total_quantity ->
        *[other] { $total }
    } 个。其余的没有被隐藏。
}

journal.window.entities.hide.paused.records = { $records_quantity ->
    *[other] 隐藏已暂停：你的 journal 里有 { $records } 条记录无法读取（{ $paths }）。
}

journal.window.entities.hide.progress = { $done_quantity ->
    *[other] 正在隐藏… { $done } 个，共 { $total_quantity ->
        *[other] { $total }
    } 个
}

journal.window.entities.hide.record.error = 无法隐藏它们：你的 journal 里有一条记录无法读取（{ $record_detail }）。

journal.window.entities.hide.selection.count = { $selected_quantity ->
    *[other] 隐藏 { $selected } 个
}

journal.window.entities.hide.selection.progress = { $done_quantity ->
    *[other] 正在隐藏… { $done } 个，共 { $total_quantity ->
        *[other] { $total }
    } 个
}

journal.window.entities.hide.undo.done = { $restored_quantity ->
    *[other] 已放回 { $restored } 个实体。
}

journal.window.entities.hide.undo.partial = { $failed_quantity ->
    *[other] 已放回 { $restored_quantity ->
        *[other] { $restored }
    } 个，共 { $total_quantity ->
        *[other] { $total }
    } 个。{ $failed } 个无法放回；仍在“已隐藏”里。
}

journal.window.entities.hide.undo.progress = { $restored_quantity ->
    *[other] 正在放回… { $restored } 个，共 { $total_quantity ->
        *[other] { $total }
    } 个
}

journal.window.entities.hide.undo.records.missing.one.entity = { $records_quantity ->
        *[other] 部分分面关联可能未能恢复：你的 journal 里有 { $records } 条记录无法读取（{ $paths }）。
    }

journal.window.entities.hide.undo.records.missing.several.entities = { $records_quantity ->
    *[other] 部分已恢复的实体可能缺少原有的分面关联：你的 journal 里有 { $records } 条记录无法读取（{ $paths }）。
}

journal.window.entities.hide.undo.stopped = { $restored_quantity ->
    *[other] 撤销在放回 { $restored } 个（共 { $total_quantity ->
        *[other] { $total }
    } 个）后停止。其余的仍在“已隐藏”里。
}

journal.window.entities.link.label.back.to.entities = ← 返回实体

journal.window.entities.link.label.edit = 编辑

journal.window.entities.link.label.in.all.facets = 在所有分面中 →

journal.window.entities.list.heading.facet = { $facet_name } 中的实体

journal.window.entities.list.last.mentioned.short.day = 最近提到 { $day }

journal.window.entities.list.page.range = { $first }–{ $last }，共 { $total }

journal.window.entities.list.results.count = { $matched_quantity ->
    *[other] { $matched } 个，共 { $total_quantity ->
        *[other] { $total } 个实体
    }
}

journal.window.entities.list.select.all.count = { $total_quantity ->
    *[other] 全选 { $total } 个
}

journal.window.entities.list.selected.count = { $selected_quantity ->
   *[other] 已选择 { $selected } 个，共 { $total_quantity ->
       *[other] { $total }
    } 个
}

journal.window.entities.list.sort.name = 按名称

journal.window.entities.list.sort.recent = 最近

journal.window.entities.list.sort.type = 按类型

journal.window.entities.merge.confirm.none = 合并

journal.window.entities.merge.confirm.selection = { $selected_quantity ->
    *[other] 合并 { $selected } 个
}

journal.window.entities.merge.evidence.meeting.photos = 会议照片表明这些可能是同一个人。

journal.window.entities.merge.evidence.name.variant = 两个名称相似

journal.window.entities.merge.evidence.same.email = 两者使用相同的电子邮件地址

journal.window.entities.merge.evidence.shared.alias = 两者都使用同一个名称

journal.window.entities.merge.keep.done = { $total_quantity ->
    *[other] 已将 { $total } 对保持分开。
}

journal.window.entities.merge.keep.none = 保持分开

journal.window.entities.merge.keep.partial = { $failed_quantity ->
    *[other] 已将 { $processed_quantity ->
        *[other] { $processed }
    } 对保持分开，共 { $total_quantity ->
        *[other] { $total } 对
    }。{ $failed } 对仍在列表中。
}

journal.window.entities.merge.keep.selection = { $selected_quantity ->
    *[other] 将 { $selected } 对保留为不同实体
}

journal.window.entities.merge.merge.done = { $total_quantity ->
    *[other] 已合并 { $total } 对。
}

journal.window.entities.merge.merge.partial = { $failed_quantity ->
    *[other] 已合并 { $processed_quantity ->
        *[other] { $processed }
    } 对，共 { $total_quantity ->
        *[other] { $total } 对
    }。{ $failed } 对无法合并。
}

journal.window.entities.merge.pair.confirm.aria = { $pairs_quantity ->
    *[other] 合并 { $pairs } 对？
}

journal.window.entities.merge.pair.confirm.heading = { $pairs_quantity ->
    *[other] 合并 { $pairs } 对？
}

journal.window.entities.merge.preview.direction = { $source_name } 合并到 { $target_name }

journal.window.entities.merge.preview.direction.keep.aka = { $source_name } 合并到 { $target_name } · 保留“{ $source_name }”作为另一个名称

journal.window.entities.merge.preview.failed = 无法加载合并预览。未做任何更改。

journal.window.entities.merge.progress = { $done_quantity ->
    *[other] 正在合并… { $done } 个，共 { $total_quantity ->
        *[other] { $total }
    } 个
}

journal.window.entities.merge.progress.initial = { $total_quantity ->
    *[other] 正在合并… 0 个，共 { $total } 个
}

journal.window.entities.merge.unmerged.pair.count = { $pairs_quantity ->
    *[other] 另外 { $pairs } 对未合并就离开列表：每一对都包含一个已在上面被合并掉的实体。
}

journal.window.entities.message.it.may.already.be.back.in = 这项内容可能已经回到你的 journal 里了。重新加载即可检查。

journal.window.entities.message.it.may.already.be.erased.reload = 这项内容可能已经被抹掉了。重新加载即可检查。

journal.window.entities.message.it.may.already.be.in.the = 这项内容可能已经在回收站里了。重新加载即可检查。

journal.window.entities.message.it.s.back.in.your.journal = 已回到你的 journal 里。

journal.window.entities.message.it.s.in.the.trash.you = 这项内容在回收站里。你可以从那里重试。

journal.window.entities.message.it.s.still.in.the.trash = 仍在回收站里。你可以从那里重试。

journal.window.entities.message.it.s.still.in.your.journal = 仍在你的 journal 里。

journal.window.entities.message.they.may.already.be.back.in = 它们可能已经回到你的 journal 里了。重新加载以检查。

journal.window.entities.message.they.may.already.be.erased.reload = 它们可能已经被抹掉了。重新加载以检查。

journal.window.entities.message.they.may.already.be.in.the = 它们可能已经在回收站里了。重新加载以检查。

journal.window.entities.message.they.re.back.in.your.journal = 它们已回到你的 journal 里。

journal.window.entities.message.they.re.still.in.the.trash = 它们仍在回收站里。你可以从那里重试。

journal.window.entities.notes.count = { $notes_quantity ->
    *[other] { $notes } 条笔记
}

journal.window.entities.notes.none = 没有笔记

journal.window.entities.observation.coverage = { $observations_quantity ->
   *[other] { $observations } 条笔记，跨 { $days_quantity ->
       *[other] { $days } 天
    }
    }

journal.window.entities.observation.disclosure = { $visible_quantity ->
   *[other] 显示最近的 { $visible } 条笔记，共 { $total_quantity ->
       *[other] { $total } 条
    }
    }

journal.window.entities.observation.grid.count = { $quantity ->
   *[other] { $count } 条笔记
    }

journal.window.entities.observation.latest.day = 最近一天：{ $day }

journal.window.entities.observation.none.with.entity = 这里还没有关于 { $entity_name } 的笔记。

journal.window.entities.observation.range = { $start_day } – { $end_day }

journal.window.entities.observation.show.all = { $observations_quantity ->
   *[other] 显示全部 { $observations } 条笔记
    }

journal.window.entities.response.type.choices = 选择 { $choices } 或 { $last }。

journal.window.entities.response.alias.conflict = 别名“{ $alias }”与实体“{ $conflicting_name }”冲突。

journal.window.entities.response.alias.conflict.rename = 别名“{ $alias }”与实体“{ $conflicting_name }”冲突

journal.window.entities.response.ambiguity.dismiss.status = 无法关闭状态为 { $ambiguity_status } 的尚未确定的匹配

journal.window.entities.response.ambiguity.file.corrupt = 尚未确定的匹配文件 { $file_path } 含有已损坏的行

journal.window.entities.response.candidate.facet.already.exists = 分面“{ $facet }”已存在

journal.window.entities.response.candidate.facet.candidate.accept.failed = 接受候选失败

journal.window.entities.response.candidate.facet.candidate.dismiss.failed = 关闭候选失败

journal.window.entities.response.candidate.facet.candidate.read.failed = 读取候选失败

journal.window.entities.response.candidate.facet.facet.creation.failed = 创建分面失败

journal.window.entities.response.candidate.facet.facet.lookup.failed = 查找分面失败

journal.window.entities.response.candidate.facet.slug.invalid = 无效的分面名称“{ $facet }”：必须为小写，以字母开头，并且只能包含字母、数字、连字符或下划线

journal.window.entities.response.candidate.not.found = 未找到可能匹配的项

journal.window.entities.response.candidate.record.missing = 候选合并没有匹配的有效记录

journal.window.entities.response.candidate.status.accept = 无法接受状态为{ $slot1 }{ $status }的可能匹配的项

journal.window.entities.response.candidate.status.dismiss = 无法关闭状态为{ $slot1 }{ $status }的可能匹配的项

journal.window.entities.response.candidate.status.preview = 无法预览状态为{ $slot1 }{ $status }的可能匹配的项

journal.window.entities.response.delete.refusal.ambiguities.unreadable = 无法读取你的 journal 中尚未确定的匹配记录

journal.window.entities.response.delete.refusal.bad.request = 无法读取该删除操作

journal.window.entities.response.delete.refusal.busy = 你的 journal 正忙；稍后重试

journal.window.entities.response.delete.refusal.failed = 你的 journal 无法把这项内容移到回收站

journal.window.entities.response.delete.refusal.gone = 该实体不在你的 journal 里

journal.window.entities.response.delete.refusal.link.unreadable = 无法读取分面关联

journal.window.entities.response.delete.refusal.principal = 你不能删除自己

journal.window.entities.response.delete.refusal.record.damaged = 无法更新你的 journal 中已删除实体的记录

journal.window.entities.response.detail.access.denied = 拒绝访问

journal.window.entities.response.detail.after.id.and.offset.cannot.be.used.together = { $slot1 } 和 offset 不能同时使用

journal.window.entities.response.detail.after.id.must.be.a.non.negative.integer = { $slot1 } 必须是非负整数

journal.window.entities.response.detail.aka.is.required = 必须提供 aka

journal.window.entities.response.detail.ambiguity.dismiss.failed = 关闭尚未确定的匹配失败

journal.window.entities.response.detail.ambiguity.id.is.required = { $slot1 } 为必填

journal.window.entities.response.detail.ambiguity.not.found = 找不到尚未确定的匹配

journal.window.entities.response.detail.ambiguity.read.failed = 读取尚未确定的匹配失败

journal.window.entities.response.detail.ambiguity.resolve.failed = 解决尚未确定的匹配失败

journal.window.entities.response.detail.batch.block.failed = 批量阻止失败

journal.window.entities.response.detail.batch.unblock.failed = 批量取消阻止失败

journal.window.entities.response.detail.body.is.not.valid.json = 正文不是有效的 { $slot1 }

journal.window.entities.response.detail.body.must.be.a.json.object = 正文必须是 { $slot1 } 对象

journal.window.entities.response.detail.candidate.read.failed = 读取候选失败

journal.window.entities.response.detail.content.is.required = 内容为必填

journal.window.entities.response.detail.couldn.t.hide.entity = 无法隐藏实体

journal.window.entities.response.detail.couldn.t.unhide.entity = 无法取消隐藏实体

journal.window.entities.response.detail.day.is.required = 必须提供 day

journal.window.entities.response.detail.description.is.required = 描述为必填

journal.window.entities.response.detail.detected.entity.activity.is.unavailable = 检测到的实体活动不可用

journal.window.entities.response.detail.detected.entity.not.found = 找不到检测到的实体

journal.window.entities.response.detail.detected.entity.save.failed = 保存检测到的实体失败

journal.window.entities.response.detail.detected.entity.update.failed = 更新检测到的实体失败

journal.window.entities.response.detail.detected.read.failed = 读取检测结果失败

journal.window.entities.response.detail.detections.can.t.be.shown.here.which.names.are = 这里无法显示检测结果：无法读取哪些名称已隐藏

journal.window.entities.response.detail.entity.alias.update.failed = 更新实体别名失败

journal.window.entities.response.detail.entity.already.exists = 实体已存在

journal.window.entities.response.detail.entity.already.exists.in.destination.facet.use.merge.to = 实体已存在于目标分面。使用 { $slot1 } 进行合并。

journal.window.entities.response.detail.entity.busy = 实体正忙

journal.window.entities.response.detail.entity.create.failed = 创建实体失败

journal.window.entities.response.detail.entity.data.directory.not.found.in.source.facet = 在来源分面中找不到实体数据目录。

journal.window.entities.response.detail.entity.description.update.failed = 更新实体描述失败

journal.window.entities.response.detail.entity.detach.failed = 无法排除这个实体

journal.window.entities.response.detail.entity.hidden = 实体已隐藏

journal.window.entities.response.detail.entity.id.is.required = { $slot1 } 为必填

journal.window.entities.response.detail.entity.is.required = 实体为必填

journal.window.entities.response.detail.entity.move.failed = 移动实体失败

journal.window.entities.response.detail.entity.name.is.invalid = 实体名称无效

journal.window.entities.response.detail.entity.not.found = 找不到实体

journal.window.entities.response.detail.entity.not.found.in.facet = 在分面中找不到实体

journal.window.entities.response.detail.entity.not.found.variant2 = 找不到实体

journal.window.entities.response.detail.entity.read.failed = 读取实体失败

journal.window.entities.response.detail.entity.restore.failed = 恢复实体失败

journal.window.entities.response.detail.entity.search.index.is.busy = 实体搜索索引正忙

journal.window.entities.response.detail.entity.search.index.is.stale = 实体搜索索引已过时

journal.window.entities.response.detail.entity.search.index.is.unavailable = 实体搜索索引不可用

journal.window.entities.response.detail.entity.update.failed = 更新实体失败

journal.window.entities.response.detail.entity.with.this.name.already.exists.in.facet = 分面中已存在此名称的实体

journal.window.entities.response.detail.evidence.is.required = 必须提供 evidence

journal.window.entities.response.detail.exclude.name.is.required = { $slot1 } 为必填

journal.window.entities.response.detail.facet.is.required = 必须提供 facet

journal.window.entities.response.detail.facet.not.found = 找不到分面

journal.window.entities.response.detail.facet.read.failed = 读取分面失败

journal.window.entities.response.detail.from.facet.is.required = { $slot1 } 为必填

journal.window.entities.response.detail.grid.read.failed = 读取网格失败

journal.window.entities.response.detail.group.resolve.failed = 处理这组尚未确定的匹配失败

journal.window.entities.response.detail.hidden.must.be.include.exclude.or.only = { $slot1 } 必须是 { $slot2 }、{ $slot3 } 或 { $slot4 }

journal.window.entities.response.detail.history.read.failed = 读取历史失败

journal.window.entities.response.detail.history.version.was.not.found = 找不到历史版本

journal.window.entities.response.detail.ids.elements.must.be.strings = ids 数组的元素必须是字符串

journal.window.entities.response.detail.ids.is.required = 必须提供 ids

journal.window.entities.response.detail.ids.must.be.an.array = ids 必须是数组

journal.window.entities.response.detail.index.plate.task.failed = 实体索引查询任务失败

journal.window.entities.response.detail.invalid.detected.entity = 检测到的实体无效

journal.window.entities.response.detail.invalid.target.kind = 目标种类无效

journal.window.entities.response.detail.journal.read.failed = 读取 journal 失败

journal.window.entities.response.detail.limit.bounded.two.hundred = limit 必须在 0 和 200 之间

journal.window.entities.response.detail.limit.is.required = 必须提供 limit

journal.window.entities.response.detail.limit.must.be.an.integer = limit 必须是整数

journal.window.entities.response.detail.member.ids.is.required = { $slot1 } 为必填

journal.window.entities.response.detail.member.ids.must.contain.only.strings = { $slot1 } 只能包含字符串

journal.window.entities.response.detail.member.ids.must.not.be.empty = { $slot1 } 不能为空

journal.window.entities.response.detail.merge.candidate.accept.failed = 接受合并候选失败

journal.window.entities.response.detail.merge.candidate.dismiss.failed = 关闭合并候选失败

journal.window.entities.response.detail.merge.candidate.record.failed = 合并候选记录失败

journal.window.entities.response.detail.merge.commit.failed = 提交合并失败

journal.window.entities.response.detail.merge.preview.failed = 合并预览失败

journal.window.entities.response.detail.missing.name.key = 缺少 { $slot1 }

journal.window.entities.response.detail.name.is.required = 名称为必填

journal.window.entities.response.detail.no.data.provided = 未提供数据

journal.window.entities.response.detail.observation.content.cannot.be.empty = 观测值内容不能为空

journal.window.entities.response.detail.observation.entity.lookup.failed = 查找观测值实体失败

journal.window.entities.response.detail.offset.must.be.a.non.negative.integer = offset 必须是非负整数

journal.window.entities.response.detail.offset.must.not.be.negative = offset 不能为负

journal.window.entities.response.detail.old.name.and.new.name.are.required = { $slot1 } 和 { $slot2 } 为必填

journal.window.entities.response.detail.operation.is.required = 必须提供 operation

journal.window.entities.response.detail.operation.must.be.a.string = operation 必须是字符串

journal.window.entities.response.detail.recorded.entity.choice.is.absent.from.this.facet = 已保存的所选实体不在此分面中

journal.window.entities.response.detail.recorded.entity.choice.is.hidden = 已保存的所选实体已隐藏

journal.window.entities.response.detail.request.body.could.not.be.read = 无法读取请求正文

journal.window.entities.response.detail.resolution.task.failed = 解析任务失败

journal.window.entities.response.detail.restore.is.not.available = 恢复不可用

journal.window.entities.response.detail.review.item.not.found = 找不到检查项

journal.window.entities.response.detail.review.read.failed = 读取检查项失败

journal.window.entities.response.detail.review.restore.failed = 恢复检查项失败

journal.window.entities.response.detail.review.sweep.failed = 检查全部待检查项失败

journal.window.entities.response.detail.revision.is.required = 必须提供 revision

journal.window.entities.response.detail.since.must.be.a.yyyymmdd.day = since 必须是 { $slot1 } 格式的日期

journal.window.entities.response.detail.sort.must.be.activity.or.name = { $slot1 } 必须是 { $slot2 } 或 { $slot3 }

journal.window.entities.response.detail.source.and.target.resolve.to.the.same.entity = 来源和目标解析为同一个实体。

journal.window.entities.response.detail.source.is.required = 必须提供 source

journal.window.entities.response.detail.source.slug.is.required = { $slot1 } 为必填

journal.window.entities.response.detail.status.must.be.open.or.resolved = { $slot1 } 必须是 { $slot2 } 或 { $slot3 }

journal.window.entities.response.detail.suggestions.are.busy.try.again = 建议正忙；重试

journal.window.entities.response.detail.target.is.required = 必须提供 target

journal.window.entities.response.detail.target.slug.is.required = { $slot1 } 为必填

journal.window.entities.response.detail.the.name.couldn.t.be.changed.so.nothing.changed = 无法更改名称，因此没有任何变化

journal.window.entities.response.detail.the.names.hidden.in.this.facet.can.t.be = 无法读取此分面中已隐藏的名称，因此没有任何变化

journal.window.entities.response.detail.this.entity.is.hidden.so.its.names.can.t = 此实体已隐藏，因此在取消隐藏之前，其名称无法更改

journal.window.entities.response.detail.this.entity.is.hidden.unhide.it.in.the.entities = 此实体已隐藏。先在实体视图中取消隐藏它。

journal.window.entities.response.detail.to.facet.is.required = { $slot1 } 为必填

journal.window.entities.response.detail.type.and.name.are.required = 类型和名称为必填

journal.window.entities.response.detail.type.is.required = 类型为必填

journal.window.entities.response.detail.type.must.be.a.canonical.entity.type.or.other = 类型必须是规范的实体类型或 other

journal.window.entities.response.detail.version.id.is.required = { $slot1 } 为必填

journal.window.entities.response.entity.exists = 实体“{ $entity_name }”已存在

journal.window.entities.response.entity.merged.permanent = "{ $merged_id }" 已合并到 "{ $survivor_id }"。合并无法撤销，因此不能把该名称添加为新实体；改用 "{ $survivor_id }"。

journal.window.entities.response.entity.missing = 找不到实体 "{ $entity_id }"

journal.window.entities.response.entity.type.invalid = 无效的实体类型 { $entity_type }

journal.window.entities.response.entity.type.invalid.query = 无效的实体类型：{ $entity_type }

journal.window.entities.response.entity.type.invalid.write = 无效的实体类型 "{ $entity_type }"

journal.window.entities.response.facet.entity.missing = “{ $entity_name }”不在此分面中。先把这个名称添加到这里，再添加笔记。

journal.window.entities.response.ids.count.invalid = ids 数量无效：{ $id_count }

journal.window.entities.response.merge.refusal.both.principal = 无法合并这两项：两者都被标为你。

journal.window.entities.response.merge.refusal.person.place = 无法合并人和地点。

journal.window.entities.response.merge.refusal.person.type = 无法把一个人合并到不是人的对象中。

journal.window.entities.response.merge.refusal.principal.type = 无法把你合并到不是人的对象中。

journal.window.entities.response.merge.refusal.same.entity = 来源和目标必须是不同的实体。

journal.window.entities.response.merge.refusal.source.hidden = 无法合并已隐藏的对象。先取消隐藏。

journal.window.entities.response.merge.refusal.source.missing = 找不到来源实体：{ $slot1 }{ $id }

journal.window.entities.response.merge.refusal.target.hidden = 无法合并到已隐藏的对象中。先取消隐藏。

journal.window.entities.response.merge.refusal.target.missing = 找不到目标实体：{ $slot1 }{ $id }

journal.window.entities.response.merge.repair = 联系操作员以修复此次合并。

journal.window.entities.response.operation.already.undone = 操作 { $operation_id } 已撤销

journal.window.entities.response.operation.id.invalid = 无效的操作 ID：{ $operation_id }

journal.window.entities.response.operation.limit.invalid = limit 无效：{ $limit }

journal.window.entities.response.photo.entity.not.found = 找不到那个人。

journal.window.entities.response.photo.face.action.changed = 页面加载后，这项内容发生了变化。刷新页面。

journal.window.entities.response.photo.face.not.found = 该照片不再可用。

journal.window.entities.response.photo.faces.busy = 人脸数据正忙。稍后重试。

journal.window.entities.response.photo.faces.disabled = 更改头像前，先打开头像建议。

journal.window.entities.response.photo.faces.enabled = 抹掉人脸数据前，先关闭头像建议。

journal.window.entities.response.photo.faces.read.failed = 无法读取这些照片。重试。

journal.window.entities.response.photo.request.invalid = 无法读取该照片请求。

journal.window.entities.response.principal.protected = 此操作不能用于代表你的实体：{ $entity_id }

journal.window.entities.response.query.integer.bounded = { $parameter_name } 必须在 0 和 { $maximum } 之间

journal.window.entities.response.query.integer.required = { $parameter_name } 必须是整数

journal.window.entities.response.refused = 实体请求被拒绝

journal.window.entities.response.summary.limit.bounded = 上限必须在 0 和 { $maximum } 之间

journal.window.entities.scope.showing.facet = 显示 { $facet_name }

journal.window.entities.search.finding.names = 正在查找与“{ $query }”匹配的实体…

journal.window.entities.search.finding.type = 正在查找 { $entity_type } 实体…

journal.window.entities.search.finding.type.and.names = 正在查找 { $entity_type } 实体，匹配“{ $query }”…

journal.window.entities.search.none.match = 没有实体与“{ $query }”匹配。

journal.window.entities.search.placeholder.entity.count = { $total_quantity ->
    *[other] 搜索 { $total } 个实体
}

journal.window.entities.section.heading.detach = 排除在此分面之外

journal.window.entities.section.heading.no.entities.yet = 还没有实体

journal.window.entities.state.edit.loading = 正在加载…

journal.window.entities.state.edit.unavailable = 不可用

journal.window.entities.text.couldn.t.hide.them = 无法隐藏它们。

journal.window.entities.text.hiding.stopped.partway.undo.puts.back = 隐藏中途停止。撤销会放回它所隐藏的全部内容。

journal.window.entities.text.loading = 正在加载…

journal.window.entities.text.loading.entities = 正在加载实体…

journal.window.entities.text.undo.stopped.before.putting.any.back = 撤销已停止，没有恢复任何实体。这些实体仍在已隐藏列表里。

journal.window.entities.tidy.duplicate.count = { $pairs_quantity ->
    *[other] { $pairs } 对可能重复的实体
}

journal.window.entities.tidy.group.load.error = 无法加载此分组。

journal.window.entities.tidy.id.count = { $entities_quantity ->
    *[other] { $entities } 个看起来像 ID
}

journal.window.entities.title.couldn.t.erase.those = 无法抹掉那些实体

journal.window.entities.title.couldn.t.move.that.to.the = 无法把它移到回收站

journal.window.entities.title.couldn.t.move.those.to.the = 无法把它们移到回收站

journal.window.entities.title.couldn.t.recover.those = 无法恢复那些实体

journal.window.entities.title.delete.this.entity = 删除此实体？

journal.window.entities.title.erase.this.entity.now = 现在抹掉此实体？

journal.window.entities.title.moved.to.the.trash = 已移到回收站

journal.window.entities.title.your.journal.didn.t.answer = 你的 journal 没有响应

journal.window.entities.tooltip.add.to.facet = 添加到分面

journal.window.entities.tooltip.cannot.hide.yourself = 不能隐藏你自己

journal.window.entities.tooltip.entity.is.hidden.and.detached.from = 已隐藏，且已排除在此分面之外

journal.window.entities.tooltip.entity.type = 类型：{ $entity_type }

journal.window.entities.tooltip.facet.name = 分面：{ $facet_name }

journal.window.entities.tooltip.has.voiceprint = 有声纹

journal.window.entities.tooltip.last.mentioned.full.day = 最近提到：{ $day }

journal.window.entities.tooltip.last.mentioned.short.day = 最近提到 { $day }

journal.window.entities.tooltip.mention.days = { $mentions_quantity ->
       *[other] 过去 30 天内有 { $mentions } 天检测到该实体
    }

journal.window.entities.tooltip.this.entity.is.hidden = 此实体已隐藏

journal.window.entities.tooltip.this.is.you = 这是你

journal.window.entities.tooltip.this.is.your.entity.in.this = 这是你在此分面中的实体

journal.window.entities.tooltip.unhide.this.entity = 取消隐藏此实体

journal.window.entities.tooltip.view.in.facet = 点按以在 { $facet_name } 中查看

journal.window.entities.trust.history.change = { $previous_identity } → { $updated_identity }

journal.window.entities.trust.history.event = { $event_kind } · { $event_time } · { $entity_name }

journal.window.entities.trust.history.suggested.by = 由 { $agent_name } 建议

journal.window.entities.trust.identity.details = { $entity_name } · { $entity_type } · 别名：{ $aliases }

journal.window.entities.trust.merge.action.named = 合并到“{ $target_name }”

journal.window.entities.trust.merge.cancel = 保持分开

journal.window.entities.trust.merge.confirm = 把 { $source_name } 合并到 { $target_name }？合并无法撤销。

journal.window.entities.trust.merge.confirm.v2 = 把“{ $source_name }”合并到“{ $target_name }”？这无法撤销，而且名称仍是“{ $target_name }”。笔记、分面关联、声音样本和照片会归入“{ $target_name }”，“{ $source_name }”会保留为另一个名称。

journal.window.entities.trust.merge.preview.also.joins = 笔记、分面关联、声音样本和照片会归入“{ $target_name }”，“{ $source_name }”会保留为另一个名称。

journal.window.entities.trust.merge.preview.counts = { $voice_samples_quantity ->
    *[other] 新增的声音样本：{ $voice_samples } · 合并后的样本：{ $voice_total_quantity ->
        *[other] { $voice_total }
    } · 被合并名称下的笔记：{ $notes_quantity ->
        *[other] { $notes }
    } · 已更改的说话人标签：{ $speaker_labels_quantity ->
        *[other] { $speaker_labels }
    } · 已更改的活动记录：{ $activities_quantity ->
        *[other] { $activities }
    }
}

journal.window.entities.trust.merge.preview.item.activities = { $activities_quantity ->
    *[other] 更新 { $activities } 项活动
}

journal.window.entities.trust.merge.preview.item.aliases = { $aliases_quantity ->
    *[other] 新增 { $aliases } 个别名
}

journal.window.entities.trust.merge.preview.item.emails = { $emails_quantity ->
       *[other] 新增 { $emails } 个电子邮件地址
    }

journal.window.entities.trust.merge.preview.item.notes = { $notes_quantity ->
       *[other] 移动 { $notes } 条笔记
    }

journal.window.entities.trust.merge.preview.item.speakers = { $speaker_labels_quantity ->
       *[other] 更新 { $speaker_labels } 个说话人标签
    }

journal.window.entities.trust.merge.preview.item.voice = { $voice_samples_quantity ->
       *[other] 新增 { $voice_samples } 个声音样本（合并后 { $voice_total } 个）
    }

journal.window.entities.trust.merge.preview.no.counts = 没有需要更新的笔记、声音样本、说话人标签或活动。

journal.window.entities.trust.merge.preview.photo.conflict = 两者都有选定的头像，所以“{ $target_name }”上的那张会留下。

journal.window.entities.trust.merge.preview.summary = { $aliases_quantity ->
    *[other] 新增的别名：{ $aliases } · 新增的电子邮件地址：{ $emails_quantity ->
        *[other] { $emails }
    }
}

journal.window.entities.trust.merge.swap.direction = 改为保留“{ $source_name }”作为名称

journal.window.entities.unhide.done = 已取消隐藏 { $entity_name }。

journal.window.entities.visible.text.attach.to = 关联到

journal.window.entities.visible.text.attach.to.facet = 关联到分面

journal.window.entities.visible.text.attaching = 正在关联…

journal.window.entities.visible.text.cancel = 取消

journal.window.entities.visible.text.clear.selection = 清除选择

journal.window.entities.visible.text.comma.separated.list.of.alternative.names = 用于音频转写的其他名称，以逗号分隔

journal.window.entities.visible.text.connections = 关联

journal.window.entities.visible.text.couldn.t.load.that.page.of = 未能加载那一页实体。

journal.window.entities.visible.text.description = 描述

journal.window.entities.visible.text.detach = 排除

journal.window.entities.visible.text.detached = 已排除

journal.window.entities.visible.text.detected.entities = 检测到的实体

journal.window.entities.visible.text.dots.are.the.facets.a.name = 圆点代表该名称出现过的分面。

journal.window.entities.visible.text.each.pair.below.becomes.one.entity = 下面每一对都会变成一个实体。合并无法撤销。

journal.window.entities.visible.text.edit.entity = 编辑实体

journal.window.entities.visible.text.entities = 实体

journal.window.entities.visible.text.facets = 分面

journal.window.entities.visible.text.failed.to.save.changes = 保存更改失败

journal.window.entities.visible.text.found.by.ai.in.the.last = 过去 30 天里由 AI 发现。加星即可添加到你的 journal

journal.window.entities.visible.text.has.voiceprint = 有声纹

journal.window.entities.visible.text.hidden = 已隐藏

journal.window.entities.visible.text.hide = 隐藏

journal.window.entities.visible.text.hiding = 正在隐藏…

journal.window.entities.visible.text.how.does.this.entity.relate.to = （这个实体和这个分面是什么关系？）

journal.window.entities.visible.text.loading = 正在加载…

journal.window.entities.visible.text.loading.entities = 正在加载实体…

journal.window.entities.visible.text.loading.this.entity = 正在加载这个实体…

journal.window.entities.visible.text.more.about.hidden = 了解已隐藏的内容

journal.window.entities.visible.text.name.is.required = 名称为必填

journal.window.entities.visible.text.names.shaped.like.codes.file.names = 看起来像代码、文件名或请求编号的名称。都没有笔记。

journal.window.entities.visible.text.no.description.click.to.add = 没有描述。点按添加…

journal.window.entities.visible.text.no.entities.match.your.search = 没有实体符合你的搜索。

journal.window.entities.visible.text.no.entity.matches.that.name = 没有实体符合这个名称。

journal.window.entities.visible.text.not.attached = 未关联

journal.window.entities.visible.text.not.attached.to.any.facets.yet = 还没有关联到任何分面。

journal.window.entities.visible.text.not.now = 暂不

journal.window.entities.visible.text.nothing.here = 这里什么都没有。

journal.window.entities.visible.text.only.in.facets.you.muted = 只在你已静音的分面里。

journal.window.entities.visible.text.pairs.that.might.be.the.same = 下面每对都可能是同一个人或同一件事物。合并无法撤销。

journal.window.entities.visible.text.people.places.and.things.you.re = 你在照管的人、地点和事物

journal.window.entities.visible.text.review.the.group = 检查这一组

journal.window.entities.visible.text.save = 保存

journal.window.entities.visible.text.save.changes = 保存更改

journal.window.entities.visible.text.saved = 已保存！

journal.window.entities.visible.text.saving = 正在保存…

journal.window.entities.visible.text.select.a.facet.to.add.entities = 选择一个分面，把实体添加到你的 journal。

journal.window.entities.visible.text.still.working = 仍在进行…

journal.window.entities.visible.text.they.move.to.hidden.where.you = 它们会移到已隐藏，你可以在那里取消隐藏它们。已连接的智能体访问不到它们。你自己的实体永远不在这一组里。

journal.window.entities.visible.text.try.again = 重试

journal.window.entities.visible.text.undo = 撤销

journal.window.entities.visible.text.unhide = 取消隐藏

journal.window.entities.visible.text.unhiding = 正在取消隐藏…

journal.window.entities.visible.text.unticked.ones.stay.as.they.are = 未选中的保持原样。

journal.window.entities.visible.text.worth.a.look = 值得一看

journal.window.entities.visible.text.you = 你

journal.window.entities.voice.heading.count = { $samples_quantity ->
    *[other] 声音样本（{ $samples }）
}

journal.window.entities.voice.invalid.key = 无效的声音样本键

journal.window.entities.voice.remove.body = 从 { $name } 已保存的声音样本中永久移除这个样本。过去的说话人标签保持原样。匹配今后录音里的 { $name } 时，不会再用这个样本。

journal.window.entities.voice.remove.body.unnamed = 从此人已保存的声音样本中永久移除这个样本。过去的说话人标签保持原样。今后匹配录音里的说话人时，不会再用这个样本来识别此人。

journal.window.entities.voice.remove.last.body = 永久移除 { $name } 的最后一个声音样本。对 { $name } 的自动声音匹配会停止，直到你再次将某段声音标为此人。过去的说话人标签保持原样。

journal.window.entities.voice.remove.last.body.unnamed = 永久移除这个人的最后一个声音样本。对这个人的自动声音匹配会停止，直到你再次将某段声音标为此人。过去的说话人标签保持原样。

journal.window.entities.voice.remove.last.title = 移除 { $name } 的最后一个声音样本？

journal.window.entities.voice.remove.last.title.unnamed = 移除这个人的最后一个声音样本？

journal.window.entities.window.explanation.couldn.t.keep.it.separate.it = 未能让它保持分开。它仍在列表里。

journal.window.entities.window.explanation.couldn.t.keep.them.separate.they = 未能让它们保持分开。它们仍在列表里。

journal.window.entities.window.explanation.couldn.t.merge.it.it.s = 未能合并它。它仍在列表里。

journal.window.entities.window.explanation.couldn.t.merge.them.they.re = 未能合并它们。它们仍在列表里。

journal.window.entities.window.explanation.couldn.t.search.for.a.merge = 未能搜索合并目标。

journal.window.entities.window.explanation.failed.to.load.observations = 无法加载这些笔记

journal.window.entities.window.explanation.look.like.an.id = 看起来像 ID

journal.window.entities.window.explanation.this.entity.couldn.t.be.loaded = 这个实体未能加载，所以无法编辑。

journal.window.entities.window.state.text.couldn.t.attach.entity = 未能关联实体

journal.window.entities.window.state.text.couldn.t.detach.entity = 未能排除这个实体

journal.window.entities.window.state.text.couldn.t.hide.entity = 无法隐藏实体

journal.window.entities.window.state.text.couldn.t.re.attach.entity = 未能重新添加这个实体

journal.window.entities.window.state.text.couldn.t.save.description = 未能保存描述

journal.window.entities.window.state.text.couldn.t.unhide.entity = 无法取消隐藏实体

journal.window.entities.window.state.text.failed.to.attach = 关联失败

journal.window.entities.window.state.text.failed.to.attach.variant2 = 关联失败

journal.window.entities.window.state.text.failed.to.detach = 取消关联失败

journal.window.entities.window.state.text.failed.to.re.attach = 重新关联失败

journal.window.entities.window.state.text.failed.to.save = 保存失败

journal.window.entities.window.state.text.finding.entities = 正在查找实体…

journal.window.entities.window.state.text.loading.this.entity = 正在加载这个实体…

journal.window.entities.window.state.text.next.page = 下一页

journal.window.entities.window.state.text.not.set = 未设置

journal.window.entities.window.state.text.previous.page = 上一页

journal.window.entities.window.state.text.suggested.match = 建议的匹配

journal.window.entities.window.state.text.try.again = 重试。

journal.window.facets.activities.calendar.scheduled.title = 当时在你的日历上：{ $meeting_title }

journal.window.facets.activities.calendar.standalone.title = 在你的日历上：{ $meeting_title }

journal.window.facets.activities.calendar.standalone.untitled = 在你的日历上

journal.window.facets.activities.copy.action.correct = 这不对

journal.window.facets.activities.copy.action.edit = 编辑

journal.window.facets.activities.copy.action.hide = 隐藏

journal.window.facets.activities.copy.action.separate = 分开

journal.window.facets.activities.copy.action.separate.yes = 分开它

journal.window.facets.activities.copy.action.unhide = 取消隐藏

journal.window.facets.activities.copy.back = 返回

journal.window.facets.activities.copy.cancel = 取消

journal.window.facets.activities.copy.correct.title = 这不对

journal.window.facets.activities.copy.correct.what = 实际发生了什么

journal.window.facets.activities.copy.correct.who = 是谁说的

journal.window.facets.activities.copy.corrected.by.you = 由你更正

journal.window.facets.activities.copy.cue.edited = 由你编辑

journal.window.facets.activities.copy.empty.facet.show.all = 显示所有分面

journal.window.facets.activities.copy.empty.today.heading = 今天还没有

journal.window.facets.activities.copy.evidence.open = 在记忆中打开 ›

journal.window.facets.activities.copy.heading.accounts = 记录来源

journal.window.facets.activities.copy.heading.description = 描述

journal.window.facets.activities.copy.heading.history = 历史

journal.window.facets.activities.copy.heading.summary = 摘要

journal.window.facets.activities.copy.hidden.outline = 已隐藏

journal.window.facets.activities.copy.history.remove = 撤销编辑

journal.window.facets.activities.copy.history.removed = 已移除

journal.window.facets.activities.copy.history.you.hid = 你隐藏了它

journal.window.facets.activities.copy.history.you.unhid = 你取消隐藏了它

journal.window.facets.activities.copy.home.today.link = 今天的全部活动 →

journal.window.facets.activities.copy.label.description = 描述

journal.window.facets.activities.copy.label.title = 标题

journal.window.facets.activities.copy.lines.loading = 正在查找发言片段…

journal.window.facets.activities.copy.lines.only = 仅这些发言

journal.window.facets.activities.copy.lines.others = 其他发言

journal.window.facets.activities.copy.load.error = 无法加载活动

journal.window.facets.activities.copy.loading = 正在加载活动…

journal.window.facets.activities.copy.now = 现在

journal.window.facets.activities.copy.people.loading = 正在加载 journal 中的人物条目…

journal.window.facets.activities.copy.person.search = 查找人

journal.window.facets.activities.copy.reason.other = 已隐藏

journal.window.facets.activities.copy.reason.owner = 你隐藏了这项

journal.window.facets.activities.copy.save = 保存

journal.window.facets.activities.copy.scope.all.option = 所有分面

journal.window.facets.activities.copy.sheet.close = 关闭

journal.window.facets.activities.copy.show.hidden = 显示已隐藏

journal.window.facets.activities.copy.speaker.me = 我

journal.window.facets.activities.copy.speaker.person = 一个人

journal.window.facets.activities.copy.state.removed = 已移除

journal.window.facets.activities.copy.state.removed.by.you = 由你移除

journal.window.facets.activities.copy.stop.showing.hidden = 停止显示已隐藏

journal.window.facets.activities.copy.unhide = 取消隐藏

journal.window.facets.activities.copy.untimed.heading = 未注明时间

journal.window.facets.activities.copy.updating = 正在更新…

journal.window.facets.activities.edit.scope.helper = 你在这里写的内容会保留原样。保存会更新这一天的每日摘要。“你的记述”也会沿用到其他分面中时间重叠的活动，并同步更新这些活动的文稿。

journal.window.facets.activities.edit.scope.helper.body = 你在这里写的内容会保持原样。

journal.window.facets.activities.empty.facet.day = 这一天的 { $facet_name } 里没有内容

journal.window.facets.activities.evidence.duration.minutes = { $quantity ->
    *[other] { $count } 分钟
}

journal.window.facets.activities.evidence.segments.mixed = { $quantity ->
    *[other] { $count } 段来自不止一个来源，{ $time_range }
}

journal.window.facets.activities.evidence.segments.named = { $quantity ->
    *[other] { $count } 段来自 { $stream_name }，{ $time_range }
}

journal.window.facets.activities.evidence.segments.unknown = { $quantity ->
    *[other] { $count } 段来自未知来源，{ $time_range }
}

journal.window.facets.activities.evidence.show.all.count = { $quantity ->
    *[other] 显示所有 { $count } 段
}

journal.window.facets.activities.experiences.open = 打开经历

journal.window.facets.activities.experiences.part.of = 属于：{ $experience_title }

journal.window.facets.activities.experiences.start = 以这项活动创建经历

journal.window.facets.activities.hidden.footer.count = { $quantity ->
    *[other] 这一天有 { $count } 个已隐藏
}

journal.window.facets.activities.hidden.showing.count = { $quantity ->
    *[other] 显示 { $count } 个已隐藏
}

journal.window.facets.activities.hide.group.confirm.action = 隐藏全部 { $count } 条

journal.window.facets.activities.hide.group.confirm.body.multiday = { $others_quantity ->
    *[other] 这条记录关联了另外 { $others } 条，跨 { $days } 天。隐藏后，视图、搜索结果和新的智能体请求结果都不会显示这 { $total } 条记录。你的体能训练数据保持原样，而且你可以随时打开“显示已隐藏”。
}

journal.window.facets.activities.hide.group.confirm.body.sameday = { $others_quantity ->
    *[other] 这条记录关联了另外 { $others } 条。隐藏后，视图、搜索结果和新的智能体请求结果都不会显示这 { $total } 条记录。你的体能训练数据保持原样，而且你可以随时打开“显示已隐藏”。
}

journal.window.facets.activities.hide.group.confirm.cancel = 保持可见

journal.window.facets.activities.hide.group.confirm.title = 隐藏全部 { $count } 条体能训练记录？

journal.window.facets.activities.history.changed.fields = { $field_group ->
    *[title] 你更改了标题
    [description] 你更改了描述
    [details] 你更改了你的记述
    [title-description] 你更改了标题和描述
    [title-details] 你更改了标题和你的记述
    [description-details] 你更改了描述和你的记述
    [title-description-details] 你更改了标题、描述和你的记述
}

journal.window.facets.activities.history.changed.unclassified = 你更改了{ $slot1 }

journal.window.facets.activities.history.corrected.lines = { $quantity ->
    *[other] 你更正了 { $count } 句发言的说话人
}

journal.window.facets.activities.history.found.stream = 在来自 { $stream_name } 的段里找到

journal.window.facets.activities.history.remove.description = 移除：{ $recorded_change }

journal.window.facets.activities.history.suggested.agent = 由 { $agent } 建议

journal.window.facets.activities.history.undo.receipt = 编辑已撤销。这一天的每日摘要正在更新。

journal.window.facets.activities.history.undo.receipt.body = 编辑已撤销。

journal.window.facets.activities.history.undo.subline = 也会还原重叠的活动。

journal.window.facets.activities.line.correction.help = 你的回答只适用于勾选的发言，不会更改声音。要让你的 journal 认出某个声音，或者整理已认识的声音，前往{ $speakers_start }说话人{ $speakers_end }。

journal.window.facets.activities.line.drawer.count = { $quantity ->
    *[other] { $count } 句发言
}

journal.window.facets.activities.line.play.time = 播放 { $time } 的这句发言

journal.window.facets.activities.line.question.selected = { $quantity ->
    *[other] 你勾选的 { $count } 句发言是谁说的？
}

journal.window.facets.activities.months.short.apr = 4月

journal.window.facets.activities.months.short.aug = 8月

journal.window.facets.activities.months.short.dec = 12月

journal.window.facets.activities.months.short.feb = 2月

journal.window.facets.activities.months.short.jan = 1月

journal.window.facets.activities.months.short.jul = 7月

journal.window.facets.activities.months.short.jun = 6月

journal.window.facets.activities.months.short.mar = 3月

journal.window.facets.activities.months.short.may = 5月

journal.window.facets.activities.months.short.nov = 11月

journal.window.facets.activities.months.short.oct = 10月

journal.window.facets.activities.months.short.sep = 9月

journal.window.facets.activities.people.recorded.more = { $quantity ->
    *[other] 与 { $first_person }、{ $second_person } 及其他 { $others } 人
}

journal.window.facets.activities.people.recorded.one = 与 { $person }

journal.window.facets.activities.people.recorded.two = 与 { $first_person } 和 { $second_person }

journal.window.facets.activities.response.detail.disallowed.fields = patch 包含不允许的字段：{ $field_list }

journal.window.facets.activities.response.detail.previous.answer.unreadable = 这次编辑替换掉的回答无法读取：{ $read_error }

journal.window.facets.activities.response.detail.segment.outside.activity = { $segment_path } 不是这项活动的一段

journal.window.facets.activities.response.error.detail.activities.couldn.t.be.updated.right = 活动正忙，暂时无法更新。稍后重试。

journal.window.facets.activities.response.error.detail.day.must.not.be.after.today = 日期不能晚于今天

journal.window.facets.activities.response.error.detail.day.not.found = 找不到这一天

journal.window.facets.activities.response.error.detail.each.line.names.its.stream.segment = 每一行都标明自己的 stream、segment、source 和 sentence_id

journal.window.facets.activities.response.error.detail.facet.must.not.be.empty = 分面不能为空

journal.window.facets.activities.response.error.detail.invalid.month.format.expected.yyyymm = 月份格式无效，应为 { $slot1 }

journal.window.facets.activities.response.error.detail.lines.must.be.a.list.of = lines 必须是由行组成的列表

journal.window.facets.activities.response.error.detail.only.a.record.in.a.group = 只有包含至少两条记录的组才能拆分出单条记录。

journal.window.facets.activities.response.error.detail.patch.must.be.a.non.empty = patch 必须是非空对象

journal.window.facets.activities.response.error.detail.patch.must.not.be.empty = patch 不能为空

journal.window.facets.activities.response.error.detail.playback.must.be.true.or.false = playback 必须是 true 或 false

journal.window.facets.activities.response.error.detail.position.timestamp.and.actor.name.the = position、timestamp 和 actor 指明要移除的编辑

journal.window.facets.activities.response.error.detail.removing.an.edit.needs.the.owner = 只有拥有者才能移除一项编辑

journal.window.facets.activities.response.error.detail.saying.who.said.a.line.needs = 只有拥有者才能指定发言的说话人

journal.window.facets.activities.response.error.detail.separating.a.group.needs.the.owner = 只有拥有者才能拆分组

journal.window.facets.activities.response.error.detail.source.must.be.user = source 必须是 { $slot1 }

journal.window.facets.activities.response.error.detail.speaker.is.kind.owner.kind.person = speaker 是 { $slot1 }、{ $slot2 } 或 { $slot3 }

journal.window.facets.activities.response.error.detail.title.must.not.be.empty = 标题不能为空

journal.window.facets.activities.response.error.message.activities.couldn.t.be.updated.right = 活动正忙，暂时无法更新。稍后重试。

journal.window.facets.activities.response.error.message.only.you.can.remove.a.correction = 只有你能移除一次更正。

journal.window.facets.activities.response.error.message.only.you.can.say.who.said = 只有你能说明这些发言是谁说的。

journal.window.facets.activities.response.error.message.only.you.can.separate.a.group = 只有你能分开一组。

journal.window.facets.activities.response.error.message.that.activity.couldn.t.be.created = 无法创建那项活动，因为它已经存在。

journal.window.facets.activities.response.error.message.that.activity.isn.t.in.the = 那项活动不在这个分面里。

journal.window.facets.activities.response.error.message.that.activity.setting.couldn.t.be = 无法使用那项活动设置。

journal.window.facets.activities.response.error.message.that.day.couldn.t.be.used = 无法使用这个日期。

journal.window.facets.activities.response.error.message.that.edit.couldn.t.be.removed = 无法移除那次编辑。

journal.window.facets.activities.response.error.message.that.month.couldn.t.be.used = 无法使用这个月份。

journal.window.facets.activities.response.error.message.that.request.didn.t.finish = 那个请求没有完成。

journal.window.facets.activities.response.error.message.this.isn.t.grouped.with.anything = 这项没有和别的分在一组。

journal.window.facets.activities.response.error.message.this.record.is.being.moved.you = 这条记录正在移动。完成后你就可以编辑它。

journal.window.facets.activities.response.error.message.who.said.those.lines.couldn.t = 无法保存那些发言的说话人。

journal.window.facets.activities.scope.selected.facet = 正在显示 { $facet_name }

journal.window.facets.activities.timeline.item.hidden = { $time_range }，{ $facet_name }，已隐藏：{ $activity_title }

journal.window.facets.activities.timeline.item.hidden.source = { $time_range }，{ $facet_name }，{ $stream_name }，已隐藏：{ $activity_title }

journal.window.facets.activities.timeline.item.visible = { $time_range }，{ $facet_name }：{ $activity_title }

journal.window.facets.activities.timeline.item.visible.source = { $time_range }，{ $facet_name }，{ $stream_name }：{ $activity_title }

journal.window.facets.activities.tip.body = 活动是在单个分面中根据你的录音、屏幕、笔记和照片整理出的一段时间。如果一项或多项活动属于同一个更完整的故事，你的 journal 也会把它们归为一段经历。

journal.window.facets.activities.tip.dismiss = 知道了

journal.window.facets.activities.tip.heading = 活动是什么

journal.window.facets.activities.tip.schematic.activity = 一项活动

journal.window.facets.activities.tip.schematic.activity.sub = 一个分面里的一段专注时间

journal.window.facets.activities.tip.schematic.experience = 经历

journal.window.facets.activities.tip.schematic.experience.sub = 值得注意时归在这里

journal.window.facets.activities.tip.schematic.segments = 段

journal.window.facets.activities.tip.schematic.segments.sub = 录音、屏幕、照片

journal.window.facets.activities.window.explanation.a.line.shows.the.wrong.person = 某句发言显示的人不对

journal.window.facets.activities.window.explanation.activities.appear.here.a.little.while = 活动在结束后过一会儿出现在这里，并且还会随着更多内容进来而变长。

journal.window.facets.activities.window.explanation.added.with.the.solstone.command = 通过 solstone 命令添加

journal.window.facets.activities.window.explanation.as.the.day.goes.on.activities = 随着这一天进行，来自你分享的内容的活动会出现在这里。

journal.window.facets.activities.window.explanation.can.t.be.read.right.now = 现在无法读取

journal.window.facets.activities.window.explanation.changed.with.the.solstone.command = 通过 solstone 命令更改

journal.window.facets.activities.window.explanation.couldn.t.load.the.people.in = 无法加载 journal 中的人物条目。

journal.window.facets.activities.window.explanation.couldn.t.remove.that.try.again = 无法移除那个。过一会儿再试。

journal.window.facets.activities.window.explanation.couldn.t.save.that.try.again = 无法保存那个。过一会儿再试。

journal.window.facets.activities.window.explanation.couldn.t.save.your.changes.are = 无法保存。你的更改还在，所以你可以再试一次。

journal.window.facets.activities.window.explanation.found.in.segments.from.an.unknown = 在来自未知来源的段里找到

journal.window.facets.activities.window.explanation.found.in.segments.from.more.than = 在来自不止一个来源的段里找到

journal.window.facets.activities.window.explanation.grew.as.more.of.it.came = 随着收到更多内容，活动的时段有所延长

journal.window.facets.activities.window.explanation.hidden.it.s.still.in.your = 已从视图、搜索和新的智能体请求中隐藏。它仍在你的 journal 里。

journal.window.facets.activities.window.explanation.hidden.with.the.solstone.command = 通过 solstone 命令隐藏

journal.window.facets.activities.window.explanation.it.won.t.join.this.group = 它不会再加入这一组。没有删除任何内容。

journal.window.facets.activities.window.explanation.lines.your.journal.credits.to.you = 你的 journal 归给你的那些发言

journal.window.facets.activities.window.explanation.more.than.one.source = 不止一个来源

journal.window.facets.activities.window.explanation.no.activities.on.this.day = 这一天没有活动

journal.window.facets.activities.window.explanation.no.longer.in.your.journal = 已不在你的 journal 里

journal.window.facets.activities.window.explanation.no.one.in.your.journal.matches = 你的 journal 里没有人与此匹配。

journal.window.facets.activities.window.explanation.on.your.calendar.then = 当时在你的日历上

journal.window.facets.activities.window.explanation.other.facets.have.activities.on.this = 其他分面在这一天有活动。

journal.window.facets.activities.window.explanation.part.of.it.removed = 其中一部分已移除

journal.window.facets.activities.window.explanation.pick.an.activity.to.see.what = 选一项活动，看看它基于什么。

journal.window.facets.activities.window.explanation.say.it.the.way.you.d = 用你跟朋友讲的方式说：谁做了什么，决定了什么，还有什么没定。

journal.window.facets.activities.window.explanation.seen.as.cancelled.or.declined = 视为已取消或已拒绝

journal.window.facets.activities.window.explanation.some.of.those.lines.aren.t = 其中有些发言不属于这项活动。

journal.window.facets.activities.window.explanation.someone.i.don.t.know = 一个我不认识的人

journal.window.facets.activities.window.explanation.tell.your.journal.in.your.own = 用你自己的话告诉你的 journal

journal.window.facets.activities.window.explanation.that.changed.since.it.was.shown = 它在显示之后变了。现在是这样。

journal.window.facets.activities.window.explanation.that.person.can.t.be.chosen = 无法选择那个人。选其他人，或选你不认识的人。

journal.window.facets.activities.window.explanation.the.journal.adds.activities.as.it = journal 在处理你已分享的内容时会添加活动。

journal.window.facets.activities.window.explanation.these.lines.can.t.take.an = 这些发言的说话人无法更正。你可以改为告诉你的 journal 发生了什么。

journal.window.facets.activities.window.explanation.these.lines.have.changed.since.they = 这些发言在显示之后变了。返回后再打开它们。

journal.window.facets.activities.window.explanation.this.was.a.recording.or.video = 这是当时正在播放的录音或视频

journal.window.facets.activities.window.explanation.tick.the.lines.you.want.to = 先勾选你想更正的发言。

journal.window.facets.activities.window.explanation.unhidden.with.the.solstone.command = 通过 solstone 命令取消隐藏

journal.window.facets.activities.window.explanation.unhide.the.day.on.the.body = 在身体视图取消隐藏这一天

journal.window.facets.activities.window.explanation.what.it.s.based.on = 它基于什么

journal.window.facets.activities.window.explanation.who.said.the.lines.you.ticked = 你勾选的那些发言是谁说的？

journal.window.facets.activities.window.explanation.yes.it.was.playing = 是的，当时正在播放

journal.window.facets.activities.window.explanation.you.hid.this.day.s.body = 你隐藏了这一天的身体数据

journal.window.facets.activities.window.explanation.you.said.this.was.a.recording = 你说过这是当时正在播放的录音或视频

journal.window.facets.activities.window.explanation.you.told.your.journal.what.happened = 你告诉了你的 journal 发生了什么

journal.window.facets.activities.window.explanation.your.account.of.it = 你的记述

journal.window.facets.activities.window.explanation.your.earlier.answers.about.who.spoke = 无法读取你先前对这些发言说话人的更正，所以这次没有保存。

journal.window.facets.activities.window.explanation.your.journal.doesn.t.know.which = 你的 journal 还不知道哪个人是你，所以无法将这些发言标为你的发言。

journal.window.facets.activities.window.explanation.your.journal.will.think.this.through = 你的 journal 会把这次活动当作观看或收听的内容重新思考，不再把其中的人算作参与者。

journal.window.facets.awareness.response.detail.multiple.import.answers = 只能提供其中一项：{ $slot1 }；得到 { $answer_list }

journal.window.facets.awareness.response.detail.unknown.section = 没有名为 '{ $section_name }' 的 awareness 部分

journal.window.facets.awareness.response.detail.unreadable.settings = 位于 { $settings_path } 的设置文件无法读取。你的设置没有更改。修复该文件，或从备份恢复 { $slot3 }，然后重试。

journal.window.facets.awareness.response.error.detail.kind.is.required = 必须提供 kind

journal.window.facets.awareness.response.error.detail.no.request.body = 没有请求正文

journal.window.facets.awareness.response.error.detail.request.body.must.be.a.json = 请求正文必须是 { $slot1 } 对象

journal.window.facets.awareness.response.error.message.a.required.field.is.missing = 缺少必填字段。

journal.window.facets.awareness.response.error.message.one.of.those.values.couldn.t = 其中一个值无法使用。

journal.window.facets.awareness.response.error.message.that.json.request.couldn.t.be = 无法读取那个 { $slot1 } 请求。

journal.window.facets.awareness.response.error.message.that.part.of.your.journal.couldn = 找不到你的 journal 的那一部分。

journal.window.facets.awareness.response.error.message.that.request.didn.t.finish = 那个请求没有完成。

journal.window.facets.awareness.response.error.message.that.request.had.no.data.in = 那个请求里没有数据。

journal.window.facets.awareness.response.error.message.the.awareness.operation.is.busy = awareness 操作正忙。

journal.window.facets.awareness.response.error.message.your.settings.couldn.t.be.read = 无法读取你的设置。

journal.window.facets.awareness.response.imports.busy.detail = 导入正忙；重试

journal.window.facets.awareness.response.one.import.answer = 只能提供其中一项：{ $slot1 }

journal.window.facets.curation.ambiguity.question = 哪个条目与“{ $ambiguous_name }”匹配？

journal.window.facets.curation.button.label.try.again = 重试

journal.window.facets.curation.disclosure.label.source.evidence = 来源证据

journal.window.facets.curation.disclosure.label.technical.details = 技术详细信息

journal.window.facets.curation.evidence.showing.partial = { $shown_quantity ->
    *[other] 显示 { $shown } 项，共 { $total_quantity ->
        *[other] { $total } 项
    }
}

journal.window.facets.curation.evidence.total.pieces = { $quantity ->
   *[other] { $count } 个时刻
    }

journal.window.facets.curation.facet.additional.names = 也曾显示为 { $alias_list }。

journal.window.facets.curation.facet.create.question = 要创建“{ $facet_name }”分面吗？

journal.window.facets.curation.facet.create.scope = 你的 journal 中有一部分内容不太适合现有的分面。新分面起初是空的，之后会从未来的日子开始填充。过去的活动留在原处，你以后也可以在设置里创建新分面。

journal.window.facets.curation.facet.dismissed.receipt = 已忽略“{ $facet_name }”。不会再提出这项建议。

journal.window.facets.curation.list.items = { $preceding_items } 和 { $last_item }

journal.window.facets.curation.pair.combined.receipt = 已合并为一个声音。

journal.window.facets.curation.pair.confirm.action = 合并声音

journal.window.facets.curation.pair.confirm.body = 这会将这两个声音的样本永久合并为一个声音。你的转写和人物条目目前都不会改变。

journal.window.facets.curation.pair.confirm.cancel = 保持分开

journal.window.facets.curation.pair.confirm.title = 要合并这两个声音吗？

journal.window.facets.curation.pair.listen = 试听

journal.window.facets.curation.placeholder.this.is.a.speaker.label.not = 这是说话人标签，不是名称

journal.window.facets.curation.preview.activities.count = { $quantity ->
    *[other] 已更改的活动记录：{ $count } 条
}

journal.window.facets.curation.preview.aliases = 添加的别名：{ $aliases }

journal.window.facets.curation.preview.emails.count = { $quantity ->
    *[other] 新增的电子邮件地址：{ $count } 个
}

journal.window.facets.curation.preview.facet.links = { $moved_quantity ->
    *[other] 分面关联：已移动 { $moved } 个，{ $merged_quantity ->
        *[other] 已合并 { $merged } 个
    }
}

journal.window.facets.curation.preview.notes.count = { $quantity ->
    *[other] 正在合并的名称下的笔记：{ $count } 条
}

journal.window.facets.curation.preview.observations.count = { $quantity ->
    *[other] 已移动的笔记：{ $count } 条
}

journal.window.facets.curation.preview.speaker.labels.count = { $quantity ->
    *[other] 已更改的说话人标签：{ $count } 个
}

journal.window.facets.curation.preview.speaker.segments = { $labels_quantity ->
    *[other] 已更新的说话人标签：{ $labels } 个标签，{ $corrections_quantity ->
        *[other] { $corrections } 项更正
    }
}

journal.window.facets.curation.preview.voice.samples = { $added_quantity ->
    *[other] 已移动的声音样本：新增 { $added } 个，{ $total_quantity ->
        *[other] 共 { $total } 个
    }
}

journal.window.facets.curation.response.batch.candidate.identity.missing = 可能匹配的项缺少 facet、source_slug 或 target_slug

journal.window.facets.curation.response.candidate.absent = 未找到可能匹配的项

journal.window.facets.curation.response.candidate.accept.status = 无法接受状态为{ $slot1 }{ $status }的可能匹配的项

journal.window.facets.curation.response.candidate.dismiss.status = 无法关闭状态为{ $slot1 }{ $status }的可能匹配的项

journal.window.facets.curation.response.candidate.kept.name.missing = “{ $name }”已合并到“{ $kept }”，没有保留它的名称。在实体页把“{ $name }”加到“{ $kept }”的别名里，然后再次接受。

journal.window.facets.curation.response.candidate.preview.status = 无法预览状态为{ $slot1 }{ $status }的可能匹配的项

journal.window.facets.curation.response.copy.action.failed = 没有成功。重试。

journal.window.facets.curation.response.copy.ambiguity.body = 哪个条目与“{ $slot1 }”匹配？

journal.window.facets.curation.response.copy.ambiguity.choose.action = 选择 { $slot1 }

journal.window.facets.curation.response.copy.ambiguity.dismiss.action = 这些都不是

journal.window.facets.curation.response.copy.ambiguity.origin.label = 发现于

journal.window.facets.curation.response.copy.empty.state = 现在没有要检查的内容。

journal.window.facets.curation.response.copy.entity.batch.confirm.dismiss.action = 全部保持分开

journal.window.facets.curation.response.copy.entity.batch.confirm.merge.action = 全部合并

journal.window.facets.curation.response.copy.entity.batch.dismiss.action = 保持选中项分开

journal.window.facets.curation.response.copy.entity.batch.dismiss.lead = 这些对将保持分开：

journal.window.facets.curation.response.copy.entity.batch.dismiss.summary = 已将 { $slot1 } / { $slot2 } 保持分开。

journal.window.facets.curation.response.copy.entity.batch.failed.note = { $slot1 } 仍需在下方处理。

journal.window.facets.curation.response.copy.entity.batch.merge.action = 合并选中项

journal.window.facets.curation.response.copy.entity.batch.merge.lead = 这些对将被合并。合并无法撤销：

journal.window.facets.curation.response.copy.entity.batch.merge.summary = 已合并 { $slot1 } / { $slot2 }。

journal.window.facets.curation.response.copy.entity.body = “{ $slot1 }”和“{ $slot2 }”看起来是同一个实体。要合并它们吗？

journal.window.facets.curation.response.copy.entity.cancel.action = 取消

journal.window.facets.curation.response.copy.entity.confirm.action = 确认合并

journal.window.facets.curation.response.copy.entity.dismiss.action = 保持分开

journal.window.facets.curation.response.copy.entity.done.for.now.action = 暂时完成

journal.window.facets.curation.response.copy.entity.facets.label = （在 { $slot1 }）

journal.window.facets.curation.response.copy.entity.group.lede = 这 { $slot1 } 对看起来很像。合并它们能理清你的名称。

journal.window.facets.curation.response.copy.entity.merge.action = 合并

journal.window.facets.curation.response.copy.entity.preview.empty = 这次合并不需要更改 journal。

journal.window.facets.curation.response.copy.entity.preview.errors = 部分段的更新可能需要处理。

journal.window.facets.curation.response.copy.entity.preview.lead = 合并之前，下面是将要更改的内容。合并无法撤销。

journal.window.facets.curation.response.copy.entity.progress.label = { $slot1 } 已检查 · { $slot2 } 剩余

journal.window.facets.curation.response.copy.entity.select.all.action = 全选

journal.window.facets.curation.response.copy.entity.show.rest.action = 显示其余（{ $slot1 }）

journal.window.facets.curation.response.copy.facet.body = journal 活动不太适合你的分面。要创建“{ $slot1 }”分面吗？

journal.window.facets.curation.response.copy.facet.create.action = 创建分面

journal.window.facets.curation.response.copy.facet.dismiss.action = 不再建议

journal.window.facets.curation.response.copy.heading = 建议

journal.window.facets.curation.response.copy.preview.activities = 已更改的活动记录

journal.window.facets.curation.response.copy.preview.akas.label = 添加的别名

journal.window.facets.curation.response.copy.preview.emails.label = 新增的电子邮件地址

journal.window.facets.curation.response.copy.preview.facets.label = 分面关联

journal.window.facets.curation.response.copy.preview.labels = 已更改的说话人标签

journal.window.facets.curation.response.copy.preview.notes.source = 正在合并的名称下的笔记

journal.window.facets.curation.response.copy.preview.observations.label = 已移动的笔记

journal.window.facets.curation.response.copy.preview.partial = 这次合并也会并入分面关联和照片。

journal.window.facets.curation.response.copy.preview.segments.label = 已更新的说话人标签

journal.window.facets.curation.response.copy.preview.voiceprints.label = 已移动的声音样本

journal.window.facets.curation.response.copy.repair.required = { $slot1 } { $slot2 }

journal.window.facets.curation.response.copy.review.restore.action = 恢复到待检查

journal.window.facets.curation.response.copy.speaker.body = “{ $slot1 }”和“{ $slot2 }”可能是同一个说话人。要合并它们吗？

journal.window.facets.curation.response.copy.speaker.candidate.pair.body = 你的 journal 里有两个声音听起来很像。要合并它们吗？

journal.window.facets.curation.response.copy.speaker.candidate.pair.dismiss.action = 保持分开

journal.window.facets.curation.response.copy.speaker.candidate.pair.intervals.label = 时段

journal.window.facets.curation.response.copy.speaker.candidate.pair.merge.action = 合并声音

journal.window.facets.curation.response.copy.speaker.candidate.pair.similarity.label = 余弦

journal.window.facets.curation.response.copy.speaker.candidate.pair.source.label = 声音 1

journal.window.facets.curation.response.copy.speaker.candidate.pair.target.label = 声音 2

journal.window.facets.curation.response.copy.speaker.dismiss.action = 保持分开

journal.window.facets.curation.response.copy.speaker.merge.action = 检查合并

journal.window.facets.curation.response.detail.missing.field = 缺少 { $field_name }

journal.window.facets.curation.response.detail.unknown.group = 无法识别建议分组：{ $group }

journal.window.facets.curation.response.detail.unreadable.settings = 位于 { $settings_path } 的设置文件无法读取。你的设置没有更改。修复该文件，或从备份恢复 { $slot3 }，然后重试。

journal.window.facets.curation.response.entity.busy.detail = 实体合并的可能匹配的项正忙；重试

journal.window.facets.curation.response.error.detail.key.does.not.match.anchor.a = 键与 { $slot1 } 不匹配

journal.window.facets.curation.response.error.detail.key.does.not.match.source.id = 键与 { $slot1 } 不匹配

journal.window.facets.curation.response.error.message.a.required.field.is.missing = 缺少必填字段。

journal.window.facets.curation.response.error.message.one.of.those.values.couldn.t = 其中一个值无法使用。

journal.window.facets.curation.response.error.message.that.entity.operation.couldn.t.be = 该实体操作无法完成。

journal.window.facets.curation.response.error.message.that.list.isn.t.one.curation = 此列表不支持在建议页分页查看。

journal.window.facets.curation.response.error.message.the.entity.operation.is.busy = 该实体操作正忙。

journal.window.facets.curation.response.error.message.your.settings.couldn.t.be.read = 无法读取你的设置。

journal.window.facets.curation.response.pair.already.confirmed = 无法合并两个已确认的候选

journal.window.facets.curation.response.pair.already.merged = 这对候选已合并

journal.window.facets.curation.response.pair.anchor.absent = 未找到候选锚点

journal.window.facets.curation.response.pair.below.threshold = 这对候选低于检查阈值

journal.window.facets.curation.response.pair.rejected = 无法合并已拒绝的候选

journal.window.facets.curation.response.speaker.busy.detail = 说话人建议正忙；重试

journal.window.facets.curation.speaker.merge.question = “{ $source_name }”和“{ $target_name }”可能是同一个说话人。要合并它们吗？

journal.window.facets.curation.status.text.restore.to.review = 恢复到待检查

journal.window.facets.curation.suggestion.display.text.another.change.is.in.progress.try = 另一项更改正在进行。稍后重试。

journal.window.facets.curation.suggestion.display.text.automatic.review = 自动检查

journal.window.facets.curation.suggestion.display.text.couldn.t.apply.that.choice.refresh = 无法应用这个选择。刷新建议并重试。

journal.window.facets.curation.suggestion.display.text.couldn.t.save.that.change.try = 无法保存这项更改。重试。

journal.window.facets.curation.suggestion.display.text.facet.suggestions = 分面建议

journal.window.facets.curation.suggestion.display.text.names.to.clarify = 要澄清的名称

journal.window.facets.curation.suggestion.display.text.possible.duplicate.voices = 可能重复的声音

journal.window.facets.curation.suggestion.display.text.show.more = 显示更多

journal.window.facets.curation.suggestion.display.text.this.suggestion.or.one.of.its = 这条建议或其某个匹配已不可用。刷新建议。

journal.window.facets.curation.suggestions.accept = 接受

journal.window.facets.curation.suggestions.account.attributed.agent = 你的记述，如 { $agent_name } 所写

journal.window.facets.curation.suggestions.basis.agent.journal.shows = { $agent_name } 说它在你的 journal 里注意到了这件事

journal.window.facets.curation.suggestions.basis.agent.my.own.work = { $agent_name } 说这是它直接了解到的

journal.window.facets.curation.suggestions.basis.agent.outside.source = { $agent_name } 说它在你的 journal 之外发现了这件事

journal.window.facets.curation.suggestions.basis.agent.owner.said = { $agent_name } 说是你告诉它的

journal.window.facets.curation.suggestions.cancel = 取消

journal.window.facets.curation.suggestions.dismiss = 关闭

journal.window.facets.curation.suggestions.earlier.accepted = 你已接受

journal.window.facets.curation.suggestions.earlier.agent = 先前的智能体

journal.window.facets.curation.suggestions.earlier.dismissed = 你已关闭它

journal.window.facets.curation.suggestions.earlier.in.duplicates = 在可能的重复项中

journal.window.facets.curation.suggestions.earlier.not.accepted = 未接受

journal.window.facets.curation.suggestions.earlier.stale = 已更改

journal.window.facets.curation.suggestions.edit = 编辑

journal.window.facets.curation.suggestions.edit.name.label = 名称

journal.window.facets.curation.suggestions.filter.empty.agent = 没有来自 { $agent_name } 的待检查建议。

journal.window.facets.curation.suggestions.filter.only.agent = 仅来自 { $agent_name }。

journal.window.facets.curation.suggestions.group = 来自你的智能体

journal.window.facets.curation.suggestions.keep.name = 要使用的名称

journal.window.facets.curation.suggestions.kind.name = 一个名称

journal.window.facets.curation.suggestions.kind.same.person = 同一个人

journal.window.facets.curation.suggestions.kind.what.happened = 实际发生的事

journal.window.facets.curation.suggestions.kind.who.said.it = 是谁说的

journal.window.facets.curation.suggestions.lines.assigned.named = { $quantity ->
    *[other] 这 { $count } 句发言是 { $speaker } 说的
}

journal.window.facets.curation.suggestions.lines.assigned.owner = { $quantity ->
    *[other] 这 { $count } 句发言是 { $speaker_start }你{ $speaker_end }说的
}

journal.window.facets.curation.suggestions.lines.assigned.unknown = { $quantity ->
    *[other] 这 { $count } 句发言是 { $speaker_start }你不认识的人{ $speaker_end }说的
}

journal.window.facets.curation.suggestions.name.alias = { $former_name }，又称 { $new_name }

journal.window.facets.curation.suggestions.name.change = { $former_name } → { $new_name }

journal.window.facets.curation.suggestions.now = 你的 journal 说

journal.window.facets.curation.suggestions.now.people = 你的 journal 有

journal.window.facets.curation.suggestions.ok = 确定

journal.window.facets.curation.suggestions.open = 打开

journal.window.facets.curation.suggestions.open.activity = 打开这项活动

journal.window.facets.curation.suggestions.open.duplicates = 打开可能的重复项

journal.window.facets.curation.suggestions.open.lines = 打开这些发言

journal.window.facets.curation.suggestions.open.person.name = 打开 { $person_name }

journal.window.facets.curation.suggestions.person.facet.membership = 在 { $facet_list } 中

journal.window.facets.curation.suggestions.person.notes.count = { $quantity ->
    *[other] { $count } 条笔记
}

journal.window.facets.curation.suggestions.person.voice.samples.count = { $quantity ->
    *[other] { $count } 个声音样本
}

journal.window.facets.curation.suggestions.receipt.accepted.alias = 已接受 { $agent_name } 的建议。{ $former_name } 现在又称 { $new_name }。

journal.window.facets.curation.suggestions.receipt.accepted.ask = 已接受 { $agent_name } 的建议。你的 journal 会重新思考这件事。

journal.window.facets.curation.suggestions.receipt.accepted.ask.unconfirmed = 已接受 { $agent_name } 的建议并已保存，但你的 journal 无法确认它会重新思考这件事。

journal.window.facets.curation.suggestions.receipt.accepted.merged.people = 已接受 { $agent_name } 的建议。{ $merged_name } 和 { $kept_name } 现在是同一个人，称为 { $kept_name }。

journal.window.facets.curation.suggestions.receipt.accepted.partial = 已接受 { $agent_name } 对这项活动的建议。其他一些活动无法更新。

journal.window.facets.curation.suggestions.receipt.accepted.rename = 已接受 { $agent_name } 的建议。{ $former_name } 现在是 { $new_name }。

journal.window.facets.curation.suggestions.receipt.accepted.simple = 已接受 { $agent_name } 的建议。

journal.window.facets.curation.suggestions.receipt.dismissed.agent = 已关闭。如果 { $agent_name } 再次建议这个，会告知 { $agent_name } 你已经拒绝。

journal.window.facets.curation.suggestions.receipt.undone.alias = 已撤销。{ $new_name } 不再是 { $former_name } 的另一个名称。

journal.window.facets.curation.suggestions.receipt.undone.rename = 已撤销。{ $new_name } 又是 { $former_name }。

journal.window.facets.curation.suggestions.retry = 重试

journal.window.facets.curation.suggestions.same.person.merge.action = 合并到“{ $kept_name }”

journal.window.facets.curation.suggestions.show.all = 显示每个智能体

journal.window.facets.curation.suggestions.show.more = 显示更多

journal.window.facets.curation.suggestions.stale.changed.after.agent = 这在 { $agent_name } 建议之后已更改，因此没有可接受的内容。现在的情况是：

journal.window.facets.curation.suggestions.stale.chip = 已更改

journal.window.facets.curation.suggestions.stale.pair.changed.after.agent = { $first_name } 或 { $second_name } 在 { $agent_name } 建议这个之后已更改，因此没有可接受的内容。

journal.window.facets.curation.suggestions.stale.pair.journal.candidate = 你的 journal 已经在问 { $first_name } 和 { $second_name } 是不是同一个人。你可以在可能的重复项里回答。

journal.window.facets.curation.suggestions.stale.pair.journal.question = 你的 journal 自己有一个关于 { $first_name } 和 { $second_name } 的问题，因此这里没有可接受的内容。

journal.window.facets.curation.suggestions.stale.pair.owner.answered = 你已经让 { $first_name } 和 { $second_name } 保持分开，因此没有可接受的内容。

journal.window.facets.curation.suggestions.suggested = 建议

journal.window.facets.curation.suggestions.then = 如果你接受

journal.window.facets.curation.suggestions.then.account.days = 你的 journal 会根据你的记述重新思考这项活动，也会重新思考 { $affected_days } 的内容。

journal.window.facets.curation.suggestions.then.activities.days = { $quantity ->
    *[other] 你的 journal 会重新思考这 { $count } 项活动，也会重新思考 { $affected_days } 的内容。
}

journal.window.facets.curation.suggestions.then.alias.name = 你的 journal 也会称这个人为 { $new_name }。较早的版本留在版本历史中，你可以在那里恢复它。

journal.window.facets.curation.suggestions.then.merge.people = 你的 journal 会保留一个名为 { $kept_name } 的人物条目，将 { $merged_name } 保留为别名，并把与 { $merged_name } 关联的所有内容移到保留的条目下。合并无法撤销。

journal.window.facets.curation.suggestions.then.retain.previous.name = 你的 journal 从现在起称这个人为 { $new_name }。{ $former_name } 留在版本历史中，你可以在那里恢复它。

journal.window.facets.curation.suggestions.undo = 撤销

journal.window.facets.curation.suggestions.undone.plain = 已撤销。

journal.window.facets.curation.suggestions.updating = 正在更新…

journal.window.facets.curation.suggestions.why = 原因

journal.window.facets.curation.text.loading.suggestions = 正在加载建议…

journal.window.facets.curation.visible.text.cluster = 聚类：

journal.window.facets.curation.visible.text.could.not.load.suggestions = 无法加载建议。

journal.window.facets.curation.visible.text.day = 日期：

journal.window.facets.curation.visible.text.loading.suggestions = 正在加载建议…

journal.window.facets.curation.visible.text.segment = 段：

journal.window.facets.curation.visible.text.source = 来源：

journal.window.facets.curation.visible.text.stream = 数据流：

journal.window.facets.curation.window.explanation.a.close.spelling.match.was.chosen = 已自动选择了一个拼写接近的匹配

journal.window.facets.curation.window.explanation.couldn.t.accept.that.so.nothing = 无法接受，因此没有任何更改。过一会儿再试。

journal.window.facets.curation.window.explanation.couldn.t.load.what.your.agents = 无法加载你的智能体所建议的内容。

journal.window.facets.curation.window.explanation.couldn.t.undo.that.because.you = 无法撤销，因为你在那之后更改过。你的更改会留着。

journal.window.facets.curation.window.explanation.earlier.from.your.agents = 更早，来自你的智能体

journal.window.facets.curation.window.explanation.merge.them.into.one.person = 把他们合并为一个人

journal.window.facets.curation.window.explanation.possible.duplicate.speaker.names = 可能重复的说话人名称

journal.window.facets.curation.window.explanation.saved.for.some.activities = 已为部分活动保存

journal.window.facets.curation.window.explanation.that.didn.t.go.through.try = 没有成功。重试。

journal.window.facets.curation.window.explanation.the.names.have.little.in.common = 这些名称没什么共同点

journal.window.facets.curation.window.explanation.the.suggested.entity.is.no.longer = 建议的实体已经不在这里

journal.window.facets.curation.window.explanation.the.suggested.entity.is.not.a = 这里建议的项都没有保存为“人”。如果其中有某一项是人，在实体视图中将其类型设为“人”。

journal.window.facets.curation.window.explanation.this.can.t.be.accepted.right = 现在无法接受。

journal.window.facets.curation.window.explanation.this.was.a.recording.or.video = 这是当时正在播放的录音或视频

journal.window.facets.curation.window.explanation.undone.but.your.journal.couldn.t = 已撤销，但你的 journal 无法确认它会重新思考这件事。

journal.window.facets.curation.window.explanation.undone.your.journal.will.think.about = 已撤销。你的 journal 会重新思考这件事，不再包含那项更改。

journal.window.facets.curation.window.explanation.what.you.accept.is.kept.as = 你接受的内容会作为你自己的记述留着。

journal.window.facets.curation.window.explanation.you.accepted.it.then.undid.it = 你接受了，然后又撤销了

journal.window.facets.curation.window.explanation.you.kept.them.separate = 你让它们保持分开

journal.window.facets.curation.window.explanation.your.account.of.it = 你的记述

journal.window.facets.curation.window.explanation.your.journal.didn.t.answer.so = 你的 journal 没有回应，因此这可能已经完成。再次尝试不会做两次。

journal.window.facets.curation.window.explanation.your.journal.didn.t.answer.so.variant2 = 你的 journal 没有回应，因此这可能已经被接受。再次尝试不会接受两次。

journal.window.facets.curation.window.explanation.your.journal.will.think.this.through = 你的 journal 会把这次活动当作观看或收听的内容重新思考，不再把其中的人算作参与者。

journal.window.facets.experiences.action.add = 添加

journal.window.facets.experiences.action.back.to.list = 返回列表

journal.window.facets.experiences.action.cancel = 取消

journal.window.facets.experiences.action.done = 完成

journal.window.facets.experiences.action.edit = 编辑

journal.window.facets.experiences.action.edit.activities = 添加或移除活动

journal.window.facets.experiences.action.hide = 隐藏

journal.window.facets.experiences.action.load.more = 加载更早的经历

journal.window.facets.experiences.action.new = 新建经历

journal.window.facets.experiences.action.open.in.activities = 在活动中打开

journal.window.facets.experiences.action.open.photo = 打开照片

journal.window.facets.experiences.action.open.transcripts = 在记忆中打开

journal.window.facets.experiences.action.remove = 移除

journal.window.facets.experiences.action.save.changes = 保存更改

journal.window.facets.experiences.action.share = 分享

journal.window.facets.experiences.action.show.hidden = 显示已隐藏

journal.window.facets.experiences.action.stop.showing.hidden = 停止显示已隐藏

journal.window.facets.experiences.action.undo = 撤销

journal.window.facets.experiences.action.unhide = 取消隐藏

journal.window.facets.experiences.activities.alike = 其中一些活动看起来一样，所以无法在这里移除。查看当天，看看那里有什么。

journal.window.facets.experiences.activities.cross.helper = 会显示其他分面中相关日期的活动。这条经历仍留在 { $facet_name }。

journal.window.facets.experiences.activities.cross.toggle = 包含其他分面的活动

journal.window.facets.experiences.activities.heading = 这条经历里的活动

journal.window.facets.experiences.activities.included = 已包含

journal.window.facets.experiences.activities.nearby.cross = 各分面中相关日期的活动

journal.window.facets.experiences.activities.nearby.empty.cross = 各分面中没有其他相关日期的活动。

journal.window.facets.experiences.activities.nearby.empty.facet = { $facet_name } 中没有其他相关日期的活动。

journal.window.facets.experiences.activities.nearby.facet = { $facet_name } 中相关日期的活动

journal.window.facets.experiences.activities.remove.note = 移除一项活动后，你的 journal 不会再自动把它加回来。

journal.window.facets.experiences.detail.not.found = 在你的 journal 里找不到这段经历。你可以从列表中选择另一段。

journal.window.facets.experiences.activities.update.error = 无法更新活动。没有任何更改。

journal.window.facets.experiences.create.day = 日期

journal.window.facets.experiences.create.error = 无法创建这条经历。没有任何更改。

journal.window.facets.experiences.create.facet = 分面

journal.window.facets.experiences.create.fold.summary = { $quantity ->
   *[other] { $count } 项来自 { $source } 的活动，{ $start } 至 { $end }
}

journal.window.facets.experiences.create.heading = 新建经历

journal.window.facets.experiences.create.no.activities = 这一天没有找到活动。

journal.window.facets.experiences.create.optional.placeholder = 留空，让你的 journal 写一个

journal.window.facets.experiences.create.pick.activities = 选择要归到一起的活动

journal.window.facets.experiences.create.submit = 创建经历

journal.window.facets.experiences.create.summary.optional = 摘要（可选）

journal.window.facets.experiences.create.title.optional = 标题（可选）

journal.window.facets.experiences.create.validation.pick = 至少选择一项活动，才能开始一条经历。

journal.window.facets.experiences.cue.edited = 由你编辑

journal.window.facets.experiences.cue.hidden = 已隐藏

journal.window.facets.experiences.cue.shared.by = 由 { $name } 分享

journal.window.facets.experiences.day.show.all = 显示所有日期

journal.window.facets.experiences.detail.placeholder = 选择一条经历，以阅读它的时刻和构成它的活动。

journal.window.facets.experiences.edit.helper = 只要对应的活动还在这条经历里，你编辑过的字段就会保留你写的内容。

journal.window.facets.experiences.edit.save.error = 无法保存你的更改。没有任何更改。

journal.window.facets.experiences.empty.all.body = 一天结束后，你的 journal 会把值得记下的事情归在一起。你也可以自行选择活动，把它们归为一条经历。

journal.window.facets.experiences.empty.all.heading = 还没有经历

journal.window.facets.experiences.empty.day.create = 用这一天的活动创建一条经历

journal.window.facets.experiences.empty.day.heading = 这一天没有经历

journal.window.facets.experiences.empty.day.none.body = 这一天有活动后，值得记下的事情就会显示在这里。

journal.window.facets.experiences.empty.day.none.heading = 这一天没有经历或活动

journal.window.facets.experiences.empty.day.view.activities = 查看活动

journal.window.facets.experiences.empty.day.with.activities = { $quantity ->
    *[other] { $count } 项活动仍留在活动页。你的 journal 只会把值得记下的事情整理成经历，你也可以自行创建一条经历。
}

journal.window.facets.experiences.empty.facet.body = 其他分面有你可以浏览的经历。

journal.window.facets.experiences.empty.facet.heading = { $facet_name } 里没有经历

journal.window.facets.experiences.empty.facet.show.all = 显示所有分面

journal.window.facets.experiences.error.access.removed.confirm.shared.memories.came.out.group = 对方的访问权限已移除。你的 journal 无法确认对方分享的记忆是否已从群组移除。再次选择移除即可完成。

journal.window.facets.experiences.error.account.cant.make.change.space = 此账户无法对这个空间做这项更改。

journal.window.facets.experiences.error.account.host.returned.different.photo = 你的 journal 无法通过托管你的 Atmosphere 账户的服务器验证这张照片。

journal.window.facets.experiences.error.account.member.space = 你的账户不是这个空间的成员。

journal.window.facets.experiences.error.another.sharing.change.still.progress = 另一项分享更改仍在进行中。

journal.window.facets.experiences.error.check.experience.being.updated = 你的 journal 无法检查这条经历是否正在更新。

journal.window.facets.experiences.error.choose.between.one.people = 选择 1 到 100 人。

journal.window.facets.experiences.error.choose.group.name.characters.or.fewer = 选择不超过 120 个字符的群组名称。

journal.window.facets.experiences.error.choose.much.experience.share = 选择这条经历要分享多少。

journal.window.facets.experiences.error.choose.one.person.or.give.group.name = 选择一个人，或给群组起一个名称。

journal.window.facets.experiences.error.choose.someone.other.than.own.account = 选择你自己的账户以外的人。

journal.window.facets.experiences.error.choose.someone.remove = 选择要移除的人。

journal.window.facets.experiences.error.confirm.access.space = 你的 journal 无法确认谁有这个空间的访问权限。

journal.window.facets.experiences.error.confirm.change.account.host = 你的 journal 无法向托管你账户的服务器确认这项更改。

journal.window.facets.experiences.error.confirm.photo.reached.account.host = 你的 journal 无法确认这张照片已送达托管你账户的服务器。

journal.window.facets.experiences.error.confirm.shared.memories.were.removed.link.still.here = 你的 journal 无法确认你已分享的记忆已被移除。链接仍在。

journal.window.facets.experiences.error.confirm.space.created.try.again.finish.linking = 你的 journal 无法确认这个空间是否已创建。重试以完成关联。

journal.window.facets.experiences.error.experience.changed.being.shared = 这条经历在分享过程中发生了更改。

journal.window.facets.experiences.error.experience.no.visible.activities.share = 这条经历没有可见的活动可分享。

journal.window.facets.experiences.error.find.account = 你的 journal 无法找到该账户。

journal.window.facets.experiences.error.find.experience = 你的 journal 无法找到该经历。

journal.window.facets.experiences.error.find.group.member = 你的 journal 无法找到该群组成员。

journal.window.facets.experiences.error.find.link = 你的 journal 无法找到该链接。

journal.window.facets.experiences.error.find.shared.memory = 你的 journal 无法找到该条已分享的记忆。

journal.window.facets.experiences.error.finish.request = 你的 journal 无法完成该请求。

journal.window.facets.experiences.error.finish.signing.out = 你的 journal 无法完成退出登录。

journal.window.facets.experiences.error.forget.sign = 你的 journal 无法忘记你的这项登录。

journal.window.facets.experiences.error.group.choose.space = 这个群组列出了不止一个已分享记忆空间。使用你想要打开的那个空间的链接。

journal.window.facets.experiences.error.group.no.listing = 这个群组还没有列出已分享记忆空间。

journal.window.facets.experiences.error.group.sign.in = 重新登录 Atmosphere，让你的 journal 能检查谁可以读取这个群组的记忆。

journal.window.facets.experiences.error.invalid.experience.time = 经历时间无效。

journal.window.facets.experiences.error.invalid.experience.time.range = 经历时间范围无效。

journal.window.facets.experiences.error.invite.name.shared.memory.space = 此邀请没有指明分享记忆的空间。

journal.window.facets.experiences.error.invite.valid.space.address = 此邀请没有有效的空间地址。

journal.window.facets.experiences.error.item.experience.changed.open.share.sheet.again = 这条经历里的一项已更改。重新打开分享面板。

journal.window.facets.experiences.error.link.sharing.access = 此链接没有分享访问权限。

journal.window.facets.experiences.error.only.person.started.group.change.members = 只有发起这个群组的人可以更改其成员。

journal.window.facets.experiences.error.open.connection = 你的 journal 无法打开它的连接。

journal.window.facets.experiences.error.open.sharing.settings = 你的 journal 无法打开它的分享设置。

journal.window.facets.experiences.error.open.sign.callback = 无法开始登录。再次尝试登录。

journal.window.facets.experiences.error.page.shared.memories.no.longer.available = 这一页已分享的记忆不再可用。

journal.window.facets.experiences.error.photo.available = 这张照片在你的 journal 里不可用。

journal.window.facets.experiences.error.prepare.photo.sharing = 你的 journal 无法准备这张照片以供分享。

journal.window.facets.experiences.error.read.experience = 你的 journal 无法读取该经历。

journal.window.facets.experiences.error.read.or.save.sharing.settings = 你的 journal 无法读取或保存你的分享设置。

journal.window.facets.experiences.error.read.received.memories = 你的 journal 无法读取它收到的记忆。

journal.window.facets.experiences.error.read.selected.photo = 你的 journal 无法读取所选照片。

journal.window.facets.experiences.error.read.share.date = 你的 journal 无法读取分享日期。

journal.window.facets.experiences.error.read.share.settings = 你的 journal 无法读取分享设置。

journal.window.facets.experiences.error.read.sign = 你的 journal 无法读取你的这项登录。

journal.window.facets.experiences.error.received.photo.match.shared.memory = 一张收到的照片与已分享的记忆不匹配。

journal.window.facets.experiences.error.remove.received.copy = 你的 journal 无法移除它收到的副本。

journal.window.facets.experiences.error.renew.sign.account.host = 你的 journal 无法通过托管你账户的服务器续期这项登录。

journal.window.facets.experiences.error.save.received.memory = 你的 journal 无法保存一条收到的记忆。

journal.window.facets.experiences.error.save.received.photo = 你的 journal 无法保存一张收到的照片。

journal.window.facets.experiences.error.sign.account.you.used.link = 登录你用于此链接的账户。

journal.window.facets.experiences.error.sign.atmosphere.account.make.change = 登录你的 Atmosphere 账户以进行这项更改。

journal.window.facets.experiences.error.sign.atmosphere.account.you.used.link.so.finish.removing.shared.copy = 登录你用于此链接的 Atmosphere 账户，以便你的 journal 完成移除已分享的副本。

journal.window.facets.experiences.error.space.exists.confirm.access = 空间已存在。你的 journal 无法确认谁有访问权限。用同样的人重试以完成关联。

journal.window.facets.experiences.error.space.exists.confirm.group.name = 空间已存在。你的 journal 无法确认它的群组名称。用同样的名称和人重试，以完成群组设置。

journal.window.facets.experiences.error.space.host.different.access.settings = 托管你账户的服务器上，这个空间的访问设置不同。

journal.window.facets.experiences.error.space.publish.access.settings = 这个空间不公开它的访问设置。

journal.window.facets.experiences.error.start.sign = 你的 journal 无法开始登录。

journal.window.facets.experiences.error.start.sign.account.host = 你的 journal 无法通过托管该账户的服务器开始登录。

journal.window.facets.experiences.error.verify.account = 你的 journal 无法验证该账户。

journal.window.facets.experiences.error.verify.member.space = 你的 journal 无法验证这个空间的一名成员。

journal.window.facets.experiences.error.verify.person.started.space = 你的 journal 无法验证发起这个空间的人。

journal.window.facets.experiences.error.verify.read.space = 你的 journal 无法验证谁可以读取这个空间。

journal.window.facets.experiences.error.verify.senders.account.name = 你的 journal 无法验证发送者的账户名称。

journal.window.facets.experiences.error.verify.shared.memory = 你的 journal 无法验证谁分享了这条记忆。

journal.window.facets.experiences.error.will.retry.confirm.shared.copy.removed = 你的 journal 无法确认移除。它会重试。

journal.window.facets.experiences.field.moments = 时刻

journal.window.facets.experiences.field.summary = 摘要

journal.window.facets.experiences.field.time = 时间

journal.window.facets.experiences.field.time.end = 结束时间

journal.window.facets.experiences.field.title = 标题

journal.window.facets.experiences.field.what.happened = 发生了什么

journal.window.facets.experiences.group.add = 用 Atmosphere 用户名添加成员

journal.window.facets.experiences.group.name = 群组名称

journal.window.facets.experiences.group.name.help = 群组里的每个人都会看到这个名称。

journal.window.facets.experiences.group.roster.note = 群组里的每个人都能看到还有谁在里面，也可以在这里分享自己的经历。

journal.window.facets.experiences.group.submit = 发起这个群组

journal.window.facets.experiences.group.title = 发起群组

journal.window.facets.experiences.heading = 经历

journal.window.facets.experiences.heading.moments = 时刻

journal.window.facets.experiences.hidden.footer.count = { $quantity ->
    *[other] { $count } 个已隐藏
}

journal.window.facets.experiences.hidden.showing.count = { $quantity ->
    *[other] 显示 { $count } 个已隐藏
}

journal.window.facets.experiences.hide.error = 无法隐藏这条经历。没有任何更改。

journal.window.facets.experiences.hold.kept = 按你写的留着

journal.window.facets.experiences.hold.release = 让你的 journal 重写

journal.window.facets.experiences.hold.release.confirm.action.moment = 重写已保存的时刻

journal.window.facets.experiences.hold.release.confirm.action.summary = 重写已保存的摘要

journal.window.facets.experiences.hold.release.confirm.action.title = 重写已保存的标题

journal.window.facets.experiences.hold.release.confirm.body.moment = 这会用你的 journal 新写的版本替换你保存的时刻描述。这次重写无法撤销。

journal.window.facets.experiences.hold.release.confirm.body.summary = 这会用你的 journal 的新摘要替换你保存的摘要措辞。你无法撤销这次重写。

journal.window.facets.experiences.hold.release.confirm.body.title = 这会用你的 journal 的新标题替换你保存的标题。你无法撤销这次重写。

journal.window.facets.experiences.hold.release.confirm.cancel = 保留我的措辞

journal.window.facets.experiences.hold.release.confirm.title.moment = 让你的 journal 重写这个时刻？

journal.window.facets.experiences.hold.release.confirm.title.summary = 让你的 journal 重写这条摘要？

journal.window.facets.experiences.hold.release.confirm.title.title = 让你的 journal 重写这个标题？

journal.window.facets.experiences.hold.release.receipt.moment = 已将一个新时刻加入队列。它会在后台更新。

journal.window.facets.experiences.hold.release.receipt.summary = 已将一个新摘要加入队列。它会在后台更新。

journal.window.facets.experiences.hold.release.receipt.title = 已将一个新标题加入队列。它会在后台更新。

journal.window.facets.experiences.invite.back = 返回分享 { $title }

journal.window.facets.experiences.invite.body = 用你们平时联系的方式发送链接。链接可以在对方的 journal 或任何能读取已分享记忆的应用中打开。

journal.window.facets.experiences.invite.copy = 复制链接

journal.window.facets.experiences.invite.heading = 向 { $name } 发送此链接

journal.window.facets.experiences.invite.more = 其他打开方式

journal.window.facets.experiences.invite.more.body = 这是这个空间自己的地址。任何能读取已分享的记忆的 journal 或应用都可以从这里打开它。

journal.window.facets.experiences.invite.privacy = 链接会打开 solstone.app 上的页面，但指明你的空间的那部分链接会留在对方的浏览器里，sol pbc 始终无法得知这一部分。

journal.window.facets.experiences.join.action = 加入

journal.window.facets.experiences.join.body = 你会在“分享给你的”下看到 { $name } 分享的内容。加入不会分享你的任何经历。

journal.window.facets.experiences.join.body.someone = 你会在“分享给你的”下看到对方分享的内容。加入不会分享你的任何经历。

journal.window.facets.experiences.join.done = 你已加入。{ $name } 分享的内容会显示在“分享给你的”下。

journal.window.facets.experiences.join.from = 此邀请来自 { $account }。

journal.window.facets.experiences.join.later = 暂不

journal.window.facets.experiences.join.open = 打开分享给你的内容

journal.window.facets.experiences.join.paste.help = 粘贴发给你的内容：以 { $invite_prefix } 开头的邀请链接、以 { $space_prefix } 开头的空间地址，或者群组的用户名或 DID。

journal.window.facets.experiences.join.paste.invalid = 这不是邀请链接、空间地址，也不是群组的用户名或 DID。核对发给你的内容。

journal.window.facets.experiences.join.paste.label = 邀请链接、空间地址或群组用户名

journal.window.facets.experiences.join.paste.open = 打开邀请

journal.window.facets.experiences.join.shareback = 你也可以在你选择的任何时候，在这里与 { $name } 分享你的经历。

journal.window.facets.experiences.join.signin = 要加入，先使用你的 Atmosphere 账户登录。

journal.window.facets.experiences.join.title = { $name } 想与你分享经历

journal.window.facets.experiences.join.title.someone = 有人想与你分享经历

journal.window.facets.experiences.join.who = 在这个空间里

journal.window.facets.experiences.link.close.group = 关闭这个群组

journal.window.facets.experiences.link.close.group.body = 你分享的所有内容都会从群组中移除，之后谁也无法再往群组里添加内容。其他人已经拿到的副本仍由他们保留。

journal.window.facets.experiences.link.handle = 对方的 Atmosphere 用户名

journal.window.facets.experiences.link.handle.help = 向对方索取。它看起来像一个网址。

journal.window.facets.experiences.link.handle.placeholder = 例如 rosaline.verona.example

journal.window.facets.experiences.link.leave.group = 离开这个群组

journal.window.facets.experiences.link.leave.group.body = 你的经历会从中移出，你也不再收到对方的经历。别人已经持有的副本仍留在他们那里。

journal.window.facets.experiences.link.notfound = 无法找到 { $handle }。与对方核对拼写。

journal.window.facets.experiences.link.shareback = 也让对方在这里分享自己的经历

journal.window.facets.experiences.link.shareback.help = 对方的 journal 或应用可以向这个空间添加内容，这样你就能看到对方分享的内容。

journal.window.facets.experiences.link.shared.list = 你在这里分享过的内容

journal.window.facets.experiences.link.shared.none = 还没有。

journal.window.facets.experiences.link.title = 关联一个人

journal.window.facets.experiences.link.unlink = 取消关联 { $name }

journal.window.facets.experiences.link.unlink.body = 你与 { $name } 分享的所有内容都会从你的空间里移出。对方已经持有的副本仍留在他们那里。

journal.window.facets.experiences.load.error = 无法加载经历。重新加载以重试。

journal.window.facets.experiences.loading = 正在加载经历…

journal.window.facets.experiences.loading.more = 正在加载更早的经历…

journal.window.facets.experiences.media.photo.alt = 来自这个时刻的照片

journal.window.facets.experiences.member.add = 添加某人

journal.window.facets.experiences.member.add.help = 你添加的人可以看到这里已经分享的所有内容。

journal.window.facets.experiences.member.can.see = 能看到

journal.window.facets.experiences.member.can.share = 能看到并分享

journal.window.facets.experiences.member.heading = 在这个空间里

journal.window.facets.experiences.member.remove = 移除

journal.window.facets.experiences.member.remove.body = 他们不再从这个群组收到新的和更新后的经历。他们已经持有的仍留在他们那里。

journal.window.facets.experiences.member.remove.title = 将 { $name } 从 { $group } 中移除？

journal.window.facets.experiences.member.you = 你

journal.window.facets.experiences.meta.moments.count = { $quantity ->
    *[other] { $count } 个时刻
}

journal.window.facets.experiences.meta.photos.count = { $quantity ->
    *[other] { $count } 张照片
}

journal.window.facets.experiences.meta.about = 关于 { $names }

journal.window.facets.experiences.meta.with = 与 { $people }

journal.window.facets.experiences.moment.add = 添加时刻

journal.window.facets.experiences.moment.from = 来自 { $activity }

journal.window.facets.experiences.moment.move.down = 下移时刻

journal.window.facets.experiences.moment.move.up = 上移时刻

journal.window.facets.experiences.moment.photo.attach = 附加

journal.window.facets.experiences.moment.photo.attached = 已附加

journal.window.facets.experiences.moment.photos.empty = 这条经历的活动没有附加照片。

journal.window.facets.experiences.moment.photos.label = 这个时刻里的照片

journal.window.facets.experiences.moment.remove = 移除时刻

journal.window.facets.experiences.people.account = 你的 Atmosphere 账户

journal.window.facets.experiences.people.account.none = 分享使用你的 Atmosphere 账户。从这里登录，你的 journal 会留着这项登录。

journal.window.facets.experiences.people.account.renew = 在 { $date } 前再次登录，以继续分享。

journal.window.facets.experiences.people.account.signed = 已登录为 { $handle }

journal.window.facets.experiences.people.account.signin = 使用 Atmosphere 登录

journal.window.facets.experiences.people.account.signout = 退出登录

journal.window.facets.experiences.people.detail.placeholder = 选择一个人或一个群组，查看你与他们分享的内容。

journal.window.facets.experiences.people.empty.detail = 与他人关联或创建群组后，你分享给他们的内容会显示在这里。

journal.window.facets.experiences.people.empty.groups = 还没有群组。

journal.window.facets.experiences.people.empty.people = 还没有关联任何人。

journal.window.facets.experiences.people.groups = 群组

journal.window.facets.experiences.people.join.invite = 通过邀请加入

journal.window.facets.experiences.people.link.person = 关联一个人

journal.window.facets.experiences.people.people = 人

journal.window.facets.experiences.people.row.invited = 邀请于 { $date }

journal.window.facets.experiences.people.start.group = 发起群组

journal.window.facets.experiences.people.unbuilt = 这个构建里还没有人和群组。

journal.window.facets.experiences.preview.made.from = 源自这些活动

journal.window.facets.experiences.preview.parts = { $quantity ->
    *[other] { $count } 段
}

journal.window.facets.experiences.preview.with = 与 { $names }

journal.window.facets.experiences.prov.parts.hide = { $quantity ->
    *[other] 隐藏它的段
}

journal.window.facets.experiences.prov.parts.show = { $quantity ->
    *[other] 显示它的 { $count } 段
}

journal.window.facets.experiences.provenance.helper = 打开一项活动以查看全部详细信息，或直接跳到一段转写。

journal.window.facets.experiences.provenance.summary = { $quantity ->
    *[other] 基于 { $count } 个活动
}

journal.window.facets.experiences.receipt.copied = 链接已复制。

journal.window.facets.experiences.receipt.linked = 已与 { $name } 关联。把链接发给对方，这样对方就能找到你分享的内容。

journal.window.facets.experiences.receipt.photos.omitted = { $count ->
    *[other] 已分享给 { $name }，未包含你所选的 { $count } 张照片。
}

journal.window.facets.experiences.receipt.saved = 已保存。{ $name } 会得到新版本。

journal.window.facets.experiences.receipt.shared = 已分享给 { $name }。这条经历更新时，对方的副本也会更新。

journal.window.facets.experiences.receipt.unshared = 已取消分享给 { $name }。

journal.window.facets.experiences.received.empty.body = 当与你关联的人分享一次经历时，它会显示在这里，并标出是谁分享的。

journal.window.facets.experiences.received.empty.heading = 还没有分享给你的内容

journal.window.facets.experiences.received.footer = { $name } 分享了这个。对方更改它时，它会更新。

journal.window.facets.experiences.received.from.group = 在 { $group } 里

journal.window.facets.experiences.received.lost = 你已不在 { $name } 的空间里。你已经有的内容仍在这里。

journal.window.facets.experiences.received.made.from.help = { $name } 分享了这些活动发生的时间，未分享活动正文。

journal.window.facets.experiences.received.no.reshare = 分享给你的经历不能从你的 journal 再分享出去。

journal.window.facets.experiences.received.private = 它不会归入你自己的经历列表。

journal.window.facets.experiences.received.unbuilt = 分享给你的经历还不在这个构建里。

journal.window.facets.experiences.review.activities = { $quantity ->
    *[other] { $count } 个活动
}

journal.window.facets.experiences.scope.activities = { $quantity ->
    *[other] { $count } 个活动标题及其时间
}

journal.window.facets.experiences.scope.all = 所有分面

journal.window.facets.experiences.scope.facet = 正在显示 { $facet_name }

journal.window.facets.experiences.scope.moments = { $quantity ->
    *[other] { $count } 个时刻
}

journal.window.facets.experiences.scope.people = { $quantity ->
    *[other] { $count } 个人
}

journal.window.facets.experiences.scope.photos = { $quantity ->
    *[other] { $count } 张照片
}

journal.window.facets.experiences.scope.places = { $quantity ->
    *[other] { $count } 个地点
}

journal.window.facets.experiences.shared.action.another = 分享给其他人

journal.window.facets.experiences.shared.action.change = 更改

journal.window.facets.experiences.shared.action.review = 检查

journal.window.facets.experiences.shared.action.unshare = 取消分享

journal.window.facets.experiences.shared.heading = 已分享给

journal.window.facets.experiences.shared.left.out = { $quantity ->
    *[other] { $count } 项已排除
}

journal.window.facets.experiences.shared.state.ok = 已是最新

journal.window.facets.experiences.shared.state.review = 等待你检查

journal.window.facets.experiences.shared.state.review.body = 这次经历有部分内容在等待检查：{ $parts }。在你检查之前，这部分内容不会发给 { $name }。

journal.window.facets.experiences.shared.state.signin = 再次登录

journal.window.facets.experiences.shared.state.signin.body = 登录你用于这条链接的 Atmosphere 账户，以完成分享。

journal.window.facets.experiences.shared.state.updating = 正在更新

journal.window.facets.experiences.shared.state.updating.body = 你的 journal 正在重写这次经历的部分内容。完成后，{ $name } 会得到新版本。

journal.window.facets.experiences.shared.state.waiting = 等待发送

journal.window.facets.experiences.shared.state.waiting.body = 你的选择已保存。你的 journal 会重试。

journal.window.facets.experiences.shared.tier.full = 概览、时刻、照片和活动

journal.window.facets.experiences.shared.tier.moments = 概览、时刻和照片

journal.window.facets.experiences.shared.tier.overview = 仅概览

journal.window.facets.experiences.sheet.act.goes = 发给 { $name }

journal.window.facets.experiences.sheet.act.goes.heading = 它的标题，“{ $title }”

journal.window.facets.experiences.sheet.act.goes.parts = { $quantity ->
    *[other] 它的 { $count } 段各自开始和结束的时间
}

journal.window.facets.experiences.sheet.act.goes.times = 它进行的时间，{ $time }

journal.window.facets.experiences.sheet.act.hide = 隐藏将发出的内容

journal.window.facets.experiences.sheet.act.show = 显示将发出的内容

journal.window.facets.experiences.sheet.act.stays = 留在你的 journal 里

journal.window.facets.experiences.sheet.action.retry = 重试

journal.window.facets.experiences.sheet.custody = 内容会从你的 journal 发到你的 Atmosphere 账户，进入一个供你允许访问的人使用的空间。sol pbc 始终看不到这些内容。

journal.window.facets.experiences.sheet.custody.hosts = 空间未使用端到端加密。托管你的 Atmosphere 账户的服务器运营方，以及接收你分享内容的人所用服务器的运营方，都能读取存放在那里的内容，就像他们能读取你的帖子一样。

journal.window.facets.experiences.sheet.custody.more = 如何运作

journal.window.facets.experiences.sheet.custody.signed = 你的 journal 自行以你的登录身份写入这条记录。途中没有任何内容经过 sol pbc。

journal.window.facets.experiences.sheet.custody.unshare = 取消分享后，这条记录会从空间中移除。对方的应用下次检查时也会移除这条记录。已经拿到副本的人仍可能保留自己的副本。

journal.window.facets.experiences.sheet.edit.words = 想要不同的文字？{ $edit_start }编辑这次经历{ $edit_end }。更改会送达每一位分享对象。

journal.window.facets.experiences.sheet.error.send = 无法确认这次更改是否到达了你的 Atmosphere 账户。你的选择还在这里。重试。

journal.window.facets.experiences.sheet.group.activities = 活动

journal.window.facets.experiences.sheet.group.members = { $quantity ->
    *[other] { $count } 个人
}

journal.window.facets.experiences.sheet.group.moments = 时刻

journal.window.facets.experiences.sheet.group.about = 关于

journal.window.facets.experiences.sheet.group.people = 人

journal.window.facets.experiences.sheet.group.photos = 照片

journal.window.facets.experiences.sheet.group.places = 地点

journal.window.facets.experiences.sheet.named = { $first } 这个名字仍在 { $where } 里。

journal.window.facets.experiences.sheet.named.fix.activity = 要让这个名字不出现在活动里，就排除那项活动。

journal.window.facets.experiences.sheet.named.fix.words = 要更改文字，就编辑这次经历。

journal.window.facets.experiences.sheet.pane.choose = 选择

journal.window.facets.experiences.sheet.pane.preview = 预览

journal.window.facets.experiences.sheet.photo.help = 照片发出时不带位置或相机详细信息。

journal.window.facets.experiences.sheet.place.help = 以它的名称发出，而不是地图上的一个点。

journal.window.facets.experiences.sheet.preview = { $name } 将看到的内容

journal.window.facets.experiences.sheet.preview.help = 这就是发给 { $name } 的内容，以及下方记录中的详细信息，例如全名、准确时间和你的时区。它的样子由对方的应用决定。

journal.window.facets.experiences.sheet.preview.none = 对方将看到的内容

journal.window.facets.experiences.sheet.preview.record = 查看记录本身

journal.window.facets.experiences.sheet.review.heading = 等待你的检查

journal.window.facets.experiences.sheet.review.help = 选择要分享给 { $name } 的内容。未勾选的内容不会分享。

journal.window.facets.experiences.sheet.scope = 发给 { $name }：标题、摘要和发生时间，以及 { $parts }。

journal.window.facets.experiences.sheet.scope.left = { $quantity ->
    *[other] { $count } 项已排除。
}

journal.window.facets.experiences.sheet.scope.only = 发给 { $name }：标题、摘要和发生时间。

journal.window.facets.experiences.sheet.signin.action = 使用 Atmosphere 登录

journal.window.facets.experiences.sheet.signin.body = 使用 Bluesky 或兼容的 Atmosphere 账户登录以分享经历。你的 journal 直接登录该账户，并留着这项登录。

journal.window.facets.experiences.sheet.signin.heading = 登录以分享

journal.window.facets.experiences.sheet.submit = 分享给 { $name }

journal.window.facets.experiences.sheet.submit.none = 分享

journal.window.facets.experiences.sheet.submit.update = 为 { $name } 保存

journal.window.facets.experiences.sheet.them = 对方

journal.window.facets.experiences.sheet.tier = 分享范围

journal.window.facets.experiences.sheet.tier.full = 概览、时刻、照片和活动

journal.window.facets.experiences.sheet.tier.full.help.times = 还会分享构成这条经历的活动：每项活动的标题、起止时间，以及各段的起止时间。活动正文会留在你的 journal 里。

journal.window.facets.experiences.sheet.tier.moments = 概览、时刻和照片

journal.window.facets.experiences.sheet.tier.moments.help = 会加上每一个时刻，以及你为它挑选的照片。

journal.window.facets.experiences.sheet.tier.overview = 仅概览

journal.window.facets.experiences.sheet.tier.overview.help = 标题、摘要和发生时间，以及你选择保留在分享内容中的人物和地点。

journal.window.facets.experiences.sheet.title = 分享这次经历

journal.window.facets.experiences.sheet.validation.pick = 先选择要分享给谁。

journal.window.facets.experiences.sheet.whats.in = 里面有什么

journal.window.facets.experiences.sheet.whats.in.help = 即使这条经历更新，排除的内容也不会被分享。

journal.window.facets.experiences.sheet.with = 分享对象

journal.window.facets.experiences.sheet.with.already = 已分享

journal.window.facets.experiences.sheet.with.empty = 你还没有关联任何人。关联一个人，或新建一个群组，然后在这里分享给对方。

journal.window.facets.experiences.sheet.with.link = 关联一个人

journal.window.facets.experiences.sheet.with.unbuilt = 关联人和群组还不在这个构建里。你仍可以选择要发出的内容，并预览它。

journal.window.facets.experiences.signin.failed = 登录未能完成。重试，或检查你的用户名或主机。

journal.window.facets.experiences.signin.open = 再次打开登录页面

journal.window.facets.experiences.signin.paste.body = 如果你的浏览器在另一台电脑上，复制你登录后它最终到达的地址，即使那个页面没有加载，也把它粘贴到这里。

journal.window.facets.experiences.signin.paste.label = 登录后跳转到的网址

journal.window.facets.experiences.signin.paste.more = 你的浏览器在另一台电脑上吗？

journal.window.facets.experiences.signin.paste.submit = 完成登录

journal.window.facets.experiences.signin.waiting = 在打开的页面上完成登录。登录完成后，这里会自动继续。

journal.window.facets.experiences.signin.where.help = 可选。留空则在 { $default_host } 登录，或输入你的用户名或个人服务器地址。

journal.window.facets.experiences.signin.where.label = 你的用户名或服务器

journal.window.facets.experiences.social.error = 无法连上你的 Atmosphere 账户。过一会儿重试。

journal.window.facets.experiences.source.unknown = 未知来源

journal.window.facets.experiences.tab.people = 人和群组

journal.window.facets.experiences.tab.received = 分享给你的

journal.window.facets.experiences.tab.yours = 你的

journal.window.facets.experiences.tip.body = 一条经历把值得记下的一次对话、外出或一段工作里的活动归到一起。其他活动仍留在活动页，你也可以选择任意活动，自行归成一条经历。

journal.window.facets.experiences.tip.dismiss = 知道了

journal.window.facets.experiences.tip.heading = 经历是什么

journal.window.facets.experiences.tip.schematic.activities = 活动（每项对应单个分面中的一段时间）

journal.window.facets.experiences.tip.schematic.ex1 = 下午 5:40 · 买菜

journal.window.facets.experiences.tip.schematic.ex2 = 下午 7:15 · 晚餐聊天

journal.window.facets.experiences.tip.schematic.ex3 = 下午 7:20 · 餐桌照片

journal.window.facets.experiences.tip.schematic.exp.meta = 2 个时刻 · 1 张照片

journal.window.facets.experiences.tip.schematic.exp.title = 与邻居的晚餐

journal.window.facets.experiences.tip.schematic.experience = 经历

journal.window.facets.experiences.unhide.error = 无法取消隐藏这次经历。没有任何变化。

journal.window.facets.experiences.unshare.body = 它会离开你的空间，对方的应用会在下次检查时去掉它。对方已经持有的副本可以留在对方那里。

journal.window.facets.experiences.unshare.confirm = 取消分享

journal.window.facets.experiences.unshare.keep = 继续分享

journal.window.facets.experiences.unshare.title = 取消分享给 { $name }？

journal.window.facets.experiences.updating.create = 正在根据你挑选的活动写初稿。

journal.window.facets.experiences.updating.plain = 正在根据它的活动更新这次经历。

journal.window.facets.experiences.updating.with.holds = 正在根据它的活动更新未编辑的部分。只要对应的活动还在，你的编辑就会留着。

journal.window.facets.experiences.where.activity = 一项活动

journal.window.facets.experiences.where.moment = 一个时刻

journal.window.facets.experiences.where.summary = 摘要

journal.window.facets.experiences.where.title = 标题

journal.window.location.day.area.unnamed = 附近没有已命名的城镇（{ $area }）

journal.window.location.day.checkin = 一次签到 { $location }，发布时间：{ $time }。

journal.window.location.day.empty = 已保留位置数据，但无法为任何读数匹配地名。

journal.window.location.day.heading = { $date } 的位置

journal.window.location.day.instant = 在 { $time }

journal.window.location.day.moment = { $date } { $clock }

journal.window.location.day.nearby.list = 靠近 { $leading } 和 { $last }

journal.window.location.day.place.context = { $specific }；{ $broader }

journal.window.location.day.place.inside = 在 { $place }，位于 { $inside }

journal.window.location.day.place.named = 在 { $owner_name }（你命名的地点）；{ $location }

journal.window.location.day.readings.area = { $quantity ->
    *[other] 读数 { $area }，{ $when }：{ $count } 个读数，来自 { $device }。
}

journal.window.location.day.readings.area.approximate = { $quantity ->
    *[other] 读数 { $area }，{ $when }：{ $count } 个近似读数，来自 { $device }。
}

journal.window.location.day.readings.unlocated = { $quantity ->
    *[other] 读数，{ $when }：{ $count } 个读数，来自 { $device }。
}

journal.window.location.day.readings.unlocated.approximate = { $quantity ->
    *[other] 读数，{ $when }：{ $count } 个近似读数，来自 { $device }。
}

journal.window.location.day.stay = 你的 journal 根据 { $device } 发来的 { $count } 个读数推算出一次停留 { $location }：首次读数时间 { $first }，末次读数时间 { $last }。

journal.window.location.day.visit = { $device } 报告的一次经过 { $location }：{ $arrival }，{ $departure }。

journal.window.map.accessible.name.edit.this.place = 编辑这个地点

journal.window.map.accessible.name.location.accuracy = 位置精度

journal.window.map.accessible.name.map = 地图

journal.window.map.accessible.name.map.of.the.records.listed.here = 这里列出的记录的地图，含城镇和边界

journal.window.map.accessible.name.more.of.your.location = 你的位置的更多内容

journal.window.map.accessible.name.other.weeks.and.this.month = 其他周和这个月

journal.window.map.accessible.name.the.day.in.order = 这一天，按顺序

journal.window.map.accessible.name.the.stops.across.the.day.shown = 这一天的各个停留点，显示在下面的列表里

journal.window.map.accessible.name.visits.and.stays.across.the.day = 这一天的经过和停留

journal.window.map.accessible.name.zoom = 缩放

journal.window.map.accessible.name.zoom.in = 放大

journal.window.map.accessible.name.zoom.out = 缩小

journal.window.map.accuracy.download.button = 下载 { $size }

journal.window.map.accuracy.download.explanation = 下载大小为{ $slot1 }{ $size }{ $slot2 }，来源为{ $slot3 }。所有人下载的内容都一样，下载不会透露你去过哪里。地名是在你的电脑上查找的。

journal.window.map.accuracy.download.progress = 正在下载位置精度：{ $slot1 }{ $received }{ $slot2 }/{ $slot3 }{ $total }。下载期间你可以继续使用你的 journal。

journal.window.map.accuracy.explanation.names = 你的手机报告的一次经过，会按手机误差范围内的地点来命名：“靠近 { $slot1 }”。

journal.window.map.accuracy.explanation.outlines = 你的手机报告的一次经过，会按它所在的建筑、公园或校园，以及手机误差范围内的地点来命名：“在 { $slot1 }”，“靠近 { $slot2 }”。

journal.window.map.accuracy.offered.names = 有位置精度时，你的手机报告的一次经过会按手机误差范围内的地点来命名：“靠近 { $slot1 }”。

journal.window.map.accuracy.offered.outlines = 有位置精度时，你的手机报告的一次经过会按它所在的建筑、公园或校园，以及手机误差范围内的地点来命名：“在 { $slot1 }”，“靠近 { $slot2 }”。

journal.window.map.accuracy.remove.effect = 腾出 { $storage } 空间；地名会改回附近城镇的名称

journal.window.map.accuracy.status.verification.unavailable = 已安装的位置精度数据包无法验证

journal.window.map.accuracy.storage.insufficient = 可用空间不够：位置精度需要 { $required_storage } 可用空间，还要再留一些余量。

journal.window.map.accuracy.update.available = 位置精度已开启。updates.solstone.app 有一份较新的下载可用：{ $size }。

journal.window.map.area.label.at.place = 在{ $slot1 }{ $name }

journal.window.map.area.label.inside = 位于{ $slot1 }{ $place }

journal.window.map.area.label.inside.qualified = 位于{ $slot1 }{ $place }{ $slot2 }{ $qualifier }

journal.window.map.area.label.near = 靠近{ $slot1 }{ $place }{ $slot2 }{ $qualifier }

journal.window.map.area.label.near.place = 靠近{ $slot1 }{ $name }

journal.window.map.area.label.qualified = { $region }{ $slot1 }{ $country }

journal.window.map.area.no.town = 附近没有已命名城镇的地点

journal.window.map.attribution.base = 城镇来自 { $geonames_start }GeoNames{ $geonames_end }（{ $licence_start }CC BY 4.0{ $licence_end }） · 边界来自 Natural Earth

journal.window.map.attribution.outlines = 城镇来自 { $geonames_start }GeoNames{ $geonames_end }（{ $licence_start }CC BY 4.0{ $licence_end }） · 边界来自 Natural Earth · 地点和轮廓来自 { $overture_start }Overture Maps{ $overture_end }

journal.window.map.attribution.places = 城镇来自 { $geonames_start }GeoNames{ $geonames_end }（{ $licence_start }CC BY 4.0{ $licence_end }） · 边界来自 Natural Earth · 地点来自 { $overture_start }Overture Maps{ $overture_end }

journal.window.map.button.label.clear = 清除

journal.window.map.button.label.download.again = 重新下载

journal.window.map.button.label.fit = 显示完整范围

journal.window.map.button.label.remove.location.accuracy = 移除位置精度

journal.window.map.button.label.save = 保存

journal.window.map.button.label.show.on.the.map = 在地图上显示

journal.window.map.button.label.update = 更新

journal.window.map.calendar.day.name = { $state ->
    [stops] { $date }，停留点
    [elsewhere] { $date }，停留点在别处：{ $places }
    [no-stops] { $date }，没有停留点
    [no-location] { $date }，没有保留位置
    [unreadable] { $date }，位置无法读取
    [kept] { $date }，已保留位置
    *[unknown] { $date }，{ $state_label }
}

journal.window.map.calendar.day.name.selected = { $state ->
    [stops] { $date }，停留点，在所选区域有一个停留点
    [elsewhere] { $date }，停留点在别处：{ $places }，在所选区域有一个停留点
    [no-stops] { $date }，没有停留点，在所选区域有一个停留点
    [no-location] { $date }，没有保留位置，在所选区域有一个停留点
    [unreadable] { $date }，位置无法读取，在所选区域有一个停留点
    [kept] { $date }，已保留位置，在所选区域有一个停留点
    *[unknown] { $date }，{ $state_label }，在所选区域有一个停留点
}

journal.window.map.calendar.group.accessible.name = 属于{ $slot1 }{ $month }的各天。用方向键在各天之间移动。

journal.window.map.calendar.location.kept = 已保留位置

journal.window.map.calendar.location.none = 没有保留位置

journal.window.map.calendar.stops.elsewhere = 停留点在别处

journal.window.map.calendar.stops.here = 停留点在这里

journal.window.map.calendar.stops.none = 没有停留点

journal.window.map.count.area = { $quantity ->
    *[other] { $count } 个区域
}

journal.window.map.count.day = { $quantity ->
   *[other] { $count } 天
    }

journal.window.map.count.night = { $quantity ->
    *[other] { $count } 晚
}

journal.window.map.count.reading = { $quantity ->
   *[other] { $count } 个读数
    }

journal.window.map.count.spot = { $quantity ->
   *[other] { $count } 个地点
}

journal.window.map.count.visit = { $quantity ->
    *[other] { $count } 次经过
}

journal.window.map.date.long = { $weekday }，{ $slot1 }{ $month }{ $slot2 }{ $day }日

journal.window.map.date.short = { $month }{ $slot1 }{ $day }日

journal.window.map.date.short.weekday = { $weekday }{ $slot1 }{ $date }

journal.window.map.date.short.weekday.comma = { $weekday }，{ $slot1 }{ $date }

journal.window.map.date.short.year = { $year }年{ $slot1 }{ $month }{ $slot2 }{ $day }日
journal.window.map.date.time = { $day }{ $slot1 }{ $clock }

journal.window.map.date.time.range = { $first }{ $slot1 }至{ $slot2 }{ $last }

journal.window.map.day.location.none = 你的 journal 没有 { $date } 的位置数据。定位可能已暂停或关闭，或者手机可能没能连上你的 journal。你的 journal 无法分辨是哪一种。

journal.window.map.device.android.phone = { $slot1 } 手机

journal.window.map.device.android.tablet = { $slot1 } 平板电脑

journal.window.map.device.detail.tier.balanced = solstone 应用中的详细程度：{ $level_start }地点 + 来去{ $level_end }。

journal.window.map.device.detail.tier.full = solstone 应用中的详细程度：{ $level_start }完整情况{ $level_end }。

journal.window.map.device.detail.tier.light = solstone 应用中的详细程度：{ $level_start }仅地点{ $level_end }。

journal.window.map.device.from = 来自{ $slot1 }{ $device }

journal.window.map.device.from.android.phone = 来自你的 android 手机

journal.window.map.device.from.android.phone.named = 来自你的 android 手机（{ $device_name }）

journal.window.map.device.from.android.tablet = 来自你的 android 平板电脑

journal.window.map.device.from.android.tablet.named = 来自你的 android 平板电脑（{ $device_name }）

journal.window.map.device.from.checkin = { $quantity ->
       *[other] 来自你的签到
    }

journal.window.map.device.from.ipad = 来自你的 ipad

journal.window.map.device.from.ipad.named = 来自你的 ipad（{ $device_name }）

journal.window.map.device.from.iphone = 来自你的 iphone

journal.window.map.device.from.iphone.named = 来自你的 iphone（{ $device_name }）

journal.window.map.device.from.phone = 来自你的手机

journal.window.map.device.from.phone.named = 来自你的手机（{ $device_name }）

journal.window.map.device.from.photo = { $quantity ->
       *[other] 来自你的照片
    }

journal.window.map.device.from.tablet = 来自你的平板电脑

journal.window.map.device.from.tablet.named = 来自你的平板电脑（{ $device_name }）

journal.window.map.device.from.watch = 来自你的手表

journal.window.map.device.from.watch.named = 来自你的手表（{ $device_name }）

journal.window.map.device.interrupted.android.phone = { $quantity ->
    *[other] 你的 android 手机表示，这一天定位中断了 { $count } 次。
}

journal.window.map.device.interrupted.android.phone.twice = 你的 android 手机表示，这一天定位中断了两次。

journal.window.map.device.interrupted.android.tablet = { $quantity ->
    *[other] 你的 android 平板电脑表示，这一天定位中断了 { $count } 次。
}

journal.window.map.device.interrupted.android.tablet.twice = 你的 android 平板电脑表示，这一天定位中断了两次。

journal.window.map.device.interrupted.ipad = { $quantity ->
    *[other] 你的 ipad 表示，这一天定位中断了 { $count } 次。
}

journal.window.map.device.interrupted.ipad.twice = 你的 ipad 表示，这一天定位中断了两次。

journal.window.map.device.interrupted.iphone = { $quantity ->
    *[other] 你的 iphone 表示，这一天定位中断了 { $count } 次。
}

journal.window.map.device.interrupted.iphone.twice = 你的 iphone 表示，这一天定位中断了两次。

journal.window.map.device.interrupted.phone = { $quantity ->
    *[other] 你的手机表示，这一天定位中断了 { $count } 次。
}

journal.window.map.device.interrupted.phone.twice = 你的手机表示，这一天定位中断了两次。

journal.window.map.device.interrupted.tablet = { $quantity ->
    *[other] 你的平板电脑表示，这一天定位中断了 { $count } 次。
}

journal.window.map.device.interrupted.tablet.twice = 你的平板电脑表示，这一天定位中断了两次。

journal.window.map.device.interrupted.unknown = { $quantity ->
    *[other] 你的 { $device } 表示，这一天定位中断了 { $count } 次。
}

journal.window.map.device.interrupted.unknown.twice = 你的 { $device } 表示，这一天定位中断了两次。

journal.window.map.device.interrupted.watch = { $quantity ->
    *[other] 你的手表表示，这一天定位中断了 { $count } 次。
}

journal.window.map.device.interrupted.watch.twice = 你的手表表示，这一天定位中断了两次。

journal.window.map.device.phone = 手机

journal.window.map.device.possessive = 你的{ $slot1 }{ $device }

journal.window.map.device.possessive.named = 你的{ $slot1 }{ $device }{ $slot2 }（{ $name }）

journal.window.map.device.precision.off = solstone 在你的 { $device } 上的精确定位已关闭，所以它的读数标出的是城镇，而不是建筑。

journal.window.map.device.precision.off.android.phone = solstone 在你的 android 手机上的精确定位已关闭，所以它的读数标出的是城镇，而不是建筑。

journal.window.map.device.precision.off.android.tablet = solstone 在你的 android 平板电脑上的精确定位已关闭，所以它的读数标出的是城镇，而不是建筑。

journal.window.map.device.precision.off.ipad = solstone 在你的 ipad 上的精确定位已关闭，所以它的读数标出的是城镇，而不是建筑。

journal.window.map.device.precision.off.iphone = solstone 在你的 iphone 上的精确定位已关闭，所以它的读数标出的是城镇，而不是建筑。

journal.window.map.device.precision.off.phone = solstone 在你的手机上的精确定位已关闭，所以它的读数标出的是城镇，而不是建筑。

journal.window.map.device.precision.off.tablet = solstone 在你的平板电脑上的精确定位已关闭，所以它的读数标出的是城镇，而不是建筑。

journal.window.map.device.precision.off.watch = solstone 在你的手表上的精确定位已关闭，所以它的读数标出的是城镇，而不是建筑。

journal.window.map.device.stay.android.phone = 你的 journal 根据来自你的 android 手机的读数得出的一次停留

journal.window.map.device.stay.android.phone.named = 你的 journal 根据来自你的 android 手机（{ $device_name }）的读数得出的一次停留

journal.window.map.device.stay.android.tablet = 你的 journal 根据来自你的 android 平板电脑的读数得出的一次停留

journal.window.map.device.stay.android.tablet.named = 你的 journal 根据来自你的 android 平板电脑（{ $device_name }）的读数得出的一次停留

journal.window.map.device.stay.ipad = 你的 journal 根据来自你的 ipad 的读数得出的一次停留

journal.window.map.device.stay.ipad.named = 你的 journal 根据来自你的 ipad（{ $device_name }）的读数得出的一次停留

journal.window.map.device.stay.iphone = 你的 journal 根据来自你的 iphone 的读数得出的一次停留

journal.window.map.device.stay.iphone.named = 你的 journal 根据来自你的 iphone（{ $device_name }）的读数得出的一次停留

journal.window.map.device.stay.phone = 你的 journal 根据来自你的手机的读数得出的一次停留

journal.window.map.device.stay.phone.named = 你的 journal 根据来自你的手机（{ $device_name }）的读数得出的一次停留

journal.window.map.device.stay.tablet = 你的 journal 根据来自你的平板电脑的读数得出的一次停留

journal.window.map.device.stay.tablet.named = 你的 journal 根据来自你的平板电脑（{ $device_name }）的读数得出的一次停留

journal.window.map.device.stay.watch = 你的 journal 根据来自你的手表的读数得出的一次停留

journal.window.map.device.stay.watch.named = 你的 journal 根据来自你的手表（{ $device_name }）的读数得出的一次停留

journal.window.map.device.tablet = 平板电脑

journal.window.map.device.visit.android.phone = 你的 android 手机报告的一次经过

journal.window.map.device.visit.android.phone.named = 你的 android 手机（{ $device_name }）报告的一次经过

journal.window.map.device.visit.android.tablet = 你的 android 平板电脑报告的一次经过

journal.window.map.device.visit.android.tablet.named = 你的 android 平板电脑（{ $device_name }）报告的一次经过

journal.window.map.device.visit.ipad = 你的 ipad 报告的一次经过

journal.window.map.device.visit.ipad.named = 你的 ipad（{ $device_name }）报告的一次经过

journal.window.map.device.visit.iphone = 你的 iphone 报告的一次经过

journal.window.map.device.visit.iphone.named = 你的 iphone（{ $device_name }）报告的一次经过

journal.window.map.device.visit.phone = 你的手机报告的一次经过

journal.window.map.device.visit.phone.named = 你的手机（{ $device_name }）报告的一次经过

journal.window.map.device.visit.tablet = 你的平板电脑报告的一次经过

journal.window.map.device.visit.tablet.named = 你的平板电脑（{ $device_name }）报告的一次经过

journal.window.map.device.visit.watch = 你的手表报告的一次经过

journal.window.map.device.visit.watch.named = 你的手表（{ $device_name }）报告的一次经过

journal.window.map.disclosure.label.how.places.are.worked.out = 地点如何得出

journal.window.map.disclosure.label.how.the.month.is.drawn = 这个月如何绘制

journal.window.map.disclosure.label.how.this.is.drawn = 这里如何绘制

journal.window.map.disclosure.label.licences = 许可

journal.window.map.disclosure.label.why.these.words = 为什么用这些词

journal.window.map.entry.area.town.away.reason = { $town } 是最能代表这个区域的城镇，距离 { $distance }。

journal.window.map.entry.checkin.within.inside.place = 签到位置的误差范围在 { $margin }以内，而且整个范围都在 { $place } 内。

journal.window.map.entry.checkin.within.near.place = { $place } 相距 { $distance }；签到位置的误差范围在 { $margin }以内。

journal.window.map.entry.checkin.within.near.place.category = { $place }（{ $category }）相距 { $distance }；签到位置的误差范围在 { $margin }以内。

journal.window.map.entry.checkin.margin.too.wide = 这次签到的地点可能是整个城镇或地区，范围太大，无法指明具体建筑或附近的地点。

journal.window.map.entry.checkin.within = 签到的位置及其误差范围都在 { $area } 内。

journal.window.map.entry.lines.unreadable = { $quantity ->
    *[other] { $count } 行，你的 journal 无法读取
}

journal.window.map.entry.margin.within = 那一整片都在 { $area } 内。

journal.window.map.entry.open.arrival = 直到 { $departure }，到达时间未知

journal.window.map.entry.open.departure = 从 { $arrival } 起，没有报告离开

journal.window.map.entry.photo.within.inside.place = 照片位置的误差范围在 { $margin }以内，而且整个范围都在 { $place } 内。

journal.window.map.entry.photo.within.near.place = { $place } 相距 { $distance }；照片位置的误差范围在 { $margin }以内。

journal.window.map.entry.photo.within.near.place.category = { $place }（{ $category }）相距 { $distance }；照片位置的误差范围在 { $margin }以内。

journal.window.map.entry.photo.within.too.wide = 照片位置的误差范围在 { $margin }以内，范围太大，无法指明具体建筑或附近的地点。

journal.window.map.entry.photo.within = 照片的位置及其误差范围都在 { $area } 内。

journal.window.map.entry.precision.approximate = 近似

journal.window.map.entry.readings.rough = { $quantity ->
   *[other] { $count } 个不够精确，误差范围为 { $distance } 或更大
}

journal.window.map.entry.readings.within = 这里的每个读数连同其误差范围都在 { $area } 内。

journal.window.map.entry.reported.visit = 一次由{ $slot1 }{ $device }{ $slot2 }报告的经过

journal.window.map.entry.stay.within.inside.place = 这些读数连同误差范围，全部落在它们中心点 { $margin }范围内，而且这一整片都在 { $place } 内。

journal.window.map.entry.stay.within.near.place = { $place } 距离 { $distance }；这些读数连同误差范围，全部落在它们中心点 { $margin }范围内。

journal.window.map.entry.stay.within.near.place.category = { $place }（{ $category }）距离 { $distance }；这些读数连同误差范围，全部落在它们中心点 { $margin }范围内。

journal.window.map.entry.stay.precise.within.reason = { $quantity ->
    *[other] 你的 journal 根据 { $count } 个精确读数推算出这次停留。这些读数在至少五分钟内都位于距首个读数 { $distance }的范围内。停留的起止时间取自首个和末个读数。
}

journal.window.map.entry.stay.recorded.device = 你的 journal 根据来自 { $device } 的读数得出的一次停留

journal.window.map.entry.stay.within = 这些读数连同误差范围全部落在 { $area } 内。

journal.window.map.entry.time.arrival = 到达{ $slot1 }{ $time }

journal.window.map.entry.time.departure = 离开{ $slot1 }{ $time }

journal.window.map.entry.time.missing.arrival = 到达时间未知

journal.window.map.entry.time.missing.departure = 没有报告离开

journal.window.map.entry.transcripts.segments = { $quantity ->
    *[other] 在记忆中打开：{ $count } 段
}

journal.window.map.entry.visit.within.inside.place = 你的设备给出的位置误差范围为 { $margin }，整个范围都在 { $place } 内。

journal.window.map.entry.visit.within.near.place = { $place } 距离 { $distance }；你的设备给出的位置误差范围为 { $margin }。

journal.window.map.entry.visit.within.near.place.category = { $place }（{ $category }）距离 { $distance }；你的设备给出的位置误差范围为 { $margin }。

journal.window.map.entry.visit.within.too.wide = 你的设备给出的位置误差范围为 { $margin }，范围太大，无法标出建筑或附近的地点。

journal.window.map.entry.visit.within = 你的设备的位置连同其误差范围，在 { $area } 内。

journal.window.map.field.label.call.it = 称作

journal.window.map.field.label.hide.this.place = 隐藏这个地点

journal.window.map.field.label.name = 名称

journal.window.map.heading.couldn.t.open.this.day.s = 无法打开这一天的位置。

journal.window.map.heading.no.location.in.your.journal.yet = 你的 journal 里还没有位置

journal.window.map.heading.no.location.kept.for.this.day = 这一天没有保留位置

journal.window.map.label.about.distance = 约 { $distance }

journal.window.map.leaflet.zoom.in = 放大

journal.window.map.leaflet.zoom.out = 缩小

journal.window.map.link.label.next.month = 下个月

journal.window.map.link.label.open.in.transcripts = 在记忆中打开

journal.window.map.link.label.open.the.day = 打开这一天

journal.window.map.link.label.place = 地点

journal.window.map.link.label.places = 地点

journal.window.map.link.label.previous.month = 上个月

journal.window.map.link.label.the.day = 这一天

journal.window.map.link.label.the.week.after = 后一周

journal.window.map.link.label.the.week.before = 前一周

journal.window.map.link.label.this.month = 这个月

journal.window.map.link.label.this.week = 本周

journal.window.map.month.area.around = 在{ $slot1 }{ $name }周边

journal.window.map.month.area.clipped = 只有 { $month } 内的部分计入。

journal.window.map.month.area.days.in.month = { $quantity ->
    *[other] 这个月 { $count } 天
}

journal.window.map.month.area.days.ratio = { $days_with_stops } / { $days_in_month }

journal.window.map.month.area.days.show.all = { $quantity ->
    *[other] 显示全部 { $count } 天
}

journal.window.map.month.area.distance.first = { $direction ->
    *[east] { $distance }，在列出的第一个区域以东
    [north-east] { $distance }，在列出的第一个区域的东北
    [north] { $distance }，在列出的第一个区域以北
    [north-west] { $distance }，在列出的第一个区域的西北
    [west] { $distance }，在列出的第一个区域以西
    [south-west] { $distance }，在列出的第一个区域的西南
    [south] { $distance }，在列出的第一个区域以南
    [south-east] { $distance }，在列出的第一个区域的东南
}

journal.window.map.month.area.distance.month = { $direction ->
    *[east] { $distance }，在停留天数最多的区域以东
    [north-east] { $distance }，在停留天数最多的区域的东北
    [north] { $distance }，在停留天数最多的区域以北
    [north-west] { $distance }，在停留天数最多的区域的西北
    [west] { $distance }，在停留天数最多的区域以西
    [south-west] { $distance }，在停留天数最多的区域的西南
    [south] { $distance }，在停留天数最多的区域以南
    [south-east] { $distance }，在停留天数最多的区域的东南
}

journal.window.map.month.area.distance.trip = { $direction ->
    *[east] { $distance }，在这次行程中停留天数最多的区域以东
    [north-east] { $distance }，在这次行程中停留天数最多的区域的东北
    [north] { $distance }，在这次行程中停留天数最多的区域以北
    [north-west] { $distance }，在这次行程中停留天数最多的区域的西北
    [west] { $distance }，在这次行程中停留天数最多的区域以西
    [south-west] { $distance }，在这次行程中停留天数最多的区域的西南
    [south] { $distance }，在这次行程中停留天数最多的区域以南
    [south-east] { $distance }，在这次行程中停留天数最多的区域的东南
}

journal.window.map.month.area.live.days = { $quantity ->
    *[other] { $name }，这个月 { $count } 天
}

journal.window.map.month.area.open.stops = { $quantity ->
    *[other] 有 { $count } 次经过缺少到达或离开时间，所以它们的时间没有计入小时数或夜晚数。它们的天数仍然计入。
}

journal.window.map.month.area.size = 跨度为 { $size } 的区域

journal.window.map.month.areas.list.region = { $quantity ->
    *[other] { $count } 个区域 { $area }，天数多的在前。
}

journal.window.map.month.areas.list.region.home = { $quantity ->
    *[other] { $count } 个区域，在 { $area } 周边，天数多的在前。
}

journal.window.map.month.areas.list.region.shared = { $quantity ->
    *[other] { $count } 个区域 { $area }，都在 { $region }，天数多的在前。
}

journal.window.map.month.areas.list.region.shared.home = { $quantity ->
    *[other] { $count } 个区域，在 { $area } 周边，都在 { $region }，天数多的在前。
}

journal.window.map.month.areas.list.trip = { $quantity ->
    *[other] { $count } 个区域，在 { $date } 的行程中，天数多的在前。
}

journal.window.map.month.areas.list.trip.shared = { $quantity ->
    *[other] { $count } 个区域，在 { $date } 的行程中，都在 { $region }，天数多的在前。
}

journal.window.map.month.areas.live.zoom = { $quantity ->
    *[other] 已放大到 { $count } 个区域
}

journal.window.map.month.areas.outlined = { $quantity ->
    *[other] { $count } 个区域已绘出轮廓
}

journal.window.map.month.areas.outside.show.all = { $quantity ->
    *[other] { $count } 个区域在地图外 · 显示全部
}

journal.window.map.month.areas.show.all = { $quantity ->
    *[other] 显示全部 { $count } 个区域
}

journal.window.map.month.day.location.none = 你的 journal 没有{ $slot1 }{ $date }的位置数据。定位可能已暂停或关闭，或者手机可能没能连上你的 journal。你的 journal 无法分辨是哪一种。

journal.window.map.month.day.stay.readings = { $quantity ->
    *[other] 你的 journal 根据你手机的 { $count } 个读数得出的一次停留
}

journal.window.map.month.days.show.fewer = 显示更少的天

journal.window.map.month.explanation.midnight = 只有{ $slot1 }{ $month }{ $slot2 }内的时间计入。开始于{ $slot3 }{ $previous }{ $slot4 }{ $day }{ $slot5 }的一次经过从午夜起计入。

journal.window.map.month.heading = { $month }{ $slot1 }{ $year }

journal.window.map.month.live.areas.all = 正在显示所有区域

journal.window.map.month.live.choice.none = 没有选中

journal.window.map.month.live.fit = 地图已显示完整范围

journal.window.map.month.live.showing.choice = 正在显示{ $slot1 }{ $name }

journal.window.map.month.live.showing.home = 正在显示 { $area } 周边

journal.window.map.month.location.gaps = { $quantity ->
    *[other] 有 { $count } 天没有保留位置。
}

journal.window.map.month.map.area.summary = { $shaded_quantity ->
    *[other] { $area } 的地图：{ $shaded_areas } 个着色区域，每个跨度为 { $size }。同样的区域列在“本月的区域”下。
}

journal.window.map.month.map.area.summary.home = { $shaded_quantity ->
    *[other] { $area } 周边的地图：{ $shaded_areas } 个着色区域，每个跨度为 { $size }。同样的区域列在“本月的区域”下。
}

journal.window.map.month.map.group.summary = { $shaded_quantity ->
    *[other] { $area_quantity ->
        *[other] { $area } 的地图：{ $shaded_areas } 个着色区域，每个跨度为 { $size }，包含列在“本月的区域”下的 { $areas } 个区域。
    }
}

journal.window.map.month.map.group.summary.home = { $shaded_quantity ->
    *[other] { $area_quantity ->
        *[other] { $area } 周边的地图：{ $shaded_areas } 个着色区域，每个跨度为 { $size }，包含列在“本月的区域”下的 { $areas } 个区域。
    }
}

journal.window.map.month.map.nothing.drawn = 这里没有绘制内容

journal.window.map.month.readings.undrawn = { $quantity ->
    *[other] 未绘制：{ $count } 个读数。
}

journal.window.map.month.stops.calendar = { $stops_quantity ->
    *[other] { $days_with_stops } 天有停留点，共 { $days_in_month } 天
}

journal.window.map.month.stops.glance = { $stops_quantity ->
    *[other] { $days_with_stops } 天有停留点，共 { $days_in_month } 天。
}

journal.window.map.month.stops.glance.home.days = { $stops_quantity ->
    *[other] { $days_with_stops } 天有停留点，共 { $days_in_month } 天：有 { $home_days } 天在 { $home_area } 周边。
}

journal.window.map.month.stops.glance.trips.far.days = { $trip_quantity ->
    *[other] { $days_with_stops } / { $days_in_month } 天{ $stops_quantity ->
        *[other] 有
    }停留点：有 { $home_days } 天在 { $home_area } 周边，另有 { $trips } 次行程在 { $distance }以外。
}

journal.window.map.month.stops.undrawn.hidden = { $quantity ->
    *[other] 你隐藏的 { $count } 个地点
}

journal.window.map.month.stops.undrawn.over.margin = { $quantity ->
    *[other] { $count } 个停留点的误差范围超过 { $margin }，或没有报告误差范围
}

journal.window.map.month.strip.faded.bar = 颜色渐浅的条形表示缺少到达或离开时间。

journal.window.map.month.strip.visits.and.stays = 实心条显示报告的停留点；描边条显示你的 journal 得出的停留。

journal.window.map.month.time.all.day = 全天

journal.window.map.month.time.from = 从{ $slot1 }{ $time }

journal.window.map.month.time.until = 直到{ $slot1 }{ $time }

journal.window.map.month.zoom.notice = 已放大。

journal.window.map.months.label.april = 4月

journal.window.map.months.label.august = 8月

journal.window.map.months.label.december = 12月

journal.window.map.months.label.february = 2月

journal.window.map.months.label.january = 1月

journal.window.map.months.label.july = 7月

journal.window.map.months.label.june = 6月

journal.window.map.months.label.march = 3月

journal.window.map.months.label.may = 5月

journal.window.map.months.label.november = 11月

journal.window.map.months.label.october = 10月

journal.window.map.months.label.september = 9月

journal.window.map.navigation.go.day = 前往 { $date }

journal.window.map.navigation.go.month = 前往 { $year }年{ $month }

journal.window.map.option.label.home = 家

journal.window.map.option.label.nothing = 无

journal.window.map.option.label.work = 工作

journal.window.map.place.named.link = 你命名为“{ $name }”的地点

journal.window.map.place.named.reason = 你把这个地点命名为“{ $name }”。

journal.window.map.place.stays.show.more = 显示更多（还剩 { $remaining } 项）

journal.window.map.place.visibility.hidden = · 已隐藏

journal.window.map.response.accuracy.busy = 位置精度已在下载。

journal.window.map.response.accuracy.busy.detail = 下载正在进行

journal.window.map.response.accuracy.download.failed = 位置精度无法下载。

journal.window.map.response.accuracy.not.offered = 你的 journal 的这个版本没有位置精度下载。

journal.window.map.response.accuracy.not.offered.detail = 未提供

journal.window.map.response.accuracy.remove.failed = 位置精度无法移除。

journal.window.map.response.area.unavailable = 随你的 journal 附带的地名无法读取。

journal.window.map.response.day.invalid = 无法使用这个日期。

journal.window.map.response.day.invalid.detail = 找不到这一天

journal.window.map.response.edit.alias = { $slot1 } 必须是 { $slot2 }、{ $slot3 } 或 { $slot4 }

journal.window.map.response.edit.body = 请求正文必须是 { $slot1 } 对象

journal.window.map.response.edit.failed = 这项更改无法保存。

journal.window.map.response.edit.hidden = { $slot1 } 必须是 { $slot2 } 或 { $slot3 }

journal.window.map.response.edit.invalid = 这项更改无法使用。

journal.window.map.response.edit.name = { $slot1 } 必须是字符串或 { $slot2 }

journal.window.map.response.month.invalid = 无法使用这个月份。

journal.window.map.response.month.invalid.detail = 月份必须是 { $slot1 }

journal.window.map.response.place.unknown = 这个地点不在你的 journal 里。

journal.window.map.response.place.unknown.detail = 找不到这个地点

journal.window.map.section.heading.areas.this.month = 本月的区域

journal.window.map.section.heading.day.by.day = 逐日

journal.window.map.section.heading.deleting.any.of.this = 删除其中任何内容

journal.window.map.section.heading.edit.this.place = 编辑这个地点

journal.window.map.section.heading.location.accuracy = 位置精度

journal.window.map.section.heading.the.day.in.order = 这一天，按顺序

journal.window.map.section.heading.the.map = 地图

journal.window.map.section.heading.the.month.at.a.glance = 本月一览

journal.window.map.section.heading.visits.and.stays.here = 这里的经过和停留

journal.window.map.status.text.couldn.t.open.this.month.s = 无法打开这个月的位置。

journal.window.map.text.loading = 正在加载…

journal.window.map.text.loading.this.day.s.location = 正在加载这一天的位置…

journal.window.map.text.loading.your.journal.s.location = 正在加载你的 journal 的位置…

journal.window.map.time.since = 从 { $start } 开始

journal.window.map.time.until = 直到 { $end }

journal.window.map.visible.text.a.hidden.place.is.off.the = 已隐藏的地点不会显示在地图上。你的 journal 每天写下你去过哪里时会略去该地点，搜索结果、已连接的智能体和活动都不会显示这部分信息。此后生成的每日摘要也会略去该地点。

journal.window.map.visible.text.a.place.is.a.spot.your = 根据手机报告的经过或 journal 推算的停留，若至少两个不同日期的位置相近到可视为同一点，就会形成一个地点。大致位置不会形成地点。

journal.window.map.visible.text.a.place.lasts.as.long.as = 只要还有一段来源内容保留着，这个地点就会保留。在记忆视图中删除所有相关的段后，地点和名称也会一并删除。

journal.window.map.visible.text.a.place.starts.from.visits.within = 地点由两个或更多个日期上的经过或停留形成，它们彼此都在 { $near }以内，并且离任何其他地点都超过 { $apart }。后来距该地点 { $near }以内的经过或停留会并入该地点。误差范围超过 { $near }的停留或经过，永远不会形成地点，也永远不会并入。

journal.window.map.visible.text.a.place.you.hid.isn.t = 你隐藏的地点不绘制。它的经过仍显示在每一天的列表里。

journal.window.map.visible.text.a.stay.is.worked.out.within = 停留是根据精确读数推算的：相邻读数间隔不超过五分钟，在至少五分钟内，所有这些读数都在距首个读数 { $distance }的范围内。大致读数不会形成停留。停留的起止时间取自首个和末个读数。

journal.window.map.visible.text.a.stop.at.one.of.your.places = 位于你的某个地点的停留点会画在该地点的位置，因此一个地点永远不会拆到两个区域。误差范围未报告，或超过 { $margin }的停留点不会绘制，停留点之间的时间也不会绘制。

journal.window.map.visible.text.also.in.this.area = 也在这个区域

journal.window.map.visible.text.checking.location.accuracy.before.using.it = 使用前正在检查位置精度。你可以继续使用你的 journal。

journal.window.map.visible.text.days.here = 这里的天数

journal.window.map.visible.text.days.with.a.stop = 有停留点的天数

journal.window.map.visible.text.each.area.is.about.across = 每个区域大约 { $distance }宽，包括报告的停留点，以及你的 journal 推算出的任何停留。

journal.window.map.visible.text.every.record.above.opens.in.transcripts = 上面的每条记录都可以在记忆视图中打开，在那里可以像删除其他段一样删除它的段。删除后的段会从地图视图和搜索中移除。

journal.window.map.visible.text.filled.bars.are.visits.your.phone = 实心条形显示报告的停留点；描边条形显示你的 journal 推算出的停留。选择一天即可查看当天的读数。

journal.window.map.visible.text.for.readings.the.times.are.the = 对读数而言，显示的是该行首个和末个读数的时间。这不表示你在任何地点待了多久。

journal.window.map.visible.text.hidden = 已隐藏

journal.window.map.visible.text.hours.are.shown.for.one.area = 一次只显示一个区域的时长，而且只计算起止时间都已知的时段。各区域的时长不会相加，因为两条报告可能把同一小时计入两个区域。

journal.window.map.visible.text.hours.with.both.ends.known = 起止时间均已知的时长

journal.window.map.visible.text.location.accuracy.is.on = 位置精度已开启。

journal.window.map.visible.text.location.accuracy.is.unavailable = 位置精度不可用。

journal.window.map.visible.text.location.may.have.been.paused.or = 定位可能已暂停或关闭，或者手机可能没有连上你的 journal。你的 journal 无法分辨是哪一种。

journal.window.map.visible.text.location.was.kept.this.day.but = 这一天留有位置，但没有停留点。

journal.window.map.visible.text.named.features.only.streets.not.shown = 只显示有名称的地理要素，不显示街道。

journal.window.map.visible.text.nights = 夜晚

journal.window.map.visible.text.no.location.kept.for.this.day = 这一天没有留下位置。

journal.window.map.visible.text.no.location.kept.for.this.month = 这个月没有留下位置。

journal.window.map.visible.text.no.places.yet = 还没有地点。

journal.window.map.visible.text.no.stops.to.draw.this.month = 这个月没有可绘制的停留点。

journal.window.map.visible.text.not.drawn.here = 这里不绘制：

journal.window.map.visible.text.nothing.drawn.here = · 这里没有绘制

journal.window.map.visible.text.on.the.map.a.run.of = 在地图上，一连串精确读数会在中间那个读数的位置显示成一个点，因此一天看起来不会是一条路线。列表计入每一个读数。

journal.window.map.visible.text.saved = 已保存。

journal.window.map.visible.text.shades.run.from.day.lightest.through = 五种深浅表示你在这里停留的天数，范围分别是 1 天、2 到 3 天、4 到 7 天、8 到 14 天，以及 15 天或更多。

journal.window.map.visible.text.show.fewer = 显示更少

journal.window.map.visible.text.stops = 停留点

journal.window.map.visible.text.stops.in.order = 停留点，按顺序

journal.window.map.visible.text.that.change.couldn.t.be.saved = 这项更改无法保存。

journal.window.map.visible.text.the.shade.counts.days.not.hours = 深浅计的是天，不是小时。一天在一个区域里只计一次，无论有多少份报告，而且一次经过按其日期计入，即使不知道到达或离开的时间。

journal.window.map.visible.text.the.stops.your.journal.holds.for = 你的 journal 为本月留着的停留点。每个区域按其中有停留点的天数着色。

journal.window.map.visible.text.there.s.no.street.map.a = 没有街道地图。街道地图从地图服务一块一块加载，索取对应的那一块就会告诉该服务你当时在哪里。

journal.window.map.visible.text.there.s.no.street.map.the = 没有街道地图。这些名称是随你的 journal 附带的，或是你下载的，并且不会向任何地图服务索取任何内容。

journal.window.map.visible.text.to.remove.a.visit.or.stay = 要移除一次经过或停留，打开发生的那一天，在记忆视图中删除它的条目。只要该地点还有经过或停留，这个地点就会保留。

journal.window.map.visible.text.what.you.call.a.place.a = 你对地点的称呼，无论是名字、家还是工作，会用在搜索里，你的 journal 自己的思考也会用到它，而且能看到你整个 journal 里的转写的智能体可以读到它。

journal.window.map.visible.text.where = 哪里

journal.window.map.visible.text.where.starts.around.the.area.within = “哪里”先显示天数最多的区域周边，也就是距它 { $distance }以内的所有停留点。如果连续几天在更远处有停留点，就记为一次行程，并按这几天的日期命名。

journal.window.map.visible.text.with.location.accuracy.a.visit.can = 开启位置精度后，手机误差范围内的地点可在经过记录中标为“靠近”。每条记录都会说明为什么这样标注。

journal.window.map.visible.text.with.location.accuracy.a.visit.can.variant2 = 开启位置精度后，如果手机的整个误差范围都在某个地点的轮廓内，经过记录会标为“在”该地点。误差范围内的其他地点会标为“靠近”。“位于”表示整个误差范围都在街区或城镇等较大的轮廓内。每条记录都会说明为什么这样标注。

journal.window.map.visible.text.without.it.a.visit.is.named = 没有它时，一次经过以附近的城镇命名。

journal.window.map.visible.text.without.location.accuracy.each.reading.is = 未开启位置精度时，每个读数会用最能代表该区域的城镇来命名，该城镇未必是你当时所在的城镇，因此会标为“靠近”。

journal.window.map.visible.text.you.can.name.a.place.hiding.within = 你可以给地点命名、标为家或工作地点，也可以隐藏它。隐藏后，距该地点 { $distance }以内的内容都不会显示在地图上。你的 journal 每天写下你去过哪里时也会略去该地点，但当天的列表仍会显示它。

journal.window.map.visible.text.your.journal.couldn.t.read.the = 你的 journal 无法读取这一天留下的位置。

journal.window.map.visible.text.your.journal.draws.this.from.the = 你的 journal 根据你的手机发给它的读数，以及随你的 journal 附带的或你下载的名称，来绘制这些。不会向任何地图服务索取任何内容。

journal.window.map.visible.text.your.phone.often.reports.an.arrival = 你的手机常常先报告到达，稍后才报告整次经过。这两份报告是同一次经过。

journal.window.map.week.heading = 含{ $slot1 }{ $date }的这一周

journal.window.map.week.readings.without.stops = { $quantity ->
    *[other] { $count } 个读数，没有经过或停留
}

journal.window.map.window.explanation.a.place.in.your.journal = 你的 journal 里的地点

journal.window.map.window.explanation.a.segment.your.journal.couldn.t = 你的 journal 无法读取的一段

journal.window.map.window.explanation.a.stay.your.journal.worked.out = 你的 journal 推算出的停留

journal.window.map.window.explanation.a.visit.your.device.reported = 你的设备报告的一次经过

journal.window.map.window.explanation.a.visit.your.phone.reported = 你的手机报告的一次经过

journal.window.map.window.explanation.approximate.location.each.reading.is.only = 大致位置：每个读数只精确到几公里以内，足够标明城镇，不足以标明建筑物。

journal.window.map.window.explanation.approximate.location.miles = 大致位置：每个读数只精确到几英里以内，足够标明城镇，不足以标明建筑物。

journal.window.map.window.explanation.choose.a.day.in.the.calendar = 在日历里选择一天。

journal.window.map.window.explanation.choose.an.area.on.the.map = 在地图上或列表里选择一个区域，或在日历里选择一天。

journal.window.map.window.explanation.each.bar.is.a.visit.your = 每个条形显示一个报告的停留点。

journal.window.map.window.explanation.from.a.checkin = 来自签到

journal.window.map.window.explanation.from.a.photo = 来自照片
journal.window.map.window.explanation.hidden.from.the.map = 已从地图上隐藏

journal.window.map.window.explanation.in.the.chosen.area = 在所选区域里

journal.window.map.window.explanation.location.accuracy.couldn.t.be.downloaded = 位置精度无法下载。过一会儿重试。

journal.window.map.window.explanation.location.accuracy.couldn.t.be.saved = 位置精度无法保存在你的 journal 的文件夹里。

journal.window.map.window.explanation.location.accuracy.failed.its.file.check = 位置精度的文件检查失败。使用前再次下载它。

journal.window.map.window.explanation.location.comes.from.the.solstone.app = 在手机上的 solstone 应用里打开定位后，应用收下的位置数据会进入你的 journal，并逐日显示在这里。

journal.window.map.window.explanation.location.couldn.t.be.read = 位置无法读取

journal.window.map.window.explanation.map.fitted.to.these.areas = 地图已调整至显示这些区域

journal.window.map.window.explanation.margin.of.error.over.or = 误差范围超过 { $margin }或未报告

journal.window.map.window.explanation.no.named.town.nearby = 附近没有已命名的城镇

journal.window.map.window.explanation.open.it.in.transcripts.to.see = 在记忆视图中打开它以查看或删除

journal.window.map.window.explanation.the.area.with.the.most.days = 天数最多的区域

journal.window.map.window.explanation.this.trip.s.busiest.area = 本次行程中停留天数最多的区域

journal.window.map.window.explanation.this.version.of.your.journal.has = 你的 journal 的这个版本没有位置精度下载。

journal.window.map.window.explanation.tied.for.the.most.days = 天数并列最多

journal.window.map.window.explanation.where.two.reports.cover.the.same = 当两份报告覆盖同一时间时，小时数只把这段时间计一次。

journal.window.map.window.explanation.your.journal.couldn.t.read.part = 你的 journal 无法读取这一天的部分位置。

journal.window.map.window.explanation.your.watch.gives.only.approximate.location = 你的手表只给出大致位置，所以它的读数只标明城镇，不标明建筑物。

journal.window.entities.detail.tabs.label = 实体标签页

journal.window.entities.detail.tab.voice = 声音

journal.window.entities.detail.tab.manage = 管理

journal.window.entities.detail.hero.clue.badge = 分面线索

journal.window.entities.detail.hero.hidden.title = { $entity_name } 已隐藏

journal.window.entities.detail.hero.hidden.body = 已保存的笔记以及各分面中检测到该名称的记录不会出现在搜索结果中，已连接的智能体也无法访问。取消隐藏即可恢复它们。

journal.window.entities.detail.hero.id.title = 这个名字看起来像是一个 ID

journal.window.entities.detail.hero.id.body = 这里目前还没有笔记。可以隐藏这个名称，或者

journal.window.entities.detail.hero.duplicate.title = 可能重复：{ $other_name }

journal.window.entities.detail.hero.duplicate.review = 查看合并

journal.window.entities.detail.loading.named = 正在加载 { $entity_name }…

journal.window.entities.detail.moments.hidden.notice = { $entity_name } 处于隐藏状态时，笔记不会显示。在上方取消隐藏即可恢复。

journal.window.entities.connections.direct.heading = 直接证据（{ $count }）

journal.window.entities.connections.calendar.heading = 仅来自你的日历（{ $count }）

journal.window.entities.connections.events.disclosure = { $events_quantity ->
   *[other] { $events } 项仅来自共同出现的场合
}

journal.window.entities.voice.subtitle = 音频仅在你播放样本时加载。如果某个样本不是 { $name }，可以将其移除。

journal.window.entities.voice.subtitle.unnamed = 音频仅在你播放样本时加载。如果某个样本不属于这里，可以将其移除。

journal.window.entities.voice.play = 播放样本

journal.window.entities.voice.stop = 停止样本

journal.window.entities.voice.playing = 正在播放样本…

journal.window.entities.voice.recording.removed = 录音已从你的 journal 中移除

journal.window.entities.voice.audio.unavailable = 音频样本不可用

journal.window.entities.voice.removed.done = 已移除声音样本。

journal.window.entities.curation.notes.edit.helper.multi = 会在 { $facets } 中更新这条笔记。每日更新不会覆盖你编辑过的笔记，重新读取较早日期的内容也不会恢复原来的措辞。

journal.window.entities.curation.notes.hide.toast.multi = 这条笔记已从 { $facets } 中隐藏。

journal.window.entities.curation.notes.keep.effect = 把这条笔记保留在 { $keep_facet } 中，并从 { $other_facets } 中隐藏。

journal.window.entities.curation.notes.keep.heading = 把这条笔记只保留在单个分面中

journal.window.entities.curation.notes.keep.submit = 保留在 { $keep_facet }

journal.window.entities.curation.notes.keep.toast = 已保留在 { $keep_facet } 中；已从 { $other_facets } 中隐藏。

journal.window.entities.curation.notes.menu.keep = 只保留在单个分面…

journal.window.facets.activities.media.action.move = 移动到…

journal.window.facets.activities.media.action.move.label.photo = 移动到另一项活动：照片，{ $time }

journal.window.facets.activities.media.action.move.label.screenshot = 移动到另一项活动：截图，{ $time }

journal.window.facets.activities.media.action.remove = 移除

journal.window.facets.activities.media.action.remove.label.photo = 移除这项活动中的照片，{ $time }

journal.window.facets.activities.media.action.remove.label.screenshot = 移除这项活动中的截图，{ $time }

journal.window.facets.activities.media.action.restore = 恢复

journal.window.facets.activities.media.action.restore.label.photo = 恢复照片到这项活动，{ $time }

journal.window.facets.activities.media.action.restore.label.screenshot = 恢复截图到这项活动，{ $time }

journal.window.facets.activities.media.action.undo = 撤销

journal.window.facets.activities.media.heading = 图片

journal.window.facets.activities.media.kind.photo = 照片

journal.window.facets.activities.media.kind.screenshot = 截图

journal.window.facets.activities.media.load.failed = 无法加载图片

journal.window.facets.activities.media.move.cancel = 留在这里

journal.window.facets.activities.media.move.current = 当前

journal.window.facets.activities.media.move.empty = 没有其他时间相近的活动可选，无法移动这张图片。

journal.window.facets.activities.media.move.error = 无法移动那张图片。重试。

journal.window.facets.activities.media.move.filter.empty = 没有与搜索条件匹配的活动。

journal.window.facets.activities.media.move.filter.label = 过滤活动

journal.window.facets.activities.media.move.filter.placeholder = 按标题、分面或时间搜索

journal.window.facets.activities.media.move.group.nearby = 时间相近

journal.window.facets.activities.media.move.group.other = 其他活动

journal.window.facets.activities.media.move.heading.photo = 将照片（{ $time }）移动到另一项活动

journal.window.facets.activities.media.move.heading.screenshot = 将截图（{ $time }）移动到另一项活动

journal.window.facets.activities.media.move.receipt = 已移动到“{ $activity_title }”。

journal.window.facets.activities.media.open.image = 显示原始大小

journal.window.facets.activities.media.open.label.photo = 打开照片，{ $time }

journal.window.facets.activities.media.open.label.photo.described = 打开照片，{ $time }：{ $description }

journal.window.facets.activities.media.open.label.screenshot = 打开截图，{ $time }

journal.window.facets.activities.media.open.label.screenshot.described = 打开截图，{ $time }：{ $description }

journal.window.facets.activities.media.relation.earlier = 更早之前

journal.window.facets.activities.media.relation.justafter = 活动结束后不久

journal.window.facets.activities.media.relation.justbefore = 活动开始前不久

journal.window.facets.activities.media.relation.nearby = 时间相近

journal.window.facets.activities.media.relation.ownerpinned = 由你添加

journal.window.facets.activities.media.remove.error = 无法移除那张图片。重试。

journal.window.facets.activities.media.remove.receipt.photo = 已从这项活动中移除。照片仍留在你的 journal 里。

journal.window.facets.activities.media.remove.receipt.screenshot = 已从这项活动中移除。截图仍留在你的 journal 里。

journal.window.facets.activities.media.removed.moved.to = 已移动到“{ $activity_title }”

journal.window.facets.activities.media.removed.note = 已移除的图片仍留在你的 journal 里；除非你恢复，否则不会再次关联到这里。

journal.window.facets.activities.media.removed.summary = { $quantity ->
   *[other] 已移除 { $count } 张
    }

journal.window.facets.activities.media.restore.error = 无法恢复那张图片。重试。

journal.window.facets.activities.media.restore.receipt = 已恢复到这项活动。

journal.window.facets.activities.media.show.all = { $quantity ->
   *[other] 显示所有 { $count } 张图片
    }

journal.window.facets.activities.media.show.fewer = 显示更少

journal.window.facets.activities.media.time.unknown = 无日期

journal.window.facets.activities.media.viewer.label.photo = 照片查看器

journal.window.facets.activities.media.viewer.label.screenshot = 截图查看器

journal.window.entities.merge.keep.progress = { $total_quantity ->
       *[other] 正在将 { $total } 对保持分开…
    }
journal.window.entities.observation.none.with.entity.shared = 这里还没有关于 { $entity_name } 的笔记。上方的关联来自共同事件。
journal.window.facets.curation.ambiguity.resolved.partial = { $resolved_quantity ->
   *[other] 已将 { $resolved } 个选项保存为 { $candidate_name }；{ $remaining_quantity ->
       *[other] 此组还剩 { $remaining } 个。
    }
}
journal.window.facets.curation.ambiguity.resolved.receipt = { $resolved_quantity ->
   *[other] 已将 { $resolved } 个选项保存为 { $candidate_name }。
}
journal.window.facets.curation.set.aside.subtitle = 已自动处理或暂放。这里没有等待你回答的内容。

journal.window.entities.connections.showing.count = { $shown_quantity ->
   *[other] 显示 { $shown } / { $total_quantity ->
       *[other] { $total }
    }
}
journal.window.entities.list.select.page.count = { $total_quantity ->
   *[other] 选择本页的 { $total } 项
}
journal.window.facets.experiences.people.signin.required = 在上方通过 Atmosphere 登录，即可关联他人或发起群组。

journal.window.entities.linkedin.connected = { $day } 在 LinkedIn 上加为好友

journal.window.entities.linkedin.failed = 无法更改。重试。

journal.window.entities.linkedin.heading = 来自你的 LinkedIn 导入

journal.window.entities.linkedin.listed.both = 截至 { $day }，LinkedIn 列出的是 { $company } 的 { $title }

journal.window.entities.linkedin.listed.one = 截至 { $day }，LinkedIn 列出的是 { $value }

journal.window.entities.linkedin.not.them = 不是这个人

journal.window.entities.linkedin.open = 打开你们加为好友的那一天

journal.window.entities.linkedin.removed = 你说过，LinkedIn 上叫这个名字的好友是另一个人。

journal.window.entities.linkedin.undo = 撤销

journal.window.entities.detail.aliases.more = { $more_quantity ->
   *[other] 另外 { $more } 个
    }

journal.window.entities.detail.aliases.show.fewer = 收起部分

journal.window.entities.merge.suggestion.facets = 位于 { $facets }

journal.window.facets.activities.hide.failed = 无法隐藏此项。它仍处于显示状态。重试。

journal.window.facets.activities.title.show.all = 显示完整标题

journal.window.facets.activities.title.show.less = 收起

journal.window.facets.activities.unhide.failed = 无法取消隐藏此项。它仍处于隐藏状态。重试。

journal.window.facets.curation.pair.more = 更多录音文件和详细信息

journal.window.facets.experiences.empty.day.today = 今天值得记下的事情会在一天结束后出现，你也可以自己新建一条。

journal.window.facets.experiences.empty.day.today.heading = 今天还没有经历

journal.window.map.disclosure.label.how.nights.are.counted = 如何计算晚数

journal.window.map.place.recorded.range = { $first }至{ $last }

journal.window.map.place.recorded.range.today = { $first }至今

journal.window.map.visible.text.a.night.counts = 在某地点的经过或停留在 { $from } 至 { $to } 之间至少覆盖 2 小时，即计为 1 晚。

journal.window.map.visible.text.one.stop.one.row = 如果你的多台设备同时位于同一个停留点，会合并为一行显示。当时在那里记录的读数会归入这一行。

journal.window.entities.delete.erases.when = { $when ->
        [today] 除非恢复，否则今天抹掉。
        [tomorrow] 除非恢复，否则明天抹掉。
        *[date] 除非恢复，否则将于 { $erase_day } 抹掉。
    }

journal.window.entities.delete.they.erase.when = { $when ->
    [today] 除非你恢复，否则它们将在今天抹掉。
    [tomorrow] 除非你恢复，否则它们将在明天抹掉。
   *[date] 除非你恢复，否则它们将于 { $erase_day } 抹掉。
    }

journal.window.entities.faces.self.chosen.alt = 你的头像

journal.window.entities.faces.self.confirmed.lede = 你选择了这张作为头像。

journal.window.entities.faces.self.dismissed.lede = 你选择不为自己设置头像。如果以后发现其他可能是你的头像，这里可能会显示。

journal.window.entities.faces.self.done.chosen = 你的头像已保存。

journal.window.entities.faces.self.done.dismissed = 未为你保存头像。

journal.window.entities.faces.self.done.rejected = 好，这张不是你。

journal.window.entities.faces.self.facet.hint = 选择你的头像

journal.window.entities.faces.self.meeting.alt = 来自 { $day } 的会议中可能是你的一张头像

journal.window.entities.faces.self.not.them = 不是我

journal.window.entities.faces.self.photo.alt = 来自 { $day } 的照片中可能是你的一张头像

journal.window.entities.faces.self.possible.lede = 这些来自你的会议的头像可能是你。在你选定一个之前，都不会使用。

journal.window.entities.faces.self.possible.lede.photos = 这些来自你的会议或照片的头像可能是你。在你选定一个之前，都不会使用。

journal.window.entities.faces.self.possible.lede.photos.only = 这些来自你的照片的头像可能是你。在你选定一个之前，都不会使用。

journal.window.entities.faces.self.possible.title = 选择你的头像

journal.window.entities.faces.self.source.anchored = 在你的姓名旁

journal.window.entities.faces.self.source.box = 在你的视频窗格中

journal.window.entities.faces.self.suggested.title = 这是你吗？

journal.window.facets.activities.place.device.then = { $device_name } 当时的位置：{ $place }

journal.window.facets.experiences.hide.activities.link = { $quantity ->
   *[other] 查看活动
    }

journal.window.facets.experiences.hide.activities.none = 这段经历已隐藏。

journal.window.facets.experiences.hide.activities.shown = { $quantity ->
   *[other] 这段经历已隐藏。其中仍有 { $count } 项活动会显示在搜索中，并对已连接的智能体可见。你也可以一并隐藏。
    }

journal.window.facets.experiences.people.row.counts.both = { $sent_quantity ->
   *[other] 已分享 { $sent } 段 · 来自对方 { $got_quantity ->
       *[other] { $got } 段
    }
    }

journal.window.facets.experiences.people.row.counts.members = { $people_quantity ->
   *[other] { $people } 人 · 已分享 { $sent_quantity ->
       *[other] { $sent } 段
    }
    }

journal.window.facets.experiences.story.none = 这里没有故事。

journal.window.facets.experiences.story.waiting = 你的 journal 还没写出这个故事。

journal.window.map.month.choice.trip.dates = 在 { $date } 的行程中

journal.window.map.month.live.zoomed.in = 已放大

journal.window.map.month.live.zoomed.out = 已缩小

journal.window.map.time.since.day = 从 { $start } 开始

journal.window.map.time.until.day = 直到 { $end }

journal.window.facets.curation.ambiguity.apply = 保存

journal.window.facets.curation.ambiguity.no = 否

journal.window.facets.curation.ambiguity.origins = 这些名称出现的位置

journal.window.facets.curation.ambiguity.origins.one = 这个名称出现的位置

journal.window.facets.curation.ambiguity.same = “{ $ambiguous_name }”和 { $candidate_name } 是同一个吗？

journal.window.facets.curation.ambiguity.same.person = “{ $ambiguous_name }”和 { $candidate_name } 是同一个人吗？

journal.window.facets.curation.ambiguity.unticked = 如果勾选其中一部分，其余的会留在这里稍后处理。

journal.window.facets.curation.ambiguity.which.names = 以下哪些是 { $candidate_name }？

journal.window.facets.curation.ambiguity.which.ticked = 哪个与你勾选的名称匹配？

journal.window.facets.curation.ambiguity.yes = 是

journal.window.facets.curation.review.lead = 你的 journal 最有把握的建议会排在最前面。其余的可以等一等，就算一直不回答也不会影响任何功能。

journal.window.facets.activities.media.fit = 适应窗口
journal.window.facets.curation.answered.choice = 你选择了：{ $choice }
journal.window.facets.curation.answered.merged = 已合并到 { $name }。
journal.window.map.count.photo = { $quantity ->
   *[other] { $count } 张照片
}
journal.window.map.count.photo.over = { $quantity ->
   *[other] { $count } 张照片（前后跨度 { $duration }）
}

journal.window.entities.connections.you.entries = { $entries_quantity ->
        *[other] { $entries } 个条目 · 最近 { $day }
    }

journal.window.facets.curation.ambiguity.waiting = { $waiting_quantity ->
        *[other] 这些名称是最接近的匹配项。接下来还有 { $waiting } 个。
    }

journal.window.facets.experiences.edit.save.changed = 你编辑期间，这条经历已发生变化，因此你的更改未保存。你写的内容仍在这里。复制需要保留的内容，然后点按“取消”并重新“编辑”。

journal.window.facets.experiences.review.headings = { $quantity ->
        *[other] { $count } 个活动标题
    }

journal.window.facets.experiences.review.summary = 摘要

journal.window.facets.experiences.review.title = 标题

journal.window.facets.experiences.shared.state.review.sent = 你的 journal 之前的版本可能已经把其中部分内容发给了 { $name }。

journal.window.facets.experiences.sheet.named.fix.photo = 要让这个名字不出现在照片的描述里，就排除那张照片。

journal.window.facets.experiences.sheet.photo.text = 每张照片会连同旁边的描述一起发出。如果 journal 之后更改了描述，在你再次在这里保存之前，这张照片发出时不会带有描述。

journal.window.facets.experiences.sheet.review.headings = 保存时，活动标题会发给 { $name }。如果想先修改，就编辑该活动的标题；如果想留着不发，就排除该活动。

journal.window.facets.experiences.sheet.review.words = 保存时，这些文字会发给 { $name }。如果想先修改，就编辑这次经历。

journal.window.facets.experiences.where.photo = 照片的描述

journal.window.entities.folder.filter = 过滤器：{ $folder }

journal.window.entities.folder.filter.count = 过滤器：{ $folder }（{ $count }）

journal.window.facets.activities.journal.now = journal 现在的内容：{ $text }

journal.window.facets.activities.left.words = 你输入的内容

journal.window.facets.activities.linked.day = 查看这一天

journal.window.facets.activities.linked.missing = 这一天里找不到这项活动。它可能已经变化。

journal.window.facets.activities.linked.reason.facet = 它在“{ $facet }”里，不在你当前查看的分面里

journal.window.facets.activities.linked.reason.muted = 它在“{ $facet }”里，这是你已静音的分面

journal.window.facets.activities.look.empty = 这项活动没有更多文字内容。

journal.window.facets.curation.gone = 这条建议已处理，或已不再建议。

journal.window.facets.curation.gone.typed = 你之前在这里输入的内容：{ $text }

journal.window.facets.curation.look.person = 关于 { $person_name }

journal.window.facets.experiences.error.share.changed.review = 这次分享已变化。重新打开分享面板再检查。

journal.window.facets.experiences.error.share.updated.page = 你的 journal 已更新。重新加载页面，再选择你要分享的内容。

journal.window.facets.experiences.shared.state.review.body.more = 这次经历有部分内容在等待检查：{ $parts }。在你检查之前，这部分内容不会再继续发给 { $name }。

journal.window.facets.experiences.shared.state.review.deleted = 这次经历中的部分内容可能来自已被删除的内容：{ $parts }。你的 journal 目前不会把这些内容发给 { $name }，直到它去掉已删除的内容、重新写好这次经历，或者你检查了这些内容。

journal.window.facets.experiences.shared.state.review.deleted.unsent = 这次经历中的部分内容可能来自已被删除的内容：{ $parts }。在你的 journal 能再次发送之前，{ $name } 那边的副本可能仍包含这些内容。

journal.window.facets.experiences.sheet.changed.meanwhile = 你关联对方期间，这次经历发生了变化。新增或改写的内容默认不勾选。标题和摘要总是会发送，重新读一遍。

journal.window.facets.experiences.sheet.deleted.heading = 可能来自已删除的内容

journal.window.facets.experiences.sheet.deleted.title = 保存时标题总是会发给 { $name }。要保留这个标题不发出，先编辑这次经历的标题，或不保存直接关闭。

journal.window.facets.experiences.sheet.deleted.why = 生成这次经历所依据的某些内容已被删除。

journal.window.facets.experiences.sheet.scope.deleted = 标题可能来自已删除的内容。

journal.window.entities.field.label.label = 标签

journal.window.entities.folder.labels.common = 常用标签

journal.window.entities.folder.labels.show.all = 显示全部 { $count } 个

journal.window.entities.folder.labels.show.fewer = 显示更少

journal.window.entities.response.label.too.long = 标签长度不能超过 { $maximum } 个字符。

journal.window.entities.visible.text.label.hint = 用一两个词说明这是谁或是什么，比如朋友、猫或银行。留空时，你的 journal 可能会自动填入，即使是你之前清除过的词。你的 journal 不会更改你输入的标签。

journal.window.map.place.reload = 重新加载此地点

journal.window.map.place.saved.unavailable = 已保存。你的 journal 无法重新打开这个地点。

journal.window.map.response.places.unavailable = 你的 journal 无法读取你的地点列表，因此地图无法确定你隐藏了哪些地点。

journal.window.entities.delete.rest.unanswered = 你的 journal 没有回应其余部分，其中一些可能也在回收站里。重新加载即可检查。

journal.window.entities.delete.rest.unanswered.erase = 你的 journal 没有回应其余部分，其中一些可能也已被抹掉。重新加载即可检查。

journal.window.entities.merge.preview.direction.same.name = 两个名为“{ $target_name }”的实体合并为一个

journal.window.entities.merge.preview.direction.same.name.linked = “{ $source_name }”和“{ $target_name }”合并为一个。后者保留详细信息。

journal.window.entities.response.candidate.facet.candidate.restore.accepted = 你已接受这条建议，因此无法恢复。

journal.window.entities.response.candidate.facet.candidate.restore.failed = 无法恢复这条建议。重试。

journal.window.entities.response.detail.your.own.entity.is.a.person = 这是你本人，你自己的实体始终是人。

journal.window.entities.response.merge.refusal.name.missing = 未找到“{ $name }”。如果你指的是“{ $other }”，使用 ID { $id }。

journal.window.entities.response.merge.refusal.no.type = 其中一项没有设置类型，因此视为人。先设置它的类型。

journal.window.entities.response.name.shared = 有多个实体的名称都是“{ $name }”。打开你要找的那一项，或使用其 ID：{ $ids }

journal.window.entities.trust.merge.action.same.name = 合并为一个

journal.window.entities.trust.merge.confirm.same.name = 把两个名为“{ $target_name }”的实体合并为一个？这无法撤销。当前打开的那一项会保留详细信息。它们的其他名称、电子邮件地址、笔记、分面关联、声音样本和照片会合并到一起。

journal.window.entities.trust.merge.confirm.same.name.picked = 把两个名为“{ $target_name }”的实体合并为一个？这无法撤销。你选中的那一项会保留详细信息。它们的其他名称、电子邮件地址、笔记、分面关联、声音样本和照片会合并到一起。

journal.window.entities.trust.merge.preview.also.joins.same.name = 它们的笔记、分面关联、声音样本和照片会合并到一起。

journal.window.entities.trust.merge.preview.photo.conflict.same.name = 两者都有选定的头像，所以当前打开的那一项上的头像会留下。

journal.window.entities.trust.merge.preview.photo.conflict.same.name.picked = 两者都有选定的头像，所以你选中的那一项上的头像会留下。

journal.window.entities.trust.merge.swap.same.name = 改为保留当前这一项的详细信息

journal.window.entities.trust.merge.swap.same.name.picked = 改为保留所选这一项的详细信息

journal.window.facets.activities.unnamed.voices = { $count_quantity ->
    *[other] { $count } 个未命名的声音
}

journal.window.map.search.unmatched = 你的 journal 无法将该搜索结果匹配到地图上的一个位置。这里显示全天内容。

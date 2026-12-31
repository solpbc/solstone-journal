journal.setup.heading = ジャーナル

journal.setup.refusal.action.is.required = actionは必須です

journal.setup.refusal.attempt.id.is.required = { $attempt_id_value }は必須です

journal.setup.refusal.bad.request = 無効なリクエストです

journal.setup.refusal.choice.is.required = choiceは必須です

journal.setup.refusal.choose.local.thinking.before.starting.its.download = ダウンロードを始める前にローカル思考を選んでください

journal.setup.refusal.choose.thinking.before.finishing.setup = セットアップを完了する前に思考を選んでください

journal.setup.refusal.clear.your.own.endpoint.first.to.run.the.bundled.local.model = 同梱のローカルモデルを実行するには、先に自分のエンドポイントをクリアしてください。

journal.setup.refusal.conflict = 競合が発生しました

journal.setup.refusal.forbidden = アクセスが拒否されました

journal.setup.refusal.identity.proposal.conflict = アイデンティティの提案が競合しています

journal.setup.refusal.internal.server.error = サーバー内部エラーが発生しました

journal.setup.refusal.invalid.timezone = タイムゾーンが無効です

journal.setup.refusal.journal.id.already.locked = ジャーナルIDはすでにロックされています

journal.setup.refusal.journal.id.must.be.locked.before.setup.can.finish = セットアップを完了する前にジャーナルIDをロックする必要があります

journal.setup.refusal.lane.must.be.one.of.byo.confidential.local = オプションは次のいずれかである必要があります: { $byo_value }、confidential、local

journal.setup.refusal.local.thinking.is.not.available.on.your.journal.s.computer = ジャーナルのあるコンピューターではローカル思考は利用できません

journal.setup.refusal.malformed.json.request = JSONリクエストの形式が正しくありません

journal.setup.refusal.malformed.lock.request = ロックリクエストの形式が正しくありません

journal.setup.refusal.not.found = 見つかりません

journal.setup.refusal.owner.identity.failed = ジャーナルの所有者プロフィールを保存できませんでした

journal.setup.refusal.proposal.id.is.required = { $proposal_id_value }は必須です

journal.setup.refusal.retention.days.must.be.a.positive.integer = retention_daysは正の整数である必要があります

journal.setup.refusal.retry.continues.the.same.backup.restore = 再試行すると、同じバックアップの復元を続けます。

journal.setup.refusal.service.unavailable = サービスは利用できません

journal.setup.refusal.settings.lock.unavailable = 設定のロックは利用できません

journal.setup.refusal.settings.read.failed = 設定を読み取れませんでした

journal.setup.refusal.settings.write.failed = 設定を保存できませんでした

journal.setup.refusal.setup.routes.require.a.localhost.connection = セットアップのルートにはlocalhost接続が必要です

journal.setup.refusal.setup.target.use.was.refused = セットアップ対象の使用は拒否されました

journal.setup.refusal.speech.recognition.needs.repair = 音声認識の修復が必要です

journal.setup.refusal.the.restore.didn.t.complete = 復元が完了しませんでした

journal.setup.refusal.thinking.choice.is.required.before.setup.can.finish = セットアップを完了する前に思考の選択が必要です

journal.setup.refusal.thinking.download.could.not.start = 思考のダウンロードを開始できませんでした

journal.setup.refusal.this.journal.is.still.being.restored.and.isn.t.ready.to.finish.setup = このジャーナルはまだ復元中のため、セットアップを完了できません。

journal.setup.refusal.this.journal.is.still.being.restored.and.isn.t.ready.to.use = このジャーナルはまだ復元中のため、利用できません。

journal.setup.refusal.this.journal.isn.t.ready.to.use = このジャーナルは利用する準備ができていません。

journal.setup.refusal.unknown.action = 認識できないactionです

journal.setup.refusal.unknown.thinking.choice = 不明な思考の選択肢です

journal.setup.refusal.whole.journal.restore.is.pending = ジャーナル全体の復元が未完了です

journal.setup.refusal.your.journal.s.identity.couldn.t.be.set.up = ジャーナルのアイデンティティをセットアップできませんでした。

journal.setup.refusal.your.journal.settings.could.not.be.read = ジャーナルの設定を読み取れませんでした

journal.setup.refusal.your.thinking.choice.changed.review.it.before.trying.again = 思考の選択が変更されました。もう一度試す前に確認してください

journal.setup.refusal.your.thinking.settings.changed.open.thinking.to.choose.what.to.use = 思考の設定が変更されました。思考ページを開いて使用する設定を選んでください

journal.window.body.accessible.name.body.views = からだのデータの表示

journal.window.body.accessible.name.close = 閉じる

journal.window.body.accessible.name.days.your.journal.holds.body.data = からだのデータがある日

journal.window.body.accessible.name.empty.day = データのない日

journal.window.body.button.label.delete = 削除

journal.window.body.count.day = { $quantity ->
   *[other] { $count }日
}

journal.window.body.count.entry = { $quantity ->
   *[other] { $count }件の項目
}

journal.window.body.count.interval = { $quantity ->
   *[other] { $count }件の区間データ
}

journal.window.body.count.reading = { $quantity ->
   *[other] { $count }件の測定値
}

journal.window.body.date.clock.afternoon = 午後{ $hour }:{ $minute }

journal.window.body.date.clock.morning = 午前{ $hour }:{ $minute }

journal.window.body.date.clock.range = { $first_clock }～{ $last_clock }

journal.window.body.date.full = { $slot1 }{ $slot2 }{$year}年{$month}{$day}日

journal.window.body.date.month.year = { $slot1 }{$year}年{$month}

journal.window.body.date.time.before = {$date}{ $slot1 }{$time}

journal.window.body.date.with.clock = { $slot1 }{ $slot2 }{$year}年{$month}{$day}日{ $slot3 }{$time}

journal.window.body.day.invalid = その日は使えませんでした。

journal.window.body.day.invalid.detail = 無効な日付です

journal.window.body.day.nearby.with.data = データがある前後の日: { $nearby_days }

journal.window.body.document.dated = この日のデータ: { $name } { $value }

journal.window.body.document.dated.list = { $quantity ->
   *[other] この日の{ $source }の日次ドキュメント: { $leading }、{ $last }
}

journal.window.body.document.dated.one = { $quantity ->
   *[other] この日の{ $source }の日次ドキュメント: { $last }
}

journal.window.body.document.experience.continuing.generic = 継続中の体験: { $name }、{ $start }～{ $end }

journal.window.body.document.experience.continuing.generic.recorder = 継続中の体験: { $name }、{ $start }～{ $end }（{ $recorder }）

journal.window.body.document.experience.continuing.named = { $kind }（継続中）: { $name }、{ $start }～{ $end }

journal.window.body.document.experience.continuing.named.recorder = { $kind }（継続中）: { $name }、{ $start }～{ $end }（{ $recorder }）

journal.window.body.document.experience.generic = 体験: { $name }、{ $start }～{ $end }

journal.window.body.document.experience.generic.recorder = 体験: { $name }、{ $start }～{ $end }（{ $recorder }）

journal.window.body.document.experience.generic.recorder.words = 体験: { $name }、{ $start }～{ $end }（{ $recorder }）: { $words }

journal.window.body.document.experience.generic.words = 体験: { $name }、{ $start }～{ $end }: { $words }

journal.window.body.document.experience.named = { $kind }: { $name }、{ $start }～{ $end }

journal.window.body.document.experience.named.recorder = { $kind }: { $name }、{ $start }～{ $end }（{ $recorder }）

journal.window.body.document.experience.named.recorder.words = { $kind }: { $name }、{ $start }～{ $end }（{ $recorder }）: { $words }

journal.window.body.document.experience.named.words = { $kind }: { $name }、{ $start }～{ $end }: { $words }

journal.window.body.document.heading = { $year }年{ $month }{ $day }日（{ $weekday }）のからだのデータ

journal.window.body.document.heading.raw = { $day }のからだのデータ

journal.window.body.document.tally.count.plain.at = { $quantity ->
   *[other] { $name }: 区間データ{ $count }件、{ $start }
}

journal.window.body.document.tally.count.plain.count = { $quantity ->
   *[other] { $name }: 区間データ{ $count }件
}

journal.window.body.document.tally.count.plain.range = { $quantity ->
   *[other] { $name }: 区間データ{ $count }件、{ $start }～{ $end }
}

journal.window.body.document.tally.count.recorder.at = { $quantity ->
   *[other] { $name }: 区間データ{ $count }件、{ $start }（{ $recorder }）
}

journal.window.body.document.tally.count.recorder.count = { $quantity ->
   *[other] { $name }: 区間データ{ $count }件（{ $recorder }）
}

journal.window.body.document.tally.count.recorder.range = { $quantity ->
   *[other] { $name }: 区間データ{ $count }件、{ $start }～{ $end }（{ $recorder }）
}

journal.window.body.document.tally.count.value.plain.at = { $quantity ->
   *[other] { $name }: { $value }、区間データ{ $count }件、{ $start }
}

journal.window.body.document.tally.count.value.plain.count = { $quantity ->
   *[other] { $name }: { $value }、区間データ{ $count }件
}

journal.window.body.document.tally.count.value.plain.range = { $quantity ->
   *[other] { $name }: { $value }、区間データ{ $count }件、{ $start }～{ $end }
}

journal.window.body.document.tally.count.value.recorder.at = { $quantity ->
   *[other] { $name }: { $value }、区間データ{ $count }件、{ $start }（{ $recorder }）
}

journal.window.body.document.tally.count.value.recorder.count = { $quantity ->
   *[other] { $name }: { $value }、区間データ{ $count }件（{ $recorder }）
}

journal.window.body.document.tally.count.value.recorder.range = { $quantity ->
   *[other] { $name }: { $value }、区間データ{ $count }件、{ $start }～{ $end }（{ $recorder }）
}

journal.window.body.document.tally.logged.owner.at = { $quantity ->
   *[other] { $name }: 項目{ $count }件、{ $start }（所有者が入力）
}

journal.window.body.document.tally.logged.owner.count = { $quantity ->
   *[other] { $name }: 項目{ $count }件（所有者が入力）
}

journal.window.body.document.tally.logged.owner.range = { $quantity ->
   *[other] { $name }: 項目{ $count }件、{ $start }～{ $end }（所有者が入力）
}

journal.window.body.document.tally.logged.owner.recorder.at = { $quantity ->
   *[other] { $name }: 項目{ $count }件、{ $start }（所有者が{ $recorder }で入力）
}

journal.window.body.document.tally.logged.owner.recorder.count = { $quantity ->
   *[other] { $name }: 項目{ $count }件（所有者が{ $recorder }で入力）
}

journal.window.body.document.tally.logged.owner.recorder.range = { $quantity ->
   *[other] { $name }: 項目{ $count }件、{ $start }～{ $end }（所有者が{ $recorder }で入力）
}

journal.window.body.document.tally.logged.plain.at = { $quantity ->
   *[other] { $name }: 項目{ $count }件、{ $start }
}

journal.window.body.document.tally.logged.plain.count = { $quantity ->
   *[other] { $name }: 項目{ $count }件
}

journal.window.body.document.tally.logged.plain.range = { $quantity ->
   *[other] { $name }: 項目{ $count }件、{ $start }～{ $end }
}

journal.window.body.document.tally.logged.recorder.at = { $quantity ->
   *[other] { $name }: 項目{ $count }件、{ $start }（{ $recorder }による記録）
}

journal.window.body.document.tally.logged.recorder.count = { $quantity ->
   *[other] { $name }: 項目{ $count }件（{ $recorder }による記録）
}

journal.window.body.document.tally.logged.recorder.range = { $quantity ->
   *[other] { $name }: 項目{ $count }件、{ $start }～{ $end }（{ $recorder }による記録）
}

journal.window.body.document.tally.reading.plain.at = { $quantity ->
   *[other] { $name }: 測定値{ $count }件、{ $start }
}

journal.window.body.document.tally.reading.plain.count = { $quantity ->
   *[other] { $name }: 測定値{ $count }件
}

journal.window.body.document.tally.reading.plain.range = { $quantity ->
   *[other] { $name }: 測定値{ $count }件、{ $start }～{ $end }
}

journal.window.body.document.tally.reading.recorder.at = { $quantity ->
   *[other] { $name }: 測定値{ $count }件、{ $start }（{ $recorder }）
}

journal.window.body.document.tally.reading.recorder.count = { $quantity ->
   *[other] { $name }: 測定値{ $count }件（{ $recorder }）
}

journal.window.body.document.tally.reading.recorder.range = { $quantity ->
   *[other] { $name }: 測定値{ $count }件、{ $start }～{ $end }（{ $recorder }）
}

journal.window.body.document.tally.reading.value.plain.at = { $quantity ->
   *[other] { $name }: { $value }、測定値{ $count }件、{ $start }
}

journal.window.body.document.tally.reading.value.plain.count = { $quantity ->
   *[other] { $name }: { $value }、測定値{ $count }件
}

journal.window.body.document.tally.reading.value.plain.range = { $quantity ->
   *[other] { $name }: { $value }、測定値{ $count }件、{ $start }～{ $end }
}

journal.window.body.document.tally.reading.value.recorder.at = { $quantity ->
   *[other] { $name }: { $value }、測定値{ $count }件、{ $start }（{ $recorder }）
}

journal.window.body.document.tally.reading.value.recorder.count = { $quantity ->
   *[other] { $name }: { $value }、測定値{ $count }件（{ $recorder }）
}

journal.window.body.document.tally.reading.value.recorder.range = { $quantity ->
   *[other] { $name }: { $value }、測定値{ $count }件、{ $start }～{ $end }（{ $recorder }）
}

journal.window.body.document.tally.stage.plain.at = { $quantity ->
   *[other] 睡眠ステージ{ $name }: 区間データ{ $count }件、{ $start }
}

journal.window.body.document.tally.stage.plain.count = { $quantity ->
   *[other] 睡眠ステージ{ $name }: 区間データ{ $count }件
}

journal.window.body.document.tally.stage.plain.range = { $quantity ->
   *[other] 睡眠ステージ{ $name }: 区間データ{ $count }件、{ $start }～{ $end }
}

journal.window.body.document.tally.stage.recorder.at = { $quantity ->
   *[other] 睡眠ステージ{ $name }: 区間データ{ $count }件、{ $start }（{ $recorder }）
}

journal.window.body.document.tally.stage.recorder.count = { $quantity ->
   *[other] 睡眠ステージ{ $name }: 区間データ{ $count }件（{ $recorder }）
}

journal.window.body.document.tally.stage.recorder.range = { $quantity ->
   *[other] 睡眠ステージ{ $name }: 区間データ{ $count }件、{ $start }～{ $end }（{ $recorder }）
}

journal.window.body.document.tally.stage.value.plain.at = { $quantity ->
   *[other] 睡眠ステージ{ $name }: { $value }、区間データ{ $count }件、{ $start }
}

journal.window.body.document.tally.stage.value.plain.count = { $quantity ->
   *[other] 睡眠ステージ{ $name }: { $value }、区間データ{ $count }件
}

journal.window.body.document.tally.stage.value.plain.range = { $quantity ->
   *[other] 睡眠ステージ{ $name }: { $value }、区間データ{ $count }件、{ $start }～{ $end }
}

journal.window.body.document.tally.stage.value.recorder.at = { $quantity ->
   *[other] 睡眠ステージ{ $name }: { $value }、区間データ{ $count }件、{ $start }（{ $recorder }）
}

journal.window.body.document.tally.stage.value.recorder.count = { $quantity ->
   *[other] 睡眠ステージ{ $name }: { $value }、区間データ{ $count }件（{ $recorder }）
}

journal.window.body.document.tally.stage.value.recorder.range = { $quantity ->
   *[other] 睡眠ステージ{ $name }: { $value }、区間データ{ $count }件、{ $start }～{ $end }（{ $recorder }）
}

journal.window.body.document.words.owner = 所有者の言葉: { $words }

journal.window.body.document.words.source = ソースの言葉: { $words }

journal.window.body.empty.choice.apple = Apple Healthのエクスポートデータをインポート

journal.window.body.empty.choice.garmin = Garminを接続

journal.window.body.empty.choice.oura = Ouraを接続

journal.window.body.empty.choice.strava = Stravaのダウンロードデータをインポート

journal.window.body.empty.computer = Apple Health、Oura、Garminの利用には、コンピューターで実行するジャーナルが必要です。

journal.window.body.empty.lead = まだ何もありません。ワークアウトなどのからだのデータを追加できます:

journal.window.body.empty.workouts.import.resources = ジャーナルをコンピューターで実行している場合は、インポート画面からApple Healthのエクスポートデータを、そのコンピューターのコマンドラインからOuraのデータを追加できます。{ $docs_link_start }からだのデータのインポートについて読む{ $docs_link_end }。

journal.window.body.error.day.detail = 無効な日付です

journal.window.body.error.day.invalid = その日は使えませんでした。

journal.window.body.error.hidden.body = 本文はJSONオブジェクトである必要があります

journal.window.body.error.hidden.days.empty = daysには1日以上を指定してください

journal.window.body.error.hidden.days.list = daysは日付のリストである必要があります

journal.window.body.error.hidden.hidden = hiddenはtrueまたはfalseである必要があります

journal.window.body.error.hidden.unreadable = 非表示にした日をジャーナルが読み取れません。

journal.window.body.error.hidden.unreadable.detail = 非表示にしたからだのデータの日を読み取れません

journal.window.body.error.hidden.unsaved = その変更を保存できませんでした。

journal.window.body.error.invalid.request = その値の1つは使えませんでした。

journal.window.body.error.limit.integer = limitは整数である必要があります

journal.window.body.error.limit.minimum = limitは1以上である必要があります

journal.window.body.error.month.invalid = 無効な月です

journal.window.body.error.unreadable = からだのデータ画面がジャーナルを読み取れませんでした。

journal.window.body.error.window.bounds = 期間には有効なfromとtoのISOタイムスタンプが必要です。

journal.window.body.error.window.order = 期間の終了日時は開始日時より後である必要があります。

journal.window.body.error.window.span = { $quantity ->
   *[other] 期間は{ $maximum_days }日以下である必要があります。
}

journal.window.body.experience.continuing.generic = 継続中の体験

journal.window.body.experience.continuing.named = { $experience_kind }（継続中）

journal.window.body.experience.fallback = 体験

journal.window.body.grid.empty = {$date}{ $slot1 }· 何もありません

journal.window.body.grid.held = {$date}{ $slot1 }· 以前のインポートにあります

journal.window.body.grid.held.month = {$date}{ $slot1 }· 以前のインポートにデータがある月です

journal.window.body.grid.hidden = {$date}{ $slot1 }· 非表示にした日

journal.window.body.grid.source.all = { $date } · { $slot1 }、{ $slot2 }、{ $slot3 }

journal.window.body.grid.source.apple = { $date } · { $slot1 }

journal.window.body.grid.source.apple.oura = { $date } · { $slot1 }と{ $slot2 }

journal.window.body.grid.source.apple.strava = { $date } · { $slot1 }と{ $slot2 }

journal.window.body.grid.source.list = { $date } · { $sources }

journal.window.body.grid.source.oura = { $date } · { $slot1 }

journal.window.body.grid.source.oura.strava = { $date } · { $slot1 }と{ $slot2 }

journal.window.body.grid.source.strava = { $date } · { $slot1 }

journal.window.body.hide.copy.check = 確認

journal.window.body.hide.copy.grid.foot.striped.days.are.ones.you.hid = しま模様の日は非表示にした日です。

journal.window.body.hide.copy.hide.failed.couldn.t.hide.this.day.nothing = この日を非表示にできませんでした。変更はありません。

journal.window.body.hide.copy.hide.hide.this.day = この日を非表示にする

journal.window.body.hide.copy.mark.head.you.hid.this.day.s.body = この日のからだのデータを非表示にしました

journal.window.body.hide.copy.mark.line1.it.s.still.in.your.journal = データはジャーナルに残っており、再インポートまたは再同期をしても非表示のままです。

journal.window.body.hide.copy.mark.line2.search.and.the.activities.page.leave = 検索とアクティビティ画面から除外され、接続されたエージェントもアクセスできません。この日に始まる夜のデータも、日付が変わったあとの分まで一緒に非表示になります。

journal.window.body.hide.copy.mark.unhide.unhide.this.day = この日を再表示

journal.window.body.hide.copy.no.answer.hide.day = { $day }のからだのデータは、すでに非表示になっている可能性があります。

journal.window.body.hide.copy.no.answer.unhide.day = { $day }のからだのデータは、すでに再表示されている可能性があります。

journal.window.body.hide.copy.no.answer.your.journal.didn.t.answer = ジャーナルから応答がありませんでした

journal.window.body.hide.copy.receipt.message.it.stays.hidden.when.you.import = 再インポートまたは再同期をしても非表示のままです。

journal.window.body.hide.copy.receipt.no.search.search.and.connected.agents.may.still = 検索と、接続されたエージェントでは、引き続き見つかる可能性があります。

journal.window.body.hide.copy.try.again.try.again = 再試行

journal.window.body.hide.copy.unhide.failed.couldn.t.unhide.this.day.nothing = この日を再表示できませんでした。変更はありません。

journal.window.body.hide.copy.unhide.unhide = 再表示

journal.window.body.hide.copy.unreadable.your.journal.can.t.read.which = 非表示にした日をジャーナルが読み取れないため、すべての日が表示されており、非表示または再表示ができません。読み取れるようになるまで、検索と接続されたエージェントはすべてのからだのデータを除外します。

journal.window.body.hide.data.from.day = { $day }のからだのデータを非表示にする

journal.window.body.hide.data.not.hidden = { $day }のからだのデータは非表示になっていません。

journal.window.body.hide.data.receipt = { $day }のからだのデータを非表示にしました。

journal.window.body.hide.previous.day.carryover = 非表示にした{ $hidden_day_link }から続く睡眠やワークアウトの残りも、ここでは非表示になります。

journal.window.body.import.again.apple.health = 取り込むには、新しいApple Healthのエクスポートからもう一度インポートしてください。

journal.window.body.import.again.dexcom = 現在Dexcom Clarity用のインポート機能はないため、そのまま残ります。

journal.window.body.import.again.oura = 取り込むには、Ouraアカウントからもう一度インポートしてください。

journal.window.body.import.old.day = { $slot1 }{ $slot2 }以前の{$source}のインポートにこの日のからだのデータが保管されていますが、ここでは読み込まれません。{ $slot3 }{$action}

journal.window.body.import.old.listing = { $slot1 }{ $slot2 }{$source}（{$span}）は保管されていますが、ここでは読み込まれません。{ $slot3 }{$action}

journal.window.body.import.old.month = { $slot1 }{ $slot2 }{ $slot3 }以前の{$source}のインポートに{$month}のからだのデータが保管されていますが、ここでは読み込まれないため、このページには表示されません。{ $slot4 }{$action}

journal.window.body.import.progress.running.days = { $total_quantity ->
   *[other] { $done_quantity ->
       *[other] 実行中: { $total_days }日中{ $done_days }日完了しました。
    }
}

journal.window.body.import.progress.running.empty = 実行中ですが、まだ何も保存されていません。

journal.window.body.import.progress.running.entries = { $quantity ->
   *[other] 実行中: これまでに{ $entry_count }件の項目を読み取りました。
}

journal.window.body.import.progress.stopped.days = { $total_quantity ->
   *[other] { $done_quantity ->
       *[other] 途中で停止しました: { $total_days }日中{ $done_days }日完了しました。
    }
}

journal.window.body.import.progress.stopped.empty = 途中で停止し、まだ何も保存されていません。

journal.window.body.import.progress.stopped.entries = { $quantity ->
   *[other] 途中で停止しました: これまでに{ $entry_count }件の項目を読み取りました。
}

journal.window.body.import.span.counted.days = { $quantity ->
   *[other] { $first }～{ $last }、{ $count }日分
}

journal.window.body.import.span.counted.months = { $quantity ->
   *[other] { $first }～{ $last }（{ $count }か月分）
}

journal.window.body.import.span.month = { $slot1 }{$month}（月単位）

journal.window.body.import.span.unknown = 不明な期間

journal.window.body.link.label.body.overview = からだのデータの概要 →

journal.window.body.link.label.body.overview.variant2 = ← からだのデータの概要

journal.window.body.link.label.body.overview.variant3 = からだのデータの概要

journal.window.body.logged.who.by = 自分（{$source}）{ $slot1 }

journal.window.body.logged.who.you = 自分

journal.window.body.message.it.may.already.be.back.in = すでにジャーナルに戻っている可能性があります。再読み込みして確認してください。

journal.window.body.message.it.may.already.be.erased.reload = すでに消去されている可能性があります。再読み込みして確認してください。

journal.window.body.message.it.may.already.be.in.the = すでにゴミ箱に入っている可能性があります。再読み込みして確認してください。

journal.window.body.message.it.s.back.in.your.journal = ジャーナルに戻りました。

journal.window.body.message.it.s.in.the.trash.you = ゴミ箱にあります。そこから再試行できます。

journal.window.body.message.it.s.still.in.the.trash = まだゴミ箱にあります。そこから再試行できます。

journal.window.body.message.it.s.still.in.your.journal = まだジャーナルにあります。

journal.window.body.section.heading.counts = 件数

journal.window.body.section.heading.earlier.imports.kept.but.not.read = 以前のインポート（保管されていますが、ここでは読み込まれません）

journal.window.body.section.heading.every.day.held = データがあるすべての日

journal.window.body.section.heading.for.this.date = この日のデータ

journal.window.body.section.heading.imports = インポート

journal.window.body.section.heading.logged = 入力された項目

journal.window.body.section.heading.readings = 測定値

journal.window.body.section.heading.sources.held = 保管中のソース

journal.window.body.section.heading.strava = Strava

journal.window.body.sleep.stage = 睡眠ステージ{ $slot1 }{$stage}

journal.window.body.status.text.couldn.t.load.body.day = この日のからだのデータを読み込めませんでした

journal.window.body.status.text.couldn.t.load.your.body.data = からだのデータを読み込めませんでした

journal.window.body.strava.commute = 通勤

journal.window.body.strava.distance = {$distance}{ $slot1 }km

journal.window.body.strava.duration.hours = { $slot1 }{$hours}時間

journal.window.body.strava.duration.minutes = { $slot1 }{$minutes}分

journal.window.body.strava.duration.time = { $slot1 }{ $slot2 }{ $slot3 }{$hours}時間{$minutes}分

journal.window.body.strava.elevation = 獲得標高{ $slot1 }{$metres}{ $slot2 }m

journal.window.body.strava.energy = {$value}{ $slot1 }kcal

journal.window.body.strava.heart = 心拍数 平均{ $slot1 }{$average}、最大{ $slot2 }{$maximum}{ $slot3 }bpm

journal.window.body.strava.heart.average = 心拍数 平均{ $slot1 }{$value}{ $slot2 }bpm

journal.window.body.strava.heart.maximum = 心拍数 最大{ $slot1 }{$value}{ $slot2 }bpm

journal.window.body.strava.manual = 手動入力

journal.window.body.strava.moving.hours = 移動時間{ $hours }時間

journal.window.body.strava.moving.minutes = 移動時間{ $minutes }分

journal.window.body.strava.moving.time = 移動時間{ $hours }時間{ $minutes }分

journal.window.body.strava.power = パワー 平均{ $slot1 }{$average}{ $slot2 }W、加重平均{ $slot3 }{$weighted}{ $slot4 }W

journal.window.body.strava.power.average = パワー 平均{ $slot1 }{$value}{ $slot2 }W

journal.window.body.strava.power.weighted = 加重平均パワー{ $slot1 }{$value}{ $slot2 }W

journal.window.body.strava.workout = ワークアウト

journal.window.body.title.couldn.t.erase.that.workout = そのワークアウトを消去できませんでした

journal.window.body.title.couldn.t.move.that.to.the = ゴミ箱へ移動できませんでした

journal.window.body.title.couldn.t.recover.that.workout = そのワークアウトを復元できませんでした

journal.window.body.title.delete.this.workout = このワークアウトを削除しますか？

journal.window.body.title.erase.this.workout.now = このワークアウトを今すぐ消去しますか？

journal.window.body.title.moved.to.the.trash = ゴミ箱へ移動しました

journal.window.body.title.workout.erased.from.your.journal = ワークアウトをジャーナルから消去しました

journal.window.body.title.workout.recovered = ワークアウトを復元しました

journal.window.body.title.your.journal.didn.t.answer = ジャーナルから応答がありませんでした

journal.window.body.visible.text.nothing.for.this.day = この日のデータはありません。

journal.window.body.visible.text.part.of.this.day.couldn.t = この日の一部を読み取れませんでした。

journal.window.body.visible.text.strava = · Strava

journal.window.body.visible.text.strava.variant2 = Strava

journal.window.body.window.explanation.your.body.brought.into.your.journal = からだのデータをジャーナルにまとめます。

journal.window.body.window.state.text.loading.body.data = からだのデータを読み込んでいます…

journal.window.body.window.state.text.loading.body.day = この日のからだのデータを読み込んでいます…

journal.window.body.workout.copy.again.importing.a.strava.download.again.brings = Stravaのダウンロードデータをもう一度インポートすると、このワークアウトが戻ります。非表示にした日は、もう一度インポートしても非表示のままです。

journal.window.body.workout.copy.back.back = 戻る

journal.window.body.workout.copy.cancel.cancel = キャンセル

journal.window.body.workout.copy.erase.now.erase.now = 今すぐ消去

journal.window.body.workout.copy.move.to.trash.move.to.trash = ゴミ箱へ移動

journal.window.body.workout.copy.open.trash.open.trash = ゴミ箱を開く

journal.window.body.workout.copy.reach.it.leaves.your.journal.now.and = 今すぐジャーナルからなくなり、復元できません。

journal.window.body.workout.copy.reach.it.leaves.your.journal.now.and.variant2 = 今すぐジャーナルからゴミ箱へ移動し、その後消去されます。それまでは復元できます。

journal.window.body.workout.copy.recover.recover = 復元

journal.window.body.workout.copy.stays.activities.summaries.and.entities.made.from = ジャーナル内のほかの場所でこのワークアウトから作られたアクティビティ、要約、エンティティは消去されず、言及が残る場合があります。

journal.window.body.workout.copy.stays.activities.summaries.and.entities.made.from.variant2 = ジャーナル内のほかの場所でこのワークアウトから作られたアクティビティ、要約、エンティティはそのままで、言及が残る場合があります。

journal.window.body.workout.delete.name = { $workout_name }を削除

journal.window.body.workout.strava.additional.count = { $quantity ->
   *[other] Stravaのその他の項目 · { $count }件
}

journal.window.body.workout.strava.figures = Stravaの数値: { $figures }

journal.window.body.workout.trash.recovers.until.when = { $when ->
    [today] 復元しない限り、今日消去されます。
    [tomorrow] 復元しない限り、明日消去されます。
   *[date] 復元しない限り、{ $erase_day }に消去されます。
}

journal.window.import.accessible.label.notebook = ノートブック

journal.window.import.accessible.name.choose.file.to.upload = アップロードするファイルを選択

journal.window.import.accessible.name.close = 閉じる

journal.window.import.accessible.name.filter.by.month = 月で絞り込む

journal.window.import.answer.yes = はい

journal.window.import.apple.export.too.large = このエクスポートは、このページでアップロードできる上限の4.3 { $slot1 }を超えています。代わりに次を実行してください: { $slot2 }

journal.window.import.apple.words.cancel.cancel = キャンセル

journal.window.import.apple.words.keeps.running.this.keeps.running.if.you.close = このページを閉じても処理は続きます。履歴が長い場合は1時間以上かかることがあります。

journal.window.import.apple.words.reading.reading.your.export = エクスポートを読み取っています…

journal.window.import.body.facet.apple.ask.make.body = ワークアウト、睡眠、そのほかのからだのデータ用に「からだのデータ」分野を作成しますか？

journal.window.import.body.facet.apple.ask.named = ワークアウト、睡眠、そのほかのからだのデータを、{ $facet_name }と名付けた分野に分類しますか？

journal.window.import.body.facet.apple.ask.unmute = からだのデータの分野は一時停止中です。ワークアウト、睡眠、そのほかのからだのデータのためにオンに戻しますか？

journal.window.import.body.facet.apple.files.named = このエクスポート内のすべてを、アクティビティ画面にすでに一覧表示されているものも含めて{ $facet_name }に分類します。移動しうる最大件数はプレビューに表示されます。

journal.window.import.body.facet.apple.no.means = 「いいえ」を選ぶと、新しいワークアウトと睡眠はアクティビティ画面に一覧表示されず、一部の分野に制限されたエージェントからも見えません。検索とからだのデータ画面には引き続き表示されます。

journal.window.import.body.facet.apple.none.hint = このインポートの新しいワークアウトと睡眠はアクティビティ画面に一覧表示されず、一部の分野に制限されたエージェントからも見えません。検索とからだのデータ画面には引き続き表示されます。

journal.window.import.body.facet.shared.answer.failed = 回答を保存できませんでした。もう一度お試しください。

journal.window.import.body.facet.shared.ask.make.body = ワークアウト用に「からだのデータ」分野を作成しますか？

journal.window.import.body.facet.shared.ask.named = ワークアウトを、{ $facet_name }と名付けた分野に分類しますか？

journal.window.import.body.facet.shared.ask.unmute = からだのデータの分野は一時停止中です。ワークアウトのためにオンに戻しますか？

journal.window.import.body.facet.shared.files.named = このダウンロード内のすべてのワークアウトを、アクティビティ画面にすでに一覧表示されているものも含めて{ $facet_name }に分類します。移動する件数はプレビューに表示されます。

journal.window.import.body.facet.shared.heading = 分野

journal.window.import.body.facet.shared.no = いいえ

journal.window.import.body.facet.shared.no.means = 「いいえ」を選ぶと、新しいワークアウトはアクティビティ画面に一覧表示されず、そこから人やものは追加されません。一部の分野に制限されたエージェントからも見えません。検索とからだのデータ画面には引き続き表示されます。

journal.window.import.body.facet.shared.none.hint = このインポートの新しいワークアウトはアクティビティ画面に一覧表示されず、そこから人やものは追加されません。一部の分野に制限されたエージェントからも見えません。検索とからだのデータ画面には引き続き表示されます。

journal.window.import.body.facet.shared.none.option = 分野なし

journal.window.import.body.facet.shared.offer.changed = 分野の質問が表示されたあとで内容が変わったため、回答は保存されませんでした。現在の状態がカードに表示されています。

journal.window.import.body.facet.shared.this.import = このインポートの分野

journal.window.import.body.facet.shared.unanswered = 先に分野の質問に回答してから、もう一度プレビューしてください。

journal.window.import.body.facet.shared.yes = はい

journal.window.import.body.history.busy = { $reason }{ $slot1 }終了後にエクスポートをもう一度インポートしてください。

journal.window.import.body.history.carried = 途中で停止しました。{ $slot1 }{ $time }のインポートで続行されました。

journal.window.import.body.history.carried.running = 途中で停止しました。{ $slot1 }{ $time }のインポート（現在実行中）で続行されています。

journal.window.import.body.history.followed.done = { $slot1 }{ $slot2 }途中で停止しました。その後、{ $time }のインポートが実行されました。

journal.window.import.body.history.followed.running = { $slot1 }{ $slot2 }途中で停止しました。{ $time }のインポートが現在実行中です。

journal.window.import.body.history.partly.saved.many = { $slot1 }ジャーナルの{ $count }か所で保存が完了しませんでした。どの{ $slot2 }のエクスポートでも、もう一度インポートすると再試行されます。

journal.window.import.body.history.partly.saved.one = ジャーナルの1か所で保存が完了しませんでした。どの{ $slot1 }のエクスポートでも、もう一度インポートすると再試行されます。

journal.window.import.body.history.partly.saved.unknown = ジャーナルの一部で保存が完了しませんでした。どの{ $slot1 }のエクスポートでも、もう一度インポートすると再試行されます。

journal.window.import.body.history.stopped.default = 途中で停止しました。完了するにはエクスポートをもう一度インポートしてください。

journal.window.import.body.history.time.label = { $slot1 }{ $month }{ $day }日{ $slot2 }{ $clock }

journal.window.import.body.label.didnt.start = 未開始

journal.window.import.body.label.failed = 取り込めませんでした

journal.window.import.body.label.partly.saved = 一部保存済み

journal.window.import.body.label.saved = 保存済み

journal.window.import.body.label.stopped = 停止済み

journal.window.import.body.phase.words.place.sorting.what.it.read = 読み取った内容を整理中

journal.window.import.body.phase.words.repair.checking.what.an.earlier.import.left = 以前のインポートの残りを確認中

journal.window.import.body.phase.words.retry.trying.again.what.didn.t.save = 保存できなかったものを再試行中

journal.window.import.body.phase.words.scan.reading.your.export = エクスポートを読み取り中

journal.window.import.body.phase.words.write.saving = 保存中

journal.window.import.body.status.reason.busy = 別の{ $slot1 }インポートが実行中だったため、これは開始されませんでした。

journal.window.import.body.status.reason.disk.full = 完了する前に、ジャーナルを実行しているコンピューターのディスクがいっぱいになりました。

journal.window.import.body.status.reason.export.incomplete = このエクスポートは不完全に見えるため、何も保存されませんでした。{ $slot1 }からもう一度エクスポートして、新しいコピーをインポートしてください。

journal.window.import.body.status.reason.export.too.large = このエクスポートは展開すると68.7 { $slot1 }を超えます。1回のインポートで読み取れる上限を超えています。

journal.window.import.body.status.reason.export.unreadable = このエクスポートを読み取れませんでした。{ $slot1 }からもう一度エクスポートして、新しいコピーをインポートしてください。

journal.window.import.body.status.reason.facet = 選んだ分野が一時停止中かなくなっているため、何も取り込まれませんでした。

journal.window.import.body.status.reason.go.ahead = 了承がなかったため、何も取り込まれませんでした。

journal.window.import.body.status.reason.no.room = ジャーナルを実行しているコンピューターに、開始するための空き容量がなかったため、何も取り込まれませんでした。空き容量を確保してから、もう一度エクスポートをインポートしてください。

journal.window.import.body.status.reason.not.started = 開始されなかったため、何も取り込まれませんでした。

journal.window.import.body.status.reason.not.this.import = このインポートにはそのエクスポートが含まれていないため、何も取り込まれませんでした。

journal.window.import.body.status.reason.other = 完了する前に停止しました。

journal.window.import.body.status.reason.permission = ジャーナルにエクスポートを開く許可がありませんでした。

journal.window.import.body.status.reason.preview.again = プレビュー後に分野、タイムゾーン、またはエクスポートが変更されたため、何も取り込まれませんでした。{ $slot1 }カードから、エクスポートをもう一度インポートしてください。

journal.window.import.body.status.reason.whole.export = { $slot1 }のインポートは常にエクスポート全体を読み取るため、何も取り込まれませんでした。

journal.window.import.body.status.reason.windows.not.saving = ジャーナルに保存できない箇所が続きすぎたため、停止しました。

journal.window.import.body.status.stop.disk = { $reason }{ $slot1 }空き容量を確保してから、もう一度エクスポートをインポートしてください。

journal.window.import.body.status.stop.resume = { $reason }{ $slot1 }完了するにはエクスポートをもう一度インポートしてください。

journal.window.import.body.status.upload.limit.mac = このエクスポートは、このページでアップロードできる上限の4.3 { $slot1 }を超えています。代わりにjournalアプリのjournalメニューで「管理者のターミナルを開く」を選び、次を実行してください: { $slot2 }

journal.window.import.body.status.upload.limit.other = このエクスポートは、このページでアップロードできる上限の4.3 { $slot1 }を超えています。代わりに、ジャーナルを実行しているコンピューターのターミナルで次を実行してください: { $slot2 }

journal.window.import.bulk.keep.file = このファイルのコピーを残す

journal.window.import.bulk.keep.zip = { $slot1 }全体のコピーを残す

journal.window.import.bulk.paused = 過去の日付の処理は一時停止中です。再開するまで待機します。

journal.window.import.bulk.thoughts.zero = 思考0回

journal.window.import.button.label.check.status = 状態を確認

journal.window.import.button.label.choose.folder = フォルダを選択

journal.window.import.button.label.next = 次へ

journal.window.import.button.label.prev = 前へ

journal.window.import.button.label.preview.import = インポートをプレビュー

journal.window.import.button.label.validate = 検証

journal.window.import.catalog.empty = 「{ $query }」に一致するインポート機能はありません。

journal.window.import.catalog.facets.aria = カテゴリでインポート機能を絞り込む

journal.window.import.catalog.heading = アプリやエクスポートからインポート

journal.window.import.catalog.reset = すべてのインポート機能を表示

journal.window.import.catalog.search.aria = インポート機能を検索

journal.window.import.catalog.search.clear = 検索をクリア

journal.window.import.catalog.search.placeholder = アプリや形式を検索…

journal.window.import.column.heading.entries = 項目

journal.window.import.column.heading.file = ファイル

journal.window.import.column.heading.imported.at = インポート日時

journal.window.import.column.heading.imported.to = インポート先

journal.window.import.column.heading.source = ソース

journal.window.import.column.heading.status = 状態

journal.window.import.consent.import.removal.erasenow.erase.now = 今すぐ消去

journal.window.import.consent.import.removal.found.detected.entities.drop.it.too.and = 検出されたエンティティからも参照が外れ、そこからの声のサンプルは知っている声から外れます。手入れ中のエンティティは残り、ジャーナルがエンティティについて書いた内容に言及が残る場合があります。

journal.window.import.consent.import.removal.found.detected.entities.drop.it.too.and.variant2 = 検出されたエンティティからも参照が外れ、そこからの声のサンプルは知っている声から外れます。手入れ中のエンティティは消去されず、ジャーナルがエンティティについて書いた内容に言及が残る場合があります。

journal.window.import.consent.import.removal.foundmany.detected.entities.drop.them.too.and = 検出されたエンティティからも参照が外れ、そこからの声のサンプルは知っている声から外れます。手入れ中のエンティティは残り、ジャーナルがエンティティについて書いた内容に言及が残る場合があります。

journal.window.import.consent.import.removal.foundmany.detected.entities.drop.them.too.and.variant2 = 検出されたエンティティからも参照が外れ、そこからの声のサンプルは知っている声から外れます。手入れ中のエンティティは消去されず、ジャーナルがエンティティについて書いた内容に言及が残る場合があります。

journal.window.import.consent.import.removal.lead.this.erases.the.import.s.own = これにより、このインポートの次のものが消去されます:

journal.window.import.consent.import.removal.lead.this.moves.the.import.s.own = これにより、このインポートの次のものが移動されます:

journal.window.import.consent.import.removal.movetotrash.move.to.trash = ゴミ箱へ移動

journal.window.import.consent.import.removal.ownmany.this.erases.each.import.s.own = これにより、各インポートの区間、残していた元のファイル、インポート履歴の行が消去されます。

journal.window.import.consent.import.removal.ownmany.this.moves.each.import.s.own = これにより、各インポートの区間、残していた元のファイル、インポート履歴の行がゴミ箱へ移動されます。

journal.window.import.consent.import.removal.reach.it.leaves.your.journal.now.and = 今すぐジャーナルからなくなり、復元できません。

journal.window.import.consent.import.removal.reach.it.leaves.your.journal.now.and.variant2 = 今すぐジャーナルからゴミ箱へ移動し、その後消去されます。それまでは復元できます。

journal.window.import.consent.import.removal.reachmany.they.leave.your.journal.now.and = 今すぐジャーナルからなくなり、復元できません。

journal.window.import.consent.import.removal.reachmany.they.leave.your.journal.now.and.variant2 = 今すぐジャーナルからゴミ箱へ移動し、その後消去されます。それまではそれぞれ復元できます。

journal.window.import.consent.import.removal.sharedset.some.of.what.they.brought.in = ジャーナル内の以前のインポートが先に取り込んでいたため、取り込んだ内容の一部が残る場合があります。残ったものはそのインポートと一緒に扱われます。

journal.window.import.consent.import.removal.sharedset.some.of.what.they.brought.in.variant2 = ジャーナル内の以前のインポートが先に取り込んでいたため、取り込んだ内容の一部は消去されず残る場合があります。残ったものはそのインポートと一緒に扱われます。

journal.window.import.consent.import.removal.sharedunknown.some.of.what.it.brought.in = ジャーナル内の以前のインポートが先に取り込んでいたため、取り込んだ内容の一部が残る場合があります。残ったものはそのインポートと一緒に扱われます。

journal.window.import.consent.import.removal.sharedunknown.some.of.what.it.brought.in.variant2 = ジャーナル内の以前のインポートが先に取り込んでいたため、取り込んだ内容の一部は消去されず残る場合があります。残ったものはそのインポートと一緒に扱われます。

journal.window.import.consent.import.removal.stays.activities.made.from.it.drop.it = このインポートから作られたアクティビティからは、すぐに参照が外れ、対象の日と週のまとめの文章は検索から除外されます。その後、ジャーナルが、選んだ思考を使って、残ったデータからまとめの文章を書き直します。

journal.window.import.consent.import.removal.staysbody.activities.summaries.and.entities.made.from = ジャーナル内のほかの場所でこのインポートから作られたアクティビティ、要約、エンティティは消去されず、言及が残る場合があります。

journal.window.import.consent.import.removal.staysbody.activities.summaries.and.entities.made.from.variant2 = ジャーナル内のほかの場所でこのインポートから作られたアクティビティ、要約、エンティティはそのままで、言及が残る場合があります。

journal.window.import.consent.import.removal.staysbodymany.activities.summaries.and.entities.made.from = ジャーナル内のほかの場所でこれらのインポートから作られたアクティビティ、要約、エンティティは消去されず、言及が残る場合があります。

journal.window.import.consent.import.removal.staysbodymany.activities.summaries.and.entities.made.from.variant2 = ジャーナル内のほかの場所でこれらのインポートから作られたアクティビティ、要約、エンティティはそのままで、言及が残る場合があります。

journal.window.import.consent.import.removal.staysmany.activities.made.from.them.drop.them = これらのインポートから作られたアクティビティからは、すぐに参照が外れ、対象の日と週のまとめの文章は検索から除外されます。その後、ジャーナルが、選んだ思考を使って、残ったデータからまとめの文章を書き直します。

journal.window.import.consent.import.removal.title.delete.this.import = このインポートを削除しますか？

journal.window.import.consent.import.removal.title.erase.this.import.now = このインポートを今すぐ消去しますか？

journal.window.import.consent.import.removal.tooknothing.everything.it.brought.in.stays.and = ジャーナル内の以前のインポートが先に取り込んでいたため、取り込んだ内容はすべて消去されず残ります。これらはそのインポートと一緒に扱われます。

journal.window.import.consent.import.removal.tooknothing.everything.it.brought.in.stays.because = ジャーナル内の以前のインポートが先に取り込んでいたため、取り込んだ内容はすべて残ります。これらはそのインポートと一緒に扱われます。

journal.window.import.consent.removal.again.apple.health.erase = Apple Healthのエクスポートには全履歴が含まれているため、もう一度インポートすると、ここで消去したものが戻ります。

journal.window.import.consent.removal.again.apple.health.move = Apple Healthのエクスポートには全履歴が含まれているため、もう一度インポートすると、ここで削除したものが戻ります。

journal.window.import.consent.removal.again.oura.erase = 通常のOuraの同期では、ここで消去したものは入りません。対象の日を指定して同期すると戻ります。

journal.window.import.consent.removal.again.oura.move = 通常のOuraの同期では、ここで削除したものは入りません。対象の日を指定して同期すると戻ります。

journal.window.import.consent.removal.again.strava.erase = Stravaのダウンロードデータをもう一度インポートすると、ここで消去したワークアウトが戻ります。

journal.window.import.consent.removal.again.strava.move = Stravaのダウンロードデータをもう一度インポートすると、ここで削除したワークアウトが戻ります。

journal.window.import.consent.removal.multiple.erase = { $quantity ->
   *[other] { $import_count }件のインポートを今すぐ消去しますか？
}

journal.window.import.consent.removal.multiple.move = { $quantity ->
   *[other] { $import_count }件のインポートを削除しますか？
}

journal.window.import.consent.removal.never.started.many = これらのインポートは開始されなかったため、ジャーナルには何も入っていません。

journal.window.import.consent.removal.never.started.one = このインポートは開始されなかったため、ジャーナルには何も入っていません。

journal.window.import.consent.removal.never.started.own.erase = 各インポートが残していた元のファイルと、インポート履歴の行が消去されます。

journal.window.import.consent.removal.never.started.own.move = 各インポートが残していた元のファイルと、インポート履歴の行がゴミ箱へ移動されます。

journal.window.import.consent.removal.storage.total = 合計サイズ: { $storage }

journal.window.import.content.fallback.activity.numbered = アクティビティ{ $number }

journal.window.import.content.fallback.audio = 音声のインポート

journal.window.import.content.fallback.conversation.numbered = 会話{ $number }

journal.window.import.content.fallback.conversation.segment = 会話の区間

journal.window.import.content.fallback.event.untitled = 無題の予定

journal.window.import.content.fallback.image = 画像のインポート

journal.window.import.content.fallback.note = メモ

journal.window.import.content.month.heading.count = { $quantity ->
   *[other] { $year }年{ $month }、{ $count }件
}

journal.window.import.content.speaker.assistant = アシスタント

journal.window.import.content.speaker.human = 人間

journal.window.import.content.speaker.unknown = 不明

journal.window.import.content.speaker.you = 自分

journal.window.import.content.type.audio = 音声

journal.window.import.content.type.conversation = チャット

journal.window.import.content.type.document = 書類

journal.window.import.content.type.event = 予定

journal.window.import.content.type.highlight.group = ハイライト

journal.window.import.content.type.image = 画像

journal.window.import.content.type.note = メモ

journal.window.import.content.type.pdf = PDF

journal.window.import.day.one.conflicts = 競合するバージョンがある項目

journal.window.import.day.one.damaged = 読み取れなかった添付ファイル

journal.window.import.day.one.files = この{ $slot2 }内のファイルを読み取れませんでした。{ $slot1 }から新しくエクスポートして試してください。

journal.window.import.day.one.future = 今日より後の日付の項目

journal.window.import.day.one.identity = { $slot1 }のIDがない項目

journal.window.import.day.one.invalid = このエクスポート内の項目を読み取れませんでした。{ $slot1 }から新しくエクスポートして試してください。

journal.window.import.day.one.matched = すでにジャーナルにある項目

journal.window.import.day.one.missing = エクスポートに含まれていない添付ファイル

journal.window.import.day.one.removed = 以前外した項目

journal.window.import.day.one.saved = { $slot1 }の項目を保存した場所を特定できませんでした。

journal.window.import.day.one.size = このエクスポートは大きすぎて読み取れません。もっと小さい{ $slot1 }エクスポートをお試しください。

journal.window.import.day.one.unlinked = 対応する項目がないファイル

journal.window.import.day.one.unplaced = 使える日付がない項目

journal.window.import.day.one.unsupported = ジャーナルが読み取れない形式の添付ファイル

journal.window.import.day.one.verify = このエクスポート内の添付ファイルを検証できませんでした。

journal.window.import.day.one.version = ジャーナルは形式バージョン1.0の{ $slot1 } { $slot2 }エクスポートを読み取れます。

journal.window.import.daylio.added = { $count ->
   *[other] 項目{ $count }件を追加しました。
}

journal.window.import.daylio.choice.add = { $sample }を別の項目として追加

journal.window.import.daylio.choice.edit = { $sample }をこのDaylioの項目で更新

journal.window.import.daylio.choice.include = { $sample }を取り込む

journal.window.import.daylio.choice.keep = { $sample }についてはジャーナルにすでにある項目を残す

journal.window.import.daylio.choice.keep.on = この項目を{ $when }のまま残す

journal.window.import.daylio.choice.move.to = この項目を{ $when }に移動

journal.window.import.daylio.choice.omit = { $sample }を除外する

journal.window.import.daylio.choice.replace = { $sample }をこのプレビューに表示された時刻に移動します。

journal.window.import.daylio.conflict = 対象の日が変更されました。何も書き込まれませんでした。

journal.window.import.daylio.days = { $count ->
   *[other] { $count }日分。
}

journal.window.import.daylio.edited = { $count ->
   *[other] 項目{ $count }件を更新しました。
}

journal.window.import.daylio.fold.ask = { $when }は2回ありました。どちらのことですか？

journal.window.import.daylio.fold.earlier = 早いほう

journal.window.import.daylio.fold.later = 遅いほう

journal.window.import.daylio.interrupted = 完了前にインポートが停止しました。ファイルは残っているため、再試行できます。

journal.window.import.daylio.kept = 元のファイルはジャーナルに残ります。

journal.window.import.daylio.moved = { $count ->
   *[other] 項目{ $count }件を移動しました。
}

journal.window.import.daylio.page = ページ

journal.window.import.daylio.review.add = { $count ->
   *[other] 追加する項目{ $count }件。
}

journal.window.import.daylio.review.move = { $count ->
   *[other] 移動する項目{ $count }件。
}

journal.window.import.daylio.review.omit = { $count ->
   *[other] 除外する項目{ $count }件。
}

journal.window.import.daylio.review.update = { $count ->
   *[other] 更新する項目{ $count }件。
}

journal.window.import.daylio.row.date = 項目{ $record }の日付を読み取れませんでした。

journal.window.import.daylio.row.fields = 項目{ $record }はCSVヘッダーと列数が異なります。

journal.window.import.daylio.row.gap = 選んだタイムゾーンでは、項目{ $record }の時刻は夏時間の切り替わりで存在しません。

journal.window.import.daylio.row.time = 項目{ $record }の時刻を読み取れませんでした。

journal.window.import.daylio.selection = インポートの選択のいずれかが利用できなくなりました。選択を確認してから、もう一度お試しください。

journal.window.import.daylio.skipped = { $count ->
   *[other] 項目{ $count }件を除外しました。
}

journal.window.import.daylio.stale = このプレビューは現在のジャーナルと一致しなくなりました。インポートをもう一度確認してください。

journal.window.import.daylio.unchanged = 新しい項目は追加されませんでした。

journal.window.import.daylio.zone = タイムゾーン

journal.window.import.daylio.zone.unknown = タイムゾーン{ $zone }は認識できません。

journal.window.import.detail.audio.gap.part = 録音の{ $start }～{ $end }

journal.window.import.detail.audio.gap.recording = { $recorded }の録音の{ $start }～{ $end }

journal.window.import.detail.audio.gap.said = { $quantity ->
   *[other] { $count }件の録音の一部を読み取れなかったため、ジャーナルに入っていません。残りの部分は入っています。
}

journal.window.import.detail.audio.gap.step.app = 元のファイルがまだ{ $app }にある場合は、そこで再生して抜けている部分を確認してください。ジャーナルは再試行しません。

journal.window.import.detail.audio.gap.step.file = 元のファイルが手元に残っている場合は、再生して抜けている部分を確認してください。ジャーナルは再試行しません。

journal.window.import.detail.content.attendees = { $quantity ->
   *[other] 出席者{ $count }人
}

journal.window.import.detail.content.duration.minutes = { $minutes }分

journal.window.import.detail.content.highlights = { $quantity ->
   *[other] ハイライト{ $count }件
}

journal.window.import.detail.content.messages = { $quantity ->
   *[other] メッセージ{ $count }件
}

journal.window.import.detail.content.summary.count = { $quantity ->
   *[other] { $source_name }、{ $count }件
}

journal.window.import.detail.count.entities = { $quantity ->
   *[other] エンティティ{ $count }件
}

journal.window.import.detail.count.entries = { $quantity ->
   *[other] 項目{ $count }件
}

journal.window.import.detail.count.files = { $quantity ->
   *[other] ファイル{ $count }個
}

journal.window.import.detail.details.label = 詳細

journal.window.import.detail.duration.completed.day = { $quantity ->
   *[other] { $count }日間で完了
}

journal.window.import.detail.duration.completed.hour = { $quantity ->
   *[other] { $count }時間で完了
}

journal.window.import.detail.duration.completed.minute = { $quantity ->
   *[other] { $count }分で完了
}

journal.window.import.detail.duration.completed.short = 1分未満で完了

journal.window.import.detail.duration.elapsed.day = { $quantity ->
   *[other] { $count }日間
}

journal.window.import.detail.duration.elapsed.hour = { $quantity ->
   *[other] { $count }時間
}

journal.window.import.detail.duration.elapsed.minute = { $quantity ->
   *[other] { $count }分
}

journal.window.import.detail.duration.elapsed.short = 1分未満

journal.window.import.detail.failed.lead.detect = このインポートはファイルの確認中に失敗しました。

journal.window.import.detail.failed.lead.execution = このインポートはファイルの処理中に失敗しました。

journal.window.import.detail.failed.lead.generic = このインポートは処理中に失敗しました。

journal.window.import.detail.failed.lead.publication = このインポートはジャーナルへの保存中に失敗しました。

journal.window.import.detail.failed.lead.timeout = このインポートは完了前にタイムアウトしました。

journal.window.import.detail.heading.timestamp = インポート: { $date } · { $clock_time }

journal.window.import.detail.merge.body.days.hidden = { $quantity ->
   *[other] アーカイブでからだのデータ{ $count }日分が非表示になっていたため、このジャーナルでも非表示になっています。
}

journal.window.import.detail.merge.choices.hidden = アーカイブで非表示にした場所または名前は、ここでも非表示になっています。

journal.window.import.detail.merge.clock.hours = { $quantity ->
   *[other] { $source }の{ $count }時間分は、正しい時刻に表示されない可能性があります。このジャーナルが{ $source }用に保持しているものとは異なるタイムゾーンで保存されていました。
}

journal.window.import.detail.merge.clock.under.hour = { $source }の1時間未満の分は、正しい時刻に表示されない可能性があります。このジャーナルが{ $source }用に保持しているものとは異なるタイムゾーンで保存されていました。

journal.window.import.detail.merge.copied = { $quantity ->
   *[other] { $count }件をコピー
}

journal.window.import.detail.merge.entities.created = { $quantity ->
   *[other] { $count }件を作成
}

journal.window.import.detail.merge.entities.merged = { $quantity ->
   *[other] { $count }件を統合
}

journal.window.import.detail.merge.errored = { $quantity ->
   *[other] { $count }件でエラー
}

journal.window.import.detail.merge.facets.created = { $quantity ->
   *[other] { $count }個を作成
}

journal.window.import.detail.merge.facets.merged = { $quantity ->
   *[other] { $count }個を統合
}

journal.window.import.detail.merge.imports.copied = { $quantity ->
   *[other] { $count }件をコピー
}

journal.window.import.detail.merge.imports.skipped = { $quantity ->
   *[other] { $count }件をスキップ
}

journal.window.import.detail.merge.links.left.out = { $quantity ->
   *[other] エンティティの関連付け{ $count }件を除外
}

journal.window.import.detail.merge.owner.collision = このジャーナルの所有者は{ $journal_owner }で、インポートしたジャーナルには{ $archive_owner }が所有者として記されています。このジャーナルの所有者は変更されていません。もう一人は、通常のエンティティとして取り込まれました。

journal.window.import.detail.merge.owner.collision.staged = このジャーナルの所有者は{ $journal_owner }で、インポートしたジャーナルには{ $archive_owner }が所有者として記されています。このジャーナルの所有者は変更されていません。もう一人の情報は追加せず、保留にしました。

journal.window.import.detail.merge.skipped = { $quantity ->
   *[other] { $count }件をスキップ
}

journal.window.import.detail.merge.staged = { $quantity ->
   *[other] { $count }件は追加せず保留
}

journal.window.import.detail.merge.staged.omitted = { $quantity ->
   *[other] ほかに{ $count }件を保留
}

journal.window.import.detail.outcome.next.check.before.reimport = もう一度インポートする前に、このファイルの内容がすでにジャーナルに入っていないか確認してください。

journal.window.import.detail.outcome.next.detect = ファイルが正常に開けて対応形式であることを確認し、もう一度インポートを試してください。

journal.window.import.detail.outcome.next.execution = ファイルが正常に開けて対応形式であることを確認し、もう一度インポートする前にジャーナルを確認してください。

journal.window.import.detail.outcome.next.failed.generic = ファイルとジャーナルを確認してから、もう一度インポートを試してください。

journal.window.import.detail.outcome.next.interrupted = このインポートの実行中にジャーナルが再起動した可能性があります。もう一度インポートする前に、このファイルの内容がすでにジャーナルに入っていないか確認してください。

journal.window.import.detail.outcome.next.publication.failed = ジャーナルに空き容量があるか、またこのファイルの内容がすでに入っていないかを確認してから、もう一度インポートしてください。

journal.window.import.detail.outcome.next.reload.or.check = このページを再読み込みするか、このファイルの内容がすでにジャーナルに入っていないか確認してください。

journal.window.import.detail.outcome.next.timeout = 再試行する前に、このファイルの内容がすでにジャーナルに入っていないか確認してください。

journal.window.import.detail.preview.other.units = { $count } { $unit }

journal.window.import.detail.preview.pages.unavailable = { $quantity ->
   *[other] { $count }ページを抽出できませんでした
}

journal.window.import.detail.preview.recordings = { $recording_quantity ->
   *[other] { $day_quantity ->
       *[other] 区間{ $recordings }個（{ $days }日分）
    }
}

journal.window.import.detail.provenance.importer = { $source_type }用のインポート機能

journal.window.import.detail.provenance.processed = 処理完了: { $finished_at }

journal.window.import.detail.unavailable.lead.storage = このインポートの保存状態を確認できませんでした。

journal.window.import.detail.unconfirmed.lead.finalization = このインポートの完了を確認できませんでした。

journal.window.import.detail.unconfirmed.lead.interrupted = このインポートは完了前に中断されました。

journal.window.import.detail.unconfirmed.lead.publication = このインポートの保存完了を確認できませんでした。

journal.window.import.detail.unconfirmed.lead.timeout = このインポートは完了を確認できる前にタイムアウトしました。

journal.window.import.drop.already.imported = すでにジャーナルにあります。

journal.window.import.drop.analyzing = { $filename }を確認しています…

journal.window.import.drop.aria = インポートするファイルをドロップ

journal.window.import.drop.choose = ファイルを選択…

journal.window.import.drop.clear = 閉じる

journal.window.import.drop.confirm.cta = 詳細を確認

journal.window.import.drop.continue.cta = { $source }で続ける

journal.window.import.drop.error.generic = このファイルを読み取れませんでした。もう一度お試しください。

journal.window.import.drop.fallback = { $source } · { $filename }

journal.window.import.drop.heading = ここにファイルをドロップ

journal.window.import.drop.open.existing = 既存のインポートを開く

journal.window.import.drop.override.error = インポート機能を切り替えられませんでした。もう一度お試しください。

journal.window.import.drop.override.label = インポート機能が違いますか？

journal.window.import.drop.override.saving = インポート機能を切り替えています…

journal.window.import.drop.paste = テキストを貼り付け

journal.window.import.drop.recognized = { $source }を検出 · { $filename }

journal.window.import.drop.review.cta = インポート前に確認

journal.window.import.drop.subtitle = Day One、Google Takeout、ChatGPT、PDF、音声、画像に対応。ジャーナルが種類を判別します。

journal.window.import.drop.sync.prompt.ics.body = iphone、ipad、またはandroidのsolstoneアプリからカレンダーの予定を継続して取り込むか、このファイルを1回だけインポートできます。

journal.window.import.drop.sync.prompt.ics.heading = カレンダーの予定を継続して取り込みますか、それともこのファイルを1回だけインポートしますか？

journal.window.import.drop.sync.prompt.ics.once = このファイルを1回だけインポート

journal.window.import.drop.sync.prompt.ics.sync = ソース画面でカレンダーを見る

journal.window.import.field.label.context = コンテキスト

journal.window.import.field.label.date = 日付

journal.window.import.field.label.keep.originals = 元のファイルを残す

journal.window.import.field.label.manifest.filename = マニフェストのファイル名

journal.window.import.field.label.source = ソース

journal.window.import.field.label.time.zone.in.recording.filenames = 録音ファイル名のタイムゾーン

journal.window.import.field.placeholder.e.g.paste.from.notes.app = 例: メモアプリから貼り付け

journal.window.import.field.placeholder.e.g.rae.lunch.with.joe = 例: rae、joeとランチ

journal.window.import.field.placeholder.e.g.weekly.planning = 例: 週次の計画

journal.window.import.field.placeholder.paste.text.here = ここにテキストを貼り付け…

journal.window.import.field.placeholder.search.items = 項目を検索…

journal.window.import.guide.apple.health.line1 = { $slot1 }のエクスポートを取得

journal.window.import.guide.apple.health.line11 = インポートの前に

journal.window.import.guide.apple.health.line13 = このインポートは、ワークアウト、睡眠、マインドフル時間、心拍数などの測定値、歩数や距離などの1日の合計、食事や症状などの入力された項目を読み取ります。エクスポート内のそれ以外は除外され、スキップしたほかの種類の項目は要約に名前が記載されます。これらのデータはジャーナルフォルダに保管されるため、そのフォルダをコピーした先にも一緒に含まれ、暗号化バックアップを使っている場合はそちらにも含まれます。エクスポートファイル自体はインポート後に残りません。

journal.window.import.guide.apple.health.line15 = 同じエクスポートをもう一度インポートすると、削除したものだけが戻ります。新しいエクスポートでは新しい内容も追加されます。からだのデータ画面で非表示にした日は、非表示のままです。

journal.window.import.guide.apple.health.line3.v2 = iphoneで**ヘルスケア**アプリを開きます

journal.window.import.guide.apple.health.line4.v2 = **概要**をタップし、右上の写真またはイニシャルをタップします

journal.window.import.guide.apple.health.line5.v2 = **すべてのヘルスケアデータを書き出す**をタップし、次に**書き出す**をタップします。履歴が長い場合は時間がかかることがあるため、完了するまでアプリを開いたままにします

journal.window.import.guide.apple.health.line6 = { $slot1 }をアップロード元のデバイスに送ります。macへの{ $slot2 }でも、「ファイル」に保存して移す方法でも構いません

journal.window.import.guide.apple.health.line7 = ここにアップロードします

journal.window.import.guide.apple.health.line9 = エクスポートがほぼ一瞬で終わりファイルが極端に小さい場合は、うまくいっていません。もう一度エクスポートしてください。

journal.window.import.guide.apple.journal.line1 = { $slot1 }のエクスポートを取得

journal.window.import.guide.apple.journal.line11 = 同じエクスポートをもう一度インポートすると、すでにある項目、写真、録音はスキップされます。新しいエクスポートでは変更点と新しい項目が追加されます。エクスポートファイル自体はインポート後に残りません。

journal.window.import.guide.apple.journal.line3.v2 = iphoneまたはipadで**設定**を開き、**アプリ**、**ジャーナル**、**すべてのジャーナルエントリーを書き出す**の順にタップして、{ $slot1 }フォルダを**ファイル**に保存します。

journal.window.import.guide.apple.journal.line4.v2 = macで**ジャーナル**を開き、**ファイル > 書き出す**を選択して{ $slot1 }フォルダを保存します。

journal.window.import.guide.apple.journal.line5 = { $slot1 }フォルダを.zipに圧縮してここにアップロードするか、iphone、ipad、またはmacのsolstoneアプリからフォルダごとインポートします。

journal.window.import.guide.apple.journal.line7 = インポートの前に

journal.window.import.guide.apple.journal.line9 = このインポートは、項目、プロンプト、気分、場所、ワークアウトカード、写真、音声録音を読み取ります。音声録音はバックグラウンドで文字起こしされます。HEIC写真も含めるには、iphone、ipad、またはmacのsolstoneアプリからフォルダごとインポートしてください。アプリがJPEGに変換してからジャーナルに入れます。.zipを直接アップロードするとHEIC写真はスキップされ、除外された枚数が表示されます。

journal.window.import.guide.chatgpt.line1 = { $slot1 }の履歴をエクスポート

journal.window.import.guide.chatgpt.line3 = [{ $slot1 }]({ $slot2 })を開きます

journal.window.import.guide.chatgpt.line4 = 左下のプロフィールアイコンをクリックします

journal.window.import.guide.chatgpt.line5 = { $slot1 }を選択します

journal.window.import.guide.chatgpt.line6 = { $slot1 }に進みます

journal.window.import.guide.chatgpt.line7 = { $slot1 }をクリックします

journal.window.import.guide.chatgpt.line8 = ダウンロードリンク付きのメールが届きます。数分かかることがあります

journal.window.import.guide.chatgpt.line9 = メールから{ $slot1 }ファイルをダウンロードします

journal.window.import.guide.claude.line1 = { $slot1 }の履歴をエクスポート

journal.window.import.guide.claude.line3 = [{ $slot1 }]({ $slot2 })を開きます

journal.window.import.guide.claude.line4 = 左下のプロフィールアイコンをクリックします

journal.window.import.guide.claude.line5 = { $slot1 }を選択します

journal.window.import.guide.claude.line6 = サイドバーで{ $slot1 }を選択し、{ $slot2 }セクションまでスクロールします

journal.window.import.guide.claude.line7 = { $slot1 }をクリックします

journal.window.import.guide.claude.line8 = ダウンロードリンク付きのメールが届きます

journal.window.import.guide.claude.line9 = メールから{ $slot1 }ファイルをダウンロードします

journal.window.import.guide.day.one.copy = 元のファイルを残すと、選んだ期間外の項目を含め、{ $slot1 }全体が保存されます。

journal.window.import.guide.day.one.export = { $slot1 }でジャーナルを{ $slot2 }としてエクスポートし、取り込みたいメディアを含めてください。エクスポートはZIPのままにしておきます。

journal.window.import.guide.day.one.review = ジャーナルが{ $slot1 }を確認したら、期間を選んでインポートで変更される日数を確認してください。

journal.window.import.guide.daylio.export = { $slot1 }で{ $slot2 }、次に{ $slot3 }を開き、{ $slot4 }を選びます。

journal.window.import.guide.daylio.media = 写真とボイスメモは{ $slot1 }に残ります。{ $slot2 }には項目がテキストとして含まれます。

journal.window.import.guide.daylio.share = ファイルをsolstoneアプリに共有するか、ここで選択してください。

journal.window.import.guide.daylio.title = { $slot1 }のエクスポートを取得

journal.window.import.guide.facebook.download = ファイルの準備ができると{ $slot1 }から通知が届きます。リンクは期限切れになるため、早めにダウンロードしてください。

journal.window.import.guide.facebook.encrypted = エンドツーエンドで暗号化された{ $slot1 }のチャットは別のダウンロードになります。このインポートではその{ $slot2 }を取り込めません。

journal.window.import.guide.facebook.format = 形式は{ $slot1 }、期間は全期間を選びます。初期設定が別になっていることがあります。

journal.window.import.guide.facebook.left = ジャーナルは投稿とアルバムの写真、および選択した場合はチャット内の写真の小さなコピーを保管します。このインポートでは動画、{ $slot1 }の音声メッセージ、元のサイズの写真は取り込みません。

journal.window.import.guide.facebook.open = { $slot1 }で設定を開き、情報をエクスポートする項目を探してください。エクスポート先はデバイスを選びます。

journal.window.import.guide.facebook.several = { $slot1 }が複数ある場合は、投稿またはチャットが入ったものから始めてください。写真と動画だけのものは、インポートを開始する前にそちらへ追加できます。

journal.window.import.guide.facebook.sign.in = ジャーナルはインポート後に{ $slot1 }を残しません。ダウンロードしたファイルには保存された{ $slot2 }のサインイン情報が含まれていることがあるため、終わったら削除してください。

journal.window.import.guide.gemini.line1 = { $slot1 }の履歴をエクスポート

journal.window.import.guide.gemini.line10 = 準備ができたら{ $slot1 }ファイルをダウンロードします

journal.window.import.guide.gemini.line3 = [{ $slot1 }]({ $slot2 })を開きます

journal.window.import.guide.gemini.line4 = { $slot1 }をクリックします

journal.window.import.guide.gemini.line5 = 下にスクロールして{ $slot1 }のみを選択します

journal.window.import.guide.gemini.line6 = { $slot1 }をクリックし、{ $slot2 }以外の選択をすべて解除します

journal.window.import.guide.gemini.line7 = { $slot1 }をクリックし、下にスクロールして{ $slot2 }をクリックします

journal.window.import.guide.gemini.line8 = { $slot1 }、ファイル形式{ $slot2 }、希望するサイズを選択します

journal.window.import.guide.gemini.line9 = { $slot1 }をクリックします。履歴の長さによって数分から数時間かかります

journal.window.import.guide.ics.line1 = { $slot1 }

journal.window.import.guide.ics.line10 = サイドバーでエクスポートしたいカレンダーを選択します

journal.window.import.guide.ics.line11 = { $slot1 }に進みます

journal.window.import.guide.ics.line12 = { $slot1 }ファイルを保存します

journal.window.import.guide.ics.line13 = ここにアップロードします

journal.window.import.guide.ics.line15 = { $slot1 }

journal.window.import.guide.ics.line17 = [{ $slot1 } Calendar]({ $slot2 })を開きます

journal.window.import.guide.ics.line18 = { $slot1 }に進みます

journal.window.import.guide.ics.line19 = { $slot1 }を選択します

journal.window.import.guide.ics.line20 = { $slot1 }の下でカレンダーを選択し、{ $slot2 }を選びます

journal.window.import.guide.ics.line21 = { $slot1 }リンクをクリックしてダウンロードします

journal.window.import.guide.ics.line22 = ここに{ $slot1 }ファイルをアップロードします

journal.window.import.guide.ics.line3 = [{ $slot1 }設定]({ $slot2 })を開きます

journal.window.import.guide.ics.line4 = { $slot1 }をクリックします。各カレンダーの{ $slot3 }ファイルが入った{ $slot2 }ファイルがダウンロードされます

journal.window.import.guide.ics.line5 = ここに{ $slot1 }ファイルをアップロードします

journal.window.import.guide.ics.line7 = { $slot1 }

journal.window.import.guide.ics.line9 = Macで{ $slot1 }アプリを開きます

journal.window.import.guide.journal.archive.line1 = ジャーナルの移行

journal.window.import.guide.journal.archive.line3 = 移行したいジャーナルで、インポート画面を開きます。

journal.window.import.guide.journal.archive.line4 = { $slot1 }を選び、{ $slot2 }を選択します。

journal.window.import.guide.journal.archive.line5 = ダウンロードした{ $slot1 }をこのジャーナルに持ってきます。

journal.window.import.guide.journal.archive.line6 = ここに{ $slot1 }をアップロードし、{ $slot2 }で含まれる日を確認してから、{ $slot3 }を選択して統合します。

journal.window.import.guide.journal.archive.line8 = もう一方のジャーナルが別のコンピューターにある場合は、先にそのジャーナルのインポート画面から{ $slot1 }をダウンロードし、ここにアップロードします。

journal.window.import.guide.journal.archive.v2.heading = ほかのジャーナルのエクスポートを統合

journal.window.import.guide.journal.archive.v2.intro = 統合すると、このジャーナルに内容が追加されます。統合で、このジャーナルを以前の状態に戻すことはできません。

journal.window.import.guide.journal.archive.v2.note = この.zipファイルはジャーナルの内容を読める形のコピーです。統合が終わったら、ダウンロードフォルダから削除してください。

journal.window.import.guide.journal.archive.v2.step1 = もう一方のジャーナルでエクスポートを開き、完全な.zipコピーを作成します。

journal.window.import.guide.journal.archive.v2.step2 = その.zipファイルをこのコンピューターに移し、下からアップロードします。

journal.window.import.guide.journal.archive.v2.step3 = プレビューして中身を確認してから、このジャーナルへの統合を確定します。

journal.window.import.guide.linkedin.also = このインポートでは記事、推薦、プロフィール、自分がメッセージを書いたチャットも取り込みます。

journal.window.import.guide.linkedin.choose = 大きい方のデータアーカイブを選んでリクエストします。小さい方では投稿、コメント、リアクションが含まれません。

journal.window.import.guide.linkedin.discard = ジャーナルはインポート後に{ $slot1 }を残しません。ダウンロードしたファイルにはメッセージとアカウント情報が残っていることがあるため、終わったら削除してください。

journal.window.import.guide.linkedin.download = そのメールが届いたら早めに{ $slot1 }をダウンロードしてください。リンクは72時間後に使えなくなります。

journal.window.import.guide.linkedin.left = 写真、動画、メッセージで送られたファイルは取り込みません。

journal.window.import.guide.linkedin.open = コンピューターで{ $slot1 }のデータプライバシー設定を開き、データのコピーを取得する項目を探してください。

journal.window.import.guide.linkedin.wait = { $slot1 }から数分以内に1通目、最大2日後に2通目のメールが届く場合があります。すべてが含まれている2通目を待ってください。

journal.window.import.guide.mem.also = 各メモは、{ $slot1 }で作成した日に、コレクション名と一緒に入ります。写真も同じ日に入ります。会議の文字起こしは、メモ内にあるか、メモからリンクされたテキストファイルにある場合に取り込みます。

journal.window.import.guide.mem.choose = 「{ $slot1 }」を選んでエクスポートを開始します。

journal.window.import.guide.mem.discard = ジャーナルはインポート後に{ $slot1 }のコピーを削除します。ダウンロードしたものは保管してください。{ $slot2 }は2027年1月15日に終了し、それ以降は再エクスポートできません。

journal.window.import.guide.mem.download = 準備ができたら{ $slot1 }をダウンロードし、そのまま取り込みます。展開しないでください。

journal.window.import.guide.mem.left = 録音、PDF、その他のファイルはまだ取り込めません。録音を残すには、音声録音を選んで2つ目のエクスポートを作成し、その{ $slot1 }を保管してください。

journal.window.import.guide.mem.open = コンピューターで{ $slot1 }の設定を開き、「{ $slot2 }」、次に「{ $slot3 }」を選択します。

journal.window.import.guide.step.number = 手順{ $step_number }

journal.window.import.guide.strava.line1 = { $slot1 }のダウンロードデータを取得

journal.window.import.guide.strava.line10 = 写真なども含まれるため、ダウンロードファイルが大きくなることがあります。このインポートが開くのは、中にあるワークアウトの一覧（{ $slot1 }）だけです。それ以外をアップロードしたくない場合は、展開してそのファイルだけをアップロードしてください。

journal.window.import.guide.strava.line12 = インポートの前に

journal.window.import.guide.strava.line14 = これらのワークアウトはジャーナルフォルダに保管されるため、そのフォルダをコピーした先にも一緒に含まれ、暗号化バックアップを使っている場合はそちらにも含まれます。{ $slot1 }のダウンロードファイル自体はインポート後に残りません。

journal.window.import.guide.strava.line3 = コンピューターでstrava.comにサインインします。{ $slot1 }でダウンロードできるのはウェブサイトのみで、アプリにはありません

journal.window.import.guide.strava.line4 = 右上の名前にカーソルを合わせ、{ $slot1 }を選択します

journal.window.import.guide.strava.line5 = { $slot1 }を選び、{ $slot3 }の下にある{ $slot2 }を選択します

journal.window.import.guide.strava.line6 = { $slot1 }を選択します

journal.window.import.guide.strava.line7 = { $slot1 }からメールでリンクが届きます。数時間かかることがあります。{ $slot2 }ファイルをダウンロードします

journal.window.import.guide.strava.line8 = ここにアップロードします

journal.window.import.handoff.busy = アプリでまだファイルを追加しています。少ししてから、もう一度お試しください。

journal.window.import.handoff.cancelled = ファイルが選ばれていません

journal.window.import.handoff.date = 日付を選んでください。空欄のままにすると、ジャーナルが自動で選びます。

journal.window.import.handoff.delivered = { $name }がジャーナルに届きました

journal.window.import.handoff.device = { $device }から

journal.window.import.handoff.health.expiry = 待機中のコピーがジャーナルから削除される前に、1時間以内にこのエクスポートを確認してください。

journal.window.import.handoff.health.review = Apple Healthのインポートを確認

journal.window.import.handoff.health.unavailable = このエクスポートを開けませんでした。確認するにはもう一度選んでください。

journal.window.import.handoff.notebook = ノートブック名（任意）

journal.window.import.handoff.origin.android = android用solstoneアプリから

journal.window.import.handoff.origin.browser = ブラウザから

journal.window.import.handoff.origin.cli = コマンドラインから

journal.window.import.handoff.origin.desktop = コンピューターから

journal.window.import.handoff.origin.ios = iphoneとipad用solstoneアプリから

journal.window.import.handoff.origin.linux = linux用solstoneアプリから

journal.window.import.handoff.origin.macos = mac用solstoneアプリから

journal.window.import.handoff.origin.mobile = モバイルデバイスから

journal.window.import.handoff.origin.windows = windows用solstoneアプリから

journal.window.import.handoff.refused = アプリはこのファイルを追加できませんでした。もう一度お試しください。

journal.window.import.handoff.sending = { $name }を送信しています

journal.window.import.handoff.waiting = { $name }の送信待ち

journal.window.import.history.archive.left.out = { $quantity ->
   *[other] { $count }件を除外
}

journal.window.import.history.archive.processing = { $quantity ->
   *[other] { $count }件が処理待ち
}

journal.window.import.history.archive.rejected = { $quantity ->
   *[other] { $count }件が拒否済み
}

journal.window.import.history.archive.remaining = { $quantity ->
   *[other] 保存待ちが{ $count }件
}

journal.window.import.history.archive.saved = { $quantity ->
   *[other] { $count }件を保存済み
}

journal.window.import.history.archive.unavailable = { $quantity ->
   *[other] { $count }件が利用不可
}

journal.window.import.history.count.entries.unknown = { $import_quantity ->
   *[other] インポート{ $imports }件、項目数は利用できません。
}

journal.window.import.history.count.imports = { $import_quantity ->
   *[other] インポート{ $imports }件
}

journal.window.import.history.count.summary = { $import_quantity ->
   *[other] { $entry_quantity ->
       *[other] インポート{ $imports }件、項目{ $entries }件。
    }
}

journal.window.import.history.label.added = 追加日

journal.window.import.history.load.more.count = { $total_quantity ->
   *[other] { $shown_quantity ->
       *[other] さらに表示（{ $total_count }件中{ $shown_count }件を表示中）
    }
}

journal.window.import.history.stalled.import = 止まっています: 10分間更新がありません。インポートID: { $import_id }。

journal.window.import.import.delete.copy.back.back = 戻る

journal.window.import.import.delete.copy.bodyunknown.the.body.data.it.brought.in = 取り込んだからだのデータ

journal.window.import.import.delete.copy.busy.this.is.already.being.moved.or = すでに移動または消去の処理中です。1分後に再読み込みして確認してください。

journal.window.import.import.delete.copy.cancel.cancel = キャンセル

journal.window.import.import.delete.copy.delete.delete = 削除

journal.window.import.import.delete.copy.done.done = 完了

journal.window.import.import.delete.copy.eraseimporting.this.wasn.t.erased.because.it = まだインポート中のため消去されませんでした。完了したら、もう一度お試しください。

journal.window.import.import.delete.copy.eraseother.this.wasn.t.erased.try.again = 消去されませんでした。もう一度お試しください。

journal.window.import.import.delete.copy.hideday.a.day.you.hide.on.the = からだのデータ画面で非表示にした日は、再インポートまたは再同期をしても非表示のままです。

journal.window.import.import.delete.copy.importing.this.wasn.t.moved.because.it = まだインポート中のため移動されませんでした。完了したら、もう一度お試しください。

journal.window.import.import.delete.copy.message.it.may.already.be.back.in = すでにジャーナルに戻っている可能性があります。再読み込みして確認してください。

journal.window.import.import.delete.copy.message.it.may.already.be.erased.reload = すでに消去されている可能性があります。再読み込みして確認してください。

journal.window.import.import.delete.copy.message.it.may.already.be.in.the = すでにゴミ箱に入っている可能性があります。再読み込みして確認してください。

journal.window.import.import.delete.copy.message.it.s.back.in.your.journal = ジャーナルに戻りました。

journal.window.import.import.delete.copy.message.it.s.in.the.trash.you = ゴミ箱にあります。そこから再試行できます。

journal.window.import.import.delete.copy.message.it.s.still.in.the.trash = まだゴミ箱にあります。そこから再試行できます。

journal.window.import.import.delete.copy.message.it.s.still.in.your.journal = まだジャーナルにあります。

journal.window.import.import.delete.copy.message.they.may.already.be.back.in = すでにジャーナルに戻っている可能性があります。再読み込みして確認してください。

journal.window.import.import.delete.copy.message.they.may.already.be.erased.reload = すでに消去されている可能性があります。再読み込みして確認してください。

journal.window.import.import.delete.copy.message.they.may.already.be.in.the = すでにゴミ箱に入っている可能性があります。再読み込みして確認してください。

journal.window.import.import.delete.copy.message.they.re.back.in.your.journal = ジャーナルに戻りました。

journal.window.import.import.delete.copy.message.they.re.still.in.the.trash = まだゴミ箱にあります。そこから再試行できます。

journal.window.import.import.delete.copy.oneunknown.any.of.its.segments.waiting.in = このインポートの区間のうち、個別にゴミ箱に入っていたものも一緒に消去されます。

journal.window.import.import.delete.copy.opentrash.open.trash = ゴミ箱を開く

journal.window.import.import.delete.copy.originals.go.many = これらのインポートの区間の元のメディアのうち、ゴミ箱にあるものも一緒に消去されます。

journal.window.import.import.delete.copy.originals.go.one = このインポートの区間の元のメディアのうち、ゴミ箱にあるものも一緒に消去されます。

journal.window.import.import.delete.copy.originals.stay.many = これらのインポートの区間から出た破損した元のファイルは、消去日までゴミ箱に残ります。インポートを消去すると、これらの元のファイルは復元できません。

journal.window.import.import.delete.copy.originals.stay.one = このインポートの区間から出た破損した元のファイルは、消去日までゴミ箱に残ります。インポートを消去すると、これらの元のファイルは復元できません。

journal.window.import.import.delete.copy.originalunknown.any.original.file.it.kept = 残していた元のファイル

journal.window.import.import.delete.copy.other.this.wasn.t.moved.try.again = 移動されませんでした。もう一度お試しください。

journal.window.import.import.delete.copy.recover.recover = 復元

journal.window.import.import.delete.copy.row.its.row.in.your.import.history = インポート履歴の行

journal.window.import.import.delete.copy.segmentsunknown.the.segments.it.brought.in = 取り込んだ区間

journal.window.import.import.delete.copy.select.select = 選択

journal.window.import.import.delete.copy.selectall.select.all = すべてを選択

journal.window.import.import.delete.copy.shared.note = このインポートの{ $day }{ $time }の項目について、ジャーナル内の情報が破損しているため、削除せずに残してあります。別のインポートと共有されているその項目が、唯一残っているコピーである可能性があります。記憶画面でその項目を削除してから、もう一度お試しください。

journal.window.import.import.delete.copy.title.couldn.t.erase.those = 消去できませんでした

journal.window.import.import.delete.copy.title.couldn.t.move.that.to.the = ゴミ箱へ移動できませんでした

journal.window.import.import.delete.copy.title.couldn.t.move.those.to.the = ゴミ箱へ移動できませんでした

journal.window.import.import.delete.copy.title.couldn.t.recover.those = 復元できませんでした

journal.window.import.import.delete.copy.title.moved.to.the.trash = ゴミ箱へ移動しました

journal.window.import.import.delete.copy.title.your.journal.didn.t.answer = ジャーナルから応答がありませんでした

journal.window.import.import.delete.copy.waits.erase = インポートまたは別の削除がまだ実行中のため消去されませんでした。完了したら、もう一度お試しください。

journal.window.import.import.delete.copy.waits.move = インポートまたは別の削除がまだ実行中のため移動されませんでした。完了したら、もう一度お試しください。

journal.window.import.import.delete.copy.workoutsunknown.the.workouts.it.brought.in = 取り込んだワークアウト

journal.window.import.import.source.names.audio.archive.audio.archive = 音声のコレクション

journal.window.import.import.source.names.audio.audio.folder = 音声フォルダ

journal.window.import.import.source.names.document.document = 書類

journal.window.import.import.source.names.ics.calendar = カレンダー

journal.window.import.import.source.names.image.image = 画像

journal.window.import.import.source.names.journal.archive.journal = ジャーナル

journal.window.import.import.source.names.quick.quick.import = クイックインポート

journal.window.import.import.source.names.recording.meeting.audio = 会議の音声

journal.window.import.import.source.names.text.text = テキスト

journal.window.import.import.view.choose.the.time.zone.in.the = 録音ファイル名のタイムゾーンを選ぶか、マニフェストのファイル名を入力してください。

journal.window.import.import.view.could.not.read.the.archive.size = コレクションのサイズを読み取れませんでした

journal.window.import.import.view.could.not.read.the.import.size = インポートのサイズを読み取れませんでした

journal.window.import.import.view.import.failed = インポートできませんでした

journal.window.import.import.view.import.status.unavailable = インポートの状態を確認できません

journal.window.import.import.view.import.unconfirmed = インポート未確認

journal.window.import.import.view.nothing.new = 新しい項目はありません

journal.window.import.import.view.path.not.found = パスが見つかりません

journal.window.import.import.view.please.enter.the.path.to.your = フォルダのパスを入力してください。

journal.window.import.import.view.please.select.a.file.to.import = インポートするファイルを選択してください。

journal.window.import.import.view.recordings.saved = インポートを保存しました

journal.window.import.import.view.recordings.saved.processing.continues = 録音を保存しました。処理を続けています

journal.window.import.import.view.validation.failed = 検証に失敗しました

journal.window.import.journal.archive.confirm.action = ジャーナルに統合

journal.window.import.journal.archive.confirm.body.days = { $days_quantity ->
   *[other] { $days }日分、人、分野、インポートをこのジャーナルに追加します。この統合は元に戻せず、1件のインポートとして外すこともできません。このジャーナルの設定、接続、バックアップはそのままです。
}

journal.window.import.journal.archive.confirm.body.generic = 日ごとのデータ、人、分野、インポートをこのジャーナルに追加します。この統合は元に戻せず、1件のインポートとして外すこともできません。このジャーナルの設定、接続、バックアップはそのままです。

journal.window.import.journal.archive.confirm.cancel = 別々のままにする

journal.window.import.journal.archive.confirm.title = このエクスポートをジャーナルに統合しますか？

journal.window.import.journal.archive.start.merge = 統合を開始

journal.window.import.keep.description = Google TakeoutのエクスポートからGoogle Keepのメモ、チェックリスト、添付ファイル、Bloggerのブログを取り込みます

journal.window.import.keep.guide = Google TakeoutでKeep、Blogger、またはその両方を選び、ZIPとしてエクスポートします。そのZIPをここで選ぶと、取り込む内容を確認できます。Keepのメモについては、添付ファイルのコピーを残すかどうかも選べます。

journal.window.import.keep.name = Google Takeout

journal.window.import.keep.pick = Google TakeoutのZIPを選択

journal.window.import.label.source.obsidian = { $slot1 }

journal.window.import.label.source.oura = { $slot1 }

journal.window.import.label.source.plaud = { $slot1 }

journal.window.import.leave.file.question = 選んだファイルはインポートされていません。今ここを離れると、もう一度選ぶ必要があります。このまま離れますか？

journal.window.import.link.label.back.to.imports = ← インポートに戻る

journal.window.import.link.label.back.to.sources = ← ソースに戻る

journal.window.import.link.label.browse.by.kind = 種類別に閲覧

journal.window.import.link.label.browse.what.was.imported = インポートした内容を見る →

journal.window.import.link.label.choose.a.source = ソースを選ぶ →

journal.window.import.link.label.download.this.journal = このジャーナルをダウンロード

journal.window.import.link.label.import.another.source = 別のソースをインポート

journal.window.import.link.label.open.export = エクスポートを開く

journal.window.import.link.label.see.it.in.the.body.app = からだのデータ画面で見る →

journal.window.import.link.label.see.when.your.devices.last.added.something = デバイスから最後にデータを追加した日時を見る →

journal.window.import.link.label.view.import.details = インポートの詳細を表示

journal.window.import.link.label.view.imported.content = インポートした内容を表示

journal.window.import.option.label.all.months = すべての月

journal.window.import.option.label.all.sources = すべてのソース

journal.window.import.option.label.choose.a.time.zone = タイムゾーンを選択

journal.window.import.owner.desc.import.from.any.source.above = 上のいずれかのソースからインポートできます。

journal.window.import.owner.heading.couldn.t.load.your.import.history = インポート履歴を読み込めませんでした

journal.window.import.owner.heading.no.imports.match.this.filter = この条件に一致するインポートはありません

journal.window.import.owner.heading.no.imports.yet = まだインポートはありません

journal.window.import.owner.message.check.your.import.history.before.trying = もう一度試す前に、インポート履歴を確認してください。

journal.window.import.owner.title.upload.interrupted = アップロードが中断されました

journal.window.import.ox.detail.add.zip.adding = その{ $slot1 }の写真を追加しています…

journal.window.import.ox.detail.add.zip.button = 別の{ $slot1 }を追加

journal.window.import.ox.detail.add.zip.done = 写真の{ $slot1 }をこのインポートに追加しました。

journal.window.import.ox.detail.add.zip.hint = { $slot2 }は1回のエクスポートを複数の{ $slot1 }に分けることがあります。写真と動画だけのものは、インポートを開始する前にここで追加してください。

journal.window.import.ox.detail.back.to.imports = インポートに戻る

journal.window.import.ox.detail.checking = { $name }の中身を確認しています…

journal.window.import.ox.detail.context.hint = 後から見つけやすくするための短いメモ

journal.window.import.ox.detail.context.label = コンテキスト（任意）

journal.window.import.ox.detail.discard.body = 未開始のファイルをジャーナルから削除します。まだ何もインポートされていません。

journal.window.import.ox.detail.discard.button = 待機中のコピーを破棄

journal.window.import.ox.detail.discard.cancel = キャンセル

journal.window.import.ox.detail.discard.confirm = 破棄

journal.window.import.ox.detail.discard.title = この待機中のコピーを破棄しますか？

journal.window.import.ox.detail.expired.badge = 期限切れ

journal.window.import.ox.detail.expired.body = この待機中のコピーは、開始されないまま1時間経ったため削除されました。

journal.window.import.ox.detail.expired.recovery = solstoneアプリから追加した場合は、アプリでインポートを開いて再送信するか、インポート一覧に戻ってファイルを選び直してください。

journal.window.import.ox.detail.expiry.note = 開始せずに離れると、1時間後に待機中のコピーはジャーナルから削除されます。

journal.window.import.ox.detail.facet.label = どの分野に入れますか？

journal.window.import.ox.detail.found.heading = 見つかった内容

journal.window.import.ox.detail.keep.originals.hint = このインポートと、今後の同じ種類のインポートに適用されます。オフにすると、アップロードしたコピーは読み取り後にジャーナルから削除されます。以前のインポートはそのまま残ります。

journal.window.import.ox.detail.no.facet = 分野なし

journal.window.import.ox.detail.nothing.new = このファイルに取り込む新しい内容はありません。

journal.window.import.ox.detail.space.available = 約{ $need }必要 · ジャーナルの保存先の空き容量は{ $free }

journal.window.import.ox.detail.space.insufficient = ジャーナルの保存先に、これを取り込むための十分な空き容量がありません。空き容量を確保してから、もう一度お試しください。

journal.window.import.ox.detail.try.preview.again = もう一度プレビュー

journal.window.import.ox.discard.already.started = インポートはすでに開始または処理済みです

journal.window.import.ox.discard.import.active = インポートは現在実行中です

journal.window.import.ox.discard.import.locked = インポートはロック中です

journal.window.import.ox.discard.journal.busy = ジャーナルは処理中です

journal.window.import.ox.discard.metadata.unverified = インポートのメタデータを検証できません

journal.window.import.ox.discard.not.waiting = インポートは開始待ちではなくなっています

journal.window.import.ox.history.review.link = 確認して開始

journal.window.import.ox.status.ready.to.review = 確認できます

journal.window.import.ox.tray.attention.badge = 要確認

journal.window.import.ox.tray.attention.remove = solstoneアプリでインポートを開き、外してください。

journal.window.import.ox.tray.attention.retryable = solstoneアプリでインポートを開き、再試行するか外してください。

journal.window.import.ox.tray.completed.summary = 完了 · { $summary }

journal.window.import.ox.tray.heading = このデバイスから

journal.window.import.ox.tray.in.journal = ジャーナル内

journal.window.import.ox.tray.in.journal.stage = ジャーナル内 · { $stage }

journal.window.import.ox.tray.review.action = 確認して開始

journal.window.import.ox.tray.review.detail = ジャーナルに保存されました。プレビューして確認すると開始します。

journal.window.import.ox.tray.review.heading = 確認待ち

journal.window.import.ox.tray.sending.device = お使いの{ $device }から送信中…

journal.window.import.ox.tray.sending.generic = ジャーナルに送信しています…

journal.window.import.ox.tray.view.import = インポートを表示

journal.window.import.ox.tray.waiting = solstoneアプリで待機中

journal.window.import.preview.apple.daily.totals = { $quantity ->
   *[other] 1日の合計{ $count }件
}

journal.window.import.preview.apple.daily.totals.label = { $quantity ->
   *[other] 1日の合計
}

journal.window.import.preview.apple.left.out = { $quantity ->
   *[other] ほかに除外された種類が{ $count }件（要約に記載）
}

journal.window.import.preview.apple.logged = { $quantity ->
   *[other] 入力された項目{ $count }件
}

journal.window.import.preview.apple.logged.label = { $quantity ->
   *[other] 入力された項目
}

journal.window.import.preview.apple.mindful = { $quantity ->
   *[other] マインドフルネスセッション{ $count }件
}

journal.window.import.preview.apple.mindful.label = { $quantity ->
   *[other] マインドフルネスセッション
}

journal.window.import.preview.apple.move.listed = { $quantity ->
   *[other] 「はい」を選ぶと、アクティビティ画面にすでに一覧表示されている項目のうち最大{ $count }件がこのインポートの分野に移動することがあります
}

journal.window.import.preview.apple.nights = { $quantity ->
   *[other] 睡眠ステージからまとめた睡眠{ $count }晩分
}

journal.window.import.preview.apple.nights.label = { $quantity ->
   *[other] 睡眠ステージからまとめた夜
}

journal.window.import.preview.apple.readings = { $quantity ->
   *[other] 測定値{ $count }件
}

journal.window.import.preview.apple.readings.label = { $quantity ->
   *[other] 測定値
}

journal.window.import.preview.apple.workouts = { $quantity ->
   *[other] ワークアウト{ $count }件
}

journal.window.import.preview.apple.workouts.label = { $quantity ->
   *[other] ワークアウト
}

journal.window.import.preview.archive.days = { $quantity ->
   *[other] { $count }日分
}

journal.window.import.preview.archive.left.out = { $quantity ->
   *[other] { $count }件を除外
}

journal.window.import.preview.archive.recording.bytes = { $quantity ->
   *[other] 録音データ{ $count }バイト
}

journal.window.import.preview.archive.saved = { $quantity ->
   *[other] 保存済みの音声パート{ $count }件
}

journal.window.import.preview.archive.source.files = { $quantity ->
   *[other] 元のファイル{ $count }個
}

journal.window.import.preview.date.range = { $first_date }～{ $last_date }

journal.window.import.preview.skipped = { $quantity ->
   *[other] { $count }件をスキップ
}

journal.window.import.preview.storage.available = 約{ $needed }の空き容量が必要で、現在の空き容量は{ $free }です

journal.window.import.preview.workouts.move.listed = { $quantity ->
   *[other] アクティビティ画面にすでに一覧表示されている{ $sources }のワークアウト{ $count }件が、このインポートの分野に移動します
}

journal.window.import.progress.archive.left.out = { $quantity ->
   *[other] { $count }件を除外
}

journal.window.import.progress.archive.processed = { $quantity ->
   *[other] { $count }件を処理済み
}

journal.window.import.progress.archive.processing = { $quantity ->
   *[other] { $count }件が処理待ち
}

journal.window.import.progress.archive.remaining = { $quantity ->
   *[other] 保存待ちが{ $count }件
}

journal.window.import.progress.archive.saved = { $quantity ->
   *[other] 音声パート{ $count }件を保存済み
}

journal.window.import.progress.body.days = { $days_total }日中{ $days_done }日目

journal.window.import.progress.completed.pages = { $quantity ->
   *[other] 一部のみ抽出しました（{ $count }ページ利用不可）
}

journal.window.import.progress.completed.time = 所要時間: { $elapsed_time }

journal.window.import.progress.count.entities = { $quantity ->
   *[other] エンティティ{ $count }件
}

journal.window.import.progress.count.entities.found = { $quantity ->
   *[other] エンティティ{ $count }件が見つかりました
}

journal.window.import.progress.count.entries = { $quantity ->
   *[other] 項目{ $count }件
}

journal.window.import.progress.date.end = { $last_date }まで

journal.window.import.progress.date.start = { $first_date }から

journal.window.import.progress.items.ratio = { $total_quantity ->
   *[other] { $processed }/{ $total }件
}

journal.window.import.progress.reading.source = { $source }を読み取っています…

journal.window.import.progress.repeat.document = 別の書類をインポート

journal.window.import.progress.repeat.image = 別の画像をインポート

journal.window.import.progress.stage.saving = 保存中…

journal.window.import.progress.thinking.held = { $quantity ->
   *[other] { $count }個を保留 · { $health_link_start }状態ページで確認{ $health_link_end }
}

journal.window.import.progress.thinking.held.status = { $quantity ->
   *[other] { $count }個を保留 · { $health_link_start }状態ページで確認{ $health_link_end }
}

journal.window.import.progress.thinking.ready = { $total_quantity ->
   *[other] { $total }個中{ $ready }個の区間が検索できます
}

journal.window.import.progress.thinking.unreadable = { $quantity ->
   *[other] { $count }個を確認できませんでした
}

journal.window.import.progress.thinking.waiting = { $quantity ->
   *[other] { $count }個が待機中
}

journal.window.import.progress.time.elapsed = { $elapsed_time }経過

journal.window.import.progress.time.hours.minutes = { $hours }時間{ $minutes }分

journal.window.import.progress.time.minutes.seconds = { $minutes }分{ $seconds }秒

journal.window.import.progress.time.seconds = { $seconds }秒

journal.window.import.progress.time.stage.total = { $stage_time }（合計{ $total_time }）

journal.window.import.removal.date.added = 追加日: { $day }

journal.window.import.removal.date.imported = インポート日: { $day }

journal.window.import.removal.items.body.day = { $day }のからだのデータ

journal.window.import.removal.items.body.span = { $first_day }～{ $last_day }のからだのデータ

journal.window.import.removal.items.originals = { $quantity ->
   *[other] 残していた元のファイル{ $original_count }個
}

journal.window.import.removal.items.segment.day = { $quantity ->
   *[other] { $day }の区間{ $segment_count }個
}

journal.window.import.removal.items.segment.span = { $quantity ->
   *[other] { $first_day }～{ $last_day }の区間{ $segment_count }個
}

journal.window.import.removal.items.workout.day = { $quantity ->
   *[other] { $day }のワークアウト{ $workout_count }件
}

journal.window.import.removal.items.workout.span = { $quantity ->
   *[other] { $first_day }～{ $last_day }のワークアウト{ $workout_count }件
}

journal.window.import.removal.receipt.erase.when.many = { $when ->
    [today] 復元しない限り、今日消去されます。
    [tomorrow] 復元しない限り、明日消去されます。
   *[date] 復元しない限り、{ $erase_day }に消去されます。
}

journal.window.import.removal.receipt.erase.when.one = { $when ->
    [today] 復元しない限り、今日消去されます。
    [tomorrow] 復元しない限り、明日消去されます。
   *[date] 復元しない限り、{ $erase_day }に消去されます。
}

journal.window.import.removal.receipt.erased.import = インポートをジャーナルから消去しました

journal.window.import.removal.receipt.erased.imports = { $quantity ->
   *[other] { $import_count }件のインポートをジャーナルから消去しました
}

journal.window.import.removal.receipt.gone.more = { $quantity ->
   *[other] ほかに{ $no_longer_listed }件は、もう一覧に表示されていません。
}

journal.window.import.removal.receipt.import.erase.failed = そのインポートを消去できませんでした

journal.window.import.removal.receipt.import.recover.failed = そのインポートを復元できませんでした

journal.window.import.removal.receipt.marked = { $quantity ->
   *[other] { $marked_count }件は移動できなかったため、下に印を付けてあります。
}

journal.window.import.removal.receipt.moved.imports = { $quantity ->
   *[other] { $import_count }件のインポートをゴミ箱へ移動しました
}

journal.window.import.removal.receipt.none.erased.note = { $quantity ->
   *[other] 下の一覧またはゴミ箱で探してください。
}

journal.window.import.removal.receipt.none.gone = { $quantity ->
   *[other] ここにはもう表示されていません。
}

journal.window.import.removal.receipt.none.still = { $quantity ->
   *[other] { $still_listed }件はまだジャーナルにあり、下に印を付けてあります。
}

journal.window.import.removal.receipt.others.gone = { $quantity ->
   *[other] ほかの項目はここにはもう表示されていません。
}

journal.window.import.removal.receipt.part.erased.note = { $quantity ->
   *[other] ほかの項目は消去されませんでした。下の一覧またはゴミ箱で探してください。
}

journal.window.import.removal.receipt.part.recovered.note = { $quantity ->
   *[other] ほかの項目はまだゴミ箱にあります。そこから再試行できます。
}

journal.window.import.removal.receipt.partial.erase = { $quantity ->
   *[other] { $completed_quantity ->
       *[other] { $import_count }件中{ $completed_count }件を消去しました
    }
}

journal.window.import.removal.receipt.partial.move = { $quantity ->
   *[other] { $completed_quantity ->
       *[other] { $import_count }件中{ $completed_count }件をゴミ箱へ移動しました
    }
}

journal.window.import.removal.receipt.partial.recover = { $quantity ->
   *[other] { $completed_quantity ->
       *[other] { $import_count }件中{ $completed_count }件を復元しました
    }
}

journal.window.import.removal.receipt.recovered.import = インポートを復元しました

journal.window.import.removal.receipt.recovered.imports = { $quantity ->
   *[other] インポート{ $import_count }件を復元しました
}

journal.window.import.removal.receipt.still = { $quantity ->
   *[other] { $still_listed }件は移動できず、まだジャーナルにあります。下に印を付けてあります。
}

journal.window.import.removal.shared.erase = { $quantity ->
   *[other] { $shared_days }日分については、ジャーナル内の以前のインポートが先に取り込んでいたため、一部のデータは消去されず残ります。残ったデータは、そのインポートと一緒に扱われます。
}

journal.window.import.removal.shared.move = { $quantity ->
   *[other] { $shared_days }日分については、ジャーナル内の以前のインポートが先に取り込んでいたため、一部のデータは残ります。残ったデータは、そのインポートと一緒に扱われます。
}

journal.window.import.removal.waiting.many.imports = { $quantity ->
   *[other] これらのインポートの区間のうち、個別にゴミ箱に入っていた{ $waiting_segments }個も一緒に消去されます。
}

journal.window.import.removal.waiting.one.import = { $quantity ->
   *[other] このインポートの区間のうち、個別にゴミ箱に入っていた{ $waiting_segments }個も一緒に消去されます。
}

journal.window.import.response.apple.insufficient.space = { $slot1 }{ $slot2 }{ $slot3 }{ $slot4 }{ $slot5 }このインポートには約{ $need }の空き容量が必要ですが、システムの報告ではこのディスクの空き容量は{ $free }です。約{ $difference }空けてから開始してください。

journal.window.import.response.apple.journal.heic.skipped = { $quantity ->
   *[other] HEIC写真{ $count }枚を除外しました。HEIC写真も含めるには、iphone、ipad、またはmacのsolstoneアプリからフォルダごとインポートしてください。
}

journal.window.import.response.error.a.required.field.is.missing = 必須の入力欄が未入力です。

journal.window.import.response.error.add.already.there = その{ $slot1 }の写真はすでに追加されています。

journal.window.import.response.error.add.encrypted.chats = その{ $slot1 }は暗号化されたチャットの別ダウンロードのため、まだ取り込めません。

journal.window.import.response.error.add.holds.records = その{ $slot1 }には投稿、チャット、そのほかのアクティビティが含まれているため、別のインポートにする必要があります。その中にこのインポートに対応する写真があっても追加できません。

journal.window.import.response.error.add.no.space = ジャーナルを実行しているコンピューターの空き容量が足りないため、その{ $slot1 }を追加できませんでした。空き容量を確保してから、もう一度追加してください。

journal.window.import.response.error.add.none.wanted = その{ $slot1 }内の写真は、どれも選んだ投稿やチャットに対応していません。

journal.window.import.response.error.add.not.waiting = このインポートは別の場所で開始、破棄、または変更されたため、その{ $slot1 }は追加されませんでした。現在の状態を見るにはインポート一覧に戻ってください。

journal.window.import.response.error.add.several.folders = その{ $slot1 }には複数のダウンロードが含まれているため、何も追加されませんでした。{ $slot2 }から受け取った各{ $slot1 }をそのまま追加してください。

journal.window.import.response.error.add.too.large = その{ $slot1 }を追加すると、このインポートは大きくなりすぎます。ここでより短い期間を選んでその{ $slot1 }をもう一度追加するか、今ある内容だけで開始してください。

journal.window.import.response.error.add.unreadable = その{ $slot1 }、またはその中から必要な写真を読み取れませんでした。もう一度ダウンロードしてから、ここに追加してください。

journal.window.import.response.error.could.not.read.progress = インポートの進行状況を読み取れませんでした

journal.window.import.response.error.one.of.those.values.couldn.t = その値の1つは使えませんでした。

journal.window.import.response.error.something.changed.so.choose.the.source = 内容が変わったため、ソースをもう一度選んでください。

journal.window.import.response.error.that.action.isn.t.available.in = その操作は、現在の状態では利用できません。

journal.window.import.response.error.that.archive.couldn.t.be.previewed = そのコレクションをプレビューできませんでした。

journal.window.import.response.error.that.delete.couldn.t.be.read = その削除要求を読み取れなかったため、何も削除されませんでした。

journal.window.import.response.error.that.file.is.too.large.to = そのファイルは大きすぎて取り込めません。

journal.window.import.response.error.that.file.isn.t.available = そのファイルは利用できません。

journal.window.import.response.error.that.import.couldn.t.be.moved = そのインポートを移動できなかったため、何も削除されませんでした。

journal.window.import.response.error.that.import.couldn.t.be.started = すでに存在するため、そのインポートを開始できませんでした。

journal.window.import.response.error.that.import.isn.t.in.your = そのインポートはジャーナルにありません。

journal.window.import.response.error.that.import.metadata.couldn.t.be = そのインポートのメタデータを更新できませんでした。

journal.window.import.response.error.that.import.metadata.couldn.t.be.variant2 = そのインポートのメタデータを読み取れませんでした。

journal.window.import.response.error.that.imported.content.couldn.t.be = インポートした内容を読み取れませんでした。

journal.window.import.response.error.the.import.could.not.be.prepared = インポートを準備できませんでした。

journal.window.import.response.error.there.are.no.files.to.bring = 取り込むファイルがありません。

journal.window.import.response.error.there.is.nothing.new.in.this = このソースにはインポートする新しい内容がありません。

journal.window.import.response.error.there.s.nothing.to.browse.for = このインポートには閲覧できる内容がありません。

journal.window.import.response.error.this.export.is.over.gb.in = このエクスポートは2 { $slot1 }を超えています。{ $slot2 }でもっと小さく分けて再エクスポートしてください。

journal.window.import.response.error.this.import.can.t.be.deleted = このインポートはここでは削除できません。

journal.window.import.response.error.this.import.has.already.started = このインポートはすでに開始されています。

journal.window.import.response.error.this.import.or.its.source.wasn = このインポートまたはそのソースが見つからなかったため、ソースをもう一度選んでください。

journal.window.import.response.error.this.import.s.source.or.date = このインポートのソースまたは日付が無効です。

journal.window.import.response.error.this.journal.couldn.t.be.exported = このジャーナルをエクスポートできませんでした。

journal.window.import.response.error.this.looks.like.a.strava.download = これは{ $slot1 }のダウンロードデータに見えるため、ジャーナルには残しませんでした。ワークアウトだけが読み取られるよう、{ $slot2 }カードを使ってください。

journal.window.import.response.error.your.journal.can.t.open.heic = ジャーナルは{ $slot1 }や{ $slot2 }の写真を直接開けません。スマートフォンやコンピューターのsolstoneアプリから追加するか、先に{ $slot3 }に変換してください。

journal.window.import.response.error.your.journal.couldn.t.finish.that = 削除を完了できませんでした。再読み込みして確認してください。

journal.window.import.response.error.your.journal.couldn.t.move.that = ゴミ箱へ移動できなかったため、何も削除されませんでした。

journal.window.import.response.error.your.journal.s.background.service.isn = ジャーナルのバックグラウンドサービスが実行されていません。開始してから、もう一度お試しください。

journal.window.import.response.evernote.count.attachment = { $quantity ->
   *[other] 添付ファイル{ $count }件
}

journal.window.import.response.evernote.count.note = { $quantity ->
   *[other] メモ{ $count }件
}

journal.window.import.response.evernote.empty = このエクスポートにメモはありません。

journal.window.import.response.evernote.ended.empty = このエクスポートは途中で終了しました。メモは0件でした。

journal.window.import.response.evernote.finish.already.in.journal = これらのメモはすでにジャーナルにあります。

journal.window.import.response.evernote.finish.attachments = { $quantity ->
   *[other] 添付ファイル{ $count }件も一緒に取り込まれました。
}

journal.window.import.response.evernote.finish.attachments.single.note = { $quantity ->
   *[other] 添付ファイル{ $count }件も一緒に取り込まれました。
}

journal.window.import.response.evernote.finish.brought.in = { $quantity ->
   *[other] メモ{ $count }件を取り込みました。
}

journal.window.import.response.evernote.finish.brought.in.both = { $new_part }{ $changed_part }

journal.window.import.response.evernote.finish.brought.in.changed = { $quantity ->
   *[other] すでにあったメモ{ $count }件の変更を取り込みました。
}

journal.window.import.response.evernote.finish.dated.after.today = { $quantity ->
   *[other] 今日より後の日付のメモ{ $count }件は除外されました。
}

journal.window.import.response.evernote.finish.ended.early = { $quantity ->
   *[other] このエクスポートは途中で終了しました。メモ{ $count }件を取り込みました。
}

journal.window.import.response.evernote.finish.no.date = { $quantity ->
   *[other] 日付のないメモ{ $count }件は除外されました。
}

journal.window.import.response.evernote.notebook = 同じノートブック名のメモは、ひとまとまりになります。

journal.window.import.response.evernote.preview.dated = { $notes }（{ $first }～{ $last }）。{ $attachments }。

journal.window.import.response.evernote.preview.encrypted = { $quantity ->
   *[other] { $count }件のメモに暗号化された部分があり、除外されます。
}

journal.window.import.response.evernote.preview.undated = { $notes }。{ $attachments }。

journal.window.import.response.evernote.type = このファイルは{ $slot1 }のエクスポートではありません。

journal.window.import.response.originals.read = この選択を読み込めませんでした。

journal.window.import.response.originals.unknown.source = 不明なインポートソース

journal.window.import.response.originals.write = この選択を保存できませんでした。もう一度お試しください。

journal.window.import.response.preview.apple.go.ahead = { $slot2 }{ $slot1 }のエクスポートを保存するには了承が必要なため、何も取り込まれませんでした。{ $where }: { $slot3 }{ $slot4 }

journal.window.import.response.preview.apple.other.records = { $slot1 }の項目

journal.window.import.response.preview.archive.other.files = その他のコレクションファイル

journal.window.import.response.preview.embedded.body = { $slot1 }のエクスポートと{ $slot2 }のデータはコンピューター上のジャーナルで取り込むため、何も取り込まれませんでした。

journal.window.import.response.preview.force.day = { $slot1 }{ $slot2 }{ $slot4 }お知らせ: このファイルの日付は{ $fileday }で、以前のインポートでは{ $previous }が使われました。今回の{ $slot3 }インポートでは{ $planned }を使います。既存の区間は移動されません。{ $slot5 }

journal.window.import.response.removal.set.failed = ゴミ箱へ移動できませんでした。

journal.window.import.response.removal.set.held = { $reason }。

journal.window.import.response.removal.set.not.allowed = このインポートはここでは削除できません。

journal.window.import.response.removal.set.unreadable = このインポートの一部を読み取れなかったため、何も削除されませんでした

journal.window.import.scope.audio.video = 音声または動画

journal.window.import.scope.blog.export = ブログのエクスポート

journal.window.import.scope.calendar.file = カレンダーファイル

journal.window.import.scope.desktop.export.zip = エクスポートZIP · コンピューター推奨

journal.window.import.scope.document.file = 書類

journal.window.import.scope.export.csv = エクスポートCSV

journal.window.import.scope.export.zip = エクスポートZIP

journal.window.import.scope.export.zip.csv = エクスポートZIPまたはCSV

journal.window.import.scope.export.zip.json = エクスポートZIPまたはJSON

journal.window.import.scope.image.file = 画像

journal.window.import.scope.local.folder = ローカルフォルダ

journal.window.import.scope.notebook.file = ノートブックファイル

journal.window.import.scope.paste.text = 貼り付けたテキスト

journal.window.import.section.heading.confirm.import.details = インポートの詳細を確認

journal.window.import.section.heading.import.history = インポート履歴

journal.window.import.section.heading.quick.import = クイックインポート

journal.window.import.section.heading.sync.sources = 同期ソース

journal.window.import.selection.additional = { $quantity ->
   *[other] ほか{ $additional_count }件
}

journal.window.import.selection.count = { $quantity ->
   *[other] { $selected_count }件選択中
}

journal.window.import.selection.file.name = { $file_name }を選択

journal.window.import.source.apple.health.description = { $slot1 }のエクスポートからワークアウト、睡眠、測定値をインポート

journal.window.import.source.apple.health.name = { $slot1 }

journal.window.import.source.apple.health.upload.prompt = iphoneのヘルスケアアプリからexport.zipをアップロード

journal.window.import.source.apple.journal.description = { $slot1 }のエクスポートから項目、写真、音声録音を取り込みます

journal.window.import.source.apple.journal.name = { $slot1 }

journal.window.import.source.apple.journal.upload.prompt = iphone、ipad、またはmacから{ $slot1 }をアップロード

journal.window.import.source.apple.notes.name = { $slot1 }

journal.window.import.source.audio.archive.description = { $slot1 }の録音を元の録音日時のまま取り込みます

journal.window.import.source.audio.archive.name = 音声のコレクション

journal.window.import.source.audio.archive.upload.prompt = 録音フォルダのフルパスを貼り付け

journal.window.import.source.blog.description = 以前のブログから投稿とコメントをジャーナルに取り込みます

journal.window.import.source.blog.name = 以前のブログ

journal.window.import.source.blog.upload.prompt = ブログのエクスポートを選択

journal.window.import.source.chatgpt.description = { $slot1 }から会話履歴をインポート

journal.window.import.source.chatgpt.name = { $slot1 }

journal.window.import.source.chatgpt.upload.prompt = { $slot1 }のエクスポート{ $slot2 }ファイルをアップロード

journal.window.import.source.claude.description = { $slot1 }から会話履歴をインポート

journal.window.import.source.claude.name = { $slot1 }

journal.window.import.source.claude.upload.prompt = { $slot1 }のエクスポート{ $slot2 }ファイルをアップロード

journal.window.import.source.day.one.description = { $slot1 }のジャーナルから項目と添付ファイルを取り込みます

journal.window.import.source.day.one.name = { $slot1 }

journal.window.import.source.day.one.upload.prompt = { $slot1 }の{ $slot2 }エクスポートから{ $slot3 }を選択

journal.window.import.source.daylio.choose = { $slot1 }の{ $slot2 }ファイルを選択

journal.window.import.source.daylio.description = { $slot1 }に保存した気分、アクティビティ、メモを取り込みます

journal.window.import.source.daylio.name = { $slot1 }

journal.window.import.source.document.description = { $slot1 }の書類をインポート

journal.window.import.source.document.name = 書類

journal.window.import.source.document.upload.prompt = { $slot1 }ファイルをアップロード

journal.window.import.source.evernote.description = { $slot1 }のエクスポートからメモを取り込みます

journal.window.import.source.evernote.name = { $slot1 }

journal.window.import.source.evernote.upload.prompt = { $slot1 }のエクスポートをアップロード

journal.window.import.source.facebook.description = { $slot1 }のエクスポートから投稿、コメント、予定、チャットを取り込みます

journal.window.import.source.facebook.name = { $slot1 }

journal.window.import.source.facebook.upload.prompt = { $slot1 }エクスポートの{ $slot2 }を選択

journal.window.import.source.gemini.description = Google { $slot1 }からアクティビティ履歴をインポート

journal.window.import.source.gemini.name = { $slot1 }

journal.window.import.source.gemini.upload.prompt = { $slot1 }のエクスポート{ $slot2 }ファイルをアップロード

journal.window.import.source.ics.description = { $slot1 }、{ $slot2 }、または{ $slot3 }から予定をインポート

journal.window.import.source.ics.name = カレンダー

journal.window.import.source.ics.upload.prompt = { $slot1 }ファイルまたは{ $slot2 }エクスポートをアップロード

journal.window.import.source.image.description = 写真やスクリーンショットを追加し、モデルに中身を説明させます

journal.window.import.source.image.name = 画像

journal.window.import.source.image.upload.prompt = 画像（{ $slot1 }、{ $slot2 }、{ $slot3 }、{ $slot4 }）をアップロード

journal.window.import.source.journal.archive.description = 別のジャーナルから完全なエクスポートをインポート

journal.window.import.source.journal.archive.name = ジャーナル

journal.window.import.source.journal.archive.upload.prompt = ジャーナルのエクスポート{ $slot1 }ファイルをアップロード

journal.window.import.source.linkedin.description = { $slot1 }のエクスポートから投稿、コメント、つながり、予定、メッセージを取り込みます

journal.window.import.source.linkedin.name = { $slot1 }

journal.window.import.source.linkedin.upload.prompt = { $slot2 }エクスポートの{ $slot1 }を選択

journal.window.import.source.mem.description = { $slot1 }のエクスポートからメモと写真を取り込みます

journal.window.import.source.mem.name = { $slot1 }

journal.window.import.source.mem.upload.prompt = { $slot2 }エクスポートの{ $slot1 }を選択

journal.window.import.source.quick.description = テキストを貼り付けるか、ファイルをドロップしてクイックインポート

journal.window.import.source.quick.name = クイックインポート

journal.window.import.source.quick.upload.prompt = テキストを貼り付けるか、ファイルをドラッグ＆ドロップ

journal.window.import.source.recording.description = 会議や会話の音声をインポート

journal.window.import.source.recording.name = 会議の音声

journal.window.import.source.recording.upload.prompt = 音声、動画、または画像ファイルをアップロード

journal.window.import.source.strava.description = { $slot1 }のダウンロードデータからワークアウトを取り込みます

journal.window.import.source.strava.name = { $slot1 }

journal.window.import.source.strava.upload.prompt = { $slot1 }のダウンロード{ $slot2 }、またはその中の{ $slot3 }だけをアップロード

journal.window.import.stage.names.audio.segmenting.splitting.audio = 音声を分割しています…

journal.window.import.stage.names.cleanup.finishing.up = 仕上げています…

journal.window.import.stage.names.detection.detecting.content.type = コンテンツの種類を検出しています…

journal.window.import.stage.names.entities.merging.entities = エンティティを統合しています…

journal.window.import.stage.names.execution.reading.the.import = インポートを読み取っています…

journal.window.import.stage.names.facets.merging.facets = 分野を統合しています…

journal.window.import.stage.names.importing.reading.the.import = インポートを読み取っています…

journal.window.import.stage.names.imports.copying.prior.imports = 以前のインポートをコピーしています…

journal.window.import.stage.names.indexing.building.search.index = 検索の索引を構築しています…

journal.window.import.stage.names.initialization.preparing = 準備しています…

journal.window.import.stage.names.processing.processing.entries = 項目を処理しています…

journal.window.import.stage.names.segmenting.preparing.segments = 区間を準備しています…

journal.window.import.stage.names.segments.merging.segments = 区間を統合しています…

journal.window.import.stage.names.transcribing.transcribing.audio = 音声を文字起こししています…

journal.window.import.stage.names.transcription.transcribing.audio = 音声を文字起こししています…

journal.window.import.stage.names.writing.writing.to.journal = ジャーナルに書き込んでいます…

journal.window.import.status.completed = 完了

journal.window.import.status.conflict.already.imported = このファイルはすでにインポート済みです。一部を削除した場合はゴミ箱から復元するか、インポート全体を削除してファイルをもう一度インポートしてください。

journal.window.import.status.conflict.already.started = このインポートはすでに開始されています。インポート一覧で進行状況を確認してください。

journal.window.import.status.conflict.changed = このインポートは変更されています。ページを更新してから、もう一度お試しください。

journal.window.import.status.error.failed = インポートできませんでした

journal.window.import.status.error.never.completed = インポートが完了しませんでした

journal.window.import.status.error.unavailable = インポートの状態を確認できません

journal.window.import.status.error.unconfirmed = このインポートが完了したことを確認できませんでした。

journal.window.import.status.error.with.stage = { $error }（{ $stage }）

journal.window.import.status.failed = 失敗

journal.window.import.status.failed.line.detect = ファイルの確認中に失敗しました

journal.window.import.status.failed.line.execution = ファイルの処理中に失敗しました

journal.window.import.status.failed.line.publication = ジャーナルへの保存中に失敗しました

journal.window.import.status.failed.line.timeout = 完了前にタイムアウトしました

journal.window.import.status.pending = 保留中

journal.window.import.status.running = 実行中

journal.window.import.status.stage.detect = ファイルを確認中

journal.window.import.status.stage.execution = ファイルの処理中

journal.window.import.status.stage.finalization = 仕上げ中

journal.window.import.status.stage.interrupted = 中断されました

journal.window.import.status.stage.publication = ジャーナルへの保存中

journal.window.import.status.stage.storage = 保存状態の確認中

journal.window.import.status.stage.timeout = タイムアウト

journal.window.import.status.stage.unknown = 処理中

journal.window.import.status.status.unavailable = 状態を確認できません

journal.window.import.status.stopped = 停止済み

journal.window.import.status.text.any.supported.file = 対応しているすべてのファイル

journal.window.import.status.text.failed = 失敗

journal.window.import.status.text.paste.the.full.path.to.your = フォルダのフルパスを貼り付けてください

journal.window.import.status.text.please.provide.a.file.or.paste = ファイルを選ぶか、テキストを貼り付けてください

journal.window.import.status.text.select.a.file.to.import = インポートするファイルを選択してください

journal.window.import.status.text.the.date.is.required.before.starting = インポートを開始する前に日付の指定が必要です。

journal.window.import.status.text.unknown.error = 不明なエラー

journal.window.import.status.text.validation.failed = 検証に失敗しました

journal.window.import.status.unavailable.line.storage = 保存状態を確認できませんでした

journal.window.import.status.unconfirmed = 未確認

journal.window.import.status.unconfirmed.line.finalization = 完了を確認できませんでした

journal.window.import.status.unconfirmed.line.interrupted = 完了前に中断されました

journal.window.import.status.unconfirmed.line.publication = ジャーナルへの保存を確認できませんでした

journal.window.import.status.unconfirmed.line.timeout = 確認できないままタイムアウトしました

journal.window.import.strings.activities.activities = アクティビティ

journal.window.import.strings.artifact.paths.artifact.paths = 成果物のパス

journal.window.import.strings.body.didnt.start.didn.t.start = 未開始

journal.window.import.strings.body.failed.not.brought.in = 取り込めませんでした

journal.window.import.strings.body.partly.saved.partly.saved = 一部保存済み

journal.window.import.strings.body.stopped.stopped = 停止済み

journal.window.import.strings.check.status.check.status = 状態を確認

journal.window.import.strings.checking.status.checking.status = 状態を確認しています…

journal.window.import.strings.collision.title.owner.identity.differs.between.journals = ジャーナル間で所有者のアイデンティティが異なります

journal.window.import.strings.completed.at.completed.at = 完了日時

journal.window.import.strings.completed.completed = 完了

journal.window.import.strings.created.files.created.files = 作成されたファイル

journal.window.import.strings.date.range.date.range = 期間

journal.window.import.strings.date.source.date.source = 日付の根拠

journal.window.import.strings.date.source.fallback.import.time.no.date.in.photo = インポート日時（写真に日付なし）

journal.window.import.strings.date.source.owner.chosen.by.you = 手動で選択

journal.window.import.strings.date.source.photo.from.photo = 写真から取得

journal.window.import.strings.decisions.decisions = 判定内容

journal.window.import.strings.delete.import.delete.this.import = このインポートを削除

journal.window.import.strings.detected.time.detected.time = 検出された時刻

journal.window.import.strings.drawer.unavailable.drawer.renderer.unavailable = ドロワーの表示機能は利用できません

journal.window.import.strings.entities.entities = エンティティ

journal.window.import.strings.entries.entries = 項目

journal.window.import.strings.error.error = エラー

journal.window.import.strings.facets.facets = 分野

journal.window.import.strings.failed.at.failed.at = 失敗日時

journal.window.import.strings.failed.failed = 失敗

journal.window.import.strings.failed.line.failed.while.processing = 処理中に失敗しました

journal.window.import.strings.failed.stage.failed.stage = 失敗した段階

journal.window.import.strings.file.file = ファイル

journal.window.import.strings.file.size.file.size = ファイルサイズ

journal.window.import.strings.files.created.files.created = 作成されたファイル

journal.window.import.strings.files.files = ファイル

journal.window.import.strings.has.gaps.contains.gaps = 抜けている部分があります

journal.window.import.strings.image.description.gap.detail.image.saved.without.visual.description = 画像は視覚的な説明なしで保存されました

journal.window.import.strings.import.time.import.time = インポート日時

journal.window.import.strings.imports.imports = インポート

journal.window.import.strings.merge.highlights.merge.highlights = 統合のハイライト

journal.window.import.strings.merge.summary.merge.summary = 統合の要約

journal.window.import.strings.mime.type.mime.type = MIMEタイプ

journal.window.import.strings.not.started.not.started = 未開始

journal.window.import.strings.nothing.to.import.nothing.to.import = インポートするものがありません

journal.window.import.strings.original.file.original.file = 元のファイル

journal.window.import.strings.pending.pending = 保留中

journal.window.import.strings.photo.fallback.notice.no.date.in.photo.placed.at = 写真に日付がありません · インポート日時に配置

journal.window.import.strings.preparing.preview.preparing.preview = プレビューを準備しています…

journal.window.import.strings.preview.failed.couldn.t.prepare.a.preview.try = プレビューを用意できませんでした。もう一度お試しください。

journal.window.import.strings.preview.import.preview.import = インポートをプレビュー

journal.window.import.strings.processing.facts.processing.facts = 処理情報

journal.window.import.strings.processing.processing = 処理しています…

journal.window.import.strings.profile.link.review.profile.settings = プロフィール設定を確認

journal.window.import.strings.raw.payload.raw.payload = 元のデータ（JSON）

journal.window.import.strings.running.running = 実行中

journal.window.import.strings.saved.saved = 保存済み

journal.window.import.strings.segments.segments = 区間

journal.window.import.strings.setting.setting = 場面

journal.window.import.strings.source.source = ソース

journal.window.import.strings.stage.stage = 段階

journal.window.import.strings.staged.entities.staged.entities = 追加せず保留したエンティティ

journal.window.import.strings.staging.staging = 一時保存

journal.window.import.strings.start.import.start.import = インポートを開始

journal.window.import.strings.start.unconfirmed.couldn.t.confirm.whether.the.import = インポートが開始されたか確認できませんでした。ほかの操作の前に状態を確認してください。

journal.window.import.strings.start.unknown.detail.this.file.is.saved.but.its = このファイルは保存済みですが、履歴ではインポートが始まったか確認できません。

journal.window.import.strings.start.unknown.start.status.unknown = 開始状態が不明

journal.window.import.strings.starting.starting = 開始しています…

journal.window.import.strings.status.failed.couldn.t.load.the.import.s = インポートの状態を読み込めませんでした。もう一度確認してください。

journal.window.import.strings.status.unavailable.import.status.unavailable = インポートの状態を確認できません

journal.window.import.strings.summary.errors.summary.errors = 要約のエラー

journal.window.import.strings.target.day.target.day = 対象日

journal.window.import.strings.unavailable.pages.unavailable.pages = 利用できないページ

journal.window.import.strings.unconfirmed.explanation.this.import.couldn.t.be.confirmed = このインポートが完了したことを確認できませんでした。

journal.window.import.strings.unconfirmed.import.unconfirmed = インポート未確認

journal.window.import.strings.untimed.transcript = このファイルには発言の時刻が見つからなかったため、インポート開始時刻に1個の区間として、各行をそのまま取り込みました。お使いの文字起こしの時刻形式をジャーナルがまだ読み取れない場合は、{ $ask_start }追加をsol pbcに依頼してください{ $ask_end }。

journal.window.import.strings.upload.facts.upload.facts = アップロード情報

journal.window.import.strings.uploaded.at.uploaded.at = アップロード日時

journal.window.import.strings.view.day.view.that.day = その日を見る

journal.window.import.switcher.lede = 取り込むことにしたファイルやエクスポート。

journal.window.import.switcher.review.sr = （{ $count }件確認待ち）

journal.window.import.takeoutphotos.action.cancel = インポートをキャンセル

journal.window.import.takeoutphotos.action.confirm = { $quantity ->
   *[other] 写真{ $display }枚を取り込む
}

journal.window.import.takeoutphotos.action.confirmremaining = { $quantity ->
   *[other] 残りの写真{ $display }枚を取り込む
}

journal.window.import.takeoutphotos.action.finish = インポートを完了

journal.window.import.takeoutphotos.action.tryagain = 再試行

journal.window.import.takeoutphotos.action.viewimport = このインポートを表示

journal.window.import.takeoutphotos.back = インポートに戻る

journal.window.import.takeoutphotos.cancelled.heading = インポートをキャンセルしました

journal.window.import.takeoutphotos.cancelled.nomore = これ以上の写真は取り込まれません。エクスポートはそのまま残ります。

journal.window.import.takeoutphotos.cancelled.none = ジャーナルには何も追加されませんでした。エクスポートはそのまま残ります。

journal.window.import.takeoutphotos.checked = { $quantity ->
   *[other] 写真{ $display }枚を元の場所で確認しました。
}

journal.window.import.takeoutphotos.confirmed.body = 確認しました。お使いのコンピューターのsolstoneアプリで、選んだ写真を取り込めるようになりました。進行状況はsolstoneアプリで確認できます。エクスポートはそのまま主なコピーとして残ります。

journal.window.import.takeoutphotos.confirmed.bodydevice = 確認しました。{ $device }のsolstoneアプリで、選んだ写真を取り込めるようになりました。進行状況はsolstoneアプリで確認できます。エクスポートはそのまま主なコピーとして残ります。

journal.window.import.takeoutphotos.confirmed.heading = Google Takeoutの写真を取り込んでいます

journal.window.import.takeoutphotos.confirmed.waitingclaim = solstoneアプリが取り込みを開始するのを待っています。

journal.window.import.takeoutphotos.fromdevice = { $device }から

journal.window.import.takeoutphotos.heading = Google Takeoutの写真を確認

journal.window.import.takeoutphotos.heading.finish = Google Takeoutの写真インポートを完了

journal.window.import.takeoutphotos.heading.resuming = 残りのGoogle Takeoutの写真を確認

journal.window.import.takeoutphotos.idle.body = お使いのコンピューターのsolstoneアプリのインポート画面からスキャンを開始し、そこから確認リンクを開いてください。

journal.window.import.takeoutphotos.idle.heading = 確認待ちのGoogle Takeoutの写真はありません

journal.window.import.takeoutphotos.leftout.ambiguous = 日付または一致が不明確

journal.window.import.takeoutphotos.leftout.busymoments = 撮影が集中した場面の余分な写真

journal.window.import.takeoutphotos.leftout.footer = 除外したものについて写真の内容は保持されません。エクスポートはそのまま変更されません。

journal.window.import.takeoutphotos.leftout.localdups = このエクスポート内の重複コピー

journal.window.import.takeoutphotos.leftout.localdupsnote = エクスポート内の余分なコピーをローカルで統合

journal.window.import.takeoutphotos.leftout.neardups = よく似た写真

journal.window.import.takeoutphotos.leftout.noise = 除外されたそのほかの写真

journal.window.import.takeoutphotos.leftout.other = 除外されたそのほかの項目

journal.window.import.takeoutphotos.leftout.outsiderange = 選んだ期間外

journal.window.import.takeoutphotos.leftout.rejected = ゴミ箱または除外済み

journal.window.import.takeoutphotos.leftout.screenshots = スクリーンショット

journal.window.import.takeoutphotos.leftout.shared = 共有写真

journal.window.import.takeoutphotos.leftout.sharednote = お気に入りに入れていない共有写真またはパートナー共有の写真

journal.window.import.takeoutphotos.leftout.trigger = { $quantity ->
   *[other] 除外された項目{ $display }件
}

journal.window.import.takeoutphotos.leftout.uncertain = 入手元または詳細が不明確

journal.window.import.takeoutphotos.leftout.undated = 撮影日なし

journal.window.import.takeoutphotos.leftout.undatednote = 信頼できる撮影日がない項目は除外されます

journal.window.import.takeoutphotos.leftout.unreadable = 読み取れない項目

journal.window.import.takeoutphotos.leftout.unsupportedformat = 未対応形式の写真

journal.window.import.takeoutphotos.leftout.unsupportedformatnote = HEICなど、JPEGとPNG以外の形式

journal.window.import.takeoutphotos.leftout.videos = 動画

journal.window.import.takeoutphotos.localdups = { $quantity ->
   *[other] このエクスポート内の重複コピー{ $display }枚をローカルでまとめました。
}

journal.window.import.takeoutphotos.pinnedrange = 前回の選択から保持している期間: { $range }。

journal.window.import.takeoutphotos.range.all = すべて

journal.window.import.takeoutphotos.range.allsince = すべて（{ $earliest }から）

journal.window.import.takeoutphotos.range.empty = この期間に選ばれた写真はありません。写真を取り込むには、もっと広い期間を選んでください。

journal.window.import.takeoutphotos.range.heading = 取り込む期間

journal.window.import.takeoutphotos.range.oneyear = 過去1年間

journal.window.import.takeoutphotos.range.sixmonths = 過去6か月間

journal.window.import.takeoutphotos.range.thirtydays = 過去30日間

journal.window.import.takeoutphotos.recap.leftout = { $quantity ->
   *[other] 選んだ写真のうち{ $display }枚は以前ジャーナルで除外されていたため、今回も除外されました。
}

journal.window.import.takeoutphotos.recap.matched = { $quantity ->
   *[other] 選んだ写真のうち{ $display }枚がすでにジャーナルにある写真と一致し、関連付けられたままになっています。
}

journal.window.import.takeoutphotos.recap.received = { $quantity ->
   *[other] 写真{ $display }枚はすでにジャーナルに届いており、そのまま残っています。
}

journal.window.import.takeoutphotos.recap.suppressed = { $quantity ->
   *[other] 選んだ写真のうち{ $display }枚は以前ジャーナルから外されていたため、今回も除外されました。
}

journal.window.import.takeoutphotos.resuming.lostack = 選んだ写真はすべてすでにジャーナルに反映済みです。確認すると、これ以上写真を送信せずにこのインポートが完了します。

journal.window.import.takeoutphotos.resuming.remaining = { $quantity ->
   *[other] 残りの取り込み対象は写真{ $display }枚です。
}

journal.window.import.takeoutphotos.stale.body = この確認は完了したか、キャンセルされたか、期限切れになった可能性があります。お使いのコンピューターのsolstoneアプリのインポート画面からスキャンまたは再スキャンを開始してください。

journal.window.import.takeoutphotos.stale.heading = この確認リンクはもう有効ではありません

journal.window.import.takeoutphotos.stalenotice = この確認内容が変更されたため、最新の件数を下に表示しています。

journal.window.import.takeoutphotos.summary.plain = { $quantity ->
   *[other] ジャーナルが思い出に残る写真{ $display }枚を選びました。
}

journal.window.import.takeoutphotos.summary.single = { $quantity ->
   *[other] ジャーナルが思い出に残る写真{ $display }枚を選びました（{ $date }）。
}

journal.window.import.takeoutphotos.summary.span = ジャーナルが思い出に残る写真{ $display }枚を選びました（{ $earliest }～{ $latest }）。

journal.window.import.takeoutphotos.tgznote = TGZアーカイブは、確認後にお使いのコンピューターで2回目のローカル読み取りが必要です。

journal.window.import.takeoutphotos.thinkingnotsetup = 思考がまだセットアップされていません。写真は今取り込んで、後から説明を付けることもできます。

journal.window.import.takeoutphotos.unavailable.body = お使いのジャーナルはまだGoogle Takeoutの写真確認に対応していません。ジャーナルをアップデートしてから、お使いのコンピューターのsolstoneアプリのインポート画面でスキャンを開始してください。

journal.window.import.takeoutphotos.unavailable.heading = Google Takeoutの写真を確認するにはジャーナルをアップデートしてください

journal.window.import.takeoutphotos.units.days = { $quantity ->
   *[other] { $display }日分
}

journal.window.import.takeoutphotos.units.gloss = 新しい写真は検索できるように1回ずつ説明が付けられます。すでにジャーナルにあるものと完全に同じコピーが見つかった場合は、別のコピーを追加せず到着時に関連付けます。過去の日の処理は、最近の日のあとに、新しい日から順に行われます。エクスポートはそのまま主なコピーとして残ります。

journal.window.import.takeoutphotos.units.heading = このインポートで処理する内容

journal.window.import.takeoutphotos.units.photos = { $quantity ->
   *[other] 写真{ $display }枚
}

journal.window.import.takeoutphotos.units.segments = { $quantity ->
   *[other] 約{ $display }個の区間
}

journal.window.import.takeoutphotos.units.thoughts = { $quantity ->
   *[other] 約{ $display }回の思考
}

journal.window.import.takeoutphotos.unreadableskipped = { $quantity ->
   *[other] スキャン中に項目{ $display }件を読み取れなかったためスキップしました。
}

journal.window.import.takeoutphotos.unsupportedskipped = { $quantity ->
   *[other] スキャン中に未対応形式の写真{ $display }枚をスキップしました。
}

journal.window.import.takeoutphotos.updateerror = この確認を更新するためにジャーナルへ接続できませんでした。もう一度お試しください。

journal.window.import.transfer.action.cancel = キャンセル

journal.window.import.transfer.browser.note = 完了するまでこのページを開いたままにしてください。途中で止まった場合は、このブラウザで同じファイルを選び直すと続きから再開します。

journal.window.import.transfer.checking = { $filename } · ファイル全体を確認中

journal.window.import.transfer.detail.progress = { $filename } · { $total }中{ $sent }（{ $percent }%）

journal.window.import.transfer.discard.action = アップロードを破棄

journal.window.import.transfer.discard.body.device = { $device }でこれまでにジャーナルへアップロードされた{ $sent }を破棄します。アップロードは最初からやり直す必要があります。お使いの{ $device }の中身は変更されません。

journal.window.import.transfer.discard.body.empty = このアップロードを停止します。最初からやり直す必要があります。お使いのデバイスの中身は変更されません。

journal.window.import.transfer.discard.body.generic = これまでにジャーナルへアップロードされた{ $sent }を破棄します。アップロードは最初からやり直す必要があります。お使いのデバイスの中身は変更されません。

journal.window.import.transfer.discard.keep.paused = 一時停止中のアップロードを残す

journal.window.import.transfer.discard.keep.uploading = アップロードを続ける

journal.window.import.transfer.discard.title = このアップロードを破棄しますか？

journal.window.import.transfer.error.expired = この未完了のインポートは、もう続けられません。最初からやり直してください。

journal.window.import.transfer.error.integrity = ファイルが完全な状態で届きませんでした。もう一度送信してください。

journal.window.import.transfer.error.no.space = 現在、この{ $total }のファイルに十分な空き容量がありません。ジャーナルの保存先の空き容量を確保するか、未完了のインポートをキャンセルしてから、もう一度お試しください。

journal.window.import.transfer.paused.device.detail = { $filename } · { $total }中{ $sent } · お使いの{ $device }からの送信が再開されると続きから続行します

journal.window.import.transfer.paused.device.heading = 一時停止中 · お使いの{ $device }から

journal.window.import.transfer.paused.generic.detail = { $filename } · { $total }中{ $sent } · 送信が再開されると続きから続行します

journal.window.import.transfer.paused.generic.heading = 一時停止中 · ペアリング済みデバイスから

journal.window.import.transfer.paused.other.browser.detail = { $filename } · { $total }中{ $sent } · 続きから再開するにはそのブラウザで同じファイルを選び直してください

journal.window.import.transfer.paused.other.browser.heading = 一時停止中 · ブラウザから

journal.window.import.transfer.paused.retrying.detail = { $filename } · { $total }中{ $sent } · このページを開いている間は再試行を続けます

journal.window.import.transfer.paused.this.browser.detail = { $filename } · { $total }中{ $sent } · 続きから再開するにはこのブラウザで同じファイルを選び直してください

journal.window.import.transfer.paused.this.browser.heading = 一時停止中 · このブラウザから

journal.window.import.transfer.receiving.browser = ブラウザから受信中

journal.window.import.transfer.receiving.device = お使いの{ $device }から受信中

journal.window.import.transfer.receiving.generic = ペアリング済みデバイスから受信中

journal.window.import.transfer.sending.this.browser = このブラウザから送信中

journal.window.import.unit.record = 件

journal.window.import.unit.records = 件

journal.window.import.upload.accepted.formats = 対応形式: { $formats }

journal.window.import.upload.duplicate.running = このインポートはすでに進行中です。

journal.window.import.upload.duplicate.running.named = このインポートは{ $import_id }としてすでに進行中です。

journal.window.import.upload.duplicate.saved = このファイルはすでに準備済みです。

journal.window.import.upload.duplicate.saved.named = このファイルは{ $import_id }としてすでに準備済みです。

journal.window.import.upload.saved.named = { $name }: 保存済み

journal.window.import.upload.saved.setup.unconfirmed = { $name }: 保存済みですが、インポートの準備を確認できませんでした。もう一度選ぶ前にインポート一覧を確認してください。

journal.window.import.visible.text.a.short.note.about.what.this = 後から見つけやすくするための短いメモ

journal.window.import.visible.text.checking.import = インポートを確認しています…

journal.window.import.visible.text.completed = 完了

journal.window.import.visible.text.configure.and.start = オプション

journal.window.import.visible.text.contains.gaps = 抜けている部分があります

journal.window.import.visible.text.content = 内容

journal.window.import.visible.text.couldn.t.check.status.reload.to = 状態を確認できませんでした。再読み込みして、もう一度お試しください。

journal.window.import.visible.text.couldn.t.load.import.details = インポートの詳細を読み込めませんでした。

journal.window.import.visible.text.couldn.t.load.more.imports = ほかのインポートを読み込めませんでした。

journal.window.import.visible.text.couldn.t.load.this.choice.reopen = この選択を読み込めませんでした。インポートを開き直して、もう一度お試しください。

journal.window.import.visible.text.couldn.t.save.this.choice.try = この選択を保存できませんでした。もう一度お試しください。

journal.window.import.visible.text.date.range = 期間:

journal.window.import.visible.text.drop.a.file.here.or.choose = ここにファイルをドロップするか、選択してください

journal.window.import.visible.text.duration = 所要時間:

journal.window.import.visible.text.entities.seeded = 追加されたエンティティ:

journal.window.import.visible.text.entries.written = 書き込まれた項目:

journal.window.import.visible.text.error = エラー:

journal.window.import.visible.text.error.loading.content = 内容の読み込みエラー

journal.window.import.visible.text.error.loading.content.variant2 = 内容の読み込みエラー

journal.window.import.visible.text.folder.saved.but.import.setup.could = フォルダは保存済みですが、インポートの準備を確認できませんでした。もう一度選ぶ前にインポート一覧を確認してください。

journal.window.import.visible.text.import.id = インポートID:

journal.window.import.visible.text.leave.this.empty.to.use.recording = 空のままにすると、録音ファイルの名前を使います。マニフェストとその録音ファイルは、選択したフォルダに一緒にある必要があります。マニフェスト内で独自の時刻を指定できます。

journal.window.import.visible.text.loading = 読み込んでいます…

journal.window.import.visible.text.loading.content = 内容を読み込んでいます…

journal.window.import.visible.text.loading.imports = インポートを読み込んでいます…

journal.window.import.visible.text.no.content.available = 表示できる内容がありません

journal.window.import.visible.text.no.creation.date.was.found.in = このファイルには作成日が見つかりませんでした。日付を選ぶか、アップロード日のままにしてください。

journal.window.import.visible.text.no.items.found = 項目が見つかりませんでした

journal.window.import.visible.text.optional = （任意）

journal.window.import.visible.text.original.saved.description.unavailable = 元のファイルは保存済み（説明は利用できません）

journal.window.import.visible.text.overview = 概要

journal.window.import.visible.text.overview.unavailable = 概要は利用できません

journal.window.import.visible.text.paste.text.or.drop.a.file = テキストを貼り付けるか、ファイルをドロップしてください。取り込む前に日付を確認します。

journal.window.import.visible.text.preparing.preview = プレビューを準備しています…

journal.window.import.visible.text.preview.import = インポートをプレビュー

journal.window.import.visible.text.preview.then.merge.your.archive = プレビューしてから、エクスポートを統合

journal.window.import.visible.text.preview.your.recordings = 録音をプレビュー

journal.window.import.visible.text.progress = 進行状況

journal.window.import.visible.text.ready.to.sync.recordings.into.your = 録音をジャーナルに取り込む準備ができました。

journal.window.import.visible.text.saving.folder.this.can.take.a = フォルダを保存しています… 大きなフォルダは時間がかかることがあります。

journal.window.import.visible.text.select.this.tab.to.browse.imported = インポートした内容を見るにはこのタブを選択してください

journal.window.import.visible.text.stalled = 止まっています

journal.window.import.visible.text.stalled.no.updates.in.minutes = 止まっています: 10分間更新がありません。

journal.window.import.visible.text.start.import = インポートを開始

journal.window.import.visible.text.starting = 開始中

journal.window.import.visible.text.status.unavailable = 状態を確認できません

journal.window.import.visible.text.still.working = まだ処理しています…

journal.window.import.visible.text.the.zip.includes.your.settings.and = このZIPには設定と認証情報が含まれます。処理ログ、再構築できる索引とキャッシュ、ロックファイル、一時ファイルは除外されます。統合しても、統合先のジャーナルの設定と接続は維持されます。

journal.window.import.visible.text.this.import.could.not.be.confirmed = このインポートは確認できませんでした。もう一度選ぶ前にインポート一覧を確認してください。

journal.window.import.visible.text.this.import.couldn.t.be.confirmed = このインポートが完了したことを確認できませんでした。

journal.window.import.visible.text.this.pdf.uses.its.own.dates = この{ $slot1 }は独自の日付を使います。このファイルに日付を選ぶこともできます。

journal.window.import.visible.text.to.take.a.copy.out.of.this.journal = このジャーナルからコピーを取り出すには、エクスポートページで準備してください。

journal.window.import.visible.text.turn.this.on.if.you.want = このインポートと、今後の同じ種類のインポートに適用されます。オフにすると、アップロードしたコピーは読み取り後にジャーナルから削除されます。以前のインポートはそのまま残ります。

journal.window.import.visible.text.unconfirmed = 未確認

journal.window.import.visible.text.unknown.import.source = 不明なインポートソース

journal.window.import.visible.text.upload.your.file = ファイルをアップロード

journal.window.import.visible.text.uploading.your.file.keep.this.page = ファイルをアップロードしています… 完了するまでこのページを開いたままにしてください。

journal.window.import.visible.text.validate = 検証

journal.window.import.visible.text.validating = 検証中

journal.window.import.waiting.heading = 確認待ち

journal.window.import.waiting.review = 確認

journal.window.import.window.explanation.could.not.preview.this.import = このインポートをプレビューできませんでした

journal.window.import.window.explanation.failed.to.save.import = インポートの保存に失敗しました

journal.window.import.window.explanation.failed.to.save.import.settings = インポート設定の保存に失敗しました

journal.window.import.window.explanation.failed.to.start.import = インポートの開始に失敗しました

journal.window.import.window.explanation.malformed.import.history.response = インポート履歴の応答形式が正しくありません

journal.window.import.window.explanation.stalled.no.updates.in.minutes = 止まっています: 10分間更新がありません

journal.window.import.window.explanation.thinking.progress.is.unavailable = 思考の進行状況は利用できません

journal.window.ingest.notice.app.newer = このデバイスのsolstoneアプリはジャーナルより新しいバージョンです。ジャーナルをアップデートしてください。

journal.window.ingest.notice.app.older = このデバイスのsolstoneアプリはジャーナルに対して古すぎます。そのデバイスのsolstoneアプリをアップデートしてください。

journal.window.ingest.notice.cleared.named = { $device_name }からのアップロードを再び受け付けています

journal.window.ingest.notice.cleared.unnamed = お使いのデバイスのいずれかからのアップロードを再び受け付けています

journal.window.ingest.notice.raised.named = { $device_name }からのアップロードを受け付けられなくなっています

journal.window.ingest.notice.raised.unnamed = お使いのデバイスのいずれかからのアップロードを受け付けられなくなっています

journal.window.ingest.notice.tmux.newer = このデバイスのsolstone for tmuxはジャーナルより新しいバージョンです。ジャーナルをアップデートしてください。

journal.window.ingest.notice.tmux.older = このデバイスのsolstone for tmuxはジャーナルに対して古すぎます。solstone for tmuxをアップデートしてください。

journal.window.loading.activities = アクティビティを読み込んでいます…

journal.window.loading.agents = エージェントを読み込んでいます…

journal.window.loading.backup = バックアップを読み込んでいます…

journal.window.loading.day = この日を読み込んでいます…

journal.window.loading.entities = エンティティを読み込んでいます…

journal.window.loading.facets = 分野を読み込んでいます…

journal.window.loading.health = 状態を読み込んでいます…

journal.window.loading.home = 今日を読み込んでいます…

journal.window.loading.import = インポートを読み込んでいます…

journal.window.loading.map = 地図を読み込んでいます…

journal.window.loading.memories = 記憶を読み込んでいます…

journal.window.loading.more = その他を読み込んでいます…

journal.window.loading.network = デバイスを読み込んでいます…

journal.window.loading.profile = プロフィールを読み込んでいます…

journal.window.loading.records = 項目を読み込んでいます…

journal.window.loading.search = 検索を読み込んでいます…

journal.window.loading.settings = 設定を読み込んでいます…

journal.window.loading.sources = ソースを読み込んでいます…

journal.window.loading.speakers = 話者を読み込んでいます…

journal.window.loading.stats = 統計を読み込んでいます…

journal.window.loading.status = 状態を読み込んでいます…

journal.window.loading.support = サポートを読み込んでいます…

journal.window.loading.thinking = 思考設定を読み込んでいます…

journal.window.loading.threads = よく出てくる名前と場所を読み込んでいます…

journal.window.loading.transcripts = 文字起こしを読み込んでいます…

journal.window.loading.year = 年を読み込んでいます…

journal.window.local.access.consent.needed = ローカルアクセスを開くと、ジャーナルのあるコンピューター上のどのアカウント、およびそこで実行中のどのプログラムも、確認なしでジャーナルを開けるようになります。オンにするには確認してください。

journal.window.local.access.heading = ジャーナルを開く

journal.window.local.access.instruction.other = macのjournalアプリからジャーナルを開くか、ターミナルで{ $open_command }を実行してください。

journal.window.local.access.instruction.windows = このジャーナルが自分のものの場合は、journalアプリから開くか、ターミナルで{ $open_command }を実行してください。

journal.window.local.access.invalid.open = ローカルアクセスを開くかどうかを指定してください: { $slot1 }または{ $slot2 }。

journal.window.local.access.link.expired = このリンクはすでに使用されたか、有効期限が切れています。

journal.window.local.access.save.failed = 選択を保存できませんでした。もう一度お試しください。

journal.window.local.access.unavailable = この選択にはジャーナルのプライベート接続が必要ですが、現在ジャーナルのあるコンピューターで実行されていません。実行されるまでローカルアクセスは開いたままです。

journal.window.not.found.detail = 指定されたURLはサーバー上に見つかりませんでした。URLを手入力した場合は、スペルを確認してもう一度お試しください。

journal.window.not.found.heading = ページが見つかりません

journal.window.not.found.title = 404: ページが見つかりません

journal.window.notifications.back = 通知

journal.window.notifications.device.mac.update.named.body = { $device_name }のsolstoneアプリを開いて確認してください。ダウンロードが必要な場合があります。

journal.window.notifications.device.mac.update.named.title = { $device_name }でsolstoneのアップデートが利用可能でした

journal.window.notifications.device.mac.update.unnamed.body = そのmacのsolstoneアプリを開いて確認してください。ダウンロードが必要な場合があります。

journal.window.notifications.device.mac.update.unnamed.title = macのいずれかでsolstoneのアップデートが利用可能でした

journal.window.notifications.device.windows.offline.named.body = { $device_name }からジャーナルに接続できませんでした。接続できない間、項目はそのPCに保存されたままです。接続を確認するには{ $device_name }のsolstoneアプリを開いてください。

journal.window.notifications.device.windows.offline.named.title = { $device_name }からジャーナルに接続できませんでした

journal.window.notifications.device.windows.offline.resolved.named.body = { $device_name }からジャーナルに接続できませんでしたが、その後再び接続できるようになりました。接続を確認したい場合は{ $device_name }のsolstoneアプリを開いてください。

journal.window.notifications.device.windows.offline.resolved.unnamed.body = そのPCからジャーナルに接続できませんでしたが、その後再び接続できるようになりました。接続を確認したい場合はそのPCのsolstoneアプリを開いてください。

journal.window.notifications.device.windows.offline.unnamed.body = そのPCからジャーナルに接続できませんでした。接続できない間、項目はそのPCに保存されたままです。接続を確認するにはそのPCのsolstoneアプリを開いてください。

journal.window.notifications.device.windows.offline.unnamed.title = windows PCのいずれかからジャーナルに接続できませんでした

journal.window.notifications.device.windows.permission.named.body = { $device_name }のソースにwindowsでの許可が必要でした。ソースを確認するには{ $device_name }のsolstoneアプリを開いてください。

journal.window.notifications.device.windows.permission.named.title = { $device_name }のソースに許可が必要でした

journal.window.notifications.device.windows.permission.resolved.named.body = { $device_name }のソースにwindowsでの許可が必要でしたが、その後解消しました。ソースを確認したい場合は{ $device_name }のsolstoneアプリを開いてください。

journal.window.notifications.device.windows.permission.resolved.unnamed.body = そのPCのソースにwindowsでの許可が必要でしたが、その後解消しました。ソースを確認したい場合はそのPCのsolstoneアプリを開いてください。

journal.window.notifications.device.windows.permission.unnamed.body = そのPCのソースにwindowsでの許可が必要でした。ソースを確認するにはそのPCのsolstoneアプリを開いてください。

journal.window.notifications.device.windows.permission.unnamed.title = windows PCのいずれかのソースに許可が必要でした

journal.window.notifications.device.windows.stopped.named.body = { $device_name }の受け取りで問題が発生しました。何があったか確認するには{ $device_name }のsolstoneアプリを開いてください。

journal.window.notifications.device.windows.stopped.named.title = { $device_name }の受け取りで問題が発生しました

journal.window.notifications.device.windows.stopped.resolved.named.body = { $device_name }の受け取りで問題が発生しましたが、その後解消しました。確認したい場合は{ $device_name }のsolstoneアプリを開いてください。

journal.window.notifications.device.windows.stopped.resolved.unnamed.body = そのPCの受け取りで問題が発生しましたが、その後解消しました。確認したい場合はそのPCのsolstoneアプリを開いてください。

journal.window.notifications.device.windows.stopped.unnamed.body = そのPCの受け取りで問題が発生しました。何があったか確認するにはそのPCのsolstoneアプリを開いてください。

journal.window.notifications.device.windows.stopped.unnamed.title = windows PCのいずれかの受け取りで問題が発生しました

journal.window.notifications.devices.empty = アラートをオンにしているデバイスはありません

journal.window.notifications.devices.failed = このデバイス一覧を読み込めませんでした

journal.window.notifications.door.count = { $count ->
   *[other] ジャーナルに未読{ $count }件
}

journal.window.notifications.door.cta = 通知を開く

journal.window.notifications.door.unknown = 最近の通知

journal.window.notifications.door.zero = すべて最新です

journal.window.notifications.empty = 通知はまだありません

journal.window.notifications.failed = この通知を開けませんでした

journal.window.notifications.filter.all = すべて

journal.window.notifications.filter.unread = { $count ->
   *[other] 未読（{ $count }）
}

journal.window.notifications.group.earlier = それ以前

journal.window.notifications.group.today = 今日

journal.window.notifications.group.yesterday = 昨日

journal.window.notifications.kind.security = セキュリティ

journal.setup.request.unanswered = 応答なし

journal.setup.request.failed = その手順を完了できませんでした。もう一度お試しください。

journal.window.notifications.loading = 通知を読み込んでいます…

journal.window.notifications.locked = このジャーナルはロック中です

journal.window.notifications.mark.all = { $count ->
   *[other] 未読の{ $count }件を既読にする
}

journal.window.notifications.mark.read = 既読にする

journal.window.notifications.mark.shown = { $count ->
   *[other] 表示中の{ $count }件を既読にする
}

journal.window.notifications.mark.unread = 未読にする

journal.window.notifications.more = 以前の通知を読み込む

journal.window.notifications.notice.unread = 未読

journal.window.notifications.offline = 現在ジャーナルに接続できません

journal.window.notifications.old = このジャーナルにはまだ通知履歴がありません

journal.window.notifications.open = 開く

journal.window.notifications.open.agents = エージェントを開く

journal.window.notifications.open.backup = バックアップ画面を開く

journal.window.notifications.open.device = このデバイスを確認

journal.window.notifications.open.network = ネットワークを開く

journal.window.notifications.open.status = 状態を開く

journal.window.notifications.open.storage = ストレージ設定を開く

journal.window.notifications.open.thinking = 思考ページを開く

journal.window.notifications.page.lede = ジャーナルに保存されます。ここで通知を読むと、お使いのブラウザでもその通知のアラートが閉じます。

journal.window.notifications.page.title = 通知

journal.window.notifications.permission.allow = アラートを許可

journal.window.notifications.permission.allowed = アラート許可済み

journal.window.notifications.permission.blocked = アラートブロック中

journal.window.notifications.placeholder.body = 開かずに通知を既読にすることもできます。

journal.window.notifications.placeholder.title = 通知を選択

journal.window.notifications.read = 既読

journal.window.notifications.registration = これらのデバイスでアラートを表示できます。どちらの場合も通知はこの一覧に残ります。

journal.window.notifications.rejected = その変更は保存されませんでした

journal.window.notifications.remote.sync = ほかのデバイスから更新されました。

journal.window.notifications.remove = 外す

journal.window.notifications.remove.confirm.body = すべてのデバイスの通知履歴から消去されます。

journal.window.notifications.remove.confirm.cancel = キャンセル

journal.window.notifications.remove.confirm.ok = 外す

journal.window.notifications.remove.confirm.title = この通知を一覧から外しますか？

journal.window.notifications.remove.note = この一覧から外すだけです。問題は解消されません。

journal.window.notifications.remove.short = 外す

journal.window.notifications.remove.warning = 一覧から通知を外すだけです。警告自体は修正されるまで有効のままです。

journal.window.notifications.retry = 再試行

journal.window.notifications.settings.browser.default = このブラウザでジャーナルのタブを開いている間、システムのバナーを表示します。

journal.window.notifications.settings.browser.denied = このブラウザはこのアドレスの通知をブロックしています。ブラウザの設定でこのサイトの通知を許可してから、この画面を再読み込みしてください。

journal.window.notifications.settings.browser.embedded = solstoneアプリ内でジャーナルを開いているときは、そのアプリがこのデバイスのアラートを扱います。

journal.window.notifications.settings.browser.granted = このブラウザではアラートがオンです。

journal.window.notifications.settings.browser.test = テストアラートを送信

journal.window.notifications.settings.browser.test.failed = ジャーナルでテストを確認できませんでした。

journal.window.notifications.settings.browser.test.saved = 通知履歴に保存されました。

journal.window.notifications.settings.browser.title = このブラウザでのアラート

journal.window.notifications.settings.browser.turn.on = ブラウザのアラートをオンにする

journal.window.notifications.settings.browser.unsupported = このブラウザはシステムの通知バナーに対応していません。通知履歴ですべて読めます。

journal.window.notifications.settings.devices.ambiguous = ここからは一時停止できません

journal.window.notifications.settings.devices.ambiguous.note = このアラート登録は1台のデバイスに特定できません。代わりにそのデバイス上でアラートを変更してください。

journal.window.notifications.settings.devices.empty = アラートに登録されているペアリング済みデバイスはまだありません。スマートフォンまたはコンピューターのsolstoneアプリでアラートをオンにしてください。

journal.window.notifications.settings.devices.failed = ペアリング済みデバイスの一覧を読み込めませんでした。

journal.window.notifications.settings.devices.lede = 各デバイスが最後にアラートへ登録した日時です。一時停止すると、ペアリングを解除せずにそのデバイスへの新しいアラートを止めます。

journal.window.notifications.settings.devices.network = ネットワークを開く

journal.window.notifications.settings.devices.pause = アラートを一時停止

journal.window.notifications.settings.devices.paused = アラート一時停止中

journal.window.notifications.settings.devices.paused.note = 再開するとジャーナルからのアラートの一時停止だけを解除します。そのデバイスの設定でもアラートがオンになっている必要があります。

journal.window.notifications.settings.devices.registered = 最終登録: { $time }

journal.window.notifications.settings.devices.resume = アラートを再開

journal.window.notifications.settings.devices.this = このデバイス

journal.window.notifications.settings.devices.title = アラートを受け取るデバイス

journal.window.notifications.settings.devices.unpair = ジャーナルからデバイスのペアリングを解除するには、ネットワーク画面を開いてください。

journal.window.notifications.settings.history.body = アラートをオフにしていても、ジャーナルに保存されたすべての通知を読めます。

journal.window.notifications.settings.history.title = 通知履歴

journal.window.notifications.settled = 対応は不要です。

journal.window.notifications.settled.day = 対応は不要です。{ $day }に解決しました。

journal.window.notifications.stale = 件数が古くなっている可能性があります

journal.window.notifications.stale.saved = { $time }に保存された通知を表示しています。未読件数が古くなっている可能性があります。

journal.window.notifications.state.resolved = 解決済み

journal.window.notifications.state.withdrawn = 取り下げ済み

journal.window.notifications.today = 今日へ移動

journal.window.notifications.today.count = { $count ->
   *[other] 通知 · { $count }件
}

journal.window.notifications.today.stale = 通知 · 件数が古くなっている可能性があります

journal.window.notifications.today.unknown = 通知

journal.window.notifications.today.zero = 通知

journal.window.notifications.undo.action = 元に戻す

journal.window.notifications.undo.text = { $count ->
   *[other] { $count }件を既読にしました。新しく届いた通知は未読のままです。
}

journal.window.notifications.unread = 未読

journal.window.notifications.unread.count = { $count ->
   *[other] 未読{ $count }件
}

journal.window.notifications.unread.empty = 未読の通知はありません

journal.window.notifications.week.deleted.body = その週の振り返りは削除されたため、この通知から要約を外しました。

journal.window.notifications.week.deleted.title = この週はもうジャーナルにありません

journal.window.notifications.week.failed.body = 画面にこの週が読み込まれるまで、この通知は未読のままです。

journal.window.notifications.week.failed.title = この週を読み込めませんでした

journal.window.notifications.week.loading = ジャーナルからこの週を読み込んでいます…

journal.window.notifications.week.open = 週ページを開く

journal.window.security.notice.device.body = そのデバイスのsolstoneアプリにセキュリティ修正がまだ適用されていません。{ $version }以降にアップデートしてください。

journal.window.security.notice.device.named.title = 「{ $device_name }」のsolstoneアプリにセキュリティアップデートがあります

journal.window.security.notice.device.unnamed.title = お使いのデバイスのいずれかのsolstoneアプリにセキュリティアップデートがあります

journal.window.security.notice.journal.title = ジャーナルのセキュリティアップデートがあります

journal.window.security.notice.restart.title = セキュリティアップデートを完了するため再起動してください

journal.window.notifications.security.original = 元のお知らせ: { $title }

journal.window.notifications.security.resolved = セキュリティアップデートのお知らせは解決済み

journal.window.notifications.security.withdrawn = セキュリティアップデートのお知らせは取り下げ済み

journal.window.import.ox.detail.document.choice = このファイルは、ジャーナルが認識できるエクスポートではありません。書類としてなら取り込んで、読んだり検索したりできます。

journal.window.notifications.security.resolved.device = 「{ $device_name }」のセキュリティアップデートのお知らせは解決済み

journal.window.notifications.security.withdrawn.device = 「{ $device_name }」のセキュリティアップデートのお知らせは取り下げ済み

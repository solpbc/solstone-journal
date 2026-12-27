journal.setup.doctor.blocked = doctorの必須チェックに失敗しました

journal.setup.doctor.failed.status = doctorがステータス{ $status }で完了しました

journal.setup.doctor.incomplete = doctorのJSONLストリームが{ $event }なしで終了しました

journal.setup.doctor.silent = doctorから{ $seconds }秒間、進行の報告がありません

journal.setup.doctor.timeout = doctorが{ $seconds }秒後にタイムアウトしました

journal.setup.doctor.unreadable = doctorのJSON解析に失敗しました

journal.setup.mark.error = ジャーナルのしるしを読み込めませんでした。もう一度お試しください。

journal.setup.mark.help = このジャーナル固有のしるしです。ペアリングしたスマートフォンやほかのコンピューターにも同じしるしが表示されるため、一致を確認できます。

journal.setup.mark.permanence = 続けると、このしるしがこの先ずっとこのジャーナルのしるしになります。

journal.setup.mark.title = ジャーナルのしるし

journal.setup.mark.try.another = 別のしるしを試す

journal.window.calendar.note.added = カレンダーに追加された予定

journal.window.calendar.note.added.titled = カレンダーに追加された予定: { $title }

journal.window.calendar.note.attendee.owner = { $name }（自分）

journal.window.calendar.note.attendee.pair = { $attendees }、{ $attendee }

journal.window.calendar.note.attendee.status = { $name }（{ $status }）

journal.window.calendar.note.calendar = カレンダー: { $calendar }

journal.window.calendar.note.calendar.account = カレンダー: { $calendar }（{ $account }）

journal.window.calendar.note.changed = 変更されたカレンダーの予定

journal.window.calendar.note.changed.titled = 変更されたカレンダーの予定: { $title }

journal.window.calendar.note.date = { $year }年{ $month }{ $day }日（{ $weekday }）

journal.window.calendar.note.invited = 招待: { $attendees }

journal.window.calendar.note.invited.more = { $remaining ->
   *[other] 招待: { $attendees }、ほか{ $remaining }人
}

journal.window.calendar.note.notes = メモ: { $notes }

journal.window.calendar.note.recorded = 残した日時: { $date } { $time }（{ $offset }）

journal.window.calendar.note.removed = カレンダーから削除された予定

journal.window.calendar.note.removed.titled = カレンダーから削除された予定: { $title }

journal.window.calendar.note.repeats = 繰り返し: { $repeats }

journal.window.calendar.note.when.across.days = 日時: { $start_date } { $start_time }～{ $end_date } { $end_time }

journal.window.calendar.note.when.across.days.zoned = 日時: { $start_date } { $start_time }～{ $end_date } { $end_time }（{ $zone }）

journal.window.calendar.note.when.all.day = 日時: { $date }（終日）

journal.window.calendar.note.when.all.days = 日時: { $start_date }～{ $end_date }（終日）

journal.window.calendar.note.when.same.day = 日時: { $date } { $start_time }～{ $end_time }

journal.window.calendar.note.when.same.day.zoned = 日時: { $date } { $start_time }～{ $end_time }（{ $zone }）

journal.window.calendar.note.when.time = 日時: { $date } { $time }

journal.window.calendar.note.when.time.zoned = 日時: { $date } { $time }（{ $zone }）

journal.window.calendar.note.where = 場所: { $location }

journal.window.day.speech.waits = { $count ->
   *[other] { $count }件の項目に、{ $language }の文字起こしを待っている録音があります。録音で話された内容は、文字起こしが終わるとその日に追加されます。
}

journal.window.export.action.prepare.full = 完全なコピーを準備

journal.window.export.action.prepare.light = 処理済みメディアを除いたコピーを準備

journal.window.export.breakdown.always.excluded = 処理ログ、再構築できる検索の索引、キャッシュ、ロックファイル、一時ファイルは除外しています。

journal.window.export.breakdown.col.category = カテゴリ

journal.window.export.breakdown.col.size = サイズ

journal.window.export.breakdown.col.status = このコピーに含めるか

journal.window.export.breakdown.counting = 数えています…

journal.window.export.breakdown.external.note = 元のファイルを残さないことにしたソースには、ジャーナルが抽出した内容と参照が含まれます。

journal.window.export.breakdown.intro = 音声と動画を除外できるのは、その文字起こしか説明がジャーナルにある場合、または中身が空であることをジャーナルが確認済みの場合だけです。

journal.window.export.breakdown.offloaded.amount = { $size } · { $days }

journal.window.export.breakdown.offloaded.note = このジャーナルには保存されていません。バックアップへの移動の控えとバックアップ設定はZIPに残ります。

journal.window.export.breakdown.offloaded.title = すでにバックアップにのみあるデータ

journal.window.export.breakdown.processed.note = { $files }（インポートした音声を含む） · 文字起こしと説明は残ります

journal.window.export.breakdown.processed.title = 処理済みの音声と動画

journal.window.export.breakdown.rest.note = { $files } · 文字起こし、要約、写真、残したインポートの元のファイル、設定、認証情報

journal.window.export.breakdown.rest.title = それ以外すべて

journal.window.export.breakdown.status.backup = バックアップのみ

journal.window.export.breakdown.status.included = 含む

journal.window.export.breakdown.status.none = なし

journal.window.export.breakdown.status.omitted = 除外

journal.window.export.breakdown.status.unreadable = 控えを読み取れません

journal.window.export.breakdown.summary = 含まれるものと含まれないもの

journal.window.export.breakdown.unknown = 不明

journal.window.export.breakdown.unprocessed.note = { $files } · まだ処理されていないもの、失敗したもの、またはジャーナルのチェックで残したもの

journal.window.export.breakdown.unprocessed.title = ほかの音声と動画

journal.window.export.browser.hint = このコピーを保存する場所には、約{ $size }の空き容量が必要です。

journal.window.export.browser.started.body = ファイルの保存先と完了のタイミングは、お使いのブラウザまたはアプリが管理します。停止した場合は、そこで再開するか、このコピーが準備できている間に「コピーをダウンロード」をもう一度選択してください。

journal.window.export.browser.started.title = ダウンロードを開始しました

journal.window.export.busy.other = ほかのデバイスが現在、ジャーナルのコピーを準備中またはダウンロード中です。完了してからもう一度お試しください。

journal.window.export.cancelled.body = 不完全なコピーを削除し、{ $drive }の空き容量を確保しました。

journal.window.export.cancelled.title = 準備をキャンセルしました

journal.window.export.check.again = もう一度確認

journal.window.export.days.count = { $count ->
   *[other] { $count }日
}

journal.window.export.days.formatted = { $quantity ->
   *[other] { $count }日
}

journal.window.export.disambig.backup = バックアップ: スケジュールに沿って暗号化バックアップを継続的に作成します。設定と復元はバックアップページで行います。

journal.window.export.disambig.export = エクスポート: このジャーナルを持ち運べるZIPにまとめる、1回限りの操作です。設定と認証情報も含まれます。

journal.window.export.disambig.merge = 統合: 別のジャーナルの日ごとのデータ、エンティティ、分野、インポートを、このジャーナルの設定と接続を変更せずに統合します。インポート画面から始めてください。

journal.window.export.disambig.summary = エクスポート、バックアップ、統合の違い

journal.window.export.drive.journal = ジャーナルのドライブ

journal.window.export.drive.label.journal = ジャーナルのドライブ

journal.window.export.drive.label.temp = ジャーナルの一時ドライブ

journal.window.export.drive.temp = ジャーナルの一時ドライブ

journal.window.export.err.busy.body = すでに別のコピーを準備中またはダウンロード中です。完了してからもう一度お試しください。

journal.window.export.err.busy.title = 別のコピーを処理中

journal.window.export.err.checksum.action = もう一度保存

journal.window.export.err.checksum.body = ダウンロードしたファイルが検証に通りませんでした。その場所にあった既存のファイルは変更していません。もう一度保存してください。

journal.window.export.err.checksum.title = 保存したファイルがジャーナルと一致しませんでした

journal.window.export.err.copy.unconfirmed.action = 現在のコピーを確認

journal.window.export.err.copy.unconfirmed.body = これがまだ同じ準備済みのコピーか確認できなかったため、未完了の保存を破棄し、その場所にあった既存のファイルは変更していません。もう一度保存する前に現在のコピーを確認してください。

journal.window.export.err.copy.unconfirmed.title = この準備済みのコピーを確認できませんでした

journal.window.export.err.dest.write.body = ドライブの接続が切れたか、書き込みが拒否されました。進行状況をそこへ保存できませんでした。ドライブを再接続するか、別の場所を選んでください。

journal.window.export.err.dest.write.title = 選択したドライブへの書き込みを完了できませんでした

journal.window.export.err.download.body = 準備済みのZIPがないか、読み取れません。新しいコピーを準備してください。何度も起きる場合は、ヘルプを参照してください。

journal.window.export.err.download.title = このコピーをダウンロードできませんでした

journal.window.export.err.erased.body = ゴミ箱から項目が完全に消去されたため、先に準備したコピーは削除されました。準備できたら新しいコピーを準備してください。

journal.window.export.err.erased.title = ゴミ箱からの消去に伴い、準備済みのコピーを削除しました

journal.window.export.err.expired.action = 新しいコピーを準備

journal.window.export.err.expired.body = このコピーは24時間使われなかったため、空き容量を確保するために削除されました。準備できたら新しいコピーを準備してください。

journal.window.export.err.expired.title = 準備済みのコピーは期限切れです

journal.window.export.err.generic.body = 準備が中断されたため、不完全なZIPは残していません。もう一度お試しください。再度停止する場合は、ヘルプを参照してください。

journal.window.export.err.generic.title = このコピーを準備できませんでした

journal.window.export.err.no.space.action = 処理済みメディアを除いたコピーを選択

journal.window.export.err.no.space.macos = 不完全なコピーを削除し、空き容量を確保しました。処理済みメディアを除いたコピーを試すか、macのjournalアプリにある管理者のターミナルから外付けドライブへエクスポートしてください。

journal.window.export.err.no.space.macos.light = 不完全なコピーを削除し、空き容量を確保しました。{ $drive }の空き容量を増やすか、macのjournalアプリにある管理者のターミナルから外付けドライブへエクスポートしてください。

journal.window.export.err.no.space.other = 不完全なコピーを削除し、空き容量を確保しました。処理済みメディアを除いたコピーを試すか、ジャーナルがあるコンピューターのターミナルから外付けドライブへエクスポートしてください。

journal.window.export.err.no.space.other.light = 不完全なコピーを削除し、空き容量を確保しました。{ $drive }の空き容量を増やすか、ジャーナルがあるコンピューターのターミナルから外付けドライブへエクスポートしてください。

journal.window.export.err.no.space.title = { $drive }の空き容量が足りません

journal.window.export.err.revoked.body = ジャーナルがこのデバイスを受け入れなくなったため、転送を停止し、準備済みのコピーを削除しました。このデバイスをもう一度ペアリングしてから、新しいコピーを準備してください。

journal.window.export.err.revoked.title = このデバイスからジャーナルに接続できません

journal.window.export.err.source.changed.action = もう一度準備

journal.window.export.err.source.changed.body = 圧縮が終わる前にジャーナルの内容が変わったため、不完全なZIPは残していません。もう一度準備してください。

journal.window.export.err.source.changed.title = 圧縮中にジャーナルが変わりました

journal.window.export.files.count = { $count ->
   *[other] { $count }個のファイル
}

journal.window.export.files.formatted = { $quantity ->
   *[other] { $count }個のファイル
}

journal.window.export.measuring.initial = ジャーナルの中身を数えています。大きい場合は時間がかかることがあります。

journal.window.export.mode.full.label = 完全なコピー

journal.window.export.mode.full.restore = このコピーを復元すると、現在の状態のジャーナルが戻ります。このジャーナルにある録音の再生と再処理も含まれます。

journal.window.export.mode.full.summary = このジャーナルに現在あるものすべて: 日ごとのデータ、要約、エンティティ、分野、文字起こし、元の音声と動画、写真、インポート、設定、認証情報。

journal.window.export.mode.group.label = コピーの形式

journal.window.export.mode.light.label = 処理済みメディアなし

journal.window.export.mode.light.restore = バックアップにもない限り、除外した音声と動画は再生も再処理もできません。

journal.window.export.mode.light.summary = ジャーナルがすでに処理した音声と動画を除外します。設定と認証情報を含め、それ以外はすべて残ります。

journal.window.export.mode.needs.space = 空き容量が足りません

journal.window.export.mode.savings = 処理済みの音声と動画を{ $size }分含めません

journal.window.export.move.step1 = このコピーを保存またはダウンロードし、完了したことを確認します（最新のsolstoneアプリで「コピーを保存…」を使うと検証されます。それ以外の場合はSHA-256チェックサムを確認してください）。

journal.window.export.move.step2 = 新しいジャーナルを起動する前に、古いジャーナルを停止します。両方を同時に実行しないでください。

journal.window.export.move.step3 = 新しいコンピューターでZIPを展開し、ジャーナルのセットアップでそのフォルダを選びます。最近の数日分と、ネットワークやバックアップの状態を確認します。

journal.window.export.move.step4 = 新しいジャーナルが問題なく動作したら、一時的なZIPを削除し、古いコピーの運用を終了します。

journal.window.export.move.summary = ジャーナルを新しいコンピューターへ移行する場合

journal.window.export.offload.degraded.body = 一部の古い録音はバックアップにしかなく、このZIPには入っていない可能性があります。バックアップを残し、このジャーナルの利用を終了する前にヘルプを参照してください。

journal.window.export.offload.degraded.title = バックアップへ移動したデータの控えを完全には読み取れませんでした

journal.window.export.offload.healthy.body = バックアップへ移動した{ $size }分の録音はこのジャーナルになく、このZIPにも入りません。バックアップ設定と移動の控えは含まれるため、バックアップと復旧キーがあれば、復元したジャーナルでそれらの日のデータを取り戻せます。

journal.window.export.offload.healthy.link = 先にバックアップから日ごとのデータを復元

journal.window.export.offload.healthy.title = { $days }分の古い録音はバックアップにしかありません

journal.window.export.offload.paused.body = バックアップへ移動した{ $size }分の録音はこのジャーナルになく、このZIPにも入りません。現在バックアップは一時停止中のため、このジャーナルの利用を終了する前に、バックアップを再開するか、バックアップの状態を確認してください。

journal.window.export.offload.paused.title = { $days }分の古い録音は一時停止中のバックアップにしかありません

journal.window.export.offload.unconfirmed.body = バックアップへ移動した{ $size }分の録音はこのジャーナルになく、このZIPにも入りません。バックアップから復元できるかを、ジャーナルでは確認できません。このジャーナルの利用を終了する前に、バックアップ画面を開いて復元を試してください。

journal.window.export.offload.unconfirmed.title = { $days }分の古い録音を復元できるか確認できませんでした

journal.window.export.offload.unreachable.body = バックアップへ移動した{ $size }分の録音はこのジャーナルになく、このZIPにも入りません。現在バックアップに接続できないため、このジャーナルの利用を終了する前にバックアップを確認してください。

journal.window.export.offload.unreachable.title = { $days }分の古い録音は接続できないバックアップにしかありません

journal.window.export.open.backup = バックアップ画面を開く

journal.window.export.preparing.background = ジャーナルはバックグラウンドで準備します。このウィンドウを閉じるかこのページを離れても、準備できたら戻れます。

journal.window.export.preparing.cancel = 準備をキャンセル

journal.window.export.preparing.cancelling = キャンセルして空き容量を確保しています…

journal.window.export.preparing.full = 完全なコピーを準備中

journal.window.export.preparing.light = 処理済みメディアを除いたコピーを準備中

journal.window.export.preparing.progress = { $done } / { $total }圧縮済み · { $files_done } / { $files_total }

journal.window.export.preparing.scanning = 圧縮前にジャーナルを確認しています…

journal.window.export.preparing.verifying = 準備済みのコピーを確認しています…

journal.window.export.ready.changed.body = このコピーをダウンロードすることも、破棄して新しいコピーを準備することもできます。

journal.window.export.ready.changed.title = このコピーを準備したあとでジャーナルが変わりました

journal.window.export.ready.checksum.copied = コピーしました

journal.window.export.ready.checksum.copy = チェックサムをコピー

journal.window.export.ready.contents.full = 含まれるもの: { $days }、{ $files }、このジャーナルにある元の音声と動画、写真、残したインポート、設定、認証情報。

journal.window.export.ready.contents.light = 含まれるもの: { $days }、{ $files }、文字起こし、要約、写真、残したインポート、未処理のメディア、設定、認証情報。含めないもの: 処理済みの音声と動画{ $omitted_size }分（{ $omitted_files }）。

journal.window.export.ready.contents.summary = このコピーの中身を確認

journal.window.export.ready.credentials = このコピーには設定と認証情報が含まれます。保存したファイルは秘密鍵と同じように扱い、保存したら準備済みのコピーを破棄してください。使われていないコピーは、24時間操作がないと自動で削除されます。

journal.window.export.ready.discard = コピーを破棄

journal.window.export.ready.discard.active = 現在ダウンロード中です。破棄する前に転送を停止するか、完了するまでお待ちください。

journal.window.export.ready.discard.keep = 残す

journal.window.export.ready.discard.prompt = この準備済みのコピーを破棄し、{ $drive }の空き容量を{ $size }確保しますか？

journal.window.export.ready.discarded.body = { $drive }の空き容量を{ $size }確保しました。

journal.window.export.ready.discarded.title = 準備済みのコピーを破棄しました

journal.window.export.ready.download = コピーをダウンロード

journal.window.export.ready.meta = { $mode } · { $size } · { $when }に準備

journal.window.export.ready.meta.dated = { $mode } · { $size } · { $day } { $time }に準備

journal.window.export.ready.save = コピーを保存…

journal.window.export.ready.title = コピーの準備完了

journal.window.export.sized.counting.again = { $measured_at }に集計 · { $days } · { $files }。もう一度数えています。

journal.window.export.sized.on.date = { $measured_at }に集計 · { $days } · { $files }

journal.window.export.space.both.macos = { $drive }の空き容量は{ $free }です。小さい方のコピーを準備する場合でも約{ $light }必要です。{ $drive }の空き容量を増やすか、macのjournalアプリにある管理者のターミナルから外付けドライブへエクスポートしてください。

journal.window.export.space.both.other = { $drive }の空き容量は{ $free }です。小さい方のコピーを準備する場合でも約{ $light }必要です。{ $drive }の空き容量を増やすか、ジャーナルがあるコンピューターのターミナルから外付けドライブへエクスポートしてください。

journal.window.export.space.both.title = { $drive }の空き容量が足りません

journal.window.export.space.choose.another = 別の場所を選択

journal.window.export.space.cli.macos = ジャーナルを実行しているmacでjournalアプリのjournalメニューから「管理者のターミナルを開く」を選び、次を実行します（ジャーナルがあるコンピューターに2つ目のコピーを作らず、外付けドライブへ書き込みます）:

journal.window.export.space.cli.other = ジャーナルを実行しているコンピューターのターミナルで、次を実行します（ジャーナルがあるコンピューターに2つ目のコピーを作らず、外付けドライブへ書き込みます）:

journal.window.export.space.cli.summary = 外付けドライブへエクスポート

journal.window.export.space.device.desktop.body = このコピーは{ $needed }あり、そのドライブの空き容量は{ $free }です。別のドライブを選ぶか、処理済みメディアを除いたコピー（{ $light }）を準備してください。

journal.window.export.space.device.desktop.body.light = このコピーは{ $needed }あり、そのドライブの空き容量は{ $free }です。空き容量の多い別のドライブを選んでください。

journal.window.export.space.device.desktop.title = 選択したドライブの空き容量が足りません

journal.window.export.space.device.mobile.body = このコピーは{ $needed }あり、このデバイスの空き容量は{ $free }です。処理済みメディアを除いたコピー（{ $light }）を選ぶか、外付けドライブに保存するか、コンピューターからダウンロードしてください。

journal.window.export.space.device.mobile.body.light = このコピーは{ $needed }あり、このデバイスの空き容量は{ $free }です。空き容量を増やすか、外付けドライブに保存するか、コンピューターからダウンロードしてください。

journal.window.export.space.device.mobile.title = このデバイスの空き容量が足りません

journal.window.export.space.ok = { $drive }: 空き{ $free } · このコピーの準備に約{ $needed }必要

journal.window.export.space.switch.light = 処理済みメディアなしに切り替え

journal.window.export.space.tight.macos = 完全なコピーを準備するには{ $drive }に約{ $needed }必要ですが、空き容量は{ $free }です。ここでは処理済みメディアを除いたコピー（{ $light }）を準備できます。または、macのjournalアプリにある管理者のターミナルから完全なコピーを外付けドライブへ書き出せます。

journal.window.export.space.tight.other = 完全なコピーを準備するには{ $drive }に約{ $needed }必要ですが、空き容量は{ $free }です。ここでは処理済みメディアを除いたコピー（{ $light }）を準備できます。または、ジャーナルがあるコンピューターのターミナルから完全なコピーを外付けドライブへ書き出せます。

journal.window.export.space.tight.title = { $drive }に完全なコピー用の十分な空き容量がありません

journal.window.export.subtitle = 手元に残したり別のコンピューターへ移行したりするための、ジャーナルの持ち運べるZIPを作成します。

journal.window.export.title = エクスポート

journal.window.export.transfer.awake = 保存中は、このコンピューターをスリープさせないようにしています。

journal.window.export.transfer.cancel = 保存をキャンセル

journal.window.export.transfer.cleanup.body = 保存したコピーを検証しました。準備済みのコピーを削除すると、ディスクの空き容量が増え、認証情報の余分なコピーもなくなります。

journal.window.export.transfer.cleanup.discard = 準備済みのコピーを破棄

journal.window.export.transfer.cleanup.keep = 24時間残す

journal.window.export.transfer.cleanup.title = 今すぐ{ $drive }の空き容量を{ $size }確保しますか？

journal.window.export.transfer.destination = 保存先: { $dest }

journal.window.export.transfer.handed.body = 「ファイル」アプリで保存が完了したことを確認してから、ここで準備済みのコピーを破棄して空き容量を確保してください。

journal.window.export.transfer.handed.provider.body = 選択した場所で保存が完了したことを確認してから、ここで準備済みのコピーを破棄して空き容量を確保してください。

journal.window.export.transfer.handed.provider.title = 選択した場所へコピーを渡しました

journal.window.export.transfer.handed.title = 「ファイル」アプリへコピーを渡しました

journal.window.export.transfer.mobile.keep.open = 大容量の転送中はsolstoneアプリを開いたままにするか、一時停止してあとで再開してください。

journal.window.export.transfer.pause = 一時停止

journal.window.export.transfer.paused.body = これまでに{ $done } / { $total }を保存しました。進行状況はこのデバイスに保存されているため、続きから再開できます。

journal.window.export.transfer.paused.disconnected = ジャーナルとの接続が切れました。接続が戻ったら、「転送を再開」を選択してください。

journal.window.export.transfer.paused.relay = リレーに切り替わりました。ローカルネットワーク外では、大容量の転送に時間がかかります。

journal.window.export.transfer.paused.title = 転送を一時停止しました

journal.window.export.transfer.progress.lan = { $done } / { $total } · { $rate } · ローカルネットワーク経由

journal.window.export.transfer.progress.plain = { $done } / { $total }

journal.window.export.transfer.progress.relay = { $done } / { $total } · { $rate } · リレー経由

journal.window.export.transfer.resume = 転送を再開

journal.window.export.transfer.reveal.explorer = エクスプローラーで表示

journal.window.export.transfer.reveal.files = 「ファイル」で表示

journal.window.export.transfer.reveal.finder = Finderに表示

journal.window.export.transfer.rolling = 転送中、このコピーは準備済みのまま残ります。

journal.window.export.transfer.saved.body = { $size }を保存し、ジャーナルのチェックサムと一致することを検証しました。

journal.window.export.transfer.saved.title = コピーを保存して検証しました

journal.window.export.transfer.saving.computer = このコンピューターへ保存中

journal.window.export.transfer.saving.device = このデバイスへ保存中

journal.window.export.transfer.saving.mac = このmacへ保存中

journal.window.export.transfer.verifying = 保存したファイルを確認しています…

journal.window.health.accessible.label.active = アクティブ

journal.window.health.accessible.label.none = なし

journal.window.health.accessible.label.services.all.running = サービス: すべて実行中

journal.window.health.accessible.label.services.need.attention = サービス: 要確認

journal.window.health.accessible.label.services.status.unavailable = サービス: 状態を確認できません

journal.window.health.accessible.label.services.warning = サービス: 警告

journal.window.health.accessible.label.stale = 古くなっています

journal.window.health.accessible.label.stale.not.responding = 古くなっています、応答がありません

journal.window.health.accessible.name.health.loading = システムの状態: 読み込み中

journal.window.health.accessible.name.health.summary.metrics = システムの状態の概要指標

journal.window.health.accessible.name.queues.loading = 順番待ち: 読み込み中

journal.window.health.accessible.name.schedules.loading = スケジュール: 読み込み中

journal.window.health.accessible.name.services.loading = サービス: 読み込み中

journal.window.health.accessible.name.set.aside.work.pages = 別に取り分けた作業のページ

journal.window.health.accessible.name.status.loading = 状態: 読み込み中

journal.window.health.accessible.name.status.summary.metrics = 状態の概要指標

journal.window.health.accessible.name.tasks.loading = タスク: 読み込み中

journal.window.health.accessible.name.thinking.loading = 思考: 読み込み中

journal.window.health.action.a.required.field.is.missing = 必須の入力欄が未入力です。

journal.window.health.action.import.retry.from.stage.stage.will.be.available.in = { $slot1 }{ $slot2 }段階{ $stage }からのインポート再試行は、今後のアップデートで利用できるようになります

journal.window.health.action.import.retry.will.be.available.in.a.future.update = インポートの再試行は、今後のアップデートで利用できるようになります

journal.window.health.action.missing.day = { $slot1 }がありません

journal.window.health.action.missing.import.id = { $slot1 }がありません

journal.window.health.action.missing.unit = { $slot1 }がありません

journal.window.health.action.no.model.is.chosen.yet.choose.one.in.thinking = まだモデルが選ばれていません。思考ページで選んでから、もう一度お試しください。

journal.window.health.action.one.of.those.values.couldn.t.be.used = その値の1つは使えませんでした。

journal.window.health.action.pause.backfill.save.failed = 現在、その設定を保存できません。

journal.window.health.action.reprocess.failed.cause = 再処理に失敗しました:{ $slot1 }{ $cause }

journal.window.health.action.retry.identity.invalid = 再試行の識別子が無効です

journal.window.health.action.retry.record.unrecognized = 再試行のレコードを認識できません

journal.window.health.action.saved.request.could.not.be.read = 保存された依頼を読み取れませんでした

journal.window.health.action.that.day.couldn.t.be.used = その日は使えませんでした。

journal.window.health.action.that.work.has.changed.since.this.list.was.checked = このリストを確認したあとで作業が変わりました。状態を更新しています。

journal.window.health.action.that.work.is.no.longer.set.aside = その作業はもう別に取り分けられていません

journal.window.health.action.the.background.service.could.not.be.reached.the.safety = バックグラウンドサービスに接続できませんでした。安全のための保留はそのままです。

journal.window.health.action.the.retry.could.not.be.checked = 再試行を確認できませんでした。

journal.window.health.action.the.safety.hold.is.still.in.place.checking.the = 安全のための保留はそのままです。ジャーナルの状態をもう一度確認しています。

journal.window.health.action.the.source.still.cannot.be.read.as.usable.media = 元のファイルをまだ利用可能なメディアとして読み取れません。もう一度試す前に差し替えてください。

journal.window.health.action.this.work.is.still.held.after.checking.its.source = ソースを確認したあとも、この作業は保留中です

journal.window.health.action.unknown.reprocess.flavor = 不明な再処理の種類

journal.window.health.action.you.can.only.reprocess.past.days.today.and.future = 再処理できるのは過去の日だけです。今日と未来の日はまだ準備ができていません。

journal.window.health.action.your.request.is.saved.it.will.run.when.your = 依頼は保存されています。ジャーナルのバックグラウンドサービスが起動すると実行されます。

journal.window.health.action.your.retry.request.is.saved.the.journal.will.check = 再試行の依頼は保存されています。ジャーナルが再試行前にこの作業を確認します。

journal.window.health.agent.errors.many = 今日のエラー

journal.window.health.agent.errors.one = 今日のエラー

journal.window.health.backlog.action.process.now = この日を優先

journal.window.health.backlog.action.redo.scratch = まとめの文章を作り直す

journal.window.health.backlog.bucket.description = 一部の日は自動で再試行します。ほかの日は操作が必要です。各日に現在の状態が表示されます。

journal.window.health.backlog.bucket.heading = 手助けが必要な日

journal.window.health.backlog.catching.up.day = { $day }はまだ遅れを取り戻しています →

journal.window.health.backlog.confirm.redo.scratch = この日を最初からやり直しますか？ すでに完了した部分もやり直すため、その分時間がかかります。

journal.window.health.backlog.day.badge = 止まっています

journal.window.health.backlog.media.error = 現在、待機中のメディアを確認できません。

journal.window.health.backlog.media.segments = { $quantity ->
   *[other] メディア処理待ちの区間が{ $count }個
}

journal.window.health.backlog.queued.feedback = 依頼を保存しました。今日の作業が先に処理されます。

journal.window.health.backlog.scope = 最近の日

journal.window.health.backlog.search.edges.failed = 繰り返し試しても、検索のつながり情報の更新を完了できませんでした。

journal.window.health.backlog.search.prune.guarded = { $quantity ->
   *[other] 索引済みの{ $indexed }日のうち{ $gone }日が現在ジャーナルにありませんが、検索にはまだそれらの項目が残っています。
}

journal.window.health.backlog.search.prune.guarded.generic = 現在ジャーナルにない日の項目が、検索にまだ残っています。

journal.window.health.backlog.search.review.integrity = ジャーナルの整合性で確認

journal.window.health.backlog.verdict.scoped = { $scope }: { $verdict }

journal.window.health.backlog.verdict.with.waiting.link = { $verdict } { $waiting_link_start }待機中の項目を見る →{ $waiting_link_end }

journal.window.health.brain.brain.record.unavailable = 頭脳の項目は利用できません

journal.window.health.brain.check.again = もう一度確認

journal.window.health.brain.thinking.status.unavailable = 思考の状態を確認できません

journal.window.health.brain.unknown = 不明

journal.window.health.button.label.allow.older.work = 以前の作業を許可

journal.window.health.button.label.back.to.dashboard = ← ダッシュボードへ戻る

journal.window.health.button.label.check.again = もう一度確認

journal.window.health.button.label.clear = クリア

journal.window.health.button.label.export = エクスポート

journal.window.health.button.label.follow = 追従

journal.window.health.button.label.next = 次へ

journal.window.health.button.label.previous = 前へ

journal.window.health.button.label.try.again = 再試行

journal.window.health.capture.audio.quiet = 静か

journal.window.health.capture.audio.sounds = { $quantity ->
   *[other] { $count }件の音を検出
}

journal.window.health.capture.audio.sounds.saving = { $quantity ->
   *[other] { $count }件の音を検出 · 保存中
}

journal.window.health.capture.screen.displays = { $quantity ->
   *[other] ディスプレイ{ $count }台を受け取り中、約{ $minute_quantity ->
       *[other] { $minutes }分
    }
}

journal.window.health.capture.terminal.snapshots = { $quantity ->
   *[other] スナップショット{ $count }枚を追加中、約{ $minute_quantity ->
       *[other] { $minutes }分
    }
}

journal.window.health.device.activity.last.added = 最後にデータを追加: { $age }

journal.window.health.device.activity.last.reported = 最後の連絡: { $age }

journal.window.health.device.activity.paired = ペアリング: { $age }

journal.window.health.device.capture.idle = { $seconds_quantity ->
   *[other] 操作なし: { $seconds }秒
}

journal.window.health.device.capture.offline.adding = { $device }がジャーナルにデータを追加しています。

journal.window.health.device.capture.offline.last.added = { $device }が最後にジャーナルへデータを追加したのは{ $age }です。

journal.window.health.device.delivery.last.known = 直近の状態: { $status }

journal.window.health.device.delivery.unavailable = 受け渡しの状態を確認できませんでした。

journal.window.health.device.delivery.unavailable.checked = 受け渡しの状態を確認できませんでした。最後に確認できた日時: { $checked_at }。

journal.window.health.device.delivery.unavailable.checked.rows = 受け渡しの状態を確認できませんでした。最後に確認できた日時: { $checked_at }。下の行はそのときの確認結果です。

journal.window.health.device.delivery.unavailable.rows = 受け渡しの状態を確認できませんでした。下の行はそのときの確認結果です。

journal.window.health.device.processing.queued = { $queue_quantity ->
   *[other] 順番待ち: { $queued }件
}

journal.window.health.device.processing.running.and.queued = { $running_quantity ->
   *[other] 実行中（{ $running }件、+{ $queue_quantity ->
       *[other] { $queued }件順番待ち
    }）
}

journal.window.health.device.processing.running.count = { $running_quantity ->
   *[other] 実行中（{ $running }件）
}

journal.window.health.device.processing.running.with.queue = { $queue_quantity ->
   *[other] 実行中（+{ $queued }件順番待ち）
}

journal.window.health.device.source.technical.details = 技術的な詳細: { $source }

journal.window.health.device.upload.count = { $quantity ->
   *[other] { $count }件のアップロードが受け付けられませんでした
}

journal.window.health.device.upload.count.since = { $quantity ->
   *[other] { $day }以降に{ $count }件のアップロードが受け付けられませんでした
}

journal.window.health.device.upload.count.source = { $quantity ->
   *[other] { $source }: { $count }件のアップロードが受け付けられませんでした
}

journal.window.health.device.upload.count.source.since = { $quantity ->
   *[other] { $source }: { $day }以降に{ $count }件のアップロードが受け付けられませんでした
}

journal.window.health.device.upload.reason.code = 理由コード: { $code }

journal.window.health.device.upload.unknown = アップロードが受け付けられませんでした

journal.window.health.device.upload.unknown.since = { $day }以降にアップロードが受け付けられませんでした

journal.window.health.device.upload.unknown.source = { $source }: アップロードが受け付けられませんでした

journal.window.health.device.upload.unknown.source.since = { $source }: { $day }以降にアップロードが受け付けられませんでした

journal.window.health.devices.recently.quiet = 最近は送信なし

journal.window.health.disclosure.label.inspection.details = 点検の詳細

journal.window.health.disclosure.label.review.items.on.hold = 別に取り分けた項目を確認

journal.window.health.errors.advice.import = インポートに失敗しました。元のファイルを確認して再試行するか、{ $log_link_start }ファイルインポーターのログを表示{ $log_link_end }してください。

journal.window.health.errors.advice.import.stage = { $stage }でインポートに失敗しました。元のファイルを確認して再試行するか、{ $log_link_start }ファイルインポーターのログを表示{ $log_link_end }してください。

journal.window.health.errors.advice.service = サービスエラーを検出しました。詳細は{ $log_link_start }システムマネージャーのログを表示{ $log_link_end }してください。

journal.window.health.errors.advice.thinking = 思考のエラーは通常、次回の実行で解消します。詳細は{ $log_link_start }モデルの実行環境のログを表示{ $log_link_end }してください。

journal.window.health.errors.filter.day = { $day }のエラーを表示中

journal.window.health.errors.filter.day.talent = { $day }の{ $talent }のエラーを表示中

journal.window.health.errors.filter.today = 今日のエラーを表示中

journal.window.health.errors.filter.today.talent = 今日の{ $talent }のエラーを表示中

journal.window.health.glance.catching.up = { $quantity ->
   *[other] バックグラウンドで{ $count }件のタスクの遅れを取り戻しています。最終更新: { $age }。
}

journal.window.health.glance.checkin.stale = { $run }でのジャーナルの実行からの連絡が止まりました。

journal.window.health.glance.checkins.stale = { $quantity ->
   *[other] { $count }件のジャーナルの実行からの連絡が止まりました: { $runs }。
}

journal.window.health.glance.device.failing = ジャーナルが{ $device }からのアップロードを受け付けられませんでした。

journal.window.health.glance.device.security = { $device }上のsolstoneアプリにセキュリティアップデートが必要です。

journal.window.health.glance.device.silent = { $device }から{ $age }の間、ジャーナルにデータが追加されていません。

journal.window.health.glance.device.silent.no.age = { $device }から最近、ジャーナルにデータが追加されていません。

journal.window.health.glance.devices.count.many = { $quantity ->
   *[other] { $count }台のデバイスがジャーナルにデータを追加しています。
}

journal.window.health.glance.devices.empty.no.devices.are.paired.yet = まだペアリング済みのデバイスはありません。

journal.window.health.glance.devices.failing = { $quantity ->
   *[other] ジャーナルが{ $count }台のデバイスからのアップロードを受け付けられませんでした: { $devices }。
}

journal.window.health.glance.devices.inspect = デバイスを調べる

journal.window.health.glance.devices.manage.manage.in.network = ネットワークで管理 →

journal.window.health.glance.devices.not.adding.recently = 確認が必要です

journal.window.health.glance.devices.pair.pair.a.device = デバイスをペアリング →

journal.window.health.glance.devices.security = { $quantity ->
   *[other] { $count }台のデバイス上のsolstoneアプリにセキュリティアップデートが必要です: { $devices }。
}

journal.window.health.glance.devices.see.see.your.devices.in.network = ネットワークでデバイスを表示 →

journal.window.health.glance.devices.silent = { $quantity ->
   *[other] { $count }台のデバイスから最近、ジャーナルにデータが追加されていません: { $devices }。
}

journal.window.health.glance.glance.checking.checking.where.your.journal.stands = ジャーナルの状態を確認しています…

journal.window.health.glance.glance.client.one.of.your.devices.hasn.t = デバイスの1台から最近、ジャーナルに連絡がありません。

journal.window.health.glance.glance.devices.delivery.from.some.of.your.devices = 一部のデバイスからの受け渡しの状態は、現在わかりません。

journal.window.health.glance.glance.devices.your.devices.delivery.status.is.unavailable = 現在、デバイスの受け渡しの状態を確認できません。

journal.window.health.glance.glance.services.the.journal.s.services.couldn.t = ジャーナルのサービスに接続できませんでした。ジャーナルが実行中であることを確認してください。

journal.window.health.glance.glance.work.queued.work.status.is.unavailable.right = 現在、順番待ちの作業の状態を確認できません。

journal.window.health.glance.glance.work.some.queued.work.is.on.hold = 順番待ちの一部の作業は、安全チェックのため保留中です。

journal.window.health.glance.integrity.action = 整合性を確認

journal.window.health.glance.integrity.attention = { $quantity ->
   *[other] ジャーナルの整合性に関する問題が{ $count }件あり、確認が必要です。
}

journal.window.health.glance.integrity.incomplete = 前回のジャーナルの整合性チェックは完了しませんでした。

journal.window.health.glance.integrity.unavailable = 前回のジャーナルの整合性チェックを読み取れませんでした。

journal.window.health.glance.observe.local.your.journal.s.computer.isn.t = ジャーナルのコンピューターからまだ報告がありません。

journal.window.health.glance.observe.unknown.can.t.identify.your.journal.s = ジャーナルのコンピューターをまだ特定できません。

journal.window.health.glance.service.attention = 1件のサービスの確認が必要です: { $services }。

journal.window.health.glance.services.attention = { $quantity ->
   *[other] { $count }件のサービスの確認が必要です: { $services }。
}

journal.window.health.glance.work.retry = { $quantity ->
   *[other] 別に取り分けた{ $count }件の項目を再試行できます。
}

journal.window.health.heading.checking.device.activity = デバイスのアクティビティを確認しています…

journal.window.health.heading.device.activity.is.unavailable.right.now = デバイスのアクティビティは、今は利用できません。

journal.window.health.heading.health.state.couldn.t.be.loaded = システムの状態を読み込めませんでした

journal.window.health.heading.no.device.is.reporting.live.activity = 今、リアルタイムのアクティビティを報告しているデバイスはありません。

journal.window.health.heading.no.devices.are.linked.to.your = まだジャーナルにリンク済みのデバイスはありません。

journal.window.health.heading.status.state.couldn.t.be.loaded = 状態を読み込めませんでした

journal.window.health.history.caught.up.since = { $day }以降の履歴はすべて最新です

journal.window.health.history.cost.consent = それより前の区間{ $recordings }個、日ごとの出力{ $day_outputs }件、アクティビティ{ $activities }件を完了するには選択したモデルを使い、プロバイダーから追加料金がかかる場合があります。今日の作業が先に処理されます。

journal.window.health.history.left.excluded = この件数にはインポート、別に取り分けた項目、直近1週間は含まれていません。

journal.window.health.history.left.outputs = { $quantity ->
   *[other] 日ごとの出力の残り{ $count }件
}

journal.window.health.history.left.segments = { $quantity ->
   *[other] 区間の残り{ $count }個
}

journal.window.health.history.rate.hourly = 1時間あたり約{ $rate }件

journal.window.health.history.summary.current = { $through_day }までの日: { $metrics }。

journal.window.health.history.summary.stale = 前回の確認時点での{ $through_day }までの日: { $metrics }。

journal.window.health.importer.open.import = インポートを開く

journal.window.health.integrity.action.check.from.start = 最初から確認

journal.window.health.integrity.action.check.now = 今すぐ確認

journal.window.health.integrity.action.checking = 確認しています…

journal.window.health.integrity.action.failed = 現在、その操作を完了できません。もう一度お試しください。

journal.window.health.integrity.action.finish.check = 確認を完了

journal.window.health.integrity.action.run.check.now = 今すぐ確認を実行

journal.window.health.integrity.action.verify.originals = 元のファイルを検証

journal.window.health.integrity.action.verifying.originals = 元のファイルを検証しています…

journal.window.health.integrity.action.working = 処理しています…

journal.window.health.integrity.badge.incomplete = 未完了

journal.window.health.integrity.badge.maintenance = メンテナンス

journal.window.health.integrity.badge.needs.attention = 要確認

journal.window.health.integrity.badge.not.checked = 未確認

journal.window.health.integrity.badge.ok = OK

journal.window.health.integrity.badge.unavailable = 利用不可

journal.window.health.integrity.check.failed = 現在、整合性チェックを実行できません。もう一度お試しください。

journal.window.health.integrity.coverage.body = 設定、使われなくなったエンティティと分野の項目、分野の定義、保存済みの文字起こしとログのファイル（1行ずつ）、検索の索引の状態、取り分けた受信ファイル、ディスクの空き容量、想定される元のファイルが存在して空でないかを確認します。ディスク上の保存済みチェックサムを確認するには「元のファイルを検証」を実行してください。

journal.window.health.integrity.coverage.trigger = この確認の対象

journal.window.health.integrity.details.trigger = 詳細

journal.window.health.integrity.facets.activities = { $quantity ->
   *[other] アクティビティ{ $count }件
}

journal.window.health.integrity.facets.body = 分野を追加すると表示に戻ります。ゴミ箱へ移動すると保存されていた中身も一緒に移動しますが、消去日まではゴミ箱から復元できます。

journal.window.health.integrity.facets.files = { $quantity ->
   *[other] { $count }個のファイル
}

journal.window.health.integrity.facets.fold = { $quantity ->
   *[other] 残っている分野フォルダ{ $count }個
}

journal.window.health.integrity.facets.leftover.body = { $quantity ->
   *[other] いずれかの分野にアクティビティを分類できなかったときに、ジャーナルがこのフォルダを作りました。そのまま残すこともできます。ゴミ箱へ移動すると中身も一緒に移動しますが、消去日までは復元できます。
}

journal.window.health.integrity.facets.leftover.confirm.body = フォルダ「{ $facet }」とその中身をすべてゴミ箱へ移動します。毎日の文字起こしと元のファイルはそのまま残り、消去日まではフォルダを復元できます。

journal.window.health.integrity.facets.leftover.move.all = { $quantity ->
   *[other] { $count }件のアクティビティすべて
}

journal.window.health.integrity.facets.leftover.move.changed = 「{ $facet }」は変更されたか一時停止中になったため、何も移動しませんでした。分野をもう一度選んでください。

journal.window.health.integrity.facets.leftover.move.confirm.action = 「{ $facet }」へ移動

journal.window.health.integrity.facets.leftover.move.confirm.body = フォルダとほかのファイルは元の場所のままです。「{ $facet }」の読み取りを許可したエージェントは、移動したものも読めるようになります。エージェントに文字起こしへの新しいアクセス権は付きません。これらのアクティビティは、あとで別の分野へ移動できません。

journal.window.health.integrity.facets.leftover.move.confirm.cancel = そのままにする

journal.window.health.integrity.facets.leftover.move.confirm.title = { $quantity ->
   *[other] アクティビティ{ $count }件を「{ $facet }」へ移動しますか？
}

journal.window.health.integrity.facets.leftover.move.conflicts = { $quantity ->
   *[other] アクティビティ{ $count }件はフォルダに残りました。通常は、同じ時刻の同じ種類のアクティビティがすでに「{ $facet }」にあるためです。そのまま残しても構いません。
}

journal.window.health.integrity.facets.leftover.move.done = { $quantity ->
   *[other] アクティビティ{ $count }件を「{ $facet }」へ移動しました。フォルダとほかのファイルは元の場所のままです。
}

journal.window.health.integrity.facets.leftover.move.facet.choose = 分野を選択

journal.window.health.integrity.facets.leftover.move.facet.label = 移動先

journal.window.health.integrity.facets.leftover.move.facet.missing = 先に分野を選んでください。

journal.window.health.integrity.facets.leftover.move.facet.none = アクティビティを受け取れる分野がありません。設定で追加するか、一時停止を解除してください。

journal.window.health.integrity.facets.leftover.move.gone = このフォルダは前回の確認後に変更されました。現在の内容を見るには、もう一度確認してください。

journal.window.health.integrity.facets.leftover.move.hidden = { $day } · 非表示

journal.window.health.integrity.facets.leftover.move.like = 「{ $facet }」へアクティビティを移動

journal.window.health.integrity.facets.leftover.move.load.failed = このフォルダのアクティビティを一覧表示できませんでした。もう一度お試しください。繰り返し起きる場合は、ヘルプを参照してください。

journal.window.health.integrity.facets.leftover.move.none.chosen = 先にアクティビティを1件以上選んでください。

journal.window.health.integrity.facets.leftover.move.none.left = このフォルダにアクティビティは残っていません。

journal.window.health.integrity.facets.leftover.move.open = 分野へアクティビティを移動

journal.window.health.integrity.facets.leftover.move.submit = アクティビティを移動

journal.window.health.integrity.facets.leftover.move.unfinished = 移動を完了できず、一部のアクティビティが両方の場所にある可能性があります。残りをもう一度「{ $facet }」へ移動してください。繰り返し起きる場合は、ヘルプを参照してください。

journal.window.health.integrity.facets.leftover.move.unread = { $quantity ->
   *[other] このフォルダの{ $count }日分の項目が破損しているため、そのアクティビティは移動できません。
}

journal.window.health.integrity.facets.leftover.name = フォルダ「{ $folder }」

journal.window.health.integrity.facets.leftover.title = { $quantity ->
   *[other] ジャーナルが作成したフォルダ{ $count }個
}

journal.window.health.integrity.facets.like = 分野「{ $facet }」と似た名前

journal.window.health.integrity.facets.like.muted = 一時停止中の分野「{ $facet }」と似た名前

journal.window.health.integrity.facets.newest = 最新: { $day }

journal.window.health.integrity.facets.title = { $quantity ->
   *[other] 設定にない分野がジャーナルに{ $count }個あります
}

journal.window.health.integrity.finding.checksum.mismatch.body.import = この保存済みのインポートファイルは、受け取ったときに保存したチェックサムと一致しなくなりました。バックアップからコピーを復元するか、元のファイルをもう一度インポートしてください。

journal.window.health.integrity.finding.checksum.mismatch.body.segment = この元のファイルは、受け取ったときに保存したチェックサムと一致しなくなりました。バックアップがあればコピーを復元するか、保存済みの文字起こしとテキストを残したまま変更されたファイルをゴミ箱へ移動してください。

journal.window.health.integrity.finding.checksum.mismatch.title = ディスク上の元のファイルが変更されました

journal.window.health.integrity.finding.damaged.core.body.config = ジャーナルの主な設定ファイルを正しく読み取れませんでした。バックアップがあれば復元してください。

journal.window.health.integrity.finding.damaged.core.body.entities.retired = 統合や削除をしたエンティティの項目を正しく読み取れませんでした。バックアップがあれば復元してください。

journal.window.health.integrity.finding.damaged.core.body.facet = 分野の定義ファイルを正しく読み取れませんでした。バックアップから復元するか、設定で分野を確認してください。

journal.window.health.integrity.finding.damaged.core.body.facets.retired = 統合や名前変更をした分野の項目を正しく読み取れませんでした。バックアップがあれば復元してください。

journal.window.health.integrity.finding.damaged.core.body.other = ジャーナルの項目を正しく読み取れませんでした。バックアップがあれば復元してください。

journal.window.health.integrity.finding.damaged.core.title = ジャーナルの項目ファイルを読み取れませんでした

journal.window.health.integrity.finding.damaged.transcript.action = { $quantity ->
   *[other] 破損した行を別に取り分ける
}

journal.window.health.integrity.finding.damaged.transcript.body.kept = { $valid_quantity ->
   *[other] 読み取れる行が{ $valid }行残っています。
}

journal.window.health.integrity.finding.damaged.transcript.body.kept.tail = { $valid_quantity ->
   *[other] ファイルの末尾が破損しています。読み取れる行が{ $valid }行残っています。
}

journal.window.health.integrity.finding.damaged.transcript.body.none = このファイルに読み取れる行はありませんでした。

journal.window.health.integrity.finding.damaged.transcript.confirm.action = 別に取り分ける

journal.window.health.integrity.finding.damaged.transcript.confirm.body = { $quantity ->
   *[other] 破損した行を同じフォルダ内の付属ファイルへ移動し、有効な行はすべて残します。何も削除されません。
}

journal.window.health.integrity.finding.damaged.transcript.confirm.title = { $quantity ->
   *[other] 破損した{ $count }行を別に取り分けますか？
}

journal.window.health.integrity.finding.damaged.transcript.detail = { $path } · 破損{ $damaged }行 · 有効{ $valid }行

journal.window.health.integrity.finding.damaged.transcript.done = { $quantity ->
   *[other] 破損した行を付属ファイルへ移動しました。
}

journal.window.health.integrity.finding.damaged.transcript.title = { $quantity ->
   *[other] 保存済みの文字起こしまたはログファイルに破損した行が{ $count }行あります
}

journal.window.health.integrity.finding.heal.recurrence.body = 修復が繰り返される場合、ジャーナルがあるドライブの故障や、別のプログラムによる同じフォルダの同期が原因の可能性があります。ドライブにエラーがないか確認し、ジャーナルのフォルダがクラウド同期フォルダ内にないことを確認してください。

journal.window.health.integrity.finding.heal.recurrence.title = 今週、ジャーナルの修復が2回以上必要になりました

journal.window.health.integrity.finding.low.disk.body = { $free }空き（使用率{ $used }%）。ドライブがいっぱいになると、新しい録音や検索の更新が止まることがあります。

journal.window.health.integrity.finding.low.disk.body.short = ドライブがいっぱいになると、新しい録音や検索の更新が止まることがあります。

journal.window.health.integrity.finding.low.disk.title = ジャーナルがある場所の空き容量が少なくなっています

journal.window.health.integrity.finding.missing.original.action = 見つからないものとして残す

journal.window.health.integrity.finding.missing.original.body = この元のファイルはディスク上になく、削除の控えもありません。保存済みの文字起こしとテキストはそのまま残ります。

journal.window.health.integrity.finding.missing.original.confirm.action = 見つからないものとして残す

journal.window.health.integrity.finding.missing.original.confirm.body = この項目のアラートを消去し、元のファイルがディスク上で見つからないことを残します。保存済みの文字起こしとテキストはそのまま残り、ストレージでは引き続き、削除の控えがない見つからないファイルとして数えられます。

journal.window.health.integrity.finding.missing.original.confirm.title = この元のファイルを見つからないものとして残しますか？

journal.window.health.integrity.finding.missing.original.done = 元のファイルを見つからないものとして残しました。

journal.window.health.integrity.finding.missing.original.title = 削除の控えがないまま元のファイルが見つかりません

journal.window.health.integrity.finding.quarantined.ingest.body = 自動で配置できなかったため、ジャーナルがこの受信ファイルを別に取り分けました。コピーをダウンロードして調べるか、ゴミ箱へ移動してください。

journal.window.health.integrity.finding.quarantined.ingest.confirm.body = { $file }をゴミ箱へ移動します。消去日までは復元できます。

journal.window.health.integrity.finding.quarantined.ingest.confirm.title = 取り分けたファイルをゴミ箱へ移動しますか？

journal.window.health.integrity.finding.quarantined.ingest.done = 取り分けたファイルをゴミ箱へ移動しました。

journal.window.health.integrity.finding.quarantined.ingest.download = コピーをダウンロード

journal.window.health.integrity.finding.quarantined.ingest.title = 受信ファイルを別に取り分けました

journal.window.health.integrity.finding.quarantined.ingest.trash = ゴミ箱へ移動

journal.window.health.integrity.finding.search.action.clear.removed = 外した検索項目を消去

journal.window.health.integrity.finding.search.action.rebuild = 検索を再構築

journal.window.health.integrity.finding.search.action.update = 今すぐ検索を更新

journal.window.health.integrity.finding.search.body.check.overdue = 最近の変更と削除が検索に反映されるように、検索の更新を実行してください。

journal.window.health.integrity.finding.search.body.edges.failed = 全文検索は引き続き動作しますが、つながり情報の更新に繰り返し失敗しました。

journal.window.health.integrity.finding.search.body.newer.generation = 検索がこの索引を更新し続けられるよう、ジャーナルをアップデートしてください。

journal.window.health.integrity.finding.search.body.prune.guarded = 多くの日が一度に見つからなくなったため、ドライブが未接続の場合に備えて検索に項目を残しています。意図的に外した日だと確認できたら消去してください。

journal.window.health.integrity.finding.search.body.rebuild = バックグラウンドでジャーナルから検索を再構築します。完了するまで検索は不完全になりますが、ジャーナルの中身は何も変わりません。

journal.window.health.integrity.finding.search.body.repeated.rebuild = 再構築が繰り返される場合、ジャーナルがあるドライブの故障や、別のプログラムによる同じフォルダの同期が原因の可能性があります。ドライブにエラーがないか確認し、ジャーナルのフォルダがクラウド同期フォルダ内にないことを確認してください。

journal.window.health.integrity.finding.search.queued = 検索の更新をバックグラウンドで順番待ちに入れました。この画面を離れても構いません。

journal.window.health.integrity.finding.search.running = 検索の更新はすでに実行中です。

journal.window.health.integrity.finding.search.title.check.overdue = 毎日の検索チェックが最近完了していません

journal.window.health.integrity.finding.search.title.edges.failed = 検索のつながり情報の更新を完了できませんでした

journal.window.health.integrity.finding.search.title.newer.generation = 検索の索引が、より新しいバージョンのジャーナルで書き込まれています

journal.window.health.integrity.finding.search.title.prune.guarded = 検索に、外された日の項目がまだ残っています

journal.window.health.integrity.finding.search.title.rebuild = 検索の更新を完了できませんでした

journal.window.health.integrity.finding.search.title.repeated.rebuild = 今週、検索の再構築が2回以上必要になりました

journal.window.health.integrity.finding.trash.original.action = 元のファイルをゴミ箱へ移動

journal.window.health.integrity.finding.trash.original.confirm.action = ゴミ箱へ移動

journal.window.health.integrity.finding.trash.original.confirm.body = { $file }をゴミ箱へ移動します。消去日までは復元できます。保存済みの文字起こしとテキストはそのまま残ります。

journal.window.health.integrity.finding.trash.original.confirm.title = 元のファイルをゴミ箱へ移動しますか？

journal.window.health.integrity.finding.trash.original.done = 元のファイルをゴミ箱へ移動しました。

journal.window.health.integrity.finding.trash.original.not.damaged = 何も移動しませんでした。ジャーナルが{ $file }をもう一度確認しましたが、破損していることを確認できませんでした。

journal.window.health.integrity.finding.trash.original.not.damaged.unlisted = 何も移動しませんでした。ジャーナルが{ $file }をもう一度確認しましたが、破損していることを確認できなかったため、このリストから外しました。

journal.window.health.integrity.finding.undeclared.facet.action.add = 設定に追加

journal.window.health.integrity.finding.undeclared.facet.action.trash = ゴミ箱へ移動

journal.window.health.integrity.finding.undeclared.facet.added = 分野「{ $facet }」を設定に追加しました。

journal.window.health.integrity.finding.undeclared.facet.confirm.body = 分野「{ $facet }」と保存されている中身をすべてゴミ箱へ移動します。毎日の文字起こしと元のファイルはそのまま残り、消去日まではゴミ箱から復元できます。

journal.window.health.integrity.finding.undeclared.facet.confirm.title = 「{ $facet }」をゴミ箱へ移動しますか？

journal.window.health.integrity.finding.undeclared.facet.trashed = 「{ $facet }」をゴミ箱へ移動しました。

journal.window.health.integrity.finding.zero.byte.body = この元のファイルはディスク上で0バイトのため、開ける中身がありません。バックアップがあればコピーを復元するか、ゴミ箱へ移動してください。保存済みの文字起こしとテキストはそのまま残ります。

journal.window.health.integrity.finding.zero.byte.body.stays = このファイルはディスク上で0バイトのため、開ける中身がありません。この区間用にジャーナルが残している元のファイルではないため、ここからはゴミ箱へ移動できません。バックアップがあればコピーを復元してください。

journal.window.health.integrity.finding.zero.byte.title = 空のファイル

journal.window.health.integrity.heading = ジャーナルの整合性

journal.window.health.integrity.headline.incomplete = 整合性チェックが完了しませんでした。

journal.window.health.integrity.headline.maintenance = { $quantity ->
   *[other] 確認が必要なメンテナンス項目が{ $count }件あります。
}

journal.window.health.integrity.headline.needs.attention = { $quantity ->
   *[other] 整合性に関する問題が{ $count }件あり、確認が必要です。
}

journal.window.health.integrity.headline.needs.attention.incomplete = { $quantity ->
   *[other] これまでに整合性に関する問題が{ $count }件見つかりました。{ $total_quantity ->
       *[other] { $total }日のうち{ $checked }日を確認した時点で停止しました。
    }
}

journal.window.health.integrity.headline.needs.attention.unreadable = { $quantity ->
   *[other] 整合性に関する問題が{ $count }件見つかり、{ $unreadable_quantity ->
       *[other] { $unreadable }日分を読み取れませんでした。
    }
}

journal.window.health.integrity.headline.not.checked = まだ整合性チェックは実行されていません。

journal.window.health.integrity.headline.ok.checksums.full = ジャーナルの項目は正常に見え、検証した元のファイルも一致しました。

journal.window.health.integrity.headline.ok.checksums.partial = ジャーナルの項目は正常に見え、検証した元のファイルも一致しました。

journal.window.health.integrity.headline.ok.routine = ジャーナルの項目は正常に見えます。

journal.window.health.integrity.headline.unavailable = 前回の整合性チェックを読み取れませんでした。

journal.window.health.integrity.link.open.backup = バックアップの状態を開く

journal.window.health.integrity.link.open.day = { $day }を開く

journal.window.health.integrity.link.open.facets = 分野の設定を開く

journal.window.health.integrity.link.open.import = インポートを開く

journal.window.health.integrity.link.open.storage = ストレージ設定を開く

journal.window.health.integrity.loading = ジャーナルの整合性を確認しています…

journal.window.health.integrity.maintenance.heading = メンテナンス

journal.window.health.integrity.maintenance.show.more = { $quantity ->
   *[other] メンテナンス項目をさらに{ $count }件表示
}

journal.window.health.integrity.meta.checked.days = { $quantity ->
   *[other] { $total }日のうち{ $checked }日を確認済み · { $when }。
}

journal.window.health.integrity.meta.checked.none = 確認する日はまだありません · { $when }。

journal.window.health.integrity.meta.disk.live = 現在のディスク確認で空き容量不足が報告されました。整合性チェックの結果はまだありません。

journal.window.health.integrity.meta.incomplete.both = { $total_quantity ->
   *[other] 停止するまでに{ $total }日のうち{ $checked }日を確認し、{ $quantity ->
       *[other] ディスクまたは権限のエラーにより{ $unreadable }日分を読み取れませんでした。
    }
}

journal.window.health.integrity.meta.incomplete.budget = { $total_quantity ->
   *[other] 時間の上限に達するまでに{ $total }日のうち{ $checked }日を確認しました。{ $quantity ->
       *[other] { $remaining }日分はまだ確認されていません。
    }
}

journal.window.health.integrity.meta.incomplete.unreadable = { $total_quantity ->
   *[other] { $total }日のうち{ $checked }日を確認しました。{ $quantity ->
       *[other] ディスクまたは権限のエラーにより{ $unreadable }日分を読み取れませんでした。
    }
}

journal.window.health.integrity.older.missing.bulk.action = すべて見つからないものとして残す

journal.window.health.integrity.older.missing.bulk.confirm.body = これらの古い元のファイルを見つからないものとして残し、このリストに表示されないようにします。保存済みの文字起こしとテキストはそのまま残り、ストレージでは引き続き、削除の控えがない見つからないファイルとして数えられます。

journal.window.health.integrity.older.missing.bulk.confirm.title = { $quantity ->
   *[other] 古い元のファイル{ $count }個をすべて見つからないものとして残しますか？
}

journal.window.health.integrity.older.missing.bulk.done = 古い元のファイルを見つからないものとして残しました。

journal.window.health.integrity.older.missing.one.confirm.body = この古い元のファイルを見つからないものとして残し、このリストに表示されないようにします。保存済みの文字起こしとテキストはそのまま残り、ストレージでは引き続き、削除の控えがない見つからないファイルとして数えられます。

journal.window.health.integrity.older.missing.summary = { $quantity ->
   *[other] 削除の控えを残すようになる前の古い項目{ $count }件で、元のファイルが見つかりません。
}

journal.window.health.integrity.older.missing.trigger = 古い項目の一覧を確認

journal.window.health.integrity.scope.checksums.full = { $quantity ->
   *[other] 残している元のファイル{ $verified }個の保存済みチェックサムを検証しました · { $when }。
}

journal.window.health.integrity.scope.checksums.incomplete = { $total_quantity ->
   *[other] 停止するまでに、残している元のファイル{ $total }個のうち{ $verified }個を検証しました · { $when }。1回ですべての検証を完了できませんでした。
}

journal.window.health.integrity.scope.checksums.mismatches = { $total_quantity ->
   *[other] 残している元のファイル{ $total }個のうち{ $verified }個が保存済みチェックサムと一致しました · { $when }。
}

journal.window.health.integrity.scope.checksums.none = 検証する元のファイルはありません · { $when }。

journal.window.health.integrity.scope.checksums.partial = { $total_quantity ->
   *[other] 残している元のファイル{ $total }個のうち{ $verified }個を検証しました · { $when }。{ $quantity ->
       *[other] 古いファイル{ $older }個には保存済みチェックサムがないため、検証していません。
    }
}

journal.window.health.integrity.scope.not.checked = ジャーナルは1日に1回、自動で項目を確認します。今すぐ実行することもできます。

journal.window.health.integrity.scope.routine = この確認では、項目の構造、参照、想定される元のファイルが存在して空でないかを確認します。元のファイルの中身は再確認しません。

journal.window.health.integrity.scope.unavailable = 保存された確認の項目を開けなかったため、今ジャーナルの項目が正常かどうか確認できません。

journal.window.health.integrity.scope.unreadable.guidance = ジャーナルがある場所のフォルダ権限を確認してから、もう一度確認を実行してください。

journal.window.health.integrity.verify.failed = 現在、元のファイルを検証できません。もう一度お試しください。

journal.window.health.label.review.folder.privacy = フォルダのプライバシーを確認

journal.window.health.label.view.backup.details = バックアップの詳細を表示

journal.window.health.label.view.devices = デバイスを表示

journal.window.health.label.view.queued.work = 順番待ちの作業を表示

journal.window.health.label.view.set.aside = 別に取り分けた項目を表示

journal.window.health.link.label.get.help = ヘルプを見る →

journal.window.health.link.label.manage.backup = バックアップを管理 →

journal.window.health.link.label.view.devices = デバイスを表示 →

journal.window.health.local.program.requests = { $quantity ->
   *[other] { $program } · リクエスト{ $count }件 · { $last_seen }
}

journal.window.health.logs.a.required.field.is.missing = 必須の入力欄が未入力です。

journal.window.health.logs.errors.count = { $quantity ->
   *[other] エラー{ $count }件
}

journal.window.health.logs.failed.to.read.log.file = ログファイルの読み取りに失敗しました

journal.window.health.logs.invalid.path = 無効なパスです

journal.window.health.logs.labels.logs.level.filter.level = レベル

journal.window.health.logs.labels.logs.level.option.all.levels = すべてのレベル

journal.window.health.logs.labels.logs.level.option.errors.only = エラーのみ

journal.window.health.logs.labels.logs.level.option.info.above = info以上

journal.window.health.logs.labels.logs.level.option.warnings.errors = 警告とエラー

journal.window.health.logs.labels.logs.service.filter.service = サービス

journal.window.health.logs.labels.logs.stream.filter.stream = ストリーム

journal.window.health.logs.lines.count = { $quantity ->
   *[other] { $count }行
}

journal.window.health.logs.log.file.not.found = ログファイルが見つかりません

journal.window.health.logs.missing.path.parameter = { $slot1 }パラメーターがありません

journal.window.health.logs.service.collapsed = { $line_quantity ->
   *[other] ── { $service } ──（{ $lines }行、★ { $error_quantity ->
       *[other] エラー{ $errors }件
    }）
}

journal.window.health.logs.that.file.couldn.t.be.read = そのファイルは読み取れませんでした。

journal.window.health.logs.that.file.isn.t.available = そのファイルは利用できません。

journal.window.health.logs.that.path.couldn.t.be.used = そのパスは使えませんでした。

journal.window.health.observe.local.reporting = ジャーナルのコンピューターからまだ報告がありません。{ $stream }を表示しています。

journal.window.health.observe.unknown.reporting = ジャーナルのコンピューターをまだ特定できません。{ $stream }を表示しています。

journal.window.health.ocr.packs.explanation.failed = プロフィール設定を開いて再試行してください。

journal.window.health.ocr.packs.explanation.low.disk = ジャーナルのコンピューターに約{ $required }の空き容量が必要です（現在の空き容量: { $free }）。空き容量を増やしてから、プロフィール設定で再試行してください。

journal.window.health.ocr.packs.explanation.low.disk.unknown.free = ジャーナルのコンピューターの空き容量を確認できませんでした。約{ $required }の空き容量が必要です。空き容量を確認してから、プロフィール設定で再試行してください。

journal.window.health.ocr.packs.explanation.offline = ジャーナルのコンピューターからupdates.solstone.appに接続できませんでした。これまでに{ $saved }を保存しています。自動で再試行します。

journal.window.health.ocr.packs.explanation.offline.manual = これまでに{ $saved }を保存しています。ジャーナルのコンピューターがオンラインに戻ったら、プロフィール設定を開いて再試行してください。

journal.window.health.ocr.packs.explanation.offline.manual.zero.saved = ジャーナルのコンピューターがオンラインに戻ったら、プロフィール設定を開いて再試行してください。

journal.window.health.ocr.packs.explanation.offline.zero.saved = ジャーナルのコンピューターからupdates.solstone.appに接続できませんでした。自動で再試行します。

journal.window.health.ocr.packs.explanation.unknown = 現在、{ $language }のローカル状態を読み取れません。

journal.window.health.ocr.packs.explanation.waiting.metered = ジャーナルのコンピューターが従量制課金接続を使用している間、自動ダウンロードは一時停止します。定額制のネットワークに接続してプロフィール設定からダウンロードを開始するか、そこで「それでもダウンロード」を選んでください。

journal.window.health.ocr.packs.open.settings = プロフィール設定を開く

journal.window.health.ocr.packs.row.title = { $language }の画面とPDFの文字認識ファイル

journal.window.health.ocr.packs.state.downloading = { $language }の画面とPDFの文字認識ファイルをダウンロード中

journal.window.health.ocr.packs.state.downloading.received.only = { $language }の画面とPDFの文字認識ファイルをダウンロード中（{ $received }ダウンロード済み）

journal.window.health.ocr.packs.state.failed = { $language }の画面とPDFの文字認識ファイルのダウンロードを完了できませんでした

journal.window.health.ocr.packs.state.low.disk = { $language }の画面とPDFの文字認識ファイル用の空き容量が足りません

journal.window.health.ocr.packs.state.offline = { $language }のテキストダウンロードの再試行待ち

journal.window.health.ocr.packs.state.offline.manual = { $language }のテキストファイル取得でupdates.solstone.appに接続できませんでした

journal.window.health.ocr.packs.state.unknown = { $language }の画面とPDFの文字認識ファイルを確認できませんでした

journal.window.health.ocr.packs.state.verifying = { $language }の画面とPDFの文字認識ファイルを確認中

journal.window.health.ocr.packs.state.waiting.metered = 従量制ネットワークのため{ $language }のテキストダウンロードを一時停止中

journal.window.health.option.label.all.services = すべてのサービス

journal.window.health.option.label.all.streams = すべてのストリーム

journal.window.health.option.label.log = ログ

journal.window.health.option.label.stderr = stderr

journal.window.health.option.label.stdout = stdout

journal.window.health.report.failed = システムの状態レポートの作成に失敗しました

journal.window.health.report.invalid = リクエストの値が無効です

journal.window.health.report.missing = 必須の入力欄が未入力です

journal.window.health.report.unavailable = システムの状態レポートは利用できません

journal.window.health.schedule.names.brain.processing.check = 処理チェック

journal.window.health.schedule.names.cadence.processing.schedule = 処理スケジュール

journal.window.health.schedule.names.facet.candidates.facet.suggestions = 分野の候補

journal.window.health.schedule.names.heartbeat.journal.review = ジャーナルの見直し

journal.window.health.schedule.names.maintenance.backup.offload.original.media.cleanup = 元のメディアの整理

journal.window.health.schedule.names.maintenance.backup.prune.backup.cleanup = バックアップの整理

journal.window.health.schedule.names.maintenance.backup.run.backup = バックアップ

journal.window.health.schedule.names.maintenance.backup.verify.backup.check = バックアップの抜き取りチェック

journal.window.health.schedule.names.maintenance.health.mark.raw.original.media.review = 元のメディアの確認

journal.window.health.schedule.names.maintenance.health.prune.logs.log.cleanup = ログの整理

journal.window.health.schedule.names.maintenance.retention.owner.voice.audio.deletion.catch.up = 音声削除の未処理分の処理

journal.window.health.schedule.names.maintenance.speakers.backfill.labels.speaker.naming.catch.up = 話者名の未処理分の処理

journal.window.health.schedule.names.maintenance.speakers.backfill.pool.voice.list.catch.up = 声の一覧の未処理分の処理

journal.window.health.schedule.names.maintenance.speakers.candidate.pair.speaker.suggestions = 話者の候補

journal.window.health.schedule.names.maintenance.speakers.consolidate.pool.speaker.cleanup = 話者の整理

journal.window.health.schedule.names.maintenance.speakers.discover.voices.voice.discovery = 声の発見

journal.window.health.schedule.names.maintenance.speakers.name.variants.speaker.name.suggestions = 話者名の候補

journal.window.health.schedule.names.maintenance.trash.erase.trash.erase = ゴミ箱の期限切れ項目の消去

journal.window.health.schedule.next.duration = { $duration }後

journal.window.health.schedule.next.named = 次回: { $name } { $when }

journal.window.health.schedule.next.unnamed = 次回の実行予定: { $when }

journal.window.health.schedule.summary.due = { $due_quantity ->
   *[other] { $scheduled_quantity ->
       *[other] 予定{ $count }件
    } · { $due }件が実行時刻になりました
}

journal.window.health.schedule.summary.idle = { $quantity ->
   *[other] 予定{ $count }件
}

journal.window.health.schedule.summary.next = { $quantity ->
   *[other] 予定{ $count }件 · 次回{ $when }
}

journal.window.health.search.checked.elapsed = { $quantity ->
   *[other] 最終確認: { $count }時間前
}

journal.window.health.search.checked.recent = 最終確認: 1時間以内

journal.window.health.search.checked.removed = { $quantity ->
   *[other] 検索から{ $count }件を外しました
}

journal.window.health.search.checked.updated = { $quantity ->
   *[other] 検索で{ $count }件を更新しました
}

journal.window.health.search.queued = { $quantity ->
   *[other] 更新{ $count }件が順番待ち
}

journal.window.health.search.removals = { $quantity ->
   *[other] 検索から外すのを待っている項目{ $count }件
}

journal.window.health.search.summary.details = { $status } { $details }。

journal.window.health.section.heading.backup = バックアップ

journal.window.health.section.heading.checking.device.activity = デバイスのアクティビティを確認しています…

journal.window.health.section.heading.journal.status.details = ジャーナルの状態の詳細

journal.window.health.section.heading.processing = 処理

journal.window.health.section.heading.programs.using.the.older.local.connection = 以前のローカル接続を使っているプログラム

journal.window.health.section.heading.right.now = 現在

journal.window.health.section.heading.set.aside.work = 別に取り分けた作業

journal.window.health.section.heading.work.in.your.journal = ジャーナル内の作業

journal.window.health.service.names.convey.web.interface = ウェブインターフェイス

journal.window.health.service.names.cortex.model.runtime = モデルの実行環境

journal.window.health.service.names.importer.file.importer = ファイルインポーター

journal.window.health.service.names.mcp = solstone.meリレー

journal.window.health.service.names.mcp.local.door = エージェントとの直接接続

journal.window.health.service.names.observe.screen.audio = 画面と音声

journal.window.health.service.names.parakeet.transcription = 文字起こし

journal.window.health.service.names.schedule.task.scheduler = タスクスケジューラー

journal.window.health.service.names.sense.media.processor = メディアプロセッサー

journal.window.health.service.names.spl.private.network = プライベートネットワーク

journal.window.health.service.names.supervisor.system.manager = システムマネージャー

journal.window.health.service.names.think.background.analysis = バックグラウンドでの分析

journal.window.health.speech.packs.explanation.failed = 文字起こし設定を開いて再試行してください。

journal.window.health.speech.packs.explanation.hosted.unavailable.can.local = 待機中の音声はジャーナルに残り、外へ送信されません。{ $language }のローカル試験版を使うには、思考ページで音声の文字起こし先をジャーナルのコンピューターに切り替えてください。

journal.window.health.speech.packs.explanation.hosted.unavailable.no.local = 待機中の音声はジャーナルに残り、外へ送信されません。

journal.window.health.speech.packs.explanation.low.disk = ジャーナルのコンピューターに約{ $required }の空き容量が必要です（現在の空き容量: { $free }）。空き容量を増やしてから、文字起こし設定で再試行してください。

journal.window.health.speech.packs.explanation.manual = このジャーナルでは音声認識パックの自動ダウンロードがオフです。文字起こし設定で{ $language }をインストールしてください。

journal.window.health.speech.packs.explanation.metered = 従量制課金接続を使用している間、自動ダウンロードは一時停止します。ジャーナルのコンピューターが定額制のネットワークに接続すると、{ $language }に設定された待機中や新しい録音用に{ $language }の音声認識ファイルがダウンロードされます。文字起こし設定からダウンロードを開始することもできます。

journal.window.health.speech.packs.explanation.not.offered.yet = 録音は残され、待機します。{ $language }の文字起こしがジャーナルで使えるようになると、自動で文字起こしされます。

journal.window.health.speech.packs.explanation.offline = ジャーナルのコンピューターからupdates.solstone.appに接続できませんでした。これまでに{ $saved }を保存しています。自動で再試行します。

journal.window.health.speech.packs.explanation.offline.zero.saved = ジャーナルのコンピューターからupdates.solstone.appに接続できませんでした。自動で再試行します。

journal.window.health.speech.packs.explanation.suppressed = { $language }はこのジャーナルで外されたかキャンセルされました。文字起こし設定でインストールするか、記憶画面で待機中の録音の言語を変更してください。

journal.window.health.speech.packs.explanation.unknown = 現在、{ $language }のローカル状態を読み取れません。

journal.window.health.speech.packs.explanation.unknown.generic = 現在、ローカルの音声認識ファイルの状態を読み取れません。

journal.window.health.speech.packs.explanation.unsupported.language = このリリースでは{ $language }の文字起こしは利用できません。待機中の録音はジャーナルに残ります。

journal.window.health.speech.packs.explanation.update.failed = インストール済みの{ $language }の音声認識ファイルは通常どおり文字起こしを続けます。文字起こし設定を開いてアップデートを再試行してください。

journal.window.health.speech.packs.explanation.update.metered = インストール済みの{ $language }の音声認識ファイルは通常どおり文字起こしを続けます。文字起こし設定を開いて従量制課金接続でアップデートをダウンロードするか、定額制のネットワークに接続するまでお待ちください。

journal.window.health.speech.packs.open.settings = 文字起こし設定を開く

journal.window.health.speech.packs.open.thinking = 思考ページを開く

journal.window.health.speech.packs.open.transcripts = 記憶画面で表示

journal.window.health.speech.packs.row.title = { $language }の音声認識ファイル

journal.window.health.speech.packs.state.downloading = { $language }の音声認識ファイルをダウンロード中

journal.window.health.speech.packs.state.downloading.received.only = { $language }の音声認識ファイルをダウンロード中（{ $received }ダウンロード済み）

journal.window.health.speech.packs.state.failed = { $language }の音声認識セットアップを完了できませんでした

journal.window.health.speech.packs.state.hosted.unavailable = コンフィデンシャル処理では{ $language }の文字起こしに対応していません

journal.window.health.speech.packs.state.low.disk = { $language }の音声認識ファイル用のディスク空き容量が足りません

journal.window.health.speech.packs.state.manual = { $language }の音声認識ファイルがインストールされていません

journal.window.health.speech.packs.state.metered = 従量制ネットワークのため{ $language }のダウンロードを一時停止中

journal.window.health.speech.packs.state.offline = { $language }のダウンロードの再試行待ち

journal.window.health.speech.packs.state.suppressed = このジャーナルでは{ $language }の音声認識ファイルはオフです

journal.window.health.speech.packs.state.target.unsupported = ジャーナルのコンピューターではローカルの{ $language }文字起こしを実行できません

journal.window.health.speech.packs.state.unknown = { $language }の音声認識ファイルを確認できませんでした

journal.window.health.speech.packs.state.unknown.generic = 音声認識ファイルを確認できませんでした

journal.window.health.speech.packs.state.unsupported.language = { $language }の文字起こしは利用できません

journal.window.health.speech.packs.state.update.failed = { $language }の音声認識ファイルは動作中です（アップデートを完了できませんでした）

journal.window.health.speech.packs.state.update.metered = { $language }の音声認識ファイルは動作中です（従量制ネットワークのためアップデートを一時停止中）

journal.window.health.speech.packs.state.verifying = { $language }の音声認識ファイルを確認中

journal.window.health.speech.packs.waiting = { $count ->
   *[other] 待機中の録音{ $count }件
}

journal.window.health.speech.setup.copy.explanation.automatic.setup.is.waiting.to.try = 自動セットアップは再試行を待っています。

journal.window.health.speech.setup.copy.explanation.local.speech.recognition.isn.t.ready = ローカル音声認識の準備ができていません。

journal.window.health.speech.setup.copy.explanation.setup.hasn.t.started.yet = セットアップはまだ始まっていません。

journal.window.health.speech.setup.copy.explanation.setup.was.cancelled = セットアップはキャンセルされました。

journal.window.health.speech.setup.copy.explanation.speech.recognition.setup.couldn.t.be = 音声認識のセットアップを確認できませんでした。

journal.window.health.speech.setup.copy.state.checking.the.download = ダウンロードを確認中

journal.window.health.speech.setup.copy.state.downloading = ダウンロード中

journal.window.health.speech.setup.copy.state.installing = インストール中

journal.window.health.speech.setup.copy.state.setup.couldn.t.finish = セットアップを完了できませんでした

journal.window.health.speech.setup.copy.state.setup.needs.attention = セットアップの確認が必要です

journal.window.health.speech.setup.copy.state.setup.paused = セットアップ一時停止中

journal.window.health.speech.setup.copy.state.status.unavailable = 状態を確認できません

journal.window.health.speech.setup.copy.state.waiting.for.setup = セットアップ待ち

journal.window.health.speech.setup.copy.summary.setup.details = セットアップの詳細

journal.window.health.speech.setup.copy.summary.show.recovery.steps = 復旧手順を表示

journal.window.health.speech.setup.download.bytes = { $received } / { $total }

journal.window.health.status.active = アクティブ

journal.window.health.status.activity.processing = アクティビティ処理

journal.window.health.status.adding = 追加中

journal.window.health.status.all.queued.work = 順番待ちの作業すべて

journal.window.health.status.an.unnamed.device = 名前のないデバイス

journal.window.health.status.audio.muted = 音声ミュート中

journal.window.health.status.checking = 確認中

journal.window.health.status.crashed = 予期せず終了

journal.window.health.status.daily.processing = 日次処理

journal.window.health.status.day = 日

journal.window.health.status.default = デフォルト

journal.window.health.status.delivery.unknown = 受け渡しの状態は不明

journal.window.health.status.didn.t.finish = 完了しませんでした

journal.window.health.status.didn.t.finish.importing = インポートが完了しませんでした

journal.window.health.status.due.now = 実行時刻です

journal.window.health.status.facet = 分野

journal.window.health.status.finishing.activities = アクティビティを完了中

journal.window.health.status.finishing.older.days = それより前の日を完了中

journal.window.health.status.idle = 待機中

journal.window.health.status.import = インポート

journal.window.health.status.imports = インポート

journal.window.health.status.just.now = たった今

journal.window.health.status.loading = 読み込み中

journal.window.health.status.loading.variant2 = 読み込んでいます…

journal.window.health.status.mode = モード

journal.window.health.status.never.reported = まだ報告なし

journal.window.health.status.no.devices = デバイスなし

journal.window.health.status.no.recorded.days = まだ記録のある日はありません

journal.window.health.status.not.adding = 追加なし

journal.window.health.status.ok = OK

journal.window.health.status.organizing.segments = 区間を整理中…

journal.window.health.status.power.saving = 省電力

journal.window.health.status.processing = 処理しています…

journal.window.health.status.queued.processing = 順番待ちの処理

journal.window.health.status.quiet = 動きなし

journal.window.health.status.recent.days = 最近の日

journal.window.health.status.retrying = 再試行中

journal.window.health.status.running.variant2 = 実行中…

journal.window.health.status.screen.locked = 画面ロック中

journal.window.health.status.search.updates = 検索の更新

journal.window.health.status.segment = 区間

journal.window.health.status.segment.processing = 区間の処理

journal.window.health.status.setup.details = セットアップの詳細

journal.window.health.status.starting = 開始しています…

journal.window.health.status.today = 今日

journal.window.health.status.transcribing.audio = 音声を文字起こししています…

journal.window.health.status.unavailable = 利用不可

journal.window.health.status.under.a.minute = 1分未満

journal.window.health.status.unknown = 不明

journal.window.health.status.unnamed = 名前なし

journal.window.health.status.updating.older.days = それより前の日を更新中

journal.window.health.status.uploads.rejected = アップロード拒否

journal.window.health.status.warning.services.retrying = 警告、サービスが再試行中

journal.window.health.status.weekly.reflection = 週の振り返り

journal.window.health.status.working = 処理しています…

journal.window.health.storage.privacy.accept = このドライブに残す

journal.window.health.storage.privacy.accepted = このドライブにジャーナルを残すことを選びました。ジャーナルのコンピューターのほかのアカウントから読める可能性があります。

journal.window.health.storage.privacy.changed = ジャーナルの保存先が変わりました。選択する前にこのページを再読み込みしてください。

journal.window.health.storage.privacy.heading = ジャーナルフォルダのプライバシー

journal.window.health.storage.privacy.private = ジャーナルのフォルダは、コンピューター上のお使いのアカウント専用で非公開です。

journal.window.health.storage.privacy.save.failed = 選択を保存できませんでした。もう一度お試しください。

journal.window.health.storage.privacy.unavailable = ジャーナルフォルダのプライバシーを確認できませんでした。

journal.window.health.storage.privacy.warning = ジャーナルのコンピューターのほかのアカウントからジャーナルを読める可能性があります。このドライブではフォルダを非公開にできませんでした。このドライブに残すか、フォルダを非公開にできるドライブへ移動するかを選べます。

journal.window.health.talent.names.entities.detection.entity.detection = エンティティの検出

journal.window.health.talent.names.entities.entity.observer.entity.facts = エンティティの事実

journal.window.health.talent.names.entities.possible.names.possible.names = 名前の候補

journal.window.health.talent.names.screen.screen.descriptions = 画面の説明

journal.window.health.text.checking.backup.status = バックアップの状態を確認しています…

journal.window.health.thinking.brain.checked = { $lane }（確認: { $age }）

journal.window.health.thinking.brain.reason = { $lane }: { $reason }

journal.window.health.thinking.check.progress.runs = 実行: { $completed } / { $total }

journal.window.health.thinking.check.progress.segments = 区間: { $completed } / { $total }

journal.window.health.thinking.check.running = 実行中: { $agents }

journal.window.health.thinking.last.run.finished = 前回の実行完了: { $age }

journal.window.health.thinking.recent.errors = { $quantity ->
   *[other] 最近のエラー{ $count }件
}

journal.window.health.thinking.tokens.today = { $quantity ->
   *[other] 今日の使用量: { $count }トークン
}

journal.window.health.visible.text.active.imports = 実行中のインポート

journal.window.health.visible.text.active.runs = 実行中の処理

journal.window.health.visible.text.all.services.running = すべてのサービスが実行中

journal.window.health.visible.text.audio = 音声

journal.window.health.visible.text.audio.transcription = 音声の文字起こし

journal.window.health.visible.text.background.analysis = バックグラウンドでの分析

journal.window.health.visible.text.check.again = もう一度確認

journal.window.health.visible.text.checking.backup.status = バックアップの状態を確認しています…

journal.window.health.visible.text.checking.journal.backlog = ジャーナルの未処理分を確認しています…

journal.window.health.visible.text.checking.processing = 処理状況を確認しています…

journal.window.health.visible.text.checking.this.work = この作業を確認しています…

journal.window.health.visible.text.checking.what.is.left = 残りを確認しています…

journal.window.health.visible.text.clear = クリア

journal.window.health.visible.text.clock.skew = 時計のずれ

journal.window.health.visible.text.couldn.t.check.thinking.errors.today = 今日の思考のエラーを確認できませんでした。

journal.window.health.visible.text.default = デフォルト

journal.window.health.visible.text.dismiss = 閉じる

journal.window.health.visible.text.error = エラー

journal.window.health.visible.text.error.today = 今日のエラー

journal.window.health.visible.text.errors.today = 今日のエラー

journal.window.health.visible.text.everything.is.idle = すべて待機中

journal.window.health.visible.text.finishing.older.recordings.and.day.updates = それより前の区間と日ごとの更新を完了するには選択したモデルを使い、プロバイダーから追加料金がかかる場合があります。今日の作業が先に処理されます。

journal.window.health.visible.text.health = システムの状態

journal.window.health.visible.text.hide = ▼ 非表示

journal.window.health.visible.text.idle = 待機中

journal.window.health.visible.text.journal.source = ジャーナルのソース

journal.window.health.visible.text.local.speech.recognition = ローカル音声認識

journal.window.health.visible.text.log.file = ログファイル

journal.window.health.visible.text.log.updates.may.be.delayed = ログの更新が遅れることがあります

journal.window.health.visible.text.no.matching.recent.errors.yet = 該当する最近のエラーはまだありません。

journal.window.health.visible.text.no.recent.errors = 最近のエラーなし

journal.window.health.visible.text.no.recent.errors.variant2 = 最近のエラーはありません。

journal.window.health.visible.text.none.since.this.journal.started = このジャーナルの起動後、まだありません。

journal.window.health.visible.text.ok = OK

journal.window.health.visible.text.older.work.is.allowed.to.use = 以前の作業には、選択したモデルを使うことが許可されています。プロバイダーから追加料金がかかる場合があります。今日の作業が先に処理されます。

journal.window.health.visible.text.on.the.computer.running.your.journal = ジャーナルを実行しているコンピューター上:

journal.window.health.visible.text.processing.details = 処理の詳細

journal.window.health.visible.text.processing.status.unavailable = 処理の状態を確認できません。

journal.window.health.visible.text.programs.that.reach.your.journal.without = ジャーナル起動後にブラウザなしでジャーナルへ接続したプログラムです。この一覧はジャーナルのコンピューター上に残ります。

journal.window.health.visible.text.queued.work.status.is.unavailable = 順番待ちの作業の状態を確認できません。

journal.window.health.visible.text.queues = 順番待ち

journal.window.health.visible.text.recent.errors = 最近のエラー

journal.window.health.visible.text.retry = 再試行

journal.window.health.visible.text.retry.failed = 再試行に失敗しました

journal.window.health.visible.text.retry.sent = 再試行を送信しました

journal.window.health.visible.text.retrying = 再試行しています…

journal.window.health.visible.text.run.id = 実行ID

journal.window.health.visible.text.running = 実行中

journal.window.health.visible.text.saving.your.choice = 選択を保存しています…

journal.window.health.visible.text.scene.analysis = シーンの分析

journal.window.health.visible.text.schedules = スケジュール

journal.window.health.visible.text.screen = 画面

journal.window.health.visible.text.service.logs = サービスのログ

journal.window.health.visible.text.service.status.unavailable = サービスの状態を確認できません

journal.window.health.visible.text.services = サービス

journal.window.health.visible.text.services.need.attention = サービスの確認が必要です

journal.window.health.visible.text.services.retrying = サービスが再試行中

journal.window.health.visible.text.show = ▶ 表示

journal.window.health.visible.text.some.services.slow.to.respond = 一部のサービスの応答が遅くなっています

journal.window.health.visible.text.sources.adding.to.your.journal = ジャーナルにデータを追加しているソース

journal.window.health.visible.text.stale = 古くなっています

journal.window.health.visible.text.status = 状態

journal.window.health.visible.text.system.activity = システムのアクティビティ

journal.window.health.visible.text.system.vitals = システムの稼働状況

journal.window.health.visible.text.taking.in.your.screen = 画面を受け取り中

journal.window.health.visible.text.tasks.variant2 = タスク

journal.window.health.visible.text.technical.details = 技術的な詳細

journal.window.health.visible.text.terminal.sessions = ターミナルセッション

journal.window.health.visible.text.the.journal.has.not.finished.checking = ジャーナルはまだ作業の確認を終えていません。ここに進行状況を表示するため、実行したままにしてください。

journal.window.health.visible.text.the.retry.could.not.be.saved = 再試行を保存できませんでした。もう一度お試しください。

journal.window.health.visible.text.thinking = 思考

journal.window.health.visible.text.this.list.could.not.be.read = この一覧を読み取れませんでした。しばらくしてからもう一度お試しください。

journal.window.health.visible.text.this.work.could.not.be.retried = この作業は再試行できませんでした。

journal.window.health.visible.text.try.again = 再試行

journal.window.health.visible.text.unavailable = 利用不可

journal.window.health.visible.text.unknown = 不明

journal.window.health.visible.text.unnamed.device = 名前のないデバイス

journal.window.health.visible.text.updates.are.slow = 更新が遅くなっています

journal.window.health.visible.text.view.logs = ログを表示

journal.window.health.visible.text.waiting = 待っています…

journal.window.health.visible.text.waiting.for.live.updates = リアルタイム更新を待っています

journal.window.health.visible.text.warning = 警告

journal.window.health.visible.text.what.s.going.into.your.journal = ジャーナルに入るもの

journal.window.health.visible.text.your.choice.could.not.be.saved = 選択を保存できませんでした。もう一度お試しください。

journal.window.health.visible.text.your.choice.could.not.be.saved.variant2 = 選択を保存できませんでした。もう一度お試しください。

journal.window.health.visible.text.your.devices = デバイス

journal.window.health.visible.text.your.request.is.saved = 依頼は保存されています。

journal.window.health.vitals.connection.quiet.since = { $duration }の間、更新なし

journal.window.health.vitals.connection.updated = 更新: { $age }

journal.window.health.vitals.health.accessible = システムの状態: { $status }

journal.window.health.vitals.heartbeat.stopped = { $quantity ->
   *[other] { $warning_start }{ $count }件のジャーナルの実行からの連絡が止まりました:{ $warning_end }{ $runs_start } { $run_names }{ $runs_end }
}

journal.window.health.vitals.heartbeat.warning = { $quantity ->
   *[other] 警告、{ $count }件のジャーナルの実行からの連絡が止まりました
}

journal.window.health.vitals.queues.accessible = 順番待ち: { $status }

journal.window.health.vitals.schedules.accessible = スケジュール: { $status }

journal.window.health.vitals.schedules.count = { $quantity ->
   *[other] 予定{ $count }件
}

journal.window.health.vitals.service.active = { $service }: アクティブ

journal.window.health.vitals.service.crashed = { $service }: 予期せず終了

journal.window.health.vitals.service.retrying = { $service }: 再試行中（再試行中）

journal.window.health.vitals.service.retrying.label = { $service }（再試行中）

journal.window.health.vitals.services.accessible = サービス: { $status }

journal.window.health.vitals.services.active = { $quantity ->
   *[other] アクティブ{ $count }件
}

journal.window.health.vitals.services.attention = { $quantity ->
   *[other] 要確認{ $count }件
}

journal.window.health.vitals.services.retrying = { $quantity ->
   *[other] 再試行中{ $count }件
}

journal.window.health.vitals.status.accessible = 状態: { $status }

journal.window.health.vitals.tasks.accessible = タスク: { $status }

journal.window.health.vitals.tasks.active = { $quantity ->
   *[other] アクティブ{ $count }件
}

journal.window.health.vitals.thinking.accessible = 思考: { $status }

journal.window.health.vitals.thinking.running = { $quantity ->
   *[other] 実行中{ $count }件
}

journal.window.health.window.explanation.analysis.has.failed.repeatedly = 分析に繰り返し失敗しました。

journal.window.health.window.explanation.choose.a.model.in.thinking.before = この作業を実行する前に、思考ページでモデルを選んでください。

journal.window.health.window.explanation.error.services.need.attention = エラー、サービスの確認が必要です

journal.window.health.window.explanation.in.under.a.minute = 1分以内

journal.window.health.window.explanation.last.added.from.future = 最後にデータを追加: 日時が未来になっています

journal.window.health.window.explanation.last.seen.from.future = 最後の連絡: 日時が未来になっています

journal.window.health.window.explanation.network.error.loading.log.file = ログファイルの読み込み中にネットワークエラーが発生しました

journal.window.health.window.explanation.no.older.history.to.check = 確認する古い履歴はありません

journal.window.health.window.explanation.older.history.is.still.catching.up = 古い履歴はまだ遅れを取り戻しています

journal.window.health.window.explanation.ran.into.a.problem = 問題が発生しました

journal.window.health.window.explanation.reload.to.try.again = 再読み込みして、もう一度お試しください。

journal.window.health.window.explanation.the.model.repeatedly.returned.an.unusable = モデルが使えない結果を繰り返し返しました。

journal.window.health.window.explanation.the.recording.could.not.be.read = 録音を読み取れませんでした。もう一度試す前にソースを差し替えてください。

journal.window.health.window.explanation.the.recording.has.no.audio.stream = 録音に音声ストリームがありません。

journal.window.health.window.explanation.this.processing.step.has.been.set = この処理手順は別に取り分けられました。

journal.window.health.window.explanation.this.recording.exceeds.the.audio.processing = この録音はこのデバイスでの音声処理の上限を超えています。元のファイルは残っています。短い録音を使うか、音声トラックを減らすか、コンピューターで処理してください。

journal.window.health.window.explanation.this.recording.is.larger.than.the = この録音はこのデバイスでの16 MiBの上限を超えています。元のファイルは残っています。小さい録音を使うか、コンピューターで処理してください。

journal.window.health.window.explanation.waiting.before.another.attempt = 再試行まで待っています。

journal.window.health.window.explanation.waiting.for.permission.to.process.older = 以前の作業を処理する許可を待っています。

journal.window.health.window.explanation.waiting.for.the.recordings.on.this = この日の区間を待っています。

journal.window.health.window.explanation.your.requests.and.yesterday = 依頼と昨日

journal.window.health.work.allow.confirm.body.counted = { $recording_quantity ->
   *[other] 選択したモデルを使ってそれより前の区間{ $recordings }個と{ $output_quantity ->
       *[other] 日ごとのまとめの文章{ $day_outputs }件
    }を処理します。プロバイダーから追加料金がかかる場合があります。今日の作業が先に処理されます。もう一度確認されることはありません。
}

journal.window.health.work.allow.confirm.body.generic = 選択したモデルを使ってそれより前の区間と日ごとのまとめの文章を処理します。プロバイダーから追加料金がかかる場合があります。今日の作業が先に処理されます。もう一度確認されることはありません。

journal.window.health.work.allow.confirm.cancel = 待ったままにする

journal.window.health.work.allow.confirm.title = 選択したモデルで以前の作業を処理することを許可しますか？

journal.window.health.work.backfill.heading = インポートと古い履歴

journal.window.health.work.backfill.pause = 一時停止

journal.window.health.work.backfill.paused = { $quantity ->
   *[other] { $total }件中{ $done }件で一時停止中。最近の日は処理を続けます。
}

journal.window.health.work.backfill.paused.empty = 一時停止中。最近の日は処理を続けます。

journal.window.health.work.backfill.progress = { $quantity ->
   *[other] { $total }件中{ $done }件が完了。最近の日は先に処理されます。
}

journal.window.health.work.backfill.resume = 再開

journal.window.health.work.backfill.wait.battery = ジャーナルを実行しているコンピューターがバッテリー駆動のため、処理を一時停止しています。

journal.window.health.work.backfill.wait.daily = 一部の項目は、その日のまとめの文章を待っています。

journal.window.health.work.backfill.wait.email = メールの同期時に、ジャーナルが古いメールのやり取り内のファイルを確認します。

journal.window.health.work.backfill.wait.emailaction = 確認が必要な内容を見るには、メールのソースを開いてください。

journal.window.health.work.backfill.wait.model = 処理を続けるには、思考ページでモデルを選んでください。

journal.window.health.work.backfill.wait.offhours = 古い項目は、使っていない時間帯の処理を待っています。

journal.window.health.work.backfill.wait.restore = ジャーナルの復元が完了するまで、処理を待っています。

journal.window.health.work.backfill.wait.retry = しばらく待ってから、一部の項目をもう一度試します。

journal.window.health.work.backfill.wait.schedule = ジャーナルが古い項目を処理できる時間帯を選んでください。

journal.window.health.work.backfill.wait.sleep = ジャーナルを実行しているコンピューターがスリープから復帰するまで、処理を待っています。

journal.window.health.work.backfill.wait.unreadable = ジャーナルが処理設定を読み取れませんでした。

journal.window.health.work.band.activities = { $quantity ->
   *[other] アクティビティの残り{ $count }件
}

journal.window.health.work.band.owner.requests = { $quantity ->
   *[other] 日を再処理する依頼{ $count }件
}

journal.window.health.work.band.paused = 一時停止中

journal.window.health.work.band.permission = { $quantity ->
   *[other] 許可待ち{ $count }件
}

journal.window.health.work.band.progress = { $recordings_ready_quantity ->
   *[other] { $band }: 区間{ $recordings_ready }個完了、{ $recordings_left_quantity ->
       *[other] 残り{ $recordings_left }個
    }。{ $outputs_ready_quantity ->
       *[other] 日ごとの出力{ $outputs_ready }件完了
    }、{ $outputs_left_quantity ->
       *[other] 残り{ $outputs_left }件
    }。
}

journal.window.health.work.band.progress.details = { $recordings_ready_quantity ->
   *[other] { $band }: 区間{ $recordings_ready }個完了、{ $recordings_left_quantity ->
       *[other] 残り{ $recordings_left }個
    }。{ $outputs_ready_quantity ->
       *[other] 日ごとの出力{ $outputs_ready }件完了
    }、{ $outputs_left_quantity ->
       *[other] 残り{ $outputs_left }件
    }。{ $details }。
}

journal.window.health.work.band.recordings = { $quantity ->
   *[other] 区間待ち{ $count }件
}

journal.window.health.work.done = { $day }以降はすべて最新です。

journal.window.health.work.done.aside = { $day }以降は、下の別に取り分けた項目を除いてすべて最新です。

journal.window.health.work.hold.allow.older.work = 以前の作業を許可 →

journal.window.health.work.hold.backfill.consolidation.failed = 一部の更新を完了できませんでした。

journal.window.health.work.hold.backfill.consolidation.label = 古い履歴のエンティティ

journal.window.health.work.hold.backfill.consolidation.unreadable = 更新の状態を読み取れませんでした。

journal.window.health.work.hold.day.count = { $quantity ->
   *[other] { $day }: { $count }件の手順が完了しませんでした。
}

journal.window.health.work.hold.day.steps = { $quantity ->
   *[other] { $day }: { $count }件の手順が完了しませんでした（{ $steps }）。
}

journal.window.health.work.hold.files.aside = { $quantity ->
   *[other] { $days_quantity ->
       *[other] { $days }日分のファイル{ $count }個は処理できず、再試行しても解決しません。
    }
}

journal.window.health.work.hold.open.transcripts = 記憶画面で開く

journal.window.health.work.hold.page = { $pages }ページ中{ $page }ページ目

journal.window.health.work.hold.reason = { $item }: { $reason }

journal.window.health.work.hold.reason.count = { $quantity ->
   *[other] { $item } · { $count }件: { $reason }
}

journal.window.health.work.hold.retry.all.body = { $quantity ->
   *[other] 別に取り分けた{ $count }件を再試行します。まだ実行できないものは、別に取り分けられたまま残ります。
}

journal.window.health.work.hold.retry.all.cancel = 別に取り分けたままにする

journal.window.health.work.hold.retry.all.charge = 実行される項目ごとに、プロバイダーから料金がかかる場合があります。

journal.window.health.work.hold.retry.all.confirm = { $quantity ->
   *[other] { $count }件を再試行
}

journal.window.health.work.hold.retry.all.open = { $quantity ->
   *[other] すべて再試行（{ $count }件）
}

journal.window.health.work.hold.retry.all.progress = { $quantity ->
   *[other] { $total }件中{ $done }件目を確認中…
}

journal.window.health.work.hold.retry.all.result = { $total_quantity ->
   *[other] { $saved_quantity ->
       *[other] { $total }件中{ $saved }件を再試行用に保存しました。
    }
}

journal.window.health.work.hold.see.what.went.wrong = 何が起きたか見る →

journal.window.health.work.hold.silent.files = { $quantity ->
   *[other] { $day }: ファイル{ $count }個に音声トラックがないため、再試行しても解決しません。
}

journal.window.health.work.hold.stale = 別に取り分けた作業の前回の確認日時: { $checked_at }。状態をもう一度確認しています。

journal.window.health.work.hold.summary.all = { $quantity ->
   *[other] ジャーナル全体で保留中の項目が{ $total }件あります。
}

journal.window.health.work.hold.summary.aside = { $quantity ->
   *[other] ジャーナル全体で別に取り分けた項目が{ $total }件あります。
}

journal.window.health.work.hold.summary.retryable = { $total_quantity ->
   *[other] ジャーナル全体で別に取り分けた項目{ $total }件 · うち{ $retryable }件は再試行できます。
}

journal.window.health.work.hold.tasks.current = { $quantity ->
   *[other] { $scope }: 安全チェックのため保留中のタスクが{ $count }件あります。
}

journal.window.health.work.hold.tasks.last.check = { $quantity ->
   *[other] { $scope }: 前回の確認時点で保留中のタスクが{ $count }件ありました。
}

journal.window.health.work.hold.unavailable = 順番待ちの作業の状態を確認できません。直近の確認時点の状態: { $checked_at }。

journal.window.health.work.hold.unreadable.files = { $quantity ->
   *[other] { $day }: ファイル{ $count }個を読み取れず、再試行しても解決しません。
}

journal.window.health.work.inspection.complete = { $quantity ->
   *[other] { $total }日のうち{ $checked_quantity ->
       *[other] { $checked }日
    }を確認済み（{ $range }）。点検はジャーナル全体を対象にしています。
}

journal.window.health.work.inspection.incomplete = { $quantity ->
   *[other] { $total }日のうち{ $checked_quantity ->
       *[other] { $checked }日
    }を確認済み（{ $range }）。点検は完了していません。
}

journal.window.health.work.inspection.incomplete.days = { $quantity ->
   *[other] { $total }日のうち{ $checked }日を確認済み（{ $range }）。
}

journal.window.health.work.inspection.stale = { $quantity ->
   *[other] { $total }日のうち{ $checked_quantity ->
       *[other] { $checked }日
    }を確認済み（{ $range }）。直近の確認時点の進行状況: { $checked_at }。
}

journal.window.health.work.inspection.unreadable = { $quantity ->
   *[other] { $total }日のうち{ $checked }日を確認済み（{ $range }）。{ $unreadable_quantity ->
       *[other] 項目{ $unreadable }件を読み取れませんでした。
    }
}

journal.window.health.work.retry.wait = 思考に何度か失敗しました。再試行まで数分待っています。

journal.window.health.work.unchecked.days = { $days }を確認できませんでした。

journal.window.health.work.unchecked.more = { $quantity ->
   *[other] { $days }とほか{ $count }日を確認できませんでした。
}

journal.window.home.accessible.name.days.of.the.week = 曜日

journal.window.home.accessible.name.originals.pages = 元のファイルのページ

journal.window.home.accessible.name.which.day = 日付の選択

journal.window.home.account.tab.today = 今日

journal.window.home.account.tab.yesterday = 昨日

journal.window.home.action.all.of.todays.activities = 今日のアクティビティをすべて見る →

journal.window.home.action.all.of.yesterdays.activities = 昨日のアクティビティをすべて見る

journal.window.home.action.check.status = 状態を確認

journal.window.home.action.copy = コピー

journal.window.home.action.how.this.was.written = 作成方法 →

journal.window.home.action.open.experiences = 体験を開く

journal.window.home.action.open.it = 開く →

journal.window.home.action.open.your.week = 週を開く →

journal.window.home.action.see.health = システムの状態を見る →

journal.window.home.action.see.status = 状態を見る →

journal.window.home.action.see.the.run = 実行を見る →

journal.window.home.action.undo = 元に戻す

journal.window.home.action.what.it.fixes = 修正内容 ↗

journal.window.home.activity.source.browser = ブラウザから

journal.window.home.activity.source.browser.named = ブラウザ（{ $device }）から

journal.window.home.activity.source.computer = コンピューターから

journal.window.home.activity.source.computer.named = コンピューター（{ $device }）から

journal.window.home.activity.source.ipad = ipadから

journal.window.home.activity.source.ipad.named = ipad（{ $device }）から

journal.window.home.activity.source.iphone = iphoneから

journal.window.home.activity.source.iphone.named = iphone（{ $device }）から

journal.window.home.activity.source.mac = macから

journal.window.home.activity.source.mac.named = mac（{ $device }）から

journal.window.home.activity.source.phone = スマートフォンから

journal.window.home.activity.source.phone.named = スマートフォン（{ $device }）から

journal.window.home.activity.source.phrase = { $slot1 }{ $kind }から

journal.window.home.activity.source.phrase.named = { $slot1 }{ $slot2 }{ $kind }（{ $device }）から

journal.window.home.activity.source.tablet = タブレットから

journal.window.home.activity.source.tablet.named = タブレット（{ $device }）から

journal.window.home.activity.source.terminal = ターミナルから

journal.window.home.activity.source.terminal.named = ターミナル（{ $device }）から

journal.window.home.activity.source.watch = スマートウォッチから

journal.window.home.activity.source.watch.named = スマートウォッチ（{ $device }）から

journal.window.home.activity.title.fallback = 無題のアクティビティ

journal.window.home.attention.agent.errors.count = { $quantity ->
   *[other] 今日のエージェントエラーが{ $count }件あります。何が起きたか聞いてください
}

journal.window.home.attention.heading = 対応待ち

journal.window.home.attention.import.complete = インポートが完了しました。

journal.window.home.body.account.mindfulness = マインドフルネス

journal.window.home.body.account.sleep = 睡眠

journal.window.home.body.activity.line = { $arrangement ->
   *[untimed-no-distance-no-source-intact] { $activity }。
    [untimed-no-distance-no-source-part-removed] { $activity }（一部は外されています）。
    [untimed-no-distance-logged-intact] { $activity }（自分で記録したもの）。
    [untimed-no-distance-logged-part-removed] { $activity }（自分で記録したもの、一部は外されています）。
    [untimed-no-distance-recorded-intact] { $activity }（{ $source_names }から）。
    [untimed-no-distance-recorded-part-removed] { $activity }（{ $source_names }から、一部は外されています）。
    [untimed-distance-no-source-intact] { $activity }、{ $distance }。
    [untimed-distance-no-source-part-removed] { $activity }、{ $distance }（一部は外されています）。
    [untimed-distance-logged-intact] { $activity }、{ $distance }（自分で記録したもの）。
    [untimed-distance-logged-part-removed] { $activity }、{ $distance }（自分で記録したもの、一部は外されています）。
    [untimed-distance-recorded-intact] { $activity }、{ $distance }（{ $source_names }から）。
    [untimed-distance-recorded-part-removed] { $activity }、{ $distance }（{ $source_names }から、一部は外されています）。
    [start-no-distance-no-source-intact] { $activity }、{ $started_at }から。
    [start-no-distance-no-source-part-removed] { $activity }、{ $started_at }から（一部は外されています）。
    [start-no-distance-logged-intact] { $activity }、{ $started_at }から（自分で記録したもの）。
    [start-no-distance-logged-part-removed] { $activity }、{ $started_at }から（自分で記録したもの、一部は外されています）。
    [start-no-distance-recorded-intact] { $activity }、{ $started_at }から（{ $source_names }から）。
    [start-no-distance-recorded-part-removed] { $activity }、{ $started_at }から（{ $source_names }から、一部は外されています）。
    [start-distance-no-source-intact] { $activity }、{ $started_at }から、{ $distance }。
    [start-distance-no-source-part-removed] { $activity }、{ $started_at }から、{ $distance }（一部は外されています）。
    [start-distance-logged-intact] { $activity }、{ $started_at }から、{ $distance }（自分で記録したもの）。
    [start-distance-logged-part-removed] { $activity }、{ $started_at }から、{ $distance }（自分で記録したもの、一部は外されています）。
    [start-distance-recorded-intact] { $activity }、{ $started_at }から、{ $distance }（{ $source_names }から）。
    [start-distance-recorded-part-removed] { $activity }、{ $started_at }から、{ $distance }（{ $source_names }から、一部は外されています）。
    [range-no-distance-no-source-intact] { $activity }、{ $started_at }～{ $ended_at }。
    [range-no-distance-no-source-part-removed] { $activity }、{ $started_at }～{ $ended_at }（一部は外されています）。
    [range-no-distance-logged-intact] { $activity }、{ $started_at }～{ $ended_at }（自分で記録したもの）。
    [range-no-distance-logged-part-removed] { $activity }、{ $started_at }～{ $ended_at }（自分で記録したもの、一部は外されています）。
    [range-no-distance-recorded-intact] { $activity }、{ $started_at }～{ $ended_at }（{ $source_names }から）。
    [range-no-distance-recorded-part-removed] { $activity }、{ $started_at }～{ $ended_at }（{ $source_names }から、一部は外されています）。
    [range-distance-no-source-intact] { $activity }、{ $started_at }～{ $ended_at }、{ $distance }。
    [range-distance-no-source-part-removed] { $activity }、{ $started_at }～{ $ended_at }、{ $distance }（一部は外されています）。
    [range-distance-logged-intact] { $activity }、{ $started_at }～{ $ended_at }、{ $distance }（自分で記録したもの）。
    [range-distance-logged-part-removed] { $activity }、{ $started_at }～{ $ended_at }、{ $distance }（自分で記録したもの、一部は外されています）。
    [range-distance-recorded-intact] { $activity }、{ $started_at }～{ $ended_at }、{ $distance }（{ $source_names }から）。
    [range-distance-recorded-part-removed] { $activity }、{ $started_at }～{ $ended_at }、{ $distance }（{ $source_names }から、一部は外されています）。
}

journal.window.home.body.sources.and = { $start }{ $slot1 }と{ $slot2 }{ $last }

journal.window.home.body.time.with.day = { $day }{ $slot1 }{ $time }{ $slot2 }

journal.window.home.briefing.expected.time = 昨日のまとめは、通常10:00までに作成されます。

journal.window.home.briefing.late.hour.count = { $quantity ->
   *[other] { $hours }時間遅れています。
}

journal.window.home.briefing.written.timestamp = 作成: { $written_at }

journal.window.home.button.label.show.all = すべて表示 →

journal.window.home.button.label.try.again = 再試行

journal.window.home.connections.events.count = { $quantity ->
   *[other] できごと{ $count }件
}

journal.window.home.connections.evidence.transcription = 「{ $label }」と文字起こし

journal.window.home.connections.horizon.day = 同じ場所での時間によるつながりは、{ $day }までしかさかのぼれません。

journal.window.home.connections.horizon.earlier.days = { $quantity ->
   *[other] それより前の{ $earlier_days }日もジャーナルに残っていますが、そのつながりはまだ作られていません。
}

journal.window.home.connections.mentions.count = { $quantity ->
   *[other] ジャーナルに出てきた名前{ $count }件
}

journal.window.home.connections.moments.count = { $quantity ->
   *[other] 場面{ $count }件
}

journal.window.home.connections.moments.recent.count = { $quantity ->
   *[other] 場面{ $count }件 · 直近: { $day }
}

journal.window.home.device.last.added.day = { $quantity ->
   *[other] { $name }のsolstoneアプリが最後にジャーナルへデータを追加したのは{ $count }日前です。
}

journal.window.home.device.last.added.hour = { $quantity ->
   *[other] { $name }のsolstoneアプリが最後にジャーナルへデータを追加したのは{ $count }時間前です。
}

journal.window.home.device.last.added.minute = { $quantity ->
   *[other] { $name }のsolstoneアプリが最後にジャーナルへデータを追加したのは{ $count }分前です。
}

journal.window.home.device.last.added.month = { $quantity ->
   *[other] { $name }のsolstoneアプリが最後にジャーナルへデータを追加したのは{ $count }か月前です。
}

journal.window.home.device.last.added.second = { $quantity ->
   *[other] { $name }のsolstoneアプリが最後にジャーナルへデータを追加したのは{ $count }秒前です。
}

journal.window.home.device.last.added.week = { $quantity ->
   *[other] { $name }のsolstoneアプリが最後にジャーナルへデータを追加したのは{ $count }週間前です。
}

journal.window.home.device.paired = { $slot1 }{ $slot2 }{ $name }のsolstoneアプリはペアリング済みです。

journal.window.home.device.paired.awaiting = { $slot1 }{ $slot2 }{ $name }のsolstoneアプリはペアリング済みです。アプリに共有したものは、およそ5分ごとにジャーナルへ入ります。

journal.window.home.disclosure.label.what.this.summary.covers = この要約の対象範囲

journal.window.home.download.speech.progress = 音声認識モデルをダウンロード中 · { $downloaded_gb } GB / { $total_gb } GB

journal.window.home.download.thinking.progress = ローカルモデルをダウンロード中 · { $downloaded_gb } GB / { $total_gb } GB

journal.window.home.first.segment.arrived = { $slot1 }{ $time }の最初の区間が入りました。

journal.window.home.first.segment.pending = { $slot1 }{ $time }の最初の区間が入りました。思考はまだそこまで追いついていません。

journal.window.home.first.segment.read = { $slot1 }{ $time }の最初の区間が入り、思考で読み取り済みです。

journal.window.home.health.age.just.now = たった今

journal.window.home.health.attention.count = { $quantity ->
   *[other] 確認が必要な項目が{ $count }件あります
}

journal.window.home.health.awaiting.first.headline = いずれかのデバイスのsolstoneアプリから、まだジャーナルに何も追加されていません。

journal.window.home.health.backlog.day.needs.help = ジャーナルの1日分で手助けが必要です。

journal.window.home.health.device.age = { $device }（{ $age }）

journal.window.home.health.device.setup = セットアップ →

journal.window.home.health.device.sources = { $device }（{ $sources }）

journal.window.home.health.devices.view = デバイスを表示 →

journal.window.home.health.empty.registry.headline = まだsolstoneアプリを実行中のデバイスはありません。1台セットアップして、ジャーナルを始めてください。

journal.window.home.health.no.eligible.headline = 今、ジャーナルにデータを追加する設定になっているsolstoneアプリがどのデバイスにもありません。

journal.window.home.health.not.yet.active.headline = solstoneアプリがジャーナルにデータを追加しています。

journal.window.home.health.quiet.devices = { $quantity ->
   *[other] { $count }台のデバイスから最近、ジャーナルにデータが追加されていません: { $devices }。
}

journal.window.home.health.quiet.elapsed.day = { $quantity ->
   *[other] { $device }から{ $count }日間、ジャーナルにデータが追加されていません。
}

journal.window.home.health.quiet.elapsed.hour = { $quantity ->
   *[other] { $device }から{ $count }時間、ジャーナルにデータが追加されていません。
}

journal.window.home.health.quiet.elapsed.just.now = { $device }が最後にジャーナルへデータを追加したのはたった今です。

journal.window.home.health.quiet.elapsed.minute = { $quantity ->
   *[other] { $device }から{ $count }分間、ジャーナルにデータが追加されていません。
}

journal.window.home.health.quiet.elapsed.month = { $quantity ->
   *[other] { $device }から{ $count }か月間、ジャーナルにデータが追加されていません。
}

journal.window.home.health.quiet.elapsed.second = { $quantity ->
   *[other] { $device }から{ $count }秒間、ジャーナルにデータが追加されていません。
}

journal.window.home.health.quiet.elapsed.week = { $quantity ->
   *[other] { $device }から{ $count }週間、ジャーナルにデータが追加されていません。
}

journal.window.home.health.quiet.one.unknown = { $slot1 }{ $device }から最近、ジャーナルにデータが追加されていません。

journal.window.home.health.ready = すべて正常に動作しています

journal.window.home.health.residue.headline = 今、確認が必要なものはありません。

journal.window.home.health.unavailable.headline = 今、デバイスの状態がはっきりしません。

journal.window.home.health.unnamed.idle.issue = いずれかのデバイスのsolstoneアプリから最近、ジャーナルに何も追加されていません。

journal.window.home.health.upload.devices = { $quantity ->
   *[other] ジャーナルが{ $count }台のデバイスからのアップロードを受け付けられませんでした: { $devices }。
}

journal.window.home.held.activity.safety.check = アクティビティ処理は安全チェックのため保留中です。

journal.window.home.held.all.safety.check = 順番待ちの作業はすべて安全チェックのため保留中です。

journal.window.home.held.daily.safety.check = 日次処理は安全チェックのため保留中です。

journal.window.home.held.flush.safety.check = アクティビティの完了処理は安全チェックのため保留中です。

journal.window.home.held.queued.safety.check = 順番待ちの処理は安全チェックのため保留中です。

journal.window.home.held.search.safety.check = 検索の更新は安全チェックのため保留中です。

journal.window.home.held.segment.safety.check = 区間の処理は安全チェックのため保留中です。

journal.window.home.held.weekly.safety.check = 週の振り返りは安全チェックのため保留中です。

journal.window.home.integrity.incomplete.days = { $quantity ->
   *[other] { $total }日のうち{ $checked }日を確認した時点で、整合性チェックが停止しました。
}

journal.window.home.integrity.incomplete.unreadable = { $quantity ->
   *[other] 整合性チェック中に{ $count }日分を読み取れませんでした。
}

journal.window.home.integrity.issue.checksum.mismatch = { $quantity ->
   *[other] ディスク上の元のファイル{ $count }個が変更されました。
}

journal.window.home.integrity.issue.damaged.core = { $quantity ->
   *[other] ジャーナルの項目ファイル{ $count }個を読み取れませんでした。
}

journal.window.home.integrity.issue.damaged.transcript = { $quantity ->
   *[other] 保存済みの文字起こしまたはログファイル{ $count }個に破損した行があります。
}

journal.window.home.integrity.issue.heal.recurrence = 今週、ジャーナルの修復が2回以上必要になりました。

journal.window.home.integrity.issue.low.disk = ジャーナルがある場所の空き容量が少なくなっています。

journal.window.home.integrity.issue.missing.original = { $quantity ->
   *[other] 区間{ $count }個で、削除の控えがないまま元のファイルが見つかりません。
}

journal.window.home.integrity.issue.quarantined.ingest = { $quantity ->
   *[other] 受信ファイル{ $count }個が別に取り分けられました。
}

journal.window.home.integrity.issue.search = 検索の更新を完了できませんでした。

journal.window.home.integrity.issue.search.check.overdue = 毎日の検索チェックが最近完了していません。

journal.window.home.integrity.issue.search.edges.failed = 検索のつながり情報の更新を完了できませんでした。

journal.window.home.integrity.issue.search.newer.generation = 検索の更新には、より新しいバージョンのジャーナルが必要です。

journal.window.home.integrity.issue.search.prune.guarded = 検索に、外された日の項目がまだ残っています。

journal.window.home.integrity.issue.search.repeated.rebuild = 今週、検索の再構築が2回以上必要になりました。

journal.window.home.integrity.issue.zero.byte = { $quantity ->
   *[other] ディスク上の元のファイル{ $count }個が空です。
}

journal.window.home.integrity.not.checked.yet = まだ整合性チェックは実行されていません。

journal.window.home.integrity.unavailable = 前回の整合性チェックを読み取れませんでした。

journal.window.home.languages.pilot.hosted.unavailable.action = 思考ページを開く

journal.window.home.languages.pilot.hosted.unavailable.body = ジャーナルのコンピューターで{ $language }のローカル試験版を利用できます。{ $language }に設定された音声はジャーナル内で待機し、外へ送信されません。ローカル試験版を試すには、思考ページで音声の文字起こし先をジャーナルのコンピューターに切り替えてください。

journal.window.home.languages.pilot.hosted.unavailable.heading = { $language }の音声はコンフィデンシャル処理では使えません

journal.window.home.languages.pilot.hosted.unavailable.tell = うまく動く点も動かない点もぜひ聞かせてください。いつでもサポートの「レポートを作成」からお知らせください。

journal.window.home.languages.pilot.local.action = 文字起こし設定を開く

journal.window.home.languages.pilot.local.body.model.only = ジャーナルのコンピューターで、{ $language }の音声文字起こしをローカル試験版として試せるようになりました。まだインストールされておらず自動ダウンロードが許可されている場合、{ $language }に設定された待機中または新しい録音のために、音声認識モデルのファイル約{ $model_size }とローカル音声認識ヘルパーがダウンロードされます。コンフィデンシャル処理では{ $language }の文字起こしに対応していません。

journal.window.home.languages.pilot.local.body.no.estimate = ジャーナルのコンピューターで、{ $language }の音声文字起こしをローカル試験版として試せるようになりました。音声認識ファイルをダウンロードする必要があるかどうかは、文字起こし設定で確認してください。コンフィデンシャル処理では{ $language }の文字起こしに対応していません。

journal.window.home.languages.pilot.local.body.total = ジャーナルのコンピューターで、{ $language }の音声文字起こしをローカル試験版として試せるようになりました。まだインストールされておらず自動ダウンロードが許可されている場合、{ $language }に設定された待機中または新しい録音のために、音声認識ファイル約{ $total_size }がダウンロードされます。コンフィデンシャル処理では{ $language }の文字起こしに対応していません。

journal.window.home.languages.pilot.local.body.zero.extra = ジャーナルのコンピューターで、{ $language }の音声文字起こしをローカル試験版として試せるようになりました。{ $language }はすでにそこにある音声認識ファイルを使うため、追加のダウンロードはありません。コンフィデンシャル処理では{ $language }の文字起こしに対応していません。

journal.window.home.languages.pilot.local.heading = ジャーナルのコンピューターで{ $language }の音声を試せます

journal.window.home.languages.pilot.local.tell = うまく動く点も動かない点もぜひ聞かせてください。いつでもサポートの「レポートを作成」からお知らせください。

journal.window.home.languages.unsupported.body = { $language }を大切に考えており、完全な対応に向けて取り組んでいます。ここのボタンとメニューはジャーナルの言語設定では変わらず、journalアプリからこの画面を開いたとき（またはlinuxで「solstone journal open」を実行したとき）のコンピューターの言語に従います。{ $language }の音声をテキストにする機能はまだ準備ができていないため、その文字起こしは読める内容になりません。

journal.window.home.languages.unsupported.heading = solstoneが{ $language }でも使えるようになりました

journal.window.home.languages.unsupported.tell = うまく動いている点も動いていない点もぜひ聞かせてください。いつでもサポートの「レポートを作成」からお知らせください。

journal.window.home.languages.waits.body = { $language }を大切に考えており、完全な対応に向けて取り組んでいます。ここのボタンとメニューはジャーナルの言語設定では変わらず、journalアプリからこの画面を開いたとき（またはlinuxで「solstone journal open」を実行したとき）のコンピューターの言語に従います。{ $language }の音声をテキストにする機能はまだ準備ができていないため、新しい録音はジャーナルで待機します。この機能がジャーナルで使えるようになると、自動で文字起こしされます。

journal.window.home.link.label.all.connections = すべてのつながり →

journal.window.home.link.label.cancel.on.the.thinking.page = 思考ページでキャンセル →

journal.window.home.link.label.check.journal.status = ジャーナルの状態を確認 →

journal.window.home.link.label.check.system.health = システムの状態を確認 →

journal.window.home.link.label.health = システムの状態 →

journal.window.home.link.label.name.voices.in.speakers = 話者ページで声に名前を付ける →

journal.window.home.link.label.other.agents.and.pairing.codes = ほかのエージェントとペアリングコード →

journal.window.home.link.label.pair.a.device = デバイスをペアリング →

journal.window.home.link.label.try.again.on.the.thinking.page = 思考ページで再試行 →

journal.window.home.narrative.coverage.batch.counts = { $segment_quantity ->
   *[other] この更新分の項目{ $batch_segments }件中{ $processed_segments }件と、{ $activity_quantity ->
       *[other] アクティビティ{ $batch_activities }件中{ $processed_activities }件
    }が対象です。
}

journal.window.home.narrative.coverage.clock = これはできごとが起きた時刻ではなく、ジャーナルが処理した時刻です。

journal.window.home.narrative.coverage.day = { $activity_quantity ->
   *[other] 今日のアクティビティ{ $count }件から作成しました。
}

journal.window.home.narrative.coverage.day.since = { $activity_quantity ->
   *[other] 今日のアクティビティ{ $count }件と、{ $start_time }以降にジャーナルが処理した内容から作成しました。
}

journal.window.home.narrative.coverage.overlap = 項目は重なっている場合があります。これは1日全体の要約ではありません。

journal.window.home.narrative.coverage.started = { $start_time }以降に処理された項目を含みます。

journal.window.home.narrative.updated.timestamp = 更新: { $updated_at }

journal.window.home.needs.device.one = { $slot1 }{ $name }からジャーナルに接続できません。

journal.window.home.needs.devices.named = { $quantity ->
   *[other] { $count }台のデバイスからジャーナルに接続できません: { $names }。
}

journal.window.home.needs.devices.unnamed = { $quantity ->
   *[other] { $count }台のデバイスからジャーナルに接続できません。
}

journal.window.home.needs.devices.unnamed.count = { $quantity ->
   *[other] 名前のないデバイス{ $count }台
}

journal.window.home.needs.sources.failing = { $slot1 }{ $slot2 }いずれかのデバイスのsolstoneアプリで、{ $sources }をジャーナルに追加できていません。

journal.window.home.needs.voice.candidate.ready = ジャーナルで自分の声が見つかった可能性があります。サンプルをいくつか再生して、自分の声かどうか選んでください。

journal.window.home.needs.voice.damaged = 保存された声を読み取れません。話者ページで外してから、もう一度教えてください。

journal.window.home.needs.voice.declined.template = { $slot1 }声はまだセットアップされていません。{ $date }以降にジャーナルがもう一度探します。今すぐ教えることもできます。

journal.window.home.needs.voice.needs.more.audio = 声はまだセットアップされていません。ジャーナルは毎日探しますが、今すぐ教えることもできます。

journal.window.home.needs.voice.next.look.date = { $month }{ $day }日{ $slot1 }{ $slot2 }{ $weekday }曜日

journal.window.home.needs.voice.too.short.or.mixed = 声はまだセットアップされていません。これまでの発言は短いかほかの人の声が混ざっているものが多いため、教えるのがいちばん確実です。

journal.window.home.needs.voice.unusable = 今あるデータからは声をセットアップできません。話者ページで教えてください。

journal.window.home.night.briefing.not.written = 昨日はまとめられていません。

journal.window.home.night.gap.additional = { $quantity ->
   *[other] …ほか{ $count }件が完了しませんでした。
}

journal.window.home.night.gap.runs.failed = { $quantity ->
   *[other] { $label }の実行{ $count }回が完了しませんでした。
}

journal.window.home.night.gap.runs.failed.briefing = { $quantity ->
   *[other] 1日のまとめの実行{ $count }回が完了しませんでした。
}

journal.window.home.night.gap.runs.failed.documents = { $quantity ->
   *[other] 書類の実行{ $count }回が完了しませんでした。
}

journal.window.home.night.gap.runs.lost = { $quantity ->
   *[other] { $label }の実行{ $count }回を開始できませんでした。
}

journal.window.home.night.gap.runs.lost.briefing = { $quantity ->
   *[other] 1日のまとめの実行{ $count }回を開始できませんでした。
}

journal.window.home.night.gap.runs.lost.documents = { $quantity ->
   *[other] 書類の実行{ $count }回を開始できませんでした。
}

journal.window.home.night.notes.not.written = 昨日のメモがすべて作成されているわけではありません。

journal.window.home.night.processing.did.not.finish = 夜間の処理の一部が完了しませんでした。

journal.window.home.night.review.did.not.finish = 夜間の見直しが完了しませんでした。

journal.window.home.night.status.unavailable = 昨日の分の処理状態を確認できません。

journal.window.home.night.work.did.not.finish = 夜間の作業の一部が完了しませんでした。

journal.window.home.originals.back.today = 今日へ戻る

journal.window.home.originals.bulk.limit = 一度に選べるのは{ $selection_limit }件までです。何も削除されませんでした。

journal.window.home.originals.bulk.selection.count = { $quantity ->
   *[other] { $selected_count }件選択中
}

journal.window.home.originals.bulk.selection.over.cap = { $selected_count }件選択中。1回の操作の対象は最大{ $selection_limit }件です。

journal.window.home.originals.card.items.total = { $quantity ->
   *[other] { $total_count }件が待機中
}

journal.window.home.originals.card.page.total = { $quantity ->
   *[other] このページ: 元のファイル{ $original_count }個 · { $size }
}

journal.window.home.originals.confirm.bulk.delete.first = 元のファイル{ $original_count }個を削除します。

journal.window.home.originals.confirm.bulk.delete.third = それ以外のものは一緒に削除されません。

journal.window.home.originals.confirm.bulk.trash.third = ゴミ箱で待機したあと、ゴミ箱から消去され、その分の空き容量が戻ります。

journal.window.home.originals.confirm.bulk.trash.until.erase.first = 元のファイル{ $original_count }個をゴミ箱へ移動します。

journal.window.home.originals.confirm.bulk.trash.until.erase.fourth = それまでは復元できます。

journal.window.home.originals.confirm.bulk.trash.until.erase.third = { $days_quantity ->
   *[other] { $retention_days }日後にゴミ箱から消去され、その分の空き容量が戻ります。
}

journal.window.home.originals.confirm.delete.action = { $quantity ->
   *[other] 削除
}

journal.window.home.originals.confirm.delete.default.stream.first = { $quantity ->
   *[other] { $date_and_time }の元のファイル{ $original_count }個を削除します。
}

journal.window.home.originals.confirm.delete.heading = { $quantity ->
   *[other] 元のファイルを削除しますか？
}

journal.window.home.originals.confirm.delete.named.stream.first = { $quantity ->
   *[other] { $date_and_time } · { $stream_name }の元のファイル{ $original_count }個を削除します。
}

journal.window.home.originals.confirm.delete.named.stream.fourth = 元に戻すことはできません。

journal.window.home.originals.confirm.delete.named.stream.second = バックアップには、ここからは確認できないコピーが残っています。

journal.window.home.originals.confirm.delete.named.stream.third = { $quantity ->
   *[other] それ以外のものは一緒に削除されません。
}

journal.window.home.originals.confirm.mixed.delete.first = { $quantity ->
   *[other] 削除される項目は、バックアップによってデバイスの外へコピーされたものです。
}

journal.window.home.originals.confirm.mixed.delete.third = { $quantity ->
   *[other] 削除すると元に戻すことはできません。
}

journal.window.home.originals.confirm.mixed.summary = これらの元のファイルのうち{ $deleted_count }個を削除し、{ $trashed_count }個をゴミ箱へ移動します。それ以外のものは一緒に削除されません。

journal.window.home.originals.confirm.mixed.trash.first = { $quantity ->
   *[other] ゴミ箱へ移動される項目はそこで待機したあと、ゴミ箱から消去され、その分の空き容量が戻ります。
}

journal.window.home.originals.confirm.mixed.trash.until.erase.first = { $quantity ->
   *[other] ゴミ箱へ移動される項目は{ $days_quantity ->
       *[other] { $retention_days }日後
    }に消去され、その分の空き容量が戻ります。
}

journal.window.home.originals.confirm.trash.named.stream.third = { $quantity ->
   *[other] ゴミ箱で待機したあと、ゴミ箱から消去され、その分の空き容量が戻ります。
}

journal.window.home.originals.confirm.trash.until.erase.default.stream.first = { $quantity ->
   *[other] { $date_and_time }の元のファイル{ $original_count }個をゴミ箱へ移動します。
}

journal.window.home.originals.confirm.trash.until.erase.named.stream.first = { $quantity ->
   *[other] { $date_and_time } · { $stream_name }の元のファイル{ $original_count }個をゴミ箱へ移動します。
}

journal.window.home.originals.confirm.trash.until.erase.named.stream.fourth = { $quantity ->
   *[other] それまでは復元できます。
}

journal.window.home.originals.confirm.trash.until.erase.named.stream.third = { $quantity ->
   *[other] { $days_quantity ->
       *[other] { $retention_days }日後にゴミ箱から消去され、その分の空き容量が戻ります。
    }
}

journal.window.home.originals.copy.bulk.clear = 選択を解除

journal.window.home.originals.copy.bulk.delete = 選択項目を削除

journal.window.home.originals.copy.bulk.keep = 選択項目を残す

journal.window.home.originals.copy.bulk.select.all = このページを選択

journal.window.home.originals.copy.card.empty = 対応を待っているものはありません。

journal.window.home.originals.copy.card.loading = 元のファイルを読み込んでいます…

journal.window.home.originals.copy.card.subhead = 削除の印が付いた元の音声と動画、および削除が途中で終わった項目です。ここで印が付いたものは、承認するまで削除されません。

journal.window.home.originals.copy.card.support = サポートに問い合わせる

journal.window.home.originals.copy.card.too.large = この項目の削除の詳細は大きすぎて、ここでは確認できません。

journal.window.home.originals.copy.card.unavailable = リストを読み込めませんでした。

journal.window.home.originals.copy.confirm.cancel = キャンセル

journal.window.home.originals.copy.confirm.go.trash = ゴミ箱へ移動

journal.window.home.originals.copy.confirm.recover.body = 途中で止まった削除をすべて完了します。まだ削除されていない元のファイルは元の区間へ戻ります。残りは削除されたままになり、保持設定で印が付いたものはゴミ箱にあります。

journal.window.home.originals.copy.confirm.recover.go = 完了

journal.window.home.originals.copy.confirm.recover.heading = 止まった削除を完了しますか？

journal.window.home.originals.copy.done.clause.halted = そこで停止しました。

journal.window.home.originals.copy.done.clause.nothing.deleted = 何も削除されませんでした。

journal.window.home.originals.copy.done.declined.failed = リストから外せなかったため、残っています。何も削除されませんでした。

journal.window.home.originals.copy.done.declined.gone = 選んだ項目はもうリストにありません。すでに削除されたか、残された可能性があります。

journal.window.home.originals.copy.done.declined.gone.some = 選んだ項目の一部はもうリストにないため、何も変更しませんでした。残っているものから選び直してください。

journal.window.home.originals.copy.done.declined.unknown = 何も削除されませんでした。まだリストにあるかどうかは不明です。

journal.window.home.originals.copy.done.kept.offload = 当面残しました。次回のバックアップ後にまた表示されます。

journal.window.home.originals.copy.done.kept.policy = 当面残しました。次にリストのこの部分が再構築されるときにまた表示されます。

journal.window.home.originals.copy.done.open.trash = ゴミ箱を開く

journal.window.home.originals.copy.done.recover.failed = 完了できませんでした。残りはそのままあります。

journal.window.home.originals.copy.done.recover.unknown = 結果を確認できる前に完了処理が止まりました。どこまで終わったかは不明です。

journal.window.home.originals.copy.done.recovered = 止まっていた削除が完了しました。

journal.window.home.originals.copy.done.recovered.leftover = 一部は完了しましたが、止まっていた削除がまだ1件以上残っています。

journal.window.home.originals.copy.done.recovered.none = 完了すべき残りの作業はありませんでした。

journal.window.home.originals.copy.done.unknown = 結果を確認できる前に削除が止まりました。何が削除され、何が削除されていないかは不明です。

journal.window.home.originals.copy.failed.badge = 完了しませんでした

journal.window.home.originals.copy.failed.body = 始めた削除が途中で止まりました。完了させると、まだ削除されていない元のファイルは戻り、残りは削除されたままになります。

journal.window.home.originals.copy.failed.finish = 削除を完了

journal.window.home.originals.copy.operation.completed = 削除が完了しました。

journal.window.home.originals.copy.operation.held = 削除はまだ完全には終わっていません。

journal.window.home.originals.copy.operation.record.unavailable = 削除の控えは利用できません。

journal.window.home.originals.copy.operation.refused = 削除は始まりませんでした。

journal.window.home.originals.copy.operation.running = 削除を実行中です。

journal.window.home.originals.copy.operation.stop = 削除を停止

journal.window.home.originals.copy.operation.stop.pending = 停止を依頼しています。

journal.window.home.originals.copy.operation.stopping = 停止を依頼しました。処理が終わるのを待っています。

journal.window.home.originals.copy.operation.submitting = 削除の依頼を送信しています。

journal.window.home.originals.copy.operation.unavailable = 現在の結果を確認できませんでした。

journal.window.home.originals.copy.operation.unknown = 何が削除され、何が削除されていないかは不明です。

journal.window.home.originals.copy.page.selection = 選択はこのページに適用され、ページを切り替えると解除されます。

journal.window.home.originals.copy.row.delete = 元のファイルを削除

journal.window.home.originals.copy.row.keep = 当面残す

journal.window.home.originals.group.delete.heading = { $group_name }の元のファイルを削除しますか？

journal.window.home.originals.group.delete.permanent = { $quantity ->
   *[other] 元のファイル{ $original_count }個（{ $size }）が、ゴミ箱を通らずに今すぐ削除されます。
}

journal.window.home.originals.group.delete.rest = テキスト、メモ、そのほかすべては残ります。

journal.window.home.originals.group.delete.trash = { $quantity ->
   *[other] 元のファイル{ $original_count }個（{ $size }）がゴミ箱へ移動します。
}

journal.window.home.originals.group.heading = 月とデバイス別

journal.window.home.originals.group.keep.backup = バックアップでコピーされたものは、次回のバックアップ後にまたこのリストに表示されます。

journal.window.home.originals.group.keep.count = { $quantity ->
   *[other] 元のファイル{ $original_count }個（{ $size }）が元の場所に残ります。
}

journal.window.home.originals.group.keep.heading = { $group_name }の元のファイルを当面残しますか？

journal.window.home.originals.group.keep.retention = 保持設定で印が付いたものは、次にこのリストが再構築されるとき（毎日）にまた表示されます。

journal.window.home.originals.group.left.count = { $quantity ->
   *[other] 元のファイルが{ $original_count }個残っています。
}

journal.window.home.originals.group.left.none = ここで判断すべき項目は残っていません。

journal.window.home.originals.group.left.out = { $quantity ->
   *[other] 録音{ $recording_count }件はこれに含まれません。1件ずつ確認してください。
}

journal.window.home.originals.group.nothing.done = 何も削除されず、リストからも外されませんでした。

journal.window.home.originals.group.one.by.one = 1件ずつ

journal.window.home.originals.group.open = これらだけ表示

journal.window.home.originals.group.progress.delete = { $quantity ->
   *[other] 削除中: これまでに元のファイル{ $original_count }個中{ $done_count }個。
}

journal.window.home.originals.group.progress.keep = { $quantity ->
   *[other] 残す処理中: これまでに元のファイル{ $original_count }個中{ $done_count }個。
}

journal.window.home.originals.group.show.all = 元のファイルをすべて表示

journal.window.home.originals.group.show.more = さらに{ $group_count }件を表示

journal.window.home.originals.group.stay.open = 完了するまでこのページを表示したままにしてください。離れるか切り替えると停止します。

journal.window.home.originals.group.stop = 停止

journal.window.home.originals.group.stopped.changed = 回答したあとでこの中のいずれかが変わったため停止しました。

journal.window.home.originals.group.stopped.days = 回答したあとでゴミ箱の待機日数が変わったため停止しました。

journal.window.home.originals.group.stopped.hidden = このページが表示されなくなったため停止しました。

journal.window.home.originals.group.stopped.left = { $group_name }: このページを離れたため停止しました。すでに処理中だった元のファイルは完了している可能性があります。ここに表示されているのは残りの項目です。

journal.window.home.originals.group.stopped.look = この項目を個別に確認:

journal.window.home.originals.group.stopped.notkept = この中の一部をリストから外せなかったため停止しました。

journal.window.home.originals.group.stopped.owner = 停止の操作により停止しました。

journal.window.home.originals.group.stopped.partial = この中の1件が予定どおりに進まなかったため停止しました。

journal.window.home.originals.group.stopped.refused = 次の元のファイルの処理を開始できませんでした。バックアップ中や別のウィンドウでジャーナルを開いているなど、ほかの処理がこれらの元のファイルを使っている可能性があります。

journal.window.home.originals.group.stopped.unknown = 直前の項目に何が起きたか不明なため停止しました。

journal.window.home.originals.group.stopped.unread = 次の項目を読み取れなかったため停止しました。

journal.window.home.originals.group.stopping = 停止しています。処理中のものが終わるのを待っています。

journal.window.home.originals.group.unfinished = { $quantity ->
   *[other] 録音{ $recording_count }件の削除が完了しませんでした。下のリストから完了できます。
}

journal.window.home.originals.group.unread = これらの元のファイルを読み取れませんでした。何も削除されませんでした。

journal.window.home.originals.group.wait = 削除を実行中です。完了すると、さらに削除したり残したりできます。

journal.window.home.originals.heading.count = { $quantity ->
   *[other] 元のファイル · { $count }件
}

journal.window.home.originals.page.item.range = { $total_items }件中{ $first_item }～{ $last_item }件目

journal.window.home.originals.page.title = 確認する元のファイル

journal.window.home.originals.receipt.deleted = { $quantity ->
   *[other] 元のファイル{ $original_count }個を削除しました。
}

journal.window.home.originals.receipt.kept = { $quantity ->
   *[other] { $original_count }個を当面残しました。
}

journal.window.home.originals.receipt.moved.to.trash = { $quantity ->
   *[other] 元のファイル{ $original_count }個をゴミ箱へ移動しました。
}

journal.window.home.originals.receipt.none.deleted = { $quantity ->
   *[other] 削除できませんでした。何も削除されませんでした。
}

journal.window.home.originals.receipt.not.kept = { $quantity ->
   *[other] ほか{ $remaining_count }個はリストから外せなかったため、残っています。
}

journal.window.home.originals.receipt.not.removed = { $quantity ->
   *[other] ほか{ $remaining_count }個は削除できませんでした。
}

journal.window.home.originals.receipt.placed.unknown = { $quantity ->
   *[other] 元のファイル{ $original_count }個は削除されたかゴミ箱へ移動されましたが、ゴミ箱を読み取れないためどちらか不明です。
}

journal.window.home.originals.receipt.refused.named = { $original_name }: { $reason }

journal.window.home.originals.receipt.refused.reason = { $reason }

journal.window.home.originals.receipt.space.after.erase = { $quantity ->
   *[other] { $erase_day }に消去され、その分の空き容量が戻ります。ゴミ箱から早めに消去することもできます。
}

journal.window.home.originals.receipt.space.without.erase.day = { $quantity ->
   *[other] ゴミ箱から消去すると、その分の空き容量が戻ります。
}

journal.window.home.originals.row.contents.count = { $quantity ->
   *[other] 元のファイル{ $original_count }個 · { $size }
}

journal.window.home.originals.row.copied.by.backup = { $quantity ->
   *[other] バックアップによってデバイスの外へコピーされた元のファイル{ $original_count }個。
}

journal.window.home.originals.row.copied.by.backup.detail = { $quantity ->
   *[other] まだそこにあるかどうか確認する方法はありません。
}

journal.window.home.originals.row.identity.stream = { $date_and_time } · { $stream_name }

journal.window.home.originals.row.marked.by.retention = { $quantity ->
   *[other] 保持設定で印が付いた元のファイル{ $original_count }個。
}

journal.window.home.originals.row.marked.by.retention.detail = リストのこの部分は毎日再構築されます。

journal.window.home.originals.row.nothing.else.goes = { $quantity ->
   *[other] それ以外のものは一緒に削除されません。
}

journal.window.home.originals.row.preview = この場面を見る

journal.window.home.originals.row.says.described = 説明: { $words }

journal.window.home.originals.row.says.heard = 発話: 「{ $words }」

journal.window.home.originals.row.says.not.read = まだ読み取っていないため、表示できる言葉がありません。

journal.window.home.originals.row.says.nothing.heard = 発話が見つかりませんでした。

journal.window.home.originals.row.says.nothing.shown = 画面上に文字は見つかりませんでした。

journal.window.home.originals.row.says.private = 含めない設定にしたため、表示できる言葉がありません。

journal.window.home.originals.row.says.shown = 画面に表示: 「{ $words }」

journal.window.home.originals.row.says.unreadable = 言葉を読み取れませんでした。

journal.window.home.originals.selection.label = { $checkbox } この項目を選択

journal.window.home.response.briefing.invalid = まとめの応答の形式が正しくありません

journal.window.home.response.pulse.failed = pulseを読み込めませんでした

journal.window.home.response.pulse.invalid = pulseの応答の形式が正しくありません

journal.window.home.response.yesterday.failed = 昨日の分を読み込めませんでした。

journal.window.home.section.heading.connections = つながり

journal.window.home.section.heading.getting.started = はじめに

journal.window.home.section.heading.next = 次にやること

journal.window.home.section.heading.your.week = 週

journal.window.home.security.device = { $slot1 }{ $slot2 }{ $slot3 }{ $slot4 }{ $device }上のsolstoneアプリにセキュリティ修正が適用されていません。{ $version }以降へアップデートしてください。

journal.window.home.security.journal = { $slot1 }{ $slot2 }ジャーナルにセキュリティ修正が適用されていません。{ $version }以降へアップデートしてください。

journal.window.home.security.unnamed.device = いずれかのデバイス上のsolstoneアプリにセキュリティ修正が適用されていません。{ $version }以降へアップデートしてください。

journal.window.home.setup.action.choose = 選択 →

journal.window.home.setup.action.finish = 完了 →

journal.window.home.setup.agent.choose.connector = { $slot1 }と入力し、{ $agent }で

journal.window.home.setup.agent.description = { $slot1 }{ $slot2 }{ $agent }または別のエージェントがジャーナルを読めるようにします。

journal.window.home.setup.phone.download = { $slot1 }{ $site }でスマートフォンにsolstoneを入手し、ジャーナルとペアリングしてください。

journal.window.home.setup.speech.package.repair = journalアプリを修復または再インストールしてから、ジャーナルを再起動してください。

journal.window.home.shape.duplicates.count = { $quantity ->
   *[other] 重複の候補{ $count }件
}

journal.window.home.shape.heading = 整える準備ができました

journal.window.home.shape.originals.count = { $quantity ->
   *[other] 確認する元のファイル{ $count }個
}

journal.window.home.shape.suggestions.count = { $quantity ->
   *[other] 確認する候補{ $count }件
}

journal.window.home.shape.voice.candidate = この声が自分の声か確認

journal.window.home.shape.voice.teach = 自分の声を教える

journal.window.home.status.backup.attention = 暗号化バックアップの確認が必要です。

journal.window.home.status.backup.auth.failed = バックアップキーでバックアップ先を開けませんでした。状態画面でバックアップを確認してください。

journal.window.home.status.device.active = { $device } · { $relative }

journal.window.home.status.device.awaiting = { $device } · まだ追加なし

journal.window.home.status.device.quiet = { $device } · { $age }動きなし

journal.window.home.status.device.turned.away = { $device } · アップロードが受け付けられませんでした

journal.window.home.status.devices.awaiting.count = { $quantity ->
   *[other] まだ何も追加されていないデバイス{ $count }台
}

journal.window.home.status.devices.none = まだペアリング済みのデバイスはありません。

journal.window.home.status.devices.pair = デバイスをペアリング

journal.window.home.status.headline.quiet = 今はすべて静かです

journal.window.home.status.headline.ready.empty = ジャーナルの準備ができました

journal.window.home.status.headline.uncertain = 今は確認できない項目があります

journal.window.home.status.import.action = 確認して開始

journal.window.home.status.import.more.count = { $quantity ->
   *[other] ほか{ $count }件
}

journal.window.home.status.import.ready = { $source } · 確認できます

journal.window.home.status.import.swept.note = 受け取った1時間後に、ジャーナルが待機中のコピーを削除します。

journal.window.home.status.import.waiting.note = 開始前に確認できます。

journal.window.home.status.search.attention = 検索の確認が必要です。

journal.window.home.status.service.restarting = { $service }が停止と再起動を繰り返しています。

journal.window.home.status.service.stopped = { $service }が停止し、自動で再起動しませんでした。

journal.window.home.status.transcripts.today = 記憶画面で今日を見る

journal.window.home.text.backup.status.is.unavailable = バックアップの状態を確認できません。

journal.window.home.text.no.time.measured = 時間の測定なし

journal.window.home.text.originals.the.list.couldn.t.be = 元のファイル · リストを読み込めませんでした。

journal.window.home.text.queued.work.status.is.unavailable = 順番待ちの作業の状態を確認できません。

journal.window.home.text.service.status.is.unavailable = サービスの状態を確認できません。

journal.window.home.text.the.backup.key.couldn.t.open = バックアップキーでバックアップ先を開けませんでした。システムの状態画面でバックアップを確認してください。

journal.window.home.time.ago.day = { $quantity ->
   *[other] { $count }日前
}

journal.window.home.time.ago.hour = { $quantity ->
   *[other] { $count }時間前
}

journal.window.home.time.ago.minute = { $quantity ->
   *[other] { $count }分前
}

journal.window.home.time.ago.month = { $quantity ->
   *[other] { $count }か月前
}

journal.window.home.time.ago.second = { $quantity ->
   *[other] { $count }秒前
}

journal.window.home.time.ago.week = { $quantity ->
   *[other] { $count }週間前
}

journal.window.home.today.activity.count = { $quantity ->
   *[other] アクティビティ{ $activity_count }件
}

journal.window.home.today.activity.preview.count = { $quantity ->
   *[other] アクティビティ{ $activity_count }件中{ $preview_count }件
}

journal.window.home.today.duration.hour.and.minute.count = { $quantity ->
   *[other] { $hours }時間{ $minute_quantity ->
       *[other] { $minutes }分
    }
}

journal.window.home.today.duration.hour.count = { $quantity ->
   *[other] { $hours }時間
}

journal.window.home.today.duration.minute.count = { $quantity ->
   *[other] { $minutes }分
}

journal.window.home.today.experiences.note = 今日の体験は、1日が終わったあとにまとめられます。

journal.window.home.today.facets.measured.count = { $quantity ->
   *[other] 分野ごとの時間 · アクティビティ{ $activity_count }件中{ $measured_count }件で測定
}

journal.window.home.today.nothing.written.yet = 今日のまとめの文章はまだありません。1日が進むにつれて、ジャーナルがここに書き足していきます。

journal.window.home.today.summary.not.written.yet = 今日の要約はまだ作成されていません。

journal.window.home.visible.text.add.your.phone = スマートフォンを追加

journal.window.home.visible.text.and.authenticate = を選んで認証してください。

journal.window.home.visible.text.choose.another.way.when.you.re = 準備ができたら別の方法を選べます。それまではジャーナルがすべて残します。

journal.window.home.visible.text.connect.an.agent = エージェントを接続

journal.window.home.visible.text.connections.are.unavailable.right.now = つながりは、今は利用できません。

journal.window.home.visible.text.connections.found.in.your.journal = ジャーナルで見つかったつながり

journal.window.home.visible.text.couldn.t.be.written.out = の区間は書き出せませんでした。

journal.window.home.visible.text.downloading.the.local.model = ローカルモデルをダウンロード中

journal.window.home.visible.text.downloading.the.speech.model = 音声認識モデルをダウンロード中

journal.window.home.visible.text.from = 開始時刻

journal.window.home.visible.text.from.your.devices.and.apps = デバイスとアプリから

journal.window.home.visible.text.hasn.t.been.written.out.yet = の区間はまだ書き出されていません。

journal.window.home.visible.text.it.appears.here.as.text = ここにテキストとして表示されます。

journal.window.home.visible.text.leave.out.of.this.week = この週から外す

journal.window.home.visible.text.left.out.of.this.week = この週から除外済み ·

journal.window.home.visible.text.loading.your.week = 週を読み込んでいます…

journal.window.home.visible.text.next = 次へ

journal.window.home.visible.text.no.direct.connections.yet = 直接接続はまだありません。

journal.window.home.visible.text.no.named.connections.yet = 名前の付いた接続はまだありません。

journal.window.home.visible.text.no.speech.was.found.in.the = 開始時刻が

journal.window.home.visible.text.nothing.from.yesterday.to.write.up = 昨日はまとめるものがありません。

journal.window.home.visible.text.nothing.from.yesterday.was.written.up = 昨日のまとめは作成されていません。

journal.window.home.visible.text.nothing.with.sound.has.reached.your = 音を含むものはまだジャーナルに入っていません。試すにはsolstoneアプリでマイクをオンにしてください。

journal.window.home.visible.text.often.around.events.only = よく近くにいる、予定のみ

journal.window.home.visible.text.on.your.calendar.only = カレンダー上のみ

journal.window.home.visible.text.on.your.journal.s.computer.run = ジャーナルのコンピューターで次を実行:

journal.window.home.visible.text.only.this.week.changes.the.memory = 変更されるのはこの週だけです。記憶はジャーナルに残ります。

journal.window.home.visible.text.opens.where.it.came.from.so = 元の場所を開くので確認できます。

journal.window.home.visible.text.previous = 前へ

journal.window.home.visible.text.say.a.sentence.out.loud = 声に出して1文話してください

journal.window.home.visible.text.say.something.next = の区間では発話が見つかりませんでした。何か話すと、次の区間に表示されます。

journal.window.home.visible.text.some.source.material.was.unavailable = 一部の元の資料は利用できませんでした:

journal.window.home.visible.text.speech.from = 開始時刻が

journal.window.home.visible.text.the.local.model.didn.t.finish = ローカルモデルのダウンロードが完了しませんでした。

journal.window.home.visible.text.the.segment.from = 開始時刻が

journal.window.home.visible.text.the.speech.model.didn.t.finish = 音声認識モデルのダウンロードが完了しませんでした。

journal.window.home.visible.text.then.type = 次に

journal.window.home.visible.text.this.isn.t.right = これは違います

journal.window.home.visible.text.try.again = 再試行

journal.window.home.visible.text.waiting.for.the.next.segment.this = 次の区間を待っています。数分かかることがあります。

journal.window.home.visible.text.was.written.out = の区間の発話を書き出しました。

journal.window.home.visible.text.what.this.summary.covers.wasn.t = この要約の対象範囲は一緒に保存されませんでした。

journal.window.home.visible.text.yesterday.is.being.written.up = 昨日の分をまとめています…

journal.window.home.visible.text.your.journal.keeps.everything.until.you = その操作をするまで、ジャーナルがすべて残します。

journal.window.home.vitals.last.check.timestamp = 前回の確認: { $checked_at }。

journal.window.home.vitals.last.known = 直近の状態:{ $slot1 }{ $issue }

journal.window.home.vitals.last.reached.timestamp = ジャーナルへの最終接続: { $last_reached_at }

journal.window.home.week.card.empty = この週に表示するものは何もありません。

journal.window.home.week.card.first.choose = 思考を行う場所を選ぶと、最初の1週間が表示されます。

journal.window.home.week.card.first.due.friday = 最初の1週間は金曜日に表示されます。

journal.window.home.week.card.first.due.monday = 最初の1週間は月曜日に表示されます。

journal.window.home.week.card.first.due.saturday = 最初の1週間は土曜日に表示されます。

journal.window.home.week.card.first.due.sunday = 最初の1週間は日曜日に表示されます。

journal.window.home.week.card.first.due.thursday = 最初の1週間は木曜日に表示されます。

journal.window.home.week.card.first.due.tuesday = 最初の1週間は火曜日に表示されます。

journal.window.home.week.card.first.due.wednesday = 最初の1週間は水曜日に表示されます。

journal.window.home.week.card.next.choose = 思考を行う場所を選ぶと、次の週が表示されます。

journal.window.home.week.card.next.due.friday = 次の週は金曜日に表示されます。

journal.window.home.week.card.next.due.monday = 次の週は月曜日に表示されます。

journal.window.home.week.card.next.due.saturday = 次の週は土曜日に表示されます。

journal.window.home.week.card.next.due.sunday = 次の週は日曜日に表示されます。

journal.window.home.week.card.next.due.thursday = 次の週は木曜日に表示されます。

journal.window.home.week.card.next.due.tuesday = 次の週は火曜日に表示されます。

journal.window.home.week.card.next.due.wednesday = 次の週は水曜日に表示されます。

journal.window.home.week.card.unchecked = 週を確認できませんでした。

journal.window.home.week.cell.accessible.left.out = { $weekday } { $day }、ジャーナルにあります、このページに記憶はありません

journal.window.home.week.cell.accessible.memory = { $weekday } { $day }、この日の記憶

journal.window.home.week.cell.accessible.not.ready = { $weekday } { $day }、時間までに準備できませんでした

journal.window.home.week.cell.accessible.nothing.shared = { $weekday } { $day }、ジャーナルに何もありません

journal.window.home.week.cell.accessible.unknown = { $weekday } { $day }、{ $legacy_space }

journal.window.home.week.cell.accessible.unreadable = { $weekday } { $day }、読み取れませんでした

journal.window.home.week.day.activities.summary = { $quantity ->
   *[other] この日のアクティビティ（{ $count }件）
}

journal.window.home.week.day.long.friday = 金曜日

journal.window.home.week.day.long.monday = 月曜日

journal.window.home.week.day.long.saturday = 土曜日

journal.window.home.week.day.long.sunday = 日曜日

journal.window.home.week.day.long.thursday = 木曜日

journal.window.home.week.day.long.tuesday = 火曜日

journal.window.home.week.day.long.wednesday = 水曜日

journal.window.home.week.day.open.activities = アクティビティで開く

journal.window.home.week.day.short.fri = 金

journal.window.home.week.day.short.mon = 月

journal.window.home.week.day.short.sat = 土

journal.window.home.week.day.short.sun = 日

journal.window.home.week.day.short.thu = 木

journal.window.home.week.day.short.tue = 火

journal.window.home.week.day.short.wed = 水

journal.window.home.week.day.short.with.number = { $weekday }{ $slot1 }{ $day }

journal.window.home.week.days.conjunction = { $leading }{ $slot1 }と{ $slot2 }{ $last }

journal.window.home.week.days.heading = 日ごと

journal.window.home.week.days.no.memory = { $days }の記憶はここにはありません。

journal.window.home.week.days.nothing.shared = { $days }のものはジャーナルに何もありません。

journal.window.home.week.days.unreadable = { $slot1 }{ $slot2 }{ $days }の一部を読み取れませんでした。

journal.window.home.week.days.unready = { $quantity ->
   *[other] { $days }は時間までに準備できませんでした。
}

journal.window.home.week.end = この週は以上です。

journal.window.home.week.intro.empty = この週のものはこのページに表示されていません。

journal.window.home.week.intro.memories = { $quantity ->
   *[other] 週の記憶（{ $count }日分）。
}

journal.window.home.week.leave.out.apply.failed = 外せませんでした。何も変更されていません。

journal.window.home.week.leave.out.undo.failed = 元に戻せませんでした。何も変更されていません。

journal.window.home.week.left.out.unreadable = 外した記憶を確認できなかったため、すべて表示されています。

journal.window.home.week.load.failed = この週を読み込めませんでした。再読み込みしてもう一度お試しください。

journal.window.home.week.menu.accessible.name = { $slot1 }{ $day }の詳細メニュー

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

journal.window.home.week.navigation.today = 今日

journal.window.home.week.peek.briefing = { $slot1 }{ $day }の1日のまとめから

journal.window.home.week.peek.moment = その場面を開く →

journal.window.home.week.peek.thinking = 思考ページで開く →

journal.window.home.week.said.heading = 自分の発言

journal.window.home.week.said.leave.out.scope = 変更されるのはこの週だけです。発言はジャーナルに残ります。

journal.window.home.week.said.open = 発言した場所を開く →

journal.window.home.week.said.unreadable = 「自分の発言」の一覧を読み取れませんでした。

journal.window.home.week.source.link = ソース

journal.window.home.week.title.current = { $slot1 }{ $slot2 }{ $month }{ $day }日の週

journal.window.home.week.title.with.year = { $slot1 }{ $slot2 }{ $slot3 }{ $year }年{ $month }{ $day }日の週

journal.window.home.week.unreadable.current = { $slot1 }{ $slot2 }{ $slot3 }{ $month }{ $day }日の週を読み取れませんでした。

journal.window.home.week.unreadable.with.year = { $slot1 }{ $slot2 }{ $slot3 }{ $year }年{ $month }{ $day }日の週を読み取れませんでした。

journal.window.home.welcome.first.week.framing = ジャーナルに残すものの多くは、約1週間たち、傾向を示せるだけの日がたまったころに役立ち始めます。今の時点で動いているものは次のとおりです:

journal.window.home.window.explanation.backup.status.is.unavailable.right.now = 現在、バックアップの状態を確認できません。

journal.window.home.window.explanation.choose.where.the.thinking.happens = 思考を行う場所を選択

journal.window.home.window.explanation.couldn.t.bring.this.back.nothing = 元に戻せませんでした。何も変更されていません。

journal.window.home.window.explanation.couldn.t.leave.this.out.nothing = 外せませんでした。何も変更されていません。

journal.window.home.window.explanation.couldn.t.refresh.narrative.showing.last = その日の流れを更新できませんでした。直近の状態を表示しています。

journal.window.home.window.explanation.couldn.t.refresh.service.status.showing = サービスの状態を更新できませんでした。直近の状態を表示しています。

journal.window.home.window.explanation.finish.setting.up.confidential.processing = コンフィデンシャル処理のセットアップを終える

journal.window.home.window.explanation.finish.setting.up.local.thinking = ローカル思考のセットアップを終える

journal.window.home.window.explanation.finish.setting.up.your.own.model = 自分のモデルのセットアップを終える

journal.window.home.window.explanation.queued.work.status.is.unavailable.right = 現在、順番待ちの作業の状態を確認できません。

journal.window.home.window.explanation.reload.to.try.again = 再読み込みして、もう一度お試しください。

journal.window.home.window.explanation.service.status.is.unavailable.right.now = 現在、サービスの状態を確認できません。

journal.window.home.window.explanation.this.is.where.your.day.comes = 1日の出来事のまとめや、関わった人、関連するものがここに集まります。solstoneアプリに共有したものがジャーナルに入るにつれて、セクションが表示されます。

journal.window.home.window.explanation.time.in.each.facet = 分野ごとの時間

journal.window.home.window.explanation.yesterday.shows.here.once.confidential.processing = コンフィデンシャル処理のセットアップを終えると、昨日の分がここに表示されます。

journal.window.home.window.explanation.yesterday.shows.here.once.local.thinking = ローカル思考のセットアップを終えると、昨日の分がここに表示されます。

journal.window.home.window.explanation.yesterday.shows.here.once.you.choose = 思考を行う場所を選ぶと、昨日の分がここに表示されます。

journal.window.home.window.explanation.yesterday.shows.here.once.your.own = 自分のモデルのセットアップを終えると、昨日の分がここに表示されます。

journal.window.home.window.explanation.yesterday.shows.here.the.morning.after = ジャーナルに何かが入った翌朝に、昨日の分がここに表示されます。

journal.window.home.window.explanation.your.first.day.shows.here.by = 最初の1日の分は、ジャーナルの最初の夜のあと10:00までにここに表示されます。

journal.window.home.window.explanation.your.journal.s.computer.can.t = ジャーナルのコンピューターでは、ローカル思考を実行できません

journal.window.home.yesterday.activities.heading = アクティビティ

journal.window.home.yesterday.experiences.heading = 体験

journal.window.sol.link.capability.runtime.unavailable = journalアプリはこのローカルランタイムを提供していません

journal.window.sol.link.fit.blocked.gpu.absent = このコンピューターにはローカル思考に対応するGPUがないため、自分のモデルが初期選択されています。

journal.window.sol.link.fit.blocked.gpu.memory = このコンピューターのGPUメモリは{ $gb } GBです。ローカル思考には6 GB以上のGPUが必要なため、自分のモデルが初期選択されています。

journal.window.sol.link.fit.blocked.mac.memory = このmacのメモリは{ $gb } GBです。ローカル思考には16 GB以上必要なため、自分のモデルが初期選択されています。

journal.window.sol.link.fit.blocked.platform = このコンピューターではローカル思考を利用できないため、自分のモデルが初期選択されています。

journal.window.sol.link.fit.tight.cpu.transcription = ここではローカル思考が動きますが、音声の文字起こしもCPU上で一緒に動きます。このコンピューターの負荷を軽く保つため自分のモデルが初期選択されていますが、ローカル思考を選んで思考ページで使っていない時間帯に処理をスケジュールすることもできます。

journal.window.sol.link.fit.tight.gpu.vram = このコンピューターのGPUメモリは{ $gb } GBです。ここではローカル思考が動きますが、実行中は数GBのメモリを使います。このコンピューターの負荷を軽く保つため自分のモデルが初期選択されていますが、ローカル思考を選んで思考ページで使っていない時間帯に処理をスケジュールすることもできます。

journal.window.sol.link.fit.tight.low.ram = このコンピューターのメモリは{ $gb } GBです。ローカル思考は実行中に数GBのメモリを使います。このコンピューターの負荷を軽く保つため自分のモデルが初期選択されていますが、ローカル思考を選んで思考ページで使っていない時間帯に処理をスケジュールすることもできます。

journal.window.sol.link.fit.tight.mac.available = このmacの現在の空きメモリは{ $gb } GBです。ローカル思考は実行中に数GBのメモリを使います。このコンピューターの負荷を軽く保つため自分のモデルが初期選択されていますが、ローカル思考を選んで思考ページで使っていない時間帯に処理をスケジュールすることもできます。

journal.window.sol.link.fit.tight.mac.gb = このmacのメモリは{ $gb } GBです。ここではローカル思考が動きますが、実行中は数GBのメモリを使います。このコンピューターの負荷を軽く保つため自分のモデルが初期選択されていますが、ローカル思考を選んで思考ページで使っていない時間帯に処理をスケジュールすることもできます。

journal.window.support.report.automatic.disclosure = ジャーナルが自動でレポートを送信したり、サポートに登録したりすることはありません。

journal.window.support.report.open = レポートを作成

journal.window.support.report.review.disclosure = ここでレポートを作成します。ジャーナルがサポートのウェブサイトを開く前に、内容をすべて確認できます。

journal.window.support.requests.link = 依頼の状況を見る

journal.window.view.activities.date.count = { $quantity ->
   *[other] アクティビティ{ $count }件
}

journal.window.view.activities.date.none = アクティビティなし

journal.window.view.activities.date.one = アクティビティ

journal.window.view.activities.date.other = アクティビティ

journal.window.view.activities.description = 毎日したことを、分野ごとに並べたもの

journal.window.view.activities.keywords = 日, カレンダー, 分野, したこと, 会議, アクティビティ, day, calendar, facets

journal.window.view.activities.label = アクティビティ

journal.window.view.activities.source = 共有したものからジャーナルが作成

journal.window.view.agents.description = 選んだ範囲内で、ジャーナルを読んだり検索したりするエージェントを接続

journal.window.view.agents.keywords = claude, chatgpt, mcp, 接続, solstone.me, ai, アシスタント, アクセス, プライバシー, エージェント

journal.window.view.agents.label = エージェント

journal.window.view.agents.source = 接続したエージェント

journal.window.view.atmosphere.description = ジャーナルをAtmosphereのパーソナルデータサーバーにするか、既存のアカウントを接続

journal.window.view.atmosphere.keywords = Bluesky, PDS, AT Protocol, ハンドル, solstone.me, Spaces, Atmosphere

journal.window.view.atmosphere.label = Atmosphere

journal.window.view.atmosphere.source = ジャーナルと公開のAtmosphereディレクトリ

journal.window.view.backup.description = 自分だけが読める、ジャーナルの暗号化されたコピー

journal.window.view.backup.keywords = 復元, キー, 暗号化, コピー, 復旧, クラウド, バックアップ, restore, backup

journal.window.view.backup.label = バックアップ

journal.window.view.backup.source = 自分の保存先、または{ $slot1 }が運営する保存先

journal.window.view.body.date.count = { $quantity ->
   *[other] 測定値{ $count }件
}

journal.window.view.body.date.none = 測定値なし

journal.window.view.body.date.one = 測定値

journal.window.view.body.date.other = 測定値

journal.window.view.body.description = 睡眠、ワークアウト、心拍数の測定値

journal.window.view.body.keywords = からだ, 健康, 睡眠, ワークアウト, strava, oura, apple, 心拍数, 歩数, 体重, フィットネス

journal.window.view.body.label = からだのデータ

journal.window.view.body.source = 接続したソースとインポートから

journal.window.view.curation.description = ジャーナルが提案する変更（受け入れるかスキップするか選択）

journal.window.view.curation.keywords = 整理, 確認, 候補, 提案, 重複, 統合, 見直し

journal.window.view.curation.label = 候補

journal.window.view.curation.source = 動作中にジャーナルが提案

journal.window.view.entities.description = ジャーナルが保管している人、会社、プロジェクト、ツール（編集、統合、非表示）

journal.window.view.entities.keywords = 人, 名前, 会社, プロジェクト, ツール, 連絡先, エンティティ

journal.window.view.entities.label = エンティティ

journal.window.view.entities.source = 保管している内容からジャーナルが見つけた名前

journal.window.view.experiences.date.count = { $quantity ->
   *[other] 体験{ $count }件
}

journal.window.view.experiences.description = アクティビティからまとめた主なエピソードや場面

journal.window.view.experiences.keywords = エピソード, ストーリー, ハイライト, 場面, 日, アクティビティ, 体験

journal.window.view.experiences.label = 体験

journal.window.view.experiences.source = アクティビティからジャーナルがまとめたもの、または自分で始めたもの

journal.window.view.export.description = 保管したり別のコンピューターへ移行したりできる、ジャーナルの持ち運び用ZIPを準備

journal.window.view.export.keywords = エクスポート, zip, ダウンロード, 移行, 持ち運び, コピー, export

journal.window.view.export.label = エクスポート

journal.window.view.export.source = 現在このジャーナルにあるすべて

journal.window.view.health.description = ジャーナルが追いついているか: 処理、デバイス、エラー

journal.window.view.health.keywords = ステータス, 状態, エラー, 処理, 動作, 問題, 故障, 遅い, アップデート, バージョン

journal.window.view.health.label = 状態

journal.window.view.health.source = ジャーナル自身のチェック

journal.window.view.home.description = 今日と昨日のまとめ、およびジャーナルから確認をお願いしたいこと

journal.window.view.home.keywords = 今日, ホーム, 昨日, まとめ, 週, today, home

journal.window.view.home.label = 今日

journal.window.view.home.source = ジャーナル内のすべてをもとに、ジャーナルが作成

journal.window.view.import.description = チャット、カレンダー、メモ、音声、ワークアウトをインポート

journal.window.view.import.keywords = アップロード, chatgpt, claude, gemini, カレンダー, メモ, strava, ファイル, 追加, インポート

journal.window.view.import.label = インポート

journal.window.view.import.source = インポートしたファイル

journal.window.view.items.description = ジャーナル全体の書類、メモ、文字起こし、写真、スクリーンショット

journal.window.view.items.keywords = 書類, メモ, pdf, 写真, スクリーンショット, 文字起こし, フォルダ, インポート, ファイル, 画像, 項目

journal.window.view.items.label = 項目

journal.window.view.items.source = フォルダ、インポート、デバイスから

journal.window.view.map.date.count = { $quantity ->
   *[other] 項目{ $count }件
}

journal.window.view.map.date.none = 位置情報なし

journal.window.view.map.date.one = 項目

journal.window.view.map.date.other = 項目

journal.window.view.map.description = 日ごとの居場所と、名前を付けた場所

journal.window.view.map.keywords = 位置情報, 場所, どこ, gps, 旅行, 移動, 地図

journal.window.view.map.label = 地図

journal.window.view.map.source = 位置情報がオンになっているスマートフォンのsolstoneアプリから

journal.window.view.memories.date.holds = 項目あり

journal.window.view.memories.description = ジャーナルの1日の写真、会話、場所

journal.window.view.memories.keywords = 文字起こし, 日, タイムライン, 写真, 会話, 場所, 音声, 画面, 録音, 発言, 聞く, 記憶

journal.window.view.memories.label = 記憶

journal.window.view.memories.source = デバイスとインポートから

journal.window.view.more.label = その他

journal.window.view.network.description = スマートフォンやコンピューターのペアリング、デバイスからジャーナルへの接続方法

journal.window.view.network.keywords = デバイス, ペアリング, スマートフォン, コンピューター, プライベート, リンク, qr, wifi, wi-fi, インターネット, 接続, タブレット, ネットワーク

journal.window.view.network.label = ネットワーク

journal.window.view.network.source = デバイス

journal.window.view.notifications.description = ジャーナルに保存された週の振り返り、アクセスの通知、警告を確認

journal.window.view.notifications.keywords = お知らせ, 通知, アラート, 履歴

journal.window.view.notifications.label = 通知

journal.window.view.notifications.source = ジャーナルから（アラートがオフのときを含む）

journal.window.view.search.description = ジャーナル内のどこからでも単語やフレーズを検索

journal.window.view.search.keywords = 検索, 探す, 見つける, 単語

journal.window.view.search.label = 検索

journal.window.view.search.source = ジャーナルが保管しているすべて

journal.window.view.settings.description = プロフィール、キー、文字起こし、ストレージ、分野

journal.window.view.settings.keywords = プロフィール, 分野, キー, ストレージ, 保持, 文字起こし, パスワード, サインイン, 言語, タイムゾーン, プライバシー, 削除, ゴミ箱, ログ, 設定

journal.window.view.settings.label = 設定

journal.window.view.sources.description = デバイスが最後にジャーナルへ何かを追加した日時

journal.window.view.sources.keywords = ソース, デバイス, 音声, 画面, 追加, マイク, カメラ, メール, ブラウザ, スマートフォン, プライバシー

journal.window.view.sources.label = ソース

journal.window.view.sources.source = ペアリング済みのデバイス

journal.window.view.speakers.date.count = { $quantity ->
   *[other] 区間{ $count }個
}

journal.window.view.speakers.date.none = 区間なし

journal.window.view.speakers.date.one = 区間

journal.window.view.speakers.date.other = 区間

journal.window.view.speakers.description = 音声の中の声: 自分の声を教える、ほかの人に名前を付ける、誰の発言か修正

journal.window.view.speakers.keywords = 声, 誰, 発言, 話者, スピーカー

journal.window.view.speakers.label = 話者

journal.window.view.speakers.source = 共有した音声の中の声

journal.window.view.stats.description = ジャーナルが保管している量と、処理した量

journal.window.view.stats.keywords = 使用量, トークン, ディスク, 時間, 数値, ストレージ, 統計

journal.window.view.stats.label = 統計

journal.window.view.stats.source = ジャーナル自身の件数

journal.window.view.status.label = 状態

journal.window.view.support.description = レポートの作成、または作成したレポートの状況を確認

journal.window.view.support.keywords = ヘルプ, レポート, バグ, 問題, お問い合わせ, 質問, サポート

journal.window.view.support.label = サポート

journal.window.view.thinking.description = 思考を行う場所と、すべての実行

journal.window.view.thinking.keywords = モデル, ai, 処理, ローカル, claude, gemini, gpt, 実行, chatgpt, apiキー, プライバシー, 思考

journal.window.view.thinking.label = 思考

journal.window.view.thinking.source = ジャーナルのコンピューター、{ $slot1 }が運営するコンフィデンシャル処理、または自分のモデルで

journal.window.view.tiles.description = ジャーナルのタイルの表示、追加、管理

journal.window.view.tiles.keywords = タイル, ウェブタイル, web tiles, 表示, アプリ, dasl

journal.window.view.tiles.label = タイル

journal.window.view.tiles.source = オープン標準のWeb Tilesで構築

journal.window.view.transcripts.date.count = { $quantity ->
   *[other] 区間{ $count }個
}

journal.window.view.transcripts.date.none = 区間なし

journal.window.view.transcripts.date.one = 区間

journal.window.view.transcripts.date.other = 区間

journal.window.view.transcripts.description = 音声とともに、話されたことと画面にあったことを場面ごとに表示

journal.window.view.transcripts.label = 文字起こし

journal.window.view.transcripts.source = solstoneアプリを通じたマイクと画面、およびインポートから

journal.window.view.year.description = 1年全体をまとめて表示: それぞれの日、および週ごとの場所と名前

journal.window.view.year.keywords = 年, カレンダー, 場所, 人, 名前, 週

journal.window.view.year.label = 年

journal.window.view.year.source = ジャーナルが保管しているものから集計

journal.window.body.label.night = 夜間

journal.window.body.label.nap = 昼寝

journal.window.body.label.session = セッション

journal.window.body.label.long.sleep = 長時間睡眠

journal.window.body.label.late.nap = 遅い昼寝

journal.window.body.label.workout = ワークアウト

journal.window.body.stage.asleep.core = コア睡眠

journal.window.body.stage.asleep.deep = 深い睡眠

journal.window.body.stage.asleep.light = 浅い睡眠

journal.window.body.stage.asleep.rem = レム睡眠

journal.window.body.stage.asleep.unspecified = 睡眠（区分なし）

journal.window.body.stage.asleep = 睡眠

journal.window.body.stage.awake = 覚醒

journal.window.body.stage.in.bed = 就床中

journal.window.body.metric.heart.rate = 心拍数

journal.window.body.metric.resting.heart.rate = 安静時心拍数

journal.window.body.metric.walking.heart.rate.average = 歩行時平均心拍数

journal.window.body.metric.hrv.sdnn = 心拍変動（SDNN）

journal.window.body.metric.hrv = HRV

journal.window.body.metric.overnight.hrv = 夜間HRV

journal.window.body.metric.blood.glucose = 血糖値

journal.window.body.metric.oxygen.saturation = 血中酸素濃度

journal.window.body.metric.spo2 = SpO2

journal.window.body.metric.daily.spo2 = 1日のSpO2

journal.window.body.metric.respiratory.rate = 呼吸数

journal.window.body.metric.blood.pressure.systolic = 収縮期血圧

journal.window.body.metric.blood.pressure.diastolic = 拡張期血圧

journal.window.body.metric.body.temperature = 体温

journal.window.body.metric.basal.body.temperature = 基礎体温

journal.window.body.metric.body.mass = 体重

journal.window.body.metric.weight = 体重

journal.window.body.metric.body.fat.percentage = 体脂肪率

journal.window.body.metric.vo2.max = VO2 max

journal.window.body.metric.step.count = 歩数

journal.window.body.metric.distance.walking.running = ウォーキング+ランニングの距離

journal.window.body.metric.distance.cycling = 自転車の走行距離

journal.window.body.metric.distance.swimming = 水泳の距離

journal.window.body.metric.flights.climbed = 上った階数

journal.window.body.metric.headache = 頭痛

journal.window.body.metric.dietary.water = 水分摂取量

journal.window.body.metric.dietary.caffeine = カフェイン摂取量

journal.window.body.metric.dietary.energy.consumed = 摂取エネルギー

journal.window.body.metric.daily.readiness = 1日のコンディション

journal.window.body.metric.daily.sleep = 1日の睡眠

journal.window.body.metric.daily.movement = 1日の運動量

journal.window.body.metric.daily.stress = 1日のストレス

journal.window.body.metric.daily.resilience = 1日のレジリエンス

journal.window.body.metric.cardiovascular.age = 心血管年齢

journal.window.body.metric.daily.summary = 1日のまとめ

journal.window.body.metric.sleep.scores = 睡眠スコア

journal.window.body.metric.hydration = 水分補給

journal.window.body.metric.fitness.age = フィットネス年齢

journal.window.body.metric.menstrual.cycle.summary = 月経周期の概要

journal.window.body.metric.menstrual.cycle.day = 月経周期（何日目）

journal.window.body.metric.nutrition = 栄養

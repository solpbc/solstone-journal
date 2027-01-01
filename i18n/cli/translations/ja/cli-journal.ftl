journal.cli.about.os.release.unavailable = about: { $release_file }は利用できません: { $error }

journal.cli.about.resource.unavailable = ジャーナルの情報を読み取れませんでした。ジャーナルが実行中であることを確認してから、もう一度お試しください。

journal.cli.about.usage.journal = usage: { $syntax }

journal.cli.about.usage.remote = usage: { $syntax }

journal.cli.client.date.short = { $month }{ $day }日 ({ $weekday })

journal.cli.client.date.short.year = '{ $year }年{ $month }{ $day }日 ({ $weekday })

journal.cli.client.erase.backups.conflict = エラー: { $from_backups }か{ $skip_backups }のどちらかを選んでください (両方は指定できません)。

journal.cli.client.erase.backups.missing = エラー: バックアップがセットアップされていないため、削除元となるバックアップがありません。

journal.cli.client.erase.backups.next = 次にバックアップから削除します。

journal.cli.client.erase.backups.resume = バックアップを再開したら、バックアップから削除します。

journal.cli.client.erase.backups.unavailable.here = エラー: このジャーナルでは、バックアップから削除できません。ジャーナルからのみ消去するには{ $skip_backups }を指定してください。

journal.cli.client.erase.backups.unchecked = エラー: 今バックアップを確認できませんでした。もう一度お試しください。または、バックアップから削除せずに消去するには{ $skip_backups }を指定してください。

journal.cli.client.error.detail = エラー: { $detail }

journal.cli.client.error.malformed = ジャーナルからの応答を読み取れませんでした。

journal.cli.client.error.not.set.up = ジャーナルはまだセットアップされていません。セットアップを完了してから、もう一度お試しください。

journal.cli.client.error.port.closed = このポート経由のローカルアクセスは閉じています。ジャーナルを実行しているアカウントを使い、正しいジャーナルが選択されていることを確認して、{ $variable }なしでもう一度お試しください。

journal.cli.client.error.target.unavailable = 選択したジャーナルに接続できませんでした。ジャーナルが実行中であること、およびソケットまたはポートがそのジャーナルのものであることを確認してください。TCPポートを指定するには、{ $variable }を設定してください。

journal.cli.client.error.target.unavailable.v2 = 選択したジャーナルに接続できませんでした。ジャーナルが実行中であることを確認するか ({ $up_cmd }を実行する、journalアプリを開く、または{ $doctor_cmd }で確認する)、TCPポートを選ぶために{ $variable }を設定してください。コーディングエージェントを接続するには{ $mcp_cmd }を実行してください。

journal.cli.client.error.timeout = ジャーナルから時間内に応答がありませんでした。

journal.cli.client.error.unreachable = { $http }経由でジャーナルに接続できませんでした。

journal.cli.client.error.unreachable.v2 = { $http }経由でジャーナルに接続できませんでした。ジャーナルが実行中であることを確認してください ({ $up_cmd }を実行する、journalアプリを開く、または{ $doctor_cmd }で確認する)。コーディングエージェントを接続するには{ $mcp_cmd }を実行してください。

journal.cli.client.error.unreadable = ジャーナルから読み取れないエラーが返されました。

journal.cli.client.lock.acquire = 付属ファイルのロックの取得に失敗しました: { $error }

journal.cli.client.lock.open = ロックファイルを開けません: { $error }

journal.cli.client.missing.argument = エラー: 引数{ $argument }がありません

journal.cli.client.network.cli.pair.join.hint = 次のコマンドでこのデバイスをリンクします:

journal.cli.client.network.cli.pair.local.network.closed = ペアリングを開始できません。ジャーナルは同じネットワーク上のデバイスには閉じています。ネットワーク越しに別のデバイスとペアリングするには`{ $call_open }`を実行するか、リレー経由でペアリングするにはプライベートネットワークをオンにしてください。

journal.cli.client.network.cli.pair.no.lan.address = ペアリングを開始できません。ジャーナルにはまだ接続できるネットワークアドレスがありません。どこからでもペアリングするにはプライベートネットワークをオンにするか、このデバイスを自宅のネットワークに接続してください。

journal.cli.client.network.clients.empty = 承認済みのクライアントはありません。

journal.cli.client.network.clients.seen = { $fingerprint }  { $label }  最後に確認した日時: { $when }

journal.cli.client.network.device.fingerprint.absent = フィンガープリント{ $fingerprint }のペアリング済みデバイスはありません

journal.cli.client.network.device.label.absent = ラベル{ $label }のペアリング済みデバイスはありません

journal.cli.client.network.device.label.cleared = デバイスのラベルを設定しました: (なし)

journal.cli.client.network.device.label.set = デバイスのラベルを設定しました: { $label }

journal.cli.client.network.devices.empty = まだリンク済みのデバイスはありません。

journal.cli.client.network.devices.seen = - { $label } · 追加: { $added } · 最後に確認した日時: { $seen } [{ $fingerprint }]

journal.cli.client.network.devices.total = ペアリング済みデバイス: { $total }

journal.cli.client.network.journal.id = ジャーナルID: { $id }

journal.cli.client.network.label.options = エラー: { $label }または{ $clear }を指定してください

journal.cli.client.network.linked.systems.heading = リンク済みシステム:

journal.cli.client.network.listen.state = { $protocol }の状態: (リアルタイムの状態は{ $convey } { $path }に問い合わせてください)

journal.cli.client.network.local.network.open = ジャーナルは同じネットワーク上のデバイスに開いています。同じネットワーク上のデバイスが直接ペアリングできます。

journal.cli.client.network.local.network.this.pc = ジャーナルは同じネットワーク上のデバイスには閉じています。このコンピューターの{ $brand }アプリは引き続きペアリングでき、プライベートネットワークをオンにすればリレー経由のデバイスもペアリングできます。

journal.cli.client.network.local.network.windows.asks = windowsはjournalがネットワークを使用してよいか尋ねることがあります。標準アカウントでは管理者が許可する必要があります。windowsが尋ねず、それでもデバイスからジャーナルに接続できない場合は、以前のwindowsの設定がjournalをブロックしている可能性があります。管理者が{ $security }の{ $firewall }で許可できます。

journal.cli.client.network.mark.none = ジャーナルのアイデンティティは、セットアップ中にしるしを確定したときに作成されます。

journal.cli.client.network.mark.unavailable = ジャーナルのしるし: 現在利用できません

journal.cli.client.network.observer.pause = { $verb }はまだ利用できません。

journal.cli.client.network.operation = 操作: { $phase }

journal.cli.client.network.option.float = エラー: オプションには浮動小数点値が必要です。

journal.cli.client.network.pair.complete = ペアリングリクエストが完了しました。デバイスは`{ $command }`に表示されるはずです。

journal.cli.client.network.pair.device = デバイス: { $device }

journal.cli.client.network.pair.expired = タイムアウトしました。ペアリングコードの有効期限が切れました。

journal.cli.client.network.pair.fingerprint = { $ca }フィンガープリント: { $algorithm }{ $fingerprint }

journal.cli.client.network.pair.link = { $token }: { $link }

journal.cli.client.network.pair.mark = しるし: { $mark }

journal.cli.client.network.pair.paired = ペアリング済み: { $label }

journal.cli.client.network.pair.result.date = { $indent }ペアリング日時:{ $indent }   { $date }

journal.cli.client.network.pair.result.fingerprint = { $indent }フィンガープリント: { $fingerprint }

journal.cli.client.network.pair.wait = リンク済みシステムを待っています…

journal.cli.client.network.portal.approve = 承認へ進む → { $url }

journal.cli.client.network.posture.direct = 接続のしかた: 直接

journal.cli.client.network.posture.private = 接続のしかた: プライベートネットワーク

journal.cli.client.network.private.enrolled = 登録済み: はい

journal.cli.client.network.private.link.needs.subscription = プライベートネットワークはまだオンになっていません。同意は保存されています。サービスポータルでオンにする操作を完了してから、ここでもう一度オンにしてください:

journal.cli.client.network.private.link.setting.up = プライベートネットワークをセットアップしています…

journal.cli.client.network.private.link.subscribing = プライベートネットワークはまだオンになっていません。同意は保存されています。1時間以内にサービスポータルでオンにする操作を完了すると、ジャーナルが自動で反映します:

journal.cli.client.network.private.state.enabled = 状態: オン

journal.cli.client.network.private.state.inconsistent = 状態: 修復が必要

journal.cli.client.network.private.state.not.enabled = 状態: オフ

journal.cli.client.network.private.state.other = 状態: { $state }

journal.cli.client.network.private.state.unknown = 状態: 不明

journal.cli.client.network.private.unenrolled = 登録済み: いいえ

journal.cli.client.network.reach.direct = 接続のしかた: 直接

journal.cli.client.network.reach.private = 接続のしかた: プライベートネットワーク

journal.cli.client.network.relay.url = リレーURL: { $url }

journal.cli.client.network.role.invalid = 無効なロールです。次のいずれかを指定してください: { $phone }、{ $observer }

journal.cli.client.network.status.enrolled = 登録済み:                 はい

journal.cli.client.network.status.network.enabled = プライベートネットワーク: オン

journal.cli.client.network.status.network.inconsistent = プライベートネットワーク: 修復が必要

journal.cli.client.network.status.network.not.enabled = プライベートネットワーク: オフ

journal.cli.client.network.status.network.other = プライベートネットワーク: { $state }

journal.cli.client.network.status.network.unknown = プライベートネットワーク: 不明

journal.cli.client.network.status.relay = リレーURL:                { $url }

journal.cli.client.network.status.relay.absent = リレーURL:                なし

journal.cli.client.network.status.unenrolled = 登録済み:                 いいえ

journal.cli.client.network.time.day = { $quantity ->
   *[other] { $quantity }日前
}

journal.cli.client.network.time.hour = { $quantity ->
   *[other] { $quantity }時間前
}

journal.cli.client.network.time.minute = { $quantity ->
   *[other] { $quantity }分前
}

journal.cli.client.network.time.month = { $quantity ->
   *[other] { $quantity }か月前
}

journal.cli.client.network.time.second = { $quantity ->
   *[other] { $quantity }秒前
}

journal.cli.client.network.time.week = { $quantity ->
   *[other] { $quantity }週間前
}

journal.cli.client.network.timeout.integer = エラー: オプション{ $flag }には整数が必要です。

journal.cli.client.network.unpaired = ペアリングを解除しました。

journal.cli.client.option.required = エラー: オプション{ $option }が必要です。

journal.cli.client.option.unknown = エラー: 不明なオプション{ $option }です。

journal.cli.client.option.value = エラー: オプション{ $option }には値が必要です。

journal.cli.client.port.invalid = { $variable }は1～65535の整数にしてください。

journal.cli.client.qr.too.large = リンクが長すぎてターミナルの{ $qr }コードとして表示できません。上のリンクをコピーしてください。

journal.cli.client.stdin.read = ネイティブの{ $brand }の{ $input }読み取りに失敗しました: { $error }

journal.cli.client.transport.timeout = { $method } { $path }がローカル{ $service }のタイムアウトを超えました (connect={ $connect }s, read={ $read }s, total={ $total }s)

journal.cli.client.transport.timeout.open = { $method } { $path }がローカル{ $service }のタイムアウトを超えました (connect={ $connect }s, read=none, total=none)

journal.cli.client.trash.moved = 「{ $name }」をゴミ箱へ移動しました。

journal.cli.client.trash.moved.day = 「{ $name }」をゴミ箱へ移動しました。復元しない限り、消去予定日: { $day }。

journal.cli.client.trash.moved.failed = 「{ $name }」をゴミ箱へ移動しました。今は消去できませんでした。

journal.cli.client.trash.moved.failed.day = 「{ $name }」をゴミ箱へ移動しました。今は消去できませんでした。復元しない限り、消去予定日: { $day }。

journal.cli.grab.alternatives.days = 利用可能な日付 (近い5件):

journal.cli.grab.alternatives.screens = { $day }/{ $stream }/{ $segment }で利用可能な画面:

journal.cli.grab.alternatives.segments = { $day }/{ $stream }で利用可能な区間:

journal.cli.grab.alternatives.streams = { $day }で利用可能なストリーム:

journal.cli.grab.error.captured.not.analyzed = { $segment }の画面{ $screen }には動画がありますが、分析がありません

journal.cli.grab.error.day.not.found = 日付{ $day }が見つかりません

journal.cli.grab.error.decode.failed.ids = フレームのデコードに失敗しました (ID: { $ids })

journal.cli.grab.error.decode.invalid.rgb = 動画のデコードに失敗しました: 無効なRGBフレームです

journal.cli.grab.error.decode.no.video = 動画のデコードに失敗しました: 動画ストリームがありません

journal.cli.grab.error.decode.video = 動画のデコードに失敗しました: { $error }

journal.cli.grab.error.decoder.init = 動画デコーダーの初期化に失敗しました: { $error }

journal.cli.grab.error.force.requires.out = { $force_flag }には{ $out_flag }が必要です

journal.cli.grab.error.frame.id.positive = フレームIDは正の整数にしてください: 指定値「{ $token }」

journal.cli.grab.error.frame.id.unique = フレームIDは重複しないようにしてください: { $frame_id }

journal.cli.grab.error.frame.not.found = { $segment }の{ $screen }にフレームID { $frame_id }が見つかりませんでした

journal.cli.grab.error.invalid.frame.id = 無効なフレームIDです

journal.cli.grab.error.invalid.level4 = 無効なレベル4ペイロードです

journal.cli.grab.error.invalid.level5a = 無効なレベル5aペイロードです

journal.cli.grab.error.invalid.render.payload = 無効な描画ペイロードです

journal.cli.grab.error.invalid.segment.key = 区間{ $segment }は有効な{ $format }キーではありません

journal.cli.grab.error.io = { $path }へのアクセスに失敗しました: { $error }

journal.cli.grab.error.legacy.schema = 画面のファイルがframe_id導入前のスキーマのため、フレーム選択は利用できません

journal.cli.grab.error.multiple.ids.require.out = 複数のフレームIDを指定する場合は{ $out_flag }が必要です

journal.cli.grab.error.out.exists = 出力パスはすでに存在します ({ $force_flag }を使用してください): { $paths }

journal.cli.grab.error.out.extension = { $out_flag }の末尾は{ $extensions }にしてください

journal.cli.grab.error.out.filename = 出力パスに有効なファイル名がありません

journal.cli.grab.error.out.requires.five.tokens = { $out_flag }にはday stream segment screen frame-idが必要です

journal.cli.grab.error.save.image = 画像の保存に失敗しました: { $error }

journal.cli.grab.error.screen.not.found = { $day }/{ $stream }/{ $segment }に画面{ $screen }が見つかりません

journal.cli.grab.error.segment.not.found = { $day }/{ $stream }に区間{ $segment }が見つかりません

journal.cli.grab.error.segment.two.folders = { $day }に区間{ $segment }のフォルダが2個あり、どちらにも画面収録があります。grabではどちらが目的のものか判断できないため、どちらかを直接開いてください:

journal.cli.grab.error.stream.not.found = { $day }にストリーム{ $stream }が見つかりません

journal.cli.grab.error.timestamp.finite = タイムスタンプは有限値にしてください

journal.cli.grab.error.timestamp.invalid = 無効なタイムスタンプです

journal.cli.grab.error.timestamp.range = タイムスタンプが範囲外です

journal.cli.grab.error.too.many.tokens = grabで受け付ける位置引数は最大5個です: day stream segment screen frame-id

journal.cli.grab.error.unsupported.level = 対応していない出力レベルです

journal.cli.grab.error.unsupported.level.named = 対応していない出力レベルです: { $level }

journal.cli.grab.error.video.missing = { $segment }の画面{ $screen }の元の動画が見つかりません

journal.cli.grab.error.video.missing.with.reason = { $reason }。メタデータのみへのアクセスは次のコマンドで引き続き可能です: { $command }

journal.cli.grab.frame.note.error = エラー: { $text }

journal.cli.grab.header.abs.time = 絶対時刻

journal.cli.grab.header.connector = コネクター

journal.cli.grab.header.day = 日付

journal.cli.grab.header.end = 終了

journal.cli.grab.header.frame.id = フレームID

journal.cli.grab.header.frames.analyzed = 分析済みフレーム

journal.cli.grab.header.notes = メモ

journal.cli.grab.header.position = 位置

journal.cli.grab.header.primary = 主要

journal.cli.grab.header.screen = 画面

journal.cli.grab.header.screens = 画面

journal.cli.grab.header.segment = 区間

journal.cli.grab.header.segments = 区間

journal.cli.grab.header.start = 開始

journal.cli.grab.header.status = 状態

journal.cli.grab.header.stream = ストリーム

journal.cli.grab.header.streams = ストリーム

journal.cli.grab.header.timestamp = タイムスタンプ

journal.cli.grab.level4.empty = この画面の分析に該当するフレームはありません。

journal.cli.grab.level4.footer = 確認:     { $inspect_command }{ $line_break }1枚保存:  { $save_one_command }{ $line_break }複数保存: { $save_many_command }{ $line_break }{ $line_break }抽出の仕組み:{ $line_break }  フレームを保存するとき、grabは動画の先頭から、指定した最大のframe_idまでを{ $line_break }  デコードします。7,12,23を一度に保存しても、デコードするフレーム数は23だけを{ $line_break }  保存する場合と同じです。同じ画面のフレームは、まとめて指定してください。{ $line_break }  複数のフレームを保存する場合も、PATHには画像のファイル名を使ってください。

journal.cli.grab.level4.legacy = 分析済みフレーム0枚: frame_id導入前のスキーマを使用しています

journal.cli.grab.level4.missing.video = 保存モードは利用できません: { $reason }。{ $line_break }上のフレームのメタデータはまだ読み取れます。{ $line_break }{ $line_break }確認: { $command }

journal.cli.grab.level5a.footer = 保存: { $save_command }{ $line_break }バッチ: { $batch_command }

journal.cli.grab.level5a.frame = フレーム: { $value }

journal.cli.grab.level5a.jsonl = JSONL: { $value }

journal.cli.grab.level5a.notes = メモ: { $value }

journal.cli.grab.level5a.screen = 画面: { $value }

journal.cli.grab.level5a.time = 時刻: { $value }

journal.cli.grab.level5a.video = 動画: { $value }

journal.cli.grab.missing.reason.offload = バックアップにコピーされた後で、所有者が元の動画を削除しました

journal.cli.grab.missing.reason.owner = 所有者が元の動画を削除しました

journal.cli.grab.missing.reason.policy = 保持設定で印が付いた後で、所有者が元の動画を削除しました

journal.cli.grab.missing.reason.trash = 元の動画はゴミ箱にあり、設定画面から復元できます

journal.cli.grab.missing.reason.unknown = 元の動画はもうジャーナルにありません

journal.cli.grab.next = 次: { $command }

journal.cli.grab.saved = { $path }を保存しました

journal.cli.grab.status.analyzed = 分析済み

journal.cli.grab.status.captured = 動画は保存済み。利用できる分析はありません

journal.cli.grab.status.missing.offload = 分析済み。バックアップにコピーされた後で、所有者が元の動画を削除しました

journal.cli.grab.status.missing.owner = 分析済み。所有者が元の動画を削除しました

journal.cli.grab.status.missing.policy = 分析済み。保持設定で印が付いた後で、所有者が元の動画を削除しました

journal.cli.grab.status.missing.trash = 分析済み。元の動画はゴミ箱にあります

journal.cli.grab.status.missing.unknown = 分析済み。元の動画はもうジャーナルにありません

journal.cli.install.archive.binary = アーカイブに{ $binary_name }がありません

journal.cli.install.archive.digest = { $algorithm }が一致しません: 期待値{ $expected }、取得値{ $actual }

journal.cli.install.archive.download = ダウンロードに失敗しました: { $message }

journal.cli.install.archive.host = ダウンロードホストが拒否されました: { $host }

journal.cli.install.archive.origin = { $host }のダウンロード元は利用できません: { $message }

journal.cli.install.archive.path = アーカイブ内のファイルが保存先の外に出ています: { $path }

journal.cli.install.archive.redirect = ダウンロードのリダイレクト回数が上限を超えました: { $limit }

journal.cli.install.archive.scheme = { $host }のダウンロードスキームが拒否されました: { $scheme }

journal.cli.install.archive.size = { $quantity ->
   *[other] ダウンロードサイズが一致しません: 期待値{ $expected }バイト、取得値{ $actual }
}

journal.cli.install.archive.userinfo = ダウンロードURLのオーソリティ部分にuserinfoを含めることはできません: { $authority }

journal.cli.install.backend.metal = 指定する場合、バックエンドは「metal」にしてください

journal.cli.install.backend.unavailable = 要求されたローカルバックエンドはこのプラットフォームでは利用できません

journal.cli.install.component.packaged = ビルドの不具合: このコンポーネントはパッケージに同梱されているため、再試行しても解決しません

journal.cli.install.component.unfetched = ビルドの不具合: このビルドはこのコンポーネントをダウンロードしないため、再試行しても解決しません

journal.cli.install.coreml.asset.digest = parakeet { $coreml }アセット{ $file }のハッシュが一致しません: 期待値{ $expected }、検出値{ $found }

journal.cli.install.coreml.asset.incomplete = 音声認識モデルのアセットが不完全です

journal.cli.install.coreml.asset.missing = parakeet { $coreml }アセットがありません: { $file }。次のコマンドでインストールしてください: { $install_command }

journal.cli.install.coreml.asset.read = { $file }の読み取りに失敗しました: { $error }

journal.cli.install.coreml.asset.size = parakeet { $coreml }アセット{ $file }のサイズが一致しません: 期待値{ $expected }、検出値{ $found }

journal.cli.install.coreml.attempt.changed = 音声認識のインストール試行が変更されました。

journal.cli.install.coreml.cache.directory = parakeet { $coreml }のセンチネルキャッシュディレクトリ ({ $installed })が設定値 ({ $configured })と一致しません

journal.cli.install.coreml.catalog.conflict = { $artifact }のカタログ行でバージョンが競合しています

journal.cli.install.coreml.catalog.empty = { $artifact }のカタログ行が見つかりませんでした

journal.cli.install.coreml.catalog.mismatch = parakeet { $coreml }のカタログバージョンが一致しません: 検出値{ $found }、期待値{ $expected }

journal.cli.install.coreml.platform = parakeet { $coreml }は{ $host }のみ対応しています ({ $os_name }/{ $arch }は非対応)

journal.cli.install.coreml.publication.lock = 反映ロックの取得に失敗しました: { $error }

journal.cli.install.coreml.publish.restore = { $error }。復元に失敗しました: { $restore }

journal.cli.install.coreml.sentinel.not.ready = parakeet { $coreml }のセンチネルの準備ができていません: { $path }。次のコマンドでインストールしてください: { $install_command }

journal.cli.install.coreml.sentinel.removed = 既存のセンチネルが反映前に削除されました

journal.cli.install.cuda.integrity = cudaランタイムの整合性エラー

journal.cli.install.disk.insufficient = モデルのダウンロードを完了するための空き容量が不足しています

journal.cli.install.fingerprint.artifact = { $field }がありません

journal.cli.install.fingerprint.backend = バックエンドがありません

journal.cli.install.fingerprint.missing = 試行のフィンガープリントがありません

journal.cli.install.fingerprint.runtime = ランタイムの成果物キーがありません

journal.cli.install.fit.artifact.local = ローカルプロバイダーの成果物

journal.cli.install.fit.artifact.parakeet = parakeet.cpp音声認識モデル

journal.cli.install.fit.artifact.rfdetr = rf-detr.cpp成果物

journal.cli.install.fit.check.disk = ディスク

journal.cli.install.fit.check.gpu = GPU

journal.cli.install.fit.check.platform = プラットフォーム

journal.cli.install.fit.check.ram = RAM

journal.cli.install.fit.disk.insufficient = { $requirement }用のディスク容量が不足しています (必要: { $required } GB、空き: { $available } GB)

journal.cli.install.fit.disk.insufficient.named = { $requirement }用のディスク容量が不足しています (必要: { $required } GB、空き: { $available } GB): { $known }

journal.cli.install.fit.disk.insufficient.named.unknown = { $requirement }用のディスク容量が不足しています (必要: { $required } GB、空き: { $available } GB): { $known }。次のダウンロードサイズは不明です: { $unknown }

journal.cli.install.fit.disk.insufficient.unknown = { $requirement }用のディスク容量が不足しています (必要: { $required } GB、空き: { $available } GB)。次のダウンロードサイズは不明です: { $unknown }

journal.cli.install.fit.disk.item.cuda.tarball = CUDA llama-server tarball

journal.cli.install.fit.disk.item.gguf.model = GGUFモデル

journal.cli.install.fit.disk.item.llama.tarball = llama-server tarball

journal.cli.install.fit.disk.item.mlx.model = MLXモデル

journal.cli.install.fit.disk.item.mmproj = mmproj

journal.cli.install.fit.disk.item.parakeet.model = parakeet GGUFモデル

journal.cli.install.fit.disk.item.rfdetr.cli = rf-detr CLIバイナリ

journal.cli.install.fit.disk.item.rfdetr.model = rf-detr GGUFモデル

journal.cli.install.fit.disk.ok = { $requirement }の必要容量{ $required } GBに対して空き容量は{ $available } GBです

journal.cli.install.fit.disk.ok.unknown = 空き容量は{ $available } GBです。{ $requirement }には{ $required } GB必要です。次のダウンロードサイズは不明です: { $unknown }

journal.cli.install.fit.disk.overflow = 利用可能なディスク容量の計算がオーバーフローしました

journal.cli.install.fit.disk.requirement.bundled = 同梱アセットのインストール

journal.cli.install.fit.disk.requirement.downloads = 既知のダウンロード

journal.cli.install.fit.disk.unavailable = { $path }で利用可能なディスク容量を検証できませんでした: { $error }

journal.cli.install.fit.disk.unavailable.unknown = { $path }で利用可能なディスク容量を検証できませんでした: { $error }。次のダウンロードサイズは不明です: { $unknown }

journal.cli.install.fit.disk.unsupported = このプラットフォームではディスク容量の確認に対応していません

journal.cli.install.fit.gpu.cuda.memory.unknown = 選択されたバックエンドは{ $backend }です: { $reason }。GPUメモリは不明です

journal.cli.install.fit.gpu.cuda.ok = CUDAバックエンドを選択しました: { $reason }

journal.cli.install.fit.gpu.cuda.ok.cpu = CUDAバックエンドを選択しました: { $reason }。このコンピューターでは、モデルはGPUで、文字起こしはCPUで動作します

journal.cli.install.fit.gpu.cuda.ok.unified = CUDAバックエンドを選択しました: { $reason }。GPUの階層判定に使うメモリ量には、システムのMemAvailableを使用します

journal.cli.install.fit.gpu.cuda.ok.unified.cpu = CUDAバックエンドを選択しました: { $reason }。GPUの階層判定に使うメモリ量には、システムのMemAvailableを使用します。このコンピューターでは、モデルはGPUで、文字起こしはCPUで動作します

journal.cli.install.fit.gpu.cuda.probe.unavailable = NVIDIA GPUプローブが利用できません。選択されたバックエンドは{ $backend }です: { $reason }

journal.cli.install.fit.gpu.vulkan.below.bar = GPU { $name }のメモリは{ $available } GBです。同梱のローカルモデルには6 GB以上が必要です。選択されたバックエンドは{ $backend }です: { $reason }

journal.cli.install.fit.gpu.vulkan.below.bar.cpu = GPU { $name }のメモリは{ $available } GBです。同梱のローカルモデルには6 GB以上が必要です。選択されたバックエンドは{ $backend }です: { $reason }。このコンピューターでは、モデルはGPUで、文字起こしはCPUで動作します

journal.cli.install.fit.gpu.vulkan.eligible = Vulkan GPUを選択しました: { $name }。選択されたバックエンドは{ $backend }です: { $reason }

journal.cli.install.fit.gpu.vulkan.eligible.cpu = Vulkan GPUを選択しました: { $name }。選択されたバックエンドは{ $backend }です: { $reason }。このコンピューターでは、モデルはGPUで、文字起こしはCPUで動作します

journal.cli.install.fit.gpu.vulkan.memory.unknown = GPUメモリを読み取れませんでした。選択されたバックエンドは{ $backend }です: { $reason }

journal.cli.install.fit.gpu.vulkan.no.hardware = ハードウェアのVulkan GPUが選択されていません。選択されたバックエンドは{ $backend }です: { $reason }

journal.cli.install.fit.gpu.vulkan.probe.incomplete = Vulkan GPUプローブが完了しませんでした。選択されたバックエンドは{ $backend }です: { $reason }

journal.cli.install.fit.header = { $artifact }の適合チェック: { $overall }

journal.cli.install.fit.platform.embedded.blocked = journalアプリはこのローカルランタイムを提供していません

journal.cli.install.fit.platform.embedded.ok = ローカルランタイムはjournalアプリに同梱されています

journal.cli.install.fit.platform.llama.blocked = プラットフォーム{ $key }用のピン留めされたllama-server成果物がありません

journal.cli.install.fit.platform.llama.ok = { $key }でピン留めされたllama-server成果物を利用できます

journal.cli.install.fit.platform.mlx.blocked = MLXにはApple silicon上のmacosが必要です (検出値: { $os }/{ $arch })

journal.cli.install.fit.platform.mlx.ok = MLXランタイムはjournalに同梱されています

journal.cli.install.fit.platform.parakeet.ok = { $key }でピン留めされたparakeet.cpp音声認識モデルを利用できます

journal.cli.install.fit.platform.rfdetr.blocked = rf-detr.cppにはdarwin/arm64、linux/x86_64、またはlinux/arm64が必要です (検出値: { $os }/{ $arch })

journal.cli.install.fit.platform.rfdetr.ok = { $key }でピン留めされたrf-detr.cpp成果物を利用できます

journal.cli.install.fit.platform.rfdetr.windows.ok = { $os }/{ $arch }では署名済みrf-detr.cppパッケージのペイロードに対応しています

journal.cli.install.fit.platform.windows.llama.blocked = llama-serverには対応するwindowsアーキテクチャが必要です (検出値: { $os }/{ $arch })

journal.cli.install.fit.platform.windows.llama.ok = windows/{ $arch }では署名済みllama-serverパッケージのペイロードに対応しています

journal.cli.install.fit.ram.insufficient = { $model }用のRAMが不足しています (必要: 空き{ $required } GB、現在: 空き{ $available } GB)

journal.cli.install.fit.ram.ok = 利用可能なメモリ{ $available } GBは{ $model }の要件{ $required } GBを満たしています

journal.cli.install.fit.ram.unknown = { $model }に利用可能なメモリを検証できませんでした

journal.cli.install.fit.row = [{ $severity }] { $name }: { $detail }

journal.cli.install.fit.severity.blocked = ブロック

journal.cli.install.fit.severity.ok = OK

journal.cli.install.fit.severity.unknown = 不明

journal.cli.install.fit.severity.warning = 警告

journal.cli.install.hardware.apple.memory = ローカル思考には{ $minimum }以上のメモリが必要です

journal.cli.install.hardware.memory.minimum = { $available_bytes ->
   *[other] デバイスローカルの{ $vram }が下限の{ $minimum }を下回っています: { $available_bytes }バイト
}

journal.cli.install.hardware.memory.unknown = { $vulkan }プローブがメモリの報告に失敗しました

journal.cli.install.hardware.no.hardware = ハードウェアの{ $vulkan } GPUが見つかりませんでした

journal.cli.install.hardware.probe.required = Windowsでは{ $vulkan } GPUの確認が必要です

journal.cli.install.lease.held = { $provider }のインストールリースが保持されています

journal.cli.install.lease.regular = インストールリースが通常のファイルではありません

journal.cli.install.member.cuda.arch = 対応していないcudaアーキテクチャです: { $arch }

journal.cli.install.member.cuda.arch.key = 対応していないcudaアーキテクチャキーです: { $artifact_key }

journal.cli.install.member.cuda.missing = 必要なcudaファイルがありません: { $name }

journal.cli.install.member.cuda.regular = 必要なcudaファイルが通常のファイルではありません: { $name }

journal.cli.install.member.link.broken = { $name }のチェーン内のリンクが切れています

journal.cli.install.member.link.cycle = { $name }でリンクの循環が検出されました

journal.cli.install.member.link.missing = 必要なリンクファイルがありません: { $name }

journal.cli.install.member.link.read = リンク{ $name }を読み取れません: { $error }

journal.cli.install.member.link.regular = リンク{ $name }が通常のファイルに解決されません

journal.cli.install.member.link.target = リンク{ $name }の対象が一致しません: 期待値{ $target }、取得値{ $found }

journal.cli.install.member.link.type = 必要なリンクファイルがシンボリックリンクではありません: { $name }

journal.cli.install.member.link.unreadable = { $name }のチェーン内のリンクを読み取れません

journal.cli.install.member.regular.missing = 必要な通常ファイルがありません: { $name }

journal.cli.install.member.regular.type = 必要なファイルが通常のファイルではありません: { $name }

journal.cli.install.metal.platform = { $key }では{ $metal }のローカル推論に対応していません

journal.cli.install.mlx.digest.read = { $file }の{ $function }に失敗しました: { $error }

journal.cli.install.mlx.directory.explicit = 明示的に指定された{ $mlx }モデルディレクトリが存在しません: { $path }

journal.cli.install.mlx.directory.invalid = モデルディレクトリがディレクトリではありません: { $path }

journal.cli.install.mlx.directory.override = { $env }が存在しません: { $path }

journal.cli.install.mlx.directory.read = モデルディレクトリを読み取れません: { $error }

journal.cli.install.mlx.directory.unset = { $env }が未設定か、ディレクトリではありません

journal.cli.install.mlx.entry.read = 項目の読み取りに失敗しました: { $error }

journal.cli.install.mlx.file.digest = { $file }のsha256が一致しません: 期待値{ $expected }、取得値{ $actual }

journal.cli.install.mlx.file.missing = 必要なファイルがありません: { $file }

journal.cli.install.mlx.file.regular = 通常のファイルではありません: { $file }

journal.cli.install.mlx.file.size = { $file }のサイズが一致しません: 期待値{ $expected }、取得値{ $actual }

journal.cli.install.mlx.helper.explicit = 明示的に指定された{ $mlx }ヘルパーが無効か、{ $library }がありません: { $path }

journal.cli.install.mlx.helper.invalid = ヘルパーのバイナリが無効です: { $path }

journal.cli.install.mlx.helper.missing = { $library }リソースバンドルを含む{ $helper }実行ファイルが見つかりませんでした

journal.cli.install.mlx.helper.override = { $env }が無効か、{ $library }がありません: { $path }

journal.cli.install.mlx.input.extra = 未検証のモデル入力が余分に含まれています: { $file }

journal.cli.install.mlx.metadata.read = { $file }のメタデータを読み取れません: { $error }

journal.cli.install.mlx.override.failed = { $mlx }の上書き指定の検証に失敗しました

journal.cli.install.mlx.pins.empty = ピン一覧が空です

journal.cli.install.mlx.pins.missing = ピンが指定されていません

journal.cli.install.mlx.platform = { $mlx }には{ $os }が必要です

journal.cli.install.mlx.type.read = ファイル種類の取得に失敗しました: { $error }

journal.cli.install.pdfium.windows.executable.location = 実行中のジャーナル実行ファイルがパッケージのbinディレクトリ内にありません: { $path }

journal.cli.install.pdfium.windows.executable.parent = 実行中のジャーナル実行ファイルに親ディレクトリがありません: { $path }

journal.cli.install.pdfium.windows.executable.read = 実行中のジャーナル実行ファイルを特定できませんでした: { $error }

journal.cli.install.pdfium.windows.package.root = パッケージのbinディレクトリにパッケージのルートがありません: { $path }

journal.cli.install.pdfium.windows.payload.refuses = 署名済みPDFアプリのペイロードが{ $member }を拒否しました: { $error }

journal.cli.install.pdfium.windows.payload.verify = 署名済みPDFアプリのペイロードを検証できませんでした: { $error }

journal.cli.install.pdfium.windows.runtime = Windows PDFパッケージの検証にはWindowsランタイムが必要です

journal.cli.install.pin.missing = { $key }のピンがありません

journal.cli.install.registry.artifact.ambiguous = カタログに一致する{ $unit }の成果物が複数あります

journal.cli.install.registry.artifact.missing = カタログに一致する{ $unit }の成果物がありません

journal.cli.install.registry.platform = { $key }に対応するカタログのプラットフォーム定義がありません

journal.cli.install.rfdetr.asset.missing = rf-detrアセットがありません: { $label }

journal.cli.install.rfdetr.binary.missing = 展開したアーカイブに{ $binary }がありませんでした

journal.cli.install.rfdetr.bundled.missing = 同梱のrf-detrアセットがありません: { $filename }。ジャーナルのパッケージを再インストールしてください

journal.cli.install.rfdetr.contract.missing = コンパイル済みrf-detr配信コントラクトがありません

journal.cli.install.rfdetr.contract.slot = コンパイル済みrf-detr配信コントラクトのスロット{ $actual }が{ $expected }と一致しません

journal.cli.install.rfdetr.member.mismatch = rf-detrバイナリのファイル{ $actual }が{ $expected }と一致しません

journal.cli.install.rfdetr.member.outside = rf-detrバイナリが展開先のルート外にありました: { $error }

journal.cli.install.rfdetr.probe.failed = rf-detrエンジンプローブに失敗しました: { $result }

journal.cli.install.rfdetr.sha256.mismatch = { $label }のsha256が一致しません

journal.cli.install.rfdetr.sidecar.invalid = rf-detr付属ファイルが無効です: { $path }: { $error }

journal.cli.install.rfdetr.sidecar.mismatch = rf-detr付属ファイルがピン留めされた成果物と一致しません

journal.cli.install.rfdetr.sidecar.missing = rf-detr付属ファイルがありません: { $path }

journal.cli.install.rfdetr.size.mismatch = { $label }のサイズが一致しません: 期待値{ $expected }、取得値{ $actual }

journal.cli.install.rfdetr.windows.detect.failed = rfdetr-cli detectに失敗しました

journal.cli.install.rfdetr.windows.executable.location = 実行中のジャーナル実行ファイルがパッケージのbinディレクトリ内にありません: { $path }

journal.cli.install.rfdetr.windows.executable.parent = 実行中のジャーナル実行ファイルに親ディレクトリがありません

journal.cli.install.rfdetr.windows.executable.read = 実行中のジャーナル実行ファイルを特定できませんでした: { $error }

journal.cli.install.rfdetr.windows.package.root = パッケージのbinディレクトリにパッケージのルートがありません

journal.cli.install.rfdetr.windows.result.limit = RF-DETRの結果がバイト数の上限を超えました

journal.cli.install.rfdetr.windows.runtime = Windows RF-DETRパッケージの検証にはWindowsランタイムが必要です

journal.cli.install.rfdetr.windows.verify.failed = Windows RF-DETRパッケージの検証に失敗しました: { $error }

journal.cli.install.runtime.unavailable = journalアプリはこのローカルランタイムを提供していません

journal.cli.install.speech.platform = { $os_name }/{ $arch }では{ $program }に対応していません

journal.cli.install.staging.binary.parent = バイナリに親ディレクトリがありません

journal.cli.install.staging.bundle.occupied = バンドルの保存先はすでに存在します: { $path }

journal.cli.install.staging.target.name = 対象にファイル名がありません

journal.cli.install.staging.target.parent = 対象に親ディレクトリがありません

journal.cli.install.status.conflict.different.attempt.while.install.in.flight = インストール状態の競合: インストール進行中に別の試行があります

journal.cli.install.status.conflict.illegal.install.status.transition = インストール状態の競合: 無効なインストール状態の遷移です

journal.cli.install.status.conflict.install.attempt.id.changed = インストール状態の競合: インストール試行IDが変更されました

journal.cli.install.status.conflict.install.attempt.is.no.longer.in.flight = インストール状態の競合: インストール試行はもう進行中ではありません

journal.cli.install.status.conflict.install.progress.can.only.be.bumped.for = インストール状態の競合: インストールの進行状況は進行中の状態でのみ更新できます

journal.cli.install.status.conflict.install.target.fingerprint.changed = インストール状態の競合: インストール対象のフィンガープリントが変更されました

journal.cli.install.status.conflict.interrupted.attempt.id.does.not.match = インストール状態の競合: 中断された試行IDが一致しません

journal.cli.install.status.conflict.interrupted.target.fingerprint.does.not.match = インストール状態の競合: 中断された対象のフィンガープリントが一致しません

journal.cli.install.status.conflict.new.in.flight.attempt.reused.attempt.id = インストール状態の競合: 新しい進行中の試行が試行IDを再利用しました

journal.cli.install.status.conflict.non.idle.install.status.requires.attempt.id = インストール状態の競合: 待機中以外のインストール状態には試行IDが必要です

journal.cli.install.status.conflict.only.in.flight.installs.can.be.interrupted = インストール状態の競合: 中断できるのは進行中のインストールだけです

journal.cli.install.status.conflict.stale.install.status.revision = インストール状態の競合: インストール状態のリビジョンが古くなっています

journal.cli.install.status.interrupted = ダウンロードが中断されました

journal.cli.install.status.lock = 状態ロックのエラー: { $error }

journal.cli.install.status.malformed.file = インストール状態の形式が正しくありません: { $path }

journal.cli.install.status.malformed.initial.install.attempt.state.must.be.in = インストール状態の形式が正しくありません: 最初のインストール試行の状態は進行中にしてください

journal.cli.install.status.malformed.invalid.provider = インストール状態の形式が正しくありません: { $provider }の状態が無効です

journal.cli.install.status.malformed.owner.must.be.an.object.or.null = インストール状態の形式が正しくありません: ownerはオブジェクトまたはnullにしてください

journal.cli.install.status.malformed.providers = インストール状態の形式が正しくありません: プロバイダーのインストール状態は次のいずれかにしてください: [{ $listed }]

journal.cli.install.status.malformed.state = インストール状態の形式が正しくありません: 不明なインストール状態です: { $state }

journal.cli.install.terminal.write = ネイティブインストールに失敗し、状態の書き込みにも失敗しました

journal.cli.install.windows.digest.absent = 署名済みペイロードのマニフェストに{ $path }のハッシュが宣言されていません

journal.cli.install.windows.executable.location = 実行中のジャーナル実行ファイルがパッケージのbinディレクトリ内にありません: { $path }

journal.cli.install.windows.executable.parent = 実行中のジャーナル実行ファイルに親ディレクトリがありません

journal.cli.install.windows.executable.read = 実行中のジャーナル実行ファイルを特定できませんでした: { $error }

journal.cli.install.windows.package.root = パッケージのbinディレクトリにパッケージのルートがありません

journal.cli.install.windows.package.runtime = Windowsローカル思考パッケージの検証にはWindowsランタイムが必要です

journal.cli.install.windows.payload.bytes = バイト数{ $line_break }  { $detail }

journal.cli.install.windows.payload.case.collision = 大文字小文字の競合{ $line_break }  { $detail }

journal.cli.install.windows.payload.digest = ハッシュ{ $line_break }  { $detail }

journal.cli.install.windows.payload.empty = 空{ $line_break }  { $detail }

journal.cli.install.windows.payload.lock.digest = cargo-lock-sha256{ $line_break }  { $detail }

journal.cli.install.windows.payload.manifest = マニフェスト{ $line_break }  { $detail }

journal.cli.install.windows.payload.missing = 不足{ $line_break }  { $detail }

journal.cli.install.windows.payload.missing.member = 宣言されたファイルの不足{ $line_break }  { $detail }

journal.cli.install.windows.payload.not.regular = 通常ファイル以外{ $line_break }  { $detail }

journal.cli.install.windows.payload.reparse.or.symlink = 再解析ポイントまたはシンボリックリンク{ $line_break }  { $detail }

journal.cli.install.windows.payload.schema = スキーマ{ $line_break }  { $detail }

journal.cli.install.windows.payload.signature = 署名{ $line_break }  { $detail }

journal.cli.install.windows.payload.source.commit = ソースコミット{ $line_break }  { $detail }

journal.cli.install.windows.payload.target = 対象{ $line_break }  { $detail }

journal.cli.install.windows.payload.unexpected.member = 予期しないファイル{ $line_break }  { $detail }

journal.cli.install.windows.payload.unsafe.path = 安全ではないパス{ $line_break }  { $detail }

journal.cli.install.windows.payload.unsorted.or.duplicate = 並び順の誤りまたは重複{ $line_break }  { $detail }

journal.cli.install.windows.platform = 対応していないWindowsプラットフォームです: { $key }

journal.cli.install.windows.target.different = 署名済みペイロードの対象が{ $key }と異なります

journal.cli.install.windows.target.unsupported = 署名済みペイロードの対象に対応していません

journal.cli.journal.archive.argument = 予期しない引数です

journal.cli.journal.archive.day.exclusive = { $day_flag }は{ $from_flag }や{ $to_flag }と同時に指定できません

journal.cli.journal.archive.day.invalid = { $token_day }には実在する{ $token_yyyymmdd }の日付を指定してください

journal.cli.journal.archive.day.required = { $day_flag }には{ $token_yyyymmdd }が必要です

journal.cli.journal.archive.encode.finish.body = アーカイブの本文を完了できませんでした: { $detail }

journal.cli.journal.archive.encode.finish.finalize = アーカイブの最終処理を完了できませんでした: { $detail }

journal.cli.journal.archive.encode.member = アーカイブに{ $member }を書き込めませんでした: { $detail }

journal.cli.journal.archive.encode.metadata = 無効なアーカイブメタデータ{ $field } { $value }: { $reason }

journal.cli.journal.archive.encode.source = アーカイブのソース: { $detail }

journal.cli.journal.archive.encode.write = アーカイブを書き込めませんでした: { $detail }

journal.cli.journal.archive.encode.writer = 無効なアーカイブ書き込み側: { $reason }

journal.cli.journal.archive.export.help = 使い方: { $syntax }{ $line_break }{ $line_break }設定と認証情報を含む、ジャーナルの{ $token_zip }を作成します。{ $line_break }処理ログ、再構築可能な索引とキャッシュ、ロック、一時ファイルは含めません。{ $line_break }日付フィルターを指定すると、選択した日だけが含まれます。

journal.cli.journal.archive.export.help.v2 = 使い方: { $syntax }{ $line_break }{ $line_break }設定と認証情報を含む、ジャーナルの持ち運べる{ $token_zip }を作成します。{ $line_break }処理ログ、再構築可能な検索の索引、キャッシュ、ロックファイル、一時ファイルは含めません。{ $line_break }{ $flag_without_processed_media }を指定すると、処理済みの音声と動画 (インポートした音声を含む)は含めませんが、文字起こし、要約、写真、メディア以外のインポート、残してある元のインポートファイル、未処理または失敗したメディアは含めます。{ $line_break }日付フィルターを指定すると、選択した日だけが含まれます (設定、認証情報、エンティティ、分野、インポートは含まれません)。

journal.cli.journal.archive.exports.unsafe = 安全ではないexportsディレクトリです: { $path }

journal.cli.journal.archive.fact.archive.output.contains.a.null.byte = アーカイブ出力にNULLバイトが含まれています

journal.cli.journal.archive.fact.archive.output.ends.with.a.separator = アーカイブ出力が区切り文字で終わっています

journal.cli.journal.archive.fact.archive.output.has.no.file.name = アーカイブ出力にファイル名がありません

journal.cli.journal.archive.fact.archive.output.has.no.parent = アーカイブ出力に親ディレクトリがありません

journal.cli.journal.archive.fact.archive.output.must.be.one.file.name = アーカイブ出力は単一のファイル名にしてください

journal.cli.journal.archive.fact.archive.output.parent.is.missing.or.unsafe = アーカイブ出力の親ディレクトリがないか、安全ではありません

journal.cli.journal.archive.fact.archive.output.path.is.not.valid.utf8 = アーカイブ出力パスが有効な{ $token_utf_8 }ではありません

journal.cli.journal.archive.fact.archive.output.uses.an.unsupported.prefix = アーカイブ出力に対応していない接頭辞が使われています

journal.cli.journal.archive.fact.archive.parent.component.is.invalid = アーカイブの親パスの構成要素が無効です

journal.cli.journal.archive.fact.block.device = ブロックデバイス

journal.cli.journal.archive.fact.character.device = キャラクターデバイス

journal.cli.journal.archive.fact.could.not.determine.writer.position = 書き込み側の位置を特定できませんでした

journal.cli.journal.archive.fact.could.not.read.writer.flags = 書き込み側のフラグを読み取れませんでした

journal.cli.journal.archive.fact.could.not.stat.writer = 書き込み側のファイル情報を取得できませんでした

journal.cli.journal.archive.fact.directory = ディレクトリ

journal.cli.journal.archive.fact.fifo = FIFO

journal.cli.journal.archive.fact.filesystem.root.is.not.a.directory = ファイルシステムのルートがディレクトリではありません

journal.cli.journal.archive.fact.has.no.parent.directory = 親ディレクトリがありません

journal.cli.journal.archive.fact.must.be.a.regular.file = 通常のファイルにしてください

journal.cli.journal.archive.fact.must.be.empty = 空にしてください

journal.cli.journal.archive.fact.must.be.opened.for.writing = 書き込み用に開いてください

journal.cli.journal.archive.fact.must.be.positioned.at.the.start = 位置を先頭にしてください

journal.cli.journal.archive.fact.must.be.valid.utf8 = 有効な{ $token_utf_8 }にしてください

journal.cli.journal.archive.fact.must.name.one.normal.file.leaf = 単一の通常のファイル名を指定してください

journal.cli.journal.archive.fact.must.not.be.opened.in.append.mode = 追記モードで開かないでください

journal.cli.journal.archive.fact.must.resolve.to.an.absolute.path = 絶対パスに解決されるようにしてください

journal.cli.journal.archive.fact.other = その他

journal.cli.journal.archive.fact.regular.file = 通常のファイル

journal.cli.journal.archive.fact.relative.archive.output.requires.an.absolute.cwd = 相対パスのアーカイブ出力には絶対パスのカレントディレクトリが必要です

journal.cli.journal.archive.fact.socket = ソケット

journal.cli.journal.archive.fact.symlink = シンボリックリンク

journal.cli.journal.archive.fact.utf8.member.path.exceeds.zip.u16.byte.limit = { $token_utf_8 }のファイルパスが{ $token_zip }の{ $token_u16 }バイト数の上限を超えています

journal.cli.journal.archive.from.invalid = { $token_from }には実在する{ $token_yyyymmdd }の日付を指定してください

journal.cli.journal.archive.from.required = { $from_flag }には{ $token_yyyymmdd }が必要です

journal.cli.journal.archive.import.ambiguities = { $token_entities_ambiguities_jsonl }で種類が一致しません

journal.cli.journal.archive.import.appeared = インポートの実行中に{ $relative }が作成されました

journal.cli.journal.archive.import.busy = { $path }でアーカイブ統合ロックは使用中です: { $detail }

journal.cli.journal.archive.import.cleanup = 展開先{ $path }のクリーンアップに失敗しました: { $detail }

journal.cli.journal.archive.import.compressed = { $count ->
   *[other] アーカイブ{ $path }のサイズは{ $bytes }バイトです (上限: { $maximum })
}

journal.cli.journal.archive.import.coordinate = 無効な予定区間座標です

journal.cli.journal.archive.import.directory.remains = ディレクトリが残っています

journal.cli.journal.archive.import.encrypted.extraction = 展開中に暗号化されたアーカイブ項目を検出しました: { $entry }

journal.cli.journal.archive.import.encrypted.validation = 検証中に暗号化されたアーカイブ項目を検出しました: { $entry }

journal.cli.journal.archive.import.entity = { $entity_id }のエンティティ統合に失敗しました: { $detail }

journal.cli.journal.archive.import.expanded = { $count ->
   *[other] アーカイブは展開すると{ $bytes }バイトになります (上限: { $maximum })
}

journal.cli.journal.archive.import.extract = { $archive }の{ $dir }への展開に失敗しました: { $detail }

journal.cli.journal.archive.import.facet = { $facet }の分野統合に失敗しました: { $detail }

journal.cli.journal.archive.import.handling = { $path }の処理中: { $detail }

journal.cli.journal.archive.import.hidden.archive = このアーカイブで非表示になっているからだのデータの日付を読み取れないため、インポートできません

journal.cli.journal.archive.import.hidden.choices = アーカイブで非表示にした場所または名前は、ここでも非表示になっています。

journal.cli.journal.archive.import.hidden.details = { $detail }。{ $warning }

journal.cli.journal.archive.import.hidden.partial = アーカイブにある場所または名前の一部が、ここで非表示になりました。

journal.cli.journal.archive.import.hidden.target = このジャーナルは、からだのデータのどの日を非表示にしたかを読み取れないため、このアーカイブはインポートできません

journal.cli.journal.archive.import.hidden.warning = { $days ->
   *[other] { $days }日分のからだのデータがアーカイブ内で非表示になっていたため、このジャーナルでも非表示になっています。からだのデータ画面で再表示できます。
}

journal.cli.journal.archive.import.invalid = 無効なアーカイブです: { $path }: { $detail }

journal.cli.journal.archive.import.kind = { $relative }で種類が一致しません

journal.cli.journal.archive.import.legacy = { $token_tgz }または{ $token_tar_gz }アーカイブには対応していません。古い移行用アーカイブの場合は、元のジャーナルからその日を{ $token_zip }としてもう一度エクスポートして統合するか、以前の{ $token_2_x }リリースの新しい空のジャーナルにこのファイルを統合してから{ $token_zip }としてエクスポートし、その{ $token_zip }をジャーナルに統合してください

journal.cli.journal.archive.import.lock = { $path }でアーカイブ統合ロックに失敗しました: { $detail }

journal.cli.journal.archive.import.log = { $path }で判定ログの書き込みに失敗しました: { $detail }

journal.cli.journal.archive.import.magic = 認識できないマジックナンバーです

journal.cli.journal.archive.import.marker = アーカイブの内容はジャーナルに入っていますが、その後のジャーナル側の項目の更新に失敗しました: { $detail }

journal.cli.journal.archive.import.marker.day = { $day }: { $detail }

journal.cli.journal.archive.import.merge = { $path }の統合に失敗しました: { $detail }

journal.cli.journal.archive.import.missing = アーカイブが見つかりません: { $path }

journal.cli.journal.archive.import.name = { $token_utf_8 }ではないか、ファイル名が欠けています

journal.cli.journal.archive.import.owner = ロックの保持元を待つか、{ $path }で古くなっていることが検証済みの所有元メタデータだけを確認または削除してください

journal.cli.journal.archive.import.path.encoding = { $path }は{ $token_utf_8 }ではありません

journal.cli.journal.archive.import.path.outside = { $path }はジャーナルの外にあります

journal.cli.journal.archive.import.publish = アーカイブの統合が完了しませんでした: { $detail }

journal.cli.journal.archive.import.redirect.entity = このジャーナルでは「{ $source_id }」を「{ $survivor }」に統合済みであり、統合は元に戻せないため、このアーカイブはインポートできません

journal.cli.journal.archive.import.redirect.facet = このジャーナルには「{ $facet }」という名前の分野がありましたが、別の分野に統合または名前変更されており、その名前は現在そちらを指しているため、このアーカイブはインポートできません

journal.cli.journal.archive.import.segment = { $path }で区間の統合に失敗しました: { $detail }

journal.cli.journal.archive.import.segment.appeared = インポートの実行中にジャーナルに区間が作成されました

journal.cli.journal.archive.import.segment.changed = インポートの実行中に区間が変更されました

journal.cli.journal.archive.import.segment.symlink = 区間内のシンボリックリンク

journal.cli.journal.archive.import.space = { $path }の空き容量が不足しています: 利用可能{ $available }、必要{ $required }

journal.cli.journal.archive.import.stage = { $path }で一時保存用ファイルの書き込みに失敗しました: { $detail }

journal.cli.journal.archive.import.stage.changed = アーカイブの一時保存用の親ディレクトリが変更されました

journal.cli.journal.archive.import.stopped = インポートが停止しました

journal.cli.journal.archive.import.symlink = シンボリックリンク

journal.cli.journal.archive.import.traversal = 絶対パスまたはトラバーサルパス

journal.cli.journal.archive.import.unambiguous = アーカイブに一意に特定できるジャーナルのルートがありません

journal.cli.journal.archive.import.undo = { $detail }。取り消しが未完了です: { $failures }

journal.cli.journal.archive.import.undo.coordinate = 座標{ $relative }: { $detail }

journal.cli.journal.archive.import.undo.restore = { $relative }を復元できませんでした: { $detail }

journal.cli.journal.archive.import.undo.rewrite = アイデンティティマップを書き換えられませんでした: { $detail }

journal.cli.journal.archive.import.undo.unlink = { $relative }のリンクを解除できませんでした: { $detail }

journal.cli.journal.archive.import.unimplemented = import-sources: 未実装: { $module }

journal.cli.journal.archive.import.unsafe.extraction = 展開中に安全ではないアーカイブ項目を検出しました: { $entry }: { $detail }

journal.cli.journal.archive.import.unsafe.validation = 検証中に安全ではないアーカイブ項目を検出しました: { $entry }: { $detail }

journal.cli.journal.archive.incomplete = コミット済み{ $committed }件、スキップ{ $skipped }件、失敗{ $failed }件

journal.cli.journal.archive.ios = { $token_ios }では利用できません

journal.cli.journal.archive.merge.help = 使い方: { $syntax }

journal.cli.journal.archive.metadata.reason.invalid.calendar.date.or.time = 無効なカレンダーの日付または時刻です

journal.cli.journal.archive.metadata.reason.invalid.day = 日の値が無効です

journal.cli.journal.archive.metadata.reason.invalid.hour = 時の値が無効です

journal.cli.journal.archive.metadata.reason.invalid.minute = 分の値が無効です

journal.cli.journal.archive.metadata.reason.invalid.month = 月の値が無効です

journal.cli.journal.archive.metadata.reason.invalid.second = 秒の値が無効です

journal.cli.journal.archive.metadata.reason.must.contain.digits.in.numeric.positions = 数値の位置には数字を指定してください

journal.cli.journal.archive.metadata.reason.must.not.be.empty = 空にできません

journal.cli.journal.archive.metadata.reason.must.not.contain.ascii.control.characters = ASCII制御文字を含められません

journal.cli.journal.archive.metadata.reason.must.use.yyyy.mm.ddthh.mm.ssz = YYYY-MM-DDTHH:MM:SSZ形式にしてください

journal.cli.journal.archive.metadata.reason.second.must.be.in.seconds = 秒は0..=59の範囲にしてください

journal.cli.journal.archive.metadata.reason.year.must.be.in.years = 年は1980..=2107の範囲にしてください

journal.cli.journal.archive.negative.identity = ソースの識別子が負の値です

journal.cli.journal.archive.negative.size = 通常のファイルのサイズが負の値です

journal.cli.journal.archive.offload.degraded = 警告: メディアのバックアップへの移動に関する記録全体を読み取れませんでした。古い録音の一部はバックアップにのみあり、この{ $token_zip }に含まれていない可能性があります。バックアップを残し、このジャーナルの使用をやめる前に、ヘルプを見てください。

journal.cli.journal.archive.offload.note = { $days ->
   *[other] 注: { $days }日分 ({ $size })の古い録音はバックアップへ移動済みのため、この{ $token_zip }には含まれません。確認または復元するには、ジャーナルでバックアップ画面を開いてください。
}

journal.cli.journal.archive.omitted.media = { $files ->
   *[other] 処理済みの音声と動画{ $size } ({ $files }個のファイル)を除外しました
}

journal.cli.journal.archive.out.required = { $out_flag }には{ $token_path }が必要です

journal.cli.journal.archive.output.parent = アーカイブ出力に親ディレクトリがありません

journal.cli.journal.archive.output.tree = 出力先がエクスポート対象の{ $family }のディレクトリツリー内にあります

journal.cli.journal.archive.preview = アーカイブの統合 (対象日: { $days }): コミット済み0件、スキップ{ $skipped }件、失敗0件。

journal.cli.journal.archive.publish.cleanup = アーカイブの一時ファイルをクリーンアップできませんでした: { $detail }

journal.cli.journal.archive.publish.createtemp = アーカイブの一時ファイルを作成できませんでした: { $detail }

journal.cli.journal.archive.publish.publish = 保存先にアーカイブを保存できませんでした: { $detail }

journal.cli.journal.archive.publish.syncdirectory = アーカイブのディレクトリを同期できませんでした: { $detail }

journal.cli.journal.archive.publish.synctemp = アーカイブの一時ファイルを同期できませんでした: { $detail }

journal.cli.journal.archive.range = { $from_flag }は{ $to_flag }より後にできません

journal.cli.journal.archive.root.name = ジャーナルのルートにファイル名がありません

journal.cli.journal.archive.root.parent = ジャーナルのルートに親ディレクトリがありません

journal.cli.journal.archive.scratch.name = 排他的なアーカイブの一時ファイルを割り当てられませんでした

journal.cli.journal.archive.skipped = { $token_solstone_journal_archive_export }: スキップした最上位の項目: { $skipped }

journal.cli.journal.archive.skipped.symlinks = { $count ->
   *[other] 注: { $count }個のシンボリックリンク ({ $paths })をスキップしました。エクスポートではシンボリックリンクをたどりません。
}

journal.cli.journal.archive.skipped.symlinks.more = { $more ->
   *[other] 注: { $count }個のシンボリックリンク ({ $paths }、ほか{ $more }個)をスキップしました。エクスポートではシンボリックリンクをたどりません。
}

journal.cli.journal.archive.source.budget = 対応していないジャーナルのルート{ $path }: アーカイブのソースが対応する一覧化の上限を超えています

journal.cli.journal.archive.source.changed = { $member }でジャーナルのソースが変更されました

journal.cli.journal.archive.source.io.list.journal.directory = ジャーナルのディレクトリの一覧を取得できませんでした: { $detail }

journal.cli.journal.archive.source.io.list.journal.directory.member = ジャーナルのディレクトリ{ $member }の一覧を取得できませんでした: { $detail }

journal.cli.journal.archive.source.io.member = { $operation } { $member }: { $detail }

journal.cli.journal.archive.source.io.open.journal.directory.for.listing = 一覧取得用のジャーナルのディレクトリを開けませんでした: { $detail }

journal.cli.journal.archive.source.io.open.journal.directory.for.listing.member = 一覧取得用のジャーナルのディレクトリ{ $member }を開けませんでした: { $detail }

journal.cli.journal.archive.source.io.open.journal.directory.member = ジャーナルのディレクトリ{ $member }を開けませんでした: { $detail }

journal.cli.journal.archive.source.io.open.journal.file = ジャーナルのファイルを開けませんでした: { $detail }

journal.cli.journal.archive.source.io.open.journal.file.member = ジャーナルのファイル{ $member }を開けませんでした: { $detail }

journal.cli.journal.archive.source.io.open.retained.journal.root = 保持中のジャーナルのルートを開けませんでした: { $detail }

journal.cli.journal.archive.source.io.open.retained.journal.root.member = 保持中のジャーナルのルート{ $member }を開けませんでした: { $detail }

journal.cli.journal.archive.source.io.read.inventoried.file = 一覧化済みファイルを読み取れませんでした: { $detail }

journal.cli.journal.archive.source.io.read.inventoried.file.member = 一覧化済みファイル{ $member }を読み取れませんでした: { $detail }

journal.cli.journal.archive.source.io.read.regular.file.size = 通常のファイルのサイズを読み取れませんでした: { $detail }

journal.cli.journal.archive.source.io.read.regular.file.size.member = 通常のファイル{ $member }のサイズを読み取れませんでした: { $detail }

journal.cli.journal.archive.source.io.read.source.file.identity.member = ソースファイル{ $member }の識別子を読み取れませんでした: { $detail }

journal.cli.journal.archive.source.io.stat.inventoried.directory = 一覧化済みディレクトリの情報を取得できませんでした: { $detail }

journal.cli.journal.archive.source.io.stat.inventoried.directory.member = 一覧化済みディレクトリ{ $member }の情報を取得できませんでした: { $detail }

journal.cli.journal.archive.source.io.stat.inventoried.file = 一覧化済みファイルの情報を取得できませんでした: { $detail }

journal.cli.journal.archive.source.io.stat.inventoried.file.member = 一覧化済みファイル{ $member }の情報を取得できませんでした: { $detail }

journal.cli.journal.archive.source.io.stat.journal.entry = ジャーナル項目の情報を取得できませんでした: { $detail }

journal.cli.journal.archive.source.io.stat.journal.entry.member = ジャーナル項目{ $member }の情報を取得できませんでした: { $detail }

journal.cli.journal.archive.source.io.stat.opened.inventoried.directory = 開いた一覧化済みディレクトリの情報を取得できませんでした: { $detail }

journal.cli.journal.archive.source.io.stat.opened.inventoried.directory.member = 開いた一覧化済みディレクトリ{ $member }の情報を取得できませんでした: { $detail }

journal.cli.journal.archive.source.io.stat.opened.inventoried.file = 開いた一覧化済みファイルの情報を取得できませんでした: { $detail }

journal.cli.journal.archive.source.io.stat.opened.inventoried.file.member = 開いた一覧化済みファイル{ $member }の情報を取得できませんでした: { $detail }

journal.cli.journal.archive.source.io.stat.opened.journal.directory = 開いたジャーナルのディレクトリの情報を取得できませんでした: { $detail }

journal.cli.journal.archive.source.io.stat.opened.journal.directory.member = 開いたジャーナルのディレクトリ{ $member }の情報を取得できませんでした: { $detail }

journal.cli.journal.archive.source.io.stat.opened.journal.file = 開いたジャーナルのファイルの情報を取得できませんでした: { $detail }

journal.cli.journal.archive.source.io.stat.opened.journal.file.member = 開いたジャーナルのファイル{ $member }の情報を取得できませんでした: { $detail }

journal.cli.journal.archive.source.missing = { $token_source }が存在しません: { $path }

journal.cli.journal.archive.source.regular = { $token_source }は通常のファイルにしてください

journal.cli.journal.archive.source.required = { $token_source }が必要です

journal.cli.journal.archive.source.unsafe = 安全ではないジャーナル項目{ $member }: { $kind }

journal.cli.journal.archive.source.windows.arm.recursive.namespace.witness = 再帰的な名前空間のウィットネスをセットできませんでした: { $detail }

journal.cli.journal.archive.source.windows.arm.recursive.namespace.witness.member = { $member }で再帰的な名前空間のウィットネスをセットできませんでした: { $detail }

journal.cli.journal.archive.source.windows.borrow.admitted.journal.root = 受け入れ済みのジャーナルのルートを借用できませんでした: { $detail }

journal.cli.journal.archive.source.windows.borrow.admitted.journal.root.member = { $member }で受け入れ済みのジャーナルのルートを借用できませんでした: { $detail }

journal.cli.journal.archive.source.windows.borrow.admitted.journal.root.namespace.watch = 受け入れ済みのジャーナルのルートの名前空間ウォッチを借用できませんでした: { $detail }

journal.cli.journal.archive.source.windows.borrow.admitted.journal.root.namespace.watch.member = { $member }で受け入れ済みのジャーナルのルートの名前空間ウォッチを借用できませんでした: { $detail }

journal.cli.journal.archive.source.windows.cancel.recursive.namespace.witness = 再帰的な名前空間のウィットネスをキャンセルできませんでした: { $detail }

journal.cli.journal.archive.source.windows.cancel.recursive.namespace.witness.member = { $member }で再帰的な名前空間のウィットネスをキャンセルできませんでした: { $detail }

journal.cli.journal.archive.source.windows.check.recursive.namespace.witness = 再帰的な名前空間のウィットネスを確認できませんでした: { $detail }

journal.cli.journal.archive.source.windows.check.recursive.namespace.witness.member = { $member }で再帰的な名前空間のウィットネスを確認できませんでした: { $detail }

journal.cli.journal.archive.source.windows.create.recursive.namespace.witness.event = 再帰的な名前空間のウィットネスイベントを作成できませんでした: { $detail }

journal.cli.journal.archive.source.windows.create.recursive.namespace.witness.event.member = { $member }で再帰的な名前空間のウィットネスイベントを作成できませんでした: { $detail }

journal.cli.journal.archive.source.windows.drain.recursive.namespace.witness = 再帰的な名前空間のウィットネスの待ち行列を空にできませんでした: { $detail }

journal.cli.journal.archive.source.windows.drain.recursive.namespace.witness.member = { $member }で再帰的な名前空間のウィットネスの待ち行列を空にできませんでした: { $detail }

journal.cli.journal.archive.source.windows.list.retained.directory = 保持中のディレクトリの一覧を取得できませんでした: { $detail }

journal.cli.journal.archive.source.windows.list.retained.directory.member = 保持中のディレクトリ{ $member }の一覧を取得できませんでした: { $detail }

journal.cli.journal.archive.source.windows.open.retained.relative.entry = 保持中の相対項目を開けませんでした: { $detail }

journal.cli.journal.archive.source.windows.open.retained.relative.entry.member = 保持中の相対項目{ $member }を開けませんでした: { $detail }

journal.cli.journal.archive.source.windows.parse.retained.directory.listing = 保持中のディレクトリ一覧を解析できませんでした: { $detail }

journal.cli.journal.archive.source.windows.parse.retained.directory.listing.member = 保持中のディレクトリ一覧{ $member }を解析できませんでした: { $detail }

journal.cli.journal.archive.source.windows.query.retained.entry.attributes = 保持中の項目の属性を取得できませんでした: { $detail }

journal.cli.journal.archive.source.windows.query.retained.entry.attributes.member = 保持中の項目{ $member }の属性を取得できませんでした: { $detail }

journal.cli.journal.archive.source.windows.query.retained.entry.identity = 保持中の項目の識別子を取得できませんでした: { $detail }

journal.cli.journal.archive.source.windows.query.retained.entry.identity.member = 保持中の項目{ $member }の識別子を取得できませんでした: { $detail }

journal.cli.journal.archive.source.windows.query.retained.entry.metadata = 保持中の項目のメタデータを取得できませんでした: { $detail }

journal.cli.journal.archive.source.windows.query.retained.entry.metadata.member = 保持中の項目{ $member }のメタデータを取得できませんでした: { $detail }

journal.cli.journal.archive.source.windows.query.retained.entry.type = 保持中の項目の種類を取得できませんでした: { $detail }

journal.cli.journal.archive.source.windows.query.retained.entry.type.member = 保持中の項目{ $member }の種類を取得できませんでした: { $detail }

journal.cli.journal.archive.source.windows.read.observed.file = 検出済みファイルを読み取れませんでした: { $detail }

journal.cli.journal.archive.source.windows.read.observed.file.member = 検出済みファイル{ $member }を読み取れませんでした: { $detail }

journal.cli.journal.archive.source.windows.reverify.retained.relative.directory.identity = 保持中の相対ディレクトリの識別子を再検証できませんでした: { $detail }

journal.cli.journal.archive.source.windows.reverify.retained.relative.directory.identity.member = 保持中の相対ディレクトリ{ $member }の識別子を再検証できませんでした: { $detail }

journal.cli.journal.archive.source.windows.size.checked.read.buffer = チェック付き読み取りバッファのサイズを設定できませんでした: { $detail }

journal.cli.journal.archive.source.windows.size.checked.read.buffer.member = { $member }でチェック付き読み取りバッファのサイズを設定できませんでした: { $detail }

journal.cli.journal.archive.source.windows.trace.retained.relative.directory.listing.open = 保持中の相対ディレクトリ一覧を開く処理をトレースできませんでした: { $detail }

journal.cli.journal.archive.source.windows.trace.retained.relative.directory.listing.open.member = 保持中の相対ディレクトリ一覧{ $member }を開く処理をトレースできませんでした: { $detail }

journal.cli.journal.archive.source.windows.unsupported.arm.recursive.namespace.witness = 対応していないジャーナルのルート{ $path }: 再帰的な名前空間のウィットネスのセット

journal.cli.journal.archive.source.windows.unsupported.cancel.recursive.namespace.witness = 対応していないジャーナルのルート{ $path }: 再帰的な名前空間のウィットネスのキャンセル

journal.cli.journal.archive.source.windows.unsupported.check.recursive.namespace.witness = 対応していないジャーナルのルート{ $path }: 再帰的な名前空間のウィットネスの確認

journal.cli.journal.archive.source.windows.unsupported.drain.recursive.namespace.witness = 対応していないジャーナルのルート{ $path }: 再帰的な名前空間のウィットネスの待ち行列を空にする処理

journal.cli.journal.archive.source.windows.unsupported.wait.for.recursive.namespace.witness = 対応していないジャーナルのルート{ $path }: 再帰的な名前空間のウィットネスの待機

journal.cli.journal.archive.source.windows.wait.for.recursive.namespace.witness = 再帰的な名前空間のウィットネスを待機できませんでした: { $detail }

journal.cli.journal.archive.source.windows.wait.for.recursive.namespace.witness.member = { $member }で再帰的な名前空間のウィットネスを待機できませんでした: { $detail }

journal.cli.journal.archive.space.floor = このコピーを作成すると、ジャーナル用の空き容量が足りなくなる可能性があります。エクスポートはこのまま実行されます。

journal.cli.journal.archive.space.overflow = 利用可能なディスク容量の計算がオーバーフローしました

journal.cli.journal.archive.space.platform = このプラットフォームではディスク容量の確認に対応していません

journal.cli.journal.archive.space.short = このコピーは、選んだディスクに収まらない可能性があります。エクスポートはこのまま実行されます。

journal.cli.journal.archive.stopped.try.again = もう一度お試しください。それでも停止する場合は、ヘルプを見てください。

journal.cli.journal.archive.summary = アーカイブの統合: コミット済み{ $committed }件、スキップ{ $skipped }件、失敗{ $failed }件。

journal.cli.journal.archive.target.changed = エクスポート中にアーカイブの出力経路が変更されました: { $path }

journal.cli.journal.archive.target.collision = アーカイブ出力はすでに存在します: { $path }

journal.cli.journal.archive.target.invalid = 無効なアーカイブ出力です: { $path }: { $reason }

journal.cli.journal.archive.target.io = { $path }の{ $operation }に失敗しました: { $detail }

journal.cli.journal.archive.target.io.open.archive.output.filesystem.root = { $path }でアーカイブ出力のファイルシステムルートを開くのに失敗しました: { $detail }

journal.cli.journal.archive.target.io.open.archive.output.parent = { $path }でアーカイブ出力の親ディレクトリを開くのに失敗しました: { $detail }

journal.cli.journal.archive.target.io.retain.admitted.archive.output.parent = { $path }で受け入れ済みのアーカイブ出力の親ディレクトリの保持に失敗しました: { $detail }

journal.cli.journal.archive.target.io.revalidate.admitted.archive.output.parent = { $path }で受け入れ済みのアーカイブ出力の親ディレクトリの再検証に失敗しました: { $detail }

journal.cli.journal.archive.target.io.stat.admitted.archive.output.parent = { $path }で受け入れ済みのアーカイブ出力の親ディレクトリのstatに失敗しました: { $detail }

journal.cli.journal.archive.target.io.stat.archive.output.filesystem.root = { $path }でアーカイブ出力のファイルシステムルートのstatに失敗しました: { $detail }

journal.cli.journal.archive.target.io.stat.archive.output.final.name = { $path }でアーカイブ出力の最終名のstatに失敗しました: { $detail }

journal.cli.journal.archive.target.io.stat.archive.output.parent = { $path }でアーカイブ出力の親ディレクトリのstatに失敗しました: { $detail }

journal.cli.journal.archive.target.io.stat.opened.archive.output.parent = { $path }で開いたアーカイブ出力の親ディレクトリのstatに失敗しました: { $detail }

journal.cli.journal.archive.target.io.stat.retained.archive.output.parent = { $path }で保持中のアーカイブ出力の親ディレクトリのstatに失敗しました: { $detail }

journal.cli.journal.archive.target.unsafe = アーカイブ出力は安全ではない{ $kind }です: { $path }

journal.cli.journal.archive.target.windows.changed = アーカイブ出力が変更されました: { $path }

journal.cli.journal.archive.target.windows.io = アーカイブ出力{ $path }: { $detail }

journal.cli.journal.archive.target.windows.unsafe = 安全ではないアーカイブ出力{ $path }: { $reason }

journal.cli.journal.archive.temp.name = 一意なアーカイブの一時ファイル名を割り当てられませんでした

journal.cli.journal.archive.to.invalid = { $token_to }には実在する{ $token_yyyymmdd }の日付を指定してください

journal.cli.journal.archive.to.required = { $to_flag }には{ $token_yyyymmdd }が必要です

journal.cli.journal.archive.zero.write = アーカイブ書き込み側が空ではない書き込みに対して0バイトを返しました

journal.cli.journal.facet.argument.ios = { $platform }では利用できません

journal.cli.journal.facet.argument.unexpected = 予期しない引数です

journal.cli.journal.facet.content.unsafe = 安全ではない分野の内容です: { $path }

journal.cli.journal.facet.doctor.adopted.heading = 引き継いだ未登録の分野

journal.cli.journal.facet.doctor.adoption.failed = { $destination } (引き継ぎに失敗しました: { $error })

journal.cli.journal.facet.doctor.adoption.unmerged = { $folders_remaining ->
   *[other] { $destination } (引き継ぎに失敗しました: { $error }。{ $unmerged }は統合されませんでした)
}

journal.cli.journal.facet.doctor.argument.merge = { $merge_flag }には{ $adopt_flag }が必要です

journal.cli.journal.facet.doctor.collision.heading = 通常ファイルの競合

journal.cli.journal.facet.doctor.empty = 報告することはありません。

journal.cli.journal.facet.doctor.failed.heading = 失敗した未登録の分野

journal.cli.journal.facet.doctor.fix.ios = { $fix_flag }は{ $platform }では利用できません

journal.cli.journal.facet.doctor.folders.hidden = 名前がドットで始まるフォルダは分野にならないため、次の分野の宣言は無視されます: { $folders }

journal.cli.journal.facet.doctor.group.ambiguous = { $members }: { $facets }と同じような名前です。どれか1つと一致するようにフォルダ名を変更してから、{ $adopt_flag } { $merge_flag }付きで実行してください

journal.cli.journal.facet.doctor.group.damaged = { $members }: { $facets }と同じような名前ですが、その{ $declaration }の修復が先に必要です

journal.cli.journal.facet.doctor.help = 使い方: { $syntax }{ $line_break }{ $retire_syntax }

journal.cli.journal.facet.doctor.history.failed = 操作ログのスキャンに失敗しました: { $error }

journal.cli.journal.facet.doctor.history.merged = { $name }は{ $destination }に統合されました

journal.cli.journal.facet.doctor.history.recorded = 操作ログから、使われなくなった分野の名前を残しました:

journal.cli.journal.facet.doctor.history.renamed = { $name }は{ $destination }に名前変更されました

journal.cli.journal.facet.doctor.history.reused = これらの分野は以前に名前変更または統合されてなくなりましたが、その名前が後から新しい分野に付けられたため、その名前を使う古い資料を区別できません。何も変更していません: { $names }

journal.cli.journal.facet.doctor.history.unknown = 操作ログに次の名前がありますが、どこへ移動したかは残っていません: { $names }。資料がまだその名前を使っている場合は、{ $retire_arguments }または{ $deleted_flag }で残してください。

journal.cli.journal.facet.doctor.history.unrecorded = 操作ログ上では使われなくなったものの、残っていない分野の名前 (残すには{ $fix_flag }付きで実行):

journal.cli.journal.facet.doctor.leftovers.failed = 統合後に残ったフォルダを読み取れませんでした: { $error }

journal.cli.journal.facet.doctor.leftovers.kept = 一部ファイルの唯一のコピーが残っている可能性がある、分野の統合後に残ったフォルダです。削除せず、{ $fix_flag }付きで実行してゴミ箱へ移動してください: { $folders }

journal.cli.journal.facet.doctor.leftovers.moved = 分野の統合後に残ったフォルダをそのままゴミ箱へ移動しました: { $folders }

journal.cli.journal.facet.doctor.leftovers.safe = 中断された分野の統合後に残ったフォルダです。統合が実行中でなければ安全に削除できます: { $folders }

journal.cli.journal.facet.doctor.link.duplicate.open = { $facet }: 「{ $id }」が複数のフォルダから関連付けられています ({ $folders })

journal.cli.journal.facet.doctor.link.duplicate.repaired = { $facet }: 「{ $id }」が複数のフォルダから関連付けられていました ({ $folders })

journal.cli.journal.facet.doctor.link.merged.open = { $folder_count ->
   *[other] { $facet }: 「{ $id }」は「{ $successor }」に統合されましたが、フォルダ{ $folders }からまだ関連付けられています
}

journal.cli.journal.facet.doctor.link.merged.repaired = { $folder_count ->
   *[other] { $facet }: 「{ $id }」は「{ $successor }」に統合され、フォルダ{ $folders }から関連付けられていました
}

journal.cli.journal.facet.doctor.link.misnamed.open = { $facet }: 「{ $id }」は「{ $id }」という名前のフォルダではなく、フォルダ{ $folders }から関連付けられています

journal.cli.journal.facet.doctor.link.misnamed.repaired = { $facet }: 「{ $id }」は「{ $id }」という名前のフォルダではなく、フォルダ{ $folders }から関連付けられていました

journal.cli.journal.facet.doctor.link.unreadable = { $facet }: フォルダ{ $folders }に読み取れない、または使用できない関連付けがあります

journal.cli.journal.facet.doctor.link.unreadable.check = { $facet }: フォルダ{ $folders }に読み取れない、または使用できない関連付けがあります。{ $fix_flag }ではそのまま残します

journal.cli.journal.facet.doctor.link.unreadable.undecided = { $facet }: フォルダ{ $folders }に読み取れない、または使用できない関連付けがあります ({ $fix_flag }はどのエンティティへの関連付けか判定できないため、そのまま残します)

journal.cli.journal.facet.doctor.links.check = 修復が必要なエンティティの関連付け (修復可能なものを修復するには{ $fix_flag }付きで実行):

journal.cli.journal.facet.doctor.links.check.failed = エンティティの関連付けチェックに失敗しました: { $error }

journal.cli.journal.facet.doctor.links.left = そのまま残したエンティティの関連付け:

journal.cli.journal.facet.doctor.links.repair.failed = エンティティの関連付けの修復に失敗しました: { $error }

journal.cli.journal.facet.doctor.links.repaired = 修復したエンティティの関連付け:

journal.cli.journal.facet.doctor.links.rescan = 索引を更新するには「{ $rescan_command }」を実行してください。

journal.cli.journal.facet.doctor.lock.failed = 分野ロックを取得できませんでした: { $error }

journal.cli.journal.facet.doctor.maintenance.heading = コミット済み統合のメンテナンス失敗

journal.cli.journal.facet.doctor.merge.collision = { $source } -> { $destination }: { $path } ({ $retained }を残しました)

journal.cli.journal.facet.doctor.merge.failed = { $source } -> { $destination } (コミット前に統合が失敗しました: { $error })

journal.cli.journal.facet.doctor.merge.ios = 分野の統合は{ $platform }では利用できません

journal.cli.journal.facet.doctor.merged.heading = 統合した未登録の分野

journal.cli.journal.facet.doctor.merged.none = 登録または統合された未登録の分野はありません。

journal.cli.journal.facet.doctor.merges.incomplete = 1個以上の未登録の分野の統合で、コミット後にメンテナンスが失敗しました

journal.cli.journal.facet.doctor.orphans.count = { $count ->
   *[other] 未登録の分野が{ $count }個見つかりました。登録するには{ $adopt_flag }付きで実行してください。
}

journal.cli.journal.facet.doctor.orphans.heading = 未登録の分野:

journal.cli.journal.facet.doctor.orphans.held = 操作ログ上これらの分野名は使われなくなっているため、フォルダは登録されていません。残すには{ $fix_flag }付きで実行してください: { $folders }

journal.cli.journal.facet.doctor.orphans.none = 未登録の分野は見つかりませんでした。

journal.cli.journal.facet.doctor.orphans.retired = これらのフォルダには、別の分野に統合または名前変更された分野名の内容が入っているため、分野としては登録されません。ファイルは元の場所のまま残ります: { $folders }

journal.cli.journal.facet.doctor.queue.failed = 修復は完了しましたが、検索の更新を順番待ちに入れられませんでした: { $error }

journal.cli.journal.facet.doctor.reference = - { $name }: { $count } ({ $first }～{ $last })

journal.cli.journal.facet.doctor.references.command = 再び到達できるようにするには、次を実行してください: { $retire_command }

journal.cli.journal.facet.doctor.references.failed = 参照スキャンに失敗しました: { $error }

journal.cli.journal.facet.doctor.references.missing = 次の分野は存在せず、使われなくなった名前としても残っていませんが、区間から参照されています。選択した分野に制限されたエージェントはこの資料を見られませんが、それ以外は見られます:

journal.cli.journal.facet.doctor.registered.none = 登録された未登録の分野はありません。

journal.cli.journal.facet.doctor.registration.failed = { $slug }を登録しましたが、その項目を書き込めませんでした: { $error }

journal.cli.journal.facet.doctor.repair.failed = 使われなくなった分野名を修復できませんでした: { $error }

journal.cli.journal.facet.doctor.repaired.count = { $repaired ->
   *[other] 未登録の分野を{ $repaired }個修復しました。検索の索引を更新中です。
}

journal.cli.journal.facet.doctor.repaired.heading = 修復した未登録の分野:

journal.cli.journal.facet.doctor.repairs.failed = 1個以上の未登録の分野の修復に失敗しました

journal.cli.journal.facet.doctor.repairs.failed.count = { $repaired ->
   *[other] { $failed_orphans ->
       *[other] 未登録の分野を{ $repaired }個修復しましたが、{ $failed_orphans }個は失敗しました。索引を更新するには「{ $rescan_command }」を実行してください。
    }
}

journal.cli.journal.facet.doctor.repairs.maintenance.count = { $repaired ->
   *[other] { $merges ->
       *[other] 未登録の分野を{ $repaired }個修復しましたが、{ $merges }回の統合はコミット後にメンテナンスの失敗を報告しました。上の「コミット済み統合のメンテナンス失敗」を参照してください。索引を更新するには「{ $rescan_command }」を実行してください。
    }
}

journal.cli.journal.facet.doctor.retired.malformed = { $retired_path }を解析できません ({ $detail })。再構築するには{ $fix_flag }付きで実行してください。このファイルで確保されている名前は解放されません。

journal.cli.journal.facet.doctor.retired.rebuilt = { $retired_path }を解析できませんでした ({ $detail })。{ $path }へ移動して再構築しました。

journal.cli.journal.facet.doctor.retired.reserved = 次の名前はたどれなかったため、削除済みとして残しました: { $names }。

journal.cli.journal.facet.doctor.retired.unreadable = { $retired_path }を読み取れませんでした ({ $detail })。権限を確認してください。ファイルはそのまま残しました。

journal.cli.journal.facet.doctor.search.failed = 検索の更新を順番待ちに入れられませんでした: { $error }

journal.cli.journal.facet.doctor.search.queued = 分野の変更を検索の索引に反映しています。

journal.cli.journal.facet.doctor.search.skipped = { $retired_path }がまだ使えないため、検索の索引は更新されませんでした。

journal.cli.journal.facet.doctor.twins.heading = 既存の分野と同じような名前のフォルダ:

journal.cli.journal.facet.doctor.twins.merge = これらが既存の分野とは別に登録されることはありません。既存の分野にまとめるには{ $adopt_flag } { $merge_flag }付きで実行してください。統合は元に戻せず、両方に同じファイルがある場合は既存の分野のコピーが残ります。

journal.cli.journal.facet.doctor.twins.preview = 統合される内容を先に確認するには: { $merge_command } { $source } { $into_flag } { $destination } { $dry_run_flag }

journal.cli.journal.facet.doctor.unclear.heading = そのまま残したフォルダ

journal.cli.journal.facet.doctor.variants.heading = 名前の揺れがあるグループ:

journal.cli.journal.facet.doctor.variants.merge = これらは登録されませんでした。1つにまとめるには{ $adopt_flag } { $merge_flag }付きで実行してください。

journal.cli.journal.facet.doctor.variants.register = 登録する前に名前の揺れをまとめるには、{ $adopt_flag } { $merge_flag }付きで実行してください。

journal.cli.journal.facet.entry.unsafe = 安全ではない分野の項目です: { $path }

journal.cli.journal.facet.hidden.damaged = { $path }の非表示の名前を読み取れないため、何も変更していません: { $detail }

journal.cli.journal.facet.hidden.empty = 名前が指定されていません

journal.cli.journal.facet.hidden.field.text = { $key }はテキストではありません

journal.cli.journal.facet.hidden.field.unknown = 不明なフィールドです: { $key }

journal.cli.journal.facet.hidden.names.list = { $names_field }はリストではありません

journal.cli.journal.facet.hidden.row.empty = 名前が空です

journal.cli.journal.facet.hidden.row.error = 名前{ $index }: { $detail }

journal.cli.journal.facet.hidden.row.object = オブジェクトではありません

journal.cli.journal.facet.json.object = { $path }は{ $json_format }オブジェクトではありません

journal.cli.journal.facet.link.conflict = まとめるフォルダ間で{ $path }の内容が異なるため、何も統合していません

journal.cli.journal.facet.link.file.encoding = { $path }は{ $encoding }テキストではありません

journal.cli.journal.facet.link.ids.exhausted = メモのID番号が上限に達しました

journal.cli.journal.facet.link.invalid.name = 「{ $name }」はエンティティIDとして使えません

journal.cli.journal.facet.link.not.file = { $path }はファイルではなくフォルダまたはリンクのため、何も統合していません

journal.cli.journal.facet.link.observation.corrupt = { $source }内の観測値が破損しています: { $detail }

journal.cli.journal.facet.link.observation.malformed = { $source }の{ $line }行目の観測値の形式が正しくありません: { $reason }

journal.cli.journal.facet.link.occupied = フォルダ「{ $id }」には別のエンティティが入っているか、読み取れません

journal.cli.journal.facet.link.repair.destination = 統合先の分野にある「{ $id }」のフォルダには別のエンティティが入っているか、読み取れないため、何も変更していません。修復が必要な箇所は「{ $doctor_command }」を実行して確認してください

journal.cli.journal.facet.link.repair.named = 分野「{ $facet }」にある「{ $id }」のフォルダには別のエンティティが入っているか、読み取れないため、何も変更していません。修復が必要な箇所は「{ $doctor_command }」を実行して確認してください

journal.cli.journal.facet.link.successor.missing = 統合先のエンティティが見つかりません

journal.cli.journal.facet.log.action.queue = 操作ログの検索更新を順番待ちに入れられませんでした: { $error }

journal.cli.journal.facet.log.detections.queue = 分野の検出結果を検索の順番待ちに入れられませんでした: facet={ $facet } cause={ $error }

journal.cli.journal.facet.log.trash.unfinished = ゴミ箱の項目{ $id }: 移動済みですが、後処理は後で完了します: { $error }

journal.cli.journal.facet.merge.argument.confirm = 統合は元に戻せません。{ $dry_run_flag }で確認してから、{ $yes_flag }付きでもう一度実行してください

journal.cli.journal.facet.merge.argument.dest = { $into_flag }には{ $destination_argument }が必要です

journal.cli.journal.facet.merge.argument.into = { $into_dest }が必要です

journal.cli.journal.facet.merge.argument.invalid = 無効な{ $source_argument }または{ $destination_argument }です

journal.cli.journal.facet.merge.argument.source = { $source_argument }が必要です

journal.cli.journal.facet.merge.cleanup.failed = 統合は完了しましたが、残ったフォルダを削除できませんでした: { $error }。整理するには「{ $repair_command }」を実行してください

journal.cli.journal.facet.merge.collisions.kept = 両方の分野にこれらのファイルがありました。「{ $destination }」は自身のコピーを残し、「{ $source }」のコピーは残されています。「{ $repair_command }」を実行するとゴミ箱へ移動します:

journal.cli.journal.facet.merge.collisions.trashed = 両方の分野にこれらのファイルがありました。「{ $destination }」は自身のコピーを残し、「{ $source }」のコピーはゴミ箱にあります:

journal.cli.journal.facet.merge.complete = 「{ $source }」を「{ $destination }」に統合しました。索引の再構築が完了しました。

journal.cli.journal.facet.merge.destination.absent = 「{ $destination }」は分野ではありません

journal.cli.journal.facet.merge.destination.id = 「{ $destination }」にはまだ固定IDがありません。先に「{ $backfill_command }」を実行してください

journal.cli.journal.facet.merge.destination.retired = 「{ $destination }」は使われなくなった分野名として残っています。詳細は「{ $doctor_command }」を実行してください

journal.cli.journal.facet.merge.detections.failed = 検出結果は順番待ちに入りませんでした

journal.cli.journal.facet.merge.failed = 分野の統合に失敗しました

journal.cli.journal.facet.merge.help = 使い方: { $syntax }

journal.cli.journal.facet.merge.preview.empty = ありません。

journal.cli.journal.facet.merge.preview.entities = { $count ->
   *[other] { $count }件のエンティティが両方の分野に関連付けられています。すべてのメモを残したまま、関連付けが1つにまとまる予定です。
}

journal.cli.journal.facet.merge.preview.fields = 「{ $destination }」が自身の異なる値を残すエンティティの項目:

journal.cli.journal.facet.merge.preview.files = 両方の分野にあり、統合できないファイルです。「{ $destination }」は自身のコピーを残し、「{ $source }」のコピーはゴミ箱へ移動します:

journal.cli.journal.facet.merge.preview.heading = 予行のため、何も変更していません。「{ $source }」を「{ $destination }」に統合すると、次のものが失われます:

journal.cli.journal.facet.merge.preview.notes = { $count ->
   *[other] { $count }件のメモに、既存のメモに続く新しい番号が付けられます。
}

journal.cli.journal.facet.merge.preview.records = 同じIDの異なる項目が残されるため、破棄される項目 (IDごとに最初の項目を残し、「{ $destination }」を先に読み込みます):

journal.cli.journal.facet.merge.preview.settings = 引き継がれない、「{ $source }」の{ $declaration }内の設定。

journal.cli.journal.facet.merge.queue.failed = 修復は完了しましたが、検索の更新を順番待ちに入れられませんでした: { $error }

journal.cli.journal.facet.merge.scratch.failed = 予行用の一時コピー{ $path }を削除できませんでした: { $error }。ほかは何も変更しておらず、そのフォルダは削除できます

journal.cli.journal.facet.merge.source.absent = 「{ $source }」は分野ではありません

journal.cli.journal.facet.merge.source.declared = 「{ $source }」は宣言済みの分野であり、未登録のフォルダではありません

journal.cli.journal.facet.merge.source.only = 「{ $source }」は一時停止中でない唯一の分野であり、ジャーナルには1個以上必要です。先に「{ $destination }」の一時停止を解除してください

journal.cli.journal.facet.merge.source.retired = 「{ $source }」は使われなくなった分野名です

journal.cli.journal.facet.merge.trash.failed = 統合は完了しましたが、置き換えたファイルをゴミ箱へ移動できませんでした: { $error }。ファイルは残っており、「{ $repair_command }」でゴミ箱へ移動します

journal.cli.journal.facet.name.encoding = 分野名が{ $encoding }ではありません

journal.cli.journal.facet.name.unsafe = { $slug }の安全ではない分野宣言です

journal.cli.journal.facet.notify.queue = 検索の更新を順番待ちに入れられませんでした: { $error }

journal.cli.journal.facet.notify.search = 検索は更新されませんでした: { $reason }

journal.cli.journal.facet.path.encoding = { $path }は{ $encoding }ではありません

journal.cli.journal.facet.path.plain = { $path }は通常のパスではありません

journal.cli.journal.facet.record.declaration.damaged = 分野の宣言が破損しています: { $detail }

journal.cli.journal.facet.record.declaration.exists = 分野の宣言はすでに存在します: { $path }

journal.cli.journal.facet.record.declaration.invalid = 分野の宣言がオブジェクトではありません: { $path }

journal.cli.journal.facet.record.declaration.missing = 分野の宣言がありません: { $path }

journal.cli.journal.facet.record.declaration.unreadable = 分野の宣言を読み取れませんでした: { $detail }

journal.cli.journal.facet.record.id.duplicate = 正しい形式の分野識別子がすでにディスク上に重複しています: { $id }

journal.cli.journal.facet.record.id.entropy = 識別子用のランダムバイトを取得できませんでした: { $error }

journal.cli.journal.facet.record.id.exhausted = 一意な分野識別子の生成で再試行回数の上限に達しました

journal.cli.journal.facet.record.link.invalid = 分野のエンティティ関連付けがオブジェクトではありません: { $path }

journal.cli.journal.facet.record.malformed.activity = { $path }の{ $line }行目のアクティビティ定義を読み取れません: { $reason }

journal.cli.journal.facet.record.malformed.observation = { $source }の{ $line }行目の観測値の形式が正しくありません: { $reason }

journal.cli.journal.facet.record.marker.invalid = 分野のエンティティ関連付け修復完了マーカーが空か、形式が正しくありません: { $path }

journal.cli.journal.facet.record.minimum = 分野「{ $facet }」はオンになっている唯一の分野です。ジャーナルには1個以上必要です

journal.cli.journal.facet.record.missing.names = { $names_field }オブジェクトがありません

journal.cli.journal.facet.record.name.retired = 分野名「{ $name }」は統合または名前変更された分野のもので、現在はそちらを指しています

journal.cli.journal.facet.record.not.object = { $json_format }オブジェクトではありません

journal.cli.journal.facet.record.reason.content = 空ではない文字列のcontentを含むオブジェクトが必要です

journal.cli.journal.facet.record.reason.history = 無効な{ $history_field }フィールドです

journal.cli.journal.facet.record.reason.id = { $id_field }は符号なし整数にしてください

journal.cli.journal.facet.record.reason.json = 無効な{ $json_format }です

journal.cli.journal.facet.record.reason.object = オブジェクトが必要です

journal.cli.journal.facet.record.reason.relation = 空ではない文字列のcontentまたはrelationを含むオブジェクトが必要です

journal.cli.journal.facet.record.reason.retired = 無効な{ $retired_field }フィールドです

journal.cli.journal.facet.record.retired.conflict = 分野名「{ $name }」は別の結果で使われなくなった名前としてすでに残っています

journal.cli.journal.facet.record.retired.damaged = { $retired_path }を読み取れませんでした ({ $detail })。「{ $repair_command }」を実行してください

journal.cli.journal.facet.record.source.snapshot = スナップショット

journal.cli.journal.facet.retire.argument = { $retire_flag }には{ $name_argument }、続けて{ $into_facet }または{ $deleted_flag }が必要です

journal.cli.journal.facet.retire.deleted = 「{ $name }」を削除済みとして残しました。検索の索引を更新中です。

journal.cli.journal.facet.retire.encoding = 名前は{ $encoding }にしてください

journal.cli.journal.facet.retire.folder = 「{ $name }」はこのジャーナル内のフォルダです。存在しなくなった名前だけを廃止できます

journal.cli.journal.facet.retire.merged = 「{ $name }」を「{ $target }」へ統合済みとして残しました。検索の索引を更新中です。

journal.cli.journal.facet.retire.name = 「{ $name }」は分野名ではありません

journal.cli.journal.facet.retire.target = 「{ $target }」は固定IDを持つ分野ではありません。先に「{ $backfill_command }」を実行してください

journal.cli.journal.facet.retire.trashed = 「{ $name }」はゴミ箱にあります。設定で復元するか、名前を廃止する場合は先に消去してください

journal.cli.journal.facet.transaction.exists = トランザクションパスはすでに存在します: { $path }

journal.cli.journal.facet.transaction.rollback = トランザクションに失敗したためロールバックしました: { $primary }

journal.cli.journal.facet.transaction.rollback.failed = トランザクションに失敗し ({ $primary })、ロールバックにも失敗しました ({ $rollback_error })

journal.cli.journal.facet.trash.absent = もうゴミ箱にはありません

journal.cli.journal.facet.trash.busy = すでに復元または消去の処理中です

journal.cli.journal.facet.trash.io = ゴミ箱を変更できませんでした: { $error }

journal.cli.journal.facet.trash.missing = ジャーナルに該当する{ $item }はありません

journal.cli.journal.facet.trash.unfinished = ゴミ箱に入っています。片付けはあとで完了します

journal.cli.journal.facet.trash.unknown = このビルドでは復元できません

journal.cli.journal.help.desc.doctor = ジャーナルの状態とローカルの前提条件を確認する

journal.cli.journal.help.desc.down = ジャーナルを停止する

journal.cli.journal.help.desc.mcp = コーディングエージェントを接続し、ローカルまたはリモートの{ $term }経路を調べる

journal.cli.journal.help.desc.open = ブラウザでジャーナルを開く (例: { $example_cmd })

journal.cli.journal.help.desc.setup = このコンピューターにジャーナルをセットアップする

journal.cli.journal.help.desc.status = ジャーナルが存在するかどうかと、何日分を保管しているかを表示する

journal.cli.journal.help.desc.up = ジャーナルを起動して準備が整うまで待つ

journal.cli.journal.help.overview = { $invocation } - このコンピューター上のジャーナル{ $line_break }{ $line_break }使い方: { $syntax }{ $line_break }{ $line_break }{ $old_command }は「{ $invocation }」へ移動しました。ローカルのジャーナル操作にはそのコマンドを使ってください。{ $line_break }{ $line_break }ローカルコマンド:{ $line_break }{ $commands }{ $line_break }{ $line_break }プロセスコマンド:{ $line_break }{ $processes }{ $line_break }{ $line_break }ジャーナル固有のローカルコマンド:{ $line_break }{ $local }{ $line_break }{ $line_break }オプション:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_4 }このヘルプを表示{ $line_break }{ $syntax_continuation_17 }{ $line_break }{ $syntax_continuation_18 }


journal.cli.journal.help.path = usage: { $syntax }{ $line_break }{ $line_break }解決したジャーナルのパスを表示します。

journal.cli.journal.help.root = usage: { $syntax }{ $line_break }{ $line_break }プロジェクトのルートを表示します。

journal.cli.journal.help.setup.copy = usage: { $syntax }

journal.cli.journal.help.status = usage: { $syntax }{ $line_break }{ $line_break }ジャーナルが存在するかどうかと、何日分あるかを表示します。

journal.cli.journal.help.usage = 使い方: { $syntax }

journal.cli.journal.helper.inspect = { $code }: ネイティブのジャーナル実行ファイルを調べられませんでした: { $error }

journal.cli.journal.helper.missing.mac = { $code }: { $path }。journalアプリを再インストールしてください。

journal.cli.journal.helper.missing.other = { $code }: { $path }。{ $package }を再インストールしてください。

journal.cli.journal.helper.mode.mac = { $code }: { $path }。journalアプリを再インストールしてください。

journal.cli.journal.helper.mode.other = { $code }: { $path }。{ $package }を再インストールしてください。

journal.cli.journal.host.path.utf8 = ネイティブのジャーナルのパス解決に失敗しました: 解決したジャーナルのパスが有効なUTF-8ではありません

journal.cli.journal.host.status.absent = ジャーナル: { $path }{ $line_break }ソース: { $source }{ $line_break }存在: いいえ{ $line_break }日数: { $days }

journal.cli.journal.host.status.directory = ネイティブのジャーナル状態確認に失敗しました: ジャーナルのルートがディレクトリではありません: { $path }

journal.cli.journal.host.status.exists = ジャーナル: { $path }{ $line_break }ソース: { $source }{ $line_break }存在: はい{ $line_break }日数: { $days }

journal.cli.journal.host.status.inspect = ネイティブのジャーナル状態確認に失敗しました: { $path }を調べられませんでした: { $error }

journal.cli.journal.host.status.mark = しるし: { $mark }

journal.cli.journal.host.status.mark.unavailable = 現在利用できません

journal.cli.journal.host.status.utf8 = ネイティブのジャーナル状態確認に失敗しました: 解決したジャーナルのパスが有効なUTF-8ではありません

journal.cli.journal.indexer.argument.argument = 予期しない引数です

journal.cli.journal.indexer.argument.budget = { $budget_seconds_flag }には正の数値を指定してください

journal.cli.journal.indexer.argument.drain = { $drain_flag }には{ $apply_flag }が必要です

journal.cli.journal.indexer.argument.duplicate = 予期しない、または重複した引数です

journal.cli.journal.indexer.argument.file = { $rescan_file_flag }には{ $path }が必要です

journal.cli.journal.indexer.argument.ios = { $ios }では利用できません

journal.cli.journal.indexer.argument.missing.agent = { $agent_flag }には{ $agent }が必要です

journal.cli.journal.indexer.argument.missing.day = { $day_flag }には{ $day }が必要です

journal.cli.journal.indexer.argument.missing.day.from = { $day_from_flag }には{ $day }が必要です

journal.cli.journal.indexer.argument.missing.day.to = { $day_to_flag }には{ $day }が必要です

journal.cli.journal.indexer.argument.missing.facet = { $facet_flag }には{ $facet }が必要です

journal.cli.journal.indexer.argument.missing.limit = { $limit_flag }には0以上の整数を指定してください

journal.cli.journal.indexer.argument.missing.offset = { $offset_flag }には0以上の整数を指定してください

journal.cli.journal.indexer.argument.missing.stream = { $stream_flag }には{ $stream }が必要です

journal.cli.journal.indexer.argument.missing.top = { $top_flag }には0以上の整数を指定してください

journal.cli.journal.indexer.argument.rescan.conflict = { $rescan_file_flag }は{ $rescan_flag }や{ $rescan_full_flag }と同時に指定できません

journal.cli.journal.indexer.argument.unsupported = 対応していないファイルです

journal.cli.journal.indexer.build.building = build: 構築中

journal.cli.journal.indexer.build.complete = build: 完了

journal.cli.journal.indexer.build.unknown = build: 不明

journal.cli.journal.indexer.calendar.at = { $line }行目: { $reason }

journal.cli.journal.indexer.calendar.import = { $rel }内のカレンダーのメモをスキップしました: { $error }

journal.cli.journal.indexer.calendar.line.repeat = カレンダーのメモの{ $line }行目が予定と重複しています

journal.cli.journal.indexer.calendar.line.skip = カレンダーのメモの{ $line }行目をスキップしました: { $reason }

journal.cli.journal.indexer.calendar.segment = カレンダーのメモをスキップしました: { $rel }は区間内にありません

journal.cli.journal.indexer.calendar.settings = { $path }のカレンダーの予定は、設定ファイルが読み取れるようになると一覧に表示されます: { $error }

journal.cli.journal.indexer.calendar.source = カレンダーのメモは、カレンダーのストリームとカレンダーのインポートからのみ読み取られます: { $rel }

journal.cli.journal.indexer.calendar.unlisted = { $path }のカレンダーのメモは一覧に表示されていません: { $reason }

journal.cli.journal.indexer.calendar.validation.account.must.be.a.string.or.null = { $account_field }は文字列または{ $null_key }にしてください

journal.cli.journal.indexer.calendar.validation.all.day.must.be.true.or.false = { $all_day_field }は{ $true_key }または{ $false_key }にしてください

journal.cli.journal.indexer.calendar.validation.attendee.status.must.be.a.string.or.null = 出席者{ $status_field }は文字列または{ $null_key }にしてください

journal.cli.journal.indexer.calendar.validation.attendee.you.must.be.true.or.false = 出席者{ $you_field }は{ $true_key }または{ $false_key }にしてください

journal.cli.journal.indexer.calendar.validation.attendees.must.be.an.array = { $attendees_field }は配列にしてください

journal.cli.journal.indexer.calendar.validation.change.must.be.added.changed.or.removed = { $change_field }は{ $added_changed_or_removed_key }のいずれかにしてください

journal.cli.journal.indexer.calendar.validation.changed.at.falls.outside.the.segment.window = { $changed_at_field }が区間の範囲外です

journal.cli.journal.indexer.calendar.validation.changed.at.must.be.a.time.with.an.offset = { $changed_at_field }はオフセット付きの時刻にしてください

journal.cli.journal.indexer.calendar.validation.each.attendee.must.be.an.object = 各出席者はオブジェクトにしてください

journal.cli.journal.indexer.calendar.validation.end.cannot.be.read.as.a.date.or.time = { $end_field }を日付または時刻として読み取れません

journal.cli.journal.indexer.calendar.validation.end.is.before.start = { $end_field }が開始より前です

journal.cli.journal.indexer.calendar.validation.end.must.be.a.string.or.null = { $end_field }は文字列または{ $null_key }にしてください

journal.cli.journal.indexer.calendar.validation.event.and.occurrence.repeat.an.earlier.line = { $event_field }とoccurrenceが前の行と重複しています

journal.cli.journal.indexer.calendar.validation.event.must.be.a.non.empty.string = { $event_field }は空ではない文字列にしてください

journal.cli.journal.indexer.calendar.validation.expanded.must.be.true.when.present = { $expanded_field }を指定する場合は{ $true_key }にしてください

journal.cli.journal.indexer.calendar.validation.field.missing = { $key }がありません

journal.cli.journal.indexer.calendar.validation.field.type = { $key }は文字列または{ $null_input }にしてください

journal.cli.journal.indexer.calendar.validation.file.encoding = ファイルが{ $encoding }ではありません

journal.cli.journal.indexer.calendar.validation.file.holds.no.notes = ファイルにメモが含まれていません

journal.cli.journal.indexer.calendar.validation.file.lines = ファイル内のメモが5,000件を超えています

journal.cli.journal.indexer.calendar.validation.file.size = ファイルサイズが8 { $unit }を超えています

journal.cli.journal.indexer.calendar.validation.filename = ファイル名は{ $prefix }、小文字の16進数64桁、{ $suffix }の形式にしてください

journal.cli.journal.indexer.calendar.validation.import.must.be.a.non.empty.string = { $import_field }は空ではない文字列にしてください

journal.cli.journal.indexer.calendar.validation.imported.at.must.be.a.time.with.an.offset = { $imported_at_key }はオフセット付きの時刻にしてください

journal.cli.journal.indexer.calendar.validation.line.is.empty = 行が空です

journal.cli.journal.indexer.calendar.validation.line.is.not.a.json.object = 行が{ $json_key }オブジェクトではありません

journal.cli.journal.indexer.calendar.validation.occurrence.cannot.be.read.as.a.date.or.time = { $occurrence_field }を日付または時刻として読み取れません

journal.cli.journal.indexer.calendar.validation.occurrence.must.be.a.string.or.null = { $occurrence_field }は文字列または{ $null_key }にしてください

journal.cli.journal.indexer.calendar.validation.organizer.must.be.an.object.or.null = { $organizer_field }はオブジェクトまたは{ $null_key }にしてください

journal.cli.journal.indexer.calendar.validation.person.field = { $what } { $key }は文字列または{ $null_input }にしてください

journal.cli.journal.indexer.calendar.validation.segment.grid = 区間には、ジャーナルのグリッドに沿った300秒の時間枠を1つ指定してください

journal.cli.journal.indexer.calendar.validation.segment.must.name.a.span.on.its.day = 区間には、その日の中の時間範囲を指定してください

journal.cli.journal.indexer.calendar.validation.start.and.end.must.be.dates.exactly.when.all.day.is.true = { $all_day_field }が{ $true_key }の場合のみ、{ $start_field }と{ $end_field }を日付にしてください

journal.cli.journal.indexer.calendar.validation.start.and.end.must.both.carry.an.offset.or.both.have.none = { $start_field }と{ $end_field }は、両方ともオフセット付きにするか、両方ともオフセットなしにしてください

journal.cli.journal.indexer.calendar.validation.start.cannot.be.read.as.a.date.or.time = { $start_field }を日付または時刻として読み取れません

journal.cli.journal.indexer.calendar.validation.start.is.missing = { $start_field }がありません

journal.cli.journal.indexer.calendar.validation.version = { $v_field }は1にしてください

journal.cli.journal.indexer.chunker.activity = 対応していないデスクトップのアクティビティのバージョンです

journal.cli.journal.indexer.chunker.calendar = カレンダーのメモをスキップしました: { $reason }

journal.cli.journal.indexer.chunker.lines = { $collapsed ->
   *[other] 索引作成中に、長すぎるMarkdownの{ $collapsed }行で空白をまとめました
}

journal.cli.journal.indexer.classification.absent = 分類: データベースがありません

journal.cli.journal.indexer.classification.complete = 分類: 完了 (処理済み{ $processed }件、未分類{ $unclassified }件)

journal.cli.journal.indexer.classification.incomplete = 分類: カーソル「{ $cursor }」の付属ファイルが不完全です (「{ $repair }」を実行してください)

journal.cli.journal.indexer.classification.mismatch = 分類: カーソル「{ $cursor }」で対象件数が一致しません (処理済み{ $processed }件、残り{ $remaining }件、不足{ $missing }件、未分類{ $unclassified }件)

journal.cli.journal.indexer.classification.missing = { $missing ->
   *[other] チャンク分類の対象件数が一致しません: { $missing }行不足しています
}

journal.cli.journal.indexer.classification.progress = 分類: カーソル「{ $cursor }」を処理中 (処理済み{ $processed }件、残り{ $remaining }件、不足{ $missing }件、未分類{ $unclassified }件)

journal.cli.journal.indexer.classification.stall = チャンク分類の未処理分の処理が止まっています: { $err }

journal.cli.journal.indexer.classification.stalled = 分類: 「{ $path }」で止まっています (処理済み{ $processed }件、残り{ $remaining }件、不足{ $missing }件、未分類{ $unclassified }件)

journal.cli.journal.indexer.classification.unready = 分類: カーソル「{ $cursor }」で準備ができていません (「{ $repair_command }」を実行してください)

journal.cli.journal.indexer.database.absent = 索引: なし

journal.cli.journal.indexer.database.files = ファイル: ディスク上{ $discovered }個、索引済み{ $indexed }個、最新{ $current }個、古くなっているもの{ $stale }個、見つからないもの{ $missing }個、失敗{ $failed }個、ファイルのない項目{ $orphaned }件、完全な再スキャンまで残すもの{ $retained }件、索引対象外だが検索に残っているもの{ $ineligible_rows }件、読み取り不可{ $unreadable }個、索引対象外{ $ineligible }個

journal.cli.journal.indexer.database.present = 索引: あり

journal.cli.journal.indexer.database.sqlite = { $sqlite }データベースではありません

journal.cli.journal.indexer.database.unreadable = 索引: 読み取り不可 ({ $reason })

journal.cli.journal.indexer.discovery.listing = globトラバーサルに失敗しました: 「{ $path }」の読み取り中にエラーが発生しました: { $error }

journal.cli.journal.indexer.discovery.pattern = 無効なglobパターンです: { $error }

journal.cli.journal.indexer.discovery.prefix = 見つかったパス{ $path }はルート{ $root }の下にありません

journal.cli.journal.indexer.discovery.relative = 見つかったパスは有効な{ $encoding }ではありません: { $path }

journal.cli.journal.indexer.discovery.root = globのルートは有効な{ $encoding }ではありません: { $path }

journal.cli.journal.indexer.drain.result = { $processed ->
   *[other] 検索の更新を{ $processed }件適用し、{ $failed }件失敗しました。{ $remaining ->
       *[other] { $remaining }件が順番待ちに残っています。
    }
}

journal.cli.journal.indexer.edge.blob = エッジの行に対応していないBLOB値が含まれています

journal.cli.journal.indexer.edge.day = 無効なエッジの日付です: { $day }

journal.cli.journal.indexer.edge.dst = エッジの行には空ではない文字列{ $dst_field }が必要です

journal.cli.journal.indexer.edge.event = イベントのタイムスタンプが{ $integer }の範囲外です

journal.cli.journal.indexer.edge.integer = エッジの整数フィールド{ $field }が{ $integer }の範囲外です

journal.cli.journal.indexer.edge.json = { $path }のエッジソース{ $json }の解析に失敗しました: { $error }

journal.cli.journal.indexer.edge.kind = 不明なエッジの種類です: { $kind }

journal.cli.journal.indexer.edge.path = 無効な観測値パスです: { $path }

journal.cli.journal.indexer.edge.payload = { $source }のペイロードは{ $json }オブジェクトである必要があります (取得値: { $value_type })

journal.cli.journal.indexer.edge.refresh = { $rel }のエッジ更新をスキップします: { $error }

journal.cli.journal.indexer.edge.relation = 観測値の関係に{ $kind_field }がありません

journal.cli.journal.indexer.edge.segment.day = 無効な区間の日付です: { $day }

journal.cli.journal.indexer.edge.segment.key = 無効な区間キーです: { $segment }

journal.cli.journal.indexer.edge.segment.time = 区間のタイムスタンプが{ $integer }の範囲外です

journal.cli.journal.indexer.edge.src = エッジの行には空ではない文字列{ $src_field }が必要です

journal.cli.journal.indexer.edge.string = { $value_type }型の{ $field }値に対して{ $python }を再現できません

journal.cli.journal.indexer.edge.target = 観測値の関係の{ $target_field }は空ではない文字列にしてください

journal.cli.journal.indexer.edge.type = { $source }のエッジの種類は文字列にしてください (取得値: { $value_type })

journal.cli.journal.indexer.edge.unsupported = エッジのフィールド{ $field }は{ $value_type }に対応していません

journal.cli.journal.indexer.error.file = rescan-fileに失敗しました: { $detail }

journal.cli.journal.indexer.error.rebuild = エッジの再構築に失敗しました: { $detail }

journal.cli.journal.indexer.error.reset = リセットに失敗しました: { $detail }

journal.cli.journal.indexer.error.scan = スキャンに失敗しました: { $detail }

journal.cli.journal.indexer.files.activity.membership.insert = { $rel }のアクティビティ所属情報の挿入に失敗しました: { $error }

journal.cli.journal.indexer.files.activity.provenance.insert = { $rel }のアクティビティ由来情報の挿入に失敗しました: { $error }

journal.cli.journal.indexer.files.calendar.listing = { $rel }のカレンダー一覧化に失敗しました: { $error }

journal.cli.journal.indexer.files.calendar.note.insert = { $rel }のカレンダーのメモの挿入に失敗しました: { $error }

journal.cli.journal.indexer.files.chunk.group.offset.insert = { $rel }のチャンクグループオフセットの挿入に失敗しました: { $error }

journal.cli.journal.indexer.files.chunk.insert = { $rel }のチャンクの挿入に失敗しました: { $error }

journal.cli.journal.indexer.files.chunk.source.mapping = { $rel }のチャンクソース対応付けに失敗しました: { $error }

journal.cli.journal.indexer.files.classification.insert = { $rel }の分類の挿入に失敗しました: { $error }

journal.cli.journal.indexer.files.content.read = { $rel }の内容の読み取りに失敗しました: { $error }

journal.cli.journal.indexer.files.facet = { $rel }の分野宣言のスキャンに失敗しました: { $error }

journal.cli.journal.indexer.files.hidden = { $rel }は今のところ検索から除外されています: { $cause }

journal.cli.journal.indexer.files.memory.chain.serialization = { $rel }の記憶チェーンのシリアライズに失敗しました: { $error }

journal.cli.journal.indexer.files.memory.missing = { $rel }の検証済み記憶の元のファイルがありません

journal.cli.journal.indexer.files.memory.origin.serialization = { $rel }の記憶の由来情報のシリアライズに失敗しました: { $error }

journal.cli.journal.indexer.files.memory.original.insert = { $rel }の記憶の元のファイルの挿入に失敗しました: { $error }

journal.cli.journal.indexer.files.memory.utf = { $rel }の記憶の元のファイルが{ $utf }ではありません: { $error }

journal.cli.journal.indexer.files.partial = { $rel }は今のところ一部が検索から除外されています: { $cause }

journal.cli.journal.indexer.files.screen.text.source.insert = { $rel }の画面のテキストソースの挿入に失敗しました: { $error }

journal.cli.journal.indexer.generation.locked = 世代: { $generation } (このバージョンが読み取れる上限: { $known }、書き込み可: いいえ)

journal.cli.journal.indexer.generation.writable = 世代: { $generation } (このバージョンが読み取れる上限: { $known }、書き込み可: はい)

journal.cli.journal.indexer.help.drain = 使い方: { $syntax }{ $line_break }順番待ちの検索更新を適用します。{ $force_flag }を付けると遅延中の再試行も含みます。{ $line_break }{ $budget_seconds_flag }を指定するとN秒後に処理を止めます。残り300秒未満の場合、ジャーナル全体の更新は開始せず、順番待ちのまま残ります。

journal.cli.journal.indexer.help.main = 使い方: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $syntax_continuation_3 }{ $line_break }{ $syntax_continuation_4 }

journal.cli.journal.indexer.help.path = 使い方: { $syntax }

journal.cli.journal.indexer.help.status = 使い方: { $syntax }

journal.cli.journal.indexer.hidden.activity = このアクティビティが非表示かどうか判定できません: { $rel }を読み取れません: { $error }

journal.cli.journal.indexer.hidden.damaged = このアクティビティが非表示かどうか判定できません: { $path }に項目ではない行があります

journal.cli.journal.indexer.hidden.days = どの日のからだのデータが非表示か判定できません: { $path }を読み取れません

journal.cli.journal.indexer.hidden.trash = ジャーナルが作り直しているものを判定できません: { $error }

journal.cli.journal.indexer.hidden.week = この週ページから何が除外されているか判定できません: { $path }を読み取れません

journal.cli.journal.indexer.hidden.weeks = 週ページから何が除外されているか判定できません: { $path }を読み取れません

journal.cli.journal.indexer.merge.commit = 索引は正しく、未統合なだけです: { $fts }の統合をコミットできませんでした: { $error }

journal.cli.journal.indexer.merge.failed = 索引は正しく、未統合なだけです: { $fts }の統合に失敗しました: { $error }

journal.cli.journal.indexer.merge.start = 索引は正しく、未統合なだけです: { $fts }の統合トランザクションを開始できませんでした: { $error }

journal.cli.journal.indexer.migration.child = 区間の集計の移行で{ $rel_segment }を残しました: 子ファイルが最新ではありません: { $rel }

journal.cli.journal.indexer.migration.discovery = 区間の集計の移行で{ $rel_segment }を残しました: 処理モジュールの検出に失敗しました: { $error }

journal.cli.journal.indexer.migration.files = 移行後も索引ファイルが残っています: { $paths }

journal.cli.journal.indexer.migration.mtime = 区間の集計の移行で{ $rel_segment }を残しました: { $rel }のmtime読み取りに失敗しました: { $error }

journal.cli.journal.indexer.migration.retained = 区間の集計の移行で{ $rel }を残しました: { $error }

journal.cli.journal.indexer.migration.unclassified = 区間の集計の移行で{ $rel_segment }を残しました: 未分類の処理モジュールMarkdown { $rel }

journal.cli.journal.indexer.original.incomplete = { $rel }の記憶の元のファイルが不完全です: { $state }

journal.cli.journal.indexer.original.retained = { $rel }の記憶の元のファイルを確認できなかったため、キャッシュされた索引を残しました: { $state }

journal.cli.journal.indexer.original.state.absent = なし

journal.cli.journal.indexer.original.state.corrupt = 破損

journal.cli.journal.indexer.original.state.deleted = 削除済み

journal.cli.journal.indexer.original.state.ready = 準備完了

journal.cli.journal.indexer.original.state.staged = 準備済み

journal.cli.journal.indexer.original.state.unavailable = 利用不可 ({ $detail })

journal.cli.journal.indexer.original.state.unready = 未準備

journal.cli.journal.indexer.path.ready = パス検索: 準備完了

journal.cli.journal.indexer.path.unready = パス検索: 未準備

journal.cli.journal.indexer.progress.absent = 分類: なし

journal.cli.journal.indexer.progress.complete = 分類: 完了

journal.cli.journal.indexer.progress.incomplete = 分類: 未完了

journal.cli.journal.indexer.progress.stalled = 分類: { $path }で止まっています

journal.cli.journal.indexer.progress.unknown = 分類: 不明なパスで止まっています

journal.cli.journal.indexer.query.absent = ジャーナルの索引がありません: { $path }

journal.cli.journal.indexer.query.column.agent = エージェント

journal.cli.journal.indexer.query.column.day = 日付

journal.cli.journal.indexer.query.column.facet = 分野

journal.cli.journal.indexer.query.empty = ジャーナルの索引が空です: { $path }

journal.cli.journal.indexer.query.error = { $command }: { $detail }

journal.cli.journal.indexer.query.input = stdinの読み取りに失敗しました: { $error }

journal.cli.journal.indexer.query.locked = ジャーナルの索引がロック中です ({ $path }): { $detail }

journal.cli.journal.indexer.query.more = ... ほか{ $remaining }件

journal.cli.journal.indexer.query.none = 結果が見つかりませんでした

journal.cli.journal.indexer.query.output = stdoutの書き込みに失敗しました: { $error }

journal.cli.journal.indexer.query.owner = つながりの検索には所有者が必要です

journal.cli.journal.indexer.query.prompt = search>

journal.cli.journal.indexer.query.showing = { $total ->
   *[other] { $total }件中{ $first }～{ $last }件を表示
}

journal.cli.journal.indexer.query.total = { $total ->
   *[other] 合計: { $total }チャンク
}

journal.cli.journal.indexer.query.unreadable = ジャーナルの索引を読み取れません ({ $path }): { $detail }

journal.cli.journal.indexer.receipt.absent = 最終スキャン: 残っていません

journal.cli.journal.indexer.receipt.full.finished = 最終スキャン: 完全 ({ $time })、索引済み{ $indexed }個、索引から除外{ $removed }個、失敗{ $failed }個

journal.cli.journal.indexer.receipt.full.stopped = 最終スキャン: 完全 ({ $time })で停止: { $error }

journal.cli.journal.indexer.receipt.light.finished = 最終スキャン: 簡易 ({ $time })、索引済み{ $indexed }個、索引から除外{ $removed }個、失敗{ $failed }個

journal.cli.journal.indexer.receipt.light.stopped = 最終スキャン: 簡易 ({ $time })で停止: { $error }

journal.cli.journal.indexer.rel.absolute = { $rel }はジャーナル相対パス (journal-{ $rel }ative)にしてください

journal.cli.journal.indexer.rel.backslash = { $rel }には{ $posix }の区切り文字を使ってください

journal.cli.journal.indexer.rel.empty = { $rel }は空にできません

journal.cli.journal.indexer.rel.invalidcomponent = { $rel }に空、{ $current_component }、または{ $parent_component }の要素を含められません

journal.cli.journal.indexer.rel.trash = { $rel }でゴミ箱は指定できません

journal.cli.journal.indexer.scan.calendar.invites = カレンダーの招待はまだ関連付けられていません: { $error }

journal.cli.journal.indexer.scan.connections = 今回の再スキャンで新しいつながりは追加されませんでした。待機中のものがあれば今すぐ最新の状態にするために、{ $rebuild_command }を実行してください。

journal.cli.journal.indexer.scan.connections.failed = エンティティの変更とつながりの照合ができませんでした: { $error }

journal.cli.journal.indexer.scan.deferred = 完全な検索更新の処理がすでにこれらの変更を扱っているため、このチェックではそのまま任せました。詳細は{ $status_command }を実行してください。

journal.cli.journal.indexer.scan.edge.skip = { $rel }のエッジ抽出をスキップします: { $error }

journal.cli.journal.indexer.scan.failed = { $indexed ->
   *[other] { $indexed }個のファイルを索引付けし、{ $removed }個を索引から外し、{ $skipped }個をスキップし、{ $failed }個が失敗しました
}

journal.cli.journal.indexer.scan.failure = { $failed ->
   *[other] { $command }: { $failed }件の更新を索引付けできませんでした。上の警告を確認してください
}

journal.cli.journal.indexer.scan.invalid.segment = { $rel }のエッジ抽出をスキップします: 無効な区間キー{ $segment }

journal.cli.journal.indexer.scan.mtime = { $rel }のmtime読み取りに失敗しました: { $error }

journal.cli.journal.indexer.scan.retained = { $count ->
   *[other] 簡易スキャンで日付{ $day }の古くなった行が{ $count }件残りました: その日のファイルが見つかりませんでした。削除するには{ $full_flag }付きでもう一度実行してください
}

journal.cli.journal.indexer.scan.summary = { $indexed ->
   *[other] { $indexed }個のファイルを索引付けし、{ $removed }個を索引から外し、{ $skipped }個をスキップしました
}

journal.cli.journal.indexer.speaker.duplicate = { $composite_id }の話者エッジの文字起こしで{ $field } { $sentence }が重複しています

journal.cli.journal.indexer.speaker.missing = { $composite_id }の話者エッジの文字起こしがありません

journal.cli.journal.indexer.speaker.unresolved = { $composite_id }の話者エッジの文字起こしを解決できません

journal.cli.journal.indexer.status.check = 最終検索チェック: { $time }時点、索引済み{ $indexed }個、索引から除外{ $removed }個

journal.cli.journal.indexer.status.check.absent = 最終検索チェック: 残っていません

journal.cli.journal.indexer.status.check.overdue = 最終検索チェック: 期限超過 (前回以降に実行されましたが完了していません)

journal.cli.journal.indexer.status.failure = 失敗: { $reason }

journal.cli.journal.indexer.status.health = ステータス: { $state } ({ $description })

journal.cli.journal.indexer.status.queued = 順番待ち: { $queued }

journal.cli.journal.indexer.status.removals = 索引からの除外待ち: { $removals }

journal.cli.journal.indexer.status.wait.days = 最も古い順番待ち: { $days }日{ $hours }時間待機中

journal.cli.journal.indexer.status.wait.hours = 最も古い順番待ち: { $hours }時間{ $minutes }分待機中

journal.cli.journal.indexer.status.wait.minutes = 最も古い順番待ち: { $minutes }分待機中

journal.cli.journal.indexer.status.wait.seconds = 最も古い順番待ち: { $seconds }秒待機中

journal.cli.journal.indexer.store.admission = { $operation }の索引書き込み側の受け入れ判定に失敗しました: { $cause }

journal.cli.journal.indexer.store.busy = { $operation }の索引書き込み側が処理中です: { $cause }

journal.cli.journal.indexer.store.encoding = パスが有効な{ $encoding }ではありません: { $path }

journal.cli.journal.indexer.store.generation = 検索の索引はより新しいバージョンの{ $brand }で書き込まれています (索引の世代{ $found }、このバージョンが読み取れる上限{ $known })。そのためこのバージョンでは変更せずに残します

journal.cli.journal.indexer.store.lookup.cause = { $lookup_command }: { $cause }

journal.cli.journal.indexer.store.missing = ファイルが見つかりません: { $path }

journal.cli.journal.indexer.store.original = { $path }の記憶の元のファイルを確認できなかったため、キャッシュされた索引を残しました。ソースが読み取れるようになったら再試行してください: { $detail }

journal.cli.journal.indexer.store.outside = ファイルがジャーナルのディレクトリ外にあります: { $path }

journal.cli.journal.indexer.stream.json = { $path }のストリームマーカー{ $syntax }の解析に失敗しました: { $error }

journal.cli.journal.indexer.stream.path = { $rel_segment }のストリームマーカーのパス作成に失敗しました: { $error }

journal.cli.journal.indexer.stream.read = { $path }のストリームマーカーの読み取りに失敗しました: { $error }

journal.cli.journal.indexer.warning = 警告: { $warning }

journal.cli.journal.init.already.done = ジャーナルはすでにセットアップされています。確認するには{ $cmd }を実行してください。

journal.cli.journal.init.cancelled = セットアップをキャンセルしました。

journal.cli.journal.init.error.request = セットアップリクエストに失敗しました: { $message }

journal.cli.journal.init.error.utf8 = { $cmd }の引数は有効なUTF-8にしてください。

journal.cli.journal.init.finalized = セットアップが完了しました。

journal.cli.journal.init.help = usage: { $cmd_flow }{ $line_break }       { $cmd_sub }{ $line_break }{ $line_break }ブラウザを開かずに、ターミナルから新しいジャーナルをセットアップします。{ $line_break }{ $line_break }サブコマンド:{ $line_break }  { $sub_status }    現在のセットアップ状況としるしを表示する{ $line_break }  { $sub_mark }      しるしの候補を表示または再生成する{ $line_break }  { $sub_lock }      提案されたしるしを確定して固定する{ $line_break }  { $sub_thinking }  思考の選択を保存する ({ $choices }){ $line_break }  { $sub_finalize }  セットアップを完了する (任意: { $flag_tz }){ $line_break }{ $line_break }思考の選択肢:{ $line_break }  { $tok_local }         このコンピューターでモデルを実行する{ $line_break }  { $tok_byo }           自分のモデルを使う{ $line_break }  { $tok_conf }  コンフィデンシャル処理を使う{ $line_break }  { $tok_later }         後で選ぶ{ $line_break }{ $line_break }オプション:{ $line_break }  { $flag_accept }      現在または新しく生成したしるしの候補を確定する{ $line_break }  { $flag_prop }  指定した候補IDを確定する{ $line_break }  { $flag_think }     思考を選ぶ ({ $choices }){ $line_break }  { $flag_tz }     IANAタイムゾーン名を設定する{ $line_break }  { $flag_json }             機械可読な形式で出力する

journal.cli.journal.init.help.v2 = usage: { $cmd_flow }{ $line_break }       { $cmd_sub }{ $line_break }{ $line_break }ブラウザを開かずに、ターミナルから新しいジャーナルをセットアップします。{ $line_break }{ $line_break }サブコマンド:{ $line_break }  { $sub_status }    現在のセットアップ状況、名前、しるしを表示する{ $line_break }  { $sub_name }      ジャーナルで使う自分の呼び名を保存する{ $line_break }  { $sub_mark }      しるしの候補を表示または再生成する{ $line_break }  { $sub_lock }      提案されたしるしを確定して固定する{ $line_break }  { $sub_thinking }  思考の選択を保存する ({ $choices }){ $line_break }  { $sub_finalize }  セットアップを完了する (任意: { $flag_name }、{ $flag_tz }){ $line_break }{ $line_break }思考の選択肢:{ $line_break }  { $tok_local }         このコンピューターでモデルを実行する{ $line_break }  { $tok_byo }           自分のモデルを使う{ $line_break }  { $tok_conf }  コンフィデンシャル処理を使う{ $line_break }  { $tok_later }         後で選ぶ{ $line_break }{ $line_break }オプション:{ $line_break }  { $flag_name }          ジャーナルで使う自分の呼び名を設定する{ $line_break }  { $flag_accept }      現在または新しく生成したしるしの候補を確定する{ $line_break }  { $flag_prop }  指定した候補IDを確定する{ $line_break }  { $flag_think }     思考を選ぶ ({ $choices }){ $line_break }  { $flag_tz }     IANAタイムゾーン名を設定する{ $line_break }  { $flag_json }             機械可読な形式で出力する

journal.cli.journal.init.mark.already.locked = ジャーナルのしるしはすでに確定されているため、再生成できません。

journal.cli.journal.init.mark.conflict = そのしるしの候補はもう最新ではありません。現在の候補IDを確認するには{ $cmd }を実行してください。

journal.cli.journal.init.mark.locked = 確定したしるし: { $mark }

journal.cli.journal.init.mark.locked.mismatch = ジャーナルのしるしはすでに別のID ({ $current })に確定されています。

journal.cli.journal.init.name.error.invalid = 名前はプレーンテキストで入力してください。

journal.cli.journal.init.name.error.path = ファイルパスではなく名前を入力してください。

journal.cli.journal.init.name.error.placeholder = 一般的なラベルではなく、ふだん呼ばれている名前を入力してください。ジャーナルがほかの人と区別するために使います。

journal.cli.journal.init.name.error.required = ジャーナルで使う名前を入力してください。

journal.cli.journal.init.name.saved = 名前を保存しました: { $name }

journal.cli.journal.init.noninteractive.mark = ジャーナルのしるしがまだ確定していません。{ $flag_a }か{ $flag_b }を指定するか、先に{ $cmd }を実行してください。

journal.cli.journal.init.noninteractive.name = 名前がまだ確定していません。{ $flag }を指定するか、先に{ $cmd }を実行してください。

journal.cli.journal.init.noninteractive.thinking = 思考オプションがまだ保存されていません。{ $flag }を指定してください。

journal.cli.journal.init.partial.mark.locked = 注: ジャーナルのしるしはすでに変更できない形で確定されています ({ $mark })。

journal.cli.journal.init.prompt.mark = このしるしを確定しますか、新しいものを再生成しますか、それとも終了しますか？ { $keys }:

journal.cli.journal.init.prompt.mark.invalid = 確定するには{ $lock }、再生成するには{ $regen }、終了するには{ $quit }を入力してください。

journal.cli.journal.init.prompt.name.default = 名前[{ $default }] (そのまま残す場合はEnterを押します):

journal.cli.journal.init.prompt.name.required = 名前 (下の名前、または普段の呼び名):

journal.cli.journal.init.prompt.thinking = 思考を選んでください ({ $tok_local }、{ $tok_byo }、{ $tok_conf }、{ $tok_later }):

journal.cli.journal.init.prompt.timezone = タイムゾーン (IANA名、現在の値を残す場合はEnterを押します):

journal.cli.journal.init.recovery.paused = ジャーナルは復旧のため一時停止中です。確認するには{ $cmd }を実行してください。

journal.cli.journal.init.status.done = セットアップ: 完了

journal.cli.journal.init.status.mark.locked = しるし (確定済み): { $mark }

journal.cli.journal.init.status.mark.proposed = しるし (候補): { $mark }

journal.cli.journal.init.status.mark.unavailable = しるし: 現在利用できません

journal.cli.journal.init.status.mark.uncommitted = しるし: まだ設定されていません

journal.cli.journal.init.status.name.confirmed = 名前: { $name }

journal.cli.journal.init.status.name.suggested = 名前: まだ確定していません (候補: { $name })

journal.cli.journal.init.status.name.unset = 名前: まだ設定されていません

journal.cli.journal.init.status.pending = セットアップ: 未完了

journal.cli.journal.init.status.proposal = 候補ID: { $id }

journal.cli.journal.init.status.recovery = セットアップ: 復旧のため一時停止中 ({ $state })

journal.cli.journal.init.status.thinking.saved = 思考: { $choice }

journal.cli.journal.init.status.thinking.unset = 思考: まだ選ばれていません

journal.cli.journal.init.thinking.download.failed = 思考オプション{ $local }を保存しましたが、モデルのダウンロードを開始できませんでした: { $detail }

journal.cli.journal.init.thinking.label.byo = 自分のモデル

journal.cli.journal.init.thinking.label.confidential = コンフィデンシャル処理

journal.cli.journal.init.thinking.local.unavailable = ローカル思考はこのコンピューターでは利用できません。次から選んでください: { $tok_byo } (自分のモデル)、{ $tok_conf } (コンフィデンシャル処理)、または{ $tok_later }。

journal.cli.journal.init.thinking.saved = 思考オプションを保存しました: { $choice }

journal.cli.journal.init.usage.flags.conflict = { $flag_a }か{ $flag_b }のどちらかを選んでください (両方は指定できません)。

journal.cli.journal.init.usage.invalid.thinking = 不明な思考オプション「{ $choice }」です。有効なオプション: { $tok_local }、{ $tok_byo } (自分のモデル)、{ $tok_conf } (コンフィデンシャル処理)、または{ $tok_later }。

journal.cli.journal.init.usage.missing.name = { $cmd }の後に名前を指定してください (例: { $example })。

journal.cli.journal.init.usage.missing.proposal = { $cmd }で表示された候補IDを指定してください。

journal.cli.journal.init.usage.missing.thinking = 思考オプションを選んでください: { $tok_local }、{ $tok_byo } (自分のモデル)、{ $tok_conf } (コンフィデンシャル処理)、または{ $tok_later }。

journal.cli.journal.init.usage.missing.value = { $flag }の値がありません。

journal.cli.journal.init.usage.unknown = { $cmd }の不明なオプションまたは引数です: { $arg }

journal.cli.journal.local.directory = 実際のディレクトリではありません: { $path }

journal.cli.journal.local.failure = { $invocation } { $token }: { $message }

journal.cli.journal.local.resolution.config = ジャーナルの解決に失敗しました: 設定のデコードに失敗しました

journal.cli.journal.local.resolution.home = ジャーナルの解決に失敗しました: ホームは利用できません

journal.cli.journal.local.unknown = 不明なローカル操作

journal.cli.journal.lock.argument = 予期しない引数です

journal.cli.journal.lock.failed = ダッシュボードのPINを削除できませんでした。もう一度お試しください。

journal.cli.journal.lock.help = 使い方: { $syntax }{ $line_break }{ $line_break }このジャーナルのダッシュボードのPINを削除します。

journal.cli.journal.lock.off = ダッシュボードのPINはオフです。

journal.cli.journal.notify.error.facet = { $invocation }: エラー: { $option }はもう対応していません。分野の選択は{ $action_flag }に含めてください (例: { $action_flag } { $example })。

journal.cli.journal.notify.error.integer = { $invocation }: エラー: 引数{ $auto_dismiss_flag }: 無効な整数値です: 「{ $value }」

journal.cli.journal.notify.error.message = { $invocation }: エラー: 次の引数が必要です: { $positional }

journal.cli.journal.notify.error.unknown = { $invocation }: エラー: 認識できない引数です: { $token }

journal.cli.journal.notify.error.value = { $invocation }: エラー: 引数{ $option }: 値が1個必要です

journal.cli.journal.notify.failed = 通知の送信に失敗しました ({ $channel }は実行中ですか？)

journal.cli.journal.notify.help = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }                  { $message_options }{ $line_break }{ $line_break }{ $channel }経由で通知を送信する{ $line_break }{ $line_break }位置引数:{ $line_break }{ $positional }通知メッセージの本文{ $line_break }{ $line_break }オプション:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_12 }このヘルプを表示して終了する{ $line_break }{ $indent_2 }{ $title_option }{ $gap_9 }通知のタイトル{ $line_break }{ $indent_2 }{ $icon_option }{ $gap_11 }{ $icon_set }アイコン名 (デフォルト: { $mailbox }){ $line_break }{ $indent_2 }{ $event_option }{ $gap_9 }イベント名 (デフォルト: { $default_show }{ $line_break }{ $indent_2 }{ $action_option }{ $gap_7 }クリック時に開くURLパス{ $line_break }{ $indent_2 }{ $app_option }{ $gap_13 }ソースアプリ名{ $line_break }{ $indent_2 }{ $badge_option }{ $gap_9 }バッジのテキストまたは数値{ $line_break }{ $syntax_continuation_18 }{ $line_break }                        Nミリ秒後に自動で閉じる{ $line_break }{ $indent_2 }{ $no_dismiss_option }{ $gap_10 }通知を閉じられないようにする{ $line_break }{ $indent_2 }{ $verbose_option }{ $gap_9 }詳細出力を有効にする{ $line_break }{ $indent_2 }{ $debug_option }{ $gap_11 }デバッグログを有効にする

journal.cli.journal.notify.sent = 通知を送信しました

journal.cli.journal.notify.utf8 = ネイティブのジャーナル通知に失敗しました: 所有元の引数が有効なUTF-8ではありません

journal.cli.journal.process.admission = ジャーナルのプロセスの受け入れ判定に失敗しました: { $detail }

journal.cli.journal.process.body = ネイティブのジャーナルプロセス起動に失敗しました: { $token }のネイティブ本体がありません

journal.cli.journal.process.launch = ネイティブのジャーナルプロセス起動に失敗しました: { $error }

journal.cli.journal.recovery.error.creds.field = ストレージの認証情報ファイルの「{ $field }」フィールドがないか、無効です。

journal.cli.journal.recovery.error.creds.json = ストレージの認証情報ファイルを{ $json }オブジェクトとして読み取れませんでした。

journal.cli.journal.recovery.error.creds.read = ストレージの認証情報ファイルを読み取れませんでした ({ $reason })。

journal.cli.journal.recovery.error.key.cancelled = 復旧キーの入力をキャンセルしました。

journal.cli.journal.recovery.error.key.empty = 復旧キーは空にできません。

journal.cli.journal.recovery.error.key.large = 復旧キーの入力が大きすぎます。

journal.cli.journal.recovery.error.key.read = 復旧キーを読み取れませんでした ({ $reason })。

journal.cli.journal.recovery.error.key.tty = 非表示の復旧キー入力プロンプトに使える対話型ターミナルがありません。{ $flag_a }または{ $flag_b }を指定してください。

journal.cli.journal.recovery.error.request = 復旧リクエストに失敗しました: { $message }

journal.cli.journal.recovery.error.utf8 = { $cmd }の引数は有効なUTF-8にしてください。

journal.cli.journal.recovery.help = usage: { $cmd }{ $line_break }{ $line_break }ペアリング済みデバイスなしで、このコンピューター上で一時停止中のジャーナル復旧を確認、再試行、停止します。{ $line_break }{ $line_break }サブコマンド:{ $line_break }  { $sub_status }  ジャーナルが復旧のため一時停止中か表示する{ $line_break }  { $sub_retry }   保留中の復旧の復元を再試行する{ $line_break }  { $sub_stop }    実行中の復旧の復元を停止する{ $line_break }{ $line_break }再試行のオプション:{ $line_break }  { $flag_file }     ファイルから復旧キーを読み取る{ $line_break }  { $flag_stdin }           標準入力から復旧キーを読み取る{ $line_break }  { $flag_snap }              期待するスナップショットIDを検証する{ $line_break }  { $flag_sub }          期待するサブツリーを検証する{ $line_break }  { $flag_byo }  自分で用意したストレージの認証情報をファイルから読み取る{ $line_break }  { $flag_broker }       保存済みのバックアップ認証情報を更新するためのサービスポータルURLを確認する{ $line_break }  { $flag_json }                         機械可読な形式で出力する

journal.cli.journal.recovery.not.paused = ジャーナルは復旧のため一時停止していません。

journal.cli.journal.recovery.retry.accepted = 復旧の復元が完了しました。

journal.cli.journal.recovery.retry.prompt = 復旧キー:

journal.cli.journal.recovery.retry.storage.needed = この復元は自分で用意したストレージからコピーしますが、ジャーナルにそのストレージの認証情報がありません。ブラウザでジャーナルを開いて入力してください。または、開始時に使ったストレージ情報をJSONファイル (`repository`、`backend`、`credentials`)に保存し、`--byo-credentials-file`とそのファイルのパスを指定してもう一度実行してください。

journal.cli.journal.recovery.status.active.no = 進行中: いいえ

journal.cli.journal.recovery.status.active.unknown = 進行中: 不明

journal.cli.journal.recovery.status.active.yes = 進行中: はい

journal.cli.journal.recovery.status.snapshot = スナップショット: { $snapshot }

journal.cli.journal.recovery.status.source.byo = ソース: 自分で用意したストレージ ({ $backend }、{ $repository })

journal.cli.journal.recovery.status.source.hosted = ソース: 暗号化バックアップ ({ $company }が運営)

journal.cli.journal.recovery.status.state = 復旧: { $state }

journal.cli.journal.recovery.status.subtree = サブツリー: { $subtree }

journal.cli.journal.recovery.stop.done = 復旧を停止しました。

journal.cli.journal.recovery.usage.key.argv = 復旧キーはコマンドラインに直接渡さず、{ $flag_a }、{ $flag_b }、または非表示のプロンプトで渡してください。

journal.cli.journal.recovery.usage.key.conflict = { $flag_a }か{ $flag_b }のどちらかを選んでください (両方は指定できません)。

journal.cli.journal.recovery.usage.missing.value = { $flag }の値がありません。

journal.cli.journal.recovery.usage.unknown = { $cmd }の不明なオプションまたは引数です: { $arg }

journal.cli.journal.resolution.config = ネイティブのジャーナル解決に失敗しました: 設定のデコードに失敗しました

journal.cli.journal.resolution.home = ネイティブのジャーナル解決に失敗しました: ホームは利用できません

journal.cli.journal.root.inspect = ネイティブのジャーナルのプロジェクトルート解決に失敗しました: 現在の実行ファイルを調べられませんでした: { $error }

journal.cli.journal.root.package = ネイティブのジャーナルのプロジェクトルート解決に失敗しました: { $path }からGitのチェックアウトまたはインストール済みの{ $product }パッケージを見つけられませんでした

journal.cli.oauth.callback.failure = サインインが完了しませんでした。ジャーナルに戻って、もう一度お試しください

journal.cli.oauth.callback.success = サインインしました。このタブを閉じてジャーナルに戻れます

journal.cli.oauth.oura.callback.allowed = Ouraで許可しました。このタブを閉じられます。接続されるとターミナルに表示されます。

journal.cli.oauth.oura.callback.declined = Ouraは接続されませんでした。このタブを閉じられます。

journal.cli.oauth.oura.callback.rejected = Ouraの認可が拒否されました。

journal.cli.path.create = ジャーナルのディレクトリを作成できませんでした ({ $source }): { $path }: { $error }

journal.cli.path.home = journal-pathに失敗しました: ホームディレクトリを特定できませんでした

journal.cli.path.utf8 = journal-pathに失敗しました: 設定が有効な{ $encoding }ではありません

journal.cli.social.failed = 完了できませんでした: { $detail }

journal.cli.social.follow.done = { $sharer }が共有したスペースをフォローしています。

journal.cli.social.receive.added = { $activity_quantity ->
   *[other] { $sharer }が新しいアクティビティを{ $activities }件共有しました。
}

journal.cli.social.receive.failed = { $sharer }が共有したスペースを読み取れませんでした: { $detail }

journal.cli.social.receive.none = { $sharer }からの新しい項目はありません。

journal.cli.social.receive.nothing = まだどのスペースもフォローしていません。

journal.cli.social.receive.removed = { $activity_quantity ->
   *[other] { $sharer }がアクティビティ{ $activities }件の共有を停止したため、ジャーナルから削除されました。
}

journal.cli.social.receive.updated = { $activity_quantity ->
   *[other] { $sharer }が、共有しているアクティビティを{ $activities }件更新しました。
}

journal.cli.social.resolve.done = { $account }は{ $did }です (ホスト: { $host })。

journal.cli.social.share.done = 「{ $title }」を共有しました。共有した相手のジャーナルがフォローできるように、このスペースのアドレスを相手に送ってください:{ $line_break }{ $space }

journal.cli.social.signed.out = サインインしていません。{ $sign_in }から始めてください

journal.cli.social.signin.declined = サインインが拒否されたため、何も変更していません。

journal.cli.social.signin.done = { $account }としてサインインしました。

journal.cli.social.signin.expired = サインインが時間内に完了しませんでした。最初からやり直すにはもう一度実行してください。

journal.cli.social.signin.open = サインインするには、ブラウザでこのアドレスを開いてください:{ $line_break }{ $address }

journal.cli.social.status.account = { $host }上の{ $account }としてサインイン中です。

journal.cli.social.status.memories = { $memory_quantity ->
   *[other] 共有されたアクティビティを{ $memories }件保管中です。
}

journal.cli.social.status.shares = { $share_quantity ->
   *[other] { $shares }件のアクティビティを共有中です。
}

journal.cli.social.status.spaces = { $space_quantity ->
   *[other] { $spaces }個のスペースをフォロー中です。
}

journal.cli.social.sync.current = 共有アクティビティはすべて最新の状態です。

journal.cli.social.sync.removed = { $activity_quantity ->
   *[other] ジャーナルにもう存在しない共有アクティビティを{ $activities }件外しました。
}

journal.cli.social.sync.updated = { $activity_quantity ->
   *[other] 共有アクティビティを{ $activities }件更新しました。
}

journal.cli.social.unshare.done = そのアクティビティの共有を停止しました。共有していたすべてのスペースから削除されました。

journal.cli.social.unshare.unknown = そのアクティビティは共有されていません。

journal.cli.social.usage = 使い方: { $syntax }{ $line_break }{ $line_break }自分のAtmosphereアカウント上のスペースを通じて、ジャーナルのアクティビティを選んだ人と共有したり、ほかの人が共有したスペースをフォローしたりします。ジャーナルは、共有されたものを自分の記憶とは分けて保管します。

journal.cli.stats.arguments = usage: { $syntax }{ $line_break }{ $command }: エラー: 認識できない引数です: { $argument }

journal.cli.stats.cause.facet = 分野ストアのエラー: { $detail }

journal.cli.stats.cause.invalid.day = 無効な日付{ $day }です。{ $date_format }形式のカレンダー日付を指定してください

journal.cli.stats.cause.io = { $path }にアクセスできません: { $detail }

journal.cli.stats.cause.path = ジャーナルのパスエラー: { $detail }

journal.cli.stats.cause.read = ジャーナルの読み取りエラー: { $detail }

journal.cli.stats.cause.schema = 統計の検証に失敗しました: { $schema }は{ $actual }です (期待値: { $expected })

journal.cli.stats.cause.timestamp = 統計の検証に失敗しました: { $timestamp }は空にできません

journal.cli.stats.cause.validation = 統計の検証に失敗しました: { $detail }

journal.cli.stats.cause.write = ジャーナルのアトミックな書き込みエラー: { $detail }

journal.cli.stats.configuration = ジャーナルの日次設定の読み込み中にエラーが発生しました: { $error }

journal.cli.stats.day.cache = { $day }の日次キャッシュの保存に失敗しました: { $error }

journal.cli.stats.enumerate = ジャーナルの日付一覧の取得中にエラーが発生しました: { $error }

journal.cli.stats.help = usage: { $syntax }{ $line_break }{ $line_break }{ $brand }のジャーナルをスキャンして統計を生成する{ $line_break }{ $line_break }オプション:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_5 }このヘルプを表示して終了する{ $line_break }{ $indent_2 }{ $no_cache_option }{ $gap_5 }日ごとのキャッシュを無効にする (すべての日を強制的に再スキャンする){ $line_break }{ $indent_2 }{ $verbose_option }{ $gap_2 }詳細出力を有効にする{ $line_break }{ $indent_2 }{ $debug_option }{ $gap_4 }デバッグログを有効にする

journal.cli.stats.overrides = 統計の検証に失敗しました: { $path }から処理モジュールの個別設定を読み取れませんでした

journal.cli.stats.publication.durable = 反映済みですが、永続化できたか不明です: { $source }

journal.cli.stats.publication.observed = 反映済みですが、結果を確認できたか不明です: { $source }

journal.cli.stats.roots = journal-statsに失敗しました: { $error }

journal.cli.stats.saved = 統計を{ $path }に保存しました

journal.cli.stats.tokens.directory = トークンディレクトリの読み取りに失敗しました: { $path }

journal.cli.stats.tokens.json = { $path }のトークン{ $json_format }が無効です: { $error }

journal.cli.stats.tokens.load = { $path }のトークンキャッシュの読み込みに失敗しました: { $error }

journal.cli.stats.tokens.read = { $path }のトークンの読み取りに失敗しました: { $error }

journal.cli.stats.tokens.save = { $path }のトークンキャッシュの保存に失敗しました: { $error }

journal.cli.stats.validate = { $filename }の検証中にエラーが発生しました: { $error }

journal.cli.stats.write = { $filename }の書き込み中にエラーが発生しました: { $error }

journal.cli.stats.written = { $days ->
   *[other] { $days }日分の統計を{ $path }に書き込みました
}

journal.cli.transcribe.audio.directory = 音声ファイルは区間ディレクトリ ({ $pattern })にある必要がありますが、親ディレクトリは次の場所です: { $parent }

journal.cli.transcribe.audio.format = 対応していない音声形式です: { $extension }。対応形式: { $formats }

journal.cli.transcribe.audio.missing = 音声ファイルが見つかりませんでした。{ $line_break }  絶対パスで試行:           { $absolute }{ $line_break }  ジャーナル相対パスで試行: { $relative }

journal.cli.transcribe.backend.choice = 引数{ $backend_flag }: 無効な選択です: 「{ $backend }」 (次から選択: { $choices })

journal.cli.transcribe.backend.duplicate = 引数{ $backend_flag }: 指定できるのは1回だけです

journal.cli.transcribe.batch.day = { $count ->
   *[other] { $verb }: { $count }日分を読み取れませんでした
}

journal.cli.transcribe.batch.day.record = { $verb }: { $count }日分を読み取れませんでした

journal.cli.transcribe.batch.failed = 文字起こし処理: { $failed }件失敗しました

journal.cli.transcribe.claim.input.cancelled = 処理入力の検証がキャンセルされました

journal.cli.transcribe.claim.input.changed.commit = 反映前に処理入力が変更されました

journal.cli.transcribe.claim.input.changed.open = 開いている途中で処理入力が変更されました

journal.cli.transcribe.claim.input.changed.read = 読み取り中に処理入力が変更されました

journal.cli.transcribe.claim.input.no.attempt = 入力に出力の試行がありません

journal.cli.transcribe.claim.input.not.file = 処理入力は通常のファイルではありません

journal.cli.transcribe.claim.lock.entry.wrong.kind = { $kind ->
    [directory] 永続ロックの項目は通常のファイルである必要がありますが、ディレクトリです: { $path }
    [symlink] 永続ロックの項目は通常のファイルである必要がありますが、シンボリックリンクです: { $path }
    [fifo] 永続ロックの項目は通常のファイルである必要がありますが、名前付きパイプです: { $path }
    [socket] 永続ロックの項目は通常のファイルである必要がありますが、ソケットです: { $path }
    [reparse_point] 永続ロックの項目は通常のファイルである必要がありますが、再解析ポイントです: { $path }
   *[other] 永続ロックの項目は通常のファイルではありません: { $path }
}

journal.cli.transcribe.claim.lock.invalid = 無効な永続ロック項目です: { $name }

journal.cli.transcribe.claim.lock.missing = 永続ロックの親ディレクトリがありません: { $path }

journal.cli.transcribe.claim.lock.mode = 永続ロック項目のモードは{ $mode }です (期待値: 600): { $path }

journal.cli.transcribe.claim.lock.namespace = 取得中に永続ロック項目が変更されました: { $path }

journal.cli.transcribe.claim.lock.parent.changed = 取得中に永続ロックの親ディレクトリが変更されました: { $path }

journal.cli.transcribe.claim.lock.parent.wrong.kind = { $kind ->
    [regular_file] 永続ロックの親ディレクトリはディレクトリである必要がありますが、通常のファイルです: { $path }
    [symlink] 永続ロックの親ディレクトリはディレクトリである必要がありますが、シンボリックリンクです: { $path }
    [fifo] 永続ロックの親ディレクトリはディレクトリである必要がありますが、名前付きパイプです: { $path }
    [socket] 永続ロックの親ディレクトリはディレクトリである必要がありますが、ソケットです: { $path }
    [reparse_point] 永続ロックの親ディレクトリはディレクトリである必要がありますが、再解析ポイントです: { $path }
   *[other] 永続ロックの親ディレクトリはディレクトリではありません: { $path }
}

journal.cli.transcribe.claim.parent.missing = 親ディレクトリがありません

journal.cli.transcribe.claim.root.absent = ジャーナルのルートが存在しません

journal.cli.transcribe.claim.root.absolute = ジャーナルのルートは絶対パスである必要があります

journal.cli.transcribe.claim.root.ancestor = 正規のジャーナルのルートにUTF-8ではない上位ディレクトリがあります

journal.cli.transcribe.claim.root.canonical.absolute = 正規のジャーナルのルートは絶対パスではありません

journal.cli.transcribe.claim.root.changed = 取得中にジャーナルのソースが変更されました

journal.cli.transcribe.claim.root.component = 正規のジャーナルのルートに末尾の要素がありません

journal.cli.transcribe.claim.root.directory = ジャーナルのルートはディレクトリではありません

journal.cli.transcribe.claim.root.invalid = 無効なジャーナルのルートです: { $path }: { $detail }

journal.cli.transcribe.claim.root.io = { $operation }: { $reason }

journal.cli.transcribe.claim.root.unsupported = 対応していないジャーナルのルートです: { $path }: { $detail }

journal.cli.transcribe.claim.segment.not.covered = 区間がこれらの出力の試行に含まれていません

journal.cli.transcribe.claim.target.name = ロック対象の名称がありません

journal.cli.transcribe.config.backend = ジャーナルの設定の{ $key }が無効です。次から選択してください: { $backends }

journal.cli.transcribe.error.asset.absent = 空ではないモデルアセット{ $asset }が見つかりませんでした。検索先: { $paths }

journal.cli.transcribe.error.asset.digest = { $path }のモデルアセット{ $asset }の{ $code_sha256 }は{ $actual }です (期待値: { $expected })

journal.cli.transcribe.error.asset.executable = 現在の実行ファイルを特定できませんでした: { $error }

journal.cli.transcribe.error.asset.override = { $code_solstone_transcribe_model_assets_dir }={ $directory }に空ではないモデルアセット{ $asset }がありません

journal.cli.transcribe.error.audio.budget = { $path }でデコード済みサンプルの上限{ $limit }を超えました

journal.cli.transcribe.error.audio.corrupt = 破損した音声入力です: { $path }: { $detail }

journal.cli.transcribe.error.audio.empty = 音声入力が空です: { $path }

journal.cli.transcribe.error.audio.ffmpeg = { $code_ffmpeg }のエラー ({ $path }): { $detail }

journal.cli.transcribe.error.audio.flush = { $iterations ->
   *[other] { $flushed ->
       *[other] { $iterations }回の反復後も{ $path }のリサンプラーのフラッシュが収束しませんでした (フラッシュ済み{ $flushed }サンプル、遅延残り{ $remaining })
    }
}

journal.cli.transcribe.error.audio.io = { $code_i_o }エラー ({ $path }): { $error }

journal.cli.transcribe.error.audio.sample.rate = 無効な{ $code_wav }サンプルレート: { $rate }

journal.cli.transcribe.error.audio.samples = { $path }から音声サンプルをデコードできませんでした

journal.cli.transcribe.error.audio.sidecar.create = { $code_f32le }付属ファイル{ $path }を作成できません: { $error }

journal.cli.transcribe.error.audio.sidecar.sync = { $code_f32le }付属ファイル{ $path }を同期できません: { $error }

journal.cli.transcribe.error.audio.sidecar.write = { $code_f32le }付属ファイル{ $path }を書き込めません: { $error }

journal.cli.transcribe.error.audio.stream = { $path }に音声ストリームがありません

journal.cli.transcribe.error.audio.wav.size = { $samples ->
   *[other] WAVデータが{ $riff_u32 }フィールドに対して大きすぎます: { $samples }サンプル
}

journal.cli.transcribe.error.backend.memory = 利用可能な{ $code_stt }エンジンがありません (利用可能なメモリ: { $available }、ローカル下限: { $floor })

journal.cli.transcribe.error.backend.platform = { $code_stt }エンジンはこのホストのプラットフォームでは利用できません: { $backend }

journal.cli.transcribe.error.cancelled = 反映前に組み込みの文字起こし処理がキャンセルされました

journal.cli.transcribe.error.claim = { $path }の文字起こし処理の所有権を取得できませんでした: { $detail }

journal.cli.transcribe.error.confidential.confidential.audio.handling.is.disabled = コンフィデンシャル処理による音声の扱いはオフです

journal.cli.transcribe.error.confidential.confidential.lane.blocks.stt.backend.backend.raw.audio = コンフィデンシャル処理のオプションでは{ $code_stt }エンジン{ $backend }がブロックされます。元の音声はローカルに残す必要があります

journal.cli.transcribe.error.confidential.failure = コンフィデンシャル処理による文字起こし処理の{ $reason }: { $detail }

journal.cli.transcribe.error.confidential.hosted.stt.returned.http.status = ホスト型{ $code_stt }が{ $code_http } { $status }を返しました

journal.cli.transcribe.error.confidential.hosted.stt.returned.http.unauthorized = ホスト型{ $code_stt }が{ $code_http } 401を返しました

journal.cli.transcribe.error.confidential.the.confidential.admission.probe.failed = コンフィデンシャル処理の受け入れ判定プローブに失敗しました

journal.cli.transcribe.error.confidential.the.confidential.attestation.channel.is.not.ready = コンフィデンシャル処理の構成証明チャネルの準備ができていません

journal.cli.transcribe.error.confidential.the.confidential.endpoint.has.no.credential = コンフィデンシャル処理のエンドポイントに認証情報がありません

journal.cli.transcribe.error.confidential.the.confidential.lane.has.no.confidential.byo.endpoint = コンフィデンシャル処理のオプションにコンフィデンシャル処理用の{ $code_byo }エンドポイントがありません

journal.cli.transcribe.error.confidential.the.confidential.lane.is.no.longer.active = コンフィデンシャル処理のオプションはもう有効ではありません

journal.cli.transcribe.error.confidential.word.a.word.entry.was.blank = 単語項目が空でした

journal.cli.transcribe.error.confidential.word.a.word.entry.was.missing.a.required.key = 単語項目に必須キーがありませんでした

journal.cli.transcribe.error.confidential.word.a.word.entry.was.missing.end = 単語項目に`end`がありませんでした

journal.cli.transcribe.error.confidential.word.a.word.entry.was.missing.start = 単語項目に`start`がありませんでした

journal.cli.transcribe.error.confidential.word.a.word.entry.was.missing.word = 単語項目に`word`がありませんでした

journal.cli.transcribe.error.confidential.word.a.word.entry.was.not.an.object = 単語項目はオブジェクトではありませんでした

journal.cli.transcribe.error.confidential.word.contract = ホスト型{ $code_stt }の応答が詳細{ $code_json }コントラクトに違反しています: { $detail }

journal.cli.transcribe.error.confidential.word.response.had.no.words.array = 応答にwords配列がありませんでした

journal.cli.transcribe.error.confidential.word.response.had.text.but.no.word.timings = 応答にテキストはありましたが、単語ごとの時刻がありませんでした

journal.cli.transcribe.error.confidential.word.response.was.not.an.object = 応答はオブジェクトではありませんでした

journal.cli.transcribe.error.confidential.word.response.was.not.json = 応答は{ $code_json }ではありませんでした

journal.cli.transcribe.error.confidential.word.word.key.was.not.a.finite.number.found = 単語の`{ $key }`が有限な数値ではありませんでした (検出値: { $found })

journal.cli.transcribe.error.coreml.failure = { $code_parakeet } { $code_coreml }の{ $reason }: { $detail }

journal.cli.transcribe.error.coreml.helper.json.was.not.an.object = ヘルパーの{ $code_json }がオブジェクトではありませんでした

journal.cli.transcribe.error.coreml.helper.response.has.invalid.key = ヘルパーの応答に無効な{ $key }があります

journal.cli.transcribe.error.coreml.helper.response.missing.key = ヘルパーの応答に{ $key }がありません

journal.cli.transcribe.error.coreml.helper.response.missing.token.timings = ヘルパーの応答に{ $code_token_timings }がありません

journal.cli.transcribe.error.coreml.helper.returned.transcript.text.without.token.timings = ヘルパーがトークン時刻なしで文字起こしテキストを返しました

journal.cli.transcribe.error.coreml.helper.token.timings.collapsed.to.no.words = ヘルパーのトークン時刻から単語が生成されませんでした

journal.cli.transcribe.error.coreml.helper.version.json.was.not.an.object = ヘルパーのバージョン{ $code_json }がオブジェクトではありませんでした

journal.cli.transcribe.error.coreml.helper.version.response.missing.field = ヘルパーのバージョン応答に{ $field }がありません

journal.cli.transcribe.error.coreml.missing.stderr.pipe = { $code_stderr }パイプがありません

journal.cli.transcribe.error.coreml.missing.stdout.pipe = { $code_stdout }パイプがありません

journal.cli.transcribe.error.coreml.name.reader.panicked = { $name }リーダーでpanicが発生しました

journal.cli.transcribe.error.coreml.parakeet.coreml.model.is.not.installed.yet.path = { $code_parakeet } { $code_coreml }モデルはまだインストールされていません: { $path }

journal.cli.transcribe.error.coreml.parakeet.helper.exited.with.status = { $code_parakeet }ヘルパーが{ $status }で終了しました

journal.cli.transcribe.error.coreml.parakeet.helper.is.missing.path = { $code_parakeet }ヘルパーが見つかりません: { $path }

journal.cli.transcribe.error.coreml.parakeet.helper.is.not.a.file.path = { $code_parakeet }ヘルパーはファイルではありません: { $path }

journal.cli.transcribe.error.coreml.parakeet.helper.is.not.executable.path = { $code_parakeet }ヘルパーは実行可能ではありません: { $path }

journal.cli.transcribe.error.coreml.parakeet.helper.timed.out = { $code_parakeet }ヘルパーがタイムアウトしました

journal.cli.transcribe.error.coreml.parakeet.helper.timed.out.after.seconds.s = { $code_parakeet }ヘルパーが{ $seconds }秒後にタイムアウトしました

journal.cli.transcribe.error.coreml.publication.busy = { $code_parakeet } { $code_coreml }の反映ロックは使用中です

journal.cli.transcribe.error.coreml.token.timing.must.be.an.object = トークン時刻はオブジェクトである必要があります

journal.cli.transcribe.error.cpp.device.must.be.one.of.auto.cpu = デバイスは次のいずれかにしてください: { $code_auto_cpu }

journal.cli.transcribe.error.cpp.failure = { $code_parakeet_cpp }の{ $reason }: { $detail }

journal.cli.transcribe.error.cpp.parakeet.cpp.is.only.supported.on.linux.and = { $code_parakeet_cpp }はlinuxとwindowsでのみ対応しています

journal.cli.transcribe.error.cpp.parakeet.server.is.not.ready.yet = { $code_parakeet }ヘルパーはまだ準備ができていません。

journal.cli.transcribe.error.cpp.response.has.text.but.no.word.timings = 応答にテキストはありますが、単語ごとの時刻がありません

journal.cli.transcribe.error.cpp.word.timing.contains.invalid.numeric.value = 単語の時刻に無効な数値が含まれています

journal.cli.transcribe.error.cpp.word.timing.text.was.blank = 単語の時刻のテキストが空でした

journal.cli.transcribe.error.input.inspect = 入力{ $path }を調べられませんでした: { $detail }

journal.cli.transcribe.error.orphan = 項目のない{ $code_npz } { $path }を削除できませんでした: { $detail }

journal.cli.transcribe.error.payload.parent = 文字起こしの保存先に親ディレクトリがありません

journal.cli.transcribe.error.process.admission = ホスト型起動の受け入れ判定に失敗しました: { $reason }

journal.cli.transcribe.error.process.capability = ホストの機能は利用できません: { $needed }

journal.cli.transcribe.error.process.command = 空のコマンドは起動できません

journal.cli.transcribe.error.process.confirm = PID { $pid }の起動後確認に失敗しました: { $error }

journal.cli.transcribe.error.process.explicit = この権限元は明示的に所有先なしに設定されていません

journal.cli.transcribe.error.process.identity = 起動したPID { $pid }の起動時に紐付いた識別子の取得に失敗しました

journal.cli.transcribe.error.process.log = 動作ログの準備に失敗しました: { $error }

journal.cli.transcribe.error.process.output = 子プロセスの出力は利用できません

journal.cli.transcribe.error.process.spawn = 子プロセスの起動に失敗しました: { $error }

journal.cli.transcribe.error.process.terminate = 子プロセスの終了に失敗しました: { $error }

journal.cli.transcribe.error.process.unowned.reason = { $code_explicitlyunowned }の理由は空にできません

journal.cli.transcribe.error.speaker.analysis = 話者分析に失敗しました: { $stage }/{ $reason }

journal.cli.transcribe.error.statement.field = 完全な文字起こしの発言に有効な{ $field }がありません

journal.cli.transcribe.error.terminal.payload = 確定した文字起こしのペイロードを準備できませんでした: { $detail }

journal.cli.transcribe.error.terminal.payload.path = 確定した文字起こしのペイロード{ $path }を準備または削除できませんでした: { $detail }

journal.cli.transcribe.error.terminal.request = 確定した文字起こしの書き込み側リクエストをシリアライズできませんでした: { $detail }

journal.cli.transcribe.error.transcript.payload = 文字起こしのペイロードを準備できませんでした: { $detail }

journal.cli.transcribe.error.transcript.payload.path = 文字起こしのペイロード{ $path }を準備または削除できませんでした: { $detail }

journal.cli.transcribe.error.transcript.request = 文字起こしの書き込み側リクエストをシリアライズできませんでした: { $detail }

journal.cli.transcribe.error.vad.contract.exit = { $code_vad }ヘルパーのコントラクトエラー (終了コード{ $code }): { $detail }

journal.cli.transcribe.error.vad.contract.exit.stderr = { $code_vad }ヘルパーのコントラクトエラー (終了コード{ $code }): { $detail }: { $stderr }

journal.cli.transcribe.error.vad.contract.signal = { $code_vad }ヘルパーのコントラクトエラー (終了コードなし): { $detail }

journal.cli.transcribe.error.vad.contract.signal.stderr = { $code_vad }ヘルパーのコントラクトエラー (終了コードなし): { $detail }: { $stderr }

journal.cli.transcribe.error.vad.could.not.create.vad.input.directory.error = { $code_vad }入力ディレクトリを作成できませんでした: { $error }

journal.cli.transcribe.error.vad.could.not.remove.vad.input.directory.error = { $code_vad }入力ディレクトリを削除できませんでした: { $error }

journal.cli.transcribe.error.vad.could.not.remove.vad.input.directory.input.remains.in = { $code_vad }入力ディレクトリを削除できませんでした: 入力が使用中です

journal.cli.transcribe.error.vad.could.not.send.vad.request.error = { $code_vad }リクエストを送信できませんでした: { $error }

journal.cli.transcribe.error.vad.could.not.serialize.vad.request.error = { $code_vad }リクエストをシリアライズできませんでした: { $error }

journal.cli.transcribe.error.vad.error.empty = { $code_vad }のエラー応答が空でした

journal.cli.transcribe.error.vad.error.many = { $code_vad }のエラー応答が2行以上含まれていました

journal.cli.transcribe.error.vad.error.utf8 = { $code_vad }のエラー応答が{ $code_utf_8 }ではありませんでした: { $error }

journal.cli.transcribe.error.vad.helper = { $code_vad }ヘルパー{ $reason } (終了コード{ $code }): { $detail }

journal.cli.transcribe.error.vad.launch.failed = { $code_vad }ヘルパー{ $path }を起動できませんでした: { $detail }

journal.cli.transcribe.error.vad.response.empty = { $code_vad }の応答が空でした

journal.cli.transcribe.error.vad.response.many = { $code_vad }の応答が2行以上含まれていました

journal.cli.transcribe.error.vad.response.utf8 = { $code_vad }の応答が{ $code_utf_8 }ではありませんでした: { $error }

journal.cli.transcribe.error.vad.vad.error.response.lacks.schema.reason.or.detail = { $code_vad }のエラー応答にschema、reason、またはdetailがありません

journal.cli.transcribe.error.vad.vad.error.response.must.be.an.object = { $code_vad }のエラー応答はオブジェクトである必要があります

journal.cli.transcribe.error.vad.vad.error.response.violates.its.schema = { $code_vad }のエラー応答がスキーマに違反しています

journal.cli.transcribe.error.vad.vad.error.response.was.not.json.error = { $code_vad }のエラー応答が{ $code_json }ではありませんでした: { $error }

journal.cli.transcribe.error.vad.vad.helper.stdin.was.unavailable = { $code_vad }ヘルパーの{ $code_stdin }が利用できませんでした

journal.cli.transcribe.error.vad.vad.helper.terminated.without.an.exit.code = { $code_vad }ヘルパーが終了コードなしで終了しました

journal.cli.transcribe.error.vad.vad.response.has.an.unknown.schema = { $code_vad }の応答に不明なスキーマがあります

journal.cli.transcribe.error.vad.vad.response.has.no.boolean.has.speech = { $code_vad }の応答にブール値の{ $code_has_speech }がありません

journal.cli.transcribe.error.vad.vad.response.has.no.non.empty.field = { $code_vad }の応答に空ではない{ $field }がありません

journal.cli.transcribe.error.vad.vad.response.has.no.non.negative.finite.field = { $code_vad }の応答に0以上の有限な{ $field }がありません

journal.cli.transcribe.error.vad.vad.response.has.no.speech.array = { $code_vad }の応答にspeech配列がありません

journal.cli.transcribe.error.vad.vad.response.must.be.an.object = { $code_vad }の応答はオブジェクトである必要があります

journal.cli.transcribe.error.vad.vad.response.was.not.json.error = { $code_vad }の応答が{ $code_json }ではありませんでした: { $error }

journal.cli.transcribe.error.vad.vad.speech.entry.ends.before.it.starts = { $code_vad }の発話項目で終了位置が開始位置より前になっています

journal.cli.transcribe.error.vad.vad.speech.entry.has.no.valid.field.sample.index = { $code_vad }の発話項目に有効な{ $field }サンプルインデックスがありません

journal.cli.transcribe.error.vad.vad.speech.entry.must.be.an.object = { $code_vad }の発話項目はオブジェクトである必要があります

journal.cli.transcribe.error.vad.wait.failed = { $code_vad }ヘルパーの終了を待てませんでした: { $detail }

journal.cli.transcribe.error.vad.write = { $code_vad }の入力を書き込めませんでした: { $detail }

journal.cli.transcribe.error.voice.wait = 音声のみの文字起こし処理は待機中です: { $detail }

journal.cli.transcribe.error.windows.admission.deadline.exceeded = 制限付きヘルパーの受け入れ判定が期限内に完了しませんでした

journal.cli.transcribe.error.windows.blocked = { $detail }。前のヘルパーのクリーンアップが未完了のため、受け入れ判定がブロックされています: { $blockers }

journal.cli.transcribe.error.windows.cancelled = 制限付きヘルパーがキャンセルされました

journal.cli.transcribe.error.windows.cleanup = { $detail }。終了時のクリーンアップが未完了でした: { $cleanup }

journal.cli.transcribe.error.windows.cleanup.blocked = { $detail }。終了時のクリーンアップが未完了でした: { $cleanup }。前のヘルパーのクリーンアップが未完了のため、受け入れ判定がブロックされています: { $blockers }

journal.cli.transcribe.error.windows.cleanup.contended = 制限付きヘルパーのクリーンアップ受け入れ判定が競合しています

journal.cli.transcribe.error.windows.cleanup.pending = 以前の制限付きヘルパーのクリーンアップが受け入れ判定をブロックしています

journal.cli.transcribe.error.windows.current.directory.not.directory = 制限付きヘルパーのカレントディレクトリはディレクトリではありません

journal.cli.transcribe.error.windows.current.directory.outside.package = 制限付きヘルパーのカレントディレクトリはパッケージのルート外です

journal.cli.transcribe.error.windows.current.directory.unavailable = 制限付きヘルパーのカレントディレクトリを正規化できませんでした

journal.cli.transcribe.error.windows.deadline.exceeded = 制限付きヘルパーが期限内に完了しませんでした

journal.cli.transcribe.error.windows.executable.not.file = 制限付きヘルパーの実行ファイルは通常のファイルではありません

journal.cli.transcribe.error.windows.executable.outside.package = 制限付きヘルパーの実行ファイルはパッケージのルート外です

journal.cli.transcribe.error.windows.executable.unavailable = 制限付きヘルパーの実行ファイルを正規化できませんでした

journal.cli.transcribe.error.windows.input.limit.exceeded = 制限付きヘルパーの入力が宣言されたバイト数の上限を超えています

journal.cli.transcribe.error.windows.input.write.failed = 制限付きヘルパーの入力の書き込み処理が失敗しました

journal.cli.transcribe.error.windows.io.worker.start.failed = 制限付きヘルパーの{ $stream }用{ $code_i_o }ワーカーを起動できませんでした

journal.cli.transcribe.error.windows.job.not.quiescent = 制限付きヘルパーの完了時にJobの静止状態を確認できませんでした

journal.cli.transcribe.error.windows.launch.failed = 制限付きヘルパーは所有する子プロセスの識別子を取得できる前に失敗しました

journal.cli.transcribe.error.windows.launch.finalization.failed = ネイティブ起動の最終処理に失敗しました: { $detail }

journal.cli.transcribe.error.windows.missing.system.root = 制限付きヘルパーの環境変数に空ではない{ $code_systemroot }が必要です

journal.cli.transcribe.error.windows.output.limit.exceeded = 制限付きヘルパーの{ $stream }出力が宣言されたバイト数の上限を超えています

journal.cli.transcribe.error.windows.output.read.failed = 制限付きヘルパーの{ $stream }出力の読み取り処理が失敗しました

journal.cli.transcribe.error.windows.package.root.unavailable = 制限付きヘルパーのパッケージのルートを正規化できませんでした

journal.cli.transcribe.error.windows.path.environment.refused = 制限付きヘルパーの環境変数に{ $code_path }は含められません

journal.cli.transcribe.error.windows.path.not.representable = 制限付きヘルパーのパスは管理されたWindowsコマンドの境界で表現できません

journal.cli.transcribe.error.windows.process.observation.failed = 制限付きヘルパーのプロセス確認に失敗しました

journal.cli.transcribe.error.windows.zero.limit = 制限付きヘルパーの{ $stream }のバイト数上限は0以外にしてください

journal.cli.transcribe.error.windows.zero.timeout = 制限付きヘルパーのタイムアウトは0以外にしてください

journal.cli.transcribe.error.writer.base.time.us.of.day.is.outside.a.day = { $code_base_time_us_of_day }が1日の範囲外です

journal.cli.transcribe.error.writer.byte.count.does.not.match.shape = { $code_byte_count }がshapeと一致しません

journal.cli.transcribe.error.writer.byte.count.is.too.large = { $code_byte_count }が大きすぎます

journal.cli.transcribe.error.writer.cancelled = 受け入れ判定前に文字起こしの反映がキャンセルされました

journal.cli.transcribe.error.writer.destination = 保存先はすでに存在します: { $path }

journal.cli.transcribe.error.writer.dtype.must.be.float32.le = { $code_dtype }は{ $code_float32_le }にしてください

journal.cli.transcribe.error.writer.duration.and.noisy.must.be.provided.together = durationとnoisyは一緒に指定してください

journal.cli.transcribe.error.writer.durations.s.count.does.not.match.shape = { $code_durations_s }の件数がshapeと一致しません

journal.cli.transcribe.error.writer.durations.s.must.be.finite.f32.values = { $code_durations_s }は有限な{ $code_f32 }値にしてください

journal.cli.transcribe.error.writer.encoder.must.be.nonempty = エンコーダーは空にできません

journal.cli.transcribe.error.writer.field.must.be.a.boolean = { $field }はブール値にしてください

journal.cli.transcribe.error.writer.field.must.be.a.finite.number = { $field }は有限な数値にしてください

journal.cli.transcribe.error.writer.field.must.be.a.string = { $field }は文字列にしてください

journal.cli.transcribe.error.writer.field.must.be.an.array = { $field }は配列にしてください

journal.cli.transcribe.error.writer.field.must.be.an.integer = { $field }は整数にしてください

journal.cli.transcribe.error.writer.field.must.be.an.unsigned.integer = { $field }は符号なし整数にしてください

journal.cli.transcribe.error.writer.header.numbers.must.be.finite = ヘッダーの数値は有限値にしてください

journal.cli.transcribe.error.writer.id.range = IDは{ $code_1_i32_max }の範囲にしてください

journal.cli.transcribe.error.writer.invalid.f32.payload.chunk = 無効な{ $code_f32 }ペイロードのチャンクです

journal.cli.transcribe.error.writer.jsonl.path.and.npz.path.must.be.sibling.files = { $code_jsonl_path }と{ $code_npz_path }は同じベース名を共有する同じ階層のファイルにしてください

journal.cli.transcribe.error.writer.missing.required.field.key = 必須フィールド{ $key }がありません

journal.cli.transcribe.error.writer.noisy.s.is.required.when.noisy.rms.is.present = { $code_noisy_rms }がある場合は{ $code_noisy_s }が必要です

journal.cli.transcribe.error.writer.npz.cancelled = キャンセルされました

journal.cli.transcribe.error.writer.npz.count = { $code_npz }のファイル数が予期したものと一致しません

journal.cli.transcribe.error.writer.npz.members = { $code_npz }のファイル構成が文字起こし付属ファイルのコントラクトと一致しません

journal.cli.transcribe.error.writer.npz.missing = { $code_npz }のファイル{ $name }がありません

journal.cli.transcribe.error.writer.npz.parent = NPZの保存先に親ディレクトリがありません

journal.cli.transcribe.error.writer.npz.readback = { $code_npz }のファイル{ $name }が書き戻し後の読み取りで一致しませんでした

journal.cli.transcribe.error.writer.output.path.has.no.parent = 出力パスに親ディレクトリがありません

journal.cli.transcribe.error.writer.output.paths.must.be.nonempty = 出力パスは空にできません

journal.cli.transcribe.error.writer.payload.finite = 埋め込みベクトルのペイロードの行{ $row }、列{ $column }に有限でない値があります

journal.cli.transcribe.error.writer.payload.format.must.be.raw.f32le.row.major.v1 = { $code_payload_format }は{ $code_raw_f32le_row_major_v1 }にしてください

journal.cli.transcribe.error.writer.payload.size.does.not.match.byte.count = ペイロードのサイズが{ $code_byte_count }と一致しません

journal.cli.transcribe.error.writer.prior.jsonl.snapshot.is.missing = 以前のJSONLスナップショットがありません

journal.cli.transcribe.error.writer.prior.npz.snapshot.is.missing = 以前のNPZスナップショットがありません

journal.cli.transcribe.error.writer.prior.restore.refused = 以前のデータの復元が拒否されました

journal.cli.transcribe.error.writer.private.stage.is.missing = 非公開の準備用領域がありません

journal.cli.transcribe.error.writer.private.transcript.copy.did.not.match.the.staged.file = 非公開の文字起こしコピーが準備済みファイルと一致しませんでした

journal.cli.transcribe.error.writer.private.transcript.jsonl.is.missing = 非公開の文字起こしJSONLがありません

journal.cli.transcribe.error.writer.rounded.header.number.is.not.json.representable = 丸めたヘッダーの数値は{ $code_json }で表現できません

journal.cli.transcribe.error.writer.schema = 不明なスキーマです: { $schema }

journal.cli.transcribe.error.writer.segment.meta.must.be.an.object = { $code_segment_meta }はオブジェクトである必要があります

journal.cli.transcribe.error.writer.shape.byte.count.overflows = shapeのバイト数がオーバーフローしました

journal.cli.transcribe.error.writer.shape.must.be.row.count.width = shapeは{ $code_row_count_256 }にしてください

journal.cli.transcribe.error.writer.shape.row.count.is.too.large = shapeの行数が大きすぎます

journal.cli.transcribe.error.writer.speaker.evidence.multi.fraction.is.required.with.speaker.evidence = { $code_speaker_evidence }がある場合は{ $code_speaker_evidence_multi_fraction }が必要です

journal.cli.transcribe.error.writer.speaker.evidence.version.is.required.with.speaker.evidence = { $code_speaker_evidence }がある場合は{ $code_speaker_evidence_version }が必要です

journal.cli.transcribe.error.writer.speaker.must.be.a.string.integer.null.or.absent = speakerは文字列、整数、null、または未指定にしてください

journal.cli.transcribe.error.writer.speech.loud.windows.is.required.when.loud.windows.is = { $code_loud_windows }が正の値の場合は{ $code_speech_loud_windows }が必要です

journal.cli.transcribe.error.writer.stage.path.already.exists = 準備用パスはすでに存在します

journal.cli.transcribe.error.writer.stage.path.is.a.symlink = 準備用パスはシンボリックリンクです

journal.cli.transcribe.error.writer.stage.path.is.not.a.private.directory = 準備用パスは非公開ディレクトリではありません

journal.cli.transcribe.error.writer.stale.npz.unlink.refused = 古くなったNPZのリンク解除が拒否されました

journal.cli.transcribe.error.writer.statement = 発言{ $index }: { $detail }

journal.cli.transcribe.error.writer.statement.duplicate = 発言{ $index }がID { $id }と重複しています

journal.cli.transcribe.error.writer.statement.id.is.not.a.transcript.statement.id = 発言IDが文字起こしの発言IDではありません

journal.cli.transcribe.error.writer.statement.id.is.outside.i32 = 発言IDが{ $code_i32 }の範囲外です

journal.cli.transcribe.error.writer.statement.id.missing = 発言{ $index }にIDがありません

journal.cli.transcribe.error.writer.statement.ids.count.does.not.match.shape = { $code_statement_ids }の件数がshapeと一致しません

journal.cli.transcribe.error.writer.statement.ids.must.be.unique = 発言IDは重複しないようにしてください

journal.cli.transcribe.error.writer.statement.text.ended.before.its.trimmed.length = 発言テキストがトリム後の長さより前に終わっています

journal.cli.transcribe.error.writer.statement.text.is.not.valid.utf8 = 発言テキストが有効な{ $code_utf_8 }ではありません

journal.cli.transcribe.error.writer.text.must.be.a.nonempty.string = textは空ではない文字列にしてください

journal.cli.transcribe.error.writer.turn.audio.duration.s.must.be.non.negative = { $code_audio_duration_s }は0以上にしてください

journal.cli.transcribe.error.writer.turn.boundary.suspect.must.be.true.if.present = { $code_turn_boundary_suspect }を指定する場合はtrueにしてください

journal.cli.transcribe.error.writer.turn.expected.version.expected.got.version = 期待されるバージョンは{ $expected }ですが、取得値は{ $version }です

journal.cli.transcribe.error.writer.turn.field.is.missing = { $field }がありません

journal.cli.transcribe.error.writer.turn.field.must.be.finite = { $field }は有限値にしてください

journal.cli.transcribe.error.writer.turn.invalid = 無効な{ $code_speaker_turn_evidence }です: { $detail }

journal.cli.transcribe.error.writer.turn.range.index.end.s.end.s.exceeds.audio = 範囲{ $index }の{ $code_end_s } { $end_s }が{ $code_audio_duration_s } { $audio_duration_s }を超えています

journal.cli.transcribe.error.writer.turn.range.index.has.unexpected.keys = 範囲{ $index }に予期しないキーがあります

journal.cli.transcribe.error.writer.turn.range.index.is.an.exact.duplicate = 範囲{ $index }が完全に重複しています

journal.cli.transcribe.error.writer.turn.range.index.is.inverted.start.s.start.s = 範囲{ $index }が逆転しています: { $code_start_s } { $start_s } > { $code_end_s } { $end_s }

journal.cli.transcribe.error.writer.turn.range.index.must.be.an.object = 範囲{ $index }はオブジェクトにしてください

journal.cli.transcribe.error.writer.turn.range.index.start.s.must.be.non.negative = 範囲{ $index }の{ $code_start_s }は0以上にしてください

journal.cli.transcribe.error.writer.turn.ranges.must.be.an.array = rangesは配列にしてください

journal.cli.transcribe.error.writer.turn.ranges.must.be.sorted.range.index.is.out = rangesは並べ替えてください: 範囲{ $index }の順序が不正です

journal.cli.transcribe.error.writer.turn.speaker.turns.evidence.has.unexpected.keys = 話者の交代根拠に予期しないキーがあります

journal.cli.transcribe.error.writer.turn.speaker.turns.evidence.must.be.an.object = 話者の交代根拠はオブジェクトにしてください

journal.cli.transcribe.error.writer.turn.version.must.be.a.string = versionは文字列にしてください

journal.cli.transcribe.error.writer.zip.central.extra.at.extra.at.error = 位置{ $extra_at }のセントラル拡張フィールド: { $error }

journal.cli.transcribe.error.writer.zip.central.header.at.central.header.start.error = 位置{ $central_header_start }のセントラルヘッダー: { $error }

journal.cli.transcribe.error.writer.zip.central.name.at.name.at.error = 位置{ $name_at }のセントラル名: { $error }

journal.cli.transcribe.error.writer.zip.central.record.extends.beyond.archive = セントラルレコードがアーカイブの範囲を超えています

journal.cli.transcribe.error.writer.zip.central.signature.at.central.header.start = 位置{ $central_header_start }のセントラル署名

journal.cli.transcribe.error.writer.zip.cp437.scalar = { $code_cp437 }スカラー値

journal.cli.transcribe.error.writer.zip.flagged.name.is.not.utf8 = フラグ付きの名前が{ $code_utf_8 }ではありません

journal.cli.transcribe.error.writer.zip.local.header.at.header.start.error = 位置{ $header_start }のローカルヘッダー: { $error }

journal.cli.transcribe.error.writer.zip.local.signature.at.header.start = 位置{ $header_start }のローカル署名

journal.cli.transcribe.error.writer.zip.raw.and.exposed.central.populations.disagree = 生のセントラル項目数と読み取りで得られたセントラル項目数が一致しません

journal.cli.transcribe.error.writer.zip.raw.central.member.was.lost.from.the.zip = 生のセントラル項目がZIP索引から失われました

journal.cli.transcribe.error.writer.zip.repeated.exposed.central.coordinate = 読み取りで得られたセントラル座標が重複しています

journal.cli.transcribe.error.writer.zip.unicode.path.extra.crc.mismatch = Unicodeパス拡張フィールドのCRCが一致しません

journal.cli.transcribe.error.writer.zip.unicode.path.extra.is.not.utf8 = Unicodeパス拡張フィールドが{ $code_utf_8 }ではありません

journal.cli.transcribe.error.writer.zip.unicode.path.extra.too.small = Unicodeパス拡張フィールドが小さすぎます

journal.cli.transcribe.error.writer.zip.unproved = ZIP内のファイル{ $index }の名前が未検証です: { $detail }

journal.cli.transcribe.error.writer.zip.unreadable = ZIPアーカイブを読み取れません: { $detail }

journal.cli.transcribe.error.writer.zip.zip.member.name.collision.name = ZIP内のファイル名が競合しています: { $name }

journal.cli.transcribe.feed.failure = { $path }の話者の候補一覧への反映に失敗しました: { $detail }

journal.cli.transcribe.feed.parse = 文字起こしの解析に失敗しました: { $detail }

journal.cli.transcribe.feed.pool.lock = 話者の候補一覧のロックに失敗しました: { $detail }

journal.cli.transcribe.feed.pool.read = 話者の候補一覧の読み取りに失敗しました: { $detail }

journal.cli.transcribe.feed.pool.width = 話者の候補一覧のセントロイド幅が一致しません

journal.cli.transcribe.feed.pool.write = 話者の候補一覧の書き込みに失敗しました: { $detail }

journal.cli.transcribe.feed.read = 文字起こしの読み取りに失敗しました: { $detail }

journal.cli.transcribe.feed.unreadable = 完了した文字起こしまたは埋め込みベクトルを読み取れませんでした

journal.cli.transcribe.file.failed = { $file }: 文字起こし処理に失敗しました ({ $reason })。詳細: { $output }

journal.cli.transcribe.help = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $syntax_continuation_3 }{ $line_break }{ $line_break }差し替え可能な{ $stt }とネイティブ話者分析を使って音声ファイルを文字起こしする{ $line_break }{ $line_break }位置引数:{ $line_break }  { $input }            ジャーナルの区間ディレクトリ内の音声ファイルへのパス (例:{ $line_break }                        { $sample }){ $line_break }{ $line_break }オプション:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_12 }このヘルプを表示して終了する{ $line_break }{ $indent_2 }{ $all_option }{ $gap_17 }ジャーナル内のすべての未処理の音声区間を一括で{ $line_break }                        文字起こしする{ $line_break }{ $indent_2 }{ $redo_option }{ $gap_16 }既存の出力を上書きしてファイルを再処理する{ $line_break }{ $syntax_continuation_16 }{ $line_break }                        使用する{ $stt }エンジン (設定およびリソースに応じた{ $line_break }                        自動デフォルトを上書きする){ $line_break }{ $indent_2 }{ $verbose_option }{ $gap_9 }詳細出力を有効にする{ $line_break }{ $indent_2 }{ $debug_option }{ $gap_11 }デバッグログを有効にする

journal.cli.transcribe.installation.capability.mismatch = 世代の機能が現在のインストールと一致しません

journal.cli.transcribe.installation.coded = { $code }: { $detail }

journal.cli.transcribe.installation.fd.platform = { $fd }: 対応していないプラットフォームです

journal.cli.transcribe.installation.grant.kind = 予期しない種類の世代アクセス許可です

journal.cli.transcribe.installation.grant.required = 認証済みの世代アクセス許可がないか、重複しています

journal.cli.transcribe.installation.helper.parent = { $helper }: 現在の実行ファイルに親ディレクトリがありません

journal.cli.transcribe.installation.id.encoding = { $unicode }ではない世代IDです

journal.cli.transcribe.installation.lock.kind = 世代ロックが通常のファイルではありません

journal.cli.transcribe.installation.metadata.malformed = 世代メタデータの形式が正しくありません

journal.cli.transcribe.installation.metadata.partial = 世代メタデータが不完全です

journal.cli.transcribe.installation.metadata.required = 世代メタデータがありません

journal.cli.transcribe.installation.metadata.unverified = 世代メタデータに認証済みの起動機能がありません

journal.cli.transcribe.installation.obsolete = 使われていない{ $windows }世代記述子マーカーです

journal.cli.transcribe.installation.platform = { $code }: { $platform }/{ $architecture }

journal.cli.transcribe.installation.provenance = 世代の起動由来がこのルートと一致しません

journal.cli.transcribe.installation.stamp = { $code }: { $path }: { $error }

journal.cli.transcribe.installation.token.encoding = { $unicode }ではない世代トークンです

journal.cli.transcribe.owner.running = ジャーナルが実行中で、録音を自動で文字起こしします。代わりに「{ $import }」で録音を取り込んでください。

journal.cli.transcribe.owner.stopped = ジャーナルが実行されていません。「{ $up }」で起動してから、「{ $import }」で録音を取り込んでください。ジャーナルが文字起こしします。

journal.cli.transcribe.parakeet.not.installed = Parakeetの音声認識ファイルがこのコンピューターにありません。{ $command }でダウンロードしてから、もう一度実行してください。

journal.cli.transcribe.selection.conflict = { $all_flag }と{ $input }は同時に指定できません

journal.cli.transcribe.selection.missing = { $input }または{ $all_flag }を指定してください

journal.cli.transcribe.sound.all.windows.failed = すべてのウィンドウで音声タグ付けに失敗しました: { $detail }

journal.cli.transcribe.sound.engine.absent = cedエンジンがインストールされていません

journal.cli.transcribe.sound.failed = 音声タグ付けに失敗しました: { $error }

journal.cli.transcribe.sound.helper.executable = cedヘルパーのバイナリは実行可能ではありません: { $path }

journal.cli.transcribe.sound.helper.exit.code = cedヘルパーが終了コード{ $code }で終了しました: { $stderr }

journal.cli.transcribe.sound.helper.exit.stopped = cedヘルパーが完了前に停止されました: { $stderr }

journal.cli.transcribe.sound.helper.io = cedヘルパーのI/Oに失敗しました: { $detail }

journal.cli.transcribe.sound.helper.large = cedの応答が64 MiBを超えました

journal.cli.transcribe.sound.helper.missing = cedヘルパーのバイナリが見つかりません: { $path }

journal.cli.transcribe.sound.helper.parent = 現在の実行ファイルに親ディレクトリがありません

journal.cli.transcribe.sound.helper.response = cedヘルパーの応答が有効なJSONではありませんでした: { $detail }

journal.cli.transcribe.sound.helper.spawn = cedヘルパーを起動できませんでした: { $detail }

journal.cli.transcribe.sound.helper.timeout.seconds = cedヘルパーが{ $seconds }秒以内に終了しませんでした

journal.cli.transcribe.sound.helper.unresolved = cedヘルパーを解決できません: { $detail }

journal.cli.transcribe.sound.helper.windows = CEDにはWindowsホストの呼び出し元が必要です

journal.cli.transcribe.sound.package.platform = 対応していないCEDプラットフォームです: { $os }/{ $arch }

journal.cli.transcribe.sound.package.windows.runtime = Windows版CEDパッケージの検証にはWindowsランタイムが必要です

journal.cli.transcribe.sound.prepare = 音声タグ付けで音声を準備できませんでした: { $error }

journal.cli.transcribe.sound.probe.helper.exit.code = cedプローブヘルパーが終了コード{ $code }で終了しました: { $stderr }

journal.cli.transcribe.sound.probe.helper.exit.stopped = cedプローブヘルパーが完了前に停止されました: { $stderr }

journal.cli.transcribe.sound.probe.helper.unexpected = cedプローブヘルパーが予期しない応答を返しました: { $response }

journal.cli.transcribe.sound.probe.unexpected = cedプローブが予期しない応答を返しました: { $response }

journal.cli.transcribe.sound.schema = 音声タグ付けが予期しない応答スキーマを返しました

journal.cli.transcribe.sound.unsupported = 音声タグ付け機能はオフです: { $os }/{ $arch }ではcedアセットに対応していません

journal.cli.transcribe.sound.window.count = 音声タグ付けが予期しないウィンドウ数を返しました

journal.cli.transcribe.sound.window.ok = 音声タグ付けが{ $field }フィールドのないウィンドウを返しました

journal.cli.transcribe.sound.windows.launch = CEDヘルパーの起動に失敗しました: { $error }

journal.cli.transcribe.sound.windows.library = CEDリクエストライブラリが署名済みパッケージと一致しません

journal.cli.transcribe.sound.windows.package.bin = 実行中の実行ファイルはパッケージのbinディレクトリ内にありません

journal.cli.transcribe.sound.windows.package.member = 署名済みCEDアプリのペイロードが{ $member }を拒否しました: { $error }

journal.cli.transcribe.sound.windows.package.parent = 実行中の実行ファイルに親ディレクトリがありません

journal.cli.transcribe.sound.windows.package.root = パッケージのbinディレクトリにパッケージのルートがありません

journal.cli.transcribe.sound.windows.probe = CEDヘルパーが無効なプローブ応答を返しました

journal.cli.transcribe.sound.windows.root = { $variable }が設定されていません

journal.cli.transcribe.sound.windows.signed = Windows版CEDには署名済みパッケージのヘルパーと宣言されたコマンドが必要です

journal.cli.transcribe.stage.confidential.cap = 音声は{ $seconds }秒の長さで、送信量は{ $bytes }バイトになりますが、コンフィデンシャル処理のSTTが受け入れる上限は{ $limit }バイトです

journal.cli.transcribe.stage.confidential.verification.clear = { $path }のコンフィデンシャル処理の文字起こし検証の結果を消去できませんでした: { $error }

journal.cli.transcribe.stage.confidential.verification.record = { $path }のコンフィデンシャル処理の文字起こし検証を残せませんでした: { $error }

journal.cli.transcribe.stage.embedded.missing.draft = recognize処理に下書きスプールがありません

journal.cli.transcribe.stage.embedded.range.missing = 統合した話者交代の範囲がありません

journal.cli.transcribe.stage.embedded.scratch = 組み込みの一時ファイルを作成できませんでした: { $error }

journal.cli.transcribe.stage.output.parent = 文字起こしパスに親ディレクトリがありません

journal.cli.transcribe.stage.owner.deleted.unrecorded = 声のみの元のファイルは削除されましたが、削除イベントは残されませんでした

journal.cli.transcribe.stage.owner.helper.outdated = 話者分析ヘルパーは、重なりの範囲や話者交代に対応していない古いバージョンです

journal.cli.transcribe.stage.owner.not.deleted = 声のみの元のファイルは今回は削除されませんでした: { $outcome }

journal.cli.transcribe.stage.owner.save.or.disable = 話者ページで声を保存するか、{ $setting }をオフにしてください

journal.cli.transcribe.stage.owner.save.to.finish = この絞り込み済みの録音を完了するには、話者ページで声を保存してください

journal.cli.transcribe.summary = 処理済み{ $processed }件、スキップ{ $skipped }件 (文字起こし済み)

journal.cli.transcribe.summary.deferred = 処理済み{ $processed }件、スキップ{ $skipped }件 (文字起こし済み)、延期{ $deferred }件 (プロバイダーの準備ができていないため、再試行します)

journal.cli.transcribe.summary.deferred.failed = 処理済み{ $processed }件、スキップ{ $skipped }件 (文字起こし済み)、延期{ $deferred }件 (プロバイダーの準備ができていないため、再試行します)、失敗{ $failed }件

journal.cli.transcribe.summary.failed = 処理済み{ $processed }件、スキップ{ $skipped }件 (文字起こし済み)、失敗{ $failed }件

journal.cli.transcribe.usage.error = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $syntax_continuation_3 }{ $line_break }{ $command }: エラー: { $message }

journal.cli.journal.help.overview.v3 = { $invocation } - このコンピューター上のジャーナル{ $line_break }{ $line_break }usage: { $syntax }{ $line_break }{ $line_break }よく使うコマンド:{ $line_break }{ $common }{ $line_break }{ $line_break }ローカルとメンテナンスのコマンド:{ $line_break }{ $local }{ $line_break }{ $line_break }サービスとパイプラインのコマンド:{ $line_break }{ $processes }{ $line_break }{ $line_break }オプション:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_4 }このヘルプを表示{ $line_break }{ $indent_2 }{ $version_option }{ $gap_1 }バージョンを表示{ $line_break }{ $indent_2 }{ $verbose_option }{ $gap_1 }詳細出力をオンにする

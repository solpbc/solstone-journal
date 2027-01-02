journal.cli.doctor.backlog.backfill.consolidation.failed = 過去の履歴のエンティティ更新に失敗しました: { $error }

journal.cli.doctor.backlog.backfill.consolidation.fix = 上のエラーの原因を修正し、{ $path }が存在する場合は削除してから、ジャーナルを再起動してもう一度お試しください

journal.cli.doctor.backlog.backfill.consolidation.unreadable = 過去の履歴のエンティティ更新ステータスを読み取れませんでした: { $error }

journal.cli.doctor.backlog.band = { $recording_count ->
   *[other] 区分{ $band }: 区間{ $recordings }個が準備済み / 残り{ $recordings_left }個、{ $outputs }件の{ $output_count ->
       *[other] 1日単位の出力
    }が準備済み / 残り{ $outputs_left }件、{ $activity_count ->
       *[other] アクティビティ
    }残り{ $activities }件、所有者の{ $request_count ->
       *[other] 依頼
    }{ $requests }件、許可待ち{ $permission }件、前提条件待ち{ $prerequisites }件
}

journal.cli.doctor.backlog.caught = 最新です

journal.cli.doctor.backlog.caught.capped = { $day_count ->
   *[other] 最新です; { $days }日分が完了しました ({ $unit_count ->
       *[other] 上限に達した1日単位の処理
    }あり)
}

journal.cli.doctor.backlog.change.recorded = { $name }は{ $location }についての変更を残しています; その日を再処理する前に、残っている変更を解決してください

journal.cli.doctor.backlog.change.started = { $name }は{ $location }についての変更を開始した可能性がありますが、完了が確認されていません; 再処理する前に、進行中の変更を解決してください

journal.cli.doctor.backlog.checked = 最近の処理を確認しました

journal.cli.doctor.backlog.checked.capped = { $day_count ->
   *[other] 最近の処理を確認しました; { $days }日分が完了しました ({ $unit_count ->
       *[other] 上限に達した1日単位の処理
    }あり)
}

journal.cli.doctor.backlog.deferred = { $name }は{ $location }の処理中に停止しました; ローカルの日付が変わったあとの実行で再試行できます

journal.cli.doctor.backlog.deferred.reason = { $name }は{ $location }の処理中に停止しました (理由: { $reason }); ローカルの日付が変わったあとの実行で再試行できます

journal.cli.doctor.backlog.eligible = { $name }は{ $location }の処理中に停止しました; 次回の対象となる実行で再試行できます

journal.cli.doctor.backlog.eligible.reason = { $name }は{ $location }の処理中に停止しました (理由: { $reason }); 次回の対象となる実行で再試行できます

journal.cli.doctor.backlog.empty.date = なし

journal.cli.doctor.backlog.exhausted = { $name }は自動再試行のあと、{ $location }の処理中に停止しました; { $command }を実行してください

journal.cli.doctor.backlog.exhausted.reason = { $name }は自動再試行のあと、{ $location }の処理中に停止しました (理由: { $reason }); { $command }を実行してください

journal.cli.doctor.backlog.hold.retry = { $day }: { $reason } ({ $unit }を再試行)

journal.cli.doctor.backlog.inventory.partial.current = { $quantity ->
   *[other] { $total }日中{ $inspected }日を検査済み ({ $oldest }～{ $newest }、{ $as_of }時点); { $bands }; 検査は未完了; 別に取り分けたもの: { $holds }
}

journal.cli.doctor.backlog.inventory.partial.current.clear = { $quantity ->
   *[other] { $total }日中{ $inspected }日を検査済み ({ $oldest }～{ $newest }、{ $as_of }時点); { $bands }; 検査は未完了
}

journal.cli.doctor.backlog.inventory.partial.last = { $quantity ->
   *[other] { $total }日中{ $inspected }日を検査済み ({ $oldest }～{ $newest }、{ $as_of }時点); { $bands }; 検査は未完了; 前回までにわかっている進行状況; 別に取り分けたもの: { $holds }
}

journal.cli.doctor.backlog.inventory.partial.last.clear = { $quantity ->
   *[other] { $total }日中{ $inspected }日を検査済み ({ $oldest }～{ $newest }、{ $as_of }時点); { $bands }; 検査は未完了; 前回までにわかっている進行状況
}

journal.cli.doctor.backlog.inventory.whole.current = { $quantity ->
   *[other] { $total }日中{ $inspected }日を検査済み ({ $oldest }～{ $newest }、{ $as_of }時点); { $bands }; ジャーナル全体の検査; 別に取り分けたもの: { $holds }
}

journal.cli.doctor.backlog.inventory.whole.current.clear = { $quantity ->
   *[other] { $total }日中{ $inspected }日を検査済み ({ $oldest }～{ $newest }、{ $as_of }時点); { $bands }; ジャーナル全体の検査
}

journal.cli.doctor.backlog.inventory.whole.last = { $quantity ->
   *[other] { $total }日中{ $inspected }日を検査済み ({ $oldest }～{ $newest }、{ $as_of }時点); { $bands }; ジャーナル全体の検査; 前回までにわかっている進行状況; 別に取り分けたもの: { $holds }
}

journal.cli.doctor.backlog.inventory.whole.last.clear = { $quantity ->
   *[other] { $total }日中{ $inspected }日を検査済み ({ $oldest }～{ $newest }、{ $as_of }時点); { $bands }; ジャーナル全体の検査; 前回までにわかっている進行状況
}

journal.cli.doctor.backlog.pending = 保留中: { $days }

journal.cli.doctor.backlog.pending.counts = { $pending_count ->
   *[other] { $pending }日分が保留中、{ $stuck }{ $stuck_count ->
       *[other] 日分
    }が止まっています
}

journal.cli.doctor.backlog.pending.oldest = { $pending_count ->
   *[other] { $pending }日分が保留中、{ $stuck }{ $stuck_count ->
       *[other] 日分
    }が止まっています; 最も古い未処理の日付: { $day }
}

journal.cli.doctor.backlog.resolve = { $name }は{ $location }の処理中に停止しました; 過去の日を再処理する前に競合を解決してください

journal.cli.doctor.backlog.resolve.reason = { $name }は{ $location }の処理中に停止しました (理由: { $reason }); 過去の日を再処理する前に競合を解決してください

journal.cli.doctor.backlog.retry = { $name }は{ $location }の処理中に停止しました; { $command }を実行してください

journal.cli.doctor.backlog.retry.reason = { $name }は{ $location }の処理中に停止しました (理由: { $reason }); { $command }を実行してください

journal.cli.doctor.backlog.review.started = { $name }は{ $location }について、エンティティの確認による変更を開始した可能性がありますが、完了が確認されていません; 再処理する前に、進行中の変更を解決してください

journal.cli.doctor.backlog.stuck = 止まっています: { $days }

journal.cli.doctor.backlog.unfinished = { $activity_count ->
   *[other] 完了した{ $days }{ $day_count ->
       *[other] 日分
    }でアクティビティ{ $activities }件の処理を完了できませんでした
}

journal.cli.doctor.backlog.unknown = 不明: { $days }

journal.cli.doctor.backlog.unknown.count = { $quantity ->
   *[other] 完全には判定できませんでした; { $days }日分が不明
}

journal.cli.doctor.backup.association = { $association ->
    [unbound] セットアップの関連付けは不明; 履歴のみ
    [unknown] 現在のセットアップの関連付けは利用できません
    [superseded] 置き換え済みのセットアップ; 履歴のみ
    [current] 選択したセットアップと一致しています
   *[invalid] 保存されているセットアップの関連付けは利用できません
}

journal.cli.doctor.backup.attempt.incomplete = { $outcome ->
    [success] バックアップはオン; 最新の試行 ({ $date }): コピー完了; 一部のファイルはコピーされませんでした; { $history }; { $association }
    [incomplete] バックアップはオン; 最新の試行 ({ $date }): コピー未完了; 一部のファイルはコピーされませんでした; { $history }; { $association }
   *[failed] バックアップはオン; 最新の試行 ({ $date }): 失敗; 一部のファイルはコピーされませんでした; { $history }; { $association }
}

journal.cli.doctor.backup.attempt.locked = { $outcome ->
    [success] バックアップはオン; 最新の試行 ({ $date }): コピー完了; リポジトリがロックされていました; { $history }; { $association }
    [incomplete] バックアップはオン; 最新の試行 ({ $date }): コピー未完了; リポジトリがロックされていました; { $history }; { $association }
   *[failed] バックアップはオン; 最新の試行 ({ $date }): 失敗; リポジトリがロックされていました; { $history }; { $association }
}

journal.cli.doctor.backup.attempt.ordinary = { $outcome ->
    [success] バックアップはオン; 最新の試行 ({ $date }): コピー完了; { $history }; { $association }
    [incomplete] バックアップはオン; 最新の試行 ({ $date }): コピー未完了; { $history }; { $association }
   *[failed] バックアップはオン; 最新の試行 ({ $date }): 失敗; { $history }; { $association }
}

journal.cli.doctor.backup.attempt.refused = { $outcome ->
    [success] バックアップはオン; 最新の試行 ({ $date }): コピー完了; バックアップキーが拒否されました; { $history }; { $association }
    [incomplete] バックアップはオン; 最新の試行 ({ $date }): コピー未完了; バックアップキーが拒否されました; { $history }; { $association }
   *[failed] バックアップはオン; 最新の試行 ({ $date }): 失敗; バックアップキーが拒否されました; { $history }; { $association }
}

journal.cli.doctor.backup.attempt.timeout = { $outcome ->
    [success] バックアップはオン; 最新の試行 ({ $date }): コピー完了; タイムアウトしました; { $history }; { $association }
    [incomplete] バックアップはオン; 最新の試行 ({ $date }): コピー未完了; タイムアウトしました; { $history }; { $association }
   *[failed] バックアップはオン; 最新の試行 ({ $date }): 失敗; タイムアウトしました; { $history }; { $association }
}

journal.cli.doctor.backup.attempt.unknown = { $outcome ->
    [success] バックアップはオン; 最新の試行 ({ $date }): コピー完了; 原因不明; { $history }; { $association }
    [incomplete] バックアップはオン; 最新の試行 ({ $date }): コピー未完了; 原因不明; { $history }; { $association }
   *[failed] バックアップはオン; 最新の試行 ({ $date }): 失敗; 原因不明; { $history }; { $association }
}

journal.cli.doctor.backup.check.failed = { $found ->
    [damage] バックアップはオン; 最新の抜き取りチェック ({ $date }): 失敗; 破損が見つかりました
    [refused] バックアップはオン; 最新の抜き取りチェック ({ $date }): 失敗; バックアップキーが拒否されました
    [missing] バックアップはオン; 最新の抜き取りチェック ({ $date }): 失敗; 保存先にバックアップがありません
   *[unrecorded] バックアップはオン; 最新の抜き取りチェック ({ $date }): 失敗
}

journal.cli.doctor.backup.check.failed.elsewhere = { $found ->
    [damage] バックアップはオン; 最新の抜き取りチェック ({ $date }): 失敗; 破損が見つかりました; 置き換え済みのセットアップ (バックアップへ移動したメディアの唯一のコピーがあった可能性があります)
    [refused] バックアップはオン; 最新の抜き取りチェック ({ $date }): 失敗; バックアップキーが拒否されました; 置き換え済みのセットアップ (バックアップへ移動したメディアの唯一のコピーがあった可能性があります)
   *[missing] バックアップはオン; 最新の抜き取りチェック ({ $date }): 失敗; 保存先にバックアップがありません; 置き換え済みのセットアップ (バックアップへ移動したメディアの唯一のコピーがあった可能性があります)
}

journal.cli.doctor.backup.date.unknown = 日付不明

journal.cli.doctor.backup.history.incomplete.dated = { $quantity ->
   *[other] 最後に成功したコピー (履歴): スナップショット{ $snapshot } ({ $date }、経過時間{ $seconds }秒); コピー未完了、一部のファイルはコピーされませんでした; 現在のデータのカバー範囲と検証状況は不明
}

journal.cli.doctor.backup.history.incomplete.undated = 最後に成功したコピー (履歴): スナップショット{ $snapshot } ({ $date }、経過時間不明); コピー未完了、一部のファイルはコピーされませんでした; 現在のデータのカバー範囲と検証状況は不明

journal.cli.doctor.backup.history.success.dated = { $quantity ->
   *[other] 最後に成功したコピー (履歴): スナップショット{ $snapshot } ({ $date }、経過時間{ $seconds }秒); 現在のデータのカバー範囲と検証状況は不明
}

journal.cli.doctor.backup.history.success.undated = 最後に成功したコピー (履歴): スナップショット{ $snapshot } ({ $date }、経過時間不明); 現在のデータのカバー範囲と検証状況は不明

journal.cli.doctor.backup.history.unknown = 最後に成功したコピーは不明

journal.cli.doctor.backup.invalid.history = バックアップはオン; 保存されているステータスを確認できません; { $history }

journal.cli.doctor.backup.paused.history = バックアップは所有者が一時停止中 ({ $date }から); { $history }

journal.cli.doctor.backup.see.status = エラーを確認するには`{ $command_status }`を実行してください

journal.cli.doctor.backup.snapshot.unknown = 不明

journal.cli.doctor.backup.status.invalid.pause = バックアップのステータスを確認できません: 一時停止の設定が無効です

journal.cli.doctor.backup.status.invalid.settings = バックアップのステータスを確認できません: バックアップの設定が無効です

journal.cli.doctor.backup.status.invalid.switch = バックアップのステータスを確認できません: オン/オフの設定が無効です

journal.cli.doctor.backup.status.no.attempt = バックアップはオン; 試行の履歴はありません

journal.cli.doctor.backup.status.off = バックアップはオフ

journal.cli.doctor.backup.status.taken.over = バックアップはオフ; ジャーナルの別のコピーが暗号化バックアップを引き継ぎました

journal.cli.doctor.backup.status.unavailable.journal = バックアップのステータスを確認できません: ジャーナルを読み取れません

journal.cli.doctor.backup.status.unavailable.settings = バックアップのステータスを確認できません: 設定を読み取れません

journal.cli.doctor.backup.status.unconfigured = バックアップは未設定

journal.cli.doctor.brain.age.unknown = 不明

journal.cli.doctor.brain.no.component = なし

journal.cli.doctor.brain.report = { $headline }; { $state_key }={ $state }; { $reason_key }={ $reason }; { $component_key }={ $component }; { $age_key }={ $age }

journal.cli.doctor.brain.unknown = 不明: 頭脳の状態を確認できません

journal.cli.doctor.brain.unknown.reason = 不明: { $reason }

journal.cli.doctor.capture.health.active = { $rollup }; ジャーナルにデータを追加したすべてのデバイスの{ $brand }アプリは最新です

journal.cli.doctor.capture.health.data.unavailable = { $rollup }; デバイスのアクティビティは利用できません

journal.cli.doctor.capture.health.inspect = 各デバイスを調べるには{ $health_path }を開いてください

journal.cli.doctor.capture.health.no.senders = { $rollup }; { $brand }アプリはまだジャーナルに何も追加していません

journal.cli.doctor.capture.health.quiet = { $rollup }; 拒否されたアップロードはありません; 最後の受け渡し日時はデバイスページで確認してください

journal.cli.doctor.capture.health.registry.unavailable = { $rollup }; デバイス一覧は利用できません

journal.cli.doctor.capture.recent = { $client }上の{ $brand }アプリが最後にデータを追加したのは{ $hours }時間前です

journal.cli.doctor.capture.recent.sources = { $quantity ->
   *[other] { $client }上の{ $brand }アプリが最後にデータを追加したのは{ $hours }時間前です ({ $sources }は確認が必要です)
}

journal.cli.doctor.capture.rollup = { $rollup }; { $devices }

journal.cli.doctor.capture.sources = { $client }上の{ $brand }アプリで、{ $sources }の追加に問題が発生しています

journal.cli.doctor.capture.trouble = { $client }上の{ $brand }アプリで、データの追加に問題が発生しています

journal.cli.doctor.capture.trouble.sources = { $quantity ->
   *[other] { $client }上の{ $brand }アプリで、データの追加に問題が発生しています ({ $sources }は確認が必要です)
}

journal.cli.doctor.client.binding.active = 有効なクライアントのレコード={ $records }; 未紐付け=0; { $certificate_term }の紐付けが正規です

journal.cli.doctor.client.delivery.stall.activity.unavailable = デバイスのアクティビティは利用できません

journal.cli.doctor.client.delivery.stall.inspect = 拒否されたアップロードを調べるには{ $health_path }を開いてください

journal.cli.doctor.client.delivery.stall.list.unavailable = デバイス一覧は利用できません

journal.cli.doctor.client.delivery.stall.no.senders = { $brand }アプリはまだジャーナルに何も追加していません

journal.cli.doctor.client.delivery.stall.quiet = 拒否されたアップロードはありません; 最後の受け渡し日時はデバイスページで確認してください

journal.cli.doctor.client.ingest.health.healthy = 取り込み処理に失敗しているデバイスはありません

journal.cli.doctor.client.ingest.health.rejection = デバイス{ $device }が取り込み処理に失敗しています: { $reason }、{ $since }から{ $attempts }回

journal.cli.doctor.client.ingest.health.repair = デバイスをアップデートまたは再起動し、正常なアップロードで拒否が解消されたことを確認してください

journal.cli.doctor.client.transport.refusal.healthy = 過去7日間にリクエストが拒否されたデバイスはありません

journal.cli.doctor.client.transport.refusal.repair = 接続が失われたのではなく、混み合っている状態です。続く場合は報告してください

journal.cli.doctor.clients.ledger.unavailable = 承認済みクライアントの台帳は利用できません: { $reason }

journal.cli.doctor.config.dir.readable.config.unwritable = サービスの構成ディレクトリに書き込めません: { $path }

journal.cli.doctor.config.dir.readable.config.will.create = ホームディレクトリは書き込み可能です; インストール時に{ $path }を作成します

journal.cli.doctor.config.dir.readable.config.writable = ホームディレクトリとサービスの構成ディレクトリは書き込み可能です ({ $path })

journal.cli.doctor.config.dir.readable.home.missing = ホームディレクトリが存在しません: { $path }

journal.cli.doctor.config.dir.readable.home.unusable = ホームディレクトリは読み書きできません: { $path }

journal.cli.doctor.config.dir.readable.owner.unavailable = ホームディレクトリが見つかりませんでした: { $error }

journal.cli.doctor.config.dir.readable.owner.windows = WindowsのホームディレクトリはWindows上でのみ読み取れます

journal.cli.doctor.config.restore = { $config_file }を修復するか、バックアップから復元してください

journal.cli.doctor.context.failed = doctorはコンテキストを解決できませんでした: { $error }

journal.cli.doctor.default.stt.ready.backend = 構成済みのエンジンは{ $backend }です; parakeetの準備状況チェックは該当しません

journal.cli.doctor.default.stt.ready.download = { $coreml } parakeetモデルがダウンロードされていません。次のコマンドで取得してください: { $models_command }

journal.cli.doctor.default.stt.ready.other.model.ready = parakeetモデルは{ $path }で準備できています

journal.cli.doctor.default.stt.ready.unsupported = parakeetはこのプラットフォームでは対応していません

journal.cli.doctor.delivery.rejected = ジャーナルが{ $client }からのアップロードを拒否しました

journal.cli.doctor.delivery.rejected.sources = { $quantity ->
   *[other] ジャーナルが{ $client }からのアップロードを拒否しました ({ $sources }は確認が必要です)
}

journal.cli.doctor.device.day.listing.chronicle.error = デバイスのストリームは利用できません: chronicleを読み取れません: { $error }

journal.cli.doctor.device.day.listing.continuity.error = デバイスのストリームは利用できません: ストリームの連続性を読み取れません: { $error }

journal.cli.doctor.device.day.listing.continuity.malformed = デバイスのストリームは利用できません: ストリームの連続性を読み取れません: 連続性のレコードの形式が正しくないか、対応していません

journal.cli.doctor.device.day.listing.fault = 日付{ $day } ストリーム{ $stream } デバイス{ $device }: { $reason }

journal.cli.doctor.device.day.listing.readable = ジャーナルは紐付け済みのすべてのデバイスの過去{ $days }日間を読み取れます

journal.cli.doctor.device.day.listing.record.line = デバイスのストリームは利用できません: ストリームの登録簿を読み取れません: ストリームレコード{ $record }の形式が正しくありません: { $path }の{ $line }行目に不正なデータがあります

journal.cli.doctor.device.day.listing.record.malformed = デバイスのストリームは利用できません: ストリームの登録簿を読み取れません: ストリームレコード{ $record }の形式が正しくありません: { $path }に不正なデータがあります

journal.cli.doctor.device.day.listing.registry.error = デバイスのストリームは利用できません: ストリームの登録簿を読み取れません: { $error }

journal.cli.doctor.device.day.listing.repair = その日を同期するデバイスには、ジャーナルがその日を読み取れないと伝えられます; 2026-09の修正より古い{ $brand }アプリではオフラインと表示されます; 指定されたストリームディレクトリの区間とその{ $events_file }を調べてください

journal.cli.doctor.device.day.listing.streams.unbound = 紐付け済みのデバイスストリームはありません

journal.cli.doctor.device.refusal.count = { $quantity ->
   *[other] デバイス{ $device }のリクエストが拒否されました: { $reason }、{ $last_seen }までに{ $attempts }回
}

journal.cli.doctor.devices.absent = 登録済みのデバイスはありません

journal.cli.doctor.devices.more = { $devices }{ $separator }ほか{ $extra }台

journal.cli.doctor.devices.unavailable = デバイスのレコードは利用できません: { $error }

journal.cli.doctor.disk.space.layout.unsupported = 解決されたインストールルートはレイアウト形式のインストールディレクトリツリーではありません

journal.cli.doctor.disk.space.package.install = パッケージのインストールはアップデート時に元の場所のまま置き換えられるため、2つ目のコピーは不要です

journal.cli.doctor.disk.space.root.unresolved = インストールbinディレクトリからインストールルートを解決できませんでした: { $path }

journal.cli.doctor.disk.space.size.overflow = { $path }でインストールディレクトリツリーのサイズがオーバーフローしました

journal.cli.doctor.disk.space.size.unreadable = { $path }のインストールディレクトリツリーを測定できませんでした: { $error }

journal.cli.doctor.disk.space.space.available = { $path }を含むファイルシステムの空き容量は{ $free_gib } { $gib }です ({ $required_gib } { $gib }は現在のインストールの2つ目のコピーと余裕分)

journal.cli.doctor.disk.space.space.inspect = { $path }の空き容量を調べられませんでした: { $error }

journal.cli.doctor.disk.space.space.low = { $path }を含むファイルシステムの空き容量が{ $free_gib } { $gib }しかありません; { $required_gib } { $gib }が現在のインストールの2つ目のコピーと余裕分に必要です

journal.cli.doctor.disk.space.space.unreadable = { $path }で空き容量を読み取れません

journal.cli.doctor.durability.action.recovered = 操作は不要です: 復旧したレコードは元のファイルと同じ場所に残っており、ここに一覧表示されます

journal.cli.doctor.durability.action.refused = この問題が解消されるまでジャーナルは起動しません; 上の各行に、コンピューターの再起動で解消するか、サポートが必要かが示されています
journal.cli.doctor.durability.action.restored.v2 = 復元時に録音や画面収録と照合できなかったファイルを元に戻すか削除するには、ヘルプを見てください: { $support_link }


journal.cli.doctor.durability.action.unreadable = '調べられませんでした'という見出しの下にあるパスを確認してください; 復旧したレコードは元のファイルと同じ場所に残っており、ここに一覧表示されます

journal.cli.doctor.durability.admission.helper = { $finding ->
    [exited] 世代{ $generation } 受け入れ判定{ $admission }: ヘルパー{ $identity }、終了済み
    [escalated] 世代{ $generation } 受け入れ判定{ $admission }: ヘルパー{ $identity }、停止済み (escalated: true)
    [retired] 世代{ $generation } 受け入れ判定{ $admission }: ヘルパー{ $identity }、停止済み
    [unacknowledged] 世代{ $generation } 受け入れ判定{ $admission }: ヘルパー{ $identity }、未応答
    [spawn] 世代{ $generation } 受け入れ判定{ $admission }: ヘルパー{ $identity }、起動失敗
    [unidentified] 世代{ $generation } 受け入れ判定{ $admission }: ヘルパー{ $identity }、特定不可
    [rejected] 世代{ $generation } 受け入れ判定{ $admission }: ヘルパー{ $identity }、拒否・回収済み
   *[reused] 世代{ $generation } 受け入れ判定{ $admission }: ヘルパー{ $identity }、別のユーザーがPIDを再利用済み
}

journal.cli.doctor.durability.admission.service = { $finding ->
    [exited] 世代{ $generation } 受け入れ判定{ $admission }: サービス{ $identity }、終了済み
    [escalated] 世代{ $generation } 受け入れ判定{ $admission }: サービス{ $identity }、停止済み (escalated: true)
    [retired] 世代{ $generation } 受け入れ判定{ $admission }: サービス{ $identity }、停止済み
    [unacknowledged] 世代{ $generation } 受け入れ判定{ $admission }: サービス{ $identity }、未応答
    [spawn] 世代{ $generation } 受け入れ判定{ $admission }: サービス{ $identity }、起動失敗
    [unidentified] 世代{ $generation } 受け入れ判定{ $admission }: サービス{ $identity }、特定不可
    [rejected] 世代{ $generation } 受け入れ判定{ $admission }: サービス{ $identity }、拒否・回収済み
   *[reused] 世代{ $generation } 受け入れ判定{ $admission }: サービス{ $identity }、別のユーザーがPIDを再利用済み
}

journal.cli.doctor.durability.clean = 報告する復旧履歴はありません

journal.cli.doctor.durability.clean.outstanding = { $quantity ->
   *[other] 報告する復旧履歴はありません; 最新の実行 (世代{ $generation })に未処理の起動が{ $launches }件残っています
}

journal.cli.doctor.durability.closed = { $quantity ->
   *[other] 世代{ $generation }は世代{ $successor }になった起動 ({ $time })によって閉じられました: 受け入れ判定{ $total }件、すでに終了済み{ $exited }件、ジャーナルが停止{ $retired }件、受け入れられなかったもの{ $never }件
}

journal.cli.doctor.durability.closed.restarted = { $quantity ->
   *[other] 世代{ $generation }は世代{ $successor }になった起動 ({ $time })によって閉じられました: 受け入れ判定{ $total }件、すでに終了済み{ $exited }件、ジャーナルが停止{ $retired }件、受け入れられなかったもの{ $never }件; その間にコンピューターが再起動されました
}

journal.cli.doctor.durability.heading.aside = 別に取り分けた内部ファイル ({ $count }個):

journal.cli.doctor.durability.heading.closed = あとの起動によって閉じられた実行 ({ $count }件):

journal.cli.doctor.durability.heading.refused = 拒否された起動 ({ $count }件):

journal.cli.doctor.durability.heading.restored = 復元時に録音や画面収録と照合できなかったファイル ({ $count }個):

journal.cli.doctor.durability.heading.unreadable = 調べられませんでした ({ $count }件):

journal.cli.doctor.durability.heading.unresolved = 正常に停止しなかった実行 ({ $count }件):

journal.cli.doctor.durability.more = ... ほか{ $count }件

journal.cli.doctor.durability.outstanding = { $quantity ->
   *[other] 最新の実行 (世代{ $generation })に未処理の起動が{ $launches }件残っています
}

journal.cli.doctor.durability.refusal.restart = 世代{ $generation }: 停止処理で起動されたプロセスの記録が失われているため、ジャーナルは起動しません; コンピューターを再起動すると解消します

journal.cli.doctor.durability.refusal.support = 世代{ $generation }: 停止処理で起動されたプロセスの記録が失われているため、ジャーナルは起動しません; 自動では解消しないため、サポートの対応が必要です

journal.cli.doctor.durability.unresolved = 世代{ $generation }: { $reason }

journal.cli.doctor.executable.directory = 実行ファイルのディレクトリを特定できませんでした: { $path }

journal.cli.doctor.execution.error = チェックの実行に失敗しました: { $kind }

journal.cli.doctor.execution.error.detail = チェックの実行に失敗しました: { $kind }: { $error }

journal.cli.doctor.facet.fix = { $unrouted_quantity ->
   *[other] 該当する区間はアクティビティ一覧から抜けています。`{ $doctor_command }`で分野の宣言を、`{ $logs_command }`で最近のsenseの実行を確認してください
}

journal.cli.doctor.facet.no.active = 最近の日にアクティブな区間はありません

journal.cli.doctor.facet.routed = { $active_quantity ->
   *[other] { $since }以降のアクティブな区間{ $active }個中{ $routed }個が分野に分類済み
}

journal.cli.doctor.facet.unrouted = { $active_quantity ->
   *[other] { $since }以降のアクティブな区間{ $active }個中{ $unrouted }個が{ $unrouted_quantity ->
       *[other] どの分野にも分類されていません
    }
}

journal.cli.doctor.help = usage: { $syntax }{ $line_break }{ $line_break }{ $brand }の診断を実行します。{ $line_break }{ $line_break }オプション:{ $line_break }{ $indent }{ $help_option }{ $help_gap }このヘルプを表示して終了する{ $line_break }{ $indent }{ $verbose_option }{ $verbose_gap }すべてのチェック結果を表示する{ $line_break }{ $indent }{ $json_option }{ $json_gap }テキストの代わりにJSONを出力する{ $line_break }{ $indent }{ $jsonl_option }{ $jsonl_gap }テキストの代わりに1行1JSONのイベントを出力する{ $line_break }{ $indent }{ $port_option }{ $port_gap }接続テストするポート (デフォルト: { $port }){ $line_break }{ $indent }{ $readiness_option }{ $readiness_gap }セットアップ準備状況チェックを実行する{ $line_break }{ $line_break }'{ $command }'が利用できない場合は、このGitのチェックアウトからネイティブのdoctorをビルドしてください:{ $line_break }{ $build_command }

journal.cli.doctor.holds.partition = 保留中のパーティション{ $partition }

journal.cli.doctor.holds.partition.stopped = ジャーナルが停止したときパーティション{ $partition }は実行中でした; ジャーナルは次回の起動時、そのプロセスがなくなるまでこのパーティションを保留にします

journal.cli.doctor.holds.record.empty = レコードファイルが空です

journal.cli.doctor.holds.record.filename = スコープディレクトリ内のパーティションファイル名が無効です; ジャーナルは引き続きタスクレコードとして読み取ります

journal.cli.doctor.holds.record.invalid = レコードを解析できません: { $error }

journal.cli.doctor.holds.record.stray = スコープディレクトリ内にレコード以外の項目があります

journal.cli.doctor.holds.record.unreadable = レコードを読み取れません: { $error }

journal.cli.doctor.holds.remove = { $path }を削除してください: 何も保留していません

journal.cli.doctor.holds.scope.unknown = 認識できないスコープディレクトリの形式です; ジャーナルは中に残っているタスクを引き続き保留にします

journal.cli.doctor.holds.scope.unreadable = スコープディレクトリを一覧表示できません: { $error }

journal.cli.doctor.holds.stray = タスクキューの実行中パスにディレクトリ以外の余分な項目があります

journal.cli.doctor.holds.unreadable = 実行中の保留ディレクトリを一覧表示できません: { $error }

journal.cli.doctor.index.fix.checking = 検索自体がこれを確認しており、破損が確認された場合は再構築します; 詳細は{ $command }を実行してください

journal.cli.doctor.index.fix.deletions = 検索は索引からのこれらの除外を再試行し続けます; 詳細は{ $command }を実行してください

journal.cli.doctor.index.fix.errors = { $command }を実行してエラーを確認してください

journal.cli.doctor.index.fix.failed.files = 検索は毎日のチェックでこれらの更新を再試行します; 詳細は{ $command }を実行してください

journal.cli.doctor.index.fix.failed.work = 検索は1時間ごとにこの処理を再試行します; 詳細は{ $command }を実行してください

journal.cli.doctor.index.fix.full = { $command }を実行してください

journal.cli.doctor.index.fix.rebuild = 破損が確認されると、検索はジャーナルから検索の索引を再構築します; 続く場合は{ $command }を実行してください

journal.cli.doctor.index.fix.reset = { $command }を実行してください

journal.cli.doctor.index.fix.upgrade = { $brand }を最新バージョンにアップデートしてください

journal.cli.doctor.index.fix.warnings = { $command }を実行して警告を確認してください

journal.cli.doctor.journal.absent = ローカルのジャーナルがありません

journal.cli.doctor.journal.caught.up.backlog.unavailable = 完全には判定できませんでした; バックログの読み取りに失敗しました: { $error }

journal.cli.doctor.journal.caught.up.chronicle.entry.unavailable = 完全には判定できませんでした; chronicleの項目の読み取りに失敗しました: { $error }

journal.cli.doctor.journal.caught.up.chronicle.unavailable = 完全には判定できませんでした; chronicleの読み取りに失敗しました: { $error }

journal.cli.doctor.journal.caught.up.configs.unavailable = 完全には判定できませんでした; 日次の構成の読み取りに失敗しました: { $error }

journal.cli.doctor.journal.caught.up.coverage.unavailable = { $day }の1日単位の処理のカバー範囲を判定できませんでした: { $error }

journal.cli.doctor.journal.caught.up.definitions.unavailable = 完全には判定できませんでした; 日次の処理定義が見つかりませんでした: { $error }

journal.cli.doctor.journal.caught.up.facets.day.unavailable = 完全には判定できませんでした; { $day }のアクティブな分野を確認できませんでした: { $error }

journal.cli.doctor.journal.caught.up.facets.unavailable = 完全には判定できませんでした; 分野の読み取りに失敗しました: { $error }

journal.cli.doctor.journal.caught.up.inspect = 待機中の処理や費用の確認を見るには状態ページを開いてください; 過去の日を再処理すると、今日の次に優先されます

journal.cli.doctor.journal.caught.up.inventory.fix = 待機中の処理と次の手順を見るには状態ページを開いてください

journal.cli.doctor.journal.caught.up.inventory.unavailable = ジャーナル全体の検査は利用できません: { $error }

journal.cli.doctor.journal.caught.up.inventory.waiting = ジャーナル全体の検査の報告はまだありません

journal.cli.doctor.journal.caught.up.outside.backlog = { $day }に最近のバックログ外の1日単位の処理があります

journal.cli.doctor.journal.caught.up.repair = { $doctor_command }を再実行してください; 続く場合はジャーナルのログを確認してください

journal.cli.doctor.journal.caught.up.unit.identity = 日付{ $day }の1日単位のファイル{ $file_name }を読み取れませんでした: レコードの識別子がパスと一致しません

journal.cli.doctor.journal.caught.up.unit.invalid = 完全には判定できませんでした; 日付{ $day }の1日単位のファイル{ $file_name }の形式が正しくありません: { $source }

journal.cli.doctor.journal.caught.up.unit.unreadable = 完全には判定できませんでした; 日付{ $day }の1日単位のファイル{ $file_name }を読み取れません: { $source }

journal.cli.doctor.journal.caught.up.unit.version = 日付{ $day }の1日単位のファイル{ $file_name }を読み取れませんでした: 対応していないレコードバージョン{ $version }

journal.cli.doctor.journal.caught.up.units.entry.unavailable = 完全には判定できませんでした; { $day }の1日単位の項目の読み取りに失敗しました: { $error }

journal.cli.doctor.journal.caught.up.units.unavailable = 完全には判定できませんでした; { $day }のdaily-unitsディレクトリの読み取りに失敗しました: { $error }

journal.cli.doctor.journal.dir.writable.move = { $path }を移動または削除してから、再実行してください

journal.cli.doctor.journal.disk.space.available = ジャーナルがある場所の空き容量は{ $free }です ({ $path }; { $floor }未満で警告)

journal.cli.doctor.journal.disk.space.low = ジャーナルがある場所の空き容量が{ $free }しかありません ({ $path }; { $used }%使用済み; { $floor }未満で警告)

journal.cli.doctor.journal.disk.space.low.fix = ジャーナルがあるドライブの空き容量を増やしてください

journal.cli.doctor.journal.disk.space.unknown = ジャーナルがある場所の空き容量を確認できませんでした ({ $path })

journal.cli.doctor.journal.disk.space.unknown.error = ジャーナルがある場所の空き容量を確認できませんでした ({ $path }): { $error }

journal.cli.doctor.journal.disk.space.unknown.fix = { $path }にアクセスできることを確認し、そのドライブの空き容量を直接確認してください

journal.cli.doctor.journal.dir.writable.not.directory = ジャーナルのパスは存在しますが、ディレクトリではありません: { $path }

journal.cli.doctor.journal.dir.writable.parent.unwritable = ジャーナルのディレクトリがありません; 最も近い上位のディレクトリに書き込めません: { $path }

journal.cli.doctor.journal.dir.writable.parent.writable = ジャーナルのディレクトリがありません; 親ディレクトリ{ $path }は書き込み可能です

journal.cli.doctor.journal.dir.writable.unwritable = ジャーナルのディレクトリに書き込めません: { $path }

journal.cli.doctor.journal.dir.writable.writable = ジャーナルのディレクトリは書き込み可能です: { $path }

journal.cli.doctor.journal.sources.readable.healthy = 最後のスキャンで読み取れない日は見つかりませんでした

journal.cli.doctor.journal.sources.readable.inspect.folders = 上で示された日付のフォルダを確認してください。名前が実際の日付になっていないフォルダは、ジャーナルでは日として処理できません

journal.cli.doctor.journal.sources.readable.repair.files = 上で示されたファイルを修復してから、一覧にある日のうち、すでに終わった各日に対して{ $reprocess_command }を実行してください

journal.cli.doctor.journal.sources.readable.reprocess = 一覧にある日のうち、すでに終わった各日に対して{ $reprocess_command }を実行してください

journal.cli.doctor.journal.sources.readable.stats.invalid = 確認できませんでした: 統計を読み取れません

journal.cli.doctor.journal.sources.readable.stats.missing = 確認できませんでした: 読み取れる統計がありません

journal.cli.doctor.journal.sources.readable.stats.predates = 確認できませんでした: 統計はこのバージョンより前のものです

journal.cli.doctor.launchd.stale.plist.absent = launchdのplistがありません

journal.cli.doctor.launchd.stale.plist.arguments.missing = plistに{ $plist_argument }がありません

journal.cli.doctor.launchd.stale.plist.invalid = plistを解析できませんでした: { $plist_error }: { $error }

journal.cli.doctor.launchd.stale.plist.repair.managed = { $uninstall_command }を実行してこの古くなったplistを削除してから、journalアプリを開いてください

journal.cli.doctor.launchd.stale.plist.repair.manual = { $path }を調べて、何によって作成されたか不明な場合は元の場所のままにしてください; { $uninstall_command }が削除するのは、想定された形式に一致する通常のXML plistだけです

journal.cli.doctor.launchd.stale.plist.target.exists = launchdのplistの対象が存在します ({ $path })

journal.cli.doctor.launchd.stale.plist.target.missing = plistが存在しない実行ファイルを指しています: { $path }

journal.cli.doctor.local.bin.solstone.reachable.file.invalid = { $path }はファイルではありません

journal.cli.doctor.local.bin.solstone.reachable.file.missing = { $path }が見つかりません

journal.cli.doctor.local.bin.solstone.reachable.path.absent = { $brand }は{ $path_variable }に含まれていません

journal.cli.doctor.local.bin.solstone.reachable.path.mismatch = { $path_variable }の{ $brand }は{ $resolved }に解決されます (想定: { $expected })

journal.cli.doctor.local.bin.solstone.reachable.path.ready = { $wrapper_path }は{ $path_variable }上の{ $path }にあります

journal.cli.doctor.local.bin.solstone.reachable.path.repair = { $bin_dir }を{ $path_variable }の前の方に配置するか、{ $setup_command }を実行して管理対象のラッパーの向き先を直してください

journal.cli.doctor.local.bin.solstone.reachable.symlink.ready = { $wrapper_path }は{ $path_variable }の{ $brand } ({ $path })へのシンボリックリンクです

journal.cli.doctor.local.bin.solstone.reachable.windows.path.priority = { $path_variable }で{ $install_dir }を{ $other_dir }より前に配置してください

journal.cli.doctor.local.bin.solstone.reachable.windows.ready = { $brand }は{ $path_variable }上の{ $path }にあります

journal.cli.doctor.local.bin.solstone.reachable.windows.repair = { $executable }を復元するにはジャーナルを再インストールしてください

journal.cli.doctor.local.bin.solstone.reachable.windows.terminal = 新しいターミナルのウィンドウを開いてもう一度お試しください; それでも{ $brand }が見つからない場合は、ジャーナルを再インストールしてください

journal.cli.doctor.local.bin.solstone.reachable.wrapper.install = 管理対象の{ $brand }ラッパーをインストールするには{ $setup_command }を実行してください

journal.cli.doctor.orphan.pdf.found = { $quantity ->
   *[other] 読み取れる書類の文字起こしがない元のPDFファイルが{ $count }個あります: { $paths }
}

journal.cli.doctor.orphan.segment.pdf.chronicle.unavailable = chronicleディレクトリは利用できません

journal.cli.doctor.orphan.segment.pdf.clear = すべての元のPDFファイルに読み取れる書類の文字起こしがあります

journal.cli.doctor.orphan.segment.pdf.repair = 元のPDFファイルと同じ場所に読み取れる{ $transcript_file }を追加してから、{ $doctor_command }を再実行してください

journal.cli.doctor.package.executable.parent = 実行ファイルに親ディレクトリがありません

journal.cli.doctor.package.layout = 実行ファイルのディレクトリ{ $directory }からパッケージ済みの処理モジュールルートが見つかりませんでした{ $newline }確認した上位のディレクトリ: { $ancestor }{ $newline }site-packages候補: { $site }{ $newline }チェックアウト候補 ({ $pyproject } + { $git_dir }): { $checkout }{ $newline }レイアウトの共有アンカー{ $bundle }、{ $layout }、{ $template }: { $install }{ $newline }Appleバンドル{ $journal_payload }候補: { $embedded }

journal.cli.doctor.package.missing = インストールルート{ $root }にディレクトリ{ $path }がありません

journal.cli.doctor.package.none = なし

journal.cli.doctor.package.target = { $newline }Cargoのターゲットディレクトリ{ $target }は、どのチェックアウトの中にもありません: そこでビルドしたバイナリはペイロードを見つけられないため、{ $target_env }はチェックアウト内に置いてください

journal.cli.doctor.package.unavailable = 実行ファイルのディレクトリ{ $directory }からパッケージ済みの処理モジュールルートが見つかりませんでした

journal.cli.doctor.parakeet.coreml.configured = parakeetチェックに失敗しました: インストール済みのキャッシュ{ $installed }が構成済みの{ $configured }と一致しません

journal.cli.doctor.parakeet.coreml.digest = parakeetチェックに失敗しました: { $file }のアセットのハッシュが一致しません: 想定{ $expected }、検出{ $found }

journal.cli.doctor.parakeet.coreml.failed = parakeetチェックに失敗しました: { $error }

journal.cli.doctor.parakeet.coreml.missing = parakeetチェックに失敗しました: アセットがありません: { $file }

journal.cli.doctor.parakeet.coreml.missing.error = parakeetチェックに失敗しました: アセットがありません: { $file }: { $error }

journal.cli.doctor.parakeet.coreml.sentinel = parakeetチェックに失敗しました: { $path }のセンチネルが準備できていません

journal.cli.doctor.parakeet.coreml.size = parakeetチェックに失敗しました: { $file }のアセットサイズが一致しません: 想定{ $expected }、検出{ $found }

journal.cli.doctor.parakeet.coreml.unreadable = parakeetチェックに失敗しました: { $file }の読み取りに失敗しました: { $error }

journal.cli.doctor.parakeet.cpp.executable = { $parakeet_cpp }チェックに失敗しました: { $path }の{ $name }が実行可能ではありません

journal.cli.doctor.parakeet.cpp.missing = { $parakeet_cpp }チェックに失敗しました: { $path }に{ $name }がありません

journal.cli.doctor.parakeet.cpp.model = { $parakeet_cpp }チェックに失敗しました: { $path }にモデルがありません

journal.cli.doctor.parakeet.cpp.pin = { $parakeet_cpp }のピンに{ $key }がありません

journal.cli.doctor.parakeet.cpp.platform = { $parakeet_cpp }は{ $os }/{ $arch }では対応していません

journal.cli.doctor.parakeet.cpp.stt.ready.backend.not.selected = 構成済みのエンジンは{ $backend_name }ではありません; チェックは該当しません

journal.cli.doctor.parakeet.cpp.stt.ready.binary.unavailable = { $backend_name }のバイナリを起動できません

journal.cli.doctor.parakeet.cpp.stt.ready.install = { $backend_name }は準備できていません: { $provider_command }で音声認識モデルをダウンロードするか、同梱ヘルパーがない場合はジャーナルを再インストールしてください

journal.cli.doctor.parakeet.cpp.stt.ready.online = { $backend_name }の準備完了 (ヘルパーとモデルが署名済みパッケージと一致し、ヘルパーに接続可能)

journal.cli.doctor.parakeet.cpp.stt.ready.ready = { $backend_name }の準備完了 (同梱ヘルパーあり、モデルインストール済み、ヘルパーに接続可能)

journal.cli.doctor.parakeet.cpp.stt.ready.runtime.install = { $runtime_file }を提供するシステムの{ $openmp }ランタイムをインストールしてから、{ $doctor_command }を再実行してください

journal.cli.doctor.parakeet.cpp.stt.ready.runtime.unavailable = { $backend_name }を起動できません: { $openmp }ランタイムは利用できません ({ $runtime_file })

journal.cli.doctor.parakeet.cpp.stt.ready.unsupported = { $backend_name }はlinuxとwindowsでのみ対応しています

journal.cli.doctor.parakeet.helper.missing = { $parakeet }ヘルパーに接続できません: ジャーナルは実行中ですが、ヘルパーは実行されていません

journal.cli.doctor.parakeet.helper.offline = { $parakeet }ヘルパーに接続できません: ジャーナルは実行されていません

journal.cli.doctor.parakeet.helper.phase = { $parakeet }ヘルパーに接続できません: ジャーナルは状態を{ $phase }と報告しています

journal.cli.doctor.parakeet.helper.phase.checking = { $parakeet }ヘルパーに接続できません: ジャーナルは状態を確認中と報告しています

journal.cli.doctor.parakeet.helper.start = { $parakeet }ヘルパーに接続できません; ジャーナルを起動してください: { $start_command }

journal.cli.doctor.parakeet.helper.status.unreachable = { $cause ->
    [absent] { $parakeet }ヘルパーに接続できません: 接続を待ち受けているプロセスがありません
    [unknown] { $parakeet }ヘルパーに接続できません: 接続を待ち受けているか判定できません
    [runtime] { $parakeet }ヘルパーに接続できません: 応答がありませんでした
    [timeout] { $parakeet }ヘルパーに接続できません: 応答に時間がかかりすぎました
   *[transport] { $parakeet }ヘルパーに接続できません: 接続が切断されました
}

journal.cli.doctor.parakeet.helper.unreachable = { $parakeet }ヘルパーに接続できません: { $error }

journal.cli.doctor.parakeet.not.used = このジャーナルはこのコンピューターでParakeetを使いません

journal.cli.doctor.parakeet.reinstall = ジャーナルを再インストールしてください

journal.cli.doctor.path.repair = { $path }の所有者/権限を修正してください

journal.cli.doctor.platform.unsupported = { $platform }では対応していません

journal.cli.doctor.progress.check = { $seconds }秒 { $name }を確認中

journal.cli.doctor.progress.hash = { $seconds }秒 { $member }を検証中: { $total } { $megabytes }中{ $hashed }

journal.cli.doctor.search.log.finished = 最後に完了した検索チェックを読み取れませんでした: { $error }

journal.cli.doctor.search.log.unavailable = 検索の索引のステータスを確認できません: { $error }

journal.cli.doctor.search.log.work = 検索の処理リストを読み取れませんでした: { $error }

journal.cli.doctor.sense.dispatch.capped.reason = 最後に成功したハンドラー同期以降、Senseのディスパッチエラーが99件以上あります; 最新の理由: { $reason }

journal.cli.doctor.sense.dispatch.capped.unknown = 最後に成功したハンドラー同期以降、Senseのディスパッチエラーが99件以上あります; 最新の理由は利用できません

journal.cli.doctor.sense.dispatch.clear = 最後に成功したハンドラー同期以降、Senseのディスパッチエラーはありません

journal.cli.doctor.sense.dispatch.count.invalid = Senseのステータスが不完全です: 有効な非負のディスパッチエラー件数がありません

journal.cli.doctor.sense.dispatch.count.out.of.range = Senseのステータスが不完全です: ディスパッチエラー件数が対応範囲外です

journal.cli.doctor.sense.dispatch.errors.reason = { $quantity ->
   *[other] 最後に成功したハンドラー同期以降、Senseのディスパッチエラーが{ $count }件あります; 最新の理由: { $reason }
}

journal.cli.doctor.sense.dispatch.errors.unknown = { $quantity ->
   *[other] 最後に成功したハンドラー同期以降、Senseのディスパッチエラーが{ $count }件あります; 最新の理由は利用できません
}

journal.cli.doctor.sense.dispatch.unreachable = { $cause ->
    [absent] Senseのディスパッチステータスを確認できませんでした: 接続を待ち受けているプロセスがありません
    [unknown] Senseのディスパッチステータスを確認できませんでした: 接続を待ち受けているか判定できません
    [runtime] Senseのディスパッチステータスを確認できませんでした: 応答がありませんでした
    [timeout] Senseのディスパッチステータスを確認できませんでした: 応答に時間がかかりすぎました
   *[transport] Senseのディスパッチステータスを確認できませんでした: 接続が切断されました
}

journal.cli.doctor.service.absent = ローカルのジャーナルサービスはありません

journal.cli.doctor.service.conflict.warning = ジャーナルを変更する前にmacosのスーパーバイザー競合の警告を解決してください

journal.cli.doctor.service.crash.list = 繰り返しクラッシュしています: { $services }

journal.cli.doctor.service.identity.repair = サービスを再インストールするには{ $setup_command }を実行してください

journal.cli.doctor.service.identity.repair.force = サービスを更新するには、このインストールから{ $setup_command }を実行してください

journal.cli.doctor.service.identity.target.absent = サービスユニットの形式が正しくありません: { $path }に実行ファイルの対象がありません

journal.cli.doctor.service.identity.target.current = サービスの対象は現在のインストールと一致しています: { $raw } -> { $path }

journal.cli.doctor.service.identity.target.mismatch = サービスの対象が一致しません: { $raw }は{ $resolved }に解決されます (想定: { $expected })

journal.cli.doctor.service.identity.windows.current = サービスの対象は現在のインストールと一致しています: { $command }

journal.cli.doctor.service.identity.windows.mismatch = サービスの対象が一致しません: { $mismatch }

journal.cli.doctor.service.registration.unreadable = ジャーナルのサービス登録を読み取れませんでした: { $reason }

journal.cli.doctor.service.restart.attempts = { $quantity ->
   *[other] { $name } (再起動の試行{ $attempts }回)
}

journal.cli.doctor.service.running.logs = { $logs_command }を実行してください

journal.cli.doctor.service.running.pid.invalid = プローブの子PIDがプロセスグループIDに収まりません

journal.cli.doctor.service.running.registration.no.reader = サービス登録の読み取り機能がありません

journal.cli.doctor.service.running.restart = { $restart_command }を実行してください; 続く場合は{ $logs_command }を実行してください

journal.cli.doctor.service.running.running = ジャーナルサービスは実行中です

journal.cli.doctor.service.running.start = { $start_command }を実行してください

journal.cli.doctor.service.running.stopped = サービスはインストールされていますが実行されていません

journal.cli.doctor.service.running.unit.failed = ジャーナルサービスユニットは失敗状態です

journal.cli.doctor.service.running.unreachable = { $cause ->
    [absent] ステータスを取得できませんでした: 接続を待ち受けているプロセスがありません
    [unknown] ステータスを取得できませんでした: 接続を待ち受けているか判定できません
    [runtime] ステータスを取得できませんでした: 応答がありませんでした
    [timeout] ステータスを取得できませんでした: 応答に時間がかかりすぎました
   *[transport] ステータスを取得できませんでした: 接続が切断されました
}

journal.cli.doctor.skill.state.checkout.required = ルーターskillの状態はGitのチェックアウトからのみ利用できます

journal.cli.doctor.skill.state.directories.missing = ルーターskillのディレクトリは利用できません

journal.cli.doctor.skill.state.install = { $skills_command }を実行してください

journal.cli.doctor.skill.state.link.foreign = { $path }の{ $skill }は別の場所を指しています

journal.cli.doctor.skill.state.link.missing = { $path }に{ $skill }がありません

journal.cli.doctor.skill.state.link.stale = { $path }に古くなったルーターskillのリンクがあります

journal.cli.doctor.skill.state.links.ready = ルーターskill { $brand }、journalはインストール済みで最新です

journal.cli.doctor.source.default = デフォルト

journal.cli.doctor.sources.days.more = { $days }、ほか{ $more }日

journal.cli.doctor.sources.fold.failed = { $quantity ->
   *[other] { $count }日分の処理が終了しませんでした ({ $days })
}

journal.cli.doctor.sources.statistics.refresh = { $command }を実行してください; 続く場合はジャーナルのログを確認してください

journal.cli.doctor.sources.statistics.stale = 確認できませんでした: 統計は{ $hours }時間前のものです

journal.cli.doctor.sources.unreadable = { $quantity ->
   *[other] { $count }日分をスキャンできませんでした ({ $days })
}

journal.cli.doctor.sources.unreadable.cause = { $quantity ->
   *[other] { $count }日分をスキャンできませんでした ({ $days }): { $day }: { $cause }
}

journal.cli.doctor.sources.unreadable.undated = { $quantity ->
   *[other] { $count }日分をスキャンできませんでした ({ $days }): その日: { $cause }
}

journal.cli.doctor.speakers.installation.app = { $speakers_name }のインストールが不完全です ({ $detail })。修復方法: journalアプリを再インストールしてください。

journal.cli.doctor.speakers.installation.journal = { $speakers_name }のインストールが不完全です ({ $detail })。修復方法: ジャーナルを再インストールしてください。

journal.cli.doctor.speakers.ready = { $command }のインストールは準備完了です

journal.cli.doctor.speakers.reinstall.app = journalアプリを再インストールしてください

journal.cli.doctor.speakers.unavailable = { $command }のインストールは利用できません

journal.cli.doctor.status.error = エラー

journal.cli.doctor.status.fail = 失敗

journal.cli.doctor.status.ok = OK

journal.cli.doctor.status.skip = スキップ

journal.cli.doctor.status.warn = 警告

journal.cli.doctor.storage.inspection.log = ストレージのプライバシー: { $error }

journal.cli.doctor.storage.privacy.choice = このコンピューターのほかのアカウントが、ジャーナルを読める可能性があります。このドライブ上では、ジャーナルのフォルダを非公開にできませんでした。このままこのドライブに残すことも、フォルダを非公開にできるドライブへ移動することもできます。このドライブに残す場合は、ジャーナルの状態ページでそれを選択してください。

journal.cli.doctor.summary = { $total_quantity ->
   *[other] doctor: チェック{ $total }件、失敗{ $failed }件、{ $warning_quantity ->
       *[other] 警告
    }{ $warnings }件、スキップ{ $skipped }件、{ $error_quantity ->
       *[other] エラー
    }{ $errors }件
}

journal.cli.doctor.supervisor.conflict.clear = macOSのスーパーバイザー競合はありません (ネイティブチェック: 別のランチャーのスキャンのみ; 競合するKeepAliveランチャーは見つかりませんでした)

journal.cli.doctor.supervisor.conflict.repair = { $quantity ->
   *[other] { $app_path }を対象にする別のランチャーを削除してください: { $commands }。その後、{ $doctor_command }を再実行してください
}

journal.cli.doctor.supervisor.conflict.report = { $quantity ->
   *[other] macOSのスーパーバイザー競合: { $app_path }を対象にする別の{ $keep_alive }ランチャーが{ $count }件あります
}

journal.cli.doctor.supervisor.conflict.resolve = { $quantity ->
   *[other] 先にmacOSのスーパーバイザー競合を解決してください: { $app_path }を対象にする別のランチャーを削除してください: { $commands }。その後、{ $doctor_command }を再実行してください
}

journal.cli.doctor.supervisor.conflict.unsupported = windowsでは対応していません

journal.cli.doctor.sync.directory.required = フラットディレクトリ配下の項目がディレクトリではありません: { $path }

journal.cli.doctor.sync.entry.changed = 確認中に項目が変更されました: { $reason }

journal.cli.doctor.sync.entry.invalid = フラットディレクトリの項目{ $entry }が無効です: { $reason }

journal.cli.doctor.sync.entry.replaced = 検査中に変更されたか、なくなりました

journal.cli.doctor.sync.entry.unsafe = インストール: 確認が必要です{ $newline }安全に確認できない項目がジャーナルに含まれています。{ $newline }詳細に表示されている項目をジャーナルの`{ $sync_folder }`フォルダの外へ移動してから、もう一度お試しください。{ $newline }{ $newline }詳細:{ $newline }パス: { $path }{ $newline }種類: { $entry_type }{ $newline }理由: { $reason }

journal.cli.doctor.sync.entry.unsafe.bytes = インストール: 確認が必要です{ $newline }安全に確認できない項目がジャーナルに含まれています。{ $newline }詳細に表示されている項目をジャーナルの`{ $sync_folder }`フォルダの外へ移動してから、もう一度お試しください。{ $newline }{ $newline }詳細:{ $newline }パス: { $path }{ $newline }種類: { $entry_type }{ $newline }理由: { $reason }{ $newline }名前のバイト列: { $bytes }

journal.cli.doctor.sync.entry.vanished = 一覧表示中にフラットディレクトリの項目がなくなりました: { $path }

journal.cli.doctor.sync.file.required = フラットディレクトリの項目が通常のファイルではありません: { $path }

journal.cli.doctor.sync.folder.full = インストール: 確認が必要です{ $newline }ジャーナルに安全に確認できないほど多くの項目があります。{ $newline }ジャーナルの`{ $sync_folder }`フォルダ内の項目を確認してください。そこに属さないとわかっている項目だけを、256件以下になるまで移動してから、もう一度お試しください。{ $newline }{ $newline }詳細:{ $newline }フォルダ: { $folder }{ $newline }見つかった項目: 256件を超えています{ $newline }確認する上限: 256件

journal.cli.doctor.sync.folder.unsafe = インストール: 確認が必要です{ $newline }ジャーナルの一部を安全に確認できません。{ $newline }詳細に表示されているパスを調べ、ジャーナル内にある、開くことのできる通常のフォルダになっていることを確認してから、もう一度お試しください。{ $newline }{ $newline }詳細:{ $newline }パス: { $path }{ $newline }理由: { $reason }

journal.cli.doctor.sync.heartbeat = インストール: 確認が必要です{ $newline }別の実行からの最近の定期シグナルがあります。{ $newline }少し待ってから、もう一度お試しください。

journal.cli.doctor.sync.identity.changed = フラットディレクトリの識別子が変更されました: { $path }

journal.cli.doctor.sync.io = { $path }での{ $operation }に失敗しました: { $reason }

journal.cli.doctor.sync.kind.blockdevice = ブロックデバイス

journal.cli.doctor.sync.kind.characterdevice = キャラクターデバイス

journal.cli.doctor.sync.kind.directory = ディレクトリ

journal.cli.doctor.sync.kind.fifo = 名前付きパイプ

journal.cli.doctor.sync.kind.other = その他のファイルシステムオブジェクト

journal.cli.doctor.sync.kind.regularfile = 通常のファイル

journal.cli.doctor.sync.kind.socket = Unixソケット

journal.cli.doctor.sync.kind.symlink = シンボリックリンク

journal.cli.doctor.sync.local = このコンピューターのみ ({ $host })

journal.cli.doctor.sync.path.invalid = フラットディレクトリのパス{ $path }が無効です: { $reason }

journal.cli.doctor.sync.peer.legacy = このコンピューターのみ ({ $host }){ $newline }  直近のほかの書き込み側: { $writer } (以前の形式のマシン{ $prefix }...)

journal.cli.doctor.sync.peer.unknown = このコンピューターのみ ({ $host }){ $newline }  直近のほかの書き込み側: { $writer } (特定できない定期シグナル)

journal.cli.doctor.sync.peer.writer = このコンピューターのみ ({ $host }){ $newline }  直近のほかの書き込み側: { $writer } (書き込み側{ $prefix }... 実行{ $run })

journal.cli.doctor.sync.reason.disappeared = 確認中に項目がなくなりました

journal.cli.doctor.sync.reason.nonregular = 通常のファイルではありません ({ $kind })

journal.cli.doctor.sync.reason.oversized = 通常のファイルのサイズは{ $size }バイトで、上限は{ $limit }バイトです

journal.cli.doctor.sync.reason.read = 確認したファイルを読み取れませんでした

journal.cli.doctor.sync.size = 大きすぎて確認できません: { $path } ({ $kind })は{ $size }バイトで、上限の{ $limit }バイトを超えています

journal.cli.doctor.sync.symlink = フラットディレクトリ配下の項目がシンボリックリンクです: { $path }

journal.cli.doctor.sync.unsupported = インストール: 確認が必要です{ $newline }このプラットフォームでは同期の再スキャン機能は利用できません。

journal.cli.doctor.sync.unverifiable = インストール: 確認が必要です{ $newline }起動ステータスを検証できませんでした。{ $newline }少し待ってから、もう一度お試しください。

journal.cli.doctor.sync.waiting = インストール: 待機中{ $newline }別の実行からの最近の定期シグナルが見つかりました。{ $newline }その処理が続くかどうかを確認する間、{ $brand }アプリは待機しています。まもなく再確認します。

journal.cli.doctor.task.pace.about.cap = 実行が長引いているジョブがあります; 上限を超えると自動的に停止します。続く場合を除き、操作は不要です

journal.cli.doctor.task.pace.healthy = タスクは順調に進んでいます

journal.cli.doctor.task.pace.retry.wait = 思考に何度か失敗しました。再試行まで数分待っています。

journal.cli.doctor.task.pace.status.unavailable = スーパーバイザーのステータスを確認できません

journal.cli.doctor.task.queue.holds.absent = 実行中または保留中のタスクパーティションレコードはありません

journal.cli.doctor.task.queue.holds.clear = すべてのタスクパーティションレコードは正常です

journal.cli.doctor.tasks.duration = { $task } (上限{ $limit }秒中{ $seconds }秒)

journal.cli.doctor.tasks.long = 実行が長引いています: { $tasks }

journal.cli.doctor.transcription.unretryable = { $quantity ->
   *[other] ジャーナルが自動では再試行しない録音{ $count }件 ({ $handler_key }: { $handler }、{ $reason_key }: { $reason_code }): { $identities }
}

journal.cli.doctor.unretryable.transcribe.input.clear = ジャーナルが自動では再試行しない録音0件 (ハンドラー: { $handler }、{ $reason_key }: { $reason_code })

journal.cli.doctor.unretryable.transcribe.input.days.unreadable = chronicleの日付の読み取りに失敗しました: { $error }

journal.cli.doctor.unretryable.transcribe.input.directory.unreadable = 区間ディレクトリ{ $path }を読み取れません: { $error }

journal.cli.doctor.unretryable.transcribe.input.entry.unreadable = { $path }内の区間の項目を読み取れません: { $error }

journal.cli.doctor.unretryable.transcribe.input.handler.missing = { $path }の処理レコードにhandlerフィールドがありません

journal.cli.doctor.unretryable.transcribe.input.identity.invalid = { $path }の区間の識別子が無効です: { $error }

journal.cli.doctor.unretryable.transcribe.input.open = { $path }を開けません: { $error }

journal.cli.doctor.unretryable.transcribe.input.read = { $path }を読み取れません: { $error }

journal.cli.doctor.unretryable.transcribe.input.row.encoding = { $path }の最初の行が有効なUTF-8ではありません: { $error }

journal.cli.doctor.unretryable.transcribe.input.row.json = { $path }の最初の行が有効なJSONではありません: { $error }

journal.cli.doctor.unretryable.transcribe.input.row.large = { $path }の最初の行がバイト数の上限を超えています

journal.cli.doctor.unretryable.transcribe.input.row.unavailable = { $path }の最初の行を特定できないか、バイト数の上限を超えています

journal.cli.doctor.unretryable.transcribe.input.scan.failed = ジャーナルが自動では再試行しない録音の件数を判定できませんでした ({ $reason })

journal.cli.doctor.unretryable.transcribe.input.segments.unreadable = 日付{ $day }の区間の一覧取得に失敗しました: { $error }

journal.cli.doctor.usage.argument = usage: { $syntax }{ $line_break }{ $command }: エラー: 想定外の引数です

journal.cli.doctor.usage.formats = usage: { $syntax }{ $line_break }{ $command }: エラー: { $json_flag }と{ $jsonl_flag }は同時に指定できません

journal.cli.doctor.usage.port = usage: { $syntax }{ $line_break }{ $command }: エラー: { $port_flag }には整数が必要です

journal.cli.doctor.vad.contract = { $vad }ヘルパーは実行されましたが、closed-stdinの使い方コントラクトを報告しませんでした (終了コード{ $exit_code }): { $stderr }

journal.cli.doctor.vad.executable = { $vad }ヘルパーの現在の実行ファイルを特定できませんでした: { $error }

journal.cli.doctor.vad.layout = { $vad }ヘルパーの検索先が実行中の署名済みアプリペイロードの外にあります

journal.cli.doctor.vad.loader = { $vad }ヘルパーが{ $library }を読み込めませんでした

journal.cli.doctor.vad.missing = { $vad }ヘルパーのバイナリがありません: { $path }

journal.cli.doctor.vad.parent = 現在の実行ファイルに{ $vad }ヘルパー検索用の親ディレクトリがありません

journal.cli.doctor.vad.probe.log = { $vad }ヘルパーのプローブに失敗しました: { $error }

journal.cli.doctor.vad.ready = { $vad }ヘルパーは起動可能です (closed-stdinの使い方コントラクト)

journal.cli.doctor.vad.repair.install = ジャーナルを再インストールしてから、{ $doctor_command }を再実行してください

journal.cli.doctor.vad.repair.install.app = journalアプリを再インストールしてから、{ $doctor_command }を再実行してください

journal.cli.doctor.vad.repair.restart = ジャーナルを再起動してから、{ $doctor_command }を再実行してください; 引き続きタイムアウトする場合は、ジャーナルを再インストールしてください

journal.cli.doctor.vad.repair.restart.app = journalアプリを再起動してから、{ $doctor_command }を再実行してください; 引き続きタイムアウトする場合は、journalアプリを再インストールしてください

journal.cli.doctor.vad.spawn = { $vad }ヘルパーを実行できませんでした: { $cause }

journal.cli.doctor.vad.timeout = { $vad }ヘルパーが{ $timeout }以内に終了しませんでした

journal.cli.doctor.vad.unresolved = { $vad }ヘルパーのパスを解決できませんでした: { $cause }

journal.cli.doctor.windows.onnx.helper = { $onnx }ヘルパーは署名済みアプリペイロードに宣言されたファイルではありません

journal.cli.doctor.windows.onnx.member = 署名済み{ $onnx }アプリペイロードが{ $member }を拒否しました: { $error }

journal.cli.doctor.windows.onnx.platform = { $windows }の{ $onnx }パッケージ検証には{ $windows }ランタイムが必要です

journal.cli.doctor.windows.onnx.verification = 署名済み{ $onnx }アプリペイロードを検証できませんでした: { $error }

journal.cli.doctor.windows.parakeet.executable = 実行中のジャーナル実行ファイルを特定できませんでした: { $error }

journal.cli.doctor.windows.parakeet.layout = 実行中のジャーナル実行ファイルがパッケージのbinディレクトリ内にありません: { $path }

journal.cli.doctor.windows.parakeet.member = 署名済み{ $parakeet_name }アプリペイロードが{ $member }を拒否しました: { $error }

journal.cli.doctor.windows.parakeet.parent = 実行中のジャーナル実行ファイルに親ディレクトリがありません: { $path }

journal.cli.doctor.windows.parakeet.platform = Windowsの{ $parakeet_name }パッケージ検証にはWindowsランタイムが必要です

journal.cli.doctor.windows.parakeet.root = パッケージのbinディレクトリにパッケージのルートがありません: { $path }

journal.cli.doctor.windows.parakeet.verification = 署名済み{ $parakeet_name }アプリペイロードを検証できませんでした: { $error }

journal.cli.importer.arg.archive.conflict.commands = 認識できない引数: 音声のコレクションのコマンドが競合しています

journal.cli.importer.arg.archive.conflict.flags = 認識できない引数: 音声のコレクションのフラグが競合しています

journal.cli.importer.arg.archive.identity.scope = --archive-identityは--audio-archiveと一緒の場合のみ有効です

journal.cli.importer.arg.archive.identity.sha256 = --archive-identityはSHA-256の識別子である必要があります

journal.cli.importer.arg.error = solstone journal importer: エラー: { $detail }

journal.cli.importer.arg.expected.one = 引数{ $argument }: 1個の引数が必要です

journal.cli.importer.arg.facet.scope = --facetは1個の音声ファイルまたはテキストファイルのインポート、またはからだのデータのインポートでのみ有効です

journal.cli.importer.arg.invalid.int = 引数{ $flag }: 整数値'{ $value }'は無効です

journal.cli.importer.arg.media.required = 次の引数が必要です: media

journal.cli.importer.arg.offset.limit.scope = 認識できない引数: --offset/--limitは--audio-archive-membersと一緒の場合のみ有効です

journal.cli.importer.arg.resume.scope = 認識できない引数: --resumeは--audio-archiveと一緒の場合のみ有効です

journal.cli.importer.arg.source.zone.scope = 認識できない引数: --source-zoneは--audio-archiveと一緒の場合のみ有効です

journal.cli.importer.arg.unrecognized = 認識できない引数: { $arguments }

journal.cli.importer.arg.usage = usage: solstone journal importer [-h] [options] media [timestamp]

journal.cli.importer.audio.archive.admitted.line1 = 音声のコレクション{ $run_id }: { $members }、{ $source_bytes }、{ $days }、{ $tiles }

journal.cli.importer.audio.archive.changed = プレビュー後にコレクションが変更されました; もう一度プレビューしてください

journal.cli.importer.audio.archive.complete.line2 = { $tiles }に{ $parts }を保存しました; 処理待ち{ $pending }、処理済み{ $processed }、利用不可{ $unavailable }、拒否{ $rejected }

journal.cli.importer.audio.archive.complete.run = { $operation ->
    [new] 新しい音声のコレクションの実行: { $run_id }
    [resume] 再開した音声のコレクションの実行: { $run_id }
   *[unchanged] 音声のコレクションの実行 (保存するものは残っていません): { $run_id }
}

journal.cli.importer.audio.archive.dry.run.resume = 受け入れ済みの実行を調べるには--audio-archive-statusを使ってください

journal.cli.importer.audio.archive.failed = 音声のコレクションのインポートに失敗しました: { $error }

journal.cli.importer.audio.archive.folder.needs.zone = フォルダには--source-zoneが必要です

journal.cli.importer.audio.archive.left.out.count = { $reason }: { $count }

journal.cli.importer.audio.archive.left.out.header = 含めなかったもの:

journal.cli.importer.audio.archive.left.out.inline = 含めなかったもの: { $counts }

journal.cli.importer.audio.archive.left.out.reason = { $reason ->
    [source_rejected] ファイルを使用できませんでした
    [unreadable] ファイルを読み取れませんでした
    [unsupported] 破損しているか、このインポートで使える種類ではありません
    [changed] 最初の読み取り後にファイルが変更されました
    [bad_duration] 録音が空です
    [unsettled_time] 開始時刻が不明です
    [nonexistent_local_time] 開始時刻が、時計の切り替えで飛ばされた時刻にあたります
    [conflicting_evidence] 開始時刻が一致しません
    [interval_conflict] ほかの録音と重なっています
    [held_by_existing_run] すでに別の実行に含まれています
    [duplicate_member] 同じ録音がすでにこの実行に含まれています
    [published_tile] その時刻にはすでに何か保存されています
   *[other] そのほかの理由
}

journal.cli.importer.audio.archive.members.failed = 音声のコレクションのファイル一覧の取得に失敗しました: { $error }

journal.cli.importer.audio.archive.members.included = 含まれています

journal.cli.importer.audio.archive.members.row = { $name } ({ $bytes }バイト、{ $duration } ms): { $state }

journal.cli.importer.audio.archive.members.summary = 音声のコレクションのファイル: run_id={ $run_id } offset={ $offset } count={ $count }

journal.cli.importer.audio.archive.preview.line1 = 音声のコレクションのプレビュー: { $members }、{ $source_bytes }、{ $days }、{ $tiles }

journal.cli.importer.audio.archive.progress.saved = { $total }中{ $saved }を保存しました ({ $tiles })

journal.cli.importer.audio.archive.span.line = 期間: { $span }

journal.cli.importer.audio.archive.span.none = なし

journal.cli.importer.audio.archive.span.range = { $first }～{ $last }

journal.cli.importer.audio.archive.status.failed = 音声のコレクションのステータス取得に失敗しました: { $error }

journal.cli.importer.audio.archive.status.summary = 音声のコレクションのステータス: run_id={ $run_id } total_parts={ $total_parts } saved_parts={ $saved_parts } saved_tiles={ $saved_tiles } pending_processing={ $pending } processed_parts={ $processed } unavailable_parts={ $unavailable } rejected_parts={ $rejected } save_complete={ $save_complete }

journal.cli.importer.audio.archive.zone.changed = プレビュー後にタイムゾーンが変更されました; もう一度プレビューしてください

journal.cli.importer.audio.complete = 汎用音声インポート完了: { $outcome }

journal.cli.importer.audio.dropped.notice = この録音の一部をインポートできませんでした: 録音の開始から{ $ranges }。ほかの部分はジャーナルに入っており、ファイルをもう一度インポートすると二重に追加されます。

journal.cli.importer.audio.dropped.range = { $start }～{ $end }

journal.cli.importer.audio.failed = 音声インポートに失敗しました: { $error }

journal.cli.importer.audio.manifest.failed = 音声インポートはジャーナルに保存されましたが、このファイルをインポート済みとして登録できなかったため、もう一度インポートすると二重に追加されます: { $error }

journal.cli.importer.audio.processing.failed = 音声インポートの処理に失敗しました: { $segments }

journal.cli.importer.audio.processing.stalled = インポーターの待機終了時点でも音声インポートをまだ処理中です: { $segments }

journal.cli.importer.audio.runtime.failed = 音声インポートのランタイムが失敗しました: { $error }

journal.cli.importer.backends.header = 同期可能なサービス:

journal.cli.importer.blog.by = 投稿者: { $value }

journal.cli.importer.blog.choose = 選択…

journal.cli.importer.blog.clock = 時計が戻って同じ時刻が2回あるとき、これらの項目にはどちらを使いますか？

journal.cli.importer.blog.comments = コメントを投稿者付きで含める

journal.cli.importer.blog.conflict = { $value }のこのバージョンもジャーナルに追加しますか？

journal.cli.importer.blog.current.mood = 記載されていた気分: { $value }

journal.cli.importer.blog.current.music = 音楽: { $value }

journal.cli.importer.blog.description = 以前のブログから投稿とコメントをジャーナルに取り込みます

journal.cli.importer.blog.dreamwidth = Dreamwidth

journal.cli.importer.blog.earlier = 1回目の時刻

journal.cli.importer.blog.future = 未来の日付の項目

journal.cli.importer.blog.kept = ジャーナルはブログのエクスポートのコピーを残しました

journal.cli.importer.blog.later = 2回目の時刻

journal.cli.importer.blog.links = リンクとして残したメディア参照: { $value }

journal.cli.importer.blog.livejournal = LiveJournal

journal.cli.importer.blog.missingdate = 使える日付がない項目

journal.cli.importer.blog.missingid = IDがない項目

journal.cli.importer.blog.name = このブログの名前 (ほかのエクスポートでも同じ名前を使ってください)

journal.cli.importer.blog.no = いいえ

journal.cli.importer.blog.on = 投稿{ $value }への返信

journal.cli.importer.blog.originals = 添付されたメディアのコピーを残す

journal.cli.importer.blog.orphans = このエクスポート内に対応する投稿がない返信: { $value }

journal.cli.importer.blog.other = 別のブログサイト

journal.cli.importer.blog.partial = 上の項目を含めずに続けますか？

journal.cli.importer.blog.platform = このブログはどこにありましたか？

journal.cli.importer.blog.reply = 返信

journal.cli.importer.blog.revised = この項目の別バージョン

journal.cli.importer.blog.revision = このバージョンを追加

journal.cli.importer.blog.skip = このバージョンをスキップ

journal.cli.importer.blog.skipped = スキップした項目: { $value }

journal.cli.importer.blog.undated = 返信の日時不明、投稿の日付で表示

journal.cli.importer.blog.unplacedmedia = 対応する投稿がないメディア

journal.cli.importer.blog.untitled = 無題の投稿

journal.cli.importer.blog.yes = はい

journal.cli.importer.blog.zone = ブログで使われていたタイムゾーン

journal.cli.importer.body.apple.already.ran = このインポートはすでに実行済みのため、何も取り込まれませんでした。Apple Healthカードから新しく開始してください。

journal.cli.importer.body.apple.card.only = --import-idはApple Healthのエクスポートをカードから保存するときのみ使えるため、何も取り込まれませんでした。

journal.cli.importer.body.apple.preview.intro = これはApple Healthのエクスポートのようです。保存すると{ $head }と{ $tail }を読み取ります。

journal.cli.importer.body.apple.preview.moves = { $quantity ->
   *[other] はいと答えると、すでにほかの分野に表示されている項目が最大{ $count }件移動することがあります。
}

journal.cli.importer.body.apple.preview.span = 期間は{ $first }～{ $last }です: { $workouts }、睡眠ステージからまとめた{ $nights }、{ $mindful }、{ $readings }、{ $daily }、{ $logged }。

journal.cli.importer.body.apple.reads.daily = 歩数や距離などの1日の合計

journal.cli.importer.body.apple.reads.logged = 食事や症状などの入力された項目

journal.cli.importer.body.apple.reads.mindful = マインドフル時間

journal.cli.importer.body.apple.reads.readings = 心拍数やそのほかの測定値

journal.cli.importer.body.apple.reads.sleep = 睡眠

journal.cli.importer.body.apple.reads.workouts = ワークアウト

journal.cli.importer.body.apple.space.estimate = このインポートには約{ $need }の空き容量が必要になる可能性があります。ディスクの空き容量は{ $free }です。インポートはこのまま実行されます。

journal.cli.importer.body.apple.unknown.import = --import-idに一致するインポートがないため、何も取り込まれませんでした。

journal.cli.importer.body.apple.whole = Apple Healthのインポートは常にエクスポート全体を読み取るため、--date-from、--date-to、--forceは使えません。何も保存されていません; これらのフラグを外してもう一度実行してください。

journal.cli.importer.body.apple.wrong.export = そのインポートにはこのエクスポートが含まれていないため、何も取り込まれませんでした。

journal.cli.importer.body.days.hidden = { $quantity ->
   *[other] アーカイブでからだのデータ{ $count }日分が非表示になっていたため、このジャーナルでも非表示になっています。
}

journal.cli.importer.body.facet.ask.existing = ワークアウト、睡眠、そのほかのからだのデータを{ $facet }という分野に分類しますか？

journal.cli.importer.body.facet.ask.make.body = ワークアウト、睡眠、そのほかのからだのデータ用に「からだのデータ」分野を作成しますか？

journal.cli.importer.body.facet.ask.unmute = からだのデータの分野は一時停止中です。ワークアウト、睡眠、そのほかのからだのデータのためにオンに戻しますか？

journal.cli.importer.body.facet.moves.body = { $quantity ->
   *[other] はいと答えると、すでにアクティビティ画面に表示されている項目が最大{ $count }件、{ $from }から移動することがあります。
}

journal.cli.importer.body.facet.moves.strava = { $quantity ->
   *[other] はいと答えると、すでに分類されているワークアウト{ $count }件が{ $from }から移動します。
}

journal.cli.importer.body.facet.no.means.body = いいえと答えると、新しいワークアウトと睡眠はアクティビティ画面に一覧表示されず、一部の分野に制限されたエージェントからも見えません。検索とからだのデータ画面には引き続き表示されます。

journal.cli.importer.body.facet.no.means.strava = いいえと答えると、新しいワークアウトはアクティビティ画面に一覧表示されず、そこから人やものは追加されません。一部の分野に制限されたエージェントからも見えません。検索とからだのデータ画面には引き続き表示されます。

journal.cli.importer.body.facet.prompt.yn = { $question } [y/n]

journal.cli.importer.body.facet.save.failed = 回答を保存できませんでした: { $error }

journal.cli.importer.body.oura.bad.date = { $flag }には2026-01-31のような日付を指定します。{ $text }は有効な日付ではありません。何も読み取られませんでした。

journal.cli.importer.body.oura.date.to.needs.from = --date-toには--date-fromも必要です。何も読み取られませんでした。

journal.cli.importer.body.oura.range.future = その範囲は今日より先まで含んでおり、Ouraにはまだそこのデータがありません。何も読み取られませんでした。

journal.cli.importer.body.oura.window.conflict = --window-daysか日付のどちらか一方を指定してください。両方は使えません。何も読み取られませんでした。

journal.cli.importer.body.oura.window.zero = --window-daysには1日以上が必要です。何も読み取られませんでした。

journal.cli.importer.body.zones.hours = { $quantity ->
   *[other] { $source }の{ $count }時間分は、正しい時刻に表示されない可能性があります。このジャーナルが{ $source }用に保持しているものとは異なるタイムゾーンで保存されていました。
}

journal.cli.importer.body.zones.under.hour = { $source }の1時間未満の分は、正しい時刻に表示されない可能性があります。このジャーナルが{ $source }用に保持しているものとは異なるタイムゾーンで保存されていました。

journal.cli.importer.connect.available = 接続可能なサービス: oura, plaud

journal.cli.importer.connect.oura.both.required = OuraにはクライアントIDとクライアントシークレットの両方が必要なため、何も保存されていません。

journal.cli.importer.connect.oura.done = Ouraが接続され、接続情報はこのジャーナルの設定に保存されました。

journal.cli.importer.connect.oura.scopes = 要求した権限: { $scopes }

journal.cli.importer.connect.unknown.backend = 不明な接続サービスです: { $backend }

journal.cli.importer.count.attendee = { $quantity ->
   *[other] 出席者{ $count }人 (重複なし)
}

journal.cli.importer.count.calendar.event = { $quantity ->
   *[other] カレンダーの予定{ $count }件
}

journal.cli.importer.count.conversation = { $quantity ->
   *[other] 会話{ $count }件
}

journal.cli.importer.count.daily.total = { $quantity ->
   *[other] 1日の合計{ $count }件
}

journal.cli.importer.count.day = { $quantity ->
   *[other] { $count }日
}

journal.cli.importer.count.entity = { $quantity ->
   *[other] エンティティ{ $count }件
}

journal.cli.importer.count.event = { $quantity ->
   *[other] 予定{ $count }件
}

journal.cli.importer.count.facet = { $quantity ->
   *[other] 分野{ $count }個
}

journal.cli.importer.count.logged.entry = { $quantity ->
   *[other] 入力された項目{ $count }件
}

journal.cli.importer.count.member = { $quantity ->
   *[other] ファイル{ $count }個
}

journal.cli.importer.count.message = { $quantity ->
   *[other] メッセージ{ $count }件
}

journal.cli.importer.count.mindful.session = { $quantity ->
   *[other] マインドフルネスセッション{ $count }件
}

journal.cli.importer.count.night = { $quantity ->
   *[other] 睡眠{ $count }晩分
}

journal.cli.importer.count.part = { $quantity ->
   *[other] パート{ $count }個
}

journal.cli.importer.count.pdf.document = { $quantity ->
   *[other] 書類{ $count }件
}

journal.cli.importer.count.reading = { $quantity ->
   *[other] 測定値{ $count }件
}

journal.cli.importer.count.recording = { $quantity ->
   *[other] 録音{ $count }件
}

journal.cli.importer.count.segment = { $quantity ->
   *[other] 区間{ $count }個
}

journal.cli.importer.count.source.byte = { $quantity ->
   *[other] 元データ{ $count }バイト
}

journal.cli.importer.count.tile = { $quantity ->
   *[other] 音声ブロック{ $count }個
}

journal.cli.importer.count.total.page = { $quantity ->
   *[other] 合計{ $count }枚
}

journal.cli.importer.count.warning = { $quantity ->
   *[other] 警告{ $count }件
}

journal.cli.importer.count.workout = { $quantity ->
   *[other] ワークアウト{ $count }件
}

journal.cli.importer.desktop.exe.no.parent = 現在の実行ファイルに親ディレクトリがありません

journal.cli.importer.desktop.missing.sibling = 同じ階層の実行ファイルがありません: { $path }

journal.cli.importer.embedded.body.refusal = Apple HealthのエクスポートとOuraのデータはコンピューター上のジャーナルが取り込むため、何も取り込まれませんでした。

journal.cli.importer.error.apple.inspect = Apple Healthのエクスポートを調べられませんでした; 有効なエクスポートでもう一度お試しください

journal.cli.importer.error.facet.not.unmuted = 「{ $facet }」はオンになっている分野に含まれていないため、何もインポートされませんでした。オンの分野: { $enabled }

journal.cli.importer.error.facet.scope = --facetは音声ファイル、プレーンテキストファイル、またはからだのデータのインポートにのみ適用されるため、何もインポートされませんでした; --facetなしでインポートしてください

journal.cli.importer.error.facets.unreadable = 分野を読み取れなかったため、何もインポートされませんでした: { $error }

journal.cli.importer.error.no.facet.conflict = 引数--no-facet: 引数--facetとは同時に指定できません

journal.cli.importer.error.no.facet.scope = --no-facetはからだのデータのインポートにのみ適用されるため、何もインポートされませんでした; --no-facetなしでインポートしてください

journal.cli.importer.error.preview.failed = インポートをプレビューできませんでした: { $error }

journal.cli.importer.error.stopped = インポートが停止しました

journal.cli.importer.error.timestamp.format = timestampはYYYYMMDD_HHMMSS形式である必要があります

journal.cli.importer.error.timestamp.format.offset = timestampはYYYYMMDD_HHMMSS形式、または2025-11-02T01:30:00-07:00のようなオフセット付きの日時である必要があります

journal.cli.importer.error.unknown.source = 不明なインポーターのソースです: { $source }

journal.cli.importer.error.zone.changed.preview = プレビュー後にタイムゾーンが変更されました; インポート前にもう一度プレビューしてください

journal.cli.importer.facebook.added = 追加した項目: { $value }

journal.cli.importer.facebook.album = Facebookに追加された画像

journal.cli.importer.facebook.albumpicturesadded = アルバムのみにある画像を含めました (それぞれFacebookに追加された日に配置): { $value }

journal.cli.importer.facebook.albumpicturesleft = 投稿にもあるものか判定できなかったため除外したアルバムの画像: { $value }

journal.cli.importer.facebook.already = すでに取り込み済み: { $value }

journal.cli.importer.facebook.archived = アーカイブ済みのFacebook投稿

journal.cli.importer.facebook.chatpicturesadded = チャットと一緒に含めた画像: { $value }

journal.cli.importer.facebook.chatpicturesheld = 画像またはそのメッセージがすでに取り込み済みのため追加しなかったチャットの画像: { $value }

journal.cli.importer.facebook.chatpicturesleft = どのチャットまたはメッセージのものか確定できなかったため除外したチャットの画像: { $value }

journal.cli.importer.facebook.chatpicturesover = チャットの5分間につき20枚までしか取り込めないため除外した画像: { $value }

journal.cli.importer.facebook.chats = Messengerチャット (取り込んでいません): { $value }

journal.cli.importer.facebook.comment = Facebookのコメント

journal.cli.importer.facebook.dated = 指定した日付: { $value }

journal.cli.importer.facebook.description = Facebookのエクスポートから投稿、コメント、イベント、Messengerチャットを取り込みます

journal.cli.importer.facebook.edited = 最初に取り込んだあとに編集されたため、そのまま残したもの: { $value }

journal.cli.importer.facebook.event = Facebookのイベント

journal.cli.importer.facebook.friend = 新しいFacebookの友達

journal.cli.importer.facebook.going = 参加と回答しました

journal.cli.importer.facebook.group = グループ: { $value }

journal.cli.importer.facebook.groupcomment = Facebookグループのコメント

journal.cli.importer.facebook.groupjoin = Facebookグループに参加しました

journal.cli.importer.facebook.grouppost = Facebookグループの投稿

journal.cli.importer.facebook.held = これはすでに取り込んだチャットですか？ それともこのエクスポート内の別のチャットですか？ { $value }

journal.cli.importer.facebook.heldchoose = 未回答、含めない

journal.cli.importer.facebook.heldlater = 確認が必要なチャットがほかにもあります (いったん除外): { $value }。回答するにはこのエクスポートをもう一度インポートしてください。

journal.cli.importer.facebook.heldseparate = いいえ、別のチャットです

journal.cli.importer.facebook.heldthat = はい、{ $value }と同じチャットです

journal.cli.importer.facebook.heldwaiting = 回答するまで除外しているチャット: { $value }

journal.cli.importer.facebook.hosted = このイベントを主催しました

journal.cli.importer.facebook.html = このエクスポートはHTML形式です。情報をもう一度エクスポートし、形式としてJSONを選んでください。

journal.cli.importer.facebook.inalbum = アルバム: { $value }

journal.cli.importer.facebook.media = 画像、動画、音声ファイル (取り込んでいません): { $value }

journal.cli.importer.facebook.mediaonly = このZIPには画像と動画しかありません。インポート画面で、まず投稿やチャットが入ったZIPから始め、インポートを開始する前にこのZIPを追加してください。

journal.cli.importer.facebook.messages = 追加するメッセージ: { $value }

journal.cli.importer.facebook.messagesadded = 追加したメッセージ: { $value }

journal.cli.importer.facebook.messagesalready = すでに取り込み済みのメッセージ: { $value }

journal.cli.importer.facebook.messagesedited = 最初に取り込んだあとに編集されたため、そのまま残したメッセージ: { $value }

journal.cli.importer.facebook.messagesundated = 使える日付がないため除外したメッセージ: { $value }

journal.cli.importer.facebook.newchats = 追加するメッセージがあるMessengerチャット: { $value }

journal.cli.importer.facebook.nothing = このエクスポートには取り込める投稿、コメント、イベント、チャットがありません。

journal.cli.importer.facebook.notyours = 自分が一度も書き込んでいないチャット (除外): { $value }

journal.cli.importer.facebook.otherpage = ほかのページまたはプロフィール上のFacebook投稿

journal.cli.importer.facebook.otherpeople = ほかの人が自分のタイムラインに書いた投稿 (除外): { $value }

journal.cli.importer.facebook.partial = 読み取れなかったファイルを含めずに続ける

journal.cli.importer.facebook.picturechoice = 投稿とアルバムの画像

journal.cli.importer.facebook.picturechoicechats = このエクスポートの画像

journal.cli.importer.facebook.pictures = 画像と動画 (取り込んでいません): { $value }

journal.cli.importer.facebook.picturesadded = 投稿と一緒に含めた画像: { $value }

journal.cli.importer.facebook.pictureselsewhere = 見つからなかったものの、このエクスポートの別のZIPにある可能性がある画像: { $value }

journal.cli.importer.facebook.picturesheld = 投稿がすでに取り込み済みのため追加しなかった画像: { $value }

journal.cli.importer.facebook.picturesinchats = 投稿、アルバム、取り込むチャットにある画像の小さなコピーを取り込む

journal.cli.importer.facebook.picturesmissing = 見つからなかったため除外した画像: { $value }

journal.cli.importer.facebook.picturesnone = 含めない

journal.cli.importer.facebook.picturesnoroom = ジャーナルが動いているコンピューターに、これらの画像を入れる十分な空き容量がありません。空き容量を増やすか、画像を含めないでください。

journal.cli.importer.facebook.picturesonposts = 投稿とアルバムにある画像の小さなコピーを取り込む

journal.cli.importer.facebook.picturesover = 投稿の5分間につき20枚までしか取り込めないため除外した画像: { $value }

journal.cli.importer.facebook.picturesposts = 小さなコピーを取り込む

journal.cli.importer.facebook.picturesunusable = 大きすぎるか、アニメーションか、読み取れないため除外した画像: { $value }

journal.cli.importer.facebook.place = 場所: { $value }

journal.cli.importer.facebook.post = Facebookの投稿

journal.cli.importer.facebook.reach = Messengerチャットをどこまでさかのぼって取り込むか

journal.cli.importer.facebook.reachall = すべて

journal.cli.importer.facebook.reachchoose = どこまでさかのぼるか選択

journal.cli.importer.facebook.reachfive = 過去5年間

journal.cli.importer.facebook.reachnone = チャットを取り込まない

journal.cli.importer.facebook.reachone = 過去1年間

journal.cli.importer.facebook.reachthree = 過去3年間

journal.cli.importer.facebook.reaction = Facebookのリアクション

journal.cli.importer.facebook.reel = Facebookのリール

journal.cli.importer.facebook.several = このZIPには複数のFacebookエクスポートが含まれています。エクスポートごとに別々のZIPとしてインポートしてください。

journal.cli.importer.facebook.small = リアクション、新しい友達、参加したグループを含める

journal.cli.importer.facebook.smallfound = リアクション、新しい友達、参加したグループ (除外): { $value }

journal.cli.importer.facebook.span = このエクスポートの日付範囲: { $value }

journal.cli.importer.facebook.story = Facebookのストーリーズ

journal.cli.importer.facebook.trash = Facebookのゴミ箱内の投稿 (除外): { $value }

journal.cli.importer.facebook.twoyou = 自分と同じ名前の人が2人いるため除外したチャット: { $value }

journal.cli.importer.facebook.undated = 使える日付がないため除外した項目: { $value }

journal.cli.importer.facebook.unnamed = 名前のないチャット

journal.cli.importer.facebook.unreadable = 読み取れなかったファイル: { $value }

journal.cli.importer.facebook.unrecognized = ジャーナルがまだ読み取れないため除外した項目: { $value }

journal.cli.importer.facebook.unsent = 送信を取り消したメッセージ (除外): { $value }

journal.cli.importer.facebook.upcoming = まだ開催されていないイベント (除外): { $value }。追加するには、あとで作成したエクスポートをインポートしてください。

journal.cli.importer.facebook.who = これらのチャットで自分の名前はどれですか？

journal.cli.importer.facebook.whochoose = 自分の名前を選択

journal.cli.importer.facebook.whosure = { $value } (すべてのチャット)

journal.cli.importer.facebook.with = タグ付け: { $value }

journal.cli.importer.facebook.wordless = 画像やスタンプなど、文字のないメッセージ (除外): { $value }

journal.cli.importer.facebook.yourname = これらのチャットでの自分の名前: { $value }

journal.cli.importer.force.day.notice = お知らせ: このファイルの日付は{ $fresh }ですが、以前のインポートでは{ $stored }が使われました。この--forceインポートでは{ $planned }を使います。既存の区間は移動しません。

journal.cli.importer.force.pdf.day.notice = お知らせ: このファイル名の日付は{ $fresh }ですが、以前のインポートでは{ $stored }が使われました。PDF内の日付によって別の日が選ばれる場合があります。日付を指定するには--timestampを選んでください。既存の区間は移動しません。

journal.cli.importer.generic.text.complete = 汎用テキストインポート完了: segments={ $segments }

journal.cli.importer.generic.text.untimed.line1 = このファイルに話した順の時刻が見つからなかったため、インポートの開始時刻の1個の区間として、各行をそのまま取り込みました。

journal.cli.importer.generic.text.untimed.line2 = 文字起こしの時刻表記にジャーナルがまだ対応していない場合は、対応の追加をsol pbcに依頼してください: { $url }

journal.cli.importer.help.opt.archive.members = { $indent }音声のコレクションの実行に含まれるファイルを一覧表示する (--offsetと--limitを併用)

journal.cli.importer.help.opt.archive.status = { $indent }音声のコレクションの実行の簡易ステータスを表示する

journal.cli.importer.help.opt.audio.archive.line1 = { $indent }--audio-archive PATH  Ogg Opus録音のフォルダまたはJSONマニフェストをインポートする

journal.cli.importer.help.opt.audio.archive.line2 = { $indent }フォルダ: Limitlessのファイル名と--source-zoneが必要です。

journal.cli.importer.help.opt.audio.archive.line3 = { $indent }マニフェスト: { $example }

journal.cli.importer.help.opt.audio.archive.line4 = { $indent }またはファイルの時刻にlocal_civilとsource_zoneを使います。

journal.cli.importer.help.opt.audio.archive.line5 = { $indent }パスは絶対パス、またはマニフェストからの相対パスです。

journal.cli.importer.help.opt.audio.archive.line6 = { $indent }マニフェストで明示した時刻はファイル名より優先されます。

journal.cli.importer.help.opt.audio.archive.line7 = { $indent }シングルストリームのモノラル/ステレオOgg Opusに対応します; そのほかのコンテナは除外されます。

journal.cli.importer.help.opt.audio.archive.line8 = { $indent }保存前にサイズを表示します; --dry-runは何も保存しません。

journal.cli.importer.help.opt.auto = { $indent }--auto                検出されたタイムスタンプを使う

journal.cli.importer.help.opt.backends = { $indent }--backends            同期可能なインポーターのサービスを一覧表示する

journal.cli.importer.help.opt.confirm.body = { $indent }--confirm-body-save   この実行で機微なからだのデータのインポーター出力を保存してよいことを確認する

journal.cli.importer.help.opt.debug = { $indent }-d, --debug            デバッグログを有効にする

journal.cli.importer.help.opt.deterministic.line1 = { $indent }--deterministic-only  ファイルから日付を読み取れない場合、失敗とせずに

journal.cli.importer.help.opt.deterministic.line2 = { $indent }スキップする (終了コード0)

journal.cli.importer.help.opt.dry.run = { $indent }--dry-run             ジャーナルに書き込まずにインポート内容を表示する

journal.cli.importer.help.opt.facet.line1 = { $indent }--facet FACET         この音声/テキストファイルまたはからだのデータのインポートをFACETに分類する

journal.cli.importer.help.opt.facet.line2 = { $indent }(ジャーナルに選ばせる代わりに、オンになっている分野の1つを指定)

journal.cli.importer.help.opt.facet.line3 = { $indent }(からだのデータのインポートの場合: 記憶している分野、またはなし)

journal.cli.importer.help.opt.force = { $indent }--force               もう一度インポートする; 録音の以前の区間は残るため二重に保管される; からだのデータのソースは別インポートを作成する

journal.cli.importer.help.opt.help = { $indent }-h, --help            このヘルプを表示して終了する

journal.cli.importer.help.opt.json.line1 = { $indent }--json                結果をJSONで出力する; コレクションの保存では進行状況オブジェクトと

journal.cli.importer.help.opt.json.line2 = { $indent }最終結果を1行1JSONオブジェクトで出力する

journal.cli.importer.help.opt.limit = { $indent }--limit LIMIT         一覧表示するファイルの上限 (デフォルト100、最大1000)

journal.cli.importer.help.opt.list.importers = { $indent }--list-importers      利用可能なファイルインポーターを一覧表示する

journal.cli.importer.help.opt.no.facet.line1 = { $indent }--no-facet            記憶しているデフォルトにかかわらず、このからだのデータのインポートを

journal.cli.importer.help.opt.no.facet.line2 = { $indent }どの分野にも分類しない

journal.cli.importer.help.opt.offset = { $indent }--offset OFFSET       ファイル一覧の開始オフセット

journal.cli.importer.help.opt.resume = { $indent }--resume IMPORT_ID    音声のコレクションの確定したプランで未保存の部分を埋める

journal.cli.importer.help.opt.save = { $indent }--save                --sync併用時: 新しいファイルをダウンロードしてインポートする (デフォルトは予行)

journal.cli.importer.help.opt.source = { $indent }--source SOURCE       分類済みの形式 (ics、チャットエクスポート、画像、PDF)に必要

journal.cli.importer.help.opt.source.zone = { $indent }--source-zone IANA    フォルダの音声コレクションまたは現地時刻用のタイムゾーン (例: America/New_York)

journal.cli.importer.help.opt.timestamp = { $indent }汎用の.txt/.mdではこれを使うか、--autoで検出したタイムスタンプを採用する (--timestamp YYYYMMDD_HHMMSS、または2025-11-02T01:30:00-07:00のようなオフセット付きの日時)

journal.cli.importer.help.opt.verbose = { $indent }-v, --verbose         詳細出力を有効にする

journal.cli.importer.help.options.header = オプション:

journal.cli.importer.help.positional.header = 位置引数:

journal.cli.importer.help.positional.media = { $indent }media                 音声またはテキストファイルへのパス

journal.cli.importer.help.summary = メディアファイルをジャーナルにインポートする

journal.cli.importer.help.usage = usage: solstone journal importer [-h] [--timestamp TIMESTAMP] [--facet FACET] [--no-facet]

journal.cli.importer.instagram.archived = アーカイブ済みのInstagram投稿

journal.cli.importer.instagram.chats = 除外したInstagramチャット: { $value }

journal.cli.importer.instagram.comment = Instagramのコメント

journal.cli.importer.instagram.left = このエクスポート内で開かなかったそのほかのファイル: { $value }

journal.cli.importer.instagram.mediaonly = InstagramのアクティビティがJSON形式で入ったZIPを選んでください。

journal.cli.importer.instagram.newchats = 追加するメッセージがあるInstagramチャット: { $value }

journal.cli.importer.instagram.nothing = Instagramの投稿、ストーリーズ、リール、コメント、チャットが見つかりませんでした。InstagramのアクティビティがJSON形式で入ったZIPを選んでください。

journal.cli.importer.instagram.omitted = リアクションやスタンプなど、除外したメッセージの一部: { $value }

journal.cli.importer.instagram.picturechoice = 投稿とストーリーズの画像

journal.cli.importer.instagram.picturesinchats = 投稿、ストーリーズ、取り込むチャットにある画像の小さなコピーを取り込む

journal.cli.importer.instagram.picturesonposts = 投稿とストーリーズにある画像の小さなコピーを取り込む

journal.cli.importer.instagram.post = Instagramの投稿

journal.cli.importer.instagram.reach = Instagramチャットをどこまでさかのぼって取り込むか

journal.cli.importer.instagram.reaction = Instagramのいいね

journal.cli.importer.instagram.reel = Instagramのリール

journal.cli.importer.instagram.several = このZIPには複数のInstagramエクスポートが含まれています。一度に1つのエクスポートを選んでください。

journal.cli.importer.instagram.small = いいねを含める

journal.cli.importer.instagram.smallfound = 除外したいいね: { $value }

journal.cli.importer.instagram.story = Instagramのストーリーズ

journal.cli.importer.instagram.videos = 投稿、ストーリーズ、リールから除外した動画と音声: { $value }

journal.cli.importer.keep.added = 追加したメモと項目: { $value }

journal.cli.importer.keep.additional = これらのメモで見つかったそのほかの詳細: { $value }

journal.cli.importer.keep.already = すでにジャーナルにあるメモ: { $value }

journal.cli.importer.keep.archived = アーカイブ済みのメモを含める

journal.cli.importer.keep.calendar = カレンダーを取り込むには、カレンダーのインポートを選んでください。

journal.cli.importer.keep.description = Google TakeoutのZIPからGoogle Keepのメモを取り込みます

journal.cli.importer.keep.keep.attachments = 添付ファイルのコピーを残す

journal.cli.importer.keep.labels = このエクスポートのラベル: { $value }

journal.cli.importer.keep.match = ジャーナルに{ $value }をどのように追加しますか？

journal.cli.importer.keep.media.failed = { $value }を読み取れませんでした。アップロードしたファイルは引き続き利用できます。

journal.cli.importer.keep.missing = これらのファイルを取り込めませんでした: { $value }

journal.cli.importer.keep.no = いいえ

journal.cli.importer.keep.other = このインポートから除外したそのほかのフォルダ: { $value }

journal.cli.importer.keep.partial = 利用可能なメモと添付ファイルで続ける

journal.cli.importer.keep.pending = 前のインポートがまだ完了していません。終わってからもう一度お試しください。

journal.cli.importer.keep.product = Google Keepを含める

journal.cli.importer.keep.retained = 残した元の添付ファイル: { $value }

journal.cli.importer.keep.retention = この選択は、このインポートに含まれるメモの添付ファイルに適用されます。ZIP内のそのほかのファイルはジャーナルに含めません。

journal.cli.importer.keep.revision.of = { $value }の編集として追加

journal.cli.importer.keep.separate = 別のメモとして追加

journal.cli.importer.keep.stale = インポートの内容が変更されました。開始する前にもう一度確認してください。

journal.cli.importer.keep.trash = ゴミ箱のメモを含める

journal.cli.importer.keep.untitled = 無題のメモ

journal.cli.importer.keep.yes = はい

journal.cli.importer.linkedin.added = 追加した項目: { $value }

journal.cli.importer.linkedin.already = すでに取り込み済み: { $value }

journal.cli.importer.linkedin.article = LinkedInの記事

journal.cli.importer.linkedin.articleundated = エクスポートに公開日時がありません

journal.cli.importer.linkedin.badrows = 読み取れなかったため除外した項目: { $value }

journal.cli.importer.linkedin.basic = このエクスポートには投稿、コメント、リアクションが含まれていません。大きい方のデータアーカイブを依頼した場合は、LinkedInから最大2日後に2通目のメールで届きます。そのZIPもインポートすると、新しいものだけが追加されます。

journal.cli.importer.linkedin.career = LinkedInプロフィール

journal.cli.importer.linkedin.careernote = { $value }時点でプロフィールに掲載されていた内容であり、その日に起きたできごとではありません

journal.cli.importer.linkedin.chats = LinkedInチャット (取り込んでいません): { $value }

journal.cli.importer.linkedin.comment = LinkedInのコメント

journal.cli.importer.linkedin.companyfollow = LinkedInの企業フォロー

journal.cli.importer.linkedin.connectedwith = LinkedInで{ $value }とつながりました

journal.cli.importer.linkedin.connections = 新しいLinkedInのつながり: { $value }

journal.cli.importer.linkedin.course = 完了したLinkedIn Learningコース

journal.cli.importer.linkedin.description = LinkedInのエクスポートから投稿、コメント、つながり、イベント、メッセージを取り込みます

journal.cli.importer.linkedin.drafts = 記事の下書き (除外): { $value }

journal.cli.importer.linkedin.edited = 最初に取り込んだあとに編集されたため、そのまま残したもの: { $value }

journal.cli.importer.linkedin.endorsementgiven = 自分が提供したLinkedInのスキル推薦

journal.cli.importer.linkedin.endorsementreceived = 受け取ったLinkedInのスキル推薦

journal.cli.importer.linkedin.event = LinkedInのイベント

journal.cli.importer.linkedin.eventnote = LinkedInのイベント一覧に掲載されています。エクスポートには参加したかどうかは含まれていません。

journal.cli.importer.linkedin.facts = 人のページで、つながった時期と、エクスポートに含まれる場合はLinkedInに掲載されていた仕事を表示します

journal.cli.importer.linkedin.jobapplication = LinkedInの求人応募

journal.cli.importer.linkedin.jobs = 応募または保存した求人を含める

journal.cli.importer.linkedin.jobsfound = 応募または保存した求人 (除外): { $value }

journal.cli.importer.linkedin.left = このエクスポート内の開かなかったそのほかのファイル: { $value }

journal.cli.importer.linkedin.listedthen = { $day }時点のLinkedInの情報: { $value }

journal.cli.importer.linkedin.matched = つながりと氏名が同じジャーナル内の人: { $value }。この結果はジャーナル内の人の変更に応じて変わります。

journal.cli.importer.linkedin.media = これに添付されていた画像または動画は取り込まれていません

journal.cli.importer.linkedin.memberfollow = LinkedInのフォロー

journal.cli.importer.linkedin.messagedrafts = メッセージの下書き (除外): { $value }

journal.cli.importer.linkedin.messagesadded = 追加したメッセージ: { $value }

journal.cli.importer.linkedin.namelessnotes = どのチャットに属するかエクスポートに書かれていないため除外した招待メッセージ: { $value }

journal.cli.importer.linkedin.newchats = 追加するメッセージがあるLinkedInチャット: { $value }

journal.cli.importer.linkedin.nothing = これはLinkedInの大きい方のデータアーカイブではないようです。そちらを依頼して、そのZIPをインポートしてください。

journal.cli.importer.linkedin.partial = 読み取れなかったファイルを含めずに続ける

journal.cli.importer.linkedin.post = LinkedInの投稿

journal.cli.importer.linkedin.reach = LinkedInのメッセージをどこまでさかのぼって取り込むか

journal.cli.importer.linkedin.reaction = LinkedInのリアクション

journal.cli.importer.linkedin.reactioncelebrate = リアクション: 拍手！

journal.cli.importer.linkedin.reactioncurious = リアクション: 興味深い

journal.cli.importer.linkedin.reactionfunny = リアクション: 面白い

journal.cli.importer.linkedin.reactioninsightful = リアクション: 名案ですね

journal.cli.importer.linkedin.reactionlike = リアクション: いいね！

journal.cli.importer.linkedin.reactionlove = リアクション: 素晴らしい

journal.cli.importer.linkedin.reactionsupport = リアクション: 応援します

journal.cli.importer.linkedin.receivedfrom = { $value }から自分について書かれた内容:

journal.cli.importer.linkedin.recommendationgiven = 自分が書いたLinkedInの推薦

journal.cli.importer.linkedin.recommendationreceived = 自分についてのLinkedInの推薦

journal.cli.importer.linkedin.repost = LinkedInの再投稿

journal.cli.importer.linkedin.savedjob = LinkedInの保存済み求人

journal.cli.importer.linkedin.sectioncertification = 資格

journal.cli.importer.linkedin.sectioneducation = 学歴

journal.cli.importer.linkedin.sectionheadline = ヘッドライン

journal.cli.importer.linkedin.sectionposition = 職歴

journal.cli.importer.linkedin.sectionproject = プロジェクト

journal.cli.importer.linkedin.sectionpublication = 出版物

journal.cli.importer.linkedin.sectionskill = スキル

journal.cli.importer.linkedin.sectionsummary = 要約

journal.cli.importer.linkedin.several = このZIPには複数のLinkedInエクスポートが含まれています。エクスポートごとに別々のZIPとしてインポートしてください。

journal.cli.importer.linkedin.small = リアクション、アンケートの投票、フォロー、スキル推薦、完了したコースを含める

journal.cli.importer.linkedin.smallfound = リアクション、アンケートの投票、フォロー、スキル推薦、完了したコース (除外): { $value }

journal.cli.importer.linkedin.span = このエクスポートの日付範囲: { $value }

journal.cli.importer.linkedin.twoyou = 自分の可能性があるプロフィールが2件あるため除外したチャット: { $value }

journal.cli.importer.linkedin.undated = 使える日付がないため除外した項目: { $value }

journal.cli.importer.linkedin.unfollowed = その後にフォロー解除

journal.cli.importer.linkedin.unnamed = エクスポートに名前がないため除外したつながり: { $value }

journal.cli.importer.linkedin.unplaced = 時刻の信頼性が低いため除外した投稿、コメント、リアクション、投票、再投稿: { $value }

journal.cli.importer.linkedin.unplacedmessages = どのチャットに属するかエクスポートに書かれていないため除外したメッセージ: { $value }

journal.cli.importer.linkedin.unreadable = 読み取れなかったファイル: { $value }

journal.cli.importer.linkedin.upcoming = まだ開催されていないイベント (除外): { $value }。追加するには、あとで作成したエクスポートをインポートしてください。

journal.cli.importer.linkedin.vote = LinkedInのアンケート投票

journal.cli.importer.list.desc.apple.health = ジャーナルに書き込まずにApple Healthのexport.xmlデータをプレビューする

journal.cli.importer.list.desc.apple.journal = Appleのジャーナルアプリのエクスポートの項目

journal.cli.importer.list.desc.chatgpt = ChatGPTのエクスポートから会話をインポートする

journal.cli.importer.list.desc.claude = Claudeのチャットエクスポートから会話をインポートする

journal.cli.importer.list.desc.day.one = { $slot1 } { $slot2 }エクスポートの項目と添付ファイル

journal.cli.importer.list.desc.daylio = { $slot1 } { $slot2 }エクスポートの気分、アクティビティ、メモ

journal.cli.importer.list.desc.document = ワーカーによるテキスト・画像抽出で書類をインポートする

journal.cli.importer.list.desc.evernote = Evernoteのエクスポートのメモ

journal.cli.importer.list.desc.gemini = Google TakeoutのGeminiまたはBardのエクスポートから会話をインポートする

journal.cli.importer.list.desc.ics = ICSカレンダーファイルまたはGoogleカレンダーのエクスポートZIPから予定をインポートする

journal.cli.importer.list.desc.image = 1枚の画像をインポートし、画像認識で内容を説明する

journal.cli.importer.list.desc.journal.archive = エクスポートされたジャーナルアーカイブを現在のジャーナルに統合する

journal.cli.importer.list.desc.oura = Oura API v2のJSONドキュメントをプレビューする (合成データ; 保存処理は今後の制限付き段階)

journal.cli.importer.list.desc.strava = Stravaのダウンロードのワークアウト (activities.csvのみ読み取り)

journal.cli.importer.list.header = ファイルインポーター:

journal.cli.importer.mem.absent = メモからリンクされているもののZIPに含まれていないファイル: { $value }

journal.cli.importer.mem.added = 追加したメモ: { $value }

journal.cli.importer.mem.already = すでにジャーナルにあるメモ: { $value }

journal.cli.importer.mem.collections = コレクション: { $value }

journal.cli.importer.mem.description = Memのエクスポートからメモと画像を取り込みます

journal.cli.importer.mem.files = 除外したそのほかのファイル: { $value }

journal.cli.importer.mem.incomplete = Memはこのエクスポートにすべてを含められませんでした。ZIPにexport-report.mdがある場合は、不足しているものがそこに書かれています。

journal.cli.importer.mem.linked = リンクされたファイル{ $value }より:

journal.cli.importer.mem.nothing = これは、Memでコンピューターへエクスポートしたときに作成されるZIPではないようです。Memで新しいエクスポートを開始し、「My Computer」を選んで、そのZIPをそのまま取り込んでください。

journal.cli.importer.mem.recordings = 除外した録音と録画: { $value }

journal.cli.importer.mem.span = これらのメモの日付: { $value }

journal.cli.importer.mem.texts = どのメモからもリンクされていないため除外したテキストファイル: { $value }

journal.cli.importer.mem.undated = 使える日付がないため除外したメモ: { $value }

journal.cli.importer.mem.unread = 読み取れなかったため除外したメモ: { $value }

journal.cli.importer.mem.untitled = 無題のメモ

journal.cli.importer.notes.folder.retired = メモのフォルダをインポートする機能はなくなりました; Obsidianの保管庫 (Vault)は、保管庫があるコンピューター上のsolstoneアプリでオンにするとジャーナルに入ります

journal.cli.importer.oura.app.needed = このジャーナルは、Ouraに登録したアプリとまだ接続されていません。アプリを登録し、ターミナルで`solstone journal importer --connect oura`を実行して、クライアントIDとクライアントシークレットを貼り付けてください。手順: { $how }

journal.cli.importer.oura.app.prompt.client.id = クライアントID:

journal.cli.importer.oura.app.prompt.client.secret = クライアントシークレット:

journal.cli.importer.oura.app.prompt.intro = このジャーナルは、Ouraに登録したアプリとまだ接続されていません。接続するには:

journal.cli.importer.oura.app.prompt.note = これらはジャーナルの設定に保存され、Ouraへの接続にのみ使われます。Ouraが承認するまで何も保存されません。手順: { $how }

journal.cli.importer.oura.app.prompt.step1 = { $indent }1. https://developer.ouraring.comでサインインしてアプリを作成します

journal.cli.importer.oura.app.prompt.step2 = { $indent }2. リダイレクトURI http://localhost:8765/callbackを追加します

journal.cli.importer.oura.app.prompt.step3 = { $indent }3. アプリのクライアントIDとクライアントシークレットを下に貼り付けます

journal.cli.importer.oura.connect.failed.browser = ここではブラウザを開けませんでした。リモートセッションではなく、ジャーナルがあるコンピューターで実行してください。

journal.cli.importer.oura.connect.failed.callback = Ouraのサインインはこのコンピューターのポート8765に戻りますが、別のものが使っています。それを閉じてからもう一度実行してください。

journal.cli.importer.oura.connect.failed.declined = Ouraに接続されなかったため、何も保存されていません。

journal.cli.importer.oura.connect.failed.exchange = Ouraが接続を受け入れなかったため、何も保存されていません。Ouraのアプリページでクライアントシークレットを確認して、もう一度実行してください。

journal.cli.importer.oura.connect.failed.timeout = Ouraのサインインが5分以内に終わらなかったため、何も保存されていません。もう一度実行して再試行してください。

journal.cli.importer.plaud.begin.invalid.redirect = Plaudのコールバック用リダイレクトURIが無効です

journal.cli.importer.plaud.begin.loopback.bind = ローカルのコールバック待ち受けリスナーをバインドできませんでした

journal.cli.importer.plaud.begin.random.failed = サインイン識別子の生成に失敗しました

journal.cli.importer.plaud.connect.detail.busy = 別のサインインまたは同期がすでに実行中です

journal.cli.importer.plaud.connect.detail.callback.invalid = サインインのアドレスが無効でした

journal.cli.importer.plaud.connect.detail.cancelled = サインインがキャンセルされました

journal.cli.importer.plaud.connect.detail.denied = サインインが承認されませんでした

journal.cli.importer.plaud.connect.detail.exchange.failed = サインインを完了できませんでした

journal.cli.importer.plaud.connect.detail.expired = サインインの試行がタイムアウトしました

journal.cli.importer.plaud.connect.detail.storage = このジャーナルにサインイン登録を保存できませんでした

journal.cli.importer.plaud.connect.done = { $provider }が接続され、サインイン登録がこのジャーナルに保存されました。

journal.cli.importer.plaud.connect.done.account = { $provider }が{ $account }として接続され、サインイン登録がこのジャーナルに保存されました。

journal.cli.importer.plaud.connect.failed = { $provider }を接続できませんでした: { $detail }

journal.cli.importer.plaud.connect.next = 今すぐ録音を取り込むには{ $command }を実行してください。または、設定で1時間ごとの同期をオンにしてください。

journal.cli.importer.plaud.connect.open = { $provider }でサインインするには、このリンクを開いてください:

journal.cli.importer.plaud.connect.retry.url = それは{ $provider }からのサインインアドレスではありませんでした。ブラウザのアドレスバーから完全なアドレスを貼り付けるか、ブラウザで完了してください。

journal.cli.importer.plaud.connect.waiting = { $provider }のサインイン完了を待っています。ブラウザが別のデバイスにある場合は、ブラウザのアドレスバーから最終的なアドレスを貼り付けてEnterキーを押してください:

journal.cli.importer.plaud.failure.audio.not.ready = 音声のダウンロードリンクはまだ準備できていません; 次回の同期で再試行します

journal.cli.importer.plaud.failure.catalogue = カタログの取得に失敗しました

journal.cli.importer.plaud.failure.download = ダウンロードに失敗しました

journal.cli.importer.plaud.failure.manifest = インポートの照合に失敗しました

journal.cli.importer.plaud.failure.pipeline = インポートできませんでした

journal.cli.importer.plaud.failure.temporary.url = ダウンロードURLの取得に失敗しました

journal.cli.importer.plaud.failure.token.refused = サインインの有効期限が切れたか、取り消されました; 設定でもう一度サインインしてください

journal.cli.importer.plaud.preview.complete = Plaudの同期プレビュー完了: files={ $files }

journal.cli.importer.plaud.sync.busy = ジャーナルはすでに{ $provider }を確認しています。終わってからもう一度お試しください。

journal.cli.importer.plaud.sync.missing.credential = Plaudの認証情報が設定されていません

journal.cli.importer.plaud.sync.operation = Plaud { $detail }

journal.cli.importer.plaud.sync.state.failed = Plaudの同期状態を保存できませんでした: { $message }

journal.cli.importer.preview.chatgpt = ChatGPTのエクスポートから{ $messages }

journal.cli.importer.preview.claude = Claudeのチャットエクスポートから{ $messages }

journal.cli.importer.preview.document.counts = { $documents }、{ $pages }

journal.cli.importer.preview.document.none = 書類は見つかりませんでした

journal.cli.importer.preview.document.unreadable = { $documents }、{ $pages }; { $unreadable }件読み取れません ({ $failures })

journal.cli.importer.preview.gemini = Geminiのエクスポートから{ $messages }

journal.cli.importer.preview.ics.counts = { $events }、{ $attendees }

journal.cli.importer.preview.ics.no.events = ICSデータに予定は見つかりませんでした

journal.cli.importer.preview.ics.none = ICSデータは見つかりませんでした

journal.cli.importer.preview.image.one = 画像1枚 ({ $format }、{ $width }×{ $height })

journal.cli.importer.registry.archive.error.and.record.failed = { $source }のインポートに失敗しました: { $error }; 試行の情報も保存できませんでした: { $record_error }

journal.cli.importer.registry.archive.missing.facts = { $source }のインポートに失敗しました: { $attempt }の試行情報がありません

journal.cli.importer.registry.archive.missing.provenance = { $source }のインポートに失敗しました: 試行{ $attempt }の由来がありません

journal.cli.importer.registry.archive.record.attempt.failed = { $source }のインポートに失敗しました: 試行の情報を保存できませんでした: { $error }

journal.cli.importer.registry.archive.record.completed.failed = { $source }のインポートに失敗しました: 完了した試行の情報を保存できませんでした: { $error }

journal.cli.importer.registry.archive.record.merge.failed = { $source }のインポートに失敗しました: 統合結果を保存できませんでした: { $error }

journal.cli.importer.registry.attempt.superseded = { $source }のインポートに失敗しました: 試行{ $import_id }:{ $generation }は置き換え済みです

journal.cli.importer.registry.evernote.attachments.failed = Evernoteのインポートに失敗しました。{ $error }

journal.cli.importer.registry.found.nothing = { $source }のインポートに失敗しました: インポートするものが見つかりませんでした

journal.cli.importer.registry.gemini.folder.unreadable = Geminiのインポートに失敗しました。保存済みのエクスポートフォルダを読み取れませんでした。

journal.cli.importer.registry.originals.choice.unreadable = 元のファイルを残す選択を読み取れませんでした。もう一度試すにはインポートを開き直してください。

journal.cli.importer.registry.originals.cleanup.failed = ジャーナルに保存されました。余分なコピーを削除できませんでした。

journal.cli.importer.registry.originals.keep.failed = 元のファイルのコピーを残せませんでした。もう一度お試しください。

journal.cli.importer.registry.preview.failed = インポートのプレビューに失敗しました: { $error }

journal.cli.importer.registry.strava.discard.failed = 準備済みのStravaダウンロードを削除できませんでした: { $error }

journal.cli.importer.registry.strava.filing.failed = { $source }のインポートに失敗しました: ワークアウトを分野に分類できませんでした: { $error }

journal.cli.importer.registry.strava.release.failed = 誤った時刻に配置されたワークアウトを切り離せませんでした

journal.cli.importer.registry.summary.image = 画像を1枚インポートしました

journal.cli.importer.registry.summary.pdf = { $documents }をインポートしました

journal.cli.importer.registry.unconfirmed = { $source }のインポートはジャーナルに保存されましたが、項目が検索できる状態になったか確認できませんでした; もう一度実行してください

journal.cli.importer.size.listed.moves = { $quantity ->
   *[other] すでにアクティビティ画面に表示されているワークアウト{ $count }件が、{ $from }からこのインポートの分野へ移動します
}

journal.cli.importer.size.recordings.across = { $days }にわたる{ $recordings }

journal.cli.importer.size.skipped = { $count }件スキップ

journal.cli.importer.skipped.already = インポートをスキップしました: このファイルはすでにインポート済みです; もう一度インポートするには--forceを使ってください

journal.cli.importer.skipped.confirm.date = インポートをスキップしました: ファイルの日付の確認が必要です; --timestampまたは--autoを付けて再実行してください

journal.cli.importer.skipped.no.date = インポートをスキップしました: ファイルから日付を読み取れませんでした; --timestamp YYYYMMDD_HHMMSSで指定してください

journal.cli.importer.source.archive.already.present = { $source }のインポートでは何も統合されませんでした: アーカイブの内容はすでに存在します

journal.cli.importer.source.archive.complete = { $source }のインポート完了: segments_copied={ $segments_copied } imports_copied={ $imports_copied } entities_created={ $entities_created } entities_merged={ $entities_merged } facets_created={ $facets_created } facets_merged={ $facets_merged }

journal.cli.importer.source.archive.incomplete = { $source }のインポートは未完了: { $detail }

journal.cli.importer.source.complete = { $source }のインポート完了: entries_written={ $entries } files_created={ $files } errors={ $errors } summary={ $summary }

journal.cli.importer.source.failed = { $source }のインポートに失敗しました: { $detail }

journal.cli.importer.source.preview = { $source }のプレビュー: date_range={ $start }..{ $end } items={ $items } entities={ $entities } summary={ $summary }

journal.cli.importer.summary.archive = ジャーナルのエクスポート: { $days }、{ $entities }、{ $facets } ({ $warnings })

journal.cli.importer.summary.conversations = { $days }にわたる{ $conversations }から{ $messages }をインポートしました

journal.cli.importer.summary.document = { $days }にわたる{ $documents }を{ $segments }にインポートしました

journal.cli.importer.summary.ics.base = { $days }にわたる{ $events }をインポートしました

journal.cli.importer.summary.ics.over.limit = ; 1回のインポートで一覧表示する上限{ $limit }日を超えたため、発生日別には{ $count }件が一覧に表示されていません

journal.cli.importer.summary.ics.reason.invalid = { $count }件読み取れません

journal.cli.importer.summary.ics.reason.no.change = 変更時刻なし{ $count }件

journal.cli.importer.summary.ics.reason.unknown.zone = 不明なタイムゾーン{ $count }件

journal.cli.importer.summary.ics.skipped = ; 発生日別に一覧に表示されなかったもの{ $skipped }件 ({ $reasons })

journal.cli.importer.summary.ics.truncated.series = { $quantity ->
   *[other] ; 繰り返しの予定{ $count }件は直近の{ $limit }日分のみ一覧表示されます
}

journal.cli.importer.summary.ics.unexpandable.series = { $quantity ->
   *[other] ; 繰り返しの予定{ $count }件は最初の日付のみ一覧表示されます
}

journal.cli.importer.summary.image.none = 読み取れる画像が見つかりませんでした

journal.cli.importer.sync.available = 利用可能なサービス: { $backends }

journal.cli.importer.sync.complete = { $backend }の同期完了: saved={ $saved } errors={ $errors }

journal.cli.importer.sync.unknown.backend = 不明な同期サービスです: { $backend }

journal.cli.importer.telegram.actions = 除外したTelegramからの通知 (グループへの参加など): { $value }

journal.cli.importer.telegram.edits = 同じメッセージの文面が異なる場合、ジャーナルは両方のバージョンを残します。

journal.cli.importer.telegram.extra = ジャーナルが認識できなかったそのほかの詳細: { $value }

journal.cli.importer.telegram.format = Telegram Desktopで、チャットをJSON形式でエクスポートしてください。result.jsonを選ぶか、画像を含めるにはエクスポートフォルダをZIPに圧縮してそのZIPを選んでください。

journal.cli.importer.telegram.limits = Telegramはシークレットチャットを含めません。一部のグループやチャンネルでは自分のメッセージしか表示されない場合があります。

journal.cli.importer.telegram.local = タイムゾーンがなく、ジャーナルのタイムゾーンで日付を付けたメッセージ: { $value }

journal.cli.importer.telegram.loose = 画像を含めるには、result.jsonが入っているフォルダをZIPに圧縮して、そのZIPを選んでください。

journal.cli.importer.telegram.media = 除外した動画、ボイスメッセージ、スタンプ、そのほかのファイル: { $value }

journal.cli.importer.telegram.missingowner = このファイルには、自分として選べる送信者がいません。アカウント情報を含めてチャットをエクスポートしてみてください。

journal.cli.importer.telegram.omitted = 選択により除外した画像: { $value }

journal.cli.importer.telegram.oneside = ファイル内に自分のメッセージしかないグループとチャンネル: { $value }

journal.cli.importer.telegram.other = 除外したそのほかのセクションとファイル: { $value }

journal.cli.importer.telegram.outside = 取り込む日付の範囲外のメッセージ: { $value }

journal.cli.importer.telegram.pictures = これらのチャットにある画像の小さなコピーを取り込む

journal.cli.importer.telegram.reach = Telegramチャットをどこまでさかのぼって取り込むか

journal.cli.importer.telegram.reactions = テキストにリアクションが表示されないメッセージ: { $value }

journal.cli.importer.telegram.unread = ジャーナルが読み取れなかったチャットまたはメッセージ: { $value }

journal.cli.importer.telegram.unwritten = このファイルにも以前のインポートにも自分からのメッセージがないため除外したチャット: { $value }

journal.cli.importer.text.failed = テキストのインポートに失敗しました: { $error }

journal.cli.importer.text.unconfirmed = テキストのインポートはジャーナルに保存されましたが、項目が検索できる状態になったか確認できませんでした; もう一度実行してください

journal.cli.importer.tiktok.activity = 追加するコメントとリンク: { $value }

journal.cli.importer.tiktok.chats = 除外したTikTokチャット: { $value }

journal.cli.importer.tiktok.comment = 自分のコメント

journal.cli.importer.tiktok.favorites = お気に入りへのリンクを取り込む: { $value }

journal.cli.importer.tiktok.fields = ジャーナルが除外した項目: { $value }

journal.cli.importer.tiktok.files = 画像と動画を含む、除外したそのほかのファイル: { $value }

journal.cli.importer.tiktok.json = TikTokのJSONファイル、またはそのJSONファイルが入ったZIPを選んでください。テキストファイルしかない場合は、TikTokにデータのエクスポートをもう一度依頼し、JSONを選んでください。

journal.cli.importer.tiktok.liked = いいねした動画

journal.cli.importer.tiktok.likes = いいねした動画へのリンクを取り込む: { $value }

journal.cli.importer.tiktok.newchats = 追加するメッセージがあるTikTokチャット: { $value }

journal.cli.importer.tiktok.outside = 今日より後のため除外した項目: { $value }

journal.cli.importer.tiktok.post = 投稿した動画

journal.cli.importer.tiktok.reach = TikTokチャットをどこまでさかのぼって取り込むか

journal.cli.importer.tiktok.saved = お気に入り

journal.cli.importer.tiktok.sections = ジャーナルが除外したセクション: { $value }

journal.cli.importer.tiktok.several = このZIPには複数のTikTokエクスポートが含まれています。JSONファイルを一度に1つずつ選んでください。

journal.cli.importer.tiktok.unreadable = ジャーナルが読み取れなかった項目: { $value }

journal.cli.importer.tiktok.watch = 視聴履歴を取り込む: { $value }

journal.cli.importer.tiktok.watched = 視聴した動画

journal.cli.importer.tiktok.zone = タイムゾーンがない時刻があります。ジャーナルはそれらの時刻をUTCとして扱うため、一部の項目は別の日になる場合があります。

journal.cli.importer.timestamp.confirm = タイムスタンプ{ $timestamp }を検出しました; --timestamp { $timestamp }または--autoを付けて再実行してください

journal.cli.importer.whatsapp.dates = このチャットでは日付がどのように書かれていますか？

journal.cli.importer.whatsapp.held = このチャットをすでにジャーナルに取り込んだことはありますか？ { $value }

journal.cli.importer.whatsapp.invalid = WhatsAppからテキストファイルとしてエクスポートしたチャット1件、または1件のチャットが入ったZIPを選んでください。

journal.cli.importer.whatsapp.legacy = これはテキストとして取り込んだのと同じチャットですか？ 同じ場合、一致するメッセージは元の送信時刻なしで今の場所に残ります。

journal.cli.importer.whatsapp.mixed = 日が先の日付と月が先の日付が混在しています。すべての日付に使う順序を1つ選んでください。その順序に合わない日付のメッセージは除外されます。

journal.cli.importer.whatsapp.notices = 除外したチャットの通知: { $value }

journal.cli.importer.whatsapp.omitted = エクスポートにメディアがなかったメッセージ: { $value }

journal.cli.importer.whatsapp.partial = 取り込めるのはこのファイル内のメッセージだけです。以前のメッセージが抜けている場合があります。

journal.cli.importer.whatsapp.photos = このチャットと一緒に含めた画像: { $value }

journal.cli.importer.whatsapp.skipped = 選択した日付の範囲外、または今日より後のメッセージ: { $value }

journal.cli.importer.whatsapp.untimed = 元の送信時刻なしで、すでにジャーナルにあるメッセージ: { $value }

journal.cli.importer.whatsapp.who = このチャットで自分の名前はどれですか？

journal.cli.importer.whatsapp.zone = このファイルにはタイムゾーンがありません。ジャーナルは{ $value }を使います。

journal.cli.setup.after.logout.keeps.running = ログアウトした後もジャーナルは実行を続け、このコンピューターが起動したときに一緒に起動します。そのため、セットアップでアカウントのlingeringをオンにしました。これにより、solstoneアプリを含むほかのバックグラウンドサービスも実行を続けます。lingeringをオフにするには: { $command }

journal.cli.setup.after.logout.stops = このコンピューターからログアウトするとジャーナルは停止し、再起動後はログインするまで停止したままです。実行を続けさせるには: { $command }

journal.cli.setup.clean.changed.during.service = サービスの削除中にインストールが変更されました

journal.cli.setup.clean.child.exited = サービスのアンインストールが終了コード{ $code }で終了しました

journal.cli.setup.clean.child.exited.detail = サービスのアンインストールが終了コード{ $code }で終了しました: { $detail }

journal.cli.setup.clean.child.timed.out = サービスのアンインストールが終了コード{ $code }で終了しました (タイムアウト)

journal.cli.setup.clean.child.timed.out.detail = サービスのアンインストールが終了コード{ $code }で終了しました (タイムアウト): { $detail }

journal.cli.setup.clean.config.invalid.toml = 構成ファイルは有効なTOMLではありません

journal.cli.setup.clean.config.io = 構成を読み取れませんでした: { $error }

journal.cli.setup.clean.config.missing.journal = 構成にjournalキーがありません

journal.cli.setup.clean.config.not.absolute = 構成のjournalパスが絶対パスではありません

journal.cli.setup.clean.config.not.string = 構成のjournal値が文字列ではありません

journal.cli.setup.clean.confirm.keep.header = 削除しないもの:

journal.cli.setup.clean.confirm.keep.journal = { $indent }- ジャーナル: { $path }

journal.cli.setup.clean.confirm.keep.macos.app = { $indent }- /Applications/solstone.app

journal.cli.setup.clean.confirm.keep.macos.permissions = { $indent }- macosのマイクまたは画面収録の権限

journal.cli.setup.clean.confirm.keep.macos.support = { $indent }- ~/Library/Application Support/solstone/ (上で削除と示したものを除く)

journal.cli.setup.clean.confirm.keep.python = { $indent }- 残っているpip、uv、またはpipxによるジャーナルのインストール

journal.cli.setup.clean.confirm.marker.absent = なし

journal.cli.setup.clean.confirm.header.remove = { $command }は、以下の[{ $remove_marker }]の項目を削除し、[{ $keep_marker }]の項目を保持する予定です。

journal.cli.setup.clean.confirm.note.remove = ジャーナル自体には触れません。いずれかのステップが失敗すると、クリーンアップは停止し、以降のステップはスキップされます。

journal.cli.setup.clean.confirm.header.none = { $command }で確認したところ、このインストールについて削除する項目は見つかりませんでした。以下の項目はすべて、すでに存在しないか、[{ $keep_marker }]と表示されています。

journal.cli.setup.clean.confirm.note.none = ジャーナル自体には触れません。いずれかのステップが失敗すると、クリーンアップは停止し、以降のステップはスキップされます。すべてのステップが成功すると、このインストールにはアンインストール済みの印が付きます。

journal.cli.setup.clean.confirm.marker.remove = 削除

journal.cli.setup.clean.confirm.marker.keep = 保持

journal.cli.setup.clean.confirm.row = { $indent }{ $marker } { $label }: { $target }

journal.cli.setup.clean.confirm.row.detail = { $indent }{ $marker } { $label }: { $target } ({ $detail })

journal.cli.setup.clean.confirm.label.service = バックグラウンドサービス

journal.cli.setup.clean.confirm.label.update.timer = 自動アップデートのタイマー

journal.cli.setup.clean.confirm.label.update.service = 自動アップデートのサービス

journal.cli.setup.clean.confirm.label.windows.task = スケジュールされたタスク

journal.cli.setup.clean.confirm.label.windows.resume.entry = サインイン再開の登録項目

journal.cli.setup.clean.confirm.label.windows.task.xml = バックグラウンドタスクの定義

journal.cli.setup.clean.confirm.label.windows.update.receipt = アップデートの控え

journal.cli.setup.clean.confirm.label.windows.resume.script = サインイン再開のスクリプト

journal.cli.setup.clean.confirm.label.windows.app.settings = journalアプリの設定

journal.cli.setup.clean.confirm.label.windows.app.settings.temp = journalアプリの一時的な設定

journal.cli.setup.clean.confirm.label.windows.app.icon = journalアプリのアイコン

journal.cli.setup.clean.confirm.label.windows.app.window = journalアプリのウィンドウのデータ

journal.cli.setup.clean.confirm.label.launcher = コマンドランチャー

journal.cli.setup.clean.confirm.label.launcher.older = 以前のコマンドランチャー

journal.cli.setup.clean.confirm.label.config = 構成

journal.cli.setup.clean.confirm.label.skills.state = skillの状態

journal.cli.setup.clean.confirm.label.skills.lock = skillのロック

journal.cli.setup.clean.confirm.label.setup.state = ジャーナルのセットアップ状態

journal.cli.setup.clean.confirm.label.rclone.cache = { $tool }のキャッシュ

journal.cli.setup.clean.confirm.label.recognition.files = 音声認識ファイルと文字認識ファイル

journal.cli.setup.clean.confirm.label.package.receipt = パッケージのインストールの控え

journal.cli.setup.clean.confirm.label.setup.backups = セットアップが作成したランチャーのバックアップ

journal.cli.setup.clean.confirm.label.agent.skill = エージェントのskill

journal.cli.setup.clean.confirm.target.windows.task = windowsのバックグラウンドタスク

journal.cli.setup.clean.confirm.detail.service.linux = サービスを停止して無効にします

journal.cli.setup.clean.confirm.detail.service.macos = サービスが読み込まれている場合は読み込みを解除し、そのplistファイルを削除します

journal.cli.setup.clean.confirm.detail.service.check = 実行中のサービスがないか確認し、あれば停止します

journal.cli.setup.clean.confirm.detail.updates.off = 自動アップデートをオフにします

journal.cli.setup.clean.confirm.detail.windows.task = タスクを停止して削除します

journal.cli.setup.clean.confirm.detail.clear.if.present = ある場合は消去します

journal.cli.setup.clean.confirm.reason.journal = ジャーナルの一部です

journal.cli.setup.clean.confirm.reason.other.install = 別のインストールがまだ使用しています

journal.cli.setup.clean.confirm.reason.other.install.unknown = ほかのインストールを確認できませんでした

journal.cli.setup.clean.confirm.reason.mismatch = インストールの確認で一致しませんでした

journal.cli.setup.clean.confirm.reason.service.step.skipped = バックグラウンドサービスとあわせてスキップします

journal.cli.setup.clean.confirm.reason.launcher.other = このインストールのランチャーではありません

journal.cli.setup.clean.confirm.reason.launcher.step.skipped = コマンドランチャーとあわせてスキップします

journal.cli.setup.clean.confirm.reason.worktree = gitワークツリー内のためスキップします

journal.cli.setup.clean.confirm.reason.skill.modified = このインストールのskillと内容が異なります

journal.cli.setup.clean.confirm.reason.skill.other = このインストールのskillではありません

journal.cli.setup.clean.confirm.reason.unverified = この項目を確認できませんでした; ステップが失敗する可能性があります

journal.cli.setup.clean.confirm.reason.not.folder = 通常のフォルダではありません

journal.cli.setup.clean.confirm.reason.not.file = ファイルがあるはずの場所です

journal.cli.setup.clean.confirm.service.unavailable = { $indent }サービスの場所は利用できません: { $error }

journal.cli.setup.clean.journal.line = ジャーナル: { $path }

journal.cli.setup.clean.no.binding = 完全なアンインストールを拒否しました: 引き継ぎ済みのインストールのアイデンティティがありません

journal.cli.setup.clean.no.owned.path = 管理対象のパスがありません

journal.cli.setup.clean.outcome.already.complete = 完全なアンインストールはすでに完了しています

journal.cli.setup.clean.outcome.cancelled = キャンセルされました

journal.cli.setup.clean.outcome.complete = 完全なアンインストール完了: 削除{ $removed }件、すでに存在しない{ $already_absent }件、保持{ $preserved }件、スキップ{ $skipped }件、失敗{ $failed }件

journal.cli.setup.clean.outcome.no.eligible = 削除対象のセットアップファイルはありません

journal.cli.setup.clean.outcome.not.tty = ttyではありません; 非対話で続行するには--yesを付けて再実行してください (キャンセルされました)

journal.cli.setup.clean.outcome.service.unavailable = サービスの場所は利用できません: { $error }

journal.cli.setup.clean.outcome.stopped.failed = 失敗したステップのあと、完全なアンインストールを停止しました

journal.cli.setup.clean.preflight.census.error = インストールのアイデンティティ棚卸しを読み取れません: { $error }

journal.cli.setup.clean.preflight.census.unreadable = インストールのアイデンティティ棚卸しを読み取れません

journal.cli.setup.clean.preflight.config.mismatch = 構成のジャーナルがインストールのアイデンティティと一致しません

journal.cli.setup.clean.preflight.failed = 完全なアンインストールの事前チェックに失敗しました: { $error }

journal.cli.setup.clean.preflight.overlap = アイデンティティの保存先が保護されたジャーナルと重なっています

journal.cli.setup.clean.preflight.prepared = インストールのアイデンティティは準備済みです

journal.cli.setup.clean.readmit.failed = サービスを削除したあと、インストールを再び受け入れられませんでした: { $error }

journal.cli.setup.clean.reason.journal.running = ジャーナルはまだ実行中です。journalアプリを終了するか、ターミナルでジャーナルを起動した場合は停止してから、このコマンドをもう一度実行してください

journal.cli.setup.clean.reason.manifest.preserved = ジャーナルのマニフェストは保持されます

journal.cli.setup.clean.reason.no.owned.path.known = 管理対象のパスは不明です

journal.cli.setup.clean.reason.no.owned.path.platform = このプラットフォームには管理対象のパスがありません

journal.cli.setup.clean.reason.preserved.mark = 保持: { $mark }

journal.cli.setup.clean.reason.preserved.non.dir = 保持されたディレクトリ以外の対象

journal.cli.setup.clean.reason.preserved.symlink = 保持されたシンボリックリンク

journal.cli.setup.clean.reason.service.guard.mismatch = サービスまたはラッパーの保護情報がこのインストールと一致しないため、削除しません

journal.cli.setup.clean.reason.skill.foreign = シンボリックリンクの対象が外部のものです

journal.cli.setup.clean.reason.skill.preserved = 自分のskillの内容は保持されています

journal.cli.setup.clean.reason.skipped.after.failure = 前の失敗のあと、このステップは実行されませんでした

journal.cli.setup.clean.reason.wrapper.cross.repo = エイリアスが{ $target }を指しているため、削除しません

journal.cli.setup.clean.reason.wrapper.dangling = エイリアスのリンク先が切れているため (対象{ $target }がありません)、削除しません

journal.cli.setup.clean.reason.wrapper.foreign = エイリアスが管理対象のシンボリックリンクではないため、削除しません

journal.cli.setup.clean.reason.wrapper.guard.mismatch = ラッパーの保護情報がこのインストールと一致しないため、削除しません

journal.cli.setup.clean.reason.wrapper.unexpected = 予期しないエイリアスの状態: { $state }

journal.cli.setup.clean.reason.wrapper.unknown = 不明

journal.cli.setup.clean.reason.wrapper.worktree = gitワークツリーからの操作は拒否されます

journal.cli.setup.clean.refusal.incompatible = --clean-uninstallは{ $flags }と同時に指定できません

journal.cli.setup.clean.refusal.jsonl = このバージョンでは--clean-uninstallのJSONL出力に対応していません。

journal.cli.setup.clean.refused = 完全なアンインストールを拒否しました: { $reason }

journal.cli.setup.clean.step.running = [ステップ{ $step }/{ $total }] { $name }のアンインストールを実行しています…

journal.cli.setup.error.home.dir = セットアップでホームディレクトリを特定できませんでした

journal.cli.setup.error.refused.before.mutation = solstone journal setup: 変更前に拒否されました: { $error }

journal.cli.setup.error.sign.in.windows.only = solstone journal setup: --initial-start-at-sign-inはWindowsでのみ利用できます

journal.cli.setup.host.journal.binding.changed = ジャーナルの紐付けが変更されました

journal.cli.setup.host.packaged.speech.unavailable = パッケージ済みの音声認識の証明は利用できません

journal.cli.setup.identity.adopted.no.marker = 引き継ぎ済みのレコードに引き継ぎのマーカーがありません

journal.cli.setup.identity.changed.retry = ジャーナルフォルダの変更中にインストールが変更されました; もう一度お試しください

journal.cli.setup.identity.executable.unavailable = 現在の実行ファイルは利用できません

journal.cli.setup.identity.finish.recovery.first = ジャーナルフォルダを変更する前に、セットアップまたは復旧を完了してください

journal.cli.setup.identity.finish.setup.first = フォルダを変更する前に、ジャーナルのセットアップを完了してください

journal.cli.setup.identity.foreign.artifacts = 既存のラッパーまたはサービス成果物が別のインストールに紐付いています

journal.cli.setup.identity.generation.decimal = 世代が正規の10進数ではありません

journal.cli.setup.identity.generation.nonzero = 世代は0以外である必要があります

journal.cli.setup.identity.generation.overflow = 世代がオーバーフローしました

journal.cli.setup.identity.generation.range = 世代が範囲外です

journal.cli.setup.identity.guard.duplicate = アイデンティティ保護情報{ $field }が重複しています

journal.cli.setup.identity.guard.incomplete = 成果物の保護情報が完全に一致するアイデンティティではありません

journal.cli.setup.identity.guard.invalid = アイデンティティ保護情報{ $field }が無効です

journal.cli.setup.identity.guard.mismatch = 成果物の保護情報がアイデンティティと一致しません

journal.cli.setup.identity.guard.missing = アイデンティティ保護情報の項目が不完全です

journal.cli.setup.identity.guard.root.mismatch = 成果物の保護情報が受け入れ済みのルートと一致しません

journal.cli.setup.identity.guarded.no.record = 既存のラッパーまたはサービス成果物は保護されていますが、アイデンティティの保存先に一致するインストールレコードがありません

journal.cli.setup.identity.home.unset = HOMEが設定されていません

journal.cli.setup.identity.io.create.home = セットアップ用ホームディレクトリを作成できませんでした: { $error }

journal.cli.setup.identity.legacy.manifest.invalid = 以前の形式のマニフェストの証拠の形式が正しくないか、読み取れません

journal.cli.setup.identity.legacy.needs.manifest = 以前の形式の成果物には、プロバイダー指定のない有効なschema-v1マニフェストが必要です

journal.cli.setup.identity.namespace.mismatch = 名前空間のレコードがそのルート名前空間と一致しません

journal.cli.setup.identity.no.bootstrap.evidence = 既存の成果物に有効なブートストラップの証拠がありません

journal.cli.setup.identity.not.found = インストールのアイデンティティが存在しません

journal.cli.setup.identity.owner.root.changed = ロック中に所有元の受け入れ判定ルートが変更されました

journal.cli.setup.identity.path.outside = PATHがV2インストールの外に解決されます

journal.cli.setup.identity.prepared.uninstall = 準備済みのアイデンティティはアンインストールできません

journal.cli.setup.identity.provider.app.dir = インストールプロバイダーのベースにアプリケーションディレクトリがありません

journal.cli.setup.identity.provider.parent = インストールプロバイダーのベースに親ディレクトリがありません

journal.cli.setup.identity.record.stage.malformed = レコードの段階の形式が正しくありません

journal.cli.setup.identity.record.stage.stale = 古くなったレコードの段階が名前と一致しません

journal.cli.setup.identity.root.unavailable = インストールルートは利用できません

journal.cli.setup.identity.tombstoned.no.marker = 削除の印付きレコードに引き継ぎのマーカーがありません

journal.cli.setup.identity.uncertain.artifacts = 成果物の紐付けが不正またはあいまいです

journal.cli.setup.identity.windows.path.odd = Windowsのパスのバイト数が奇数です

journal.cli.setup.identity.windows.platform.mismatch = 所有元のプラットフォームがこのWindowsビルドと一致しません

journal.cli.setup.identity.wrapper.journal.unsafe = 実際に使われるジャーナルのパスは、管理対象のラッパー内で安全に表現できません

journal.cli.setup.narrate.artifacts.header = 成果物:

journal.cli.setup.narrate.artifacts.none = { $indent }なし

journal.cli.setup.narrate.close.finish.unix = セットアップを完了するには: solstone journal open /init

journal.cli.setup.narrate.close.finish.url = セットアップを完了するには: { $url }/init

journal.cli.setup.narrate.close.open.unix = ジャーナルを開く: solstone journal open

journal.cli.setup.narrate.close.open.url = ジャーナルを開く: { $url }

journal.cli.setup.narrate.close.skip.service.unix = ジャーナルが起動したら、次のコマンドで開いてください: solstone journal open

journal.cli.setup.narrate.close.skip.service.url = ジャーナルが起動したら、{ $url }で開いてください

journal.cli.setup.narrate.complete.counts = { $total }個中{ $skipped }個のステップが完了済み; { $ran }個を実行しました

journal.cli.setup.narrate.complete.installed = solstoneがインストールされました。

journal.cli.setup.narrate.complete.set.up = solstoneのセットアップが完了しました。

journal.cli.setup.narrate.model.recovery.direct = モデルのインストールが完了しませんでした。{ $journal } install-models --variant { $variant }を実行し、その後{ $journal } setupを実行してください。

journal.cli.setup.narrate.model.recovery.installer = モデルのインストールが完了しませんでした。{ $journal } install-models --variant { $variant }を実行してください。

journal.cli.setup.narrate.prior.clean.force = solstone journal setupは前回{ $completed_at }に正常に完了しました; すべてのステップを再実行します (--force)。

journal.cli.setup.narrate.prior.clean.verify = solstone journal setupは前回{ $completed_at }に正常に完了しました; 現在の状態を確認しています。

journal.cli.setup.narrate.prior.force.hint = すべてのステップを無条件に再実行するには--forceを使ってください。

journal.cli.setup.narrate.prior.incomplete.header = solstone journal setupの前回の実行 ({ $started_at })で、次のステップが未完了でした:

journal.cli.setup.narrate.prior.incomplete.hint = 再実行すると、状態を確認し、未完了のステップをもう一度実行します。

journal.cli.setup.narrate.prior.incomplete.item = { $indent }- { $name } (失敗)

journal.cli.setup.narrate.sol.keeps.journal = このMac上のsolstoneがこのジャーナルをすでに管理しているため、セットアップはバックグラウンドランチャーをインストールしませんでした。{ $line_break }何かおかしい場合はsolstone journal doctorを実行してください。

journal.cli.setup.narrate.step.failed = solstone journal setup: { $name }に失敗しました: { $message }

journal.cli.setup.narrate.step.running = [ステップ{ $index }/{ $total }] { $name }を実行しています…

journal.cli.setup.narrate.step.running.command = [ステップ{ $index }/{ $total }] { $name }を実行しています: { $command }

journal.cli.setup.narrate.step.skipped = [ステップ{ $index }/{ $total }] { $name }をスキップしました: { $reason }

journal.cli.setup.parser.cwd = 現在のディレクトリを特定できませんでした: { $error }

journal.cli.setup.parser.path.empty = { $journal_flag }は空にできません

journal.cli.setup.parser.path.encoding = { $journal_flag }を解決できませんでした: パスが{ $encoding }ではありません

journal.cli.setup.parser.path.resolve = { $journal_flag }を解決できませんでした: { $error }

journal.cli.setup.parser.port = { $port_flag }は{ $range }の範囲内である必要があります (入力値: { $value })

journal.cli.setup.parser.sign.in.encoding = 引数{ $sign_in_flag }: { $on_value }または{ $off_value }を指定してください

journal.cli.setup.parser.sign.in.invalid = 引数{ $sign_in_flag }: 無効な選択です: { $value } ({ $choices }から選んでください)

journal.cli.setup.parser.sign.in.repeated = 引数{ $sign_in_flag }: 複数回指定できません

journal.cli.setup.parser.timeout = 引数{ $timeout_flag }: 無効な整数値です

journal.cli.setup.parser.unknown = 認識できない引数です

journal.cli.setup.parser.variant = 引数{ $variant_flag }: 無効な選択です: { $value } ({ $choices }から選んでください)

journal.cli.setup.path.added = path: ~/.local/binをシェルのPATHに追加しました

journal.cli.setup.path.added.restart = path: ~/.local/binをシェルのPATHに追加しました。反映するにはシェルを再起動するか、'exec $SHELL -l'を実行してください

journal.cli.setup.path.already = path: ~/.local/binはすでにPATHに含まれています

journal.cli.setup.path.manual = path: ~/.local/binをPATHに自動では追加できませんでした。この行をシェルのrcに手動で追加してください: export PATH="$HOME/.local/bin:$PATH"

journal.cli.setup.path.windows = Windowsパッケージではsolstoneを直接使えるため、POSIXのPATHラッパーはインストールされませんでした。

journal.cli.setup.plan.brain = このコンピューターでローカルモデルを実行できる場合はローカルプロバイダーのオプションを設定し、妨げるものがなければブートストラップします

journal.cli.setup.plan.doctor = 実行予定: { $binary } journal doctor --readiness

journal.cli.setup.plan.heading.dry.run = セットアップ予行:

journal.cli.setup.plan.heading.explain = セットアッププラン:

journal.cli.setup.plan.identity.admission = アイデンティティの受け入れ判定: 変更を行うセットアップステップの前に実行予定

journal.cli.setup.plan.install.models = 実行予定: { $binary } journal install-models --variant { $variant }

journal.cli.setup.plan.journal = { $indent }ジャーナル: { $path } ({ $source })

journal.cli.setup.plan.mode = { $indent }モード: { $mode }

journal.cli.setup.plan.model.download.default = { $indent }モデルのダウンロード: セットアップの時間制限なし (デフォルト)

journal.cli.setup.plan.port = { $indent }ポート: { $value } ({ $source })

journal.cli.setup.plan.service = ジャーナルサービスをインストールして起動する予定

journal.cli.setup.plan.skills.journal = 実行予定: { $binary } skills install --project { $journal } --agent all

journal.cli.setup.plan.skills.user = 実行予定: { $binary } skills install --agent all

journal.cli.setup.plan.source.checkout.false = { $indent }Gitのチェックアウト: False

journal.cli.setup.plan.source.checkout.true = { $indent }Gitのチェックアウト: True

journal.cli.setup.plan.step.header = [ステップ{ $index }/{ $total }] { $name }

journal.cli.setup.plan.step.timeout = { $indent }step_timeout_seconds: { $value } ({ $source })

journal.cli.setup.plan.variant = { $indent }variant: { $value } ({ $source })

journal.cli.setup.plan.wrapper.unix = 管理対象のsolstoneおよびjournalラッパーを同一プロセス内で準備予定

journal.cli.setup.plan.wrapper.windows = POSIXラッパーの準備をスキップ予定; Windowsパッケージではコマンドを直接使えます

journal.cli.setup.plan.write.config = 書き込み予定: { $path }

journal.cli.setup.prompt.existing.journal = { $path }にはすでにジャーナルデータがあります; 続行しますか？ [y/N]:

journal.cli.setup.prompt.proceed = 続行しますか？ [y/N]:

journal.cli.setup.retarget.config.unreadable = 保存済みのジャーナル設定を読み取れませんでした: { $error }

journal.cli.setup.retarget.rollback.failed = セットアップに失敗し、以前保存されていたジャーナルの紐付けを復元できませんでした: { $error }

journal.cli.setup.service.restart.exited = サービスの再起動が終了コード{ $code }で終了しました

journal.cli.setup.warning.launcher.ownership = 警告: solstoneランチャーの所有権を調べられませんでした: { $error }

journal.cli.setup.warning.manifest = 警告: セットアップのマニフェストを書き込めませんでした: { $error }

journal.cli.setup.warning.package.receipt = solstone journal setup: 警告: パッケージの控えが書き込まれませんでした: { $error }

journal.cli.setup.wrapper.retired.note = 古いバージョンのコマンドラインツールを削除しました; バックアップは~/.local/share/solstone/setup-backupsにあります

journal.cli.setup.wrapper.skip.path = --skip-pathが選択されたため、シェルのログインファイルは変更しませんでした

journal.cli.speakers.backfill.error.flags.mismatch = 操作{ $operation_id }の不変の未処理分処理フラグが一致しません: 想定commit={ $expected_commit } reattribute={ $expected_reattribute } accumulation={ $expected_accumulation }、取得commit={ $got_commit } reattribute={ $got_reattribute } accumulation={ $got_accumulation }

journal.cli.speakers.backfill.error.invalid.flags = 無効な未処理分処理フラグ: { $detail }

journal.cli.speakers.backfill.error.journal.root = ジャーナルのルートの受け入れ判定に失敗しました: { $error }

journal.cli.speakers.backfill.error.ledger = 台帳の操作に失敗しました: { $error }

journal.cli.speakers.backfill.error.lock = 未処理分処理の実行ロックに失敗しました: { $error }

journal.cli.speakers.backfill.error.not.found = 未処理分処理の操作が見つかりません: { $id }

journal.cli.speakers.backfill.error.scan = 未処理分処理のスキャンに失敗しました: { $error }

journal.cli.speakers.owner.voice.error.identity.invalid = 設定された所有者のアイデンティティは受け入れられていません

journal.cli.speakers.owner.voice.error.no.candidate = 利用できる候補がありません

journal.cli.speakers.owner.voice.error.no.saved.voice = 保存済みの所有者の声がありません

journal.cli.speakers.owner.voice.error.stale.candidate = 候補のバージョンが一致しないか、世代が古くなっています

journal.cli.speakers.pool.error.centroid.width = 話者の候補一覧のセントロイド幅が一致しません

journal.cli.speakers.pool.error.lock = 話者の候補一覧のロックに失敗しました: { $error }

journal.cli.speakers.pool.error.read = 話者の候補一覧の読み取りに失敗しました: { $error }

journal.cli.speakers.pool.error.write = 話者の候補一覧の書き込みに失敗しました: { $error }

journal.cli.speakers.pool.refusal.days.unreadable = 声の一覧の遅れを取り戻す処理を拒否しました: ジャーナルの日付を一覧表示できませんでした

journal.cli.speakers.pool.refusal.format.unsupported = 声の一覧の遅れを取り戻す処理を拒否しました: 声の一覧はこのバージョンでは追加できない形式です

journal.cli.speakers.pool.refusal.lock.timeout = 声の一覧の遅れを取り戻す処理を拒否しました: 声の一覧のロックがタイムアウトしました

journal.cli.speakers.pool.refusal.lock.timeout.kept = 声の一覧の遅れを取り戻す処理を拒否しました: 声の一覧のロックがタイムアウトしました; 追加された分は残っています

journal.cli.speakers.pool.refusal.pool.unreadable = 声の一覧の遅れを取り戻す処理を拒否しました: 声の一覧を読み取れませんでした

journal.cli.speakers.pool.refusal.pool.write.failed = 声の一覧の遅れを取り戻す処理を拒否しました: 声の一覧を書き込めませんでした

journal.cli.speakers.pool.refusal.pool.write.failed.kept = 声の一覧の遅れを取り戻す処理を拒否しました: 声の一覧を書き込めませんでした; 追加された分は残っています

journal.cli.speakers.pool.refusal.progress.invalid = 声の一覧の遅れを取り戻す処理を拒否しました: 進行状況ファイルが無効です; ジャーナルからawareness/speaker_candidates_backfill.jsonを削除すると、安全に最初からやり直せます

journal.cli.speakers.pool.refusal.progress.unreadable = 声の一覧の遅れを取り戻す処理を拒否しました: 進行状況ファイルを読み取れませんでした; ジャーナルのawarenessフォルダが読み取れることを確認してください

journal.cli.speakers.pool.refusal.progress.write.failed = 声の一覧の遅れを取り戻す処理を拒否しました: 進行状況ファイルを書き込めませんでした

journal.cli.speakers.pool.refusal.progress.write.failed.kept = 声の一覧の遅れを取り戻す処理を拒否しました: 進行状況ファイルを書き込めませんでした; 追加された分は残っています

journal.cli.think.activity.blocked = アクティビティはブロックされています

journal.cli.think.activity.body.data = このアクティビティの元は、からだのデータである{ $provider }のワークアウトです; これ以上の処理は行われません。

journal.cli.think.activity.day.missing = アクティビティの日付ファイルがありません: { $path }

journal.cli.think.activity.fingerprint.failed = アクティビティ入力のフィンガープリントを作成できません

journal.cli.think.activity.malformed = 分野の宣言の形式が正しくありません。修正してから、{ $reactivate_flag }を付けて再試行してください。

journal.cli.think.activity.missing = 対象の分野がありません。宣言を復元したあと、{ $reactivate_flag }を付けて再試行してください; そうでない場合は元の区間を再分類してください。

journal.cli.think.activity.muted.blocked = 対象の分野は一時停止中です。一時停止を解除してから、ブロックされたアクティビティを{ $reactivate_flag }で再試行してください。

journal.cli.think.activity.muted.retry = 対象の分野は一時停止中です。未完了のアクティビティ処理を再開するには、一時停止を解除してください。

journal.cli.think.activity.owner.field.held = アクティビティの出力は所有元が保持しています

journal.cli.think.activity.pending = アクティビティの再試行待ち

journal.cli.think.activity.read.blocked = 分野の宣言を読み取れませんでした。アクセスを復元したあと、ブロックされたアクティビティを{ $reactivate_flag }で再試行してください。

journal.cli.think.activity.read.retry = 分野の宣言を読み取れませんでした。未完了のアクティビティは自動で再試行します。

journal.cli.think.activity.record.missing = この分類のアクティビティ項目が存在しません。宣言を修正してから、元の区間を再処理してください。

journal.cli.think.activity.repair.required = 修復が必要です

journal.cli.think.activity.replaced = 対象の分野が置き換えられました。元の区間を再分類してください; 古い結果を置き換え後の分野に適用することはできません。

journal.cli.think.activity.retry.identity = アクティビティ処理の識別子が一致しません

journal.cli.think.activity.retry.kind = アクティビティ処理ではありません

journal.cli.think.activity.retry.muted = アクティビティの分野が一時停止中です

journal.cli.think.activity.routing = 宣言を修正してから、この元の区間を再処理してください。

journal.cli.think.activity.row.missing = アクティビティの行がありません: { $path }

journal.cli.think.activity.settled = { $facet }/{ $activity }は確定しました: このアクティビティの元は、からだのデータである{ $provider }のワークアウトです; これ以上の処理は行われません。

journal.cli.think.activity.state = アクティビティの状態を保存できませんでした: { $error }

journal.cli.think.activity.state.segment = { $segment }: アクティビティの状態を保存できませんでした: { $error }

journal.cli.think.activity.work.malformed = アクティビティ処理の形式が正しくありません: { $path }

journal.cli.think.activity.work.pending = アクティビティ処理が保留中: { $failures }

journal.cli.think.activity.work.running = 前のアクティビティ入力がまだ実行中です

journal.cli.think.activity.work.unreadable = アクティビティ処理{ $path }を読み取れません: { $error }

journal.cli.think.activity.work.version = 対応していないアクティビティ処理バージョンです

journal.cli.think.argument.integer = 引数{ $option }: 無効な整数値です

journal.cli.think.argument.unknown = 認識できない引数: { $argument }

journal.cli.think.argument.value = 引数{ $option }: 1個の引数が必要です

journal.cli.think.cancelled = 思考がキャンセルされました

journal.cli.think.daily.blockers.more = { $names }、ほか{ $count }件

journal.cli.think.daily.incomplete = { $units ->
   *[other] { $blockers ->
       *[other] { $phase } (1日単位の処理{ $units }件が未完了; 区間のブロッカー{ $blockers }件が残っています{ $details })
    }
}

journal.cli.think.daily.incomplete.record = { $phase } (1日単位の処理{ $units }件が未完了; 区間のブロッカー{ $blockers }件が残っています{ $details })

journal.cli.think.daily.inputs.changed = 1日全体の処理中に元の入力が変更されました

journal.cli.think.daily.location.packet = 日次の位置情報の再利用に保存済みパケットがありません

journal.cli.think.daily.location.read = 日次の位置情報を読み取れませんでした

journal.cli.think.daily.snapshot.changed = 準備前に日次の証拠が変更されました

journal.cli.think.daily.snapshot.changed.after = 準備中に日次の証拠またはコントラクトが変更されました

journal.cli.think.daily.snapshot.freeze = 日次の入力を準備できませんでした: { $error }

journal.cli.think.daily.snapshot.parent = 処理モジュールルートに親ディレクトリがありません

journal.cli.think.daily.snapshot.removed = 準備中に日次の処理モジュールが外されました

journal.cli.think.error = { $command }: { $message }

journal.cli.think.error.with.log = { $primary }; { $log }

journal.cli.think.health.day.invalid = 日付{ $day }は無効です; 想定形式: { $date_format }

journal.cli.think.health.directory = ディレクトリ{ $path }を読み取れません: { $detail }

journal.cli.think.health.marker = システムの状態マーカーエラー: { $detail }

journal.cli.think.health.marker.atomic = システムの状態マーカーの反映に失敗しました: { $error }

journal.cli.think.health.marker.fingerprint = システムの状態マーカーのフィンガープリント読み取りに失敗しました: { $detail }

journal.cli.think.health.marker.io = { $path }でシステムの状態マーカーのI/Oに失敗しました: { $error }

journal.cli.think.health.marker.lock = システムの状態マーカーのロックに失敗しました: { $error }

journal.cli.think.health.marker.malformed = システムの状態マーカーの形式が正しくありません: { $path }

journal.cli.think.health.marker.stream = ストリームの状態マーカーの形式が正しくありません

journal.cli.think.health.metadata = ファイルメタデータ{ $path }を読み取れません: { $detail }

journal.cli.think.health.progress.unreadable = 区間の進行状況に読み取れないレコードが含まれています

journal.cli.think.health.read = ジャーナルのI/Oエラー: { $detail }

journal.cli.think.health.source = 状態ログのソースエラー: { $detail }

journal.cli.think.help = usage: { $syntax }

journal.cli.think.host.sense.missing = ホスト型のSense実行プログラムは利用できません

journal.cli.think.intent.gone = 破壊的な依頼はもう待機中ではありません

journal.cli.think.log.activity.join = { $command }: 遅れて届いた{ $day }/{ $segment }が実行中のアクティビティに合流しました

journal.cli.think.log.activity.no.advance = { $command }: { $day }/{ $segment }はリアルタイムのアクティビティ状態を進めません

journal.cli.think.log.activity.replay = { $command }: 遅れて届いた{ $day }/{ $segment }をストリームの日付で処理し直します

journal.cli.think.log.activity.turn = 順番を確保できないまま、{ $stream }のアクティビティ状態を進めています: { $error }

journal.cli.think.log.budget = 思考の結果が動作ログのレコード上限を超えています

journal.cli.think.log.cadence.read = 頻度の状態の読み込みに失敗しました: { $error }

journal.cli.think.log.cadence.set.aside = 頻度の状態の読み込みに失敗しました: 破損した成果物を別に取り分けました

journal.cli.think.log.daily.search = 日次の思考の前に検索処理を調べられませんでした: { $error }

journal.cli.think.log.day.format = 日付は{ $date_format }である必要があります

journal.cli.think.log.day.local = 無効なローカルの日付です

journal.cli.think.log.display.metadata = { $path }の表示メタデータを保存できませんでした: { $error }

journal.cli.think.log.failed = 思考の実行ログ{ $path }でエラーが発生しました: { $detail }

journal.cli.think.log.failure.lock = 思考の実行ログの失敗ロックが破損扱いです

journal.cli.think.log.held.release = { $segment }の保留中の{ $name }を解除できませんでした: { $error }

journal.cli.think.log.lock = 思考の実行ログのロックが破損扱いです

journal.cli.think.log.name.answers = 名前の回答: 変更{ $answers }件、再判定したアクティビティ{ $judged }件、変更{ $changed }件、待機中{ $waiting }件

journal.cli.think.log.provider = { $left ->
   *[other] 思考プロバイダーは利用できません; 区間{ $left }個が次回の実行を待っています
}

journal.cli.think.log.provider.record = 思考プロバイダーは利用できません; 区間{ $left }個が次回の実行を待っています

journal.cli.think.log.reconciliation = 再試行の照合に失敗しました: { $error }

journal.cli.think.log.segment.turn = 順番を確保できないまま、{ $day }/{ $segment }を思考しています: { $error }

journal.cli.think.log.work.discovery = 処理の発見: { $days }日中{ $inspected }日を{ $elapsed } msで走査し、順番待ちに入れるタスク{ $handed }件に優先順位を付けました

journal.cli.think.markdown.entities = Senseエンティティ

journal.cli.think.markdown.entity = { $kind }: { $name } (役割={ $role }、ソース={ $source }): { $context }

journal.cli.think.markdown.object.both = { $frames ->
   *[other] { $photos ->
       *[other] { $class }: 画面の画像{ $frames }枚と写真{ $photos }枚
    }
}

journal.cli.think.markdown.object.both.maximum = { $frames ->
   *[other] { $photos ->
       *[other] { $class }: 画面の画像{ $frames }枚と写真{ $photos }枚 (同時最大{ $most })
    }
}

journal.cli.think.markdown.object.frames = { $frames ->
   *[other] { $class }: 画面の画像{ $frames }枚
}

journal.cli.think.markdown.object.frames.maximum = { $frames ->
   *[other] { $class }: 画面の画像{ $frames }枚 (同時最大{ $most })
}

journal.cli.think.markdown.object.photos = { $photos ->
   *[other] { $class }: 写真{ $photos }枚
}

journal.cli.think.markdown.object.photos.maximum = { $photos ->
   *[other] { $class }: 写真{ $photos }枚 (同時最大{ $most })
}

journal.cli.think.markdown.objects = オブジェクト

journal.cli.think.markdown.partial.counts = 含めなかったもの: { $details }

journal.cli.think.markdown.partial.input = 含めなかったもの: 一部の入力が収まりませんでした。この結果は入力の一部から作成されました。

journal.cli.think.markdown.partial.story = このまとめの文章と、一緒に保存されたものは、アクティビティの全体ではなく一部から作成されました。

journal.cli.think.markdown.quotes = 引用

journal.cli.think.markdown.sense.entities = ### エンティティ

journal.cli.think.markdown.sense.facets = ### 分野

journal.cli.think.markdown.sense.record = ## Sense: { $kind }

journal.cli.think.markdown.sense.speakers = **話者:** { $names }

journal.cli.think.markdown.speaker = 話者{ $number }

journal.cli.think.markdown.terminal.clock = { $clock } · ターミナル

journal.cli.think.markdown.terminal.notice = ターミナルに表示されたテキストです。これは見えていた内容を示すもので、読んだこと、入力したこと、行ったことを示すものではありません。パスワードやそのほかの秘密情報の伏せ字処理はベストエフォートです; 画面の説明から除外したものも、このテキストからは削除されません。

journal.cli.think.markdown.topics = トピック

journal.cli.think.outcome.completed = { $command }: { $count }件完了

journal.cli.think.outcome.failed = { $command }: { $count }件失敗

journal.cli.think.phase.daily.prerequisites = 日次の処理は区間の前提条件を待っています

journal.cli.think.phase.exit = 終了コード{ $code }

journal.cli.think.phase.segment.prerequisites = 区間の前提条件が変更されました

journal.cli.think.plan.activity.count = 区間: { $segments }

journal.cli.think.plan.activity.empty = アクティビティの種類'{ $kind }'に一致するエージェントはありません

journal.cli.think.plan.activity.heading = { $operation ->
    [refresh] 日付{ $day } { $activity_flag } { $activity } { $facet_flag } { $facet } (更新)
   *[ordinary] 日付{ $day } { $activity_flag } { $activity } { $facet_flag } { $facet }
}

journal.cli.think.plan.activity.missing = アクティビティが見つかりません: { $day }の分野'{ $facet }'の{ $activity }

journal.cli.think.plan.activity.type = 種類:     { $kind }

journal.cli.think.plan.cadence = 日付{ $day }: 頻度指定エージェント

journal.cli.think.plan.cadence.fire = { $segments ->
   *[other] { $activities ->
       *[other] 実行  { $name }: 期間: 区間{ $segments }個、アクティビティ{ $activities }件
    }
}

journal.cli.think.plan.cadence.fire.record = 実行  { $name }: 期間: 区間{ $segments }個、アクティビティ{ $activities }件

journal.cli.think.plan.cadence.idle = 処理なし { $name }: 前回の定期実行以降の新しい処理はありません

journal.cli.think.plan.cadence.skip = スキップ  { $name }: 間隔未経過 ({ $seconds }秒 < { $minutes }分)

journal.cli.think.plan.day = 日付{ $day }

journal.cli.think.plan.day.refresh = 日付{ $day } (更新)

journal.cli.think.plan.day.segment = 日付{ $day } 区間{ $segment }

journal.cli.think.plan.day.segment.refresh = 日付{ $day } 区間{ $segment } (更新)

journal.cli.think.plan.empty.cadence = スケジュール{ $cadence }のプロンプトはありません

journal.cli.think.plan.empty.weekly = スケジュール{ $weekly }のプロンプトはありません

journal.cli.think.plan.flush = 日付{ $day } { $flush_flag } 区間{ $segment }

journal.cli.think.plan.flush.empty = 区間を閉じる処理の対象エージェントはありません

journal.cli.think.plan.flush.talent = { $kind ->
    [generate] 生成  { $name }
   *[agent] エージェント  { $name }
}

journal.cli.think.plan.idle = 操作なしの区間: スタブのみ書き込む ({ $refresh_flag }指定時を除く)

journal.cli.think.plan.muted = 一時停止中の分野の{ $name }をスキップ: { $facets }

journal.cli.think.plan.no.active = アクティブな分野がないため、{ $name }をスキップ

journal.cli.think.plan.orchestrator = Senseオーケストレーター (線形):

journal.cli.think.plan.post.indexer = 後処理: { $command }

journal.cli.think.plan.post.stats = 後処理: { $command }

journal.cli.think.plan.pre = 前処理:  { $command } { $day } { $jobs_flag } { $jobs }

journal.cli.think.plan.priority = 優先度{ $priority }:

journal.cli.think.plan.reprocess = { $count ->
   *[other] 日付{ $day }: 区間{ $count }個を再処理
}

journal.cli.think.plan.reprocess.record = 日付{ $day }: 区間{ $count }個を再処理

journal.cli.think.plan.schedule.empty = スケジュール{ $schedule }のプロンプトはありません

journal.cli.think.plan.segment.row = [{ $index }/{ $total }] { $segment } ({ $start }-{ $end }) stream={ $stream }

journal.cli.think.plan.skip = スキップ { $name }: アクティビティなし: { $facets }

journal.cli.think.plan.state = アクティビティの状態マシン: 区間ごとに更新

journal.cli.think.plan.step.entities = { $presence ->
    [existing] { $step }. { $name } ({ $kind }/{ $format })(既存): 操作なし以外では常に実行
    [new] { $step }. { $name } ({ $kind }/{ $format })(新規): 操作なし以外では常に実行
   *[plain] { $step }. { $name } ({ $kind }/{ $format }): 操作なし以外では常に実行
}

journal.cli.think.plan.step.possible = { $presence ->
    [existing] { $step }. { $name } ({ $kind }/{ $format })(既存): 発話の文字起こしがある場合 (区間の条件にはなりません)
    [new] { $step }. { $name } ({ $kind }/{ $format })(新規): 発話の文字起こしがある場合 (区間の条件にはなりません)
   *[plain] { $step }. { $name } ({ $kind }/{ $format }): 発話の文字起こしがある場合 (区間の条件にはなりません)
}

journal.cli.think.plan.step.screen = { $presence ->
    [existing] { $step }. { $name } ({ $kind }/{ $format })(既存): { $recommend_screen_record }の場合
    [new] { $step }. { $name } ({ $kind }/{ $format })(新規): { $recommend_screen_record }の場合
   *[plain] { $step }. { $name } ({ $kind }/{ $format }): { $recommend_screen_record }の場合
}

journal.cli.think.plan.step.sense = { $presence ->
    [existing] { $step }. { $name } ({ $kind }/{ $format })(既存): 必須
    [new] { $step }. { $name } ({ $kind }/{ $format })(新規): 必須
   *[plain] { $step }. { $name } ({ $kind }/{ $format }): 必須
}

journal.cli.think.plan.step.speaker.voices = { $presence ->
    [existing] { $step }. { $name } ({ $kind }/{ $format })(既存): 音声の埋め込みベクトルがある場合
    [new] { $step }. { $name } ({ $kind }/{ $format })(新規): 音声の埋め込みベクトルがある場合
   *[plain] { $step }. { $name } ({ $kind }/{ $format }): 音声の埋め込みベクトルがある場合
}

journal.cli.think.plan.table.facet = { $row ->
    [generator_existing] 生成  { $name }/{ $facet } (既存)
    [generator_new] 生成  { $name }/{ $facet } (新規)
    [generator_plain] 生成  { $name }/{ $facet }
    [agent_existing] エージェント  { $name }/{ $facet } (既存)
    [agent_new] エージェント  { $name }/{ $facet } (新規)
   *[agent_plain] エージェント  { $name }/{ $facet }
}

journal.cli.think.plan.table.talent = { $row ->
    [generator_existing] 生成  { $name } (既存)
    [generator_new] 生成  { $name } (新規)
    [generator_plain] 生成  { $name }
    [agent_existing] エージェント  { $name } (既存)
    [agent_new] エージェント  { $name } (新規)
   *[agent_plain] エージェント  { $name }
}

journal.cli.think.plan.total = { $total ->
   *[other] 合計: エージェント{ $total }件
}

journal.cli.think.plan.total.record = 合計: エージェント{ $total }件

journal.cli.think.plan.weekly = 日付{ $day }: 週次エージェント

journal.cli.think.preflight.disk = ジャーナルがあるディスクの空き容量が不足しています ({ $detail })。修復方法: そのディスクの空き容量を増やしてから、ジャーナルをもう一度起動してください。

journal.cli.think.preflight.held = { $reason }: { $role_key }{ $role } { $pid_key }{ $pid } { $time_key }{ $started } { $generation_key }{ $generation } { $age_key }{ $age }; 管理された経路を使うか、そのプロセスを正常に停止してください

journal.cli.think.preflight.held.unavailable = { $reason }: { $owner }; 管理された経路を使うか、現在のプロセスを正常に停止してください

journal.cli.think.priority.environment = 無効な処理優先度: { $error }

journal.cli.think.priority.syntax = 無効な処理優先度; 区分1～6とソース時刻が必要です

journal.cli.think.repair.segment.missing = 修復対象の区間がありません

journal.cli.think.reprocess.record = 再処理の結果を残せませんでした: { $error }

journal.cli.think.retry.activity.changed = アクティビティの再試行許可が変更されました

journal.cli.think.retry.activity.released = アクティビティはもう取り分けられていません

journal.cli.think.retry.daily.changed = 日次の再試行許可が変更されました

journal.cli.think.retry.daily.missing = 日次の許可がありません

journal.cli.think.retry.daily.released = 1日単位の処理はもう保留中ではありません

journal.cli.think.retry.daily.terminal.missing = 日次の完了レコードがありません

journal.cli.think.retry.daily.unresolved = 日次の再試行がまだ解決されていません

journal.cli.think.retry.daily.unused = 日次の書き込み側が再試行許可を使用しませんでした

journal.cli.think.retry.day.mismatch = 再試行の日付が一致しません

journal.cli.think.retry.evidence.missing = 再試行の証拠がありません

journal.cli.think.retry.permission.changed = 再試行許可が変更されました

journal.cli.think.retry.raw.coordinate.invalid = ネイティブ再試行の座標が無効です

journal.cli.think.retry.raw.coordinate.utf8 = UTF-8ではない再試行の座標です

journal.cli.think.retry.raw.fingerprint.invalid = ネイティブ失敗入力のフィンガープリントの形式が正しくありません

journal.cli.think.retry.raw.handler.missing = ネイティブ失敗にハンドラーがありません

journal.cli.think.retry.raw.header.incomplete = ネイティブ処理のヘッダーが不完全です

journal.cli.think.retry.raw.header.kind = ネイティブ処理のヘッダーがオブジェクトではありません

journal.cli.think.retry.raw.kind = ネイティブ解析ではありません

journal.cli.think.retry.raw.parent.missing = ネイティブ出力に親がありません

journal.cli.think.retry.raw.permission.unused = ネイティブの書き込み側が再試行許可を使用しませんでした

journal.cli.think.retry.raw.receipt.changed = ネイティブの完了の控えが変更されました

journal.cli.think.retry.raw.receipt.missing = ネイティブの完了の控えがありません

journal.cli.think.retry.raw.receipt.unpublished = ネイティブの書き込み側がこの再試行の完了の控えをまだ反映していません

journal.cli.think.retry.raw.receipt.unreadable = ネイティブの完了の控えを読み取れません

journal.cli.think.retry.raw.record.malformed = ネイティブ処理のレコードの形式が正しくありません

journal.cli.think.retry.raw.released = ネイティブ出力はもう保留中ではありません

journal.cli.think.retry.raw.schema.unknown = ネイティブ処理のスキーマが認識できません

journal.cli.think.retry.raw.source.invalid = ネイティブ失敗に安全な元のファイル名がありません

journal.cli.think.retry.raw.source.mismatch = ネイティブ失敗の元ファイルがその出力と一致しません

journal.cli.think.retry.segment.changed = 区間の再試行許可が変更されました

journal.cli.think.retry.talent.disabled = 保留中の処理モジュールはもうオンになっていません

journal.cli.think.retry.talent.dispatch = 保留中の処理モジュールをディスパッチできませんでした

journal.cli.think.retry.talent.segment.missing = 区間はもう存在しません

journal.cli.think.retry.talent.skipped = 保留中の処理モジュールを再試行できませんでした

journal.cli.think.routing.log.malformed = 形式が正しくない状態ログから経路の復旧を読み取れません

journal.cli.think.routing.source.invalid = 保存されている経路のソースが無効です

journal.cli.think.segment.ambiguous = { $count ->
   *[other] あいまいな区間{ $day }/{ $segment }: { $count }件のストリームがこの名前を共有しています
}

journal.cli.think.sense.complete = バッチ処理が完了しました

journal.cli.think.sense.config.concurrency = sense: 無効な{ $handler }.{ $setting }です; デフォルトの1を使います

journal.cli.think.sense.config.read = sense: ジャーナルの構成は利用できません: { $error }

journal.cli.think.sense.config.runtime = sense: 無効な{ $handler }.{ $setting }です; デフォルトの{ $seconds }秒を使います

journal.cli.think.sense.conflict = { $sense_batch_flag }は{ $options }と同時に指定できません

journal.cli.think.sense.day = { $sense_batch_flag }には{ $day_flag }が必要です

journal.cli.think.sense.day.missing = 日付ディレクトリが見つかりません: { $path }

journal.cli.think.sense.deferred = { $quantity ->
   *[other] バッチ処理を延期しました: 実行した{ $ran }件中{ $deferred }件のハンドラーが待機中; 未完了のファイルは再試行します
}

journal.cli.think.sense.dry.empty = 未処理のファイルは見つかりませんでした

journal.cli.think.sense.dry.would.process = { $quantity ->
   *[other] { $count }個のファイルを処理する予定です ({ $breakdown }):
}

journal.cli.think.sense.error.delete = { $path }を削除できませんでした: { $error }

journal.cli.think.sense.error.deleted.dirty = 再処理で{ $path }を削除しましたが、日付{ $day }に再処理待ちの印を永続的に付けられませんでした: { $detail }

journal.cli.think.sense.error.failed = 実行した{ $ran }件中{ $failed }件が失敗

journal.cli.think.sense.error.held = 日付{ $day }のsenseバッチリースは別のプロセスが保持しています

journal.cli.think.sense.error.join = Senseワーカーが正常に停止しませんでした

journal.cli.think.sense.error.lease = senseバッチリースエラー: { $error }

journal.cli.think.sense.error.runtime = バッチのcallosumランタイムは利用できません

journal.cli.think.sense.error.scan = { $path }をスキャンできませんでした: { $error }

journal.cli.think.sense.error.timeout = senseバッチが{ $duration }後にタイムアウトしました

journal.cli.think.sense.files = { $quantity ->
   *[other] 処理対象の未処理ファイルが{ $count }個見つかりました ({ $extensions })
}

journal.cli.think.sense.interrupted.write = { $path }への{ $event }イベントの保存に失敗しました: { $error }

journal.cli.think.sense.lease.skip = 日付{ $day }のSenseバッチリースが保持されています; バッチ走査をスキップします

journal.cli.think.sense.nothing = { $path }に未処理のファイルは見つかりませんでした

journal.cli.think.sense.priority.encoding = { $variable }に無効なUTF-8が含まれています

journal.cli.think.sense.processing.day = { $quantity ->
   *[other] 日付{ $day }のファイルを並列ジョブ{ $jobs }件で処理しています
}

journal.cli.think.sense.processing.segment = { $quantity ->
   *[other] 日付{ $day } (区間: { $segment })のファイルを並列ジョブ{ $jobs }件で処理しています
}

journal.cli.think.sense.refused = senseバッチを拒否しました: { $reason }

journal.cli.think.sense.reprocess.deleted.count = { $quantity ->
   *[other] 出力ファイルを{ $count }個削除しました
}

journal.cli.think.sense.reprocess.deleted.file = 削除しました: { $path }

journal.cli.think.sense.reprocess.dry.empty = 削除するファイルはありません

journal.cli.think.sense.reprocess.dry.would.delete = { $quantity ->
   *[other] 出力ファイルを{ $count }個削除する予定です:
}

journal.cli.think.sense.reprocess.kept.before.voice.only = { $quantity ->
   *[other] 「ほかの人の声を含めない」をオンにする前に作成された文字起こしを{ $count }件残しました: 再処理するにはこの設定をオフにしてください
}

journal.cli.think.sense.reprocess.kept.only.copy = { $quantity ->
   *[other] この実行では作り直されない出力ファイルを{ $count }個残しました
}

journal.cli.think.sense.reprocess.kept.voice.only = { $quantity ->
   *[other] 「ほかの人の声を含めない」がオンのときに作成された出力ファイルを{ $count }個残しました: 再処理されません
}

journal.cli.think.sense.retry.changed = ネイティブ再試行の入力が変更されました

journal.cli.think.sense.retry.handler = 不明なネイティブ再試行ハンドラーです

journal.cli.think.sense.retry.kind = 再試行対象がネイティブ解析ではありません

journal.cli.think.sense.retry.mismatch = ネイティブ失敗ハンドラーが元のファイルと一致しません

journal.cli.think.sense.worker.authority = { $handler }の起動権限が管理されていませんでした

journal.cli.think.sense.worker.deferred = 延期 (終了コード{ $code })

journal.cli.think.sense.worker.detail = sense: day={ $day } stream={ $stream } segment={ $segment } file={ $file } error={ $error }

journal.cli.think.sense.worker.exit = { $handler } 終了コード{ $code }

journal.cli.think.sense.worker.failed = 失敗 (終了コード{ $code })

journal.cli.think.sense.worker.launch = { $handler }の起動に失敗しました

journal.cli.think.sense.worker.launch.failed = sense: { $handler }の起動に失敗しました: { $error }

journal.cli.think.sense.worker.log.tail = sense: ハンドラー診断 log={ $log } tail={ $tail }

journal.cli.think.sense.worker.log.unreadable = sense: ハンドラー診断 log={ $log } 読み取り不可: { $error }

journal.cli.think.sense.worker.output.incomplete = { $handler }は終了コード0で終了しましたが、出力が未完了です (解析出力が不完全): { $path }

journal.cli.think.sense.worker.output.nonregular = { $handler }は終了コード0で終了しましたが、通常の出力ファイルがありません: { $path }

journal.cli.think.sense.worker.output.unfinished = { $handler }は終了コード0で終了しましたが、出力が未完了です ({ $reason }): { $path }

journal.cli.think.sense.worker.output.unreadable = { $handler }は終了コード0で終了しましたが、読み取れる出力{ $path }がありません: { $error }

journal.cli.think.sense.worker.pool = { $handler }プールは利用できません

journal.cli.think.sense.worker.program.executable = { $handler }ディスパッチャーのcurrent_exeに失敗しました: { $error }

journal.cli.think.sense.worker.program.missing = { $handler }ディスパッチャーがありません: { $path }

journal.cli.think.sense.worker.program.nonexecutable = { $handler }ディスパッチャーは実行可能ではありません: { $path }

journal.cli.think.sense.worker.program.nonregular = { $handler }ディスパッチャーはファイルではありません: { $path }

journal.cli.think.sense.worker.status = sense: handler={ $handler } file={ $file } outcome={ $outcome } log={ $log }

journal.cli.think.sense.worker.survivors = sense: プロセスツリーを回収できませんでした handler={ $handler } reason={ $reason } survivors={ $count }

journal.cli.think.sense.worker.termination = sense: 管理された終了に失敗しました handler={ $handler }: { $error }

journal.cli.think.sense.worker.timeout = { $handler }が{ $seconds }秒後にwatchdog_timeoutしました

journal.cli.think.sense.worker.watchdog = ウォッチドッグまたはプロセスの待機に失敗しました

journal.cli.think.settle.save = アクティビティの確定状態を保存できませんでした: { $error }

journal.cli.think.updated.capability = このプラットフォームでは遅れを取り戻す機能は利用できません

journal.cli.think.updated.conflict = { $updated_flag }は{ $options }と同時に指定できません

journal.cli.think.updated.io = { $path }で遅れを取り戻す処理のI/Oに失敗しました: { $error }

journal.cli.think.updated.marker = 遅れを取り戻す処理のマーカーエラー: { $error }

journal.cli.think.updated.path = 遅れを取り戻す処理のジャーナルパスエラー: { $error }

journal.cli.think.updated.state = 遅れを取り戻す処理の状態の形式が正しくありません: { $detail }

journal.cli.think.usage.error = usage: { $syntax }{ $line_break }{ $command }: エラー: { $message }

journal.cli.think.validation.activity.incompatible = { $activity_flag }は{ $segment_flag }、{ $segments_flag }、{ $flush_flag }と同時に指定できません

journal.cli.think.validation.activity.requires.day = { $activity_flag }には{ $day_flag }が必要です

journal.cli.think.validation.activity.requires.facet = { $activity_flag }には{ $facet_flag }が必要です

journal.cli.think.validation.cadence.incompatible = { $cadence_flag }は{ $segment_flag }、{ $segments_flag }、{ $activity_flag }、{ $flush_flag }、{ $weekly_flag }と同時に指定できません

journal.cli.think.validation.daily.only = { $daily_only_flag }には{ $day_flag }が必要で、ほかの思考モードと同時に指定できません

journal.cli.think.validation.facet.requires.activity = { $facet_flag }には{ $activity_flag }が必要です

journal.cli.think.validation.flush.incompatible = { $flush_flag }は{ $segments_flag }および{ $refresh_flag }と同時に指定できません

journal.cli.think.validation.flush.requires.segment = { $flush_flag }には{ $segment_flag }が必要です

journal.cli.think.validation.multi.worker.unlimited.jobs = { $jobs_flag } 0は複数ワーカーの{ $segments_flag }と同時に指定できません; { $jobs_flag }に正の上限を指定するか、{ $segment_workers_flag } 1を設定してください

journal.cli.think.validation.no.activity.prompts.with.activity = { $no_activity_prompts_flag }は{ $activity_flag }と同時に指定できません

journal.cli.think.validation.reactivate.incompatible.refresh = { $reactivate_flag }は{ $refresh_flag }と同時に指定できません

journal.cli.think.validation.reactivate.requires.activity = { $reactivate_flag }には{ $activity_flag }が必要です

journal.cli.think.validation.repair.segment = { $repair_segment_flag }には{ $day_flag }と{ $segment_flag }が必要で、ほかの思考モードと同時に指定できません

journal.cli.think.validation.retry.unit = { $retry_unit_flag }には{ $day_flag }と{ $retry_cause_flag }が必要で、ほかの思考モードは同時に指定できません

journal.cli.think.validation.segment.workers.range = { $segment_workers_flag }は1～32の間で指定してください

journal.cli.think.validation.segments.incompatible = { $segments_flag }は{ $segment_flag }および{ $facet_flag }と同時に指定できません

journal.cli.think.validation.settle.incompatible = { $settle_flag }は{ $segment_flag }、{ $segments_flag }、{ $activity_flag }、{ $flush_flag }、{ $refresh_flag }、{ $weekly_flag }、{ $cadence_flag }と同時に指定できません

journal.cli.think.validation.weekly.incompatible = { $weekly_flag }は{ $segment_flag }、{ $segments_flag }、{ $activity_flag }、{ $flush_flag }と同時に指定できません

journal.cli.think.validation.work.intent = { $work_intent_flag }には最初から実行する日次の依頼が必要です

journal.cli.think.wait.cortex = cortexの待機に失敗しました: { $error }

journal.cli.think.wait.failed = 待機に失敗しました: { $error }

journal.cli.doctor.skill.state.conflict.fix = { $brand }のものをそこに置く場合は、{ $paths }を別の場所に移動してから、{ $command }を実行してください

journal.cli.doctor.skill.state.install.project = { $command }を実行してください

journal.cli.doctor.skill.state.link.outdated = { $path }の{ $skill }は古くなっています

journal.cli.doctor.skill.state.mixed.fix = { $command }を実行して残りを更新してください; { $brand }のものをそこに置く場合は、先に{ $paths }を別の場所に移動してください

journal.cli.setup.narrate.step.warning = solstone journal setup: { $name }の警告: { $message }

journal.cli.think.sense.reprocess.kept.waiting.speech = { $quantity ->
   *[other] まだもう一度文字起こしできないため、文字起こしを{ $count }件残しました。何を待っているかは、文字起こし設定で確認できます。準備ができたら、もう一度実行してください
}

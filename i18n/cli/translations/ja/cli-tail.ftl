journal.cli.backfill.committed = コミット済み

journal.cli.backfill.day.missing = 日付{ $day }はジャーナル内に見つかりませんでした

journal.cli.backfill.days = chronicleの日付を一覧表示できませんでした: { $error }

journal.cli.backfill.flags.conflict = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $command }: エラー: 引数{ $flag }: 引数{ $previous }とは併用できません

journal.cli.backfill.flags.missing = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $command }: エラー: 引数{ $day_flag }: 引数が1つ必要です

journal.cli.backfill.flags.unknown = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $command }: エラー: 認識できない引数: { $argument }

journal.cli.backfill.help = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $line_break }ヘッダーのみで停止しているネイティブ{ $line_break }{ $handlers }出力に空の処理記録を追加する{ $line_break }{ $line_break }オプション:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_5 }このヘルプメッセージを表示して終了する{ $line_break }{ $indent_2 }{ $day_option }{ $gap_6 }{ $date_format }形式の日付 (デフォルトはすべての日){ $line_break }{ $indent_2 }{ $commit_option }{ $gap_7 }対象の{ $jsonl_format }ヘッダーを、空の処理記録を付けて書き直す{ $line_break }{ $indent_2 }{ $dry_run_option }{ $gap_6 }変更を書き込まずに対象の出力をプレビューする{ $line_break }{ $indent_2 }{ $verbose_option }{ $gap_2 }詳細出力を有効にする{ $line_break }{ $indent_2 }{ $debug_option }{ $gap_4 }デバッグログを有効にする

journal.cli.backfill.identity.ambiguous = 名前付きストリームディレクトリ"{ $default_stream }"は項目IDとして表記できません: { $path }

journal.cli.backfill.identity.duplicate = 複数の区間がストリーム{ $stream }のキー{ $key }を共有しています

journal.cli.backfill.identity.encoding = 区間のパスを{ $encoding }で表現できません: { $path }

journal.cli.backfill.invalid.day = 日付は{ $date_format }形式で指定してください

journal.cli.backfill.marker = { $path }に印を付けましたが、日付{ $day }を更新済みにできませんでした: { $error }

journal.cli.backfill.preview = 予行 (変更は書き込まれません)

journal.cli.backfill.segment.directory = 区間ディレクトリ{ $path }を一覧表示できませんでした: { $error }

journal.cli.backfill.segments = 日付{ $day }の区間を一覧表示できませんでした: { $error }

journal.cli.backfill.stamp.changed = { $path }に印を付けられませんでした: 分類後にファイルが変更されました

journal.cli.backfill.stamp.read = { $path }に印を付けられませんでした: ファイルを再読み込みできませんでした: { $error }

journal.cli.backfill.stamp.write = { $path }に印を付けられませんでした: 書き込みに失敗しました: { $error }

journal.cli.backfill.stream.directory = ストリームディレクトリ{ $path }を一覧表示できませんでした: ディレクトリではありません

journal.cli.backfill.stream.encoding = 区間のストリームを{ $encoding }で表現できません: { $path }

journal.cli.maintenance.backup.erase = backup erase: { $state } { $removed_field }{ $removed } { $shared_field }{ $shared } { $staying_field }{ $staying } { $unreached_field }{ $unreached } { $pending_field }{ $pending }

journal.cli.maintenance.backup.erase.error.detail = backup erase: エラー { $reason_field }{ $reason } { $detail_field }{ $detail }

journal.cli.maintenance.backup.erase.reason = backup erase: { $state } { $removed_field }{ $removed } { $shared_field }{ $shared } { $staying_field }{ $staying } { $unreached_field }{ $unreached } { $pending_field }{ $pending } { $reason_field }{ $reason }

journal.cli.maintenance.backup.error = backup: エラー { $reason_field }{ $reason }

journal.cli.maintenance.backup.error.detail = backup: エラー { $reason_field }{ $reason } { $detail_field }{ $detail }

journal.cli.maintenance.backup.ok = backup: ok { $field }{ $snapshot }

journal.cli.maintenance.backup.paused = backup: スキップしました。バックアップは一時停止中のため、何も実行されませんでした。再開するには`{ $resume }`を実行してください。

journal.cli.maintenance.backup.prune.error = backup prune: エラー { $reason_field }{ $reason }

journal.cli.maintenance.backup.prune.error.detail = backup prune: エラー { $reason_field }{ $reason } { $detail_field }{ $detail }

journal.cli.maintenance.backup.prune.ok = backup prune: ok

journal.cli.maintenance.backup.prune.paused = backup prune: スキップしました。バックアップは一時停止中のため、何も実行されませんでした。再開するには`{ $resume }`を実行してください。

journal.cli.maintenance.backup.prune.skipped = backup prune: スキップしました

journal.cli.maintenance.backup.prune.skipped.reason = backup prune: スキップしました { $reason_field }{ $reason }

journal.cli.maintenance.backup.skipped = backup: スキップしました

journal.cli.maintenance.backup.taken.over = backup: ジャーナルの別のコピーが暗号化バックアップを引き継ぎました。そのため、ここではオフになっています。もう一度セットアップする前に、ヘルプを見てください: { $support_link }

journal.cli.maintenance.backup.unavailable = バックアップのメンテナンスサービスは利用できません。

journal.cli.maintenance.backup.usage.offload = usage: { $command } { $id }{ $options }{ $line_break }{ $command } { $id }: エラー: 認識できない引数: { $args }

journal.cli.maintenance.backup.usage.routine = usage: { $command } { $id }{ $options }{ $line_break }{ $command } { $id }: エラー: 認識できない引数: { $args }

journal.cli.maintenance.backup.verify.error = backup verify: エラー { $reason_field }{ $reason }

journal.cli.maintenance.backup.verify.error.detail = backup verify: エラー { $reason_field }{ $reason } { $detail_field }{ $detail }

journal.cli.maintenance.backup.verify.ok = backup verify: ok { $field }{ $subset }

journal.cli.maintenance.backup.verify.paused = backup verify: スキップしました。バックアップは一時停止中のため、何も実行されませんでした。再開するには`{ $resume }`を実行してください。

journal.cli.maintenance.backup.verify.skipped = backup verify: スキップしました

journal.cli.maintenance.description.backup.erase = 所有者が選んだ場合に、所有者が消去したものをバックアップからも削除する

journal.cli.maintenance.description.backup.offload = バックアップ後に検証済みの元のメディアをバックアップへ移動して空き容量を増やす

journal.cli.maintenance.description.backup.prune = 暗号化バックアップの保持ポリシーを適用する

journal.cli.maintenance.description.backup.run = 暗号化バックアップを実行する

journal.cli.maintenance.description.backup.verify = 暗号化バックアップの読み戻しを検証する

journal.cli.maintenance.description.faces.backfill = 過去の会議も含めて、会議からプロフィール写真の候補を更新する

journal.cli.maintenance.description.health.mark.raw = 削除できる元のメディアを一覧表示する

journal.cli.maintenance.description.health.prune.logs = 古い動作ログを整理して削除する

journal.cli.maintenance.description.retention.owner.voice.originals = "ほかの人の声を含めない"をオンにして処理した最近の録音について、元の音声の削除を完了する

journal.cli.maintenance.description.speakers.backfill.labels = 話者ラベルがまだ付いていない音声に対して、モデルを使わずに話者を名付ける

journal.cli.maintenance.description.speakers.backfill.pool = 文字起こし済みの音声から声の一覧を最新の状態にし、所有者の声を探す

journal.cli.maintenance.description.speakers.candidate.pair.suggestions = 同じ人物かもしれない声のペアを探し、提案画面に表示する

journal.cli.maintenance.description.speakers.consolidate.pool = 同じ人物に聞こえる名前のない声を統合する

journal.cli.maintenance.description.speakers.discover.voices = 繰り返し登場する声の検出キャッシュを更新する

journal.cli.maintenance.description.speakers.name.variants = 提案画面用に話者の名前の表記ゆれを探す

journal.cli.maintenance.description.trash.erase = 停止によって中断されたゴミ箱の処理を完了し、保管日数を過ぎたものを消去する

journal.cli.maintenance.face.generation = 未処理の顔の処理の世代が受け入れられませんでした

journal.cli.maintenance.face.log.cache = 未処理の顔の処理のスキャンキャッシュを保存できませんでした: { $detail }

journal.cli.maintenance.face.log.deferred = 顔の参加状態の復旧を延期しました: { $detail }

journal.cli.maintenance.face.log.failed = 未処理の顔の処理に失敗しました: { $detail }

journal.cli.maintenance.face.priority = 顔の履歴の優先度は利用できません: { $error }

journal.cli.maintenance.face.reconciliation = 顔の照合: { $error }

journal.cli.maintenance.health.config.days = { $field }は正の整数である必要があります

journal.cli.maintenance.health.config.enabled = { $field }はブール値である必要があります

journal.cli.maintenance.health.keep = { $routine }: 保持設定により、元のメディアはすべて残ります。

journal.cli.maintenance.health.mark.entry = { $indent }{ $id }: { $reason }

journal.cli.maintenance.health.mark.refused = { $routine }: 一覧表示できなかった項目があります:

journal.cli.maintenance.health.mark.summary = { $routine }: 新規項目: { $new }件。{ $line_break }  現在の合計: { $total }件。

journal.cli.maintenance.health.mark.unavailable = { $routine }: 一覧を作成できませんでした: { $error }

journal.cli.maintenance.health.prune.args.integer = usage: { $command } { $syntax }{ $line_break }{ $command }: エラー: 引数{ $flag }: 無効な整数値: '{ $value }'

journal.cli.maintenance.health.prune.args.missing = usage: { $command } { $syntax }{ $line_break }{ $command }: エラー: 引数{ $flag }: 引数が1つ必要です

journal.cli.maintenance.health.prune.args.positive = { $routine }: { $flag }は正の整数である必要があります

journal.cli.maintenance.health.prune.args.unexpected = usage: { $command } { $syntax }{ $line_break }{ $command }: エラー: 認識できない引数: { $value }

journal.cli.maintenance.health.prune.class = { $files_quantity ->
   *[other] { $dirs_quantity ->
       *[other] { $indent }{ $class }: ファイル{ $files }個、キャッシュディレクトリ{ $dirs }個、{ $bytes }
    }
}

journal.cli.maintenance.health.prune.disabled = { $routine }: 無効

journal.cli.maintenance.health.prune.halted = { $routine }: { $message }

journal.cli.maintenance.health.prune.missing = ジャーナルのディレクトリは利用できません

journal.cli.maintenance.health.prune.preview = { $files_quantity ->
   *[other] { $dirs_quantity ->
       *[other] { $routine }: 動作ログのファイル{ $files }個、キャッシュディレクトリ{ $dirs }個、{ $bytes }を整理して削除する予定です { $cutoff_field }{ $cutoff }
    }
}

journal.cli.maintenance.health.prune.queue = ログは削除されましたが、検索の更新を順番待ちに登録できませんでした: { $error }

journal.cli.maintenance.health.prune.refused = { $routine }: 一部のログを整理して削除できませんでした: { $summary }

journal.cli.maintenance.health.prune.refused.unnamed = { $routine }: 一部のログを整理して削除できませんでした: 保持ツールが項目名を挙げずに拒否しました。

journal.cli.maintenance.health.prune.result = { $files_quantity ->
   *[other] { $dirs_quantity ->
       *[other] { $routine }: 動作ログのファイル{ $files }個、キャッシュディレクトリ{ $dirs }個、{ $bytes }を整理して削除しました { $cutoff_field }{ $cutoff }
    }
}

journal.cli.maintenance.health.prune.unavailable = { $routine }: ログを整理して削除できませんでした: { $error }

journal.cli.maintenance.health.prune.undateable = { $indent }エラー: この項目の保持期限を特定できませんでした

journal.cli.maintenance.health.prune.unreadable = { $indent }エラー: { $detail }: { $detail }

journal.cli.maintenance.health.unavailable = ジャーナルのメンテナンスサービスは利用できません。

journal.cli.maintenance.health.usage = usage: { $command } { $id } { $syntax }{ $line_break }{ $command } { $id }: エラー: 認識できない引数: { $args }

journal.cli.maintenance.help.list = usage: { $syntax }

journal.cli.maintenance.help.root = usage: { $syntax }

journal.cli.maintenance.help.run = usage: { $syntax }

journal.cli.maintenance.help.sync = usage: { $syntax }

journal.cli.maintenance.list.empty = メンテナンス処理は見つかりませんでした。

journal.cli.maintenance.list.heading.description = 説明

journal.cli.maintenance.list.heading.every = 間隔

journal.cli.maintenance.list.heading.id = ID

journal.cli.maintenance.list.heading.runtime = 最大実行時間

journal.cli.maintenance.list.heading.status = 状態

journal.cli.maintenance.list.status.divergent = 不一致

journal.cli.maintenance.list.status.missing = 未登録

journal.cli.maintenance.list.status.nothere = なし

journal.cli.maintenance.list.status.synced = 同期済み

journal.cli.maintenance.missing.root = usage: { $syntax }{ $line_break }{ $command }: エラー: 次の引数が必要です: { $argument }

journal.cli.maintenance.missing.run = usage: { $syntax }{ $line_break }{ $command }: エラー: 次の引数が必要です: { $argument }

journal.cli.maintenance.retention.import.owed = インポートした音声の整理が完了していません: { $error }

journal.cli.maintenance.retention.owed = 所有者の声の元の音声の整理が完了していません: { $error }

journal.cli.maintenance.retention.summary = { $routine }: 削除{ $deleted }件、記録なしの削除{ $deleted_unrecorded }件、すでに存在しない{ $gone }件、未処理{ $owed }件、この先ずっと残す{ $refused }件、証明不可{ $not_provable }件、処理不要{ $not_owed }件、ビジーのためスキップ{ $skipped }件、イベント読み取り不可{ $unknown }件

journal.cli.maintenance.retention.usage = usage: { $id }は引数をとりません。

journal.cli.maintenance.routine.unimplemented = { $count_quantity ->
   *[other] メンテナンス処理{ $id }はまだ実装されていません (転送された引数{ $count }個)。
}

journal.cli.maintenance.routine.unknown = 不明なメンテナンス処理です: { $id }。利用できる処理を確認するには`{ $command }`を実行してください。

journal.cli.maintenance.schedule.error = { $path }の読み取りまたは更新中にエラーが発生しました: { $error } (原因: { $error })

journal.cli.maintenance.schedule.io = スケジュールのI/Oに失敗しました: { $detail }

journal.cli.maintenance.schedule.malformed = { $path }のスケジュール構成の形式が正しくありません

journal.cli.maintenance.schedule.metadata = 不明なスケジュールメタデータキー: { $keys }

journal.cli.maintenance.schedule.shape = { $path }: スケジュール構成はJSONオブジェクトである必要があります

journal.cli.maintenance.schedule.state.shape = { $path }のスケジュール状態はJSONオブジェクトである必要があります

journal.cli.maintenance.speakers.discovery.helper = 話者検出ヘルパーが{ $stage }段階で失敗しました: { $reason }

journal.cli.maintenance.speakers.discovery.input = 話者検出に失敗しました: { $detail }

journal.cli.maintenance.speakers.error.owner.voice.look.failed = 所有者の声を探す処理に失敗しました: { $error }

journal.cli.maintenance.speakers.error.speaker.candidate.consolidation.failed = 話者候補の統合に失敗しました: { $error }

journal.cli.maintenance.speakers.error.speaker.candidate.pair.refresh.failed = 話者候補ペアの更新に失敗しました: { $error }

journal.cli.maintenance.speakers.error.speaker.label.backfill.failed = 話者ラベルの未処理分の処理に失敗しました: { $error }

journal.cli.maintenance.speakers.error.speaker.name.variant.refresh.failed = 話者の名前の表記ゆれ更新に失敗しました: { $error }

journal.cli.maintenance.speakers.not.admitted = メンテナンス開始時に話者検出の世代が受け入れられませんでした

journal.cli.maintenance.speakers.usage.backfill.labels = usage: { $command }

journal.cli.maintenance.speakers.usage.backfill.pool = usage: { $command }

journal.cli.maintenance.speakers.usage.candidate.pair.suggestions = usage: { $command }

journal.cli.maintenance.speakers.usage.consolidate.pool = usage: { $command }

journal.cli.maintenance.speakers.usage.discover.voices = usage: { $command }

journal.cli.maintenance.speakers.usage.name.variants = usage: { $command }

journal.cli.maintenance.sync.added = 追加: { $count }: { $ids }

journal.cli.maintenance.sync.added.empty = 追加: 0

journal.cli.maintenance.sync.disabled = 無効: { $count }: { $ids }

journal.cli.maintenance.sync.disabled.empty = 無効: 0

journal.cli.maintenance.sync.divergent = 不一致: { $count }: { $ids }

journal.cli.maintenance.sync.divergent.empty = 不一致: 0

journal.cli.maintenance.sync.removed = 削除: { $count }: { $ids }

journal.cli.maintenance.sync.removed.empty = 削除: 0

journal.cli.maintenance.sync.synced = 同期済み: { $count }: { $ids }

journal.cli.maintenance.sync.synced.empty = 同期済み: 0

journal.cli.maintenance.sync.warning.disabled = 警告: { $id }のスケジュールは無効です。無効のまま維持しました

journal.cli.maintenance.sync.warning.divergent = 警告: { $id }のスケジュールは不一致です。変更せずに維持しました

journal.cli.maintenance.trash.erased = ゴミ箱: 消去{ $erased }件、完了{ $finished }件、待機{ $waiting }件、失敗{ $failed }件

journal.cli.maintenance.trash.error = ゴミ箱: { $failure }

journal.cli.maintenance.trash.usage = usage: { $id }は引数をとりません。

journal.cli.maintenance.usage.face = usage: { $syntax }{ $line_break }{ $command }: エラー: 認識できない引数: 予期しない顔照合の引数です

journal.cli.maintenance.usage.unknown = usage: { $syntax }{ $line_break }{ $command }: エラー: 認識できない引数: { $arguments }

journal.cli.reprocess.empty.range = { $day }から{ $through }までのデータはありません

journal.cli.reprocess.facet.classification = { $path }: 無効な分野の分類です

journal.cli.reprocess.facet.utf8 = { $encoding }ではない分野名です

journal.cli.reprocess.help = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $day_line }{ $line_break }{ $line_break }ジャーナルの過去の日を再処理に登録する{ $line_break }{ $line_break }位置引数:{ $line_break }{ $day_column }{ $date_format }形式の過去の日付{ $line_break }{ $line_break }オプション:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_9 }このヘルプメッセージを表示して終了する{ $line_break }{ $indent_2 }{ $through_option }{ $gap_2 }{ $date_format }形式の終了日 (この日を含む){ $line_break }{ $syntax_continuation_13 }{ $line_break }{ $indent_2 }{ $unit_option }{ $gap_8 }失敗した日次処理ステップ1件の再試行を依頼する{ $line_break }{ $indent_2 }{ $facet_option }{ $gap_6 }そのユニットの分野 (ユニットに分野がある場合は必須){ $line_break }{ $indent_2 }{ $from_scratch_option }{ $gap_5 }マーカーを残したまま日次処理を最初から強制的に再実行する{ $line_break }                     (その日に更新済みの印は付けない){ $line_break }{ $indent_2 }{ $mark_updated_option }{ $gap_5 }新しい元データがある日として印を付け、日次処理に{ $line_break }                     再登録して待ち行列の処理を促す{ $line_break }{ $indent_2 }{ $owed_option }{ $gap_13 }何も登録せずに、その日または範囲で未処理の日次出力と{ $line_break }                     その理由を一覧表示する{ $line_break }{ $indent_2 }{ $json_option }{ $gap_13 }{ $owed_flag }と併用し、各日のマーカー、データのカバー範囲、{ $line_break }                     日次出力の件数、{ $line_break }                     原因別の未処理件数を状態と件数で報告する{ $line_break }{ $indent_2 }{ $verbose_option }{ $gap_6 }詳細出力を有効にする{ $line_break }{ $indent_2 }{ $debug_option }{ $gap_8 }デバッグログを有効にする

journal.cli.reprocess.input.day = 無効な日付です: { $day }

journal.cli.reprocess.intent.busy = 指定した日は別の実行プロセスが担当しています

journal.cli.reprocess.intent.invalid.day = 無効な処理対象日です

journal.cli.reprocess.intent.uncertain = 処理の依頼が反映されたかどうかは不確かです: { $outcome }

journal.cli.reprocess.intent.unrecognized = 認識できない処理の依頼です

journal.cli.reprocess.native.arguments = ネイティブ{ $binary } { $verb }が失敗しました: 引数が有効な{ $encoding }ではありません

journal.cli.reprocess.no.data = 日付{ $day }のデータはありません

journal.cli.reprocess.no.engine = モデルがまだ選ばれていません。思考ページで1つ選んでから、再試行してください

journal.cli.reprocess.owed.internal = { $flag }は報告のみ行います。{ $function }を使用してください

journal.cli.reprocess.owed.only = { $owed_flag }は報告のみ行います。何も登録していません

journal.cli.reprocess.owed.summary = { $owed_quantity ->
   *[other] { $days_quantity ->
       *[other] { $unreadable_quantity ->
           *[other] 対象の過去日{ $days }日に未処理の出力{ $owed }件 (読み取れない日: { $unreadable }日)
        }
    }
}

journal.cli.reprocess.owed.summary.causes = { $owed_quantity ->
   *[other] { $days_quantity ->
       *[other] { $unreadable_quantity ->
           *[other] 対象の過去日{ $days }日に未処理の出力{ $owed }件 ({ $summary })。読み取れない日: { $unreadable }日
        }
    }
}

journal.cli.reprocess.past.only = 再処理は過去の日付のみ対象です (今日または未来の日付は再処理できません)

journal.cli.reprocess.path.utf8 = { $encoding }ではないソースパスです

journal.cli.reprocess.range.plan = { $days_quantity ->
   *[other] { $segments_quantity ->
       *[other] 最初からの再処理プラン:{ $break }データのある{ $days }日分 (区間{ $segments }個)を順番待ちに登録します。進行状況は{ $top }または{ $health }で確認できます。リクエストはスーパーバイザーの再起動後も残ります。最初から完了できない日は、通常の再処理として完了します。{ $break }この処理には数時間かかることがあります。タスクの合間に今日の処理が優先されます。{ $break }続行するには{ $yes }を付けて再実行してください
    }
}

journal.cli.reprocess.range.saved = { $days_quantity ->
   *[other] { $segments_quantity ->
       *[other] { $days }日分 (区間{ $segments }個)の最初からの再処理リクエストを保存しました{ $break }進行状況は状態ページで確認できます。今日の処理が優先されます
    }
}

journal.cli.reprocess.record.invalid = 日次ユニットレコードの形式が正しくありません: 日次ユニットIDが無効です

journal.cli.reprocess.record.io = I/Oエラー: { $cause }

journal.cli.reprocess.record.mismatch = 日次ユニットレコードの形式が正しくありません: { $path }のレコードでIDが一致しません (期待値: { $expected }、検出値: { $found })

journal.cli.reprocess.retry.accepted = この日次出力はすでに受け入れ済みです

journal.cli.reprocess.retry.disabled = 日次の処理モジュールはもうオンではありません

journal.cli.reprocess.retry.invalid.day = 無効な再試行日です

journal.cli.reprocess.retry.invalid.unit = 無効な再試行ユニットです

journal.cli.reprocess.retry.missing = 日次ユニットが見つかりません

journal.cli.reprocess.retry.missing.evidence = 保留の根拠がありません

journal.cli.reprocess.retry.no.longer.held = ユニットはもう保留中ではありません

journal.cli.reprocess.retry.not.daily = 日次処理ではありません

journal.cli.reprocess.retry.state = 現在の状態を解決しない限り、この日次ユニットは再試行できません

journal.cli.reprocess.schedule.lookback = 日次スケジュールの遡り範囲が{ $range }の範囲外です

journal.cli.reprocess.schema.missing = スキーマプロンプトのパスが見つかりません

journal.cli.reprocess.schema.name = スキーマはファイル名である必要があります

journal.cli.reprocess.shape.invalid = { $path }の形式が無効です

journal.cli.reprocess.shape.object = 形式を示す付属ファイルがオブジェクトではありません

journal.cli.reprocess.shape.written = 書き込まれたソース形式が無効です: { $path }

journal.cli.reprocess.source.json.object = { $path }は{ $encoding }オブジェクトではありません

journal.cli.reprocess.source.line.error = { $path } { $line }行目: { $error }

journal.cli.reprocess.source.line.object = { $path } { $line }行目はオブジェクトではありません

journal.cli.reprocess.source.symlink = 日次ソースがシンボリックリンクです: { $path }

journal.cli.reprocess.source.utf8 = { $encoding }ではない日次ソースパスです

journal.cli.reprocess.submitted.from.scratch = { $day }の再処理 (最初から)を登録しました

journal.cli.reprocess.submitted.mark.updated = { $day }の再処理 (更新済みに設定)を登録しました

journal.cli.reprocess.submitted.process.now = { $day }の再処理 (今すぐ処理)を登録しました

journal.cli.reprocess.talent.overrides = { $path }から処理モジュールの個別設定を読み取れませんでした

journal.cli.reprocess.template.utf8 = { $encoding }ではないテンプレート名です

journal.cli.reprocess.through.order = { $through_flag }には開始日以降の日付を指定してください

journal.cli.reprocess.through.required = { $through_flag }には{ $from_scratch_flag }が必要です

journal.cli.reprocess.unit.failed = ユニットの再処理に失敗しました: { $error }

journal.cli.reprocess.unit.saved = { $day }の{ $unit }について再試行リクエストを保存しました

journal.cli.reprocess.unreadable = { $day }  (読み取り不可: { $error })

journal.cli.reprocess.usage.conflict = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $day_line }{ $line_break }{ $command }: エラー: 引数{ $option }: 引数{ $previous }とは併用できません

journal.cli.reprocess.usage.missing.day = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $day_line }{ $line_break }{ $command }: エラー: 次の引数が必要です: { $positional }

journal.cli.reprocess.usage.missing.value = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $day_line }{ $line_break }{ $command }: エラー: 引数{ $option }: 引数が1つ必要です

journal.cli.reprocess.usage.requires = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $day_line }{ $line_break }{ $command }: エラー: 引数{ $option }: { $required }が必要です

journal.cli.reprocess.usage.unknown = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $day_line }{ $line_break }{ $command }: エラー: 認識できない引数: { $arguments }

journal.cli.reprocess.waiting = リクエストを保存しました。処理するには{ $start_command }でバックグラウンドサービスを起動してください

journal.cli.schedule.cell.disabled = 無効

journal.cli.schedule.cell.invalid = 不正な値

journal.cli.schedule.cell.midnight = 0:00

journal.cli.schedule.cell.never = まだ実行されていません

journal.cli.schedule.cell.now = 今

journal.cli.schedule.config = 設定: { $path }

journal.cli.schedule.empty = スケジュールは設定されていません。{ $line_break }{ $line_break }スケジュールを追加する場所: { $path }

journal.cli.schedule.error.cmd.invalid = スケジュール'{ $name }'のcmdが無効です

journal.cli.schedule.error.config.malformed = { $path }のスケジュール構成の形式が正しくありません

journal.cli.schedule.error.config.not.object = { $path }のスケジュール構成はJSONオブジェクトである必要があります

journal.cli.schedule.error.config.unreadable = { $path }のスケジュール構成を読み取れません

journal.cli.schedule.error.entry.invalid = スケジュール'{ $name }'は有効な項目ではありません

journal.cli.schedule.error.state.malformed = { $path }のスケジューラー状態の形式が正しくありません

journal.cli.schedule.error.state.not.object = { $path }のスケジューラー状態はJSONオブジェクトである必要があります

journal.cli.schedule.error.state.unreadable = { $path }のスケジューラー状態を読み取れません

journal.cli.schedule.header.cmd = コマンド

journal.cli.schedule.header.every = 間隔

journal.cli.schedule.header.last.run = 最終実行

journal.cli.schedule.header.name = 名前

journal.cli.schedule.header.next.due = 次回予定

journal.cli.schedule.tag.disabled = [無効]

journal.cli.schedule.weekly.friday = 金曜日{ $time }

journal.cli.schedule.weekly.monday = 月曜日{ $time }

journal.cli.schedule.weekly.saturday = 土曜日{ $time }

journal.cli.schedule.weekly.sunday = 日曜日{ $time }

journal.cli.schedule.weekly.thursday = 木曜日{ $time }

journal.cli.schedule.weekly.tuesday = 火曜日{ $time }

journal.cli.schedule.weekly.wednesday = 水曜日{ $time }

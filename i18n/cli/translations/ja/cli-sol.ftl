journal.cli.backup.config.canonical.recovery.characters = 正規の復旧キーに無効な{ $Crockford }文字が含まれています

journal.cli.backup.config.canonical.recovery.length = 正規の復旧キーは64文字ちょうどである必要があります

journal.cli.backup.config.entropy = バックアップキーを生成できませんでした。

journal.cli.backup.config.hosted.delete = 暗号化バックアップの保存済み詳細情報を削除できませんでした。

journal.cli.backup.config.hosted.read = 暗号化バックアップの保存済み詳細情報を読み取れませんでした。

journal.cli.backup.config.hosted.write = 暗号化バックアップの詳細情報を保存できませんでした。

journal.cli.backup.config.invalid.destination.shape = バックアップの保存先は{ $JSON }オブジェクトである必要があります

journal.cli.backup.config.invalid.mode = バックアップモードは{ $byo }または{ $operated }である必要があります

journal.cli.backup.config.invalid.offload.bytes = バックアップへの移動のバイト値は、正の整数またはnullである必要があります

journal.cli.backup.config.invalid.offload.enabled = バックアップへの移動の有効フラグはブール値である必要があります

journal.cli.backup.config.invalid.offload.shape = バックアップへの移動には{ $enabled }、{ $budget_bytes }、{ $floor_bytes }が必要です

journal.cli.backup.config.invalid.offload.status = バックアップへの移動のステータスは{ $ok_value }、{ $skipped_value }、{ $stalled_value }、または{ $error_value }である必要があります

journal.cli.backup.config.invalid.restore.counters = バックアップの復元カウンターは非負の整数である必要があります

journal.cli.backup.config.invalid.restore.scope = バックアップの復元範囲は{ $day_value }、{ $all_value }、または{ $journal_value }である必要があります

journal.cli.backup.config.invalid.restore.status = バックアップの復元ステータスは{ $ok_value }、{ $no_op_value }、{ $refused_value }、{ $degraded_value }、または{ $error_value }である必要があります

journal.cli.backup.config.invalid.retention.shape = バックアップの保持設定には{ $hourly }、{ $daily }、{ $weekly }、{ $monthly }が必要です

journal.cli.backup.config.invalid.retention.value = バックアップの保持設定の値は非負の整数である必要があります

journal.cli.backup.config.invalid.verification.status = バックアップの検証ステータスは{ $ok_value }、{ $skipped_value }、または{ $error_value }である必要があります

journal.cli.backup.config.lock.timeout = { $seconds }秒以内に{ $path }のロックを取得できませんでした

journal.cli.backup.config.missing.credential = バックアップの認証情報がありません: { $key }

journal.cli.backup.config.recovery.parse = 復旧キーは、整形後に{ $Crockford }の64文字ちょうどである必要があります

journal.cli.backup.config.stored.keys = バックアップキーを指定する場合は文字列である必要があります

journal.cli.backup.config.teardown.recovery.corrupt = バックアップのオフと削除の記録が破損しているか無効です。

journal.cli.backup.config.teardown.recovery.delete = バックアップのオフと削除の記録を削除できませんでした。

journal.cli.backup.config.teardown.recovery.read = バックアップのオフと削除の記録を読み取れませんでした。

journal.cli.backup.config.teardown.recovery.write = バックアップのオフと削除の記録を保存できませんでした。

journal.cli.backup.config.unsupported.backend = 対応していない保存先の種類です

journal.cli.backup.destination.backend.prefix = リポジトリは{ $backend }:で始まる必要があります (例: { $example })。

journal.cli.backup.destination.concurrent = 確認中にバックアップがオンになったため、この保存先は保存されませんでした。{ $error }

journal.cli.backup.destination.hosted = バックアップの保存先は{ $company }が運営しているため、ここで変更できる保存先はありません。サービスポータルで管理してください。

journal.cli.backup.destination.refused.access = ストレージへのアクセスが拒否されました。バケット名と、この認証情報でそのバケットに対して読み取り・書き込み・削除ができるか確認してください。何も保存されませんでした。

journal.cli.backup.destination.refused.auth.failed = 保存先が認証情報を拒否しました。何も保存されませんでした。

journal.cli.backup.destination.refused.backup.key.refused = ストレージはこの認証情報を受け入れましたが、ジャーナル自身のキーではそこのバックアップを開けなかったため、何も保存されませんでした。この問題についてヘルプを見てください。

journal.cli.backup.destination.refused.bucket.not.found = この認証情報ではその名前のバケットを開けません。リポジトリ内のバケット名を確認してください。何も保存されませんでした。

journal.cli.backup.destination.refused.locked = そこのバックアップは処理中です。少し待ってからもう一度お試しください。何も保存されませんでした。

journal.cli.backup.destination.refused.other = 保存先を開けませんでした。リポジトリと認証情報を確認してから、もう一度お試しください。何も保存されませんでした。

journal.cli.backup.destination.refused.repo.missing = この認証情報では、そこにバックアップが見つかりませんでした。何も保存されませんでした。

journal.cli.backup.destination.refused.repository.key.refused = 復旧キーでは開けないバックアップがすでにそこにあります。別の保存先を選んでください。何も保存されませんでした。

journal.cli.backup.destination.refused.setup.cut.short = 以前のセットアップが途中で止まっており、完了できません。バケット内の空のフォルダを使用してください。何も保存されませんでした。

journal.cli.backup.destination.refused.timeout = 保存先から時間内に応答がありませんでした。リポジトリと認証情報を確認してから、もう一度お試しください。何も保存されませんでした。

journal.cli.backup.destination.saved.unchecked = バックアップの保存先は保存されましたが、ジャーナルはその保存先を確認できませんでした。{ $error }

journal.cli.backup.destination.setup.failed = そこにバックアップをセットアップできませんでした ({ $reason })。何も保存されませんでした。

journal.cli.backup.destination.switch.confirm = 切り替えるには、{ $confirm_new_repository_flag }を付けてもう一度実行してください。

journal.cli.backup.destination.switch.lead = それは別のリポジトリです。既存のバックアップは変更されずに今の場所に残りますが、ジャーナルがそこへバックアップしたり、そこから復元したりすることはありません。

journal.cli.backup.enable.complete = バックアップをオンにしました。

journal.cli.backup.enable.complete.key = バックアップをオンにしました。復旧キー:{ $line_break }{ $key_grid }

journal.cli.backup.enable.confirm.key = 復旧キー (書き留めてください。復元する唯一の方法です):{ $line_break }{ $key_grid }{ $line_break }キーをパイプで渡して確認してください: { $command_enable }

journal.cli.backup.enable.destination.required = 先に保存先を設定してください: { $command_destination_set }

journal.cli.backup.enable.key.mismatch = 復旧キーが一致しませんでした。

journal.cli.backup.enable.refused.access = ストレージへのアクセスが拒否されました。バケット名と、この認証情報でそのバケットに対して読み取り・書き込み・削除ができるか確認してください。何もオンになりませんでした。

journal.cli.backup.enable.refused.auth.failed = 保存先が認証情報を拒否しました。何もオンになりませんでした。

journal.cli.backup.enable.refused.bucket.not.found = この認証情報ではその名前のバケットを開けません。リポジトリ内のバケット名を確認してください。何もオンになりませんでした。

journal.cli.backup.enable.refused.locked = そこのバックアップは処理中です。少し待ってからもう一度お試しください。何もオンになりませんでした。

journal.cli.backup.enable.refused.other = 保存先を開けませんでした。リポジトリと認証情報を確認してから、もう一度お試しください。何もオンになりませんでした。

journal.cli.backup.enable.refused.repository.key.refused = 復旧キーでは開けないバックアップがすでにそこにあります。別の保存先を選んでください。何もオンになりませんでした。

journal.cli.backup.enable.refused.setup.cut.short = 以前のセットアップが途中で止まっており、完了できません。バケット内の空のフォルダを使用してください。何もオンになりませんでした。

journal.cli.backup.enable.refused.timeout = 保存先から時間内に応答がありませんでした。リポジトリと認証情報を確認してから、もう一度お試しください。何もオンになりませんでした。

journal.cli.backup.enable.repository.missing = リポジトリが見つかりませんでした。先に初期化するか、構成で{ $recovery_setting }を設定してください。

journal.cli.backup.error = エラー: { $message }

journal.cli.backup.existing.enable = バックアップはまだオフです。そのバックアップを使うには、{ $command_enable } { $use_existing_backup_flag }を実行してください。

journal.cli.backup.existing.lead = ジャーナルのバックアップがすでにそこにあります。使うと、新しいコピーが既存のコピーに追加されます。別のコンピューター上のジャーナルのコピーもそこにバックアップしている場合、両方のコンピューターが1つのバックアップを共有することになります。どちらか一方でバックアップをオフにして削除すると、両方のバックアップが削除されます。

journal.cli.backup.existing.switch = 何も保存されませんでした。そのバックアップを使うには、{ $confirm_new_repository_flag } { $use_existing_backup_flag }を付けてもう一度実行してください。

journal.cli.backup.help.destination = usage: { $syntax }

journal.cli.backup.help.offload = usage: { $syntax }

journal.cli.backup.help.recovery.key = usage: { $syntax }

journal.cli.backup.help.root = usage: { $syntax }

journal.cli.backup.hosted.field = { $name }がありません。

journal.cli.backup.init.code = リポジトリの初期化に失敗しました ({ $code_field }{ $returncode })。

journal.cli.backup.init.failed = リポジトリの初期化に失敗しました。

journal.cli.backup.init.retained = リポジトリの初期化に失敗しました。残っている処理の状態の確認が必要です。

journal.cli.backup.input.io = { $stdin_stream }のI/Oエラーです。

journal.cli.backup.input.json = { $stdin_stream }の{ $json_format }が無効です: { $error }

journal.cli.backup.input.limit = { $stdin_stream }のリクエストが{ $json_format }入力の上限を超えています。

journal.cli.backup.input.object = { $stdin_stream }には{ $json_format }オブジェクトが必要です。

journal.cli.backup.offload.media.byte.overflow = メディアのバイト合計がオーバーフローしました

journal.cli.backup.offload.media.file.overflow = メディアのファイル合計がオーバーフローしました

journal.cli.backup.offload.preview.held = バックアップへの移動の読み取り専用プレビューは利用できません。移動処理は開始されませんでした。

journal.cli.backup.offload.restore.day.invalid = 日付が無効です。

journal.cli.backup.offload.restore.day.or.all = 日付か{ $all_flag }のどちらか一方を指定してください。

journal.cli.backup.offload.restore.day.required = 日付または{ $all_flag }を指定してください。

journal.cli.backup.offload.restore.heading = バックアップへ移動したファイルの復元:

journal.cli.backup.offload.restore.reason.archive.unbound = 一部のファイルがどのバックアップにあるかジャーナルが判別できないため、復元されませんでした

journal.cli.backup.offload.restore.reason.auth.failed = ジャーナルが使っているキーでバックアップを開けませんでした

journal.cli.backup.offload.restore.reason.backup.not.ready = バックアップがセットアップされていないため、バックアップへ移動済みのファイルを取り戻せません

journal.cli.backup.offload.restore.reason.destination.admission.failed = ジャーナルがバックアップを開けませんでした

journal.cli.backup.offload.restore.reason.failed = 復元が完了する前に停止しました

journal.cli.backup.offload.restore.reason.file.unreadable = { $quantity ->
   *[other] { $count }個のファイルをバックアップから読み取れませんでした
}

journal.cli.backup.offload.restore.reason.hosted.entitlement.inactive = サービスポータルで暗号化バックアップがオンになっていないため、復元を停止しました

journal.cli.backup.offload.restore.reason.insufficient.free.space = このコンピューターにファイルを戻すための空き容量が足りません

journal.cli.backup.offload.restore.reason.ledger.degraded = バックアップに何が入っているかの控えの一部を読み取れなかったため、何を復元するかジャーナルが判別できません

journal.cli.backup.offload.restore.reason.legacy.read.failed = 以前のバージョンのジャーナルがバックアップへ移動したメディアのバックアップコピーを読み取れなかったため、復元されませんでした

journal.cli.backup.offload.restore.reason.legacy.review.held = 以前のバージョンのジャーナルがバックアップへ移動したメディアをバックアップと照合できなかったため、復元されませんでした

journal.cli.backup.offload.restore.reason.legacy.verification.failed = 以前のバージョンのジャーナルがバックアップへ移動したメディアのバックアップコピーが記録と一致しなかったため、復元されませんでした

journal.cli.backup.offload.restore.reason.locked = ジャーナルまたはバックアップが処理中だったため、復元を停止しました。数分後にもう一度お試しください。それでも繰り返す場合は、ヘルプを見てください

journal.cli.backup.offload.restore.reason.missing.file.after.restore = 復元で戻ってくるはずのファイルが見つかりません

journal.cli.backup.offload.restore.reason.nothing.to.restore = バックアップへ移動済みのファイルがなく、復元するものはありませんでした

journal.cli.backup.offload.restore.reason.rclone.unavailable = { $rclone_program }プログラムは利用できません

journal.cli.backup.offload.restore.reason.repo.missing = 保存先にバックアップが見つかりませんでした

journal.cli.backup.offload.restore.reason.restic.unavailable = バックアッププログラムの{ $restic_program }は利用できません

journal.cli.backup.offload.restore.reason.restore.conflict = 1つ以上のファイルについて、戻す先に別のファイルがすでにあったため、そのファイルを残し、バックアップコピーは復元されませんでした

journal.cli.backup.offload.restore.reason.restore.held = 復元を進められませんでした

journal.cli.backup.offload.restore.reason.restore.not.published = 今回は1つ以上のファイルをジャーナルに戻せませんでしたが、ほかのファイルで置き換えることはしていません。あとでもう一度お試しください

journal.cli.backup.offload.restore.reason.segment.identity = 一部のファイルをジャーナル内のどの録音にも対応付けられなかったため、復元されませんでした

journal.cli.backup.offload.restore.reason.segment.missing = 一部のファイルが属する録音がジャーナルにもうないため、復元されませんでした

journal.cli.backup.offload.restore.reason.stream.marker.failed = ファイルは復元されましたが、その後のジャーナルの記録の更新に失敗しました

journal.cli.backup.offload.restore.reason.timeout = バックアップからの応答に時間がかかりすぎたため、復元を停止しました

journal.cli.backup.offload.restore.reason.unknown.code = 理由不明で停止しました ({ $code })

journal.cli.backup.offload.restore.reason.verification.failed = 復元したファイルが本来の内容と一致しなかったため、破損している可能性があります

journal.cli.backup.offload.restore.step.unreadable = 同じ復元をもう一度実行してください。それでもすべて戻らない場合は、ヘルプを見てください。すべて戻るまでバックアップはそのままにしてください。オフにしたり、保存先を変更したりしないでください。戻らなかったデータの唯一のコピーがそこに残っている可能性があります。

journal.cli.backup.offload.restore.unfinished = 復元が正常に完了しませんでした。あとでもう一度お試しください。

journal.cli.backup.offload.status.heading = バックアップへの移動:

journal.cli.backup.offload.status.invalid = バックアップへの移動のステータスが無効です。

journal.cli.backup.offload.status.overflow = メディアのステータス合計がオーバーフローしました

journal.cli.backup.offload.use.installed = インストール済みの{ $program }コマンドで`{ $command_offload_run }`を実行してください。

journal.cli.backup.output.json = { $json_format }出力を生成できませんでした。

journal.cli.backup.pause.already = バックアップはすでに一時停止中です。

journal.cli.backup.pause.complete = バックアップを一時停止しました。再開するには`{ $command_resume }`を実行してください。

journal.cli.backup.pause.off = バックアップはオフのため、一時停止するものがありません。

journal.cli.backup.paused = バックアップは一時停止中のため、何も実行されませんでした。再開するには`{ $resume }`を実行してください。

journal.cli.backup.payload.backend = 保存先の種類が指定されていません。

journal.cli.backup.payload.credential = 認証情報がありません: { $key }。

journal.cli.backup.payload.credentials = 認証情報がありません。

journal.cli.backup.payload.recovery.key = { $key_field }がありません。

journal.cli.backup.payload.repository = リポジトリがありません。

journal.cli.backup.payload.unsupported = 対応していない保存先の種類です。

journal.cli.backup.prune.busy = バックアップのチェックか、古いバックアップの別の削除処理が実行中のため、今回は実行されませんでした。あとでもう一度お試しください。

journal.cli.backup.prune.complete = 保持設定に基づく古いバックアップの削除が完了しました。

journal.cli.backup.prune.damaged = チェックでバックアップの破損が見つかったため、古いバックアップの削除を保留しています。この問題についてヘルプを見てください。それまでバックアップはそのままにし、オフにしたり保存先を変更したりしないでください。

journal.cli.backup.prune.detail.failure.rclone.unavailable = 古いバックアップの削除に失敗しました: { $rclone_program }プログラムは利用できません。{ $detail_field }{ $detail }

journal.cli.backup.prune.detail.failure.restic.unavailable = 古いバックアップの削除に失敗しました: バックアッププログラムの{ $restic_program }は利用できません。{ $detail_field }{ $detail }

journal.cli.backup.prune.failure.access = 古いバックアップの削除に失敗しました: 保存先でこの書き込みの権限が拒否されました。

journal.cli.backup.prune.failure.auth.failed = 古いバックアップの削除に失敗しました: バックアップキーで保存先を開けませんでした。

journal.cli.backup.prune.failure.binding.invalid = 古いバックアップの削除に失敗しました: ジャーナルと暗号化バックアップの紐付けが拒否されました。

journal.cli.backup.prune.failure.binding.superseded = 古いバックアップの削除に失敗しました: ジャーナルの別のコピーが暗号化バックアップを引き継ぎました。

journal.cli.backup.prune.failure.broker.error = 古いバックアップの削除に失敗しました: { $company }が運営するバックアップサービスがリクエストを完了できませんでした。

journal.cli.backup.prune.failure.broker.unreachable = 古いバックアップの削除に失敗しました: { $company }が運営するバックアップサービスに接続できませんでした。

journal.cli.backup.prune.failure.bucket.not.found = 古いバックアップの削除に失敗しました: この認証情報ではリポジトリに指定されたバケットを開けません。

journal.cli.backup.prune.failure.failed = 古いバックアップの削除に失敗しました: エラーで停止しました。

journal.cli.backup.prune.failure.journal.path.unresolved = 古いバックアップの削除に失敗しました: ジャーナルが見つかりませんでした。

journal.cli.backup.prune.failure.locked = 古いバックアップの削除に失敗しました: 保存先のバックアップがロック中です。通常は実行中または中断された処理が原因です。

journal.cli.backup.prune.failure.not.turned.on.in.portal = 古いバックアップの削除に失敗しました: サービスポータルで暗号化バックアップがオンになっていません。

journal.cli.backup.prune.failure.rclone.unavailable = 古いバックアップの削除に失敗しました: { $rclone_program }プログラムは利用できません。

journal.cli.backup.prune.failure.repo.exists = 古いバックアップの削除に失敗しました: そこにはすでにバックアップがあります。

journal.cli.backup.prune.failure.repo.missing = 古いバックアップの削除に失敗しました: バックアップの保存先が見つかりませんでした。

journal.cli.backup.prune.failure.repository.unsupported = 古いバックアップの削除に失敗しました: バックアップ設定内のリポジトリが、保存先の種類に合わせて{ $s3_backend }または{ $b2_backend }で始まっていません。

journal.cli.backup.prune.failure.restic.unavailable = 古いバックアップの削除に失敗しました: バックアッププログラムの{ $restic_program }は利用できません。

journal.cli.backup.prune.failure.timeout = 古いバックアップの削除に失敗しました: 実行に時間がかかりすぎて停止しました。

journal.cli.backup.prune.failure.unknown.code = 古いバックアップの削除に失敗しました: 理由不明で停止しました ({ $code })。

journal.cli.backup.prune.failure.unreachable = 古いバックアップの削除に失敗しました: 保存先に接続できませんでした。

journal.cli.backup.prune.skipped = 古いバックアップの削除をスキップしました (オフまたは未構成のため)。

journal.cli.backup.recovery.key.missing = 復旧キーが設定されていません。

journal.cli.backup.restore.already.set.up = 復元を開始できませんでした: ジャーナルはすでにセットアップ済みのため、上書き復元できません。バックアップを使うには、新しいジャーナルを開始し、セットアップ中に復元を選んでください。

journal.cli.backup.restore.begun.backup.not.found = 復元に失敗しました: 以前の復元が途中で止まっており、コピー元のバックアップが入力したストレージにありません。最初にストレージの詳細を入力した場合は、同じ詳細を入力してください。入力していない場合は、`solstone journal recovery retry`を実行してください。または新しいジャーナルを開始し、セットアップ中に復元を選んでください。

journal.cli.backup.restore.complete = 復元が完了しました: { $counters }、{ $integrity_field }{ $integrity }、{ $resume_field }{ $resumable }。

journal.cli.backup.restore.degraded.integrity.failed = 復元の完了時に問題が発生しました: { $counters }。バックアップの整合性チェックに失敗し、破損している可能性があるため、ジャーナルはこのバックアップを使うように設定されていません ({ $reason_field }{ $code })。

journal.cli.backup.restore.degraded.integrity.unverified = 復元の完了時に問題が発生しました: { $counters }。その後のチェックでバックアップに問題がないか確認できなかったため、ジャーナルはこのバックアップを使うように設定されていません ({ $reason_field }{ $code })。

journal.cli.backup.restore.degraded.other = 復元の完了時に問題が発生しました: { $counters }。不完全な検証データで復元が完了しました ({ $reason_field }{ $code })。

journal.cli.backup.restore.degraded.restore.summary.missing = 復元の完了時に問題が発生しました: { $counters }。復元の要約がないか、形式が正しくありません ({ $reason_field }{ $code })。

journal.cli.backup.restore.failed.counters = 復元に失敗しました: { $counters }。

journal.cli.backup.restore.failure.access = 復元に失敗しました: この認証情報による保存先へのアクセスが拒否されました。{ $counters }。

journal.cli.backup.restore.failure.auth.failed = 復元に失敗しました: 入力した復旧キーではこのバックアップを開けません。{ $counters }。

journal.cli.backup.restore.failure.body.rebuild.failed = 復元に失敗しました: 復元したファイルからジャーナルを再構築できませんでした。{ $counters }。

journal.cli.backup.restore.failure.bucket.not.found = 復元に失敗しました: この認証情報ではリポジトリに指定されたバケットを開けません。{ $counters }。

journal.cli.backup.restore.failure.credentials.refused = 復元に失敗しました: 保存先が認証情報を拒否しました。{ $counters }。

journal.cli.backup.restore.failure.destination.admission.failed = 復元に失敗しました: 保存先に接続できませんでした。{ $counters }。

journal.cli.backup.restore.failure.destination.invalid = 復元に失敗しました: 保存先が無効です。{ $counters }。

journal.cli.backup.restore.failure.destination.publish.failed = 復元に失敗しました: 復元したジャーナルを復元先に保存できませんでした。{ $counters }。

journal.cli.backup.restore.failure.full.scan.failed = 復元に失敗しました: 復元したジャーナルのフルスキャンに失敗しました。{ $counters }。

journal.cli.backup.restore.failure.insufficient.free.space = 復元に失敗しました: この復元のための空き容量が足りないため、何も変更されませんでした。{ $counters }。

journal.cli.backup.restore.failure.integrity.check.io.failed = 復元に失敗しました: 復元したファイルをチェックできませんでした。{ $counters }。

journal.cli.backup.restore.failure.integrity.failed = 復元に失敗しました: バックアップの整合性チェックに失敗し、破損している可能性があるため、ジャーナルはこのバックアップを使うように設定されていません。{ $counters }。

journal.cli.backup.restore.failure.integrity.unverified = 復元に失敗しました: その後のチェックでバックアップに問題がないか確認できなかったため、ジャーナルはまだ使える状態ではありません。{ $counters }。同じ復元をもう一度実行するか、代わりに新しいジャーナルを開始してください。

journal.cli.backup.restore.failure.invalid.key = 復元に失敗しました: 入力した復旧キーはこのバックアップと一致しません。{ $counters }。

journal.cli.backup.restore.failure.journal.already.set.up = 復元に失敗しました: ジャーナルはすでにセットアップ済みのため、上書き復元できません。バックアップを使うには、新しいジャーナルを開始し、セットアップ中に復元を選んでください。{ $counters }。

journal.cli.backup.restore.failure.journal.snapshot.not.found = 復元に失敗しました: ジャーナルのバックアップが見つかりませんでした。{ $counters }。

journal.cli.backup.restore.failure.locked = 復元に失敗しました: 保存先のバックアップが処理中です。{ $counters }。

journal.cli.backup.restore.failure.recovery.confirmation.publish.failed = 復元に失敗しました: 復旧の確認情報を保存できませんでした。{ $counters }。

journal.cli.backup.restore.failure.recovery.key.publish.failed = 復元に失敗しました: 復旧キーを保存できませんでした。{ $counters }。

journal.cli.backup.restore.failure.repo.missing = 復元に失敗しました: 保存先にバックアップがありません。{ $counters }。

journal.cli.backup.restore.failure.restic.unavailable = 復元に失敗しました: バックアッププログラムの{ $restic_program }は利用できません。{ $counters }。

journal.cli.backup.restore.failure.restore.failed = 復元に失敗しました: 復元が完了しませんでした。{ $counters }。

journal.cli.backup.restore.failure.restore.io.failed = 復元に失敗しました: 復元中にファイルを書き込めませんでした。{ $counters }。

journal.cli.backup.restore.failure.restore.record.failed = 復元に失敗しました: 復元の結果を残せませんでした。{ $counters }。

journal.cli.backup.restore.failure.restore.summary.missing = 復元に失敗しました: 復元は完了しましたが、要約がありません。{ $counters }。

journal.cli.backup.restore.failure.snapshot.catalog.invalid = 復元に失敗しました: バックアップの一覧が無効です。{ $counters }。

journal.cli.backup.restore.failure.snapshot.list.failed = 復元に失敗しました: バックアップの一覧を取得できませんでした。{ $counters }。

journal.cli.backup.restore.failure.snapshot.list.io.failed = 復元に失敗しました: バックアップの一覧を読み取れませんでした。{ $counters }。

journal.cli.backup.restore.failure.snapshot.selection.ambiguous = 復元に失敗しました: 複数のバックアップが一致し、自動で選べませんでした。{ $counters }。

journal.cli.backup.restore.failure.timeout = 復元に失敗しました: 実行に時間がかかりすぎて停止しました。{ $counters }。

journal.cli.backup.restore.failure.unknown.code = 復元に失敗しました: 理由不明で停止しました ({ $code })。{ $counters }。

journal.cli.backup.restore.hosted.choose.ambiguous = スナップショット'{ $snapshot }'が複数のバックアップに一致したため、復元対象として選べません。

journal.cli.backup.restore.hosted.choose.cancelled = バックアップを選ぶ前に復元がキャンセルされました。

journal.cli.backup.restore.hosted.choose.empty = この復元で見つかったバックアップはありません。

journal.cli.backup.restore.hosted.choose.heading = 利用できるバックアップ:

journal.cli.backup.restore.hosted.choose.invalid = 一覧の番号、スナップショットID、またはキャンセルする場合は{ $quit }を入力してください。

journal.cli.backup.restore.hosted.choose.missing = スナップショット'{ $snapshot }'に一致するバックアップが見つかりませんでした。

journal.cli.backup.restore.hosted.choose.noninteractive = 複数のバックアップがあります。1つ選ぶには{ $flag }を付けて再実行してください。

journal.cli.backup.restore.hosted.choose.prompt = バックアップ番号またはスナップショットIDを入力してください (キャンセルは{ $quit }):

journal.cli.backup.restore.hosted.done = 復元が完了しました。

journal.cli.backup.restore.hosted.done.snapshot = バックアップ{ $snapshot }を復元しました。

journal.cli.backup.restore.hosted.error.capability = 復元セッションを開始できませんでした。

journal.cli.backup.restore.hosted.error.degraded = 復元の完了時に問題が発生し、確認が必要です。

journal.cli.backup.restore.hosted.error.failed = 復元に失敗しました。

journal.cli.backup.restore.hosted.error.operation.missing = 完了前に復元のステータス報告が止まりました。

journal.cli.backup.restore.hosted.error.portal.url = ジャーナルが安全でない承認URLまたは空の承認URLを返しました。

journal.cli.backup.restore.hosted.error.recovery.mismatch = 指定したスナップショットまたはサブツリーが保留中の復旧 ({ $snapshot }, { $subtree })と一致しません。

journal.cli.backup.restore.hosted.error.recovery.not.hosted = ジャーナルは{ $company }が運営する暗号化バックアップではなく、自分で用意したストレージからの復旧で一時停止しています。代わりに{ $cmd }を実行してください。

journal.cli.backup.restore.hosted.error.recovery.state = ジャーナルは復旧中 ({ $state })で一時停止しているため、今は{ $company }が運営する暗号化バックアップの復元を開始できません。確認するには{ $cmd }を実行してください。

journal.cli.backup.restore.hosted.error.refused = 復元が拒否されました。

journal.cli.backup.restore.hosted.error.subscription = 暗号化バックアップはまだオンになっていません。サービスポータルでオンにしてから、もう一度復元をお試しください。

journal.cli.backup.restore.hosted.error.timeout = 復元の承認待ちがタイムアウトしました。

journal.cli.backup.restore.hosted.help = usage: { $cmd }{ $line_break }{ $line_break }セットアップ中か、そのバックアップからの復旧が一時停止しているときに、{ $company }が運営する暗号化バックアップを、実行中のジャーナルのローカル接続経由で復元します。{ $line_break }{ $line_break }オプション:{ $line_break }  { $flag_file }  ファイルから復旧キーを読み取る{ $line_break }  { $flag_stdin }        標準入力から復旧キーを読み取る{ $line_break }  { $flag_snap }           復元するスナップショットID (または復旧時の検証対象){ $line_break }  { $flag_sub }       想定するサブツリーを検証する{ $line_break }  { $flag_wait }       サービスポータルの承認を待つ秒数 (デフォルト900){ $line_break }  { $flag_poll }      ステータス確認の間隔秒数 (デフォルト2){ $line_break }  { $flag_no_qr }                     ターミナルへのQRコード表示をスキップする{ $line_break }  { $flag_ascii }                  ターミナルのQRコードを通常のASCII文字で描画する{ $line_break }  { $flag_json }                      JSON結果を1件出力する (承認リンクはstderrへ)

journal.cli.backup.restore.hosted.portal = サービスポータルで復元を承認してください (どのブラウザでも可): { $url }

journal.cli.backup.restore.hosted.prompt.key = 復旧キー:

journal.cli.backup.restore.hosted.usage.missing.value = { $flag }の値がありません。

journal.cli.backup.restore.hosted.usage.positive.int = { $flag }は正の整数の秒数である必要があります。

journal.cli.backup.restore.hosted.usage.unknown = { $cmd }の不明なオプションまたは引数です: { $arg }

journal.cli.backup.restore.hosted.waiting = サービスポータルで承認を待っています…

journal.cli.backup.restore.recording.failure.body.rebuild.failed = 結果の記録にも失敗しました: 復元したファイルからジャーナルを再構築できませんでした。

journal.cli.backup.restore.recording.failure.destination.admission.failed = 結果の記録にも失敗しました: 保存先に接続できませんでした。

journal.cli.backup.restore.recording.failure.destination.invalid = 結果の記録にも失敗しました: 保存先が無効です。

journal.cli.backup.restore.recording.failure.destination.publish.failed = 結果の記録にも失敗しました: 復元したジャーナルを復元先に保存できませんでした。

journal.cli.backup.restore.recording.failure.full.scan.failed = 結果の記録にも失敗しました: 復元したジャーナルのフルスキャンに失敗しました。

journal.cli.backup.restore.recording.failure.insufficient.free.space = 結果の記録にも失敗しました: この復元のための空き容量が足りないため、何も変更されませんでした。

journal.cli.backup.restore.recording.failure.integrity.check.io.failed = 結果の記録にも失敗しました: 復元したファイルをチェックできませんでした。

journal.cli.backup.restore.recording.failure.integrity.failed = 結果の記録にも失敗しました: バックアップの整合性チェックに失敗し、破損している可能性があるため、ジャーナルはこのバックアップを使うように設定されていません。

journal.cli.backup.restore.recording.failure.integrity.unverified = 結果の記録にも失敗しました: その後のチェックでバックアップに問題がないか確認できなかったため、ジャーナルはまだ使える状態ではありません。

journal.cli.backup.restore.recording.failure.invalid.key = 結果の記録にも失敗しました: 入力した復旧キーはこのバックアップと一致しません。

journal.cli.backup.restore.recording.failure.journal.already.set.up = 結果の記録にも失敗しました: ジャーナルはすでにセットアップ済みのため、上書き復元できません。

journal.cli.backup.restore.recording.failure.journal.snapshot.not.found = 結果の記録にも失敗しました: ジャーナルのバックアップが見つかりませんでした。

journal.cli.backup.restore.recording.failure.recovery.confirmation.publish.failed = 結果の記録にも失敗しました: 復旧の確認情報を保存できませんでした。

journal.cli.backup.restore.recording.failure.recovery.key.publish.failed = 結果の記録にも失敗しました: 復旧キーを保存できませんでした。

journal.cli.backup.restore.recording.failure.restic.unavailable = 結果の記録にも失敗しました: バックアッププログラムの{ $restic_program }は利用できません。

journal.cli.backup.restore.recording.failure.restore.failed = 結果の記録にも失敗しました: 復元が完了しませんでした。

journal.cli.backup.restore.recording.failure.restore.io.failed = 結果の記録にも失敗しました: 復元中にファイルを書き込めませんでした。

journal.cli.backup.restore.recording.failure.restore.record.failed = 結果の記録にも失敗しました: 復元の結果を残せませんでした。

journal.cli.backup.restore.recording.failure.restore.summary.missing = 結果の記録にも失敗しました: 復元は完了しましたが、要約がありません。

journal.cli.backup.restore.recording.failure.snapshot.catalog.invalid = 結果の記録にも失敗しました: バックアップの一覧が無効です。

journal.cli.backup.restore.recording.failure.snapshot.list.failed = 結果の記録にも失敗しました: バックアップの一覧を取得できませんでした。

journal.cli.backup.restore.recording.failure.snapshot.list.io.failed = 結果の記録にも失敗しました: バックアップの一覧を読み取れませんでした。

journal.cli.backup.restore.recording.failure.snapshot.selection.ambiguous = 結果の記録にも失敗しました: 複数のバックアップが一致し、自動で選べませんでした。

journal.cli.backup.restore.recording.failure.unknown.code = 結果の記録にも失敗しました: 理由不明で停止しました ({ $code })。

journal.cli.backup.restore.unrecorded = 復元は完了しましたが、結果の記録に失敗しました: { $counters } ({ $reason_field }{ $restore_record })。

journal.cli.backup.resume.complete = バックアップを再開しました。次のバックアップは通常のスケジュールで実行されます。

journal.cli.backup.resume.not.paused = バックアップは一時停止中ではありません。

journal.cli.backup.rotation.failed = ローテーションに失敗しました: 処理に失敗しました。

journal.cli.backup.rotation.failure.access = ローテーションに失敗しました: 保存先でこの書き込みの権限が拒否されました。

journal.cli.backup.rotation.failure.auth.failed = ローテーションに失敗しました: バックアップキーで保存先を開けませんでした。

journal.cli.backup.rotation.failure.backup.setup.changed = 復旧キーの変更が終わる前にバックアップの設定が変わったため、キーをもう一度置き換えても完了できません。`{ $command_show }`を実行して新しいキーを保存し、古いキーも残してください。その後、ヘルプを見てください。

journal.cli.backup.rotation.failure.binding.invalid = ローテーションに失敗しました: ジャーナルと暗号化バックアップの紐付けが拒否されました。

journal.cli.backup.rotation.failure.binding.superseded = ローテーションに失敗しました: ジャーナルの別のコピーが暗号化バックアップを引き継ぎました。

journal.cli.backup.rotation.failure.broker.error = ローテーションに失敗しました: { $company }が運営するバックアップサービスがリクエストを完了できませんでした。

journal.cli.backup.rotation.failure.broker.unreachable = ローテーションに失敗しました: { $company }が運営するバックアップサービスに接続できませんでした。

journal.cli.backup.rotation.failure.bucket.not.found = ローテーションに失敗しました: この認証情報ではリポジトリに指定されたバケットを開けません。

journal.cli.backup.rotation.failure.credentials.refused = ローテーションに失敗しました: 保存先が認証情報を拒否しました。

journal.cli.backup.rotation.failure.failed = ローテーションに失敗しました: エラーで停止しました。

journal.cli.backup.rotation.failure.journal.busy = ジャーナルへの別の変更がまだ実行中です。少し待ってからもう一度お試しください。

journal.cli.backup.rotation.failure.journal.path.unresolved = ローテーションに失敗しました: ジャーナルが見つかりませんでした。

journal.cli.backup.rotation.failure.locked = ローテーションに失敗しました: 保存先のバックアップがロック中です。通常は実行中または中断された処理が原因です。

journal.cli.backup.rotation.failure.not.turned.on.in.portal = ローテーションに失敗しました: サービスポータルで暗号化バックアップがオンになっていません。

journal.cli.backup.rotation.failure.pds.recovery.bound = ジャーナルのパーソナルデータサーバーが復旧キーに依存しているため、復旧キーを置き換えられません。

journal.cli.backup.rotation.failure.rclone.unavailable = ローテーションに失敗しました: { $rclone_program }プログラムは利用できません。

journal.cli.backup.rotation.failure.recovery.key.refused = ジャーナルに保存されている復旧キーではこのバックアップを開けないため、ここでキーを置き換えられません。この問題についてヘルプを見てください。

journal.cli.backup.rotation.failure.repo.exists = ローテーションに失敗しました: そこにはすでにバックアップがあります。

journal.cli.backup.rotation.failure.repo.missing = ローテーションに失敗しました: バックアップの保存先が見つかりませんでした。

journal.cli.backup.rotation.failure.repository.unsupported = ローテーションに失敗しました: バックアップ設定内のリポジトリが、保存先の種類に合わせて{ $s3_backend }または{ $b2_backend }で始まっていません。

journal.cli.backup.rotation.failure.restic.unavailable = ローテーションに失敗しました: バックアッププログラムの{ $restic_program }は利用できません。

journal.cli.backup.rotation.failure.timeout = ローテーションに失敗しました: 実行に時間がかかりすぎて停止しました。

journal.cli.backup.rotation.failure.unknown.code = ローテーションに失敗しました: 理由不明で停止しました ({ $code })。

journal.cli.backup.rotation.failure.unreachable = ローテーションに失敗しました: 保存先に接続できませんでした。

journal.cli.backup.rotation.key = 新しい復旧キー (書き留めてください):{ $line_break }{ $key_grid }

journal.cli.backup.rotation.keys.changing = 新しい復旧キーへの変更が完了しませんでした。`{ $command_show }`を実行して新しいキーを保存し、古いキーも残してください。同じ新しいキーで完了させるには、もう一度キーを置き換えてください。それでもうまくいかない場合は、ヘルプを見てください。

journal.cli.backup.rotation.keys.replaced = `{ $command_show }`を実行して表示されるキーを保存してください。現在、そのキーでバックアップを開けます。

journal.cli.backup.rotation.keys.unchanged = 復旧キーは置き換えられませんでした。保存済みのキーをそのまま保管してください。

journal.cli.backup.rotation.skipped = 復旧キーのローテーションをスキップしました (バックアップが未構成のため)。

journal.cli.backup.run.complete = バックアップが完了しました (スナップショット{ $snapshot })。

journal.cli.backup.run.failure.access = バックアップに失敗しました: 保存先でこの書き込みの権限が拒否されました。

journal.cli.backup.run.failure.auth.failed = バックアップに失敗しました: バックアップキーで保存先を開けませんでした。

journal.cli.backup.run.failure.binding.invalid = バックアップに失敗しました: ジャーナルと暗号化バックアップの紐付けが拒否されました。

journal.cli.backup.run.failure.binding.superseded = バックアップに失敗しました: ジャーナルの別のコピーが暗号化バックアップを引き継ぎました。

journal.cli.backup.run.failure.broker.error = バックアップに失敗しました: { $company }が運営するバックアップサービスがリクエストを完了できませんでした。

journal.cli.backup.run.failure.broker.unreachable = バックアップに失敗しました: { $company }が運営するバックアップサービスに接続できませんでした。

journal.cli.backup.run.failure.bucket.not.found = バックアップに失敗しました: この認証情報ではリポジトリに指定されたバケットを開けません。

journal.cli.backup.run.failure.failed = バックアップに失敗しました: エラーで停止しました。

journal.cli.backup.run.failure.journal.path.unresolved = バックアップに失敗しました: ジャーナルが見つかりませんでした。

journal.cli.backup.run.failure.locked = バックアップに失敗しました: 保存先のバックアップがロック中です。通常は実行中または中断された処理が原因です。

journal.cli.backup.run.failure.not.turned.on.in.portal = バックアップに失敗しました: サービスポータルで暗号化バックアップがオンになっていません。

journal.cli.backup.run.failure.rclone.unavailable = バックアップに失敗しました: { $rclone_program }プログラムは利用できません。

journal.cli.backup.run.failure.repo.exists = バックアップに失敗しました: そこにはすでにバックアップがあります。

journal.cli.backup.run.failure.repo.missing = バックアップに失敗しました: バックアップの保存先が見つかりませんでした。

journal.cli.backup.run.failure.repository.unsupported = バックアップに失敗しました: バックアップ設定内のリポジトリが、保存先の種類に合わせて{ $s3_backend }または{ $b2_backend }で始まっていません。

journal.cli.backup.run.failure.restic.unavailable = バックアップに失敗しました: バックアッププログラムの{ $restic_program }は利用できません。

journal.cli.backup.run.failure.timeout = バックアップに失敗しました: 実行に時間がかかりすぎて停止しました。

journal.cli.backup.run.failure.unknown.code = バックアップに失敗しました: 理由不明で停止しました ({ $code })。

journal.cli.backup.run.failure.unreachable = バックアップに失敗しました: 保存先に接続できませんでした。

journal.cli.backup.run.partial.snapshot.count = { $quantity ->
   *[other] バックアップは一部のみ完了しました (スナップショット{ $snapshot })。{ $count }個のファイルを読み取れなかったため、含まれていません。修正したら、もう一度`{ $command }`を実行してください。
}

journal.cli.backup.run.partial.snapshot.count.reason = { $quantity ->
   *[other] バックアップは一部のみ完了しました (スナップショット{ $snapshot })。{ $count }個のファイルを読み取れなかったため、含まれていません。最初の理由: { $reason }。修正したら、もう一度`{ $command }`を実行してください。
}

journal.cli.backup.run.partial.snapshot.unmeasured = バックアップは一部のみ完了しました (スナップショット{ $snapshot })。一部のファイルを読み取れなかったため、含まれていません。修正したら、もう一度`{ $command_run }`を実行してください。

journal.cli.backup.run.partial.unconfirmed.count = { $quantity ->
   *[other] バックアップは一部のみ完了しました。{ $count }個のファイルを読み取れなかったため、含まれていません。また、スナップショットを確認できませんでした。修正したら、もう一度`{ $command }`を実行してください。
}

journal.cli.backup.run.partial.unconfirmed.count.reason = { $quantity ->
   *[other] バックアップは一部のみ完了しました。{ $count }個のファイルを読み取れなかったため、含まれていません。また、スナップショットを確認できませんでした。最初の理由: { $reason }。修正したら、もう一度`{ $command }`を実行してください。
}

journal.cli.backup.run.partial.unconfirmed.unmeasured = バックアップは一部のみ完了しました。一部のファイルを読み取れなかったため、含まれていません。また、スナップショットを確認できませんでした。修正したら、もう一度`{ $command_run }`を実行してください。

journal.cli.backup.run.skipped = バックアップをスキップしました (オフまたは未構成のため)。

journal.cli.backup.run.taken.over = バックアップに失敗しました: ジャーナルの別のコピーが暗号化バックアップを引き継いだため、ここではオフになっています。

journal.cli.backup.skipped.turning.off = バックアップをオフにして削除しているため、今回は実行されませんでした。

journal.cli.backup.step.check.storage = ストレージまたは認証情報が変更された場合は、ジャーナルで「保存先を変更」を選んでください。それ以外の場合は、ヘルプを見てください。

journal.cli.backup.step.find.storage = バケットとフォルダがまだそこにあることを確認してください。移動した場合は、ジャーナルで「保存先を変更」を選んでください。なくなっている場合は、新しくセットアップする前にヘルプを見てください。

journal.cli.backup.step.guide = バックアップがうまくいかないとき: { $guide_link }

journal.cli.backup.step.if.this.stays = この状態が続く場合は、ヘルプを見てください。

journal.cli.backup.step.link.again = ジャーナルで「バックアップをセットアップ」を選んで、もう一度紐付けてください。sol pbcが以前のコピーをもう保持していない場合、新しいバックアップが始まります。再び紐付けが拒否される場合は、ヘルプを見てください。

journal.cli.backup.step.support = ヘルプ: { $support_link }

journal.cli.backup.step.try.by.hand = もう一度試すには`{ $command_run }`を実行してください。繰り返す場合は、ヘルプを見てください。

journal.cli.backup.step.turn.on.in.portal.then.try = そこでオンにしてから、ジャーナルで「今すぐバックアップ」を選んでください。暗号化バックアップが停止してから30日後に、sol pbcは保持しているバックアップを削除します。

journal.cli.backup.teardown.already.off = バックアップはすでにオフのため、オフにするものはありません。

journal.cli.backup.teardown.backup.only.held = 一部のメディアの唯一のコピーがバックアップにあるため、バックアップは変更されませんでした。先にバックアップページからすべて復元し、もう一度お試しください。

journal.cli.backup.teardown.confirm = { $yes_flag }がないため、バックアップの終了と消去は行いませんでした。実行すると、すべてのスナップショットが失われます。

journal.cli.backup.teardown.prelaunch.held = ここではバックアップのオフと削除は利用できません。バックアップは変更されませんでした。

journal.cli.backup.teardown.question.command = バックアップをオフにしてこれらもすべて削除するには、次を実行してください: { $command }

journal.cli.backup.usage.destination = { $command }: エラー: 認識できない引数: { $arguments }

journal.cli.backup.usage.missing.destination = { $command }: エラー: 次の引数が必要です: { $required }

journal.cli.backup.usage.missing.offload = { $command }: エラー: 次の引数が必要です: { $required }

journal.cli.backup.usage.missing.recovery.key = { $command }: エラー: 次の引数が必要です: { $required }

journal.cli.backup.usage.missing.root = { $command }: エラー: 次の引数が必要です: { $required }

journal.cli.backup.usage.offload = { $command }: エラー: 認識できない引数: { $arguments }

journal.cli.backup.usage.recovery.key = { $command }: エラー: 認識できない引数: { $arguments }

journal.cli.backup.usage.root = { $command }: エラー: 認識できない引数: { $arguments }

journal.cli.brain.arguments.invalid = { $command }: エラー: 無効な引数です

journal.cli.brain.busy = 思考は処理中です: すでにチェックが実行されています

journal.cli.brain.check.config = 思考のチェックに失敗しました: ジャーナルの構成を読み取れませんでした: { $detail }

journal.cli.brain.check.failure = 思考のチェックに失敗しました: { $detail }

journal.cli.brain.check.fingerprint.options = 想定する有効なフィンガープリントと想定する不在は同時に指定できません

journal.cli.brain.check.key.missing = プロバイダーにはキーが必要ですが、結果が保存されたかジャーナルで確認できませんでした。

journal.cli.brain.check.key.rejected = プロバイダーはこのキーを拒否しました。結果が保存されたかジャーナルで確認できませんでした。

journal.cli.brain.check.open.directory = { $path }のフラットディレクトリ配下を開く処理に失敗しました: { $reason }

journal.cli.brain.check.random = 安全なランダムバイトを生成できませんでした

journal.cli.brain.heading.blocked = 思考はブロックされています: { $reason }

journal.cli.brain.heading.blocked.component = 思考はブロックされています: { $reason } ({ $component })

journal.cli.brain.heading.checking = 思考を確認しています: { $reason }

journal.cli.brain.heading.checking.component = 思考を確認しています: { $reason } ({ $component })

journal.cli.brain.heading.other = 思考{ $state }: { $reason }

journal.cli.brain.heading.other.component = 思考{ $state }: { $reason } ({ $component })

journal.cli.brain.heading.unhealthy = 思考が動作していません: { $reason }

journal.cli.brain.heading.unhealthy.component = 思考が動作していません: { $reason } ({ $component })

journal.cli.brain.heading.unknown = 思考の状態は不明です: { $reason }

journal.cli.brain.heading.unknown.component = 思考の状態は不明です: { $reason } ({ $component })

journal.cli.brain.help.refresh = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $line_break }オプション:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_12 }このヘルプメッセージを表示して終了する{ $line_break }{ $indent_2 }{ $json_option }{ $gap_16 }通常出力の代わりに{ $json_format }を出力する{ $line_break }{ $syntax_continuation_7 }{ $line_break }{ $syntax_continuation_8 }{ $line_break }{ $syntax_continuation_9 }

journal.cli.brain.help.renew = usage: { $syntax }{ $line_break }{ $line_break }オプション:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_2 }このヘルプメッセージを表示して終了する

journal.cli.brain.help.root = usage: { $syntax }{ $line_break }{ $line_break }アクティブな頭脳のステータス確認と制限付きの更新CLIです。{ $line_break }{ $line_break }位置引数:{ $line_break }{ $syntax_continuation_5 }{ $line_break }    { $status }アクティブな頭脳のステータスを表示する{ $line_break }    { $refresh }アクティブな頭脳の制限付きチェックを1回実行する{ $line_break }{ $line_break }オプション:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_10 }このヘルプメッセージを表示して終了する

journal.cli.brain.help.status = usage: { $syntax }{ $line_break }{ $line_break }オプション:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_2 }このヘルプメッセージを表示して終了する{ $line_break }{ $indent_2 }{ $json_option }{ $gap_6 }通常出力の代わりに{ $json_format }を出力する

journal.cli.brain.hold.capacity = 認証情報の保留容量は利用できません

journal.cli.brain.hold.invalid.provider = 認証情報の保留に対応していないプロバイダーです

journal.cli.brain.hold.root.changed = 受け入れ済みのジャーナルのルートが変更されました

journal.cli.brain.hold.superseded = 認証情報の検証が置き換えられました

journal.cli.brain.hold.unavailable = 認証情報の保留状態を確認できません

journal.cli.brain.ready.byo = 思考の準備完了: 自分のモデル

journal.cli.brain.ready.byo.checked = 思考の準備完了: 自分のモデル、確認は{ $age }前

journal.cli.brain.ready.byo.model = 思考の準備完了: 自分のモデル{ $model }

journal.cli.brain.ready.byo.model.checked = 思考の準備完了: 自分のモデル{ $model }、確認は{ $age }前

journal.cli.brain.ready.local = 思考の準備完了: ローカル思考

journal.cli.brain.ready.local.checked = 思考の準備完了: ローカル思考、確認は{ $age }前

journal.cli.brain.ready.local.model = 思考の準備完了: ローカル思考{ $model }

journal.cli.brain.ready.local.model.checked = 思考の準備完了: ローカル思考{ $model }、確認は{ $age }前

journal.cli.brain.ready.other = 思考の準備完了: { $lane }

journal.cli.brain.ready.other.checked = 思考の準備完了: { $lane }、確認は{ $age }前

journal.cli.brain.ready.other.model = 思考の準備完了: { $lane } { $model }

journal.cli.brain.ready.other.model.checked = 思考の準備完了: { $lane } { $model }、確認は{ $age }前

journal.cli.brain.ready.spp = 思考の準備完了: コンフィデンシャル処理

journal.cli.brain.ready.spp.checked = 思考の準備完了: コンフィデンシャル処理、準備状況の確認は{ $age }前

journal.cli.brain.ready.spp.model = 思考の準備完了: コンフィデンシャル処理{ $model }

journal.cli.brain.ready.spp.model.checked = 思考の準備完了: コンフィデンシャル処理{ $model }、準備状況の確認は{ $age }前

journal.cli.brain.ready.unknown = 思考の準備完了: 不明

journal.cli.brain.ready.unknown.checked = 思考の準備完了: 不明、確認は{ $age }前

journal.cli.brain.ready.unknown.model = 思考の準備完了: 不明{ $model }

journal.cli.brain.ready.unknown.model.checked = 思考の準備完了: 不明{ $model }、確認は{ $age }前

journal.cli.brain.settlement.fingerprint.changed = 保護されたフィンガープリントキーが、検証後に変更されました

journal.cli.brain.settlement.publication.changed = 反映後に認証情報の検証が変更されました

journal.cli.brain.settlement.root.changed = 受け入れ済みのジャーナルのパスが変更されました

journal.cli.brain.settlement.selection.changed = 更新中に認証情報の選択が変更されました

journal.cli.brain.settlement.unconfirmed = 認証情報の検証結果の反映を確認できませんでした

journal.cli.brain.settlement.validation.changed = 更新後に認証情報の検証が変更されました

journal.cli.brain.usage = usage: { $syntax }

journal.cli.brain.validation.checking.aggregate.requires.matching.checking.marker = 確認中の集約状態には一致する確認中マーカーが必要です

journal.cli.brain.validation.checking.reason.is.not.valid.component.evidence = 確認中の理由はコンポーネントの有効な証拠ではありません

journal.cli.brain.validation.component.status.does.not.match.reason.aggregate = コンポーネントのステータスが理由の集約と一致しません

journal.cli.brain.validation.detail = { $field }: { $reason }

journal.cli.brain.validation.diagnostic.enum.value.not.allowed = 診断のenum値は許可されていません

journal.cli.brain.validation.diagnostic.key.not.allowed = 診断キーは許可されていません

journal.cli.brain.validation.diagnostic.value.must.be.an.enum.string = 診断値はenumの文字列である必要があります

journal.cli.brain.validation.does.not.match.aggregate.state = { $token_aggregate_state }と一致しません

journal.cli.brain.validation.expected.sha256.hex.string = { $token_sha_256 }の16進数文字列が必要です

journal.cli.brain.validation.is.required.when.status.is.ok = ステータスがokのときは必須です

journal.cli.brain.validation.missing.lane.applicable.evidence.without.higher.priority.cause = より優先度の高い原因がないのに、オプションに該当する証拠がありません

journal.cli.brain.validation.must.be.a.non.negative.integer = 非負の整数である必要があります

journal.cli.brain.validation.must.be.a.sha256.hex.digest = { $token_sha_256 }の16進数ハッシュである必要があります

journal.cli.brain.validation.must.be.a.string = 文字列である必要があります

journal.cli.brain.validation.must.be.a.string.or.null = 文字列またはnullである必要があります

journal.cli.brain.validation.must.be.an.integer = 整数である必要があります

journal.cli.brain.validation.must.be.an.iso8601.timestamp = { $token_iso_8601 }形式のタイムスタンプである必要があります

journal.cli.brain.validation.must.be.an.object = オブジェクトである必要があります

journal.cli.brain.validation.must.be.evidence.recordable = 証拠として残せる値である必要があります

journal.cli.brain.validation.must.be.non.empty = 空にできません

journal.cli.brain.validation.must.be.null.when.aggregate.state.is.ready = { $token_aggregate_state }がreadyのときはnullである必要があります

journal.cli.brain.validation.must.be.provider.key.invalid = { $token_provider_key_invalid }である必要があります

journal.cli.brain.validation.must.be.set.when.aggregate.state.is.not.ready = { $token_aggregate_state }がreadyでないときは設定が必要です

journal.cli.brain.validation.non.ok.evidence.requires.reason = ok以外の証拠には理由が必要です

journal.cli.brain.validation.not.attempted.is.only.valid.for.generate = { $token_not_attempted }はgenerateでのみ有効です

journal.cli.brain.validation.not.attempted.reason.must.repeat.causal.prerequisite.reason = { $token_not_attempted }の理由は原因となった前提条件の理由を繰り返す必要があります

journal.cli.brain.validation.not.attempted.requires.a.non.ok.prerequisite = { $token_not_attempted }にはok以外の前提条件が必要です

journal.cli.brain.validation.ok.evidence.requires.null.reason = okの証拠には理由としてnullが必要です

journal.cli.brain.validation.prerequisite.renewal.requires.ok.or.declared.failure = 前提条件の更新にはokまたは宣言された失敗が必要です

journal.cli.brain.validation.reason.not.allowed.for.evidence.component = 証拠のコンポーネントには許可されない理由です

journal.cli.brain.validation.record.aggregate.reason.does.not.match.evidence = レコードの集約と理由が証拠と一致しません

journal.cli.brain.validation.unknown.field = 不明なフィールドです

journal.cli.brain.validation.unknown.top.level.field = 不明な最上位フィールドです

journal.cli.brain.validation.unknown.value = 不明な値です

journal.cli.brain.validation.unsupported.binding.version = 対応していない紐付けバージョンです

journal.cli.brain.validation.unsupported.schema.version = 対応していないスキーマバージョンです

journal.cli.brain.writer.active.brain.fingerprint.is.unavailable = アクティブな頭脳のフィンガープリントは利用できません

journal.cli.brain.writer.brain.abandon.reason.is.not.recordable.evidence = 頭脳の中止理由は証拠として残せる値ではありません

journal.cli.brain.writer.brain.fingerprint.changed = 頭脳のフィンガープリントが変更されました

journal.cli.brain.writer.brain.fingerprint.key.is.unavailable = 頭脳のフィンガープリントキーは利用できません

journal.cli.brain.writer.brain.lane.changed = 頭脳のオプションが変更されました

journal.cli.brain.writer.brain.prerequisite.evidence.is.unsafe = 頭脳の前提条件の証拠は安全ではありません

journal.cli.brain.writer.brain.record.changed.during.inspection = 調査中に頭脳のレコードが変更されました

journal.cli.brain.writer.brain.refresh.checking.marker.is.absent = 頭脳の更新の確認中マーカーがありません

journal.cli.brain.writer.brain.refresh.permit.expired = 頭脳の更新許可の期限が切れました

journal.cli.brain.writer.brain.refresh.record.revision.changed = 頭脳の更新レコードのリビジョンが変更されました

journal.cli.brain.writer.brain.refresh.revision.changed = 頭脳の更新リビジョンが変更されました

journal.cli.brain.writer.brain.refresh.run.id.changed = 頭脳の更新実行IDが変更されました

journal.cli.brain.writer.brain.runtime.failure.marker.changed = 頭脳のランタイム障害マーカーが変更されました

journal.cli.brain.writer.configuration.rejection.changed.after.publication = 反映後に構成の拒否が変更されました

journal.cli.brain.writer.credential.authority.changed.during.inspection = 調査中に認証情報の管理元が変更されました

journal.cli.brain.writer.credential.authority.changed.during.observation = 観測中に認証情報の管理元が変更されました

journal.cli.brain.writer.credential.authority.is.not.an.object = 認証情報の管理元がオブジェクトではありません

journal.cli.brain.writer.credential.authority.is.unreadable = 認証情報の管理元を読み取れません

journal.cli.brain.writer.credential.binding.authority.could.not.be.read.error = 認証情報の紐付けの管理元を読み取れませんでした: { $error }

journal.cli.brain.writer.credential.hold.authority.changed = 認証情報の保留の管理元が変更されました

journal.cli.brain.writer.credential.hold.authority.is.not.an.object = 認証情報の保留の管理元がオブジェクトではありません

journal.cli.brain.writer.credential.hold.authority.is.unreadable.error = 認証情報の保留の管理元を読み取れませんでした: { $error }

journal.cli.brain.writer.credential.observation.authority.is.not.an.object = 認証情報の観測の管理元がオブジェクトではありません

journal.cli.brain.writer.credential.observation.authority.is.unreadable = 認証情報の観測の管理元を読み取れません

journal.cli.brain.writer.credential.observation.changed.during.refresh = 更新中に認証情報の観測値が変更されました

journal.cli.brain.writer.credential.observation.changed.during.work = 更新処理中に認証情報の観測値が変更されました

journal.cli.brain.writer.credential.observation.identity.is.invalid = 認証情報の観測値の識別子が無効です

journal.cli.brain.writer.credential.observation.lacks.original.binding = 認証情報の観測値に元の紐付けがありません

journal.cli.brain.writer.credential.observations.are.not.an.object = 認証情報の観測値がオブジェクトではありません

journal.cli.brain.writer.credential.process.state.changed.during.inspection = 調査中に認証情報のプロセス状態が変更されました

journal.cli.brain.writer.credential.publication.reservation.is.absent = 認証情報の反映の予約がありません

journal.cli.brain.writer.credential.rejection.changed.after.publication = 反映後に認証情報の拒否が変更されました

journal.cli.brain.writer.credential.rejection.changed.during.refresh = 更新中に認証情報の拒否が変更されました

journal.cli.brain.writer.credential.rejection.changed.during.validation = 検証中に認証情報の拒否が変更されました

journal.cli.brain.writer.field.must.be.an.object = { $field }はオブジェクトである必要があります

journal.cli.brain.writer.protected.fingerprint.key.changed.after.rejection = 保護されたフィンガープリントキーが、拒否後に変更されました

journal.cli.brain.writer.protected.fingerprint.key.changed.during.admission = 保護されたフィンガープリントキーが、受け入れ判定中に変更されました

journal.cli.brain.writer.protected.fingerprint.key.changed.during.inspection = 保護されたフィンガープリントキーが、調査中に変更されました

journal.cli.brain.writer.protected.fingerprint.key.changed.during.validation = 保護されたフィンガープリントキーが、検証中に変更されました

journal.cli.brain.writer.protected.fingerprint.key.is.absent.while.a.credential.binding.exists = 認証情報の紐付けがあるのに、保護されたフィンガープリントキーがありません

journal.cli.brain.writer.protected.fingerprint.key.is.absent.while.credential.authority.exists = 認証情報の管理元があるのに、保護されたフィンガープリントキーがありません

journal.cli.brain.writer.protected.fingerprint.key.is.unavailable = 保護されたフィンガープリントキーは利用できません

journal.cli.brain.writer.reason.is.not.recordable.evidence = 理由は証拠として残せる値ではありません

journal.cli.brain.writer.rejected.refresh.receipt.does.not.match.its.probe = 拒否された更新の控えがプローブと一致しません

journal.cli.brain.writer.rejection.receipt.root.provider.changed = 拒否の控えのルートまたはプロバイダーが変更されました

journal.cli.brain.writer.settled.credential.observation.changed.during.work = 確定した認証情報の観測値が、処理中に変更されました

journal.cli.brain.writer.validation.result.does.not.match.its.credential = 検証結果が認証情報と一致しません

journal.cli.brain.writer.validation.result.is.not.an.object = 検証結果がオブジェクトではありません

journal.cli.offload.guidance.changed.retry = 実行中にジャーナルが変更されたため、バックアップへの移動が停止しました。このコンピューターから削除されたものはありません。もう一度実行してください。

journal.cli.offload.guidance.changed.review = 実行中にジャーナルが変更されたため、バックアップへの移動が停止しました。このコンピューターから削除されたものはありません。この問題についてヘルプを見てください。

journal.cli.offload.guidance.clock = 操作の時計を確認できませんでした。

journal.cli.offload.guidance.journal = ジャーナルのフォルダを確認できなかったため、バックアップへの移動が停止しました。もう一度実行し、再び停止する場合はヘルプを見てください。

journal.cli.offload.guidance.platform = このプラットフォームではバックアップへの移動は利用できません。

journal.cli.offload.guidance.start = バックアップへの移動は開始されませんでした。

journal.cli.offload.guidance.tool = インストール済みの{ $solstone }コマンドを、同梱のバックアップツールと組み合わせて使ってください。

journal.cli.offload.guidance.unfinished = バックアップへの移動が完了前に停止しました。バックアップ内のコピーが確認されるまで、元のファイルは削除しません。もう一度実行し、再び停止する場合はヘルプを見てください。

journal.cli.offload.stopped.archive.activity.busy = バックアップへの移動が停止しました: 別のバックアップまたは復元処理がすでに実行中です。

journal.cli.offload.stopped.archive.activity.unavailable = バックアップへの移動が停止しました: バックアップまたは復元処理を準備できませんでした。

journal.cli.offload.stopped.archive.cancelled = バックアップへの移動が停止しました: アーカイブ処理がキャンセルされました。

journal.cli.offload.stopped.archive.clock.changed = バックアップへの移動が停止しました: アーカイブの時計が逆戻りしました。

journal.cli.offload.stopped.archive.configuration.changed = バックアップへの移動が停止しました: アーカイブの構成が変更されました。

journal.cli.offload.stopped.archive.configuration.unavailable = バックアップへの移動が停止しました: アーカイブの構成を読み取れませんでした。

journal.cli.offload.stopped.archive.credentials.expired = バックアップへの移動が停止しました: アーカイブの認証情報の期限が切れました。

journal.cli.offload.stopped.archive.deadline.exceeded = バックアップへの移動が停止しました: アーカイブ処理の期限に達しました。

journal.cli.offload.stopped.archive.invalid.credential.expiry = バックアップへの移動が停止しました: アーカイブの認証情報の有効期限が無効です。

journal.cli.offload.stopped.archive.invalid.selection = バックアップへの移動が停止しました: アーカイブの対象には、絶対パスを1つ以上選択する必要があります。

journal.cli.offload.stopped.archive.journal.identity.changed = バックアップへの移動が停止しました: ジャーナルを確認できませんでした。

journal.cli.offload.stopped.archive.not.configured = バックアップへの移動が停止しました: アーカイブバックアップが構成されていません。

journal.cli.offload.stopped.archive.repository.identity.changed = バックアップへの移動が停止しました: バックアップがもう一致しません。

journal.cli.offload.stopped.archive.repository.identity.invalid = バックアップへの移動が停止しました: バックアップを識別できませんでした。

journal.cli.offload.stopped.archive.snapshot.identity.invalid = バックアップへの移動が停止しました: アーカイブが完全なスナップショット識別子を返しませんでした。

journal.cli.offload.stopped.archive.source.unavailable = バックアップへの移動が停止しました: 準備済みのアーカイブファイルを確認できませんでした。

journal.cli.offload.stopped.archive.tool.unavailable = バックアップへの移動が停止しました: アーカイブツールは利用できません。

journal.cli.offload.stopped.archive.unresolved.activity = バックアップへの移動が停止しました: ジャーナルに未完了のバックアップまたは復元処理が残っています。

journal.cli.offload.stopped.binding.invalid = バックアップへの移動が停止しました: ジャーナルと暗号化バックアップの紐付けが拒否されました。

journal.cli.offload.stopped.binding.superseded = バックアップへの移動が停止しました: ジャーナルの別のコピーが暗号化バックアップを引き継ぎました。

journal.cli.offload.stopped.broker.error = バックアップへの移動が停止しました: { $company }が運営するバックアップサービスがリクエストを完了できませんでした。

journal.cli.offload.stopped.broker.unreachable = バックアップへの移動が停止しました: { $company }が運営するバックアップサービスに接続できませんでした。

journal.cli.offload.stopped.creation = バックアップへの移動が停止しました: 提案の作成が完了しませんでした。
journal.cli.offload.stopped.hosted.entitlement.inactive.v2 = バックアップへの移動が停止しました: サービスポータルで暗号化バックアップがオンになっていません。

journal.cli.offload.stopped.inputs.io = バックアップへの移動が停止しました: ジャーナル内のファイルを開いたり読み取ったりできませんでした。

journal.cli.offload.stopped.inputs.space = バックアップへの移動が停止しました: このコンピューターに十分な空き容量がありません (空き{ $available }、必要{ $required })。

journal.cli.offload.stopped.native.start = バックアップへの移動が停止しました: アーカイブ開始が拒否されました (ステータス{ $status })。

journal.cli.offload.stopped.plan.incomplete = バックアップへの移動が停止しました: 提案の準備が完了しませんでした。

journal.cli.offload.stopped.planning = バックアップへの移動が停止しました: 移動の提案を準備できませんでした。

journal.cli.offload.stopped.readback = バックアップへの移動が停止しました: バックアップからのコピーの読み戻しに失敗しました。

journal.cli.offload.stopped.readback.credentials.unavailable = バックアップへの移動が停止しました: アーカイブの読み取り用認証情報は利用できません。

journal.cli.offload.stopped.readback.incomplete.discovery = バックアップへの移動が停止しました: アーカイブの走査ですべてのノードを把握できませんでした。

journal.cli.offload.stopped.readback.invalid.selection = バックアップへの移動が停止しました: 選択されたアーカイブファイルが無効です。

journal.cli.offload.stopped.readback.native.failure = バックアップへの移動が停止しました: アーカイブ済みのファイルを準備できませんでした。

journal.cli.offload.stopped.readback.not.configured = バックアップへの移動が停止しました: アーカイブ済みファイルの読み取りが構成されていません。

journal.cli.offload.stopped.readback.snapshot.node.unavailable = バックアップへの移動が停止しました: アーカイブ済みのファイルを確認できませんでした。

journal.cli.offload.stopped.readback.target.root.changed = バックアップへの移動が停止しました: ジャーナル内にファイルを準備できませんでした。

journal.cli.offload.stopped.readback.tool.changed = バックアップへの移動が停止しました: インストール済みのアーカイブツールが変更されました。もう一度お試しください。

journal.cli.offload.stopped.readback.tool.failed = バックアップへの移動が停止しました: アーカイブの読み取りコマンドが失敗しました。

journal.cli.offload.stopped.readback.tool.unavailable = バックアップへの移動が停止しました: インストール済みのアーカイブツールは利用できません。

journal.cli.offload.stopped.readback.unsupported = バックアップへの移動が停止しました: このプラットフォームではアーカイブ済みファイルの読み取りは利用できません。

journal.cli.offload.stopped.readback.unsupported.backend = バックアップへの移動が停止しました: このバックアップの保存先ではアーカイブ済みファイルの読み取りに対応していません。

journal.cli.offload.stopped.readback.unsupported.tool.version = バックアップへの移動が停止しました: インストール済みのアーカイブツールのバージョンには対応していません。

journal.cli.offload.stopped.record = バックアップへの移動が停止しました: 移動の記録の保存に失敗しました。

journal.cli.offload.stopped.selection = バックアップへの移動が停止しました: 選択された録音を確認できませんでした。

journal.cli.offload.stopped.temporary.copy = バックアップへの移動が停止しました: 一時コピーの作成に失敗しました。

journal.cli.offload.stopped.unfinished.work = バックアップへの移動が停止しました: ジャーナルに未完了の処理が残っています。

journal.cli.retention.proposal.eligible = ポリシー適格性: Eligible { $open_brace } anchor: { $anchor }, age_days: { $age_days }, period: Days({ $period_days }) { $close_brace }

journal.cli.retention.proposal.forever = ポリシー適格性: KeptForever

journal.cli.retention.proposal.no.anchor = ポリシー適格性: AnchorMissing { $open_brace } anchor: { $anchor } { $close_brace }

journal.cli.retention.proposal.unrecorded = 提案を残す前に削除に失敗しました

journal.cli.retention.proposal.young = ポリシー適格性: TooYoung { $open_brace } anchor: { $anchor }, age_days: { $age_days }, period: Days({ $period_days }) { $close_brace }

journal.cli.retention.recovery.activity.binding = ジャーナルを確認できなかったため、この削除を停止しました

journal.cli.retention.recovery.activity.busy = ジャーナルは別の処理を実行中です

journal.cli.retention.recovery.activity.hold = この削除を続ける前に、別のジャーナル操作の確認が必要です

journal.cli.retention.recovery.activity.reserved = この場所はジャーナルの操作用に予約されているため、削除できません

journal.cli.retention.recovery.path.directory = 録音があるはずの場所にフォルダがあります

journal.cli.retention.recovery.path.invalid = この場所はジャーナル内のファイルを指していません

journal.cli.retention.recovery.path.outside = これはジャーナルの外にあるため、そのまま残しました

journal.cli.retention.recovery.path.permission = ファイルを読み取るか削除できませんでした。通常は権限の問題です

journal.cli.retention.recovery.path.unavailable = ファイルを削除できませんでした。ジャーナルは変更されていません

journal.cli.retention.recovery.record.prepare = この削除の記録を準備できませんでした

journal.cli.retention.recovery.record.write = この削除の記録を書き込めませんでした

journal.cli.retention.recovery.segment.busy = 別のプロセスがこの区間を処理中です

journal.cli.retention.recovery.segment.gone = この区間はすでに削除されています

journal.cli.retention.recovery.segment.live.occupied = この区間があった場所に新しいものが書き込まれたため、上書きせずに別に取り分けています

journal.cli.retention.recovery.segment.missing = ジャーナルにその区間はありません

journal.cli.retention.recovery.segment.staged = この区間は削除の途中であり、別に取り分けられています。完了するまではほかの区間と一緒には表示されません

journal.cli.retention.recovery.segment.unconfirmed = 削除されたことを確認できなかったため、削除済みとしては報告されません

journal.cli.retention.recovery.segment.unfinished = この区間の前回の削除が完了していません。もう一度試す前に確認が必要です

journal.cli.retention.removal.uncertain = 削除を完了または確認できませんでした。復旧が必要です。

journal.cli.segment.argument.missing = usage: { $syntax }{ $line_break }{ $command }: エラー: 次の引数が必要です: { $input }

journal.cli.segment.argument.unknown = usage: { $syntax }{ $line_break }{ $command }: エラー: 認識できない引数: { $arguments }

journal.cli.segment.check.backward = 後方チェーン

journal.cli.segment.check.chain.no.day = { $prev_day_key }なしで{ $prev_segment_key }が設定されています

journal.cli.segment.check.chain.no.successor = 次の区間が見つからず、ストリームの末尾でもありません

journal.cli.segment.check.chain.previous = 前の区間が見つかりました

journal.cli.segment.check.chain.start = 前の区間はありません

journal.cli.segment.check.chain.tail = ストリームの末尾

journal.cli.segment.check.content.empty = { $audio_file }、{ $screen_file }、{ $browser_files }がありません

journal.cli.segment.check.content.present = 内容ファイルがあります

journal.cli.segment.check.directory.absent = 区間ディレクトリがありません

journal.cli.segment.check.directory.exists = ディレクトリがあります

journal.cli.segment.check.directory.missing = ディレクトリがありません

journal.cli.segment.check.forward = 前方チェーン

journal.cli.segment.check.index = 索引の有無

journal.cli.segment.check.index.absent = ジャーナルの索引は利用できません

journal.cli.segment.check.index.error = ジャーナルの索引エラー: { $error } (実行: { $index_command })

journal.cli.segment.check.index.missing = 区間は索引に登録されていません

journal.cli.segment.check.index.present = 区間は索引に登録済みです

journal.cli.segment.check.marker.exists = { $stream_file }があります

journal.cli.segment.check.marker.invalid = { $stream_file }の{ $json_format }が無効です

journal.cli.segment.check.marker.missing = { $stream_file }がありません

journal.cli.segment.check.marker.no.stream = { $stream_file }にストリームフィールドがありません

journal.cli.segment.check.marker.valid = { $stream_file }は有効です

journal.cli.segment.check.next = 次の区間{ $path }

journal.cli.segment.check.previous.missing = 前の区間{ $path }がありません

journal.cli.segment.day.empty = { $day }の区間は見つかりませんでした

journal.cli.segment.guard.activity = この変更を続ける前に、別のジャーナル操作の確認が必要です

journal.cli.segment.guard.binding = ジャーナルを確認できなかったため、この変更は保留中です

journal.cli.segment.guard.reserved = この場所はジャーナルの操作用に予約されているため、変更できません

journal.cli.segment.help.inspect = usage: { $syntax }{ $break }{ $break }位置引数:{ $break }{ $option_3 }区間のパス: { $example_path } (例:{ $break }{ $syntax_line_4 }{ $break }{ $break }オプション:{ $break }{ $option_7 }このヘルプメッセージを表示して終了する{ $break }{ $option_8 }{ $json_format }として出力する

journal.cli.segment.help.list = usage: { $syntax }{ $break }{ $syntax_line_1 }{ $break }{ $syntax_line_2 }{ $break }{ $break }位置引数:{ $break }{ $option_5 }{ $day_format }形式の日付{ $break }{ $break }オプション:{ $break }{ $option_8 }このヘルプメッセージを表示して終了する{ $break }{ $option_9 }特定のストリームに絞り込む{ $break }{ $option_10 }{ $json_format }として出力する

journal.cli.segment.help.move = usage: { $syntax }{ $break }{ $syntax_line_1 }{ $break }{ $syntax_line_2 }{ $break }{ $syntax_line_3 }{ $break }{ $break }位置引数:{ $break }{ $option_6 }区間のパス: { $example_path } (例:{ $break }{ $syntax_line_7 }{ $break }{ $break }オプション:{ $break }{ $option_10 }このヘルプメッセージを表示して終了する{ $break }{ $option_11 }移動先の日付 ({ $day_format }){ $break }{ $option_12 }新しい時刻 ({ $time_format })。元の長さは維持する{ $break }{ $option_13 }変更せずに計画を表示する{ $break }{ $option_14 }詳細な進行状況を表示する

journal.cli.segment.help.move.limits = 元のファイルがバックアップへ移動済みの区間は、元のファイルが戻るまで移動できません。先に、その区間の日付を付けて`{ $command }`を実行してください。glowは新しい場所へは移動できません。移動できるのは、最初にあった場所へ戻すときだけです。

journal.cli.segment.help.top = usage: { $syntax }{ $break }{ $break }ジャーナルの区間を調べて管理する{ $break }{ $break }位置引数:{ $break }{ $syntax_line_5 }{ $break }{ $option_6 }指定した日の区間を一覧表示する{ $break }{ $option_7 }区間のメタデータを表示する{ $break }{ $option_8 }区間の整合性を検証する{ $break }{ $option_9 }区間を別の日付や時刻へ移動する{ $break }{ $break }オプション:{ $break }{ $option_12 }このヘルプメッセージを表示して終了する{ $break }{ $option_13 }詳細出力をオンにする{ $break }{ $option_14 }デバッグログをオンにする

journal.cli.segment.help.verify = usage: { $syntax }{ $break }{ $syntax_line_1 }{ $break }{ $break }位置引数:{ $break }{ $option_4 }区間のパス: { $example_path }{ $break }{ $break }オプション:{ $break }{ $option_7 }このヘルプメッセージを表示して終了する{ $break }{ $option_8 }指定した日のすべての区間を検証する{ $break }{ $option_9 }{ $json_format }として出力する

journal.cli.segment.identity.default = 区間の一覧表示を拒否しました: 名前付きストリームディレクトリ「{ $default_stream }」をレコード識別子として表せません: { $path }

journal.cli.segment.identity.duplicate = 区間の一覧表示を拒否しました: 複数の区間がストリーム{ $stream }のキー{ $key }を共有しています

journal.cli.segment.identity.encoding = 区間の一覧表示を拒否しました: 区間パスを{ $encoding }で表せません: { $path }

journal.cli.segment.identity.refused = 区間の一覧表示を拒否しました: { $detail }

journal.cli.segment.inspect.chain = チェーン:

journal.cli.segment.inspect.events = { $quantity ->
   *[other] イベント: { $entries }件
}

journal.cli.segment.inspect.events.tracts = { $quantity ->
   *[other] イベント: { $entries }件 ({ $tracts })
}

journal.cli.segment.inspect.files = ファイル ({ $count }):

journal.cli.segment.inspect.index.error = 索引: エラー ({ $error }) - 実行: { $index_command }

journal.cli.segment.inspect.index.missing = 索引: 未登録

journal.cli.segment.inspect.index.unavailable = 索引: 利用不可

journal.cli.segment.inspect.indexed = { $quantity ->
   *[other] 索引: 登録済み ({ $chunks }チャンク)
}

journal.cli.segment.inspect.next = 次: { $next }

journal.cli.segment.inspect.next.none = 次: (なし)

journal.cli.segment.inspect.next.tail = 次: (末尾)

journal.cli.segment.inspect.path = 区間:       { $path }

journal.cli.segment.inspect.prev = 前: { $previous }

journal.cli.segment.inspect.prev.missing = 前: { $path } [なし]

journal.cli.segment.inspect.prev.none = 前: (なし)

journal.cli.segment.inspect.size = サイズ: { $size }

journal.cli.segment.inspect.stream = ストリーム: { $stream }

journal.cli.segment.inspect.stream.seq = ストリーム: { $stream } (seq { $sequence })

journal.cli.segment.inspect.talents = 処理モジュール ({ $count }):

journal.cli.segment.inspect.time = 時刻:       { $range } ({ $seconds }s)

journal.cli.segment.list.heading.dur = 長さ

journal.cli.segment.list.heading.files = ファイル

journal.cli.segment.list.heading.segment = 区間

journal.cli.segment.list.heading.size = サイズ

journal.cli.segment.list.heading.stream = ストリーム

journal.cli.segment.list.heading.talents = 処理モジュール

journal.cli.segment.list.heading.time = 時刻

journal.cli.segment.missing = 区間が見つかりません: { $path }

journal.cli.segment.move.day.format = 無効な{ $to_day_flag }形式です: { $to_day } ({ $date_format }が必要)

journal.cli.segment.move.directory.created = ディレクトリを作成しました: { $path }

journal.cli.segment.move.directory.exists = 移動先{ $destination }はすでに存在します。変更は行っていません

journal.cli.segment.move.directory.failed = 手順1のディレクトリ移動に失敗しました: { $error }。元のディレクトリと索引はそのまま正規の情報として残っています

journal.cli.segment.move.directory.moved = ディレクトリを移動しました: { $source } -> { $destination }

journal.cli.segment.move.dry = [予行] 変更は行っていません

journal.cli.segment.move.events.none = 書き換える{ $event_file }はありません

journal.cli.segment.move.events.rewritten = { $quantity ->
   *[other] { $event_file }を{ $count }行書き換えました (日付: { $source_day }->{ $destination_day }、区間: { $source }->{ $destination })
}

journal.cli.segment.move.exists = { $day }/{ $stream }に区間{ $segment }がすでにあります。別の時刻を指定するには{ $to_time_flag }を使ってください。

journal.cli.segment.move.fail.ambiguous = { $quantity ->
   *[other] 移動後の手順3の後続パッチで整合性が取れませんでした: あいまいなチェーンのため、{ $count }個の後続にパッチを当てられませんでした
}

journal.cli.segment.move.fail.events = 移動後の手順2のイベント書き換えで整合性が取れませんでした: { $detail }

journal.cli.segment.move.fail.health.marker = 移動後の手順6の状態マーカー更新で整合性が取れませんでした: { $detail }

journal.cli.segment.move.fail.search = 移動後の手順5の検索更新で整合性が取れませんでした: 検索の更新を順番待ちに追加できませんでした: { $error }

journal.cli.segment.move.fail.successor = 移動後の手順3の後続パッチで整合性が取れませんでした: { $detail }

journal.cli.segment.move.fail.tail.locked = 移動後の手順4のストリーム末尾の修復で整合性が取れませんでした: ストリームのレコードをロックできませんでした

journal.cli.segment.move.fail.tail.malformed = 移動後の手順4のストリーム末尾の修復で整合性が取れませんでした: ストリームのレコードの形式が正しくありません

journal.cli.segment.move.fail.tail.no.record = 移動後の手順4のストリーム末尾の修復で整合性が取れませんでした: ストリームのレコードがありません。識別子は再作成されませんでした

journal.cli.segment.move.fail.tail.write = 移動後の手順4のストリーム末尾の修復で整合性が取れませんでした: アトミックな反映に失敗しました

journal.cli.segment.move.held.changed = 移動を開始している間に、この区間のあとに別の区間が届いたか、次の区間が移動しました。何も変更していません。同じコマンドをもう一度実行してください。

journal.cli.segment.move.held.destination = バックアップには、{ $path }の区間から移動した元のファイルがまだ保管されているため、この移動先には何も移動できません。何も変更していません。別の日付または時刻を選んでください。この移動先に区間を戻そうとしている場合は、先にヘルプを見てください。それまでバックアップはそのままにし、オフにしたり保存先を変更したりしないでください。

journal.cli.segment.move.held.source = { $path }では、元のファイルの一部がバックアップへ移動済みです。この区間を移動すると、バックアップにある元のファイルとのつながりが切れます。何も変更していません。その日の元のファイルを戻すには、`{ $command } { $day }`を実行してください。そのあとで、区間を移動してください。

journal.cli.segment.move.held.unknown = バックアップに何があるかを示す{ $day }の控えの一部が欠けているか、読み取れないため、ジャーナルはこの区間を安全に移動できるかどうかを判断できません。何も変更していません。この問題についてヘルプを見てください。それまでバックアップはそのままにし、オフにしたり保存先を変更したりしないでください。

journal.cli.segment.move.markers.touched = 状態マーカーを更新しました: { $days }

journal.cli.segment.move.no.duration = 移動元の区間キーに長さがありません

journal.cli.segment.move.no.marker = 移動元の区間に{ $stream_file }がありません

journal.cli.segment.move.no.slot = { $to_day }の{ $destination_segment }付近に利用可能な区間の空き枠がありません

journal.cli.segment.move.plan = 移動: { $source } -> { $destination }

journal.cli.segment.move.plan.ambiguous = { $quantity ->
   *[other] パッチを当てる後続: (あいまい: 後続{ $count }個)
}

journal.cli.segment.move.plan.events = { $event_file }の行数: { $count }

journal.cli.segment.move.plan.index = 索引チャンク: { $chunks }

journal.cli.segment.move.plan.index.error = 索引の読み取りエラー: { $error } (削除と再索引付けを試みます。実行: { $index_command })

journal.cli.segment.move.plan.markers = 状態マーカー: { $source_day }, { $destination_day }

journal.cli.segment.move.plan.successor = パッチを当てる後続: { $path }

journal.cli.segment.move.plan.tail = パッチを当てる後続: (なし、ストリームの末尾)

journal.cli.segment.move.running = 移動を実行しています…

journal.cli.segment.move.same = 移動元と移動先が同じです

journal.cli.segment.move.search.queued = 検索の更新を順番待ちに追加しました

journal.cli.segment.move.stream.mismatch = ストリームが一致しません: パスでは'{ $path_stream }'ですが、{ $stream_file }では'{ $marker_stream }'です

journal.cli.segment.move.stream.rebuilt = ストリームの状態を再構築しました: { $stream }

journal.cli.segment.move.successor.none = パッチを当てる後続はありません (ストリームの末尾)

journal.cli.segment.move.successor.patched = 後続{ $path }にパッチを当てました

journal.cli.segment.move.talents = { $command }により、変更された日の日次処理モジュールが再実行されます

journal.cli.segment.move.time.format = 無効な{ $to_time_flag }形式です: { $time } ({ $time_format }が必要)

journal.cli.segment.path.syntax = 区間パスは{ $path_form }である必要があります (例: { $example })

journal.cli.segment.relocation.deleted = 区間は所有者によって削除されました

journal.cli.segment.relocation.glow = これはglowです。glowは新しい場所へは移動できません。移動できるのは、最初にあった場所へ戻すときだけです。何も変更していません。

journal.cli.segment.relocation.location = 区間の場所が予定されていた移動先と一致しません

journal.cli.segment.relocation.marker = マーカーを読み取れませんでした

journal.cli.segment.relocation.successor = 次の区間がこの区間に続かなくなっているため、次の区間はそのままにしました

journal.cli.segment.status.pass = 合格

journal.cli.segment.verify.day.result = { $quantity ->
   *[other] 要約: { $total }件中{ $passed }件のチェックに合格しました
}

journal.cli.segment.verify.input = { $verb }には区間パスまたは{ $day_flag }が必要です

journal.cli.segment.verify.result = { $quantity ->
   *[other] { $total }件中{ $passed }件のチェックに合格しました
}

journal.cli.signin.store.locked = ジャーナルが動いているコンピューターのキーリングがロックされています。ロックを解除してから、もう一度お試しください。

journal.cli.signin.store.unavailable = ジャーナルは今、ジャーナルが動いているコンピューターのキーストアを開けません。少し待ってからもう一度お試しください。

journal.cli.sol.call.activities.day.invalid = エラー: 日付'{ $value }'は無効です

journal.cli.sol.call.activities.day.missing = エラー: 日付が必要です (引数で指定するか、{ $literal_1 }を設定してください)。

journal.cli.sol.call.activities.empty = アクティビティが見つかりませんでした。

journal.cli.sol.call.activities.exists = エラー: アクティビティはすでにあります: { $detail }

journal.cli.sol.call.activities.facet.missing = エラー: 分野が必要です (引数で指定するか、{ $literal_1 }を設定してください)。

journal.cli.sol.call.activities.facet.unknown = エラー: 分野'{ $facet }'の不明なアクティビティです: { $activity_type }

journal.cli.sol.call.activities.kind.option = エラー: { $literal_1 }が必要です。

journal.cli.sol.call.activities.kind.required = エラー: アクティビティが必要です。

journal.cli.sol.call.activities.participation.array = エラー: { $literal_1 }は配列である必要があります

journal.cli.sol.call.activities.participation.confidence = エラー: { $literal_1 }[{ $index }]の'{ $literal_2 }'は数値である必要があります

journal.cli.sol.call.activities.participation.context = エラー: { $literal_1 }[{ $index }]の'{ $literal_2 }'は文字列である必要があります

journal.cli.sol.call.activities.participation.name = エラー: { $literal_1 }[{ $index }]には空でない文字列の'{ $literal_2 }'が必要です

journal.cli.sol.call.activities.participation.object = エラー: { $literal_1 }[{ $index }]はオブジェクトである必要があります

journal.cli.sol.call.activities.participation.role = エラー: { $literal_1 }[{ $index }]に無効な役割'{ $role }'があります (次のいずれかが必要です: ['{ $literal_2 }', '{ $literal_3 }', '{ $literal_4 }', '{ $literal_5 }'])

journal.cli.sol.call.activities.participation.source = エラー: { $literal_1 }[{ $index }]に無効なソース'{ $source }'があります (次のいずれかが必要です: ['{ $literal_2 }', '{ $literal_3 }', '{ $literal_4 }', '{ $literal_5 }', '{ $literal_6 }'])

journal.cli.sol.call.activities.patch.disallowed = エラー: 更新できないフィールドです: { $fields }

journal.cli.sol.call.activities.patch.empty = エラー: 更新ペイロードには変更可能なフィールドが1つ以上必要です。

journal.cli.sol.call.activities.range.options = エラー: { $literal_1 }は{ $literal_2 }/{ $literal_3 }と同時に使えません。

journal.cli.sol.call.activities.range.reversed = エラー: { $literal_1 } ({ $end_day })は{ $literal_2 } ({ $start_day })より前の日付にできません

journal.cli.sol.call.activities.segment.invalid = エラー: { $literal_1 }'{ $segment }'は無効です ({ $literal_2 }が必要)

journal.cli.sol.call.activities.source.create = エラー: { $literal_1 }は'{ $literal_2 }'である必要があります。

journal.cli.sol.call.activities.source.list = エラー: { $literal_1 }は'{ $literal_2 }'または'{ $literal_3 }'である必要があります。

journal.cli.sol.call.activities.span.absent = アクティビティが見つかりません: { $span_id }

journal.cli.sol.call.activities.span.missing = エラー: 引数'{ $literal_1 }'がありません。

journal.cli.sol.call.activities.stdin.json = エラー: stdinの{ $literal_1 }が無効です: { $error }

journal.cli.sol.call.activities.stdin.object = エラー: stdinには{ $literal_1 }オブジェクトが必要です。

journal.cli.sol.call.activities.title.option = エラー: { $literal_1 }が必要です。

journal.cli.sol.call.activities.title.required = エラー: タイトルが必要です。

journal.cli.sol.call.body.coverage = カバー範囲: { $start }～{ $end }

journal.cli.sol.call.body.day = 日付: { $day }

journal.cli.sol.call.body.days = 日数: { $days }

journal.cli.sol.call.body.entries = 項目数: { $count }

journal.cli.sol.call.body.imports = インポート: { $imported }

journal.cli.sol.call.body.range = 期間: { $start }～{ $end }

journal.cli.sol.call.body.sources = ソース: { $sources }

journal.cli.sol.call.body.unreadable = からだのデータアプリからの応答を読み取れませんでした。

journal.cli.sol.call.facets.accepted = 分野の候補'{ $name_key }'を'{ $facet }'として受け入れました。

journal.cli.sol.call.facets.action = '{ $name_key }'に対する{ $action }の結果: { $result }

journal.cli.sol.call.facets.already.accepted = 分野の候補'{ $name_key }'はすでに受け入れ済みです。

journal.cli.sol.call.facets.already.dismissed = 分野の候補'{ $name_key }'はすでに却下済みです。

journal.cli.sol.call.facets.candidate = { $name }  [{ $status }]  count={ $count }  last={ $day }

journal.cli.sol.call.facets.dismissed = 分野の候補'{ $name_key }'を却下しました。

journal.cli.sol.call.facets.empty = 分野の候補は見つかりませんでした。

journal.cli.sol.call.thinking.attestation.expires = { $field_key }: { $value }

journal.cli.sol.call.thinking.attestation.observed = { $field_key }: { $value }

journal.cli.sol.call.thinking.attestation.reason = { $field_key }: { $value }

journal.cli.sol.call.thinking.attestation.state = { $field_key }: { $value }

journal.cli.sol.call.thinking.continuing = 処理はサーバー側で継続しています。進行状況は{ $literal_1 }で確認できます。

journal.cli.sol.call.thinking.enabled = { $field_key }: { $value }

journal.cli.sol.call.thinking.ended = コンフィデンシャル処理をオンにしないまま処理が終了しました。{ $literal_1 }を確認してください。

journal.cli.sol.call.thinking.key.set = キー設定済み

journal.cli.sol.call.thinking.lane = 有効なオプション: { $lane }

journal.cli.sol.call.thinking.next = 次: { $literal_1 }

journal.cli.sol.call.thinking.not.ready = 未準備

journal.cli.sol.call.thinking.operation = 処理: { $operation_phase }

journal.cli.sol.call.thinking.portal = ブラウザで続ける { $arrow } { $url }

journal.cli.sol.call.thinking.provenance = { $field_key }: { $value }

journal.cli.sol.call.thinking.ready = 準備完了

journal.cli.sol.call.thinking.subscribe = { $field_key }: { $url }

journal.cli.sol.call.transcripts.actionable = { $marker } 対応可能: { $literal_1 }

journal.cli.sol.call.transcripts.day.totals = { $day }  文字起こし:{ $n_transcripts } 画面の読み取り結果:{ $n_percepts }

journal.cli.sol.call.transcripts.full.raw = エラー: { $literal_1 }と{ $literal_2 }は同時に使えません。

journal.cli.sol.call.transcripts.heading.percepts = 画面の読み取り結果:

journal.cli.sol.call.transcripts.heading.transcripts = 文字起こし:

journal.cli.sol.call.transcripts.length.integer = エラー: オプション{ $literal_1 }には整数が必要です。

journal.cli.sol.call.transcripts.max.integer = エラー: オプション{ $literal_1 }には整数が必要です。

journal.cli.sol.call.transcripts.month.empty = { $month }のデータはありません。

journal.cli.sol.call.transcripts.none = (なし)

journal.cli.sol.call.transcripts.pending = { $count ->
   *[other] { $indent }{ $start } - { $end } ({ $starts }に{ $display_count }個の区間が処理待ち)
}

journal.cli.sol.call.transcripts.range.flags = エラー: { $literal_1 }、{ $literal_2 }、{ $literal_3 }/{ $literal_4 }は混在させられません。

journal.cli.sol.call.transcripts.segments.empty = 区間はありません。

journal.cli.sol.call.transcripts.source.flags = エラー: { $literal_1 }/{ $literal_2 }と個別のソースフラグは混在させられません。

journal.cli.sol.call.transcripts.speakers.heading = { $day }/{ $stream }/{ $segment }の話者:

journal.cli.sol.call.transcripts.start.invalid = エラー: 開始時刻は{ $literal_1 }である必要があります。

journal.cli.sol.call.transcripts.tag.owner = { $marker } 対応不可: { $literal_1 }

journal.cli.sol.call.transcripts.total.days = { $count ->
   *[other] 合計: データのある日は{ $display_count }日
}

journal.cli.sol.call.transcripts.truncated = [省略されました: 合計{ $total }バイト、{ $literal_1 } { $maximum }]

journal.cli.sol.call.transcripts.unknown.voice = 不明な声

journal.cli.sol.call.typer.error = エラー

journal.cli.sol.call.typer.missing.argument = 引数'{ $name }'がありません。

journal.cli.sol.call.typer.missing.option = オプション'{ $option }'がありません。

journal.cli.sol.call.typer.try = ヘルプを表示するには'{ $command } { $literal_1 }'を試してください。

journal.cli.sol.dispatch.unsupported.command = 対応していないコマンドです。

journal.cli.sol.entities.accept.merge.candidate.accept.result.for = { $source_slug } -> { $target_slug }の受け入れ結果: { $status }

journal.cli.sol.entities.accept.merge.candidate.accepted.merge.candidate = 統合の候補を受け入れました: { $source_slug } -> { $target_slug }

journal.cli.sol.entities.accept.merge.candidate.merge.candidate.already.accepted = 統合の候補はすでに受け入れ済みです: { $source_slug } -> { $target_slug }

journal.cli.sol.entities.accept.merge.candidate.merge.is.permanent = 統合{ $merge_id }は元に戻せません。

journal.cli.sol.entities.aka.added.alias.to = エイリアス'{ $aka_value }'を'{ $resolved_name }'に追加しました。

journal.cli.sol.entities.aka.alias.already.exists.for = エイリアス'{ $aka_value }'はすでに'{ $resolved_name }'にあります。

journal.cli.sol.entities.aka.alias.is.the.first.word = エイリアス'{ $aka_value }'は'{ $resolved_name }'の先頭の単語です (スキップしました)。

journal.cli.sol.entities.ambiguities.error.status.must.be.open = エラー: { $option_status }はopenまたはresolvedである必要があります。

journal.cli.sol.entities.ambiguities.from = { $spacing_2 }由来: { $sources }

journal.cli.sol.entities.ambiguities.no.entity.ambiguities.found = エンティティのあいまいさは見つかりませんでした。

journal.cli.sol.entities.ambiguities.scope.tier = { $ambiguity_id }{ $spacing_2 }{ $name }{ $spacing_2 }[{ $status }]{ $spacing_2 }scope={ $scope }{ $spacing_2 }tier={ $tier }

journal.cli.sol.entities.ambiguities.score = { $spacing_2 }- { $candidate } score={ $score }

journal.cli.sol.entities.attach.entity.already.attached = エンティティ'{ $entity }'はすでに関連付けられています。

journal.cli.sol.entities.attach.entity.attached = エンティティ'{ $entity }'を関連付けました。

journal.cli.sol.entities.busy = 現在、そのエンティティは処理中のため更新できません。少し待ってからもう一度お試しください。

journal.cli.sol.entities.delete.approval = 削除すると、エンティティと分野への関連付けはゴミ箱へ移動します。{ $option_erase }を指定すると、消去され、この先戻ることはありません。所有者が承認したら、{ $option_yes }を付けてもう一度実行してください。

journal.cli.sol.entities.delete.entity.erased = '{ $entity_id }'を消去しました。

journal.cli.sol.entities.delete.entity.error.wasn.t.deleted = エラー: '{ $entity_id }'は削除されませんでした: { $reason }。

journal.cli.sol.entities.delete.failed.without.reason.error.wasn.t.deleted.it = エラー: '{ $entity_id }'は削除されませんでした。

journal.cli.sol.entities.detect.entity.detected.for = { $day }のエンティティ'{ $entity_name }'を検出しました。

journal.cli.sol.entities.dismiss.merge.candidate.dismiss.result.for = { $source_slug } -> { $target_slug }の却下結果: { $status }

journal.cli.sol.entities.dismiss.merge.candidate.dismissed.merge.candidate = 統合の候補を却下しました: { $source_slug } -> { $target_slug }

journal.cli.sol.entities.dismiss.merge.candidate.merge.candidate.already.dismissed = 統合の候補はすでに却下済みです: { $source_slug } -> { $target_slug }

journal.cli.sol.entities.edge.resolution.error.error.entity.not.found = エラー: エンティティ'{ $query }'が見つかりませんでした。

journal.cli.sol.entities.edge.resolution.error.error.entity.not.found.did = エラー: エンティティ'{ $query }'が見つかりませんでした。もしかして: { $labels }

journal.cli.sol.entities.edge.resolution.without.query.empty.error.entity.entity.not.found = エラー: エンティティ'entity'が見つかりませんでした。

journal.cli.sol.entities.edge.resolution.without.query.suggestions.error.entity.entity.not.found = エラー: エンティティ'entity'が見つかりませんでした。もしかして: { $labels }

journal.cli.sol.entities.edges.unavailable = 現在、つながりは利用できません。

journal.cli.sol.entities.entity.error.error.entity.is.hidden = エラー: エンティティ'{ $name }'は非表示です。

journal.cli.sol.entities.entity.error.error.entity.not.found = エラー: エンティティ'{ $name }'が見つかりませんでした。

journal.cli.sol.entities.entity.error.error.invalid.entity.type = エラー: エンティティの種類'{ $entity_type }'は無効です。

journal.cli.sol.entities.entity.versions.merge = { $spacing_2 }merge={ $merge_id } ({ $description })

journal.cli.sol.entities.entity.versions.no.identity.history.for = { $entity }のアイデンティティの履歴はありません。

journal.cli.sol.entities.entity.versions.unknown.no.identity.history.for.entity = エンティティのアイデンティティの履歴はありません。

journal.cli.sol.entities.error.without.name.hidden.error.entity.entity.is.hidden = エラー: エンティティ'entity'は非表示です。

journal.cli.sol.entities.evidence.default.day.unknown.day = 日付不明

journal.cli.sol.entities.evidence.kind.missing.unknown = 不明

journal.cli.sol.entities.history.all.evidence.rows.for = { $quantity ->
   *[other] { $entity_id } <-> { $peer }の証拠{ $total }件:
}

journal.cli.sol.entities.history.no.recorded.connection.history.between = { $entity_id }と{ $peer }の間に残っているつながりの履歴はありません。

journal.cli.sol.entities.history.no.visible.rows = { $quantity ->
   *[other] { $entity_id } <-> { $peer }の証拠{ $total }件 (0件表示中):
}

journal.cli.sol.entities.history.range.evidence.rows.for.showing = { $quantity ->
   *[other] { $entity_id } <-> { $peer }の証拠{ $total }件 ({ $first }～{ $last }を表示中):
}

journal.cli.sol.entities.list.attached.attached.entities = { $quantity ->
   *[other] 関連付け済みのエンティティ{ $count }件:
}

journal.cli.sol.entities.list.detected.detected.for.entities = { $quantity ->
   *[other] { $day }に検出されたエンティティ{ $count }件:
}

journal.cli.sol.entities.list.hidden.hidden = { $spacing_2 }- { $name } 非表示 ({ $entity_type }): { $description }

journal.cli.sol.entities.list.no.entities.found = エンティティは見つかりませんでした。

journal.cli.sol.entities.list.visible.row = { $spacing_2 }- { $name } ({ $entity_type }): { $description }

journal.cli.sol.entities.merge.approval = 統合は元に戻せません。{ $option_commit }なしでプレビューし、所有者が承認したら、{ $option_commit } { $option_yes }を付けてもう一度実行してください。

journal.cli.sol.entities.merge.candidates.facet.detections.needs.last = { $source } -> { $target }{ $spacing_2 }[{ $status }]{ $spacing_2 }facet={ $facet }{ $spacing_2 }detections={ $detections }{ $spacing_2 }needs={ $needs }{ $spacing_2 }last={ $last }

journal.cli.sol.entities.merge.candidates.no.merge.candidates.found = 統合の候補は見つかりませんでした。

journal.cli.sol.entities.merge.failure.default.error.operation.failed = エラー: 処理に失敗しました

journal.cli.sol.entities.merge.preview.aliases.added = { $spacing_2 }追加されるエイリアス: { $aliases }

journal.cli.sol.entities.merge.preview.emails.added = { $spacing_2 }追加されるメールアドレス: { $emails }

journal.cli.sol.entities.merge.preview.facet.links.moved.merged = { $spacing_2 }分野への関連付け: 移動{ $moved }件、統合{ $merged }件

journal.cli.sol.entities.merge.preview.merge.preview = 統合プレビュー:

journal.cli.sol.entities.merge.preview.observations.moved = { $spacing_2 }移動される観測値: { $observations }

journal.cli.sol.entities.merge.preview.segment.update.errors = { $spacing_2 }区間の更新エラー: { $errors }

journal.cli.sol.entities.merge.preview.speaker.labels.updated.labels.corrections = { $quantity ->
   *[other] { $corrections_quantity ->
       *[other] { $spacing_2 }更新される話者ラベル: ラベル{ $labels }件、修正{ $corrections }件
    }
}

journal.cli.sol.entities.merge.preview.this.preview.covers.alias.and = { $spacing_2 }このプレビューはエイリアスとメールアドレスの追加を対象としています。統合では、分野への関連付け、メモ、話者ラベル、声のサンプルも変更される場合があります。

journal.cli.sol.entities.merge.preview.voice.samples.moved.added.total = { $spacing_2 }移動される声のサンプル: 追加{ $added }件、合計{ $total }件

journal.cli.sol.entities.move.entity.error.facet.from.does.not = エラー: 分野'{ $from_facet }' ({ $option_from })は存在しません。

journal.cli.sol.entities.move.entity.error.facet.to.does.not = エラー: 分野'{ $to_facet }' ({ $option_to })は存在しません。

journal.cli.sol.entities.move.entity.moved.entity.from.to = エンティティ'{ $entity_name }'を'{ $from_facet }'から'{ $to_facet }'へ移動しました。

journal.cli.sol.entities.neighbor.count = count={ $count }

journal.cli.sol.entities.neighbor.kinds = kinds={ $kinds }

journal.cli.sol.entities.neighbor.score = score={ $score }

journal.cli.sol.entities.network.all.recorded.connections.for = { $quantity ->
   *[other] { $entity_id }に残っているつながり{ $total }件:
}

journal.cli.sol.entities.network.directed.both.directed.out.in = directed=out:{ $out_count }, in:{ $in_count }

journal.cli.sol.entities.network.directed.in.directed.in = directed=in:{ $in_count }

journal.cli.sol.entities.network.directed.out.directed.out = directed=out:{ $out_count }

journal.cli.sol.entities.network.limited.recorded.connections.for.showing = { $quantity ->
   *[other] { $entity_id }に残っているつながり{ $total }件 ({ $shown }件表示中):
}

journal.cli.sol.entities.network.no.recorded.connections.for = { $entity_id }に残っているつながりはありません。

journal.cli.sol.entities.network.seen.range.seen = seen={ $first }..{ $last }

journal.cli.sol.entities.network.seen.seen = seen={ $day }

journal.cli.sol.entities.observation.error.couldn.t.read.the.moments = '{ $name }'に保存された場面を読み取れませんでした: ファイルの{ $line_str }行目が無効です。何も変更されませんでした。

journal.cli.sol.entities.observations.newest.moments.for.in.newest.first = { $quantity ->
   *[other] '{ $facet }'の'{ $name }'の場面{ $total }件 (新しい順):
}

journal.cli.sol.entities.observations.nothing.with.yet = { $resolved_name }との場面はまだありません。

journal.cli.sol.entities.observations.oldest.moments.for.in.oldest.first = { $quantity ->
   *[other] '{ $facet }'の'{ $name }'の場面{ $total }件 (古い順):
}

journal.cli.sol.entities.observations.partial.most.recent.showing.the.most.recent.of = '{ $name }'の場面{ $total }件のうち新しい{ $shown }件を表示しています。すべて見るには{ $option_all }を追加してください。

journal.cli.sol.entities.observations.partial.oldest.showing.the.oldest.of.moments = '{ $name }'の場面{ $total }件のうち古い{ $shown }件を表示しています。すべて見るには{ $option_all }を追加してください。

journal.cli.sol.entities.observe.added.added.moments.for.in = { $quantity ->
   *[other] 追加しました。'{ $facet }'の'{ $name }'の場面は{ $count }件です。
}

journal.cli.sol.entities.observe.your.journal.already.holds.that = '{ $resolved_name }'のその場面はすでにジャーナルに保管されています。何も追加されませんでした。

journal.cli.sol.entities.overview.all.network.overview.edges.across.entities = { $quantity ->
   *[other] { $entities_quantity ->
       *[other] ネットワーク概要: エンティティ{ $entities }件にわたるエッジ{ $edges }件:
    }
}

journal.cli.sol.entities.overview.kinds = 種類: { $kinds }

journal.cli.sol.entities.overview.limited.network.overview.edges.across.entities = { $quantity ->
   *[other] { $entities_quantity ->
       *[other] ネットワーク概要: エンティティ{ $entities }件にわたるエッジ{ $edges }件 ({ $shown }件表示中):
    }
}

journal.cli.sol.entities.overview.no.recorded.connections.in.the = エッジの索引に残っているつながりはありません。

journal.cli.sol.entities.overview.type = type={ $entity_type }

journal.cli.sol.entities.record.merge.candidate.merge.candidate.recorded = 統合の候補を残しました: { $source } -> { $target }

journal.cli.sol.entities.record.merge.candidate.merge.candidate.updated.status = 統合の候補を更新しました: { $source } -> { $target } (status: { $status })

journal.cli.sol.entities.resolve.ambiguity.group.error.missing.required.option.member = エラー: 必須のオプション{ $option_member_id }がありません

journal.cli.sol.entities.resolve.ambiguity.group.error.missing.required.option.revision = エラー: 必須のオプション{ $option_revision }がありません

journal.cli.sol.entities.resolve.ambiguity.group.refusing.to.resolve.this.ambiguity = { $option_yes }がないため、このあいまいさグループを解決しませんでした。

journal.cli.sol.entities.resolve.ambiguity.group.resolved.ambiguities.to = { $quantity ->
   *[other] { $count }件のあいまいさを{ $entity_id }として解決しました。
}

journal.cli.sol.entities.resolve.ambiguity.refusing.to.resolve.this.ambiguity = { $option_yes }がないため、このあいまいさを解決しませんでした。

journal.cli.sol.entities.resolve.ambiguity.resolved.to.at = { $resolved_at }に{ $ambiguity_id }を{ $entity_id }として解決しました。

journal.cli.sol.entities.resolve.day.error.day.is.required.pass = エラー: 日付が必要です (引数で指定するか、{ $literal_sol_day }を設定してください)。

journal.cli.sol.entities.resolve.error.error.entity.is.hidden = エラー: エンティティ'{ $blocked_name }'は非表示です。

journal.cli.sol.entities.resolve.error.error.entity.not.found.did = エラー: エンティティ'{ $entity }'が見つかりませんでした。もしかして: { $names }

journal.cli.sol.entities.resolve.error.error.entity.not.found.in = エラー: 分野'{ $facet }'にエンティティ'{ $entity }'が見つかりませんでした。

journal.cli.sol.entities.resolve.facet.error.facet.is.required.pass = エラー: 分野が必要です (引数で指定するか、{ $literal_sol_facet }を設定してください)。

journal.cli.sol.entities.restore.review.error.missing.required.option.ambiguity = エラー: 必須のオプション{ $option_ambiguity_id }がありません

journal.cli.sol.entities.restore.review.error.missing.required.option.facet = エラー: 必須のオプション{ $option_facet }がありません

journal.cli.sol.entities.restore.review.error.missing.required.option.source = エラー: 必須のオプション{ $option_source_slug }がありません

journal.cli.sol.entities.restore.review.error.missing.required.option.target = エラー: 必須のオプション{ $option_target_slug }がありません

journal.cli.sol.entities.restore.review.error.target.must.be.ambiguity = エラー: { $literal_target }はambiguityまたはmerge_candidateである必要があります

journal.cli.sol.entities.restore.review.refusing.to.restore.review.item = { $option_yes }がないため、確認項目を復元しませんでした。

journal.cli.sol.entities.restore.review.restored.review.item = 確認項目{ $target }を復元しました。

journal.cli.sol.entities.restore.version.refusing.to.restore.this.identity = { $option_yes }がないため、このアイデンティティのバージョンを復元しませんでした。

journal.cli.sol.entities.restore.version.restored.from.new.history.version = { $version_id }から{ $entity_id }を復元しました。新しい履歴バージョンは{ $version }です。

journal.cli.sol.entities.review.review.items.ambiguity.card.s = { $quantity ->
   *[other] { $ambiguities_quantity ->
       *[other] { $candidates_quantity ->
           *[other] 確認項目: あいまいさカード{ $cards }件、別に取り分けたあいまいさ{ $ambiguities }件、別に取り分けた統合の候補{ $candidates }件。
        }
    }
}

journal.cli.sol.entities.search.activity.unreadable = 検出されたエンティティのアクティビティを読み取れません。`{ $command }`を実行して報告された項目を修復し、もう一度お試しください。

journal.cli.sol.entities.search.entities = { $quantity ->
   *[other] エンティティ{ $count }件:
}

journal.cli.sol.entities.search.facets = { $spacing_4 }分野: { $facets }

journal.cli.sol.entities.search.index.busy = 索引の更新中、エンティティ検索は利用できません。完了してからもう一度お試しください。

journal.cli.sol.entities.search.index.stale = エンティティ検索の索引が古くなっています。`{ $command }`を実行して、もう一度お試しください。

journal.cli.sol.entities.search.index.unavailable = エンティティ検索の索引は利用できません。`{ $command }`を実行して、もう一度お試しください。

journal.cli.sol.entities.sweep.review.completed.entity.review.sweep = エンティティの見直しの一括チェックが完了しました。

journal.cli.sol.entities.sweep.review.refusing.to.run.review.sweep = { $option_yes }がないため、見直しの一括チェックを実行しませんでした。

journal.cli.sol.entities.update.entity.updated = エンティティ'{ $resolved_name }'を更新しました。

journal.cli.sol.entities.update.entity.updated.for = { $day }のエンティティ'{ $entity }'を更新しました。

journal.cli.sol.health.activities.count = { $space_2 }{ $activities_count }: { $value }

journal.cli.sol.health.activities.user.edited = { $space_2 }{ $activities_user_edited }: { $value }

journal.cli.sol.health.activities.with.participation = { $space_2 }{ $activities_with_participation }: { $value }

journal.cli.sol.health.activities.with.story = { $space_2 }{ $activities_with_story }: { $value }

journal.cli.sol.health.argument.unexpected = エラー: 予期しない引数{ $token }です。

journal.cli.sol.health.backlog.checking = まだ処理が必要な区間を確認しています…

journal.cli.sol.health.backlog.days = { $days_quantity ->
   *[other] { $space_3 }{ $days }日分
}

journal.cli.sol.health.backlog.days.incomplete = { $days_quantity ->
   *[other] { $space_3 }{ $days }日分 (ステータス不完全)
}

journal.cli.sol.health.backlog.media.days = { $media_quantity ->
   *[other] { $days_quantity ->
       *[other] { $space_2 }メディア処理待ちの区間{ $media }個 ({ $days }日分)
    }
}

journal.cli.sol.health.backlog.media.days.incomplete = { $media_quantity ->
   *[other] { $days_quantity ->
       *[other] { $space_2 }メディア処理待ちの区間が{ $media }個以上 ({ $days }日分、ステータス不完全)
    }
}

journal.cli.sol.health.backlog.refresh = 前回の区間の確認開始: { $age }。もう一度確認しています…

journal.cli.sol.health.backlog.thinking.days = { $thinking_quantity ->
   *[other] { $days_quantity ->
       *[other] { $space_2 }思考待ちの区間{ $thinking }個 ({ $days }日分)
    }
}

journal.cli.sol.health.backlog.thinking.days.incomplete = { $thinking_quantity ->
   *[other] { $days_quantity ->
       *[other] { $space_2 }思考待ちの区間が{ $thinking }個以上 ({ $days }日分、ステータス不完全)
    }
}

journal.cli.sol.health.backlog.thinking.media.days = { $thinking_quantity ->
   *[other] { $media_quantity ->
       *[other] { $days_quantity ->
           *[other] { $space_2 }思考待ちの区間{ $thinking }個、メディア処理待ちの区間{ $media }個 ({ $days }日分)
        }
    }
}

journal.cli.sol.health.backlog.thinking.media.days.incomplete = { $thinking_quantity ->
   *[other] { $media_quantity ->
       *[other] { $days_quantity ->
           *[other] { $space_2 }思考待ちの区間が{ $thinking }個以上、メディア処理待ちの区間が{ $media }個以上 ({ $days }日分、ステータス不完全)
        }
    }
}

journal.cli.sol.health.backlog.unavailable = { $space_2 }区間の解析ステータスを確認できません

journal.cli.sol.health.consumer = データを使うコンポーネントからのシグナル

journal.cli.sol.health.coverage.ratio = { $space_2 }{ $coverage_ratio }: { $value }

journal.cli.sol.health.facets.silent.past.day = { $space_2 }{ $facets_silent_24h }: { $value }

journal.cli.sol.health.facets.with.recent.capture = { $space_2 }{ $facets_with_recent_capture }: { $value }

journal.cli.sol.health.hours.total = { $space_2 }{ $hours_total }: { $value }

journal.cli.sol.health.hours.with.capture = { $space_2 }{ $hours_with_capture }: { $value }

journal.cli.sol.health.index = { $space_2 }search_index: { $state } (stale { $stale }, missing { $missing }, orphaned { $orphaned }, failed { $failed })

journal.cli.sol.health.index.activity.at = { $space_2 }{ $index_activity_at }: { $value }

journal.cli.sol.health.index.checking = 検索を確認しています…

journal.cli.sol.health.index.refresh = 前回の検索の確認開始: { $age }。もう一度確認しています…

journal.cli.sol.health.intake = 受け取り

journal.cli.sol.health.last.segment.at = { $space_2 }{ $last_segment_at }: { $value }

journal.cli.sol.health.none = { $space_2 }なし

journal.cli.sol.health.notes = メモ

journal.cli.sol.health.profile.entities.total = { $space_2 }{ $profile_entities_total }: { $value }

journal.cli.sol.health.range = 範囲: { $start } -> { $end }

journal.cli.sol.health.silent = 動きのない分野の詳細

journal.cli.sol.health.synthesis = 統合処理

journal.cli.sol.health.talent.degraded.outputs.past.day = { $space_2 }{ $talent_degraded_outputs_24h }: { $value }

journal.cli.sol.health.talent.run.failures.past.day = { $space_2 }{ $talent_run_failures_24h }: { $value }

journal.cli.sol.help.apps = アプリ ({ $invocation }):

journal.cli.sol.help.authority = 権限元: { $path }

journal.cli.sol.help.command.activities.create = { $argv }フラグまたは{ $stdin }上の{ $json }から新しい合成アクティビティの項目を作成する

journal.cli.sol.help.command.activities.get = IDを指定してアクティビティの項目を1件取得する

journal.cli.sol.help.command.activities.list = 1日または指定した日付範囲 (両端含む)のアクティビティの項目を一覧表示する

journal.cli.sol.help.command.activities.mute = アクティビティの項目を削除せずに非表示にする

journal.cli.sol.help.command.activities.unmute = 以前非表示にしたアクティビティの項目を元に戻す

journal.cli.sol.help.command.activities.update = { $argv }フラグまたは{ $stdin }上の{ $json }パッチをアクティビティの項目1件に適用する

journal.cli.sol.help.command.awareness.imports = インポートの管理状態を読み取るか更新する

journal.cli.sol.help.command.awareness.log = 日次の状況把握ログに項目を追記する

journal.cli.sol.help.command.awareness.log.read = 日次の状況把握ログから項目を読み取る

journal.cli.sol.help.command.awareness.status = 現在の状況把握の状態を表示する

journal.cli.sol.help.command.body.day = インポート済みのからだのデータを1日分表示する

journal.cli.sol.help.command.body.status = インポート済みのからだのデータのステータスを表示する

journal.cli.sol.help.command.body.window = 指定した時間帯に関連するインポート済みのからだのデータを表示する

journal.cli.sol.help.command.entities.accept.merge.candidate = 残されているエンティティの統合の候補1件をプレビューするか受け入れる

journal.cli.sol.help.command.entities.aka = 関連付け済みのエンティティにエイリアスを追加する

journal.cli.sol.help.command.entities.ambiguities = 確認できるエンティティ解決のあいまいさを一覧表示する

journal.cli.sol.help.command.entities.attach = エンティティを分野に永続的に関連付ける

journal.cli.sol.help.command.entities.delete = エンティティと分野への関連付けをゴミ箱へ移動します。{ $erase_flag }を指定すると即座に消去されます。{ $erase_flag }と併せて{ $from_backups_flag }を指定するとバックアップからも削除され、{ $not_from_backups_flag }を指定するとバックアップに残ります。どちらも指定しない場合はゴミ箱の設定に従います。

journal.cli.sol.help.command.entities.detect = 分野内の指定した日に検出されたエンティティを残す

journal.cli.sol.help.command.entities.dismiss.merge.candidate = 残されているエンティティの統合の候補1件を却下する

journal.cli.sol.help.command.entities.entity.history = 永続的なアイデンティティのバージョンを表示する (関係の履歴ではない)

journal.cli.sol.help.command.entities.history = エンティティのペアに残っているつながりの証拠を表示する

journal.cli.sol.help.command.entities.list = 分野内のエンティティを一覧表示する

journal.cli.sol.help.command.entities.merge = ジャーナル内のエンティティの統合を計画またはコミットする

journal.cli.sol.help.command.entities.merge.candidates = 残されているエンティティの統合の候補を一覧表示する

journal.cli.sol.help.command.entities.move = エンティティをある分野から別の分野へ移動する

journal.cli.sol.help.command.entities.network = エンティティに残っている1ホップ分のつながりを表示する

journal.cli.sol.help.command.entities.observations = 関連付け済みのエンティティの観測値を一覧表示する

journal.cli.sol.help.command.entities.observe = 関連付け済みのエンティティに観測値を追加する

journal.cli.sol.help.command.entities.overview = 残っているつながりの全体概要を表示する

journal.cli.sol.help.command.entities.record.merge.candidate = 提案されたエンティティの統合を残す (元の表記 -> 正規の対象)

journal.cli.sol.help.command.entities.resolve.ambiguity = 保存済みのあいまいさの選択を1件解決するか置き換える

journal.cli.sol.help.command.entities.resolve.ambiguity.group = エンティティ候補のあいまいさカードグループを解決する

journal.cli.sol.help.command.entities.restore.review = 別に取り分けた確認項目1件を復元するか、自動選択を取り消す

journal.cli.sol.help.command.entities.restore.version = 通常のアイデンティティのバージョン1件を復元する

journal.cli.sol.help.command.entities.review = グループ化されたエンティティの確認カードと別に取り分けた項目を一覧表示する

journal.cli.sol.help.command.entities.search = テキスト、種類、分野、またはアクティビティでエンティティを検索する

journal.cli.sol.help.command.entities.sweep.review = エンティティの見直しポリシーの一括チェックを実行する

journal.cli.sol.help.command.entities.update = エンティティの説明を更新する

journal.cli.sol.help.command.facets.accept = 分野の確認候補1件を受け入れる

journal.cli.sol.help.command.facets.dismiss = 分野の確認候補1件を却下する

journal.cli.sol.help.command.facets.list.candidates = 残されている分野の確認候補を一覧表示する

journal.cli.sol.help.command.health.for.range = 指定した日付範囲 (両端含む)のジャーナルデータの信頼性レポートを表示する

journal.cli.sol.help.command.health.full = 指定した1日分のジャーナルデータの信頼性レポートをすべて表示する

journal.cli.sol.help.command.health.pipeline = { $pipeline_module }の薄いラッパー。ジャーナルデータの信頼性チェックには`{ $summary_verb }` / `{ $full_verb }` / `{ $for_range_verb }`を使用する

journal.cli.sol.help.command.health.summary = 1日分のジャーナルデータの信頼性シグナルを集約して表示する

journal.cli.sol.help.command.import.top.level = ジャーナル経由でメディアをインポートする

journal.cli.sol.help.command.journal.agents = 指定した日のエージェントの出力のうち、利用できるものを一覧表示する

journal.cli.sol.help.command.journal.facet.create = 新しい分野を作成します。{ $line_break }{ $line_break }{ $consent_flag }は、所有者がこれを承認したことを分野の監査ログに残します。{ $line_break }エージェントは、所有者が依頼した変更ではなく、エージェントが提案して{ $line_break }所有者が承認した変更に対して指定します。作成される内容は変わりません。

journal.cli.sol.help.command.journal.facet.delete = 分野とそこに含まれるすべてをゴミ箱へ移動します。消去されるまでは復元できます。{ $line_break }{ $line_break }{ $yes_flag }は必須です。指定しない場合、このコマンドは拒否されます。{ $line_break }削除はすべて所有者承認済みとしてジャーナルの操作ログに残ります。{ $line_break }{ $consent_flag }は受け付けられますが、動作は変わりません。

journal.cli.sol.help.command.journal.facet.mute = 分野を一時停止する (デフォルトの一覧で非表示にする)

journal.cli.sol.help.command.journal.facet.rename = 分野の名前を変更します。{ $line_break }{ $line_break }{ $consent_flag }は、所有者がこれを承認したことを分野の監査ログに残します。{ $line_break }エージェントは、所有者が依頼した変更ではなく、エージェントが提案して{ $line_break }所有者が承認した変更に対して指定します。名前変更の内容は変わりません。

journal.cli.sol.help.command.journal.facet.show = 分野の概要を表示する

journal.cli.sol.help.command.journal.facet.unmute = 分野の一時停止を解除する (デフォルトの一覧に表示する)

journal.cli.sol.help.command.journal.facet.update = 分野の構成を更新する

journal.cli.sol.help.command.journal.facets = 分野を一覧表示する

journal.cli.sol.help.command.journal.import = 1件のインポートの完全なメタデータを表示する

journal.cli.sol.help.command.journal.imports = 最近のインポートをメタデータ付きで一覧表示する

journal.cli.sol.help.command.journal.read = エージェントの出力の全文を読み取る

journal.cli.sol.help.command.journal.retention.config = 保持構成を表示または更新する

journal.cli.sol.help.command.journal.retention.list = 削除できる元のメディアを一覧表示する

journal.cli.sol.help.command.journal.search = ジャーナルの索引を検索します。{ $line_break }{ $line_break }自然な質問文ではなく、内容を表す語句を2～4個使用してください。{ $line_break }このキーワード/{ $bm25 }の索引では、{ $example_terms }のような疑問詞はノイズになります。{ $line_break }構文: いずれかの語句に一致させるには{ $or_operator }、{ $line_break }完全一致には引用符で囲んだ語句、前方一致には{ $wildcard }を使います。{ $line_break }{ $n_flag }/{ $limit_flag }は1日あたりの最大表示件数です。結果は新しい順で日ごとにグループ化され、{ $line_break }1ページあたり最大20日分表示されます。{ $offset_flag }は指定した日数分をスキップします。{ $line_break }{ $d_flag }/{ $day_flag }は特定の日を1日だけ指定するもので、{ $day_from_flag }や{ $day_to_flag }とは併用できません。{ $line_break }他のフィルター (分野、エージェント、ストリーム、時間帯)内でジャーナル全体を通して{ $line_break }すべての語句に一致するものがない場合、応答には{ $relaxed }と印が付き、一致度の弱い結果が表示されます。{ $line_break }この判定は日付フィルターの前に行われるため、ある日や期間が空でも、{ $line_break }その期間に語句が一度も登場しないわけではありません。条件を広げるには、{ $line_break }まず語句を減らし、次に{ $or_operator }、その次に{ $wildcard }を使ってください。{ $json_flag }を指定しても出力は{ $json }のままで変わりません。{ $line_break }最後に索引に登録された時点の内容で結果を1件読み取るには`{ $command }`を実行してください。同じ結果から3つのフィールドすべてをコピーし、表示IDをファイルパスとして使わないでください。

journal.cli.sol.help.command.journal.storage.summary = ジャーナルのストレージ概要を表示する

journal.cli.sol.help.command.link.authorized.clients = 承認済みのクライアント証明書をすべて一覧表示する (フィンガープリント、ラベル、最後に確認した日時、フラット表示)

journal.cli.sol.help.command.link.confirm = 確認待ちのリンクについて、ジャーナルのしるしを確認する

journal.cli.sol.help.command.link.join = 短いコードまたはペアリングリンクで{ $solstone }に参加する

journal.cli.sol.help.command.link.list = ペアリング済みのデバイスをすべて、最後に確認した日時付きで出力する

journal.cli.sol.help.command.link.local.network.close = 同じネットワーク上のデバイスからのジャーナルへの接続を閉じる

journal.cli.sol.help.command.link.local.network.open = 同じネットワーク上のデバイスからのジャーナルへの接続を開く

journal.cli.sol.help.command.link.local.network.status = 同じネットワーク上のデバイスにジャーナルが開かれているか表示する

journal.cli.sol.help.command.link.observer.pause = リンク済みデバイスを一時停止する (まだ利用できません)

journal.cli.sol.help.command.link.open = 提供されているジャーナルをブラウザで開く

journal.cli.sol.help.command.link.pair = ペアリングリンクを作成し、参加用の認証情報を出力する (必要に応じて待機する)

journal.cli.sol.help.command.link.private.link.disable = プライベートネットワークをオフにする

journal.cli.sol.help.command.link.private.link.setup = プライベートネットワークをセットアップする

journal.cli.sol.help.command.link.private.link.status = プライベートネットワークのステータスを表示する

journal.cli.sol.help.command.link.serve = ローカルリンクブリッジ経由でペアリング済みのジャーナルを提供する

journal.cli.sol.help.command.link.set.label = ペアリング済みデバイスの所有者ラベルを設定または消去する

journal.cli.sol.help.command.link.status = 登録状態、{ $listen_ws }の状態、有効なトンネル数、リレーのエンドポイントを報告する

journal.cli.sol.help.command.link.top.level.status = リンクのステータスと検出されたリモートジャーナルのバージョンを表示する

journal.cli.sol.help.command.link.unpair = ペアリング済みデバイスの登録を取り消します。そのデバイスからの次回の再接続は{ $tls }ハンドシェイクで失敗します。

journal.cli.sol.help.command.moved.navigate = `{ $command }`へ移動しました。

journal.cli.sol.help.command.settings.convey.status = { $convey }ネットワークとダッシュボードURLのステータスを表示する

journal.cli.sol.help.command.settings.identity.set = ジャーナルの所有者のアイデンティティを更新する

journal.cli.sol.help.command.settings.identity.show = ジャーナルのアイデンティティ構成を表示する

journal.cli.sol.help.command.settings.keys.clear = ジャーナルの構成からAPIキーを削除する

journal.cli.sol.help.command.settings.keys.set = ジャーナルの構成にAPIキーを設定する

journal.cli.sol.help.command.settings.keys.show = 構成済みのAPIキーのステータスを表示する

journal.cli.sol.help.command.settings.keys.validate = 構成済みのすべてのAPIキーを検証する (デフォルトでは結果を保存しない)

journal.cli.sol.help.command.settings.processing.set = 延期処理モードと待ち行列を空にする時間を設定する

journal.cli.sol.help.command.settings.processing.show = 現在適用されている延期処理の設定を表示する

journal.cli.sol.help.command.settings.show = ジャーナルの設定の概要を表示する

journal.cli.sol.help.command.settings.transcribe.set.backend = 文字起こしバックエンドを設定する

journal.cli.sol.help.command.settings.transcribe.show = 文字起こしバックエンドの構成を表示する

journal.cli.sol.help.command.speakers.attribute.segment = 単一の区間に対して話者の割り当て (レイヤー1～3)を実行します。{ $line_break }{ $line_break }所有者の検出、構造的なヒューリスティック、音響的な声紋の照合を使って各文を分類します。{ $line_break }必要に応じて{ $labels_file }を書き込み、{ $line_break }信頼度の高い声紋を蓄積します。

journal.cli.sol.help.command.speakers.backfill = 埋め込みベクトルのあるすべての区間に対して話者の割り当てを実行します。{ $line_break }{ $line_break }声紋を段階的に構築するため、古い区間から順に処理します。{ $line_break }すでに{ $labels_file }がある区間はスキップします (安全に再実行できます)。

journal.cli.sol.help.command.speakers.backfill.last.seen = 既存の声紋メタデータ行に対して{ $last_seen_field }の未処理分を処理する

journal.cli.sol.help.command.speakers.backfill.resume = 中断または失敗した話者の割り当ての未処理分の処理を再開する

journal.cli.sol.help.command.speakers.backfill.status = 話者の割り当ての未処理分の処理のステータスを表示する

journal.cli.sol.help.command.speakers.bootstrap = 単一話者の区間から声紋をブートストラップします。{ $line_break }{ $line_break }{ $speakers_file }に話者が1人だけ記載されている区間を{ $line_break }ジャーナル全体からスキャンします。{ $line_break }それらの区間では、所有者以外の埋め込みベクトルはすべてその話者に属します。{ $line_break }所有者の声の差し引きに所有者のセントロイドを使用して、それらを声紋として保存します。

journal.cli.sol.help.command.speakers.build.from.tags = 検証済みの手動の所有者タグから所有者の声のセントロイドを構築する

journal.cli.sol.help.command.speakers.confirm.owner = ブラウザで所有者の声の候補を確定します。{ $line_break }{ $line_break }ネイティブの{ $confirm_verb }はセントロイドを保存しません。ブラウザの{ $speakers_page }で候補を確認・確定してください。

journal.cli.sol.help.command.speakers.correct = 1件の話者の割り当てをすぐに修正する

journal.cli.sol.help.command.speakers.day.segments = 指定した日の話者確認用の区間を一覧表示する

journal.cli.sol.help.command.speakers.detect = 所有者の声の候補の検出を実行する

journal.cli.sol.help.command.speakers.discover = 複数の区間をまたいで繰り返し登場する不明な話者を検出する

journal.cli.sol.help.command.speakers.dismiss.cluster = 現在の検出グループを却下し、一覧に表示しないようにする

journal.cli.sol.help.command.speakers.dismissals = 話者グループの却下を集約して一覧表示する

journal.cli.sol.help.command.speakers.identify = 検出された不明な話者グループを特定する

journal.cli.sol.help.command.speakers.identify.operation = 伏せ字処理済みの話者特定処理を1件表示する

journal.cli.sol.help.command.speakers.identify.operations = 伏せ字処理済みの話者特定処理を一覧表示する

journal.cli.sol.help.command.speakers.identify.undo = コミット済みの話者特定処理を取り消す

journal.cli.sol.help.command.speakers.keep.separate.list = 話者を別々のままにする指定を集約して一覧表示する

journal.cli.sol.help.command.speakers.link.import = インポートの参加者の名前を既存のエンティティの別名として関連付ける

journal.cli.sol.help.command.speakers.merge.names = 話者名の表記ゆれを正規のエンティティへ統合する

journal.cli.sol.help.command.speakers.owner.ready = 所有者の声の検出結果を表示できる状態か確認する

journal.cli.sol.help.command.speakers.presence = 検出された不明な声のグループの周囲にいた人を表示する

journal.cli.sol.help.command.speakers.propagate.correction = 範囲を指定した修正の反映をプレビューまたは適用します。{ $line_break }{ $line_break }元に戻すには、2つの話者IDを入れ替えて同じコマンドを実行します。

journal.cli.sol.help.command.speakers.rebuild.owner = 現在の手動の所有者タグから所有者の声のセントロイドを再構築する

journal.cli.sol.help.command.speakers.reject.owner = 表示された所有者の声の候補の世代を却下する

journal.cli.sol.help.command.speakers.repair = { $person_type }以外の話者の混入を、そこから再学習せずに修復します。{ $line_break }{ $line_break }アイデンティティと声紋を調査して{ $person_type }以外の声紋の混入を取り除き、{ $line_break }現在の状態に基づく新しい割り当てで区間ラベルを更新します。

journal.cli.sol.help.command.speakers.repair.resume = 中断または失敗した話者の修復処理を再開する

journal.cli.sol.help.command.speakers.repair.status = 話者の修復処理のステータスを表示する

journal.cli.sol.help.command.speakers.resolve.names = 声紋の類似度を使って話者名の表記ゆれを解決します。{ $line_break }{ $line_break }すべてのエンティティ間で声紋のセントロイドを比較します。{ $line_break }コサイン類似度が0.90を超えるペアは同一人物として印が付けられます。{ $line_break }あいまいさのない表記ゆれ (短い名前がフルネームの先頭の単語である場合)は、{ $line_break }短い名前を正規のエンティティの別名に追加することで自動的に統合されます。

journal.cli.sol.help.command.speakers.seed.from.imports = 話者が割り当てられた文字起こしのあるインポート区間から声紋の初期データを作成します。{ $line_break }{ $line_break }{ $transcript_file } (話者ラベル付き)と音声の埋め込みベクトルの両方がある区間を{ $line_break }インポートストリームからスキャンします。時刻に基づく照合で各埋め込みベクトルを話者に対応付け、{ $line_break }話者を既存のエンティティと一致させ、{ $line_break }自分の声の混入防止チェック付きで埋め込みベクトルを声紋として保存します。

journal.cli.sol.help.command.speakers.sentences = 1つの話者確認用ソースの文IDを一覧表示する

journal.cli.sol.help.command.speakers.status = 話者サブシステムのステータスを{ $json }で表示する

journal.cli.sol.help.command.speakers.suggest = 整理できる話者を提案する

journal.cli.sol.help.command.speakers.tag.owner = 1つの文に所有者の声のタグを付ける

journal.cli.sol.help.command.speakers.wipe = ジャーナル内の話者の声のファイルをすべてゴミ箱へ移動します。{ $line_break }{ $line_break }{ $commit_flag }を付けない場合、移動される内容のレポートを出力します。{ $line_break }{ $commit_flag }を付けると、区間の埋め込みベクトルNPZ、話者ラベルと修正、{ $line_break }エンティティごとの声紋、所有者のセントロイド、所有者候補のスナップショット、{ $line_break }および話者の候補一覧をゴミ箱へ移動します。{ $line_break }消去されるまでは復元できます。{ $erase_flag }を指定すると代わりに即座に消去されます。{ $line_break }{ $line_break }{ $erase_flag }と併せて{ $from_backups_flag }を指定するとバックアップからも削除され、{ $line_break }{ $not_from_backups_flag }を指定するとバックアップに残ります。{ $line_break }どちらも指定しない場合はゴミ箱の設定に従います。

journal.cli.sol.help.command.status.top.level = ジャーナルのネットワークステータスを表示する

journal.cli.sol.help.command.thinking.clear.local.endpoint = 自分で用意したローカルプロバイダーのエンドポイントを消去する

journal.cli.sol.help.command.thinking.confidential.disable = コンフィデンシャル処理をオフにする

journal.cli.sol.help.command.thinking.confidential.enable = コンフィデンシャル処理をオンにする

journal.cli.sol.help.command.thinking.confidential.recheck = コンフィデンシャル処理を再確認する

journal.cli.sol.help.command.thinking.confidential.status = コンフィデンシャル処理のステータスを表示する

journal.cli.sol.help.command.thinking.keys.clear = ジャーナルの構成からAIキーを削除する

journal.cli.sol.help.command.thinking.keys.set = ジャーナルの構成にAIキーを設定する

journal.cli.sol.help.command.thinking.keys.show = 構成済みのAIキーのステータスを表示する

journal.cli.sol.help.command.thinking.keys.validate = 構成済みのAIキーを検証する

journal.cli.sol.help.command.thinking.local.availability = ローカルモデルの利用可否を表示する

journal.cli.sol.help.command.thinking.local.bootstrap = ローカルモデルのセットアップを開始する

journal.cli.sol.help.command.thinking.local.bootstrap.cancel = ローカルモデルのセットアップをキャンセルする

journal.cli.sol.help.command.thinking.local.bootstrap.status = ローカルセットアップのステータスを表示する

journal.cli.sol.help.command.thinking.local.models = ローカルモデルを一覧表示する

journal.cli.sol.help.command.thinking.local.readiness = ローカルプロバイダーの準備状況を表示する

journal.cli.sol.help.command.thinking.local.status = ローカルプロバイダーのステータスを表示する

journal.cli.sol.help.command.thinking.providers.set.active = すべての思考に使用するプロバイダーとモデルを設定する

journal.cli.sol.help.command.thinking.providers.show = プロバイダー構成を表示する

journal.cli.sol.help.command.thinking.set.local.endpoint = 自分で用意したローカルプロバイダーのエンドポイントを設定する

journal.cli.sol.help.command.transcripts.read = 日付、区間、または時間帯を指定して文字起こしの内容を読み取る

journal.cli.sol.help.command.transcripts.scan = 指定した日の文字起こしのカバー範囲を一覧表示する

journal.cli.sol.help.command.transcripts.segments = 指定した日の区間を一覧表示する

journal.cli.sol.help.command.transcripts.speakers = 文字起こしの1つの区間の話者修正行を一覧表示する

journal.cli.sol.help.command.transcripts.stats = 指定した月の日ごとの文字起こしのカバー件数を表示する

journal.cli.sol.help.command.usage = 使い方: { $syntax }

journal.cli.sol.help.computer = このコンピューター

journal.cli.sol.help.desc.about = バージョンとジャーナルのビルド情報を表示する

journal.cli.sol.help.desc.call = ジャーナル内アプリの{ $api_term }を呼び出す (スクリプトと管理用)

journal.cli.sol.help.desc.import = ファイルやアーカイブをジャーナルへインポートする

journal.cli.sol.help.desc.journal = このコンピューターのジャーナルを起動・停止したり、開いたり、調べたりする

journal.cli.sol.help.desc.link = このコンピューターをデバイスとして別のコンピューターのジャーナルとペアリングする

journal.cli.sol.help.desc.mcp = コーディングエージェント ({ $claude_code }、{ $codex }、{ $gemini_cli })をジャーナルに接続する

journal.cli.sol.help.desc.skills = ローカルのコーディングエージェントのskillファイルを管理する

journal.cli.sol.help.desc.status = ジャーナルのネットワークとペアリングのステータスを表示する

journal.cli.sol.help.desc.update = { $solstone_name }のアップデートを確認してインストールする

journal.cli.sol.help.journal = ジャーナル

journal.cli.sol.help.operation = 操作: { $operation }

journal.cli.sol.help.parameter = { $shape ->
    *[count] { $syntax } [回数]
    [multiple] { $syntax } [複数指定可]
    [multiple_count] { $syntax } [複数指定可、回数]
    [required] { $syntax } [必須]
    [required_count] { $syntax } [必須、回数]
    [required_multiple] { $syntax } [必須、複数指定可]
    [required_multiple_count] { $syntax } [必須、複数指定可、回数]
}

journal.cli.sol.help.parameter.default = { $shape ->
    *[plain] { $syntax } [デフォルト: { $default_value }]
    [count] { $syntax } [デフォルト: { $default_value }、回数]
    [multiple] { $syntax } [デフォルト: { $default_value }、複数指定可]
    [multiple_count] { $syntax } [デフォルト: { $default_value }、複数指定可、回数]
    [required] { $syntax } [必須、デフォルト: { $default_value }]
    [required_count] { $syntax } [必須、デフォルト: { $default_value }、回数]
    [required_multiple] { $syntax } [必須、デフォルト: { $default_value }、複数指定可]
    [required_multiple_count] { $syntax } [必須、デフォルト: { $default_value }、複数指定可、回数]
}

journal.cli.sol.help.parameter.default.flag = { $shape ->
    *[plain] { $syntax } [デフォルト: { $default_value }、フラグの値: { $flag_value }]
    [count] { $syntax } [デフォルト: { $default_value }、フラグの値: { $flag_value }、回数]
    [multiple] { $syntax } [デフォルト: { $default_value }、フラグの値: { $flag_value }、複数指定可]
    [multiple_count] { $syntax } [デフォルト: { $default_value }、フラグの値: { $flag_value }、複数指定可、回数]
    [required] { $syntax } [必須、デフォルト: { $default_value }、フラグの値: { $flag_value }]
    [required_count] { $syntax } [必須、デフォルト: { $default_value }、フラグの値: { $flag_value }、回数]
    [required_multiple] { $syntax } [必須、デフォルト: { $default_value }、フラグの値: { $flag_value }、複数指定可]
    [required_multiple_count] { $syntax } [必須、デフォルト: { $default_value }、フラグの値: { $flag_value }、複数指定可、回数]
}

journal.cli.sol.help.parameter.flag = { $shape ->
    *[plain] { $syntax } [フラグの値: { $flag_value }]
    [count] { $syntax } [フラグの値: { $flag_value }、回数]
    [multiple] { $syntax } [フラグの値: { $flag_value }、複数指定可]
    [multiple_count] { $syntax } [フラグの値: { $flag_value }、複数指定可、回数]
    [required] { $syntax } [必須、フラグの値: { $flag_value }]
    [required_count] { $syntax } [必須、フラグの値: { $flag_value }、回数]
    [required_multiple] { $syntax } [必須、フラグの値: { $flag_value }、複数指定可]
    [required_multiple_count] { $syntax } [必須、フラグの値: { $flag_value }、複数指定可、回数]
}

journal.cli.sol.help.section.arguments = 引数:

journal.cli.sol.help.section.commands = コマンド:

journal.cli.sol.help.section.options = オプション:

journal.cli.sol.help.title = { $solstone_name } - コマンドラインから使うジャーナル

journal.cli.sol.help.tools = ツール

journal.cli.sol.import.already.started = すでに開始済みです{ $line_break }

journal.cli.sol.import.argument.media = 次の引数が必要です: media

journal.cli.sol.import.argument.unexpected = 予期しない引数: { $arguments }

journal.cli.sol.import.argument.unknown = 認識できない引数: { $token }

journal.cli.sol.import.duplicate.entries = { $entries_quantity ->
   *[other] { $solstone_import }: { $date }にインポート済みです ({ $entries }件)。スキップします
}

journal.cli.sol.import.duplicate.entries.literal = { $solstone_import }: { $date }にインポート済みです ({ $entries }件)。スキップします{ $line_break }

journal.cli.sol.import.duplicate.entries.literal.unknown = { $solstone_import }: 日付不明でインポート済みです ({ $entries }件)。スキップします{ $line_break }

journal.cli.sol.import.duplicate.entries.unknown = { $entries_quantity ->
   *[other] { $solstone_import }: 日付不明でインポート済みです ({ $entries }件)。スキップします
}

journal.cli.sol.import.duplicate.imported = { $solstone_import }: { $date }にインポート済みです。スキップします{ $line_break }

journal.cli.sol.import.duplicate.imported.unknown = { $solstone_import }: 日付不明でインポート済みです。スキップします{ $line_break }

journal.cli.sol.import.duplicate.skipping = { $solstone_import }: 重複するインポートです。スキップします{ $line_break }

journal.cli.sol.import.duplicate.staged = { $solstone_import }: { $import_id }として準備済みです。スキップします{ $line_break }

journal.cli.sol.import.duplicate.staged.unknown = { $solstone_import }: 不明として準備済みです。スキップします{ $line_break }

journal.cli.sol.import.help = usage: { $solstone_import_h_timestamp_ti }{ $line_break }{ $line_break }ジャーナル経由でメディアをインポートする{ $line_break }

journal.cli.sol.import.host.option = `{ $option }`は、ジャーナルがある場所で`{ $solstone_journal_importer }`を使う場合にのみ機能します。

journal.cli.sol.import.journal.unreachable = { $solstone_import }: ジャーナルに接続できませんでした。'{ $solstone_journal_up }'で起動して再試行してください。{ $line_break }

journal.cli.sol.import.notice.failed = インポート日のお知らせを表示できませんでした: { $error }

journal.cli.sol.import.queued = 処理を順番待ちに追加しました{ $line_break }

journal.cli.sol.import.response.malformed = { $solstone_import }: ジャーナルの応答を読み取れませんでした{ $line_break }

journal.cli.sol.import.size.failed = インポートのサイズを表示できませんでした: { $error }

journal.cli.sol.import.size.skipped = { $skipped }件スキップ{ $line_break }

journal.cli.sol.import.size.total = { $recordings_quantity ->
   *[other] { $days_quantity ->
       *[other] { $days }日分の録音{ $recordings }件
    }
}

journal.cli.sol.import.stage.failed = { $solstone_import }: インポートの準備に失敗しました: { $error }{ $line_break }

journal.cli.sol.import.staged.failed = { $solstone_import }: { $staged_path }を準備しましたが、処理は順番待ちに追加されませんでした: { $error }{ $line_break }

journal.cli.sol.import.staged.malformed = { $solstone_import }: { $staged_path }を準備しましたが、処理は順番待ちに追加されませんでした: ジャーナルの応答を読み取れませんでした{ $line_break }

journal.cli.sol.import.staged.path = 準備済み: { $path }{ $line_break }

journal.cli.sol.import.staged.timestamp = タイムスタンプ: { $timestamp }{ $line_break }

journal.cli.sol.import.staged.unreachable = { $solstone_import }: { $staged_path }を準備しましたが、処理は順番待ちに追加されませんでした: ジャーナルに接続できませんでした{ $line_break }

journal.cli.sol.import.task.queued = 処理タスク{ $task_id }を順番待ちに追加しました{ $line_break }

journal.cli.sol.import.task.started = タスク{ $task_id }としてすでに開始済みです{ $line_break }

journal.cli.sol.import.usage.error = usage: { $solstone_import_h_timestamp_ti }{ $line_break }{ $line_break }ジャーナル経由でメディアをインポートする{ $line_break }{ $solstone_import }: エラー: { $error }{ $line_break }

journal.cli.sol.journal.facet.delete.yes = エラー: 分野を削除するには{ $yes }が必要です。

journal.cli.sol.launcher.cycle.mac = { $solstone_name }: ネイティブランチャーのシンボリックリンクの循環が検出されました。journalアプリを再インストールしてください。

journal.cli.sol.launcher.cycle.unix = { $solstone_name }: ネイティブランチャーのシンボリックリンクの循環が検出されました。{ $solstone_name }と{ $sibling }を再インストールしてください。

journal.cli.sol.launcher.dangling.mac = { $solstone_name }: ネイティブランチャーのシンボリックリンクのリンク先がありません: { $path }。journalアプリを再インストールしてください。

journal.cli.sol.launcher.dangling.unix = { $solstone_name }: ネイティブランチャーのシンボリックリンクのリンク先がありません: { $path }。{ $solstone_name }と{ $sibling }を再インストールしてください。

journal.cli.sol.launcher.executable.mac = { $solstone_name }: ネイティブの{ $sibling }が実行可能ではありません: { $path }。journalアプリを再インストールしてください。

journal.cli.sol.launcher.executable.unix = { $solstone_name }: ネイティブの{ $sibling }が実行可能ではありません: { $path }。{ $solstone_name }と{ $sibling }を再インストールしてください。

journal.cli.sol.launcher.missing.mac = { $solstone_name }: ネイティブの{ $sibling }が見つかりません: { $path }。journalアプリを再インストールしてください。

journal.cli.sol.launcher.missing.unix = { $solstone_name }: ネイティブの{ $sibling }が見つかりません: { $path }。{ $solstone_name }と{ $sibling }を再インストールしてください。

journal.cli.sol.link.argument.expected = 引数{ $option }: 1個の引数が必要です

journal.cli.sol.link.argument.unrecognized = 認識できない引数: { $unknown }

journal.cli.sol.link.bundle.chain.empty = { $chain_pem }に証明書が含まれていません

journal.cli.sol.link.bundle.chain.incomplete = { $chain_pem }に不完全な証明書が含まれています

journal.cli.sol.link.bundle.endpoint.ip = { $lan }エンドポイントにIPがありません

journal.cli.sol.link.bundle.endpoint.port = { $lan }エンドポイントのポートが無効です

journal.cli.sol.link.bundle.endpoints.list = { $peer_json }の{ $local_endpoints }はリストである必要があります

journal.cli.sol.link.bundle.endpoints.objects = { $peer_json }の{ $local_endpoints }の各要素はオブジェクトである必要があります

journal.cli.sol.link.bundle.exists = 認証情報のパスはすでに存在します: { $path }。ペアリングし直す場合は削除して再実行してください。

journal.cli.sol.link.bundle.exists.spent = 認証情報のパスはすでに存在します: { $path }。ペアリングコードは使用済みです。削除してから新しいコードを生成し、再実行してください。

journal.cli.sol.link.bundle.files.incomplete = 認証情報バンドルのファイル一式が不完全です

journal.cli.sol.link.bundle.files.missing = { $pl }バンドルのファイルがありません: { $paths }

journal.cli.sol.link.bundle.home.missing = このデバイスのペアリング認証情報用のホームディレクトリを解決できませんでした。

journal.cli.sol.link.bundle.invalid = '{ $label }'のリンクバンドル ({ $path })が無効です: { $error }。このデバイスをペアリングするには`{ $solstone_link_join }`を実行してください。

journal.cli.sol.link.bundle.multiple = 複数のリンクバンドルが見つかりました: { $labels }。1つ選ぶには{ $label }を指定してください。

journal.cli.sol.link.bundle.none = { $path }の下にリンクバンドルが見つかりませんでした。このデバイスをペアリングするには`{ $solstone_link_join }`を実行してください。

journal.cli.sol.link.bundle.path.missing = { $pl }バンドルが見つかりません: { $path }

journal.cli.sol.link.bundle.peer.invalid = { $path }内の{ $peer_json }が無効です: { $error }

journal.cli.sol.link.confirm.done = ジャーナルのしるしはすでに確認済みです。操作は不要です。{ $line_break }

journal.cli.sol.link.confirm.error = { $solstone_link_confirm }: エラー: { $error }{ $line_break }

journal.cli.sol.link.confirm.help = usage: { $solstone_link_confirm_h_label_ }{ $line_break }{ $line_break }確認待ちのリンクについて、ジャーナルのしるしを確認します。{ $line_break }{ $line_break }オプション:{ $line_break }{ $h_help }{ $space_5 }このヘルプメッセージを表示して終了する{ $line_break }{ $label_label }{ $space_2 }リンクバンドルのラベル (デフォルトは唯一のペアリング済みリンク){ $line_break }{ $mark_mark }{ $space_4 }ジャーナルのネットワーク画面に表示されるしるしの2語。{ $line_break }{ $space_17 }質問できるターミナルがない場合に必要{ $line_break }

journal.cli.sol.link.confirm.success = ペアリングしました。{ $line_break }

journal.cli.sol.link.confirm.usage.error = usage: { $solstone_link_confirm_h_label_ }{ $line_break }{ $solstone_link_confirm }: エラー: { $error }{ $line_break }

journal.cli.sol.link.held = ジャーナルのしるしの確認を待っています。確認するまで、待機中のものはジャーナルに入りません。{ $line_break }準備ができたら、次を実行してください: { $solstone_link_confirm } { $label_1 } { $label }{ $line_break }

journal.cli.sol.link.join.code.insecure = このリンクはHTTPSを使わないリレーのアドレスを使用しています。ジャーナルから新しいペアリングリンクを取得してください。

journal.cli.sol.link.join.code.invalid = ペアリングコードが受け付け可能な形式と一致しませんでした。'{ $solstone_call_link_pair }'の{ $https_go_solstone_app_p }...のようなペアリングリンクを使用してください。

journal.cli.sol.link.join.code.malformed = ペアリングリンクの形式が正しくありません。ペアリング出力の{ $https_go_solstone_app_p }...の値をすべて使ってください。

journal.cli.sol.link.join.code.nonlocal = ペアリングリンクの宛先が、この参加側が接続するローカルネットワークの外にあります。

journal.cli.sol.link.join.help = usage: { $solstone_link_join_h_home_home }{ $line_break }{ $label_label_mark_mark }{ $line_break }{ $line_break }オプション:{ $line_break }{ $h_help }{ $space_5 }このヘルプメッセージを表示して終了する{ $line_break }{ $home_home }{ $space_4 }受信側のベース{ $url }{ $line_break }{ $code_code }{ $space_4 }ペアリングリンクの{ $url }{ $line_break }{ $as_as_role }{ $space_3 }参加時の任意のタグ{ $line_break }{ $label_label }{ $space_2 }ローカル認証情報のラベル (デフォルトはこのコンピューターのホスト名){ $line_break }{ $mark_mark }{ $space_4 }ジャーナルのネットワーク画面に表示されるしるしの2語。{ $line_break }{ $space_17 }質問できるターミナルがない場合に必要{ $line_break }

journal.cli.sol.link.join.invalid.role = 無効なロールです。次のいずれかが必要です: { $phone }, { $observer }{ $line_break }

journal.cli.sol.link.join.lock.error = { $solstone_link_join }: エラー: { $err }{ $line_break }

journal.cli.sol.link.join.paired = ペアリングしました。{ $line_break }認証情報: { $path }{ $line_break }

journal.cli.sol.link.join.pairing.unavailable = リンクのペアリング接合部は利用できません。{ $line_break }

journal.cli.sol.link.join.required.code = 次の引数が必要です: { $code }

journal.cli.sol.link.join.response.large = ペアリング応答の{ $local_endpoints }が大きすぎます。{ $line_break }

journal.cli.sol.link.join.scope = { $join }と{ $confirm }が使うのは古い方式の接続だけです。ジャーナルから古いバージョンのアプリ用のペアリングリンクを取得して使ってください。

journal.cli.backup.offload.restore.storage.elsewhere = ジャーナルは{ $dates }の録音や画面収録の一部を、以前のストレージにバックアップしました。そのストレージは残しておいてください。保存先をそのストレージに戻せる場合は、そこからの復元を試せます。

journal.cli.backup.offload.restore.storage.unknown = { $dates }の録音や画面収録の一部がどのバックアップにあるか、ジャーナルが判別できません。わかるまで、以前のバックアップのストレージはすべて残しておいてください。

journal.cli.backup.offload.restore.storage.skipped = ジャーナルが以前のストレージにバックアップした録音や画面収録の一部が戻りませんでした。

journal.cli.sol.link.join.target.host = ペアリングリンクの宛先にホストがありません。

journal.cli.sol.link.join.target.port = ペアリングリンクの宛先に明示的なポートがありません。

journal.cli.sol.link.join.usage.error = usage: { $solstone_link_join_h_home_home }{ $line_break }{ $label_label_mark_mark }{ $line_break }{ $solstone_link_join }: エラー: { $error }{ $line_break }

journal.cli.sol.link.label.character = { $label }に使用できるのは、英数字、'-'、'_'、'.'のみです

journal.cli.sol.link.label.empty = { $label }は空にできません

journal.cli.sol.link.label.length = { $label }は80文字以下である必要があります

journal.cli.sol.link.label.separator = { $label }にパス区切り文字を含めることはできません

journal.cli.sol.link.label.start = { $label }は'.'で始めることはできません

journal.cli.sol.link.label.traversal = { $label }に'..'を含めることはできません

journal.cli.sol.link.mark.ask.identified = ジャーナルと一致していますか？ { $yes }または{ $no }と入力してください:

journal.cli.sol.link.mark.ask.unavailable = そのままペアリングするには{ $continue }、停止するには{ $cancel }と入力してください:

journal.cli.sol.link.mark.confirm.cancel = ペアリングをキャンセルしました。準備ができたら、ジャーナルから新しいペアリングリンクを取得して{ $solstone_link_join }をもう一度実行してください。{ $line_break }

journal.cli.sol.link.mark.confirm.mismatch = ペアリングされませんでした。{ $line_break }このしるしがジャーナルに表示されているものと一致しないと回答されたため、このコンピューターはペアリングされませんでした。誤ったリンクを貼り付けたか、問題がある可能性があります。ジャーナルから新しいペアリングリンクを取得して{ $solstone_link_join }をもう一度実行するか、{ $support_solstone_app }までメールでお知らせください。お手伝いします。{ $line_break }

journal.cli.sol.link.mark.confirm.terminal = { $solstone_link_confirm }はここでジャーナルのしるしについて尋ねられません。ターミナルで実行するか、{ $mark_word_word }でしるしの2語を指定してください。{ $line_break }

journal.cli.sol.link.mark.confirm.unavailable = このコンピューターではジャーナルのしるしを算出できなかったため、指定された語を照合できません。ジャーナルのしるしの確認を待っています。確認するまで、待機中のものはジャーナルに入りません。自分で判断するには、ターミナルで{ $solstone_link_confirm }を実行してください。{ $line_break }

journal.cli.sol.link.mark.confirm.wrong = ペアリングされませんでした。{ $line_break }指定されたしるしの語がジャーナルのしるしと一致しないため、このコンピューターはペアリングされませんでした。語を確認し、ジャーナルから新しいペアリングリンクを取得して{ $solstone_link_join }をもう一度実行してください。{ $line_break }

journal.cli.sol.link.mark.join.cancel = ペアリングをキャンセルしました。このコンピューターが保存していたものは、このリンク経由でそのジャーナルに送られていません。準備ができたら、ジャーナルから新しいペアリングリンクを取得して{ $solstone_link_join }をもう一度実行してください。{ $line_break }

journal.cli.sol.link.mark.join.mismatch = ペアリングされませんでした。{ $line_break }このしるしがジャーナルに表示されているものと一致しないと回答されたため、このコンピューターはペアリングされませんでした。また、このコンピューターが保存していたものは、このリンク経由でそのジャーナルに送られていません。誤ったリンクを貼り付けたか、問題がある可能性があります。ジャーナルから新しいペアリングリンクを取得して{ $solstone_link_join }をもう一度実行するか、{ $support_solstone_app }までメールでお知らせください。お手伝いします。{ $line_break }

journal.cli.sol.link.mark.join.unverifiable = 検証できませんでした。{ $line_break }このコンピューターではジャーナルのしるしを算出できなかったため、指定された語を照合できません。このコンピューターはペアリングされませんでした。また、このコンピューターが保存していたものは、このリンク経由でそのジャーナルに送られていません。自分で判断するには、ジャーナルから新しいペアリングリンクを取得し、ターミナルで{ $solstone_link_join }を実行してください。{ $line_break }

journal.cli.sol.link.mark.join.wrong = ペアリングされませんでした。{ $line_break }指定されたしるしの語がジャーナルのしるしと一致しないため、このコンピューターはペアリングされませんでした。また、このコンピューターが保存していたものは、このリンク経由でそのジャーナルに送られていません。語を確認し、ジャーナルから新しいペアリングリンクを取得して{ $solstone_link_join }をもう一度実行してください。{ $line_break }

journal.cli.sol.link.mark.prompt.identified = あと1ステップ: ジャーナルのしるしを確認してください。{ $line_break }{ $line_break }{ $space_2 }ジャーナルのしるし: { $spoken }{ $line_break }{ $line_break }ジャーナルのネットワーク画面にも同じしるしが表示されます。完全に一致していなければなりません。{ $line_break }ジャーナルと一致していますか？ { $yes }または{ $no }と入力してください:{ $line_break }

journal.cli.sol.link.mark.prompt.unavailable = あと1ステップ: ジャーナルのしるしを確認してください。{ $line_break }{ $line_break }{ $space_2 }ジャーナルのしるし: 現在利用できません{ $line_break }{ $line_break }検証できませんでした。{ $line_break }このコンピューターではジャーナルのしるしを算出できなかったため、比較できるものがありません。リンクがジャーナルから取得したものだと確信できる場合にのみ、{ $continue }と入力してください。{ $line_break }そのままペアリングするには{ $continue }、停止するには{ $cancel }と入力してください:{ $line_break }

journal.cli.sol.link.mark.terminal.required = { $solstone_link_join }はここでジャーナルのしるしについて尋ねられません。ターミナルで実行するか、{ $mark_word_word }でしるしの2語を指定してください。{ $line_break }

journal.cli.sol.link.mark.usage = { $mark_bramble_quokka }のように、ジャーナルのしるしの2語を指定してください。{ $line_break }

journal.cli.sol.link.open.error = { $solstone_link_open }: エラー: { $error }{ $line_break }

journal.cli.sol.link.open.failed = { $solstone_link_serve }からブラウザのリンクを取得できませんでした。もう一度お試しください。{ $line_break }

journal.cli.sol.link.open.help = usage: { $solstone_link_open_usage }{ $line_break }{ $line_break }提供されているジャーナルをブラウザで開きます。{ $line_break }{ $line_break }位置引数:{ $line_break }{ $path_arg }{ $space_13 }開くページ (デフォルト: { $slash }){ $line_break }{ $line_break }オプション:{ $line_break }{ $h_help }{ $space_5 }このヘルプメッセージを表示して終了する{ $line_break }{ $label_label }{ $space_2 }リンクバンドルのラベル (デフォルトは唯一のペアリング済みリンク){ $line_break }

journal.cli.sol.link.open.manual = このリンクを30秒以内にブラウザで開いてください。一度だけ使えます:{ $line_break }{ $url }{ $line_break }

journal.cli.sol.link.open.manual.open = このリンクをブラウザで開いてください:{ $line_break }{ $url }{ $line_break }

journal.cli.sol.link.open.old.serve = このリンクは古いバージョンで提供されています。{ $solstone_link_serve }を再起動してからもう一度お試しください。{ $line_break }

journal.cli.sol.link.open.opened = ジャーナルをブラウザで開きました。{ $line_break }

journal.cli.sol.link.open.path.invalid = { $path }は{ $slash }で始まる必要があります

journal.cli.sol.link.open.stopped = このリンクは提供されていません。{ $solstone_link_serve }で開始してからもう一度お試しください。{ $line_break }

journal.cli.sol.link.open.unverified = お使いのアカウントがこのリンクを提供しているか確認できなかったため、ブラウザのリンクはリクエストされませんでした。{ $line_break }

journal.cli.sol.link.open.usage.error = usage: { $solstone_link_open_usage }{ $line_break }{ $solstone_link_open }: エラー: { $error }{ $line_break }

journal.cli.sol.link.pair.closed = ペアリングに失敗しました: ペアリングの受付時間が終わっているか、有効期限が切れています。新しいペアリングコードを生成して再試行してください。

journal.cli.sol.link.pair.enrollment = リレーがデバイスの登録を拒否しました ({ $endpoint } { $http } { $status })。

journal.cli.sol.link.pair.failed = ペアリングに失敗しました ({ $code })。新しいペアリングコードを生成して再試行してください。

journal.cli.sol.link.pair.listener = ペアリングのリスナーに接続できませんでした。

journal.cli.sol.link.pair.rejected = ペアリングに失敗しました ({ $http } { $status }): ペアリングの受付時間が終わっているか、コードがすでに使われています。

journal.cli.sol.link.relay.abnormal = リレー接続が異常終了しました。再試行するか、{ $lan_vpn }上で{ $direct }を使用してください。

journal.cli.sol.link.relay.closed = リレーのペアリングの受付時間が終わりました。新しいコードで{ $solstone_link_join }を再実行してください。

journal.cli.sol.link.relay.offline = リレーによると、ジャーナルはオフラインです。ジャーナルを起動するか、LAN/VPN上で{ $direct }を使用してください。

journal.cli.sol.link.relay.overflow = リレーが一時的に過負荷状態です。再試行するか、{ $lan_vpn }上で{ $direct }を使用してください。

journal.cli.sol.link.relay.stalled = リレー接続が止まっています。再試行するか、{ $lan_vpn }上で{ $direct }を使用してください。

journal.cli.sol.link.relay.unauthorized = リレーがこのデバイストークンを拒否しました。このデバイスで{ $solstone_link_join }を再実行してください。

journal.cli.sol.link.relay.unknown = リレーがこのジャーナルを認識していません。{ $solstone_link_join }を再実行してください。

journal.cli.sol.link.relay.unpaid = リレーが接続を拒否しました。ジャーナルに直接接続できる場合は、{ $direct }に切り替えてください。

journal.cli.sol.link.relay.upgrade = リレーがWebSocketアップグレードを拒否しました。{ $relay_url }を確認して再試行してください。

journal.cli.sol.link.response.attestation = ペアリング応答に{ $home_attestation }がありません

journal.cli.sol.link.response.cert = ペアリング応答に{ $client_cert }がありません

journal.cli.sol.link.response.chain = ペアリング応答に{ $ca_chain }がありません

journal.cli.sol.link.response.endpoints = ペアリング応答の{ $local_endpoints }は配列である必要があります。

journal.cli.sol.link.response.instance = ペアリング応答に{ $instance_id }がありません

journal.cli.sol.link.response.key = ペアリング応答に生成されたクライアントキーがありません

journal.cli.sol.link.serve.bind.failed = { $value_127_0_0_1 }{ $port }にバインドできません: バインドに失敗しました

journal.cli.sol.link.serve.bind.in.use = { $value_127_0_0_1 }{ $port }にバインドできません: アドレスはすでに使用中です。別の`{ $solstone_link_serve }`またはConveyがそのポートを使っている可能性があります。

journal.cli.sol.link.serve.bridge.failed = 提供開始前にネイティブのリンクブリッジのセットアップに失敗しました。{ $solstone_core }を再インストールして再試行してください。

journal.cli.sol.link.serve.credentials.invalid = リンクの認証情報が無効です。{ $solstone_link_serve }の前に{ $solstone_link_join }を実行してください。

journal.cli.sol.link.serve.endpoint.failed = このリンク用のプライベートエンドポイントを作成できなかったため、{ $solstone_link_serve }を開始できませんでした。少し待ってからもう一度お試しください。

journal.cli.sol.link.serve.endpoint.in.use = このリンク用に別の{ $solstone_link_serve }がすでに実行中です。停止してからもう一度お試しください。

journal.cli.sol.link.serve.forward.direct = { $value_127_0_0_1 }{ $port } -> { $mark }へ直接接続で転送しています{ $line_break }

journal.cli.sol.link.serve.forward.direct.unnamed = { $value_127_0_0_1 }{ $port } -> ジャーナルへ直接接続で転送しています{ $line_break }

journal.cli.sol.link.serve.forward.either = { $value_127_0_0_1 }{ $port } -> { $mark }へ直接接続またはリレーで転送しています{ $line_break }

journal.cli.sol.link.serve.forward.either.unnamed = { $value_127_0_0_1 }{ $port } -> ジャーナルへ直接接続またはリレーで転送しています{ $line_break }

journal.cli.sol.link.serve.forward.relay = { $value_127_0_0_1 }{ $port } -> { $mark }へリレーのみで転送しています{ $line_break }

journal.cli.sol.link.serve.forward.relay.unnamed = { $value_127_0_0_1 }{ $port } -> ジャーナルへリレーのみで転送しています{ $line_break }

journal.cli.sol.link.serve.help.access = usage: { $solstone_link_serve_h_label_la }{ $line_break }{ $relay_url_relay_url_direct_rel }{ $open_usage }{ $line_break }{ $line_break }オプション:{ $line_break }{ $h_help }{ $space_12 }このヘルプメッセージを表示して終了する{ $line_break }{ $label_label }{ $space_9 }リンクバンドルのラベル{ $line_break }{ $port_port }{ $space_11 }待ち受けるループバックポート (デフォルト: 5015){ $line_break }{ $relay_url_relay_url }{ $line_break }{ $space_24 }リレー{ $url }を上書きする{ $line_break }{ $direct }{ $space_14 }直接接続のみ: リレーを使わず、直接接続でのみ{ $line_break }{ $space_24 }ジャーナルに接続します。同じネットワーク/VPNなどで{ $line_break }{ $space_24 }直接接続でき、リレーへの依存を{ $line_break }{ $space_24 }避けたい場合に使います。{ $line_break }{ $relay_only }{ $space_10 }リレーのみ: 直接接続はせず、リレー経由でのみ{ $line_break }{ $space_24 }ジャーナルに接続します。ローカルで接続できる場合でも{ $line_break }{ $space_24 }直接接続を試みてはならないときに{ $line_break }{ $space_24 }使います。{ $line_break }{ $open }{ $space_16 }オープンアクセス: このコンピューター上のどのアカウントでも{ $line_break }{ $space_24 }ポートを使えます。指定しない場合、{ $solstone_link_serve }は{ $line_break }{ $space_24 }お使いのアカウントのみに応答します ({ $solstone }コマンドは{ $line_break }{ $space_24 }プライベートエンドポイント経由、ブラウザは{ $line_break }{ $space_24 }{ $solstone_link_open }経由)。{ $line_break }

journal.cli.sol.link.serve.mark.unnamed = このリンクバンドルにはジャーナルIDがないため、名前を付けられません。{ $solstone_link_join }を再実行してください。{ $line_break }

journal.cli.sol.link.serve.policy.conflict = 引数{ $direct }: 引数{ $relay_only }とは同時に指定できません

journal.cli.sol.link.serve.port.invalid = 引数{ $port }: 無効な整数値です: '{ $value }'

journal.cli.sol.link.serve.port.range = { $port }は1から65535の間である必要があります

journal.cli.sol.link.serve.private = このポートはお使いのアカウントのみに応答します。ブラウザでジャーナルを開くには、{ $solstone_link_open }を実行してください。

journal.cli.sol.link.serve.runtime.unavailable = ネイティブリンクのランタイムは利用できません。{ $solstone_core }を再インストールして再試行してください。

journal.cli.sol.link.serve.unavailable = リンクの提供接合部は利用できません。{ $line_break }

journal.cli.sol.link.serve.usage.error = usage: { $solstone_link_serve_h_label_la }{ $line_break }{ $relay_url_relay_url_direct_rel }{ $line_break }{ $solstone_link_serve }: エラー: { $error }{ $line_break }

journal.cli.sol.link.serve.warning = 警告: 信頼できるシステムでの開発用途のみです。{ $line_break }このブリッジは、ローカルの呼び出し元に、ペアリング済み所有者のジャーナル{ $api }の全権限を与えます。{ $line_break }このシステム上で動作するすべてのソフトウェアを信頼できる場合にのみ実行してください。

journal.cli.sol.link.sighting.certainty = { $line_break }{ $line_break }直接接続より確実性が低くなります。

journal.cli.sol.link.sighting.claim.unshown = 応答した側:{ $space_2 } 自己申告のアイデンティティを表示できませんでした (自己申告であり、未検証)

journal.cli.sol.link.sighting.claimed = 応答した側:{ $space_2 } { $spoken } (自己申告であり、未検証)

journal.cli.sol.link.sighting.direct = { $addr }で不明なジャーナルを検出しました:

journal.cli.sol.link.sighting.journal = ジャーナル:{ $space_3 }{ $spoken }

journal.cli.sol.link.sighting.no.identity = 応答した側:{ $space_2 } アイデンティティが提示されませんでした

journal.cli.sol.link.sighting.relay = リレー経由で不明なジャーナルを検出しました:

journal.cli.sol.link.sighting.reset = { $line_break }{ $line_break }最近ジャーナルをリセットした場合は、このデバイスをもう一度ペアリングしてください。

journal.cli.sol.link.status.access.open = アクセス: このコンピューター上のどのアカウントでも利用できます。プライベートエンドポイントは{ $endpoint }にあります{ $line_break }

journal.cli.sol.link.status.access.private = アクセス: お使いのアカウントのみ ({ $endpoint }){ $line_break }

journal.cli.sol.link.status.error = { $solstone_link_status }: エラー: { $error }{ $line_break }

journal.cli.sol.link.status.help = usage: { $solstone_link_status_h_label_l }{ $line_break }{ $line_break }リンクのステータスと検出されたリモートジャーナルのバージョンを表示します。{ $line_break }{ $line_break }オプション:{ $line_break }{ $h_help }{ $space_5 }このヘルプメッセージを表示して終了する{ $line_break }{ $label_label }{ $space_2 }リンクバンドルのラベル (デフォルトは唯一のペアリング済みリンク){ $line_break }

journal.cli.sol.link.status.label = ラベル: { $label }{ $line_break }

journal.cli.sol.link.status.live = ステータス: { $state }{ $line_break }

journal.cli.sol.link.status.persist.warning = 警告: 接続の変更が保存されていない可能性があります。認証情報は残してください。以前の状態がディスクに残っている可能性があります。{ $line_break }

journal.cli.sol.link.status.stopped = ステータス: 停止済み{ $line_break }

journal.cli.sol.link.status.unverified = ステータス: 未検証: プライベートエンドポイントに何かがありますが、お使いのアカウントのものか確認できませんでした{ $line_break }

journal.cli.sol.link.status.usage.error = usage: { $solstone_link_status_h_label_l }{ $line_break }{ $solstone_link_status }: エラー: { $error }{ $line_break }

journal.cli.sol.link.status.version.fresh = ジャーナルのバージョン: { $version }{ $line_break }

journal.cli.sol.link.status.version.last = ジャーナルのバージョン: { $version } (最後に確認した値){ $line_break }

journal.cli.sol.link.status.version.unknown = ジャーナルのバージョン: 不明{ $line_break }

journal.cli.sol.link.transport.credential = リンクの認証情報が無効です。このデバイスで{ $solstone_link_join }を再実行してください。

journal.cli.sol.link.transport.enroll.rejected = リレーへの登録が{ $http } { $status }で拒否されました。バンドルの構成証明が古くなっている場合は{ $solstone_link_join }を再実行してください。

journal.cli.sol.link.transport.enrollment = リンクの認証情報またはリレーへの登録に失敗しました。再試行しても解決しない場合は{ $solstone_link_join }を再実行してください。

journal.cli.sol.link.transport.framing = 提供中に{ $spl }ストリームのフレーミングに失敗しました。再試行し、続く場合はペアリングし直してください。

journal.cli.sol.link.transport.http = リンク経由のジャーナルの応答を解析できませんでした。両方のピアを更新するか、再試行してください。

journal.cli.sol.link.transport.io = 提供中にリンクの通信I/Oに失敗しました。ジャーナルが{ $lan_vpn }またはリレーで接続できることを確認して、再試行してください。

journal.cli.sol.link.transport.json = リレーまたはブリッジの{ $json }を解析できませんでした。リレーの{ $url }を確認して再試行してください。

journal.cli.sol.link.transport.no.endpoint = 利用できるジャーナルのエンドポイントがありません。{ $direct }を意図的に使っている場合を除き、{ $solstone_link_join }を再実行するか、{ $relay_url }を指定してください。

journal.cli.sol.link.transport.not.paired = リンクの認証情報がありません。{ $solstone_link_serve }の前に{ $solstone_link_join }を実行してください。

journal.cli.sol.link.transport.offset = ローカルのオフセット取得に失敗しました。システムの時計を確認して再試行してください。

journal.cli.sol.link.transport.pair.data = 保存済みのペアリングデータが無効です。このデバイスで{ $solstone_link_join }を再実行してください。

journal.cli.sol.link.transport.refresh.rejected = リレートークンの更新が{ $http } { $status }で拒否されました。このデバイスで{ $solstone_link_join }を再実行してください。

journal.cli.sol.link.transport.rejected = ペアリング済みのジャーナルがリンクリクエストを{ $http } { $status }で拒否しました。

journal.cli.sol.link.transport.tls = 安全なリンクのハンドシェイクに失敗しました。ジャーナルの証明書やペアリングが変更された場合は{ $solstone_link_join }を再実行してください。

journal.cli.sol.link.unpaired.instructions = 保存済みのペアリングではこのデバイスからジャーナルに接続できません。ペアリングし直すには、'{ $solstone_link_serve }'を停止し、フォルダ{ $path }を削除し、'{ $solstone_link_join_code_new_pa }'を実行してから、もう一度'{ $solstone_link_serve }'を起動してください。{ $line_break }

journal.cli.sol.moved = '{ $command }'は'{ $journal_command } { $command }'へ移動しました。代わりにそちらを実行してください。{ $line_break }(このコンピューター上でジャーナルを操作するコマンドは'{ $journal_command }'の下にあります。'{ $journal_help }'を参照してください。)

journal.cli.sol.moved.navigate = `{ $solstone_journal_navigate }`へ移動しました。代わりにそちらを実行してください。{ $line_break }

journal.cli.sol.profile.cadence = 頻度:

journal.cli.sol.profile.description = 説明: { $value }

journal.cli.sol.profile.detached = 関連付けのない分野: { $detached_label }

journal.cli.sol.profile.entity.id = エンティティID: { $value }

journal.cli.sol.profile.full.interactions = { $space_2 }直近30日間のやり取り回数: { $value }

journal.cli.sol.profile.full.interval = { $space_2 }平均間隔 (日): { $value }

journal.cli.sol.profile.full.last.seen = { $space_2 }最後に確認した日時: { $value }

journal.cli.sol.profile.full.quiet = { $space_2 }連絡がない日数: { $value }

journal.cli.sol.profile.identity = { $name } · { $kind } · facets={ $facets } · self={ $self_value } · hidden={ $hidden }

journal.cli.sol.profile.interactions = 直近30日間のやり取り回数: { $value }

journal.cli.sol.profile.interval = 平均間隔 (日): { $value }

journal.cli.sol.profile.last.seen = 最後に確認した日時: { $value }

journal.cli.sol.profile.name = 名前: { $value }

journal.cli.sol.profile.not.found = プロフィールが見つかりません: { $name }

journal.cli.sol.profile.quiet = 連絡がない日数: { $value }

journal.cli.sol.profile.type = 種類: { $value }

journal.cli.sol.resident.platform = このプラットフォームではシャットダウンシグナルは利用できません

journal.cli.sol.resident.signal = ネイティブ{ $solstone_name }の常駐シグナル設定に失敗しました: { $error }

journal.cli.sol.resident.startup = ネイティブ{ $solstone_name }の常駐起動時の保留データ書き込みに失敗しました: { $error }

journal.cli.sol.root.inspect = ネイティブ{ $solstone_name }のプロジェクトルート解決に失敗しました: 現在の実行ファイルを調べられませんでした: { $error }

journal.cli.sol.root.package = ネイティブ{ $solstone_name }のプロジェクトルート解決に失敗しました: { $path }からGitのチェックアウトまたはインストール済みの{ $solstone_name }パッケージを見つけられませんでした

journal.cli.sol.settings.region.help = { $flag }には、{ $example }のような2文字のISO国コード、または{ $kosovo }を指定してください。ジャーナルのコンピューターの設定にもう一度合わせるには、{ $reset }を使ってください。

journal.cli.sol.settings.region.unconfirmed = 国を確認できませんでした。{ $command }で確かめてください。国が変わっていない場合は、ジャーナルをアップデートしてから、国の変更だけをもう一度お試しください。

journal.cli.sol.skills.agent.invalid = { $skill_command }: エラー: 対応していない{ $agent_flag }です: { $agent }

journal.cli.sol.skills.agent.required = { $skill_command }: エラー: { $agent_flag }には値が必要です

journal.cli.sol.skills.argument.invalid = { $skill_command }: エラー: 認識できない引数です: { $argument }

journal.cli.sol.skills.bundle.linked = バンドルされたskillにリンクまたは特殊項目が含まれています

journal.cli.sol.skills.cleanup.failed = ユーザー単位のskillの更新: { $path }をインストールしました。{ $backup }の古いskillのクリーンアップに失敗しました: { $error }

journal.cli.sol.skills.config.decode = 構成ジャーナルのデコードエラー: { $kind }

journal.cli.sol.skills.config.not.directory = { $path }はディレクトリではありません

journal.cli.sol.skills.copy.special = ユーザー単位のskillのディレクトリツリーでは特殊ファイルは許可されていません

journal.cli.sol.skills.copy.symlink = ユーザー単位のskillのディレクトリツリーではシンボリックリンクは許可されていません

journal.cli.sol.skills.cwd.failed = { $solstone }: ネイティブのskillの現在のディレクトリは利用できません: { $error }。アクセスできるディレクトリからこのコマンドを実行してください。

journal.cli.sol.skills.exe.current = 現在の実行ファイルを特定できません: { $error }

journal.cli.sol.skills.exe.parent = 現在の実行ファイルに親ディレクトリがありません

journal.cli.sol.skills.file.utf = { $skill_file }は有効な{ $encoding }ではありません: { $error }

journal.cli.sol.skills.home.absolute = ホームは絶対パスである必要があります

journal.cli.sol.skills.home.missing = { $solstone }: ネイティブのskillのホームは利用できません。{ $home }をホームディレクトリに設定してください。

journal.cli.sol.skills.identity.census = 棚卸しの読み取りに失敗しました: { $detail }

journal.cli.sol.skills.identity.home.must.be.absolute = ホームは絶対パスである必要があります

journal.cli.sol.skills.identity.installation.identity.is.unsupported.for.android = インストールIDはAndroidでは対応していません

journal.cli.sol.skills.identity.io.clone.namespace.directory = 名前空間ディレクトリを複製できませんでした: { $error }

journal.cli.sol.skills.identity.io.clone.namespace.registry = 名前空間の登録簿を複製できませんでした: { $error }

journal.cli.sol.skills.identity.io.open.home.directory = ホームディレクトリを開けませんでした: { $error }

journal.cli.sol.skills.identity.io.open.namespace.directory = 名前空間ディレクトリを開けませんでした: { $error }

journal.cli.sol.skills.identity.io.open.namespace.registry = 名前空間の登録簿を開けませんでした: { $error }

journal.cli.sol.skills.identity.io.read.namespace.registry = 名前空間の登録簿を読み取れませんでした: { $error }

journal.cli.sol.skills.identity.io.stat.storage.directory = ストレージディレクトリの情報を取得できませんでした: { $error }

journal.cli.sol.skills.identity.io.stat.storage.file = ストレージファイルの情報を取得できませんでした: { $error }

journal.cli.sol.skills.identity.namespace.entry.is.not.lowercase.hex = 名前空間の項目が小文字の16進数ではありません

journal.cli.sol.skills.identity.namespace.registry.entries.limit = 名前空間の登録簿が1,024件を超えています

journal.cli.sol.skills.identity.namespace.registry.size.limit = 名前空間の登録簿が16 MiBを超えています

journal.cli.sol.skills.identity.path.escapes.its.absolute.root = パスが絶対ルートから外れています

journal.cli.sol.skills.identity.path.must.be.absolute.and.nul.free = パスは絶対パスかつNUL文字を含まない必要があります

journal.cli.sol.skills.identity.root = { $path }からルートトークンを導出できません: { $detail }

journal.cli.sol.skills.identity.storage.directory.does.not.have.private.mode = ストレージディレクトリのモードが{ $mode }ではありません

journal.cli.sol.skills.identity.storage.directory.is.not.owned.by.the.current.user = このコンピューターのプロファイルからはこのインストールを使えません。

journal.cli.sol.skills.identity.storage.file.does.not.have.private.mode = ストレージファイルのモードが{ $mode }ではありません

journal.cli.sol.skills.identity.storage.file.is.not.owned.by.the.current.user = このコンピューターのプロファイルからはこのインストールを使えません。

journal.cli.sol.skills.install.done = インストール済み: { $agent } { $skill } -> { $path }

journal.cli.sol.skills.journal.absolute = 選択したジャーナルは絶対パスである必要があります

journal.cli.sol.skills.journal.resolved = 解決されたジャーナルのパスが絶対パスではありません

journal.cli.sol.skills.operation.error = エラー: { $operation } { $path }: { $detail }

journal.cli.sol.skills.owner.base = { $path }をホームディレクトリとして使えませんでした: { $detail }

journal.cli.sol.skills.path.absolute = パスは絶対パスである必要があります

journal.cli.sol.skills.path.ancestor.absent = { $path }に既存の上位のディレクトリが見つかりませんでした

journal.cli.sol.skills.path.canonical = 上位のディレクトリ{ $path }の正規化に失敗しました: { $error }

journal.cli.sol.skills.path.inspect = 上位のディレクトリ{ $path }の調査に失敗しました: { $error }

journal.cli.sol.skills.path.overlap = パス{ $path }が保護されたジャーナルと重なっています

journal.cli.sol.skills.path.resolved.overlap = 解決された上位のディレクトリパス{ $path }が保護されたジャーナルと重なっています

journal.cli.sol.skills.payload.failed = { $solstone }: ネイティブのskillのペイロードルートは利用できません: { $detail }。{ $solstone }と{ $core }を再インストールしてください。

journal.cli.sol.skills.payload.project = エラー: { $path }にプロジェクトのskillが必要です

journal.cli.sol.skills.payload.umbrella = エラー: { $skill_file } ({ $path })にバンドルされた親skillが必要です

journal.cli.sol.skills.project.agent = エラー: { $project_flag }では{ $agent_flag } { $agent }に対応していません。{ $all_option }または{ $claude_option }を使ってください

journal.cli.sol.skills.project.agent.v2 = エラー: { $project_flag }では{ $agent_flag } { $agent }に対応していません。{ $all_option }、{ $claude_option }、または{ $agents_option }を使ってください

journal.cli.sol.skills.project.missing = { $path }にプロジェクトのskillが必要です

journal.cli.sol.skills.publish.rollback = skillの反映に失敗しました: { $error }。復元に失敗しました: { $restore }。バックアップのパス: { $path }

journal.cli.sol.skills.registry.unknown = インストールの登録簿が不明です

journal.cli.sol.skills.remove.directory = ディレクトリ以外の削除を拒否します

journal.cli.sol.skills.remove.done = 削除済み: { $agent } { $skill } -> { $path }

journal.cli.sol.skills.remove.retired = 削除済み: { $agent } { $skill } (提供終了した製品のskill) -> { $path }

journal.cli.sol.skills.remove.stale = 削除済み: { $agent } { $skill } (古くなっています) -> { $path }

journal.cli.sol.skills.remove.symlink = シンボリックリンク以外の削除を拒否します

journal.cli.sol.skills.replace.done = 置き換え済み: { $agent } { $skill } -> { $path }

journal.cli.sol.skills.skip.absent = スキップしました: { $agent } { $skill } (削除するものはありません)

journal.cli.sol.skills.skip.all = AIコーディングエージェントの構成ディレクトリが見つかりませんでした。skillの登録をスキップします

journal.cli.sol.skills.skip.config = スキップしました: { $agent } ({ $path }に構成ディレクトリがありません)

journal.cli.sol.skills.status.absent = { $agent } { $skill } 未インストール

journal.cli.sol.skills.status.header = エージェント skill              状態

journal.cli.sol.skills.status.installed = { $agent } { $skill } インストール済み

journal.cli.sol.skills.subcommand.invalid = { $skill_command }: エラー: 不明なサブコマンドです: { $command_name }

journal.cli.sol.skills.subcommand.missing = { $skill_command }: エラー: サブコマンドがありません

journal.cli.sol.skills.symlink.unsupported = シンボリックリンクの作成には対応していません

journal.cli.sol.skills.target.ineligible = 対象はインストールの条件を満たしていません

journal.cli.sol.skills.target.parent = 対象に親ディレクトリがありません

journal.cli.sol.skills.target.preserved = 対象のパスが保護されたジャーナルと重なっているか、保たれています

journal.cli.sol.skills.tree.directory = skillのディレクトリツリーには通常のディレクトリが必要です

journal.cli.sol.skills.tree.linked = ユーザー単位のskillのディレクトリツリーではリンク項目は許可されていません

journal.cli.sol.skills.tree.reference = バンドルされたskillの参照には通常の{ $skill_file }を含むディレクトリが必要です

journal.cli.sol.skills.tree.special = ユーザー単位のskillのディレクトリツリーでは特殊項目は許可されていません

journal.cli.sol.skills.usage = 使い方: { $syntax }

journal.cli.sol.skills.warning.existing = 警告 { $agent } { $skill } -> { $path } (対象の既存内容は保たれています)

journal.cli.sol.skills.warning.retired = 警告 { $agent } { $skill } -> { $path } (提供終了した{ $retired_skill }のskillと一致しません。{ $path }の既存内容は保たれています)

journal.cli.sol.skills.warning.stale = 警告 { $agent } { $skill } -> { $path } (古い対象の既存内容は保たれています)

journal.cli.sol.skills.warnings = 警告:

journal.cli.sol.speakers.attribute.segment.accumulated.voiceprints = { $line_break }蓄積された声紋:

journal.cli.sol.speakers.attribute.segment.by.method = { $line_break }方法別:

journal.cli.sol.speakers.attribute.segment.embeddings = { $quantity ->
   *[other] { $spacing_2 }{ $entity_id }: 埋め込みベクトル{ $embeddings }件
}

journal.cli.sol.speakers.attribute.segment.resolved = 解決済み:{ $spacing_2 }{ $resolved }

journal.cli.sol.speakers.attribute.segment.sentences = 文:        { $count }

journal.cli.sol.speakers.attribute.segment.unmatched = 未一致:    { $count }

journal.cli.sol.speakers.attribute.segment.wrote = { $line_break }書き込み済み: { $path }

journal.cli.sol.speakers.backfill.completed.count = 完了件数:{ $spacing_11 }           { $count }

journal.cli.sol.speakers.backfill.elapsed.s = 経過時間:{ $spacing_19 }   { $elapsed }秒

journal.cli.sol.speakers.backfill.error.count = エラー件数:{ $spacing_15 }     { $count }

journal.cli.sol.speakers.backfill.errors.and.more = { $spacing_2 }…ほか{ $count }件

journal.cli.sol.speakers.backfill.failure.detail = 障害の詳細:{ $spacing_12 }        { $detail }

journal.cli.sol.speakers.backfill.failure.stage = 障害の段階:{ $spacing_13 }       { $stage }

journal.cli.sol.speakers.backfill.last.seen.entities.seen = 確認されたエンティティ:{ $spacing_12 }{ $count }

journal.cli.sol.speakers.backfill.last.seen.pending.by.entity = { $line_break }エンティティ別の未完了:

journal.cli.sol.speakers.backfill.last.seen.rows.pending = 未完了の行:{ $spacing_13 }           { $count }

journal.cli.sol.speakers.backfill.last.seen.rows.written = 書き込み済みの行:{ $spacing_13 }     { $count }

journal.cli.sol.speakers.backfill.last.seen.speaker.label.files.read = 読み取った話者ラベルファイル:      { $count }

journal.cli.sol.speakers.backfill.last.seen.voiceprint.rows.scanned = スキャンした声紋の行:{ $spacing_2 }            { $count }

journal.cli.sol.speakers.backfill.note.backfill.operation.has.immutable = 注: 未処理分の処理{ $id }には変更できないフラグがあります。{ $line_break }互換性のある設定で再開するには、次を試してください:{ $line_break }{ $spacing_2 }{ $command } { $option_operation_id } { $id } { $option_commit }{ $line_break }

journal.cli.sol.speakers.backfill.operation.id = 処理ID:{ $spacing_14 }          { $op_id }

journal.cli.sol.speakers.backfill.pending.count = 未完了件数:{ $spacing_13 }       { $count }

journal.cli.sol.speakers.backfill.protected.skipped = 保護済み (スキップ):{ $spacing_7 }    { $count }

journal.cli.sol.speakers.backfill.selected.for.backfill = 未処理分の処理の対象:{ $spacing_5 }     { $count }

journal.cli.sol.speakers.backfill.starting.speaker.attribution.backfill = 話者の割り当ての未処理分の処理を開始しています…

journal.cli.sol.speakers.backfill.status = ステータス:{ $spacing_20 }{ $status }

journal.cli.sol.speakers.backfill.total.planned.count = 予定合計件数:{ $spacing_7 }           { $count }

journal.cli.sol.speakers.backfill.total.segments.scanned = スキャンした区間の合計:{ $spacing_4 }    { $count }

journal.cli.sol.speakers.bootstrap.bootstrapping.voiceprints.from.single.speaker = 単一話者の区間から声紋をブートストラップしています…

journal.cli.sol.speakers.bootstrap.stats.embeddings.saved = 保存された埋め込みベクトル: { $count }

journal.cli.sol.speakers.bootstrap.stats.embeddings.skipped.duplicate = スキップされた埋め込みベクトル (重複): { $count }

journal.cli.sol.speakers.bootstrap.stats.embeddings.skipped.owner = スキップされた埋め込みベクトル (所有者): { $count }

journal.cli.sol.speakers.bootstrap.stats.entities.created = 作成されたエンティティ: { $count }

journal.cli.sol.speakers.bootstrap.stats.segments.scanned = スキャンされた区間: { $count }

journal.cli.sol.speakers.bootstrap.stats.single.speaker.segments = 単一話者の区間: { $count }

journal.cli.sol.speakers.bootstrap.stats.top.speakers.by.embedding.count = 埋め込みベクトル数が多い上位の話者:

journal.cli.sol.speakers.bootstrap.stats.unique.speakers = 話者 (重複を除く): { $count }

journal.cli.sol.speakers.build.from.tags.guidance = 案内: { $guidance }

journal.cli.sol.speakers.build.from.tags.manual.tags = 手動タグ: { $tags }

journal.cli.sol.speakers.build.from.tags.next.step = 次の手順: { $step }

journal.cli.sol.speakers.build.from.tags.observed = 検出済み: { $observed }

journal.cli.sol.speakers.build.from.tags.owner.centroid.already.confirmed = 所有者のセントロイドはすでに確定済みです。

journal.cli.sol.speakers.build.from.tags.owner.centroid.confirmed.from.manual = 手動タグから所有者のセントロイドを確定しました (principal: { $principal }, cluster_size: { $cluster_size })

journal.cli.sol.speakers.build.from.tags.owner.manual.tags.are.not = 所有者の手動タグはまだ準備できていません。

journal.cli.sol.speakers.build.from.tags.reason = 理由: { $reason }

journal.cli.sol.speakers.build.from.tags.threshold = しきい値: { $threshold }

journal.cli.sol.speakers.confirm.owner.review.error.owner.voice.candidates.must = エラー: 所有者の声の候補はブラウザで確定する必要があります。{ $line_break }{ $review_entry }で確認・確定してください

journal.cli.sol.speakers.correct.line.corrected = 修正しました { $day }/{ $stream_layout }/{ $stream }/{ $segment } #{ $sentence_id }: { $new_speaker }

journal.cli.sol.speakers.day.segments.showing.of.segments.limit = { $quantity ->
   *[other] 区間{ $total }個中{ $shown }個を表示中 (上限{ $limit })
}

journal.cli.sol.speakers.discover.cluster.samples.across.segments = { $quantity ->
   *[other] { $segments_quantity ->
       *[other] { $spacing_2 }グループ{ $cluster }: { $segments }個の区間にわたるサンプル{ $samples }件
    }
}

journal.cli.sol.speakers.discover.found.unknown.speaker.cluster.s = { $quantity ->
   *[other] 不明な話者グループが{ $clusters }件見つかりました:{ $line_break }
}

journal.cli.sol.speakers.discover.no.recurring.unknown.speakers.found = 繰り返し登場する不明な話者は見つかりませんでした。

journal.cli.sol.speakers.discover.sid = { $spacing_4 }- { $day }/{ $stream }/{ $segment } sid={ $sentence_id }: { $text }

journal.cli.sol.speakers.discovery.error.try.again = 再試行

journal.cli.sol.speakers.discovery.warnings.warning = 警告: { $reason_code }: { $message }

journal.cli.sol.speakers.discovery.warnings.warning.count = 警告: { $reason_code }: { $message } count={ $count }

journal.cli.sol.speakers.errors.errors = { $line_break }エラー ({ $count }):

journal.cli.sol.speakers.follow.backfill.backfill.in.progress.status.completed = 未処理分の処理を実行中: status={ $status_kind }, completed={ $completed }/{ $total }, pending={ $pending }

journal.cli.sol.speakers.follow.backfill.backfill.not.completed.status.to = { $line_break }未処理分の処理は完了していません (ステータス: { $status_kind })。{ $line_break }ステータスを確認するには:{ $line_break }{ $spacing_2 }{ $command_1 } { $operation_id }{ $line_break }再開するには:{ $line_break }{ $spacing_2 }{ $command } { $operation_id }{ $line_break }

journal.cli.sol.speakers.follow.repair.start.repair.in.progress.segments.repaired = 修復を実行中。これまでに修復された区間: { $count }

journal.cli.sol.speakers.follow.repair.start.repair.running = 修復を実行中: { $operation_id }

journal.cli.sol.speakers.identify.error.inspect.operations.with.solstone.call = 処理を調べるには: { $command }

journal.cli.sol.speakers.identify.error.inspect.this.operation.with.solstone = この処理を調べるには: { $command } { $operation_id }

journal.cli.sol.speakers.identify.error.retry.with.the.same.request = 同じ{ $option_request_id } { $request_id }で再試行してください。

journal.cli.sol.speakers.identify.name.required.usage = 使い方: { $command } { $syntax }{ $line_break }ヘルプを表示するには'{ $help_command }'を試してください。{ $line_break }{ $box_left } エラー { $box_top }{ $line_break }{ $box_edge } 無効な値: 名前または{ $entity_option }が必要です{ $box_padding }{ $box_edge }{ $line_break }{ $box_bottom }{ $line_break }

journal.cli.sol.speakers.parse.stream.layout.option.error.invalid.value.for.stream = エラー: { $option_stream_layout }の値が無効です

journal.cli.sol.speakers.presence.candidate.meeting.unvoiced.screen.meeting.days.voice.no = { $spacing_2 }{ $name } ({ $entity }): screen={ $first_count }, meeting_days={ $second_count }, voice=no

journal.cli.sol.speakers.presence.candidate.meeting.voiced.screen.meeting.days.voice.yes = { $spacing_2 }{ $name } ({ $entity }): screen={ $first_count }, meeting_days={ $second_count }, voice=yes

journal.cli.sol.speakers.presence.candidate.mention.unvoiced.setting.speakers.voice.no = { $spacing_2 }{ $name } ({ $entity }): setting={ $first_count }, speakers={ $second_count }, voice=no

journal.cli.sol.speakers.presence.candidate.mention.voiced.setting.speakers.voice.yes = { $spacing_2 }{ $name } ({ $entity }): setting={ $first_count }, speakers={ $second_count }, voice=yes

journal.cli.sol.speakers.presence.cluster.statements.segments.conversations = { $quantity ->
   *[other] { $segments_quantity ->
       *[other] { $conversations_quantity ->
           *[other] グループ{ $cluster }: 発言{ $statements }件、区間{ $segments }個、会話{ $conversations }件
        }
    }
}

journal.cli.sol.speakers.presence.cluster.was.not.found.run = グループ{ $cluster_id }が見つかりませんでした。{ $line_break }有効なグループIDを生成するには'{ $command }'を実行してください。{ $line_break }

journal.cli.sol.speakers.presence.co.presence = { $line_break }居合わせたこと:

journal.cli.sol.speakers.presence.evidence.complete = 証拠: すべて揃っています

journal.cli.sol.speakers.presence.evidence.gap.s = { $quantity ->
   *[other] 証拠: 抜け{ $gaps }件
}

journal.cli.sol.speakers.presence.mentions = { $line_break }言及:

journal.cli.sol.speakers.presence.no.candidate.entities.found = 候補となるエンティティは見つかりませんでした。

journal.cli.sol.speakers.propagate.applied.applied.statements.in.segments = { $quantity ->
   *[other] { $segment_count_quantity ->
       *[other] 適用済み: { $segment_count }個の区間の発言{ $statement_count }件
    }
}

journal.cli.sol.speakers.propagate.errors = { $line_break }エラー:

journal.cli.sol.speakers.propagate.nothing.else.would.change = ほかに変更されるものはありません。

journal.cli.sol.speakers.propagate.reverse.with.solstone.call.commit = 元に戻すには次を実行: { $command } { $operation } { $old_speaker } { $new_speaker } { $option_commit }

journal.cli.sol.speakers.propagate.would.change.would.change.statements.in.segments = { $quantity ->
   *[other] { $segment_count_quantity ->
       *[other] 変更予定: { $segment_count }個の区間の発言{ $statement_count }件
    }
}

journal.cli.sol.speakers.rebuild.owner.guidance = 案内: { $step }

journal.cli.sol.speakers.rebuild.owner.next.step = 次の手順: { $next_step }

journal.cli.sol.speakers.rebuild.owner.override.applied.true = 個別設定を適用: true

journal.cli.sol.speakers.rebuild.owner.owner.centroid.rebuild.did.not = 所有者のセントロイドの再構築は書き込まれませんでした。

journal.cli.sol.speakers.rebuild.owner.owner.centroid.rebuilt.principal.cluster = 所有者のセントロイドを再構築しました (principal: { $principal }, cluster_size: { $cluster_size })

journal.cli.sol.speakers.rebuild.owner.owner.centroid.unchanged.evidence.already = 所有者のセントロイドは変更されていません。証拠はすでに一致しています。

journal.cli.sol.speakers.reject.owner.error.version.is.required = エラー: { $option_version }が必要です。

journal.cli.sol.speakers.repair.check.status.advice.to.check.status.solstone.call = { $line_break }ステータスを確認するには:{ $line_break }{ $spacing_2 }{ $command } { $operation_id }{ $line_break }

journal.cli.sol.speakers.repair.dry.run.complete = 完了:{ $spacing_2 }        { $complete }

journal.cli.sol.speakers.repair.dry.run.entities.with.voiceprints.to.remove = { $line_break }声紋を削除するエンティティ: { $entities }

journal.cli.sol.speakers.repair.dry.run.gaps.detected = { $line_break }検出された抜け ({ $gaps }):

journal.cli.sol.speakers.repair.dry.run.mode.dry.run = モード:{ $spacing_6 }  予行

journal.cli.sol.speakers.repair.dry.run.rows = { $quantity ->
   *[other] { $spacing_2 }- { $id } ({ $rows }行)
}

journal.cli.sol.speakers.repair.dry.run.segments.to.repair = { $line_break }修復する区間: { $segments }

journal.cli.sol.speakers.repair.in.progress.status.advice = { $line_break }ジャーナル内で修復がまだ実行中の可能性があります。別の修復を開始しないでください。{ $line_break }ステータスを確認するには:{ $line_break }{ $spacing_2 }{ $command } { $operation_id }{ $line_break }

journal.cli.sol.speakers.repair.refused.run.again = それが修正されたら、もう一度修復を実行してください。

journal.cli.sol.speakers.repair.starting.speaker.contamination.repair = 話者の混入修復を開始しています…

journal.cli.sol.speakers.repair.status.clean = 異常なし:{ $spacing_5 } { $clean }

journal.cli.sol.speakers.repair.status.last.failure = 最後の失敗: { $stage } ({ $code })

journal.cli.sol.speakers.repair.status.left.older.transcript = { $quantity ->
   *[other] そのまま残しました: 話者の回答が以前の文字起こしに属する区間{ $count }個
}

journal.cli.sol.speakers.repair.status.left.recording.unusable = { $quantity ->
   *[other] そのまま残しました: 使用できないファイル、または名前が誰を指すかについての使用できない以前の選択を含む区間{ $count }個
}

journal.cli.sol.speakers.repair.status.left.rerun = もう一度修復を実行してもこれらは変わりません。ジャーナルのログにそれぞれの項目と理由が残っています。

journal.cli.sol.speakers.repair.status.left.samples.unusable = { $quantity ->
   *[other] そのまま残しました: この修復では編集できない声紋ファイル{ $count }個
}

journal.cli.sol.speakers.repair.status.segments.repaired = 修復された区間: { $count }

journal.cli.sol.speakers.repair.status.status = ステータス:{ $spacing_4 }{ $status }

journal.cli.sol.speakers.repair.stopped.advice.to.resume.solstone.call.speakers = { $line_break }再開するには:{ $line_break }{ $spacing_2 }{ $command } { $operation_id }{ $line_break }

journal.cli.sol.speakers.report.only = レポートのみ。保存するには{ $option_commit }を指定してください。{ $line_break }

journal.cli.sol.speakers.resolve.names.ambiguous = { $line_break }あいまい ({ $count }):

journal.cli.sol.speakers.resolve.names.auto.merged = { $line_break }自動統合 ({ $count }):

journal.cli.sol.speakers.resolve.names.entities.with.voiceprints = 声紋のあるエンティティ: { $count }

journal.cli.sol.speakers.resolve.names.high.similarity.pairs = 類似度が高いペア: { $count }

journal.cli.sol.speakers.resolve.names.kept.separate = { $line_break }別々のままにすると選択されたためスキップ ({ $count }):

journal.cli.sol.speakers.resolve.names.merging.name.variants.can.t = 名前の表記ゆれの統合は元に戻せません。{ $option_commit }なしでレポートを確認し、所有者が承認したら、{ $option_commit } { $option_yes }を付けてもう一度実行してください。

journal.cli.sol.speakers.resolve.names.pairs.compared = 比較したペア: { $count }

journal.cli.sol.speakers.resolve.names.resolving.speaker.name.variants = 話者名の表記ゆれを解決しています…

journal.cli.sol.speakers.seed.from.imports.seeding.voiceprints.from.import.segments = インポート区間から声紋の初期データを作成しています…

journal.cli.sol.speakers.seed.from.imports.segments.with.speakers = 話者のある区間: { $count }

journal.cli.sol.speakers.seed.from.imports.speakers.by.embedding.count = 埋め込みベクトル数別の話者:

journal.cli.sol.speakers.seed.from.imports.unmatched.speakers = { $line_break }未一致の話者 ({ $count }):

journal.cli.sol.speakers.sentences.sentences.for = { $day }/{ $stream }/{ $segment }/{ $source }の文:

journal.cli.sol.speakers.tag.owner.owner.sentence.already.tagged = 所有者の文はすでにタグ付け済みです: { $day }/{ $stream_layout }/{ $stream }/{ $segment } #{ $sentence_id }

journal.cli.sol.speakers.tag.owner.tagged.owner.sentence = 所有者の文にタグを付けました: { $day }/{ $stream_layout }/{ $stream }/{ $segment } #{ $sentence_id }

journal.cli.sol.speakers.tag.owner.voice.saved.updating = 声が保存されました。ジャーナルは今、すべての月の過去の会話のラベルを付け直しています。

journal.cli.sol.speakers.tag.owner.voice.saved.waiting = 声が保存されました。過去の会話は1日以内に更新されます。

journal.cli.sol.speakers.tag.owner.voice.unsaved = 声はまだ保存されていません。理由を確認するには{ $command }を実行してください。

journal.cli.sol.speakers.voice.changed = この声は変更されました。`solstone call speakers presence { $cluster_id }`をもう一度実行してください。

journal.cli.sol.speakers.voice.code = 声のコード

journal.cli.sol.speakers.voice.empty = この声で利用できるサンプルはありません。

journal.cli.sol.speakers.voice.required = `solstone call speakers presence { $cluster_id }`を実行してください。その後、`--lines-digest CODE`を付けて、声の名前付けまたは却下をもう一度実行してください。

journal.cli.sol.speakers.wipe.couldn.t.erase.now.it = 今は消去できませんでした。ゴミ箱で待機しています

journal.cli.sol.speakers.wipe.erase.needs.commit = { $option_erase }には{ $option_commit }が必要です

journal.cli.sol.speakers.wipe.erased.erased = 消去済み

journal.cli.sol.speakers.wipe.files.b = { $quantity ->
   *[other] { $label }: { $files }個のファイル ({ $bytes } B)
}

journal.cli.sol.speakers.wipe.in.the.trash = ゴミ箱にあります

journal.cli.sol.speakers.wipe.in.the.trash.erases = ゴミ箱にあります。消去予定日: { $day }

journal.cli.sol.speakers.wipe.total.files.b = { $quantity ->
   *[other] 合計{ $spacing_14 }: { $files }個のファイル ({ $bytes } B)
}

journal.cli.sol.unsupported = 対応していないネイティブの{ $solstone_name }コマンドです。

journal.cli.sol.update.argument.automatic.conflict = { $automatic_flag }と{ $unattended_flag }は{ $json_flag }とのみ組み合わせられます

journal.cli.sol.update.argument.automatic.missing = { $automatic_flag }には{ $automatic_values }が必要です

journal.cli.sol.update.argument.automatic.value = { $automatic_flag }の値は'{ $value }'ではなく{ $automatic_values }です

journal.cli.sol.update.argument.lane.missing = { $lane_flag }には値が必要です

journal.cli.sol.update.argument.lane.utf8 = { $lane_flag }は有効な{ $encoding }である必要があります

journal.cli.sol.update.argument.lane.value = リリースチャンネル'{ $lane }'は無効です。{ $lane_values }を選んでください

journal.cli.sol.update.argument.mode.conflict.v2 = { $check_flag }、{ $hold_flag }、{ $unhold_flag }のうち1つだけを選んでください

journal.cli.sol.update.argument.unknown = 認識できないフラグです: { $flag }

journal.cli.sol.update.argument.utf8 = 引数は有効な{ $encoding }である必要があります

journal.cli.sol.update.argument.version.conflict = { $version_flag }は{ $check_flag }、{ $hold_flag }、{ $unhold_flag }と組み合わせられません

journal.cli.sol.update.argument.version.format = バージョン形式'{ $version }'は無効です。{ $version_format }または{ $revision_format }である必要があります

journal.cli.sol.update.argument.version.missing = { $version_flag }には値が必要です

journal.cli.sol.update.argument.version.numeric = バージョン形式'{ $version }'は無効です。各要素は数値である必要があります

journal.cli.sol.update.argument.version.revision = '{ $version }'のプラットフォームリビジョンが無効です。リビジョンは数字である必要があります

journal.cli.sol.update.argument.version.utf8 = { $version_flag }は有効な{ $encoding }である必要があります

journal.cli.sol.update.argument.yes.conflict = { $yes_flag }は{ $check_flag }、{ $hold_flag }、{ $unhold_flag }と組み合わせられません

journal.cli.sol.update.automatic.choice = 選択を保存できませんでした。

journal.cli.sol.update.automatic.home = データディレクトリが見つかりませんでした。

journal.cli.sol.update.automatic.ineligible = このインストールは自動アップデートできません。自動アップデートは{ $install_url }からインストールした環境で動作します。

journal.cli.sol.update.automatic.ineligible.generic = このインストールは自動アップデートできません。

journal.cli.sol.update.automatic.linux = { $automatic_command }はlinuxで動作します。

journal.cli.sol.update.automatic.mixed = { $brand }の一部だけをシステムパッケージとしてインストールした場合、自動更新は利用できません。更新するには { $update_command } を実行してください。

journal.cli.sol.update.automatic.off = 自動アップデートはオフです。アップデートするには{ $update_command }を実行してください。

journal.cli.sol.update.automatic.on = 自動アップデートはオンです。ジャーナルが自動で再起動することはありません。新しいバージョンは、次に再起動したときに起動します。

journal.cli.sol.update.automatic.package.add = パッケージからインストールされています。システムのアップデーターでアップデートを受け取るには、{ $brand }のリポジトリを追加してください: { $package_url }

journal.cli.sol.update.automatic.prefix = インストールディレクトリの名前はサービスファイルに使用できません。

journal.cli.sol.update.automatic.run = { $result ->
    [up-to-date] 自動アップデート: 最新の状態です
    [installed] 自動アップデート: 新しいバージョンをインストールしました
    [off] 自動アップデート: 自動アップデートはオフです
    [paused] 自動アップデート: 2回失敗したため停止しました
    [held] 自動アップデート: アップデートは保留中です
    [hold-unknown] 自動アップデート: アップデートの保留状態を読み取れません
    [offline] 自動アップデート: アップデートサービスに接続できませんでした
    [metered] 自動アップデート: 従量制課金接続ではない接続を待っています
    [waiting-for-signed-installer] 自動アップデート: 次のリリースを待っています
    [busy] 自動アップデート: 別のアップデートが実行中でした
    [not-eligible] 自動アップデート: このインストールは自動アップデートできません
   *[failed] 自動アップデート: アップデートに失敗しました ({ $code })
}

journal.cli.sol.update.automatic.session = 毎日のアップデート確認をセットアップできませんでした。アカウントのsystemdセッションが実行されていない可能性があります。

journal.cli.sol.update.automatic.status = { $choice ->
    [on] 自動アップデート: オン
    [off] 自動アップデート: オフ
    [unasked] 自動アップデート: オンになっていません
   *[paused] 自動アップデート: 2回失敗したため停止しました
}

journal.cli.sol.update.automatic.status.checked = { $choice ->
    [on] 自動アップデート: オン · 最終確認: { $date }
    [off] 自動アップデート: オフ · 最終確認: { $date }
    [unasked] 自動アップデート: オンになっていません · 最終確認: { $date }
   *[paused] 自動アップデート: 2回失敗したため停止しました · 最終確認: { $date }
}

journal.cli.sol.update.automatic.status.off.result = { $result ->
    [up-to-date] 自動アップデート: オフ · 最新の状態です
    [installed] 自動アップデート: オフ · 新しいバージョンをインストールしました
    [off] 自動アップデート: オフ · 自動アップデートはオフです
    [paused] 自動アップデート: オフ · 2回失敗したため停止しました
    [held] 自動アップデート: オフ · アップデートは保留中です
    [hold-unknown] 自動アップデート: オフ · アップデートの保留状態を読み取れません
    [offline] 自動アップデート: オフ · アップデートサービスに接続できませんでした
    [metered] 自動アップデート: オフ · 従量制課金接続ではない接続を待っています
    [waiting-for-signed-installer] 自動アップデート: オフ · 次のリリースを待っています
    [busy] 自動アップデート: オフ · 別のアップデートが実行中でした
    [not-eligible] 自動アップデート: オフ · このインストールは自動アップデートできません
   *[failed] 自動アップデート: オフ · アップデートに失敗しました ({ $code })
}

journal.cli.sol.update.automatic.status.off.result.checked = { $result ->
    [up-to-date] 自動アップデート: オフ · 最終確認: { $date } · 最新の状態です
    [installed] 自動アップデート: オフ · 最終確認: { $date } · 新しいバージョンをインストールしました
    [off] 自動アップデート: オフ · 最終確認: { $date } · 自動アップデートはオフです
    [paused] 自動アップデート: オフ · 最終確認: { $date } · 2回失敗したため停止しました
    [held] 自動アップデート: オフ · 最終確認: { $date } · アップデートは保留中です
    [hold-unknown] 自動アップデート: オフ · 最終確認: { $date } · アップデートの保留状態を読み取れません
    [offline] 自動アップデート: オフ · 最終確認: { $date } · アップデートサービスに接続できませんでした
    [metered] 自動アップデート: オフ · 最終確認: { $date } · 従量制課金接続ではない接続を待っています
    [waiting-for-signed-installer] 自動アップデート: オフ · 最終確認: { $date } · 次のリリースを待っています
    [busy] 自動アップデート: オフ · 最終確認: { $date } · 別のアップデートが実行中でした
    [not-eligible] 自動アップデート: オフ · 最終確認: { $date } · このインストールは自動アップデートできません
   *[failed] 自動アップデート: オフ · 最終確認: { $date } · アップデートに失敗しました ({ $code })
}

journal.cli.sol.update.automatic.status.on.result = { $result ->
    [up-to-date] 自動アップデート: オン · 最新の状態です
    [installed] 自動アップデート: オン · 新しいバージョンをインストールしました
    [off] 自動アップデート: オン · 自動アップデートはオフです
    [paused] 自動アップデート: オン · 2回失敗したため停止しました
    [held] 自動アップデート: オン · アップデートは保留中です
    [hold-unknown] 自動アップデート: オン · アップデートの保留状態を読み取れません
    [offline] 自動アップデート: オン · アップデートサービスに接続できませんでした
    [metered] 自動アップデート: オン · 従量制課金接続ではない接続を待っています
    [waiting-for-signed-installer] 自動アップデート: オン · 次のリリースを待っています
    [busy] 自動アップデート: オン · 別のアップデートが実行中でした
    [not-eligible] 自動アップデート: オン · このインストールは自動アップデートできません
   *[failed] 自動アップデート: オン · アップデートに失敗しました ({ $code })
}

journal.cli.sol.update.automatic.status.on.result.checked = { $result ->
    [up-to-date] 自動アップデート: オン · 最終確認: { $date } · 最新の状態です
    [installed] 自動アップデート: オン · 最終確認: { $date } · 新しいバージョンをインストールしました
    [off] 自動アップデート: オン · 最終確認: { $date } · 自動アップデートはオフです
    [paused] 自動アップデート: オン · 最終確認: { $date } · 2回失敗したため停止しました
    [held] 自動アップデート: オン · 最終確認: { $date } · アップデートは保留中です
    [hold-unknown] 自動アップデート: オン · 最終確認: { $date } · アップデートの保留状態を読み取れません
    [offline] 自動アップデート: オン · 最終確認: { $date } · アップデートサービスに接続できませんでした
    [metered] 自動アップデート: オン · 最終確認: { $date } · 従量制課金接続ではない接続を待っています
    [waiting-for-signed-installer] 自動アップデート: オン · 最終確認: { $date } · 次のリリースを待っています
    [busy] 自動アップデート: オン · 最終確認: { $date } · 別のアップデートが実行中でした
    [not-eligible] 自動アップデート: オン · 最終確認: { $date } · このインストールは自動アップデートできません
   *[failed] 自動アップデート: オン · 最終確認: { $date } · アップデートに失敗しました ({ $code })
}

journal.cli.sol.update.automatic.status.paused.result = { $result ->
    [up-to-date] 自動アップデート: 2回失敗したため停止しました · 最新の状態です
    [installed] 自動アップデート: 2回失敗したため停止しました · 新しいバージョンをインストールしました
    [off] 自動アップデート: 2回失敗したため停止しました · 自動アップデートはオフです
    [paused] 自動アップデート: 2回失敗したため停止しました · 2回失敗したため停止しました
    [held] 自動アップデート: 2回失敗したため停止しました · アップデートは保留中です
    [hold-unknown] 自動アップデート: 2回失敗したため停止しました · アップデートの保留状態を読み取れません
    [offline] 自動アップデート: 2回失敗したため停止しました · アップデートサービスに接続できませんでした
    [metered] 自動アップデート: 2回失敗したため停止しました · 従量制課金接続ではない接続を待っています
    [waiting-for-signed-installer] 自動アップデート: 2回失敗したため停止しました · 次のリリースを待っています
    [busy] 自動アップデート: 2回失敗したため停止しました · 別のアップデートが実行中でした
    [not-eligible] 自動アップデート: 2回失敗したため停止しました · このインストールは自動アップデートできません
   *[failed] 自動アップデート: 2回失敗したため停止しました · アップデートに失敗しました ({ $code })
}

journal.cli.sol.update.automatic.status.paused.result.checked = { $result ->
    [up-to-date] 自動アップデート: 2回失敗したため停止しました · 最終確認: { $date } · 最新の状態です
    [installed] 自動アップデート: 2回失敗したため停止しました · 最終確認: { $date } · 新しいバージョンをインストールしました
    [off] 自動アップデート: 2回失敗したため停止しました · 最終確認: { $date } · 自動アップデートはオフです
    [paused] 自動アップデート: 2回失敗したため停止しました · 最終確認: { $date } · 2回失敗したため停止しました
    [held] 自動アップデート: 2回失敗したため停止しました · 最終確認: { $date } · アップデートは保留中です
    [hold-unknown] 自動アップデート: 2回失敗したため停止しました · 最終確認: { $date } · アップデートの保留状態を読み取れません
    [offline] 自動アップデート: 2回失敗したため停止しました · 最終確認: { $date } · アップデートサービスに接続できませんでした
    [metered] 自動アップデート: 2回失敗したため停止しました · 最終確認: { $date } · 従量制課金接続ではない接続を待っています
    [waiting-for-signed-installer] 自動アップデート: 2回失敗したため停止しました · 最終確認: { $date } · 次のリリースを待っています
    [busy] 自動アップデート: 2回失敗したため停止しました · 最終確認: { $date } · 別のアップデートが実行中でした
    [not-eligible] 自動アップデート: 2回失敗したため停止しました · 最終確認: { $date } · このインストールは自動アップデートできません
   *[failed] 自動アップデート: 2回失敗したため停止しました · 最終確認: { $date } · アップデートに失敗しました ({ $code })
}

journal.cli.sol.update.automatic.status.unasked.result = { $result ->
    [up-to-date] 自動アップデート: オンになっていません · 最新の状態です
    [installed] 自動アップデート: オンになっていません · 新しいバージョンをインストールしました
    [off] 自動アップデート: オンになっていません · 自動アップデートはオフです
    [paused] 自動アップデート: オンになっていません · 2回失敗したため停止しました
    [held] 自動アップデート: オンになっていません · アップデートは保留中です
    [hold-unknown] 自動アップデート: オンになっていません · アップデートの保留状態を読み取れません
    [offline] 自動アップデート: オンになっていません · アップデートサービスに接続できませんでした
    [metered] 自動アップデート: オンになっていません · 従量制課金接続ではない接続を待っています
    [waiting-for-signed-installer] 自動アップデート: オンになっていません · 次のリリースを待っています
    [busy] 自動アップデート: オンになっていません · 別のアップデートが実行中でした
    [not-eligible] 自動アップデート: オンになっていません · このインストールは自動アップデートできません
   *[failed] 自動アップデート: オンになっていません · アップデートに失敗しました ({ $code })
}

journal.cli.sol.update.automatic.status.unasked.result.checked = { $result ->
    [up-to-date] 自動アップデート: オンになっていません · 最終確認: { $date } · 最新の状態です
    [installed] 自動アップデート: オンになっていません · 最終確認: { $date } · 新しいバージョンをインストールしました
    [off] 自動アップデート: オンになっていません · 最終確認: { $date } · 自動アップデートはオフです
    [paused] 自動アップデート: オンになっていません · 最終確認: { $date } · 2回失敗したため停止しました
    [held] 自動アップデート: オンになっていません · 最終確認: { $date } · アップデートは保留中です
    [hold-unknown] 自動アップデート: オンになっていません · 最終確認: { $date } · アップデートの保留状態を読み取れません
    [offline] 自動アップデート: オンになっていません · 最終確認: { $date } · アップデートサービスに接続できませんでした
    [metered] 自動アップデート: オンになっていません · 最終確認: { $date } · 従量制課金接続ではない接続を待っています
    [waiting-for-signed-installer] 自動アップデート: オンになっていません · 最終確認: { $date } · 次のリリースを待っています
    [busy] 自動アップデート: オンになっていません · 最終確認: { $date } · 別のアップデートが実行中でした
    [not-eligible] 自動アップデート: オンになっていません · 最終確認: { $date } · このインストールは自動アップデートできません
   *[failed] 自動アップデート: オンになっていません · 最終確認: { $date } · アップデートに失敗しました ({ $code })
}

journal.cli.sol.update.catalogue.download = リリースカタログを取得できませんでした。

journal.cli.sol.update.catalogue.key = このビルドのリリースキーを読み取れません。

journal.cli.sol.update.catalogue.lane = 不明なリリースチャンネルです: { $lane }

journal.cli.sol.update.catalogue.latest = 最新リリースマーカーの形式が正しくありません。

journal.cli.sol.update.catalogue.pin = リリースカタログが別のリリースキーを指しています。

journal.cli.sol.update.catalogue.release = リリースカタログが指定されたリリースと一致しません。

journal.cli.sol.update.catalogue.schema.bad.catalogue.revision = リリースカタログが無効です: カタログリビジョンが不正です。

journal.cli.sol.update.catalogue.schema.bad.desktop.version = リリースカタログが無効です: デスクトップバージョンが不正です。

journal.cli.sol.update.catalogue.schema.bad.installer = リリースカタログが無効です: インストーラーが不正です。

journal.cli.sol.update.catalogue.schema.bad.version = リリースカタログが無効です: バージョンが不正です。

journal.cli.sol.update.catalogue.schema.installer.in.an.unsupported.schema = リリースカタログが無効です: 対応していないスキーマ内のインストーラーです。

journal.cli.sol.update.catalogue.schema.key.id = リリースカタログが無効です: キーID。

journal.cli.sol.update.catalogue.schema.no.journal.version = リリースカタログが無効です: ジャーナルのバージョンがありません。

journal.cli.sol.update.catalogue.schema.no.version = リリースカタログが無効です: バージョンがありません。

journal.cli.sol.update.catalogue.schema.not.json = リリースカタログが無効です: JSONではありません。

journal.cli.sol.update.catalogue.schema.unsupported.protocol = リリースカタログが無効です: 対応していないプロトコルです。

journal.cli.sol.update.catalogue.schema.unsupported.schema = リリースカタログが無効です: 対応していないスキーマです。

journal.cli.sol.update.catalogue.signature = リリースカタログの署名の検証に通りませんでした。

journal.cli.sol.update.catalogue.version = 指定されたプラットフォームバージョンが無効です。

journal.cli.sol.update.help.v2 = usage: { $syntax }{ $line_break }{ $line_break }インストール済みの{ $brand }ジャーナルとアプリをアップデートします。{ $line_break }{ $line_break }オプション:{ $line_break }{ $indent_2 }{ $check_option }{ $gap_6 }何も変更せずにアップデートがあるか確認する{ $line_break }{ $indent_2 }{ $json_option }{ $gap_7 }出力をJSON形式にする{ $line_break }{ $indent_2 }{ $lane_option }{ $gap_7 }追従するリリースチャンネル ({ $lane_values }){ $line_break }{ $indent_2 }{ $version_option }{ $gap_4 }インストールする特定のバージョン{ $line_break }{ $indent_2 }{ $hold_option }{ $gap_7 }以降のアップデートをインストールしないよう保留する{ $line_break }{ $indent_2 }{ $unhold_option }{ $gap_5 }アップデートの保留を解除する{ $line_break }{ $indent_2 }{ $yes_option }{ $gap_8 }無人アップデートの確認を承諾する{ $line_break }{ $indent_2 }{ $automatic_option }{ $gap_2 }{ $automatic_values }: ジャーナルを1日1回自動アップデートするかどうか{ $line_break }{ $indent_2 }{ $help_option }{ $gap_7 }このヘルプメッセージを表示する

journal.cli.sol.update.receipt.claimed.twice = コンポーネント{ $component }がディレクトリ形式とパッケージの両方の控えに記載されています

journal.cli.sol.update.receipt.duplicate.roles = ジャーナルとCLIの両方のコンポーネントが記載されています

journal.cli.sol.update.receipt.incomplete = インストールの控えが不完全か対応していません。復旧するには元のインストーラーを使ってください。

journal.cli.sol.update.receipt.key.duplicate = 重複するキー: { $key }

journal.cli.sol.update.receipt.key.outside = セクション外のキーです

journal.cli.sol.update.receipt.line.invalid = 形式が正しくない行です: { $line }

journal.cli.sol.update.receipt.line.pair = key=value形式ではありません

journal.cli.sol.update.receipt.native.file = ネイティブの{ $receipt_file }が通常のファイルではありません

journal.cli.sol.update.receipt.native.malformed = ネイティブの{ $receipt_file }の形式が正しくありません: { $detail }

journal.cli.sol.update.receipt.native.route = ネイティブの控えの経路はtreeである必要があります

journal.cli.sol.update.receipt.native.schema = ネイティブの控えの{ $schema_field }は1である必要があります

journal.cli.sol.update.receipt.native.version = インストール済みのバージョンが控えの{ $journal_field }と一致しません

journal.cli.sol.update.receipt.package.file = パッケージの{ $config_file }が通常のファイルではありません

journal.cli.sol.update.receipt.package.malformed = パッケージの{ $config_file }の形式が正しくありません: { $detail }

journal.cli.sol.update.receipt.section.duplicate = 重複するセクション [{ $section }]

journal.cli.sol.update.receipt.section.key.duplicate = セクション [{ $section }] 内の重複するキー: { $key }

journal.cli.sol.update.receipt.section.unclosed = 閉じられていないセクションヘッダーです

journal.cli.sol.update.receipt.section.unknown = { $config_file }内の認識できないセクションです: { $section }

journal.cli.sol.update.receipt.unrecorded = このジャーナルは{ $brand }インストーラーを使わずにパッケージからインストールされたため、{ $update_command }ではまだアップデートできません。{ $install_command }を1回実行してください。署名付きリリースとインストール済みファイルを照合し、その後は{ $update_command }でアップデートできます。

journal.cli.sol.update.receipt.user.file = ユーザー単位の{ $config_file }が通常のファイルではありません

journal.cli.sol.update.receipt.user.malformed = ユーザー単位の{ $config_file }の形式が正しくありません: { $detail }

journal.cli.sol.update.report.available = アップデートがあります。

journal.cli.sol.update.report.available.package.add = アップデートがあります。パッケージからインストールされています。システムのアップデーターでアップデートを受け取るには、{ $brand }のリポジトリを追加してください: { $package_url }

journal.cli.sol.update.report.available.package.configured = アップデートがあります。パッケージからインストールされています。アップデートはシステムのアップデーター経由で届きます。

journal.cli.sol.update.report.catalogue.invalid = 選択されたリリースのメタデータが無効です。

journal.cli.sol.update.report.checkout = このコピーはGitのチェックアウトです。アップデートするにはリリース版のジャーナルをインストールしてください。

journal.cli.sol.update.report.current = ジャーナルは最新の状態です。

journal.cli.sol.update.report.current.package.add = ジャーナルは最新の状態です。パッケージからインストールされています。システムのアップデーターでアップデートを受け取るには、{ $brand }のリポジトリを追加してください: { $package_url }

journal.cli.sol.update.report.current.package.configured = ジャーナルは最新の状態です。パッケージからインストールされています。アップデートはシステムのアップデーター経由で届きます。

journal.cli.sol.update.report.held = アップデートは保留中です。解除するには{ $unhold_command }を実行してください。

journal.cli.sol.update.report.hold.changed = アップデートの保留状態を読み取れません。何も変更されませんでした。

journal.cli.sol.update.report.hold.off = アップデートの保留を解除しました。

journal.cli.sol.update.report.hold.on = アップデートは保留中です。

journal.cli.sol.update.report.hold.save = アップデートの保留状態を保存できませんでした。データディレクトリの権限を確認してください。

journal.cli.sol.update.report.hold.unreadable = アップデートの保留状態を読み取れません。

journal.cli.sol.update.report.install.directory = インストールディレクトリを特定できませんでした。

journal.cli.sol.update.report.installer.arguments = インストーラーの引数が無効です。

journal.cli.sol.update.report.installer.failed = インストールできませんでした。復旧するには元のインストーラーを使ってください。

journal.cli.sol.update.report.installer.fetch = インストーラーを取得できませんでした。

journal.cli.sol.update.report.installer.run = インストーラーを実行できませんでした。

journal.cli.sol.update.report.installer.tookover = ジャーナルをアップデートしました。今後は現在の場所から{ $brand }インストーラーでアップデートされます。

journal.cli.sol.update.report.installer.updated = ジャーナルをアップデートしました。

journal.cli.sol.update.report.linux = { $update_command }はlinuxで利用できます。

journal.cli.sol.update.report.mode = このモードはアップデートではありません。

journal.cli.sol.update.report.owner.unknown = この{ $brand }のコピーがどのようにインストールされたか特定できませんでした。アップデートにはインストールに使ったインストーラーを使ってください。

journal.cli.sol.update.report.unknown = アップデートのステータスは不明です。

journal.cli.sol.update.summary.failure = { $code }: { $message }

journal.cli.sol.update.summary.hold.held = 保留: 保留中

journal.cli.sol.update.summary.hold.unheld = 保留: なし

journal.cli.sol.update.summary.hold.unknown = 保留: 不明

journal.cli.sol.update.summary.journal = ジャーナル: { $value }

journal.cli.sol.update.summary.lane = オプション: { $value }

journal.cli.sol.update.summary.platform = プラットフォーム: { $value }

journal.cli.sol.update.summary.route = 経路: { $value }

journal.cli.sol.update.summary.target = 利用可能: { $available } (ジャーナル{ $journal })

journal.cli.sol.usage = 使い方: { $syntax }

journal.cli.top.crashed.attempts = { $name } (試行: { $attempts })

journal.cli.top.crashed.crashed = { $name } (予期せず終了、試行: { $attempts })

journal.cli.top.crashed.heading.attention = 確認が必要なサービス:

journal.cli.top.crashed.heading.crashed = 予期せず終了:

journal.cli.top.crashed.retrying = { $name } (再試行中、試行: { $attempts })

journal.cli.top.error.apply = ターミナル設定の適用に失敗しました: { $detail }

journal.cli.top.error.journal.config = ジャーナルの構成: { $detail }

journal.cli.top.error.screen = ターミナル画面の開始に失敗しました: { $detail }

journal.cli.top.error.stdin.not.tty = stdinがターミナルではありません

journal.cli.top.error.stdout.not.tty = stdoutがターミナルではありません

journal.cli.top.error.terminal = ターミナルのエラー: { $detail }

journal.cli.top.error.transport = 通信のエラー: { $detail }

journal.cli.top.error.width = ターミナル幅の取得に失敗しました: { $detail }

journal.cli.top.error.width.unavailable = ターミナル幅は利用できません

journal.cli.top.footer.empty = q: 終了

journal.cli.top.footer.multi = ↑/↓: 移動  q: 終了

journal.cli.top.header.last.log = 最終ログ

journal.cli.top.header.mb = MB

journal.cli.top.header.percent = %

journal.cli.top.header.pid = PID

journal.cli.top.header.runtime = 実行時間

journal.cli.top.header.service = サービス

journal.cli.top.header.task = タスク

journal.cli.top.header.uptime = 稼働時間

journal.cli.top.malformed.events = 形式が正しくないイベント: { $count } ({ $reason })

journal.cli.top.observe.describe = 説明生成

journal.cli.top.observe.idle = [待機中]

journal.cli.top.observe.idle.locked = [待機中] ロック中

journal.cli.top.observe.live.badge = [ライブ]

journal.cli.top.observe.recent = 最近: { $segments }

journal.cli.top.observe.screencast = 画面収録 { $elapsed }

journal.cli.top.observe.tmux.badge = [TMUX]

journal.cli.top.observe.tmux.captures = { $quantity ->
   *[other] { $count }枚
}

journal.cli.top.observe.transcribe = 文字起こし

journal.cli.top.observe.voice = 声 { $hits }

journal.cli.top.queued = 順番待ち: { $commands }

journal.cli.top.reconnecting = (再接続中)

journal.cli.top.section.observe = 受け取り

journal.cli.top.section.think = 思考

journal.cli.top.section.thinking.health = 思考の状態

journal.cli.top.task.status.failed = 失敗

journal.cli.top.task.status.gone = 終了済み

journal.cli.top.task.status.ok = OK

journal.cli.top.think.agents = { $total_quantity ->
   *[other] { $completed }/{ $total }回
}

journal.cli.top.think.last.failed = { $failed }件失敗

journal.cli.top.think.last.prefix = 前回: { $success }件OK

journal.cli.top.think.segments = 区間 { $completed }/{ $total }

journal.cli.top.thinking.checking = (確認中)

journal.cli.top.thinking.unavailable = (状態を確認できません)

journal.cli.top.title = solstoneアクティビティマネージャー

journal.cli.top.unknown = 不明

journal.cli.top.waiting.services = (サービスを待っています)

journal.cli.top.waiting.status = (状態を待っています)

journal.cli.top.waiting.think = (思考を待っています)

journal.cli.backup.offload.restore.storage.elsewhere.days = { $days_quantity ->
   *[other] ジャーナルは{ $days }日分の録音や画面収録の一部を、以前のストレージにバックアップしました。そのストレージは残しておいてください。保存先をそのストレージに戻せる場合は、そこからの復元を試せます。
}

journal.cli.backup.offload.restore.storage.unknown.days = { $days_quantity ->
   *[other] { $days }日分の録音や画面収録の一部がどのバックアップにあるか、ジャーナルが判別できません。わかるまで、以前のバックアップのストレージはすべて残しておいてください。
}

journal.cli.sol.import.host.guidance.v2 = `{ $auto } { $guidance }`には対応していません。代わりに`{ $timestamp }`を使ってください。

journal.cli.sol.journal.retention.older = 実行中のジャーナルはこのコマンドより古いバージョンのため、何も変更されませんでした。ジャーナルが動作しているコンピューターでジャーナルを再起動してから、もう一度お試しください。もう一度これが表示された場合は、そのコンピューターのバージョンも古いため、そこで{ $brand }をアップデートし、ジャーナルをもう一度再起動してください。

journal.cli.sol.skills.setup.warning.fix = { $brand }のものをそこに置く場合は、{ $paths }を別の場所に移動してから、{ $command }を実行してください

journal.cli.sol.skills.setup.warning.message = { $paths }にすでにあったものを残しました

journal.cli.sol.skills.status.conflict = { $agent } { $skill } 競合

journal.cli.sol.skills.status.outdated = { $agent } { $skill } 古くなっています

journal.cli.sol.skills.warning.conflict = 警告 { $agent } { $skill } -> { $path } (既存のリンクは保たれています。代わりに{ $brand }のものを使う場合は、{ $path }を別の場所に移動してから、{ $command }を実行してください)

journal.cli.sol.skills.warning.uninstall.conflict = 警告 { $agent } { $skill } -> { $path } (別の場所を指しています。そのまま残しました)

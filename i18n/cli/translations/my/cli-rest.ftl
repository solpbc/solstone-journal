journal.cli.backfill.day.missing = ရက် { $day } ကို ဂျာနယ်ထဲတွင် မတွေ့ပါ

journal.cli.backfill.days = ရက်စဉ်မှတ်တမ်းရှိ ရက်များကို စာရင်းမပြနိုင်ပါ: { $error }

journal.cli.backfill.flags.conflict = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $command }: အမှား: { $flag } ကို { $previous } နှင့် တွဲမသုံးရပါ

journal.cli.backfill.flags.missing = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $command }: အမှား: { $day_flag } အတွက် တန်ဖိုးတစ်ခု လိုသည်

journal.cli.backfill.flags.unknown = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $command }: အမှား: မသိသော ပေးသွင်းတန်ဖိုးများ: { $argument }

journal.cli.backfill.help = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $line_break }ခေါင်းစီးသာရှိပြီး ရပ်နေသည့် စက်တွင်း{ $line_break }{ $handlers } ရလဒ်များတွင် အလွတ် စီမံလုပ်ဆောင်မှု အချက်အလက်များ ဖြည့်ပါ{ $line_break }{ $line_break }ရွေးချယ်စရာများ:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_5 }ဤအကူအညီကို ပြပြီး ထွက်ပါ{ $line_break }{ $indent_2 }{ $day_option }{ $gap_6 }{ $date_format } ပုံစံဖြင့် ရက်ပေးပါ၊ မပေးလျှင် ရက်အားလုံးကို သုံးမည်{ $line_break }{ $indent_2 }{ $commit_option }{ $gap_7 }သတ်မှတ်ချက်ကိုက်သော { $jsonl_format } ခေါင်းစီးများကို အလွတ် စီမံလုပ်ဆောင်မှု အချက်အလက်ဖြင့် ပြန်ရေးပါ{ $line_break }{ $indent_2 }{ $dry_run_option }{ $gap_6 }ပြောင်းလဲချက် မရေးဘဲ ကိုက်ညီသည့် ရလဒ်များကို အကြိုကြည့်ပါ{ $line_break }{ $indent_2 }{ $verbose_option }{ $gap_2 }အသေးစိတ် ရလဒ်ပြပါ{ $line_break }{ $indent_2 }{ $debug_option }{ $gap_4 }အမှားရှာရန် မှတ်တမ်းဖွင့်ပါ

journal.cli.backfill.identity.ambiguous = အမည်ပေးထားသည့် ဆက်တိုက်ဝင်လာသည့် ဒေတာ ဖိုင်လမ်းညွှန် "{ $default_stream }" ကို အချက်အလက် ID အဖြစ် ရေး၍မရပါ: { $path }

journal.cli.backfill.identity.duplicate = ဆက်တိုက်ဝင်လာသည့် ဒေတာ { $stream } ၏ ကီး { $key } ကို အပိုင်းတစ်ခုထက်ပို၍ သုံးထားသည်

journal.cli.backfill.identity.encoding = အပိုင်း၏ ဖိုင်လမ်းကြောင်းကို { $encoding } ဖြင့် ဖော်ပြ၍မရပါ: { $path }

journal.cli.backfill.invalid.day = ရက်ကို { $date_format } ပုံစံဖြင့် ပေးပါ

journal.cli.backfill.marker = { $path } တွင် တံဆိပ်ခတ်ပြီး၊ သို့သော် ရက် { $day } ကို မွမ်းမံပြီးဟု မမှတ်နိုင်ပါ: { $error }

journal.cli.backfill.segment.directory = အပိုင်း ဖိုင်လမ်းညွှန် { $path } ကို စာရင်းမပြနိုင်ပါ: { $error }

journal.cli.backfill.segments = ရက် { $day } အတွက် အပိုင်းများကို စာရင်းမပြနိုင်ပါ: { $error }

journal.cli.backfill.stamp.changed = { $path } တွင် တံဆိပ်မခတ်နိုင်ပါ: အမျိုးအစားခွဲပြီးနောက် ဖိုင် ပြောင်းသွားသည်

journal.cli.backfill.stamp.read = { $path } တွင် တံဆိပ်မခတ်နိုင်ပါ: ဖိုင်ကို ပြန်ဖတ်၍မရပါ: { $error }

journal.cli.backfill.stamp.write = { $path } တွင် တံဆိပ်မခတ်နိုင်ပါ: မရေးနိုင်ပါ: { $error }

journal.cli.backfill.stream.directory = ဆက်တိုက်ဝင်လာသည့် ဒေတာ ဖိုင်လမ်းညွှန် { $path } ကို စာရင်းမပြနိုင်ပါ: ဖိုင်လမ်းညွှန် မဟုတ်ပါ

journal.cli.backfill.stream.encoding = အပိုင်း၏ ဆက်တိုက်ဝင်လာသည့် ဒေတာကို { $encoding } ဖြင့် ဖော်ပြ၍မရပါ: { $path }

journal.cli.brain.arguments.invalid = { $command }: အမှား: ပေးသွင်းတန်ဖိုးများ မမှန်ပါ

journal.cli.brain.busy = စဉ်းစားမှု အလုပ်ရှိနေသည်: စစ်ဆေးမှုတစ်ခု လုပ်နေသည်

journal.cli.brain.check.config = စဉ်းစားမှု စစ်ဆေးချက် မအောင်မြင်ပါ: ဂျာနယ် သတ်မှတ်ချက် မဖတ်နိုင်ပါ: { $detail }

journal.cli.brain.check.failure = စဉ်းစားမှု စစ်ဆေးချက် မအောင်မြင်ပါ: { $detail }

journal.cli.brain.check.fingerprint.options = လက်ရှိလက်ဗွေကို မျှော်လင့်ခြင်းနှင့် မရှိဟု မျှော်လင့်ခြင်းကို တွဲသုံး၍မရပါ

journal.cli.brain.check.key.missing = ဝန်ဆောင်မှုပေးသူက ကီးတစ်ခု လိုသည်။ ရလဒ် သိမ်းပြီးကြောင်း ဂျာနယ်က အတည်မပြုနိုင်ပါ။

journal.cli.brain.check.key.rejected = ဝန်ဆောင်မှုပေးသူက ဤကီးကို လက်မခံပါ။ ရလဒ် သိမ်းပြီးကြောင်း ဂျာနယ်က အတည်မပြုနိုင်ပါ။

journal.cli.brain.check.open.directory = { $path } ဖိုင်လမ်းညွှန်အောက်ရှိ ထည့်သွင်းချက်ကို ဖွင့်၍မရပါ: { $reason }

journal.cli.brain.check.random = လုံခြုံသော ကျပန်းဘိုက်များ ထုတ်၍မရပါ

journal.cli.brain.heading.blocked = စဉ်းစားမှု တားဆီးခံရသည်: { $reason }

journal.cli.brain.heading.blocked.component = စဉ်းစားမှု တားဆီးခံရသည်: { $reason } ({ $component })

journal.cli.brain.heading.checking = စဉ်းစားမှုကို စစ်ဆေးနေသည်: { $reason }

journal.cli.brain.heading.checking.component = စဉ်းစားမှုကို စစ်ဆေးနေသည်: { $reason } ({ $component })

journal.cli.brain.heading.other = စဉ်းစားမှု { $state }: { $reason }

journal.cli.brain.heading.other.component = စဉ်းစားမှု { $state }: { $reason } ({ $component })

journal.cli.brain.heading.unhealthy = စဉ်းစားမှု အလုပ်မလုပ်ပါ: { $reason }

journal.cli.brain.heading.unhealthy.component = စဉ်းစားမှု အလုပ်မလုပ်ပါ: { $reason } ({ $component })

journal.cli.brain.heading.unknown = စဉ်းစားမှု အခြေအနေ မသိပါ: { $reason }

journal.cli.brain.heading.unknown.component = စဉ်းစားမှု အခြေအနေ မသိပါ: { $reason } ({ $component })

journal.cli.brain.help.refresh = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $line_break }ရွေးချယ်စရာများ:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_12 }ဤအကူအညီကို ပြပြီး ထွက်ပါ{ $line_break }{ $indent_2 }{ $json_option }{ $gap_16 }ရိုးရိုးစာအစား { $json_format } ဖြင့် ထုတ်ပါ{ $line_break }{ $syntax_continuation_7 }{ $line_break }{ $syntax_continuation_8 }{ $line_break }{ $syntax_continuation_9 }

journal.cli.brain.help.renew = usage: { $syntax }{ $line_break }{ $line_break }ရွေးချယ်စရာများ:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_2 }ဤအကူအညီကို ပြပြီး ထွက်ပါ

journal.cli.brain.help.root = usage: { $syntax }{ $line_break }{ $line_break }လက်ရှိ စဉ်းစားမှု အခြေအနေကြည့်ရန်နှင့် အကန့်အသတ်ဖြင့် ပြန်စစ်ရန် CLI။{ $line_break }{ $line_break }နေရာအလိုက် ပေးသွင်းတန်ဖိုးများ:{ $line_break }{ $syntax_continuation_5 }{ $line_break }    { $status }လက်ရှိ စဉ်းစားမှု အခြေအနေကို ပြပါ{ $line_break }    { $refresh }လက်ရှိ စဉ်းစားမှုကို အကန့်အသတ်ဖြင့် တစ်ကြိမ် စစ်ပါ{ $line_break }{ $line_break }ရွေးချယ်စရာများ:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_10 }ဤအကူအညီကို ပြပြီး ထွက်ပါ

journal.cli.brain.help.status = usage: { $syntax }{ $line_break }{ $line_break }ရွေးချယ်စရာများ:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_2 }ဤအကူအညီကို ပြပြီး ထွက်ပါ{ $line_break }{ $indent_2 }{ $json_option }{ $gap_6 }ရိုးရိုးစာအစား { $json_format } ဖြင့် ထုတ်ပါ

journal.cli.brain.hold.capacity = အထောက်အထား သုံးခွင့် ယာယီဆိုင်းထားနိုင်သည့် ပမာဏကို မရနိုင်ပါ

journal.cli.brain.hold.invalid.provider = အထောက်အထား သုံးခွင့် ယာယီဆိုင်းထားမှု ဝန်ဆောင်မှုပေးသူကို မပံ့ပိုးပါ

journal.cli.brain.hold.root.changed = လက်ခံထားသည့် ဂျာနယ် အမြစ်လမ်းကြောင်း ပြောင်းသွားသည်

journal.cli.brain.hold.superseded = အထောက်အထား အတည်ပြုချက်ကို အသစ်တစ်ခုဖြင့် အစားထိုးထားသည်

journal.cli.brain.hold.unavailable = အထောက်အထား သုံးခွင့် ယာယီဆိုင်းထားမှု အခြေအနေကို မရနိုင်ပါ

journal.cli.brain.ready.byo = စဉ်းစားမှု အဆင်သင့်: ကိုယ်ပိုင် မော်ဒယ်

journal.cli.brain.ready.byo.checked = စဉ်းစားမှု အဆင်သင့်: ကိုယ်ပိုင် မော်ဒယ်၊ လွန်ခဲ့သော { $age } က စစ်ပြီး

journal.cli.brain.ready.byo.model = စဉ်းစားမှု အဆင်သင့်: ကိုယ်ပိုင် မော်ဒယ် { $model }

journal.cli.brain.ready.byo.model.checked = စဉ်းစားမှု အဆင်သင့်: ကိုယ်ပိုင် မော်ဒယ် { $model }၊ လွန်ခဲ့သော { $age } က စစ်ပြီး

journal.cli.brain.ready.local = စဉ်းစားမှု အဆင်သင့်: စက်တွင်း စဉ်းစားမှု

journal.cli.brain.ready.local.checked = စဉ်းစားမှု အဆင်သင့်: စက်တွင်း စဉ်းစားမှု၊ လွန်ခဲ့သော { $age } က စစ်ပြီး

journal.cli.brain.ready.local.model = စဉ်းစားမှု အဆင်သင့်: စက်တွင်း စဉ်းစားမှု { $model }

journal.cli.brain.ready.local.model.checked = စဉ်းစားမှု အဆင်သင့်: စက်တွင်း စဉ်းစားမှု { $model }၊ လွန်ခဲ့သော { $age } က စစ်ပြီး

journal.cli.brain.ready.other = စဉ်းစားမှု အဆင်သင့်: { $lane }

journal.cli.brain.ready.other.checked = စဉ်းစားမှု အဆင်သင့်: { $lane }၊ လွန်ခဲ့သော { $age } က စစ်ပြီး

journal.cli.brain.ready.other.model = စဉ်းစားမှု အဆင်သင့်: { $lane } { $model }

journal.cli.brain.ready.other.model.checked = စဉ်းစားမှု အဆင်သင့်: { $lane } { $model }၊ လွန်ခဲ့သော { $age } က စစ်ပြီး

journal.cli.brain.ready.spp = စဉ်းစားမှု အဆင်သင့်: လျှို့ဝှက် စီမံလုပ်ဆောင်မှု

journal.cli.brain.ready.spp.checked = စဉ်းစားမှု အဆင်သင့်: လျှို့ဝှက် စီမံလုပ်ဆောင်မှု၊ အဆင်သင့်ဖြစ်မှုကို လွန်ခဲ့သည့် { $age } က စစ်ပြီး

journal.cli.brain.ready.spp.model = စဉ်းစားမှု အဆင်သင့်: လျှို့ဝှက် စီမံလုပ်ဆောင်မှု { $model }

journal.cli.brain.ready.spp.model.checked = စဉ်းစားမှု အဆင်သင့်: လျှို့ဝှက် စီမံလုပ်ဆောင်မှု { $model }၊ အဆင်သင့်ဖြစ်မှုကို လွန်ခဲ့သည့် { $age } က စစ်ပြီး

journal.cli.brain.ready.unknown = စဉ်းစားမှု အဆင်သင့်: မသိပါ

journal.cli.brain.ready.unknown.checked = စဉ်းစားမှု အဆင်သင့်: မသိပါ၊ လွန်ခဲ့သော { $age } က စစ်ပြီး

journal.cli.brain.ready.unknown.model = စဉ်းစားမှု အဆင်သင့်: မသိပါ { $model }

journal.cli.brain.ready.unknown.model.checked = စဉ်းစားမှု အဆင်သင့်: မသိပါ { $model }၊ လွန်ခဲ့သော { $age } က စစ်ပြီး

journal.cli.brain.settlement.fingerprint.changed = အတည်ပြုပြီးနောက် ကာကွယ်ထားသည့် လက်ဗွေကီး ပြောင်းသွားသည်

journal.cli.brain.settlement.publication.changed = ထုတ်ပြန်ပြီးနောက် အထောက်အထား စစ်ဆေးချက် ပြောင်းသွားသည်

journal.cli.brain.settlement.root.changed = လက်ခံထားသည့် ဂျာနယ် ဖိုင်လမ်းကြောင်း ပြောင်းသွားသည်

journal.cli.brain.settlement.selection.changed = ပြန်စစ်နေစဉ် ရွေးထားသော အထောက်အထား ပြောင်းသွားသည်

journal.cli.brain.settlement.unconfirmed = အထောက်အထား စစ်ဆေးချက် ထုတ်ပြန်မှုကို အတည်မပြုနိုင်ပါ

journal.cli.brain.settlement.validation.changed = ပြန်စစ်ပြီးနောက် အထောက်အထား စစ်ဆေးချက် ပြောင်းသွားသည်

journal.cli.brain.usage = usage: { $syntax }

journal.cli.brain.validation.checking.aggregate.requires.matching.checking.marker = စစ်ဆေးနေသည့် စုပေါင်းအခြေအနေအတွက် ကိုက်ညီသော အမှတ်အသား လိုသည်

journal.cli.brain.validation.checking.reason.is.not.valid.component.evidence = စစ်ဆေးရသည့် အကြောင်းရင်းကို အစိတ်အပိုင်း၏ အထောက်အထားအဖြစ် သုံး၍မရပါ

journal.cli.brain.validation.component.status.does.not.match.reason.aggregate = အစိတ်အပိုင်း အခြေအနေသည် စုပေါင်းအကြောင်းရင်းနှင့် မကိုက်ပါ

journal.cli.brain.validation.detail = { $field }: { $reason }

journal.cli.brain.validation.diagnostic.enum.value.not.allowed = စစ်ဆေးချက်၏ enum တန်ဖိုးကို လက်မခံပါ

journal.cli.brain.validation.diagnostic.key.not.allowed = စစ်ဆေးချက်၏ ကီးကို လက်မခံပါ

journal.cli.brain.validation.diagnostic.value.must.be.an.enum.string = စစ်ဆေးချက်တန်ဖိုးသည် enum စာသား ဖြစ်ရမည်

journal.cli.brain.validation.does.not.match.aggregate.state = { $token_aggregate_state } နှင့် မကိုက်ပါ

journal.cli.brain.validation.expected.sha256.hex.string = { $token_sha_256 } ဆယ့်ခြောက်အခြေခံ စာသား လိုသည်

journal.cli.brain.validation.is.required.when.status.is.ok = status က ok ဖြစ်လျှင် လိုသည်

journal.cli.brain.validation.missing.lane.applicable.evidence.without.higher.priority.cause = အထက်ဦးစားပေး အကြောင်းရင်းမရှိဘဲ သက်ဆိုင်ရာ လမ်းကြောင်းအတွက် အထောက်အထား ပျောက်နေသည်

journal.cli.brain.validation.must.be.a.non.negative.integer = သုည သို့မဟုတ် သုညထက်ကြီးသော ကိန်းပြည့် ဖြစ်ရမည်

journal.cli.brain.validation.must.be.a.sha256.hex.digest = { $token_sha_256 } ဆယ့်ခြောက်အခြေခံ ဒိုင်ဂျက်စ် ဖြစ်ရမည်

journal.cli.brain.validation.must.be.a.string = စာသား ဖြစ်ရမည်

journal.cli.brain.validation.must.be.a.string.or.null = စာသား သို့မဟုတ် null ဖြစ်ရမည်

journal.cli.brain.validation.must.be.an.integer = ကိန်းပြည့် ဖြစ်ရမည်

journal.cli.brain.validation.must.be.an.iso8601.timestamp = { $token_iso_8601 } အချိန်အမှတ် ဖြစ်ရမည်

journal.cli.brain.validation.must.be.an.object = object ဖြစ်ရမည်

journal.cli.brain.validation.must.be.evidence.recordable = အထောက်အထားအဖြစ် သိမ်း၍ရရမည်

journal.cli.brain.validation.must.be.non.empty = အလွတ် မဖြစ်ရပါ

journal.cli.brain.validation.must.be.null.when.aggregate.state.is.ready = { $token_aggregate_state } က ready ဖြစ်လျှင် null ဖြစ်ရမည်

journal.cli.brain.validation.must.be.provider.key.invalid = { $token_provider_key_invalid } ဖြစ်ရမည်

journal.cli.brain.validation.must.be.set.when.aggregate.state.is.not.ready = { $token_aggregate_state } က ready မဖြစ်လျှင် တန်ဖိုး သတ်မှတ်ရမည်

journal.cli.brain.validation.non.ok.evidence.requires.reason = ok မဟုတ်သော အထောက်အထားအတွက် reason လိုသည်

journal.cli.brain.validation.not.attempted.is.only.valid.for.generate = { $token_not_attempted } ကို generate အတွက်သာ သုံးနိုင်သည်

journal.cli.brain.validation.not.attempted.reason.must.repeat.causal.prerequisite.reason = { $token_not_attempted } အတွက် reason တွင် အရင်းခံ ကြိုတင်လိုအပ်ချက်၏ reason ကို ပြန်ထည့်ရမည်

journal.cli.brain.validation.not.attempted.requires.a.non.ok.prerequisite = { $token_not_attempted } အတွက် ok မဟုတ်သည့် ကြိုတင်လိုအပ်ချက် တစ်ခုလိုသည်

journal.cli.brain.validation.ok.evidence.requires.null.reason = ok အထောက်အထားအတွက် reason သည် null ဖြစ်ရမည်

journal.cli.brain.validation.prerequisite.renewal.requires.ok.or.declared.failure = ကြိုတင်လိုအပ်ချက် သက်တမ်းတိုးရန် ok သို့မဟုတ် ဖော်ပြထားသည့် မအောင်မြင်မှု လိုသည်

journal.cli.brain.validation.reason.not.allowed.for.evidence.component = ဤအထောက်အထား အစိတ်အပိုင်းအတွက် reason ကို လက်မခံပါ

journal.cli.brain.validation.record.aggregate.reason.does.not.match.evidence = ရေးထားသည့် စုပေါင်းအခြေအနေ/အကြောင်းရင်းသည် အထောက်အထားနှင့် မကိုက်ပါ

journal.cli.brain.validation.unknown.field = မသိသော အကွက်

journal.cli.brain.validation.unknown.top.level.field = မသိသော ထိပ်ဆုံးအဆင့် အကွက်

journal.cli.brain.validation.unknown.value = မသိသော တန်ဖိုး

journal.cli.brain.validation.unsupported.binding.version = မပံ့ပိုးသော တွဲချိတ်သတ်မှတ်ချက် ဗားရှင်း

journal.cli.brain.validation.unsupported.schema.version = မပံ့ပိုးသော ဒေတာဖွဲ့စည်းပုံ ဗားရှင်း

journal.cli.brain.writer.active.brain.fingerprint.is.unavailable = လက်ရှိ စဉ်းစားမှု လက်ဗွေ သုံး၍မရပါ

journal.cli.brain.writer.brain.abandon.reason.is.not.recordable.evidence = စဉ်းစားမှုကို ရပ်ရသည့် အကြောင်းရင်းကို အထောက်အထားအဖြစ် သိမ်း၍မရပါ

journal.cli.brain.writer.brain.fingerprint.changed = စဉ်းစားမှု လက်ဗွေ ပြောင်းသွားသည်

journal.cli.brain.writer.brain.fingerprint.key.is.unavailable = စဉ်းစားမှု လက်ဗွေကီး သုံး၍မရပါ

journal.cli.brain.writer.brain.lane.changed = စဉ်းစားမှု လမ်းကြောင်း ပြောင်းသွားသည်

journal.cli.brain.writer.brain.prerequisite.evidence.is.unsafe = စဉ်းစားမှု၏ ကြိုတင်လိုအပ်ချက် အထောက်အထား မလုံခြုံပါ

journal.cli.brain.writer.brain.record.changed.during.inspection = စစ်ဆေးနေစဉ် စဉ်းစားမှု အချက်အလက် ပြောင်းသွားသည်

journal.cli.brain.writer.brain.refresh.checking.marker.is.absent = စဉ်းစားမှု ပြန်စစ်နေကြောင်း အမှတ်အသား မရှိပါ

journal.cli.brain.writer.brain.refresh.permit.expired = စဉ်းစားမှု ပြန်စစ်ခွင့် သက်တမ်းကုန်သည်

journal.cli.brain.writer.brain.refresh.record.revision.changed = စဉ်းစားမှု ပြန်စစ်ချက် အချက်အလက် မူကွဲ ပြောင်းသွားသည်

journal.cli.brain.writer.brain.refresh.revision.changed = စဉ်းစားမှု ပြန်စစ်ချက် မူကွဲ ပြောင်းသွားသည်

journal.cli.brain.writer.brain.refresh.run.id.changed = စဉ်းစားမှု ပြန်စစ်သည့် အကြိမ် ID ပြောင်းသွားသည်

journal.cli.brain.writer.brain.runtime.failure.marker.changed = စဉ်းစားမှု လည်ပတ်စဉ် ပျက်ကွက်မှု အမှတ်အသား ပြောင်းသွားသည်

journal.cli.brain.writer.configuration.rejection.changed.after.publication = ထုတ်ပြန်ပြီးနောက် သတ်မှတ်ချက် ငြင်းပယ်မှု ပြောင်းသွားသည်

journal.cli.brain.writer.credential.authority.changed.during.inspection = စစ်ဆေးနေစဉ် အထောက်အထား မူရင်းမှတ်တမ်း ပြောင်းသွားသည်

journal.cli.brain.writer.credential.authority.changed.during.observation = ကြည့်ရှုနေစဉ် အထောက်အထား မူရင်းမှတ်တမ်း ပြောင်းသွားသည်

journal.cli.brain.writer.credential.authority.is.not.an.object = အထောက်အထား မူရင်းမှတ်တမ်းသည် object မဟုတ်ပါ

journal.cli.brain.writer.credential.authority.is.unreadable = အထောက်အထား မူရင်းမှတ်တမ်း ဖတ်၍မရပါ

journal.cli.brain.writer.credential.binding.authority.could.not.be.read.error = အထောက်အထား တွဲချိတ်သတ်မှတ်ချက် မူရင်းမှတ်တမ်း ဖတ်၍မရပါ: { $error }

journal.cli.brain.writer.credential.hold.authority.changed = အထောက်အထား သုံးခွင့် ယာယီဆိုင်းထားမှု မူရင်းမှတ်တမ်း ပြောင်းသည်

journal.cli.brain.writer.credential.hold.authority.is.not.an.object = အထောက်အထား သုံးခွင့် ယာယီဆိုင်းထားမှု မူရင်းမှတ်တမ်းသည် object မဟုတ်ပါ

journal.cli.brain.writer.credential.hold.authority.is.unreadable.error = အထောက်အထား သုံးခွင့် ယာယီဆိုင်းထားမှု မူရင်းမှတ်တမ်း ဖတ်၍မရပါ: { $error }

journal.cli.brain.writer.credential.observation.authority.is.not.an.object = အထောက်အထား ကြည့်ရှုချက် မူရင်းမှတ်တမ်းသည် object မဟုတ်ပါ

journal.cli.brain.writer.credential.observation.authority.is.unreadable = အထောက်အထား ကြည့်ရှုချက် မူရင်းမှတ်တမ်း ဖတ်၍မရပါ

journal.cli.brain.writer.credential.observation.changed.during.refresh = ပြန်စစ်နေစဉ် အထောက်အထား ကြည့်ရှုချက် ပြောင်းသွားသည်

journal.cli.brain.writer.credential.observation.changed.during.work = အလုပ်လုပ်နေစဉ် အထောက်အထား ကြည့်ရှုချက် ပြောင်းသွားသည်

journal.cli.brain.writer.credential.observation.identity.is.invalid = အထောက်အထား ကြည့်ရှုချက်၏ ID မမှန်ပါ

journal.cli.brain.writer.credential.observation.lacks.original.binding = အထောက်အထား ကြည့်ရှုချက်တွင် မူလတွဲချိတ်သတ်မှတ်ချက် မပါပါ

journal.cli.brain.writer.credential.observations.are.not.an.object = အထောက်အထား ကြည့်ရှုချက်များသည် object မဟုတ်ပါ

journal.cli.brain.writer.credential.process.state.changed.during.inspection = စစ်ဆေးနေစဉ် အထောက်အထား ပရိုဆက်စ် အခြေအနေ ပြောင်းသွားသည်

journal.cli.brain.writer.credential.publication.reservation.is.absent = အထောက်အထား ထုတ်ပြန်ရန် နေရာချန်ထားမှု မရှိပါ

journal.cli.brain.writer.credential.rejection.changed.after.publication = ထုတ်ပြန်ပြီးနောက် အထောက်အထား ငြင်းပယ်မှု ပြောင်းသွားသည်

journal.cli.brain.writer.credential.rejection.changed.during.refresh = ပြန်စစ်နေစဉ် အထောက်အထား ငြင်းပယ်မှု ပြောင်းသွားသည်

journal.cli.brain.writer.credential.rejection.changed.during.validation = အတည်ပြုနေစဉ် အထောက်အထား ငြင်းပယ်မှု ပြောင်းသွားသည်

journal.cli.brain.writer.field.must.be.an.object = { $field } သည် object ဖြစ်ရမည်

journal.cli.brain.writer.protected.fingerprint.key.changed.after.rejection = ငြင်းပယ်ပြီးနောက် ကာကွယ်ထားသည့် လက်ဗွေကီး ပြောင်းသွားသည်

journal.cli.brain.writer.protected.fingerprint.key.changed.during.admission = လက်ခံနေစဉ် ကာကွယ်ထားသည့် လက်ဗွေကီး ပြောင်းသွားသည်

journal.cli.brain.writer.protected.fingerprint.key.changed.during.inspection = စစ်ဆေးနေစဉ် ကာကွယ်ထားသည့် လက်ဗွေကီး ပြောင်းသွားသည်

journal.cli.brain.writer.protected.fingerprint.key.changed.during.validation = အတည်ပြုနေစဉ် ကာကွယ်ထားသည့် လက်ဗွေကီး ပြောင်းသွားသည်

journal.cli.brain.writer.protected.fingerprint.key.is.absent.while.a.credential.binding.exists = အထောက်အထား တွဲချိတ်သတ်မှတ်ချက် ရှိသော်လည်း ကာကွယ်ထားသည့် လက်ဗွေကီး မရှိပါ

journal.cli.brain.writer.protected.fingerprint.key.is.absent.while.credential.authority.exists = အထောက်အထား မူရင်းမှတ်တမ်း ရှိသော်လည်း ကာကွယ်ထားသည့် လက်ဗွေကီး မရှိပါ

journal.cli.brain.writer.protected.fingerprint.key.is.unavailable = ကာကွယ်ထားသည့် လက်ဗွေကီး သုံး၍မရပါ

journal.cli.brain.writer.reason.is.not.recordable.evidence = အကြောင်းရင်းကို အထောက်အထားအဖြစ် သိမ်း၍မရပါ

journal.cli.brain.writer.rejected.refresh.receipt.does.not.match.its.probe = ပြန်စစ်မှု ငြင်းပယ်ချက်သည် ၎င်း၏ စမ်းသပ်စစ်ဆေးမှုနှင့် မကိုက်ပါ

journal.cli.brain.writer.rejection.receipt.root.provider.changed = ငြင်းပယ်ချက်၏ အမြစ်လမ်းကြောင်း/ဝန်ဆောင်မှုပေးသူ ပြောင်းသွားသည်

journal.cli.brain.writer.settled.credential.observation.changed.during.work = အလုပ်လုပ်နေစဉ် အတည်ဖြစ်ပြီးသော အထောက်အထား ကြည့်ရှုချက် ပြောင်းသွားသည်

journal.cli.brain.writer.validation.result.does.not.match.its.credential = အတည်ပြုရလဒ်သည် ၎င်း၏ အထောက်အထားနှင့် မကိုက်ပါ

journal.cli.brain.writer.validation.result.is.not.an.object = အတည်ပြုရလဒ်သည် object မဟုတ်ပါ

journal.cli.depict.admission = ဂျာနယ် ပရိုဆက်စ်ကို စတင်ခွင့် မရပါ: { $detail }

journal.cli.depict.admission.binding.mismatch = စတင်ခြင်းအတွက် ထည့်သွင်းမှု တွဲချိတ်သတ်မှတ်ချက် မကိုက်ပါ

journal.cli.depict.admission.birth.invalid = { $linux } ပရိုဆက်စ် စတင်အချက်အလက်ရှိ { $boot } ပုံစံမှားနေသည်

journal.cli.depict.admission.birth.position = { $linux } ပရိုဆက်စ် စတင်အချက်အလက်ရှိ { $boot } ပုံစံမှားနေသည် (စာကြောင်း { $line }၊ ကော်လံ { $column })

journal.cli.depict.admission.byte.count = စတင်ရန် ဆက်သွယ်ပိုက်မှ မမှန်သော ဘိုက်အရေအတွက် ပြန်လာသည်

journal.cli.depict.admission.cleanup.pending = ယခင်စတင်မှု၏ { $io } ရှင်းလင်းခြင်း မပြီးသေးပါ

journal.cli.depict.admission.commit.mismatch = စတင်ခွင့်ပြုချက် အပြီးသတ် အချက်အလက် မကိုက်ပါ

journal.cli.depict.admission.deadline.elapsed = စတင်ရန် သတ်မှတ်အချိန် ကျော်သွားသည်

journal.cli.depict.admission.deadline.invalid = { $windows } စတင်ရန် သတ်မှတ်အချိန် ကျော်သွားသည် သို့မဟုတ် မမှန်ပါ

journal.cli.depict.admission.descriptor.encoding = { $unicode } မဟုတ်သော { $windows } စတင်မှု ဖော်ပြချက်

journal.cli.depict.admission.descriptor.size = { $windows } စတင်မှု ဖော်ပြချက် ကြီးလွန်းသည်

journal.cli.depict.admission.endpoint = စတင်မှု ချိတ်ဆက်ရာ မမှန်ပါ

journal.cli.depict.admission.entry.hosted = hosted ဝင်ပေါက်တွင် ထည့်သွင်းအလုပ် ရောက်လာသည်

journal.cli.depict.admission.entry.mismatch = စတင်မှု မူကွဲ သို့မဟုတ် ထည့်သွင်းထားသော လုပ်ဆောင်ချက် မကိုက်ပါ

journal.cli.depict.admission.frame.size = စတင်မှု ဖရိမ် အရွယ် မမှန်ပါ

journal.cli.depict.admission.grant.access = စတင်မှု handle ၏ သုံးခွင့် သို့မဟုတ် အမျိုးအစားသည် ပေးထားသည့် ခွင့်နှင့် မကိုက်ပါ

journal.cli.depict.admission.grant.disk = စတင်ခွင့်ပေးထားသည့် အရာသည် ဒစ်ခ်ဖိုင် မဟုတ်ပါ

journal.cli.depict.admission.grant.duplicate = စတင်မှု handle သို့မဟုတ် ခွင့်အမျိုးအစား ထပ်နေသည်

journal.cli.depict.admission.grant.ordinary = စတင်ခွင့်ပေးထားသည့် အရာသည် သာမန် ဒစ်ခ်ဖိုင် မဟုတ်ပါ

journal.cli.depict.admission.guard.duplicate = ထည့်သွင်းမှု စစ်ဆေးချက်: အထောက်အထား စစ်ဆေးချက် { $field } ထပ်နေသည်

journal.cli.depict.admission.guard.encoding = { $unicode } မဟုတ်သော ထည့်သွင်းမှု စစ်ဆေးချက်

journal.cli.depict.admission.guard.invalid = ထည့်သွင်းမှု စစ်ဆေးချက်: အထောက်အထား စစ်ဆေးချက် { $field } မမှန်ပါ

journal.cli.depict.admission.guard.mismatch = စတင်မှု စစ်ဆေးချက်တန်ဖိုးအစုသည် လက်ဆင့်ကမ်းရသော စစ်ဆေးချက်နှင့် မကိုက်ပါ

journal.cli.depict.admission.guard.missing = ထည့်သွင်းမှု စစ်ဆေးချက်: အထောက်အထား စစ်ဆေးချက်အကွက်များ မပြည့်စုံပါ

journal.cli.depict.admission.handle.invalid = လွှဲပေးထားသည့် handle မမှန်ပါ

journal.cli.depict.admission.identity.io.local.folder = သိရှိထားသည့် { $local_data } ဖိုင်တွဲကို ရှာရာတွင်: { $error }

journal.cli.depict.admission.identity.io.marker.clone = လက်ခံသုံးစွဲမှု အမှတ်အသားကို မိတ္တူကူးရာတွင်: { $error }

journal.cli.depict.admission.identity.io.marker.read = လက်ခံသုံးစွဲမှု အမှတ်အသားကို ဖတ်ရာတွင်: { $error }

journal.cli.depict.admission.identity.io.marker.stat = လက်ခံသုံးစွဲမှု အမှတ်အသားကို stat ဖြင့် စစ်ရာတွင်: { $error }

journal.cli.depict.admission.identity.io.namespace.read = namespace ဖိုင်လမ်းညွှန်ကို ဖတ်ရာတွင်: { $error }

journal.cli.depict.admission.identity.io.owner.open = ပိုင်ရှင် ဖိုင်လမ်းညွှန်ကို ဖွင့်ရာတွင်: { $error }

journal.cli.depict.admission.identity.io.record.read = အထောက်အထား အချက်အလက်ကို ဖတ်ရာတွင်: { $error }

journal.cli.depict.admission.identity.io.record.stat = အထောက်အထား အချက်အလက်ကို stat ဖြင့် စစ်ရာတွင်: { $error }

journal.cli.depict.admission.identity.io.root = အမြစ်လမ်းကြောင်းကို စံပုံစံ ပြောင်းရာတွင်: { $error }

journal.cli.depict.admission.identity.io.storage.attrs = သိုလှောင်ရာ ဂုဏ်သတ္တိများကို မေးမြန်းရာတွင်: { $error }

journal.cli.depict.admission.identity.io.storage.file = သိုလှောင်ရာဖိုင်ကို ဖွင့်ရာတွင်: { $error }

journal.cli.depict.admission.identity.io.storage.identity = သိုလှောင်ရာ အထောက်အထားကို မေးမြန်းရာတွင်: { $error }

journal.cli.depict.admission.identity.io.storage.lock = အထောက်အထား သိုလှောင်ရာကို သော့ခတ်ရာတွင်: { $error }

journal.cli.depict.admission.identity.io.storage.open = သိုလှောင်ရာ ဖိုင်လမ်းညွှန်ကို ဖွင့်ရာတွင်: { $error }

journal.cli.depict.admission.identity.local.encoding = သိရှိထားသည့် { $local_data } ဖိုင်တွဲသည် မှန်ကန်သော { $utf } မဟုတ်ပါ

journal.cli.depict.admission.identity.marker.content = လက်ခံသုံးစွဲမှု အမှတ်အသား အကြောင်းအရာ မမှန်ပါ

journal.cli.depict.admission.identity.marker.missing = အပြီးသိမ်းထားသည့် အချက်အလက်တွင် လက်ခံသုံးစွဲမှု အမှတ်အသား မရှိပါ

journal.cli.depict.admission.identity.marker.orphan = ဆက်စပ်အချက်အလက်မဲ့ လက်ခံသုံးစွဲမှု အမှတ်အသား

journal.cli.depict.admission.identity.marker.size = လက်ခံသုံးစွဲမှု အမှတ်အသား အရွယ် မမှန်ပါ

journal.cli.depict.admission.identity.namespace.child = မသိသော namespace အောက်အဆင့်

journal.cli.depict.admission.identity.owner.poisoned = ပိုင်ရှင် ညှိနှိုင်းစနစ် ချို့ယွင်းပြီး သုံး၍မရပါ

journal.cli.depict.admission.identity.path.device = { $windows } verbatim နှင့် device ဖိုင်လမ်းကြောင်းများကို လက်မခံပါ

journal.cli.depict.admission.identity.path.encoding = { $windows } ဖိုင်လမ်းကြောင်းသည် မှန်ကန်သော { $utf } မဟုတ်ပါ

journal.cli.depict.admission.identity.path.escape = { $windows } ဖိုင်လမ်းကြောင်းသည် ၎င်း၏ အကြွင်းမဲ့ အမြစ်လမ်းကြောင်း အပြင်သို့ ညွှန်းနေသည်

journal.cli.depict.admission.identity.path.nul = { $windows } ဖိုင်လမ်းကြောင်း အတွင်း၌ { $nul } ပါသည်

journal.cli.depict.admission.identity.path.relative = { $windows } ဖိုင်လမ်းကြောင်းသည် အပြည့်အစုံ ဖြစ်ရမည်

journal.cli.depict.admission.identity.path.server = { $windows } { $unc } ဖိုင်လမ်းကြောင်းတွင် ဆာဗာ မပါပါ

journal.cli.depict.admission.identity.path.share = { $windows } { $unc } ဖိုင်လမ်းကြောင်းတွင် မျှဝေရာ မပါပါ

journal.cli.depict.admission.identity.path.size = ဖိုင်လမ်းကြောင်းသည် { $limit } ဘိုက် ကျော်နေသည်

journal.cli.depict.admission.identity.prepared = ထည့်သွင်းမှု အထောက်အထား အချက်အလက် ပြင်ဆင်ပြီး

journal.cli.depict.admission.identity.record.missing = namespace အချက်အလက် ပျောက်နေသည်

journal.cli.depict.admission.identity.record.size = အထောက်အထား အချက်အလက် သတ်မှတ်ဘောင် ကျော်နေသည်

journal.cli.depict.admission.identity.root.mismatch = အချက်အလက်ကို တောင်းဆိုထားသည့် အမြစ်လမ်းကြောင်းနှင့် တွဲမသတ်မှတ်ထားပါ

journal.cli.depict.admission.identity.storage.directory = သိုလှောင်ရာ လမ်းကြောင်းသည် ဖိုင်လမ်းညွှန် မဟုတ်ပါ

journal.cli.depict.admission.identity.storage.file = သိုလှောင်ရာ လမ်းကြောင်းသည် သာမန်ဖိုင် မဟုတ်ပါ

journal.cli.depict.admission.identity.storage.reparse = သိုလှောင်ရာ လမ်းကြောင်းသည် reparse point ဖြစ်သည်

journal.cli.depict.admission.identity.tombstoned = ထည့်သွင်းမှု အထောက်အထား အချက်အလက်ကို ဖျက်ပြီးဟု မှတ်ထားသည်

journal.cli.depict.admission.nonce = စတင်မှု ချိတ်ဆက်ရာ nonce မမှန်ပါ

journal.cli.depict.admission.obsolete = ခေတ်မမီတော့သော { $windows } စတင်မှု အမှတ်အသား

journal.cli.depict.admission.offer.mismatch = စတင်ရန် ကမ်းလှမ်းချက်၏ မူလရင်းမြစ် မကိုက်ပါ

journal.cli.depict.admission.parent.mismatch = စတင်မှု ဆာဗာသည် သက်ဆိုင်ရာ တိုက်ရိုက် မိခင်ပရိုဆက်စ် မဟုတ်ပါ

journal.cli.depict.admission.parent.provenance = မိခင်ပရိုဆက်စ် စတင်မှု၏ မူလရင်းမြစ် မမှန်ပါ

journal.cli.depict.admission.peer.unverified = စတင်ရန် ဆက်သွယ်ပိုက်၏ တစ်ဖက် လည်ပတ်နေကြောင်း အတည်မပြုနိုင်ပါ

journal.cli.depict.admission.process.creation = လက်ရှိ { $windows } ပရိုဆက်စ် စတင်ချိန် { $filetime } ကို မရနိုင်ပါ

journal.cli.depict.admission.process.signaled = လက်ရှိ { $windows } ပရိုဆက်စ်သည် အချက်ပြထားသော အခြေအနေတွင် ရှိသည်

journal.cli.depict.admission.provenance = စတင်မှု၏ မူလရင်းမြစ် မမှန်ပါ

journal.cli.depict.admission.record.ascii = အထောက်အထား အချက်အလက်သည် { $ascii } မဟုတ်ပါ

journal.cli.depict.admission.record.checksum = အထောက်အထား အချက်အလက်၏ ချက်ဆမ်း မကိုက်ပါ

journal.cli.depict.admission.record.field = အထောက်အထား အချက်အလက်၏ { $field } မမှန်ပါ

journal.cli.depict.admission.record.lines = အထောက်အထား အချက်အလက်တွင် { $linefeed } စာကြောင်း 8 ကြောင်းတိတိ မရှိပါ

journal.cli.depict.admission.record.size = အထောက်အထား အချက်အလက်သည် { $size } ကျော်နေသည်

journal.cli.depict.admission.root.missing = စတင်သည့် လုပ်ဆောင်ဖိုင်တွင် ထည့်သွင်းမှု အမြစ်လမ်းကြောင်း မရှိပါ

journal.cli.depict.admission.server.mismatch = စတင်ရန် ဆက်သွယ်ပိုက် ဆာဗာ၏ အထောက်အထား မကိုက်ပါ

journal.cli.depict.admission.snapshot.absent = မိခင်ပရိုဆက်စ်၏ အခြေအနေမိတ္တူတွင် လက်ရှိ ပရိုဆက်စ် မပါပါ

journal.cli.depict.admission.task.provenance = ထည့်သွင်းထားသည့် အလုပ်၏ မူလရင်းမြစ် မမှန်ပါ

journal.cli.depict.admission.wait.complete = စတင်မှု { $io } စောင့်ဆိုင်းချက် မအောင်မြင်ပါ: { $error }၊ { $io } ပယ်ဖျက်ပြီး

journal.cli.depict.admission.wait.deadline.complete = စတင်ရန် သတ်မှတ်အချိန် ကျော်သွားသည်၊ { $io } ပယ်ဖျက်ပြီး

journal.cli.depict.admission.wait.deadline.incomplete = စတင်ရန် သတ်မှတ်အချိန် ကျော်သွားသည်၊ { $io } ရှင်းလင်းခြင်း မပြီး၍ သိမ်းထားသည်

journal.cli.depict.admission.wait.incomplete = စတင်မှု { $io } စောင့်ဆိုင်းချက် မအောင်မြင်ပါ: { $error }၊ { $io } ရှင်းလင်းခြင်း မပြီး၍ သိမ်းထားသည်

journal.cli.depict.detection.unavailable = အရာဝတ္ထု ရှာဖွေခြင်းကို သုံး၍မရပါ။ { $engine } အရင်းအမြစ်များကို စစ်ရန် သို့မဟုတ် ပြုပြင်ရန် `{ $command }` ကို လုပ်ဆောင်ပါ။

journal.cli.depict.detection.unavailable.windows = အရာဝတ္ထု ရှာဖွေမှု မရနိုင်ပါ။ ဂျာနယ်ကို ပြင်ပါ သို့မဟုတ် ပြန်ထည့်သွင်းပါ။

journal.cli.depict.help = usage: { $syntax }

journal.cli.depict.metadata.invalid = စက်တွင်း depict: { $variable } တွင် { $format } မမှန်ပါ

journal.cli.describe.cancelled = describe ကို ပယ်ဖျက်ပြီး

journal.cli.describe.decode.failed = ဗီဒီယိုကို ဒီကုဒ် မလုပ်နိုင်ပါ: { $path }

journal.cli.describe.deferred = describe ကို ဆိုင်းထားသည်

journal.cli.describe.deferred.reason = describe ကို ဆိုင်းထားသည်: { $reason }

journal.cli.describe.faces.skipped = မျက်နှာ အချက်အလက် ဖြည့်စွက်မှုကို ကျော်ထားသည်: { $kind }

journal.cli.describe.file.encoding = ဗီဒီယိုလမ်းကြောင်းတွင် { $encoding } ဖိုင်အမည် ပါရမည်

journal.cli.describe.output.encode = ရလဒ်ကို ကုဒ်သွင်း၍ မရပါ: { $error }

journal.cli.describe.output.write = ရလဒ်ကို ရေး၍မရပါ: { $error }

journal.cli.describe.path.config = ဂျာနယ် ဖိုင်လမ်းကြောင်းကို ဖတ်၍မရပါ: { $reason }

journal.cli.describe.path.home = home ဖိုင်လမ်းညွှန်ကို ရှာမရပါ: { $reason }

journal.cli.describe.pipeline.flat.bound = တွဲချိတ်ထားသည့် ဖိုင်လမ်းညွှန်အမည် ရှိသော်လည်း ဖိုင်လမ်းညွှန် မဟုတ်ပါ

journal.cli.describe.pipeline.flat.create.flat.directory.child = { $path } ရှိ ပြားညီ ဖိုင်လမ်းညွှန်အောက်တွင် ဖန်တီး၍မရပါ: { $detail }

journal.cli.describe.pipeline.flat.normal = အမည်သည် ပုံမှန် အစိတ်အပိုင်း တစ်ခုတည်း ဖြစ်ရမည်

journal.cli.describe.pipeline.flat.read.flat.directory.identity = { $path } ရှိ ပြားညီ ဖိုင်လမ်းညွှန်၏ အထောက်အထားကို ဖတ်၍မရပါ: { $detail }

journal.cli.describe.pipeline.flat.relative = လမ်းကြောင်းတွင် စနစ်စုံသုံးနိုင်သော ပုံမှန် အစိတ်အပိုင်း အနည်းဆုံးတစ်ခု ပါရမည်

journal.cli.describe.pipeline.flat.revalidate.flat.directory = { $path } ရှိ ပြားညီ ဖိုင်လမ်းညွှန်ကို ပြန်စစ်၍မရပါ: { $detail }

journal.cli.describe.pipeline.flat.stat.flat.directory.descendant = { $path } ရှိ ပြားညီ ဖိုင်လမ်းညွှန်အောက်မှ ထည့်သွင်းချက်ကို stat ဖြင့် စစ်၍မရပါ: { $detail }

journal.cli.describe.pipeline.flat.stat.opened.flat.directory.descendant = { $path } ရှိ ပြားညီ ဖိုင်လမ်းညွှန်အောက် ဖွင့်ထားသည့် ထည့်သွင်းချက်ကို stat ဖြင့် စစ်၍မရပါ: { $detail }

journal.cli.describe.pipeline.flat.utf8 = အမည်သည် မှန်ကန်သော { $encoding } စာသား မဟုတ်ပါ

journal.cli.describe.pipeline.frames.failed = describe ပုံကွက် တောင်းဆိုချက် အားလုံး မအောင်မြင်ပါ

journal.cli.describe.pipeline.install.observe.installed.destination.after.move = { $path }: ရွှေ့ပြီးနောက် ထည့်သွင်းရာကို စစ်ရာတွင်: { $detail }

journal.cli.describe.pipeline.install.reconcile.install.after.failed.move = { $path }: ရွှေ့၍မရပြီးနောက် ထည့်သွင်းမှုကို ပြန်ညှိရာတွင်: { $detail }

journal.cli.describe.pipeline.install.revalidate.install.paths.after.move = { $path }: ရွှေ့ပြီးနောက် ထည့်သွင်းမှု လမ်းကြောင်းများကို ပြန်စစ်ရာတွင်: { $detail }

journal.cli.describe.pipeline.jobs = { $flag } သည် သုညထက် ကြီးရမည်

journal.cli.describe.pipeline.merge.frame = ပေါင်းစည်းရန် ပုံကွက် မပါပါ

journal.cli.describe.pipeline.metadata.object = { $segment_meta } သည် object ဖြစ်ရမည်

journal.cli.describe.pipeline.ocr.coverage = မျက်နှာပြင် { $ocr } အကျုံးဝင်မှု မပြည့်စုံပါ၊ သီးသန့် ပုံကွက် စစ်ဆေးချက်တွင် လစ်ဟာမှုကို မှတ်ထားသည်

journal.cli.describe.pipeline.ocr.publication = မျက်နှာပြင် { $ocr } ထုတ်ပြန်၍မရပါ: { $kind }

journal.cli.describe.pipeline.ocr.retire = မျက်နှာပြင် { $ocr } ၏ ဟောင်းနေသော စုပေါင်းရလဒ်ကို မဖယ်နိုင်ပါ: { $kind }

journal.cli.describe.pipeline.parent = ဗီဒီယိုတွင် အထက်ဖိုင်လမ်းညွှန် မရှိပါ

journal.cli.describe.pipeline.progress = describe ပုံကွက်အစု ရှေ့မတိုးပါ

journal.cli.describe.pipeline.publish.anchor.is.not.a.mount.manager.volume.guid.path = အခြေခံလမ်းကြောင်းသည် { $manager } volume { $guid } လမ်းကြောင်း မဟုတ်ပါ

journal.cli.describe.pipeline.publish.changed = ပြင်ဆင်ထားသော ထုတ်ပြန်မှု ပြောင်းသွားသည်

journal.cli.describe.pipeline.publish.component = ထုတ်ပြန်မည့် လမ်းကြောင်း၏ နောက်ဆုံးအစိတ်အပိုင်းသည် သာမန် အစိတ်အပိုင်း မဟုတ်ပါ

journal.cli.describe.pipeline.publish.current.directory.is.not.valid.utf = လက်ရှိ ဖိုင်လမ်းညွှန်သည် မှန်ကန်သော { $encoding } မဟုတ်ပါ

journal.cli.describe.pipeline.publish.destination = ထုတ်ပြန်မည့်နေရာသည် သာမန်ဖိုင် မဟုတ်ပါ

journal.cli.describe.pipeline.publish.destination.already.identifies.the.source.file = ထုတ်ပြန်မည့်နေရာသည် မူရင်းဖိုင်ကို ညွှန်းနေပြီး ဖြစ်သည်

journal.cli.describe.pipeline.publish.destination.changed.during.publication = ထုတ်ပြန်နေစဉ် ထုတ်ပြန်မည့်နေရာ ပြောင်းသွားသည်

journal.cli.describe.pipeline.publish.destination.has.no.normal.name = ထုတ်ပြန်မည့်နေရာတွင် ပုံမှန်အမည် မရှိပါ

journal.cli.describe.pipeline.publish.destination.is.a.reparse.point = ထုတ်ပြန်မည့်နေရာသည် reparse point ဖြစ်သည်

journal.cli.describe.pipeline.publish.destination.is.not.a.regular.file = ထုတ်ပြန်မည့်နေရာသည် သာမန်ဖိုင် မဟုတ်ပါ

journal.cli.describe.pipeline.publish.identity = ပြင်ဆင်ထားသည့် ထုတ်ပြန်မှု အထောက်အထား ပြောင်းသွားသည်

journal.cli.describe.pipeline.publish.identity.value.out.of.range = အထောက်အထား တန်ဖိုး သတ်မှတ်ဘောင် ကျော်နေသည်

journal.cli.describe.pipeline.publish.install.publication.exhausted = ထည့်သွင်းမှု ထုတ်ပြန်ရန် ကြိုးစားမှု ကုန်သွားသည်

journal.cli.describe.pipeline.publish.leaf = ထုတ်ပြန်မည့် လမ်းကြောင်း၏ နောက်ဆုံးအစိတ်အပိုင်း ပျောက်နေသည်

journal.cli.describe.pipeline.publish.mode.exceeds.o = ဖိုင်ခွင့်ပြုချက် mode သည် { $octal } ကျော်နေသည်

journal.cli.describe.pipeline.publish.move.spelling.contains.an.interior.nul = ရွှေ့မည့် လမ်းကြောင်းစာသား အတွင်း၌ { $nul } ပါသည်

journal.cli.describe.pipeline.publish.parent = ထုတ်ပြန်မည့်နေရာ၏ အထက်ဖိုင်လမ်းညွှန် ပျောက်နေသည်

journal.cli.describe.pipeline.publish.path = { $path }: { $detail }

journal.cli.describe.pipeline.publish.publication.path.is.not.valid.utf = ထုတ်ပြန်မှု လမ်းကြောင်းသည် မှန်ကန်သော { $encoding } မဟုတ်ပါ

journal.cli.describe.pipeline.publish.published.destination.identity.does.not.match.the.live.source = ထုတ်ပြန်ပြီးနေရာ၏ အထောက်အထားသည် လက်ရှိ မူရင်းနှင့် မကိုက်ပါ

journal.cli.describe.pipeline.publish.published.destination.is.not.a.regular.file = ထုတ်ပြန်ပြီးနေရာသည် သာမန်ဖိုင် မဟုတ်ပါ

journal.cli.describe.pipeline.publish.published.destination.name.is.absent = ထုတ်ပြန်ပြီးနေရာ၏ အမည် မရှိပါ

journal.cli.describe.pipeline.publish.source.and.destination.are.on.different.volumes = မူရင်းနှင့် ထုတ်ပြန်မည့်နေရာသည် မတူသော volume များတွင် ရှိသည်

journal.cli.describe.pipeline.publish.source.and.destination.name.the.same.file = မူရင်းနှင့် ထုတ်ပြန်မည့်နေရာသည် ဖိုင်တစ်ခုတည်းကို ညွှန်းသည်

journal.cli.describe.pipeline.publish.source.has.no.normal.name = မူရင်းတွင် ပုံမှန်အမည် မရှိပါ

journal.cli.describe.pipeline.publish.source.identity.changed.before.publication = မထုတ်ပြန်မီ မူရင်း အထောက်အထား ပြောင်းသွားသည်

journal.cli.describe.pipeline.publish.source.identity.is.negative = ရင်းမြစ် အထောက်အထားတန်ဖိုးသည် အနုတ်ဖြစ်နေသည်

journal.cli.describe.pipeline.publish.source.name.changed.before.publication = မထုတ်ပြန်မီ မူရင်း အမည် ပြောင်းသွားသည်

journal.cli.describe.pipeline.publish.source.name.is.absent.before.publication = မထုတ်ပြန်မီ မူရင်း အမည် မရှိပါ

journal.cli.describe.pipeline.publish.sync = describe ထုတ်ပြန်မှု၏ အထက်ဖိုင်လမ်းညွှန် fsync မအောင်မြင်ပါ: { $error }

journal.cli.describe.pipeline.publish.uncertain = { $path }: { $operation }: { $detail }

journal.cli.describe.pipeline.reappear = describe ပုံကွက် { $frame } သည် အချိန်အမှတ် တူတူဖြင့် ပြန်ပေါ်မလာပါ

journal.cli.describe.pipeline.record.parent.changed = မျက်နှာပြင်ပေါ်ရှိ စာသား၏ အထက်ဖိုင်လမ်းညွှန် ပြောင်းသွားသည်

journal.cli.describe.pipeline.record.parent.plain = မျက်နှာပြင်ပေါ်ရှိ စာသား၏ အထက်ဖိုင်လမ်းညွှန်သည် သာမန် ဖိုင်လမ်းညွှန် မဟုတ်ပါ

journal.cli.describe.pipeline.reopen = describe က ပုံကွက် ဒေတာ ထုတ်ရန် ဗီဒီယိုကို ပြန်ဖွင့်၍မရပါ

journal.cli.describe.pipeline.resize = အမျိုးအစားခွဲမည့် ပုံကွက်ကို အရွယ်ပြောင်း၍မရပါ

journal.cli.describe.pipeline.response.id = ဆက်ရှင် တုံ့ပြန်ချက်တွင် id မပါပါ

journal.cli.describe.pipeline.response.unmatched = ဆက်စပ် တောင်းဆိုချက်မရှိသည့် တုံ့ပြန်ချက်

journal.cli.describe.pipeline.retry.binding = { $ocr } ပြန်စမ်းသည့် ပုံကွက် တွဲချိတ်သတ်မှတ်ချက် ပြောင်းသွားသည်

journal.cli.describe.pipeline.retry.evidence.missing = ပြန်စမ်းမှု အထောက်အထား ပျောက်နေသည်

journal.cli.describe.pipeline.retry.handler = စက်တွင်း ပျက်ကွက်မှု ကိုင်တွယ်စနစ် ပြောင်းသွားသည်

journal.cli.describe.pipeline.retry.id = စက်တွင်း ပြန်စမ်းမှု အထောက်အထားသည် { $encoding } မဟုတ်ပါ

journal.cli.describe.pipeline.retry.incomplete = { $ocr } ပြန်စမ်းမှုသည် နောက်ဆုံး သတ်မှတ်ချက်ပြည့် ပုံကွက်သို့ မရောက်ပါ

journal.cli.describe.pipeline.retry.input.changed = ဖတ်နေစဉ် ပြန်စမ်းမှု အဝင်ဒေတာ ပြောင်းသွားသည်

journal.cli.describe.pipeline.retry.input.regular = ပြန်စမ်းမှု အဝင်ဒေတာသည် သာမန်ဖိုင် မဟုတ်ပါ

journal.cli.describe.pipeline.retry.io.allocate = ယာယီပြင်ဆင်ရာ မဖန်တီးနိုင်ပါ

journal.cli.describe.pipeline.retry.io.dest.namespace = မထုတ်ပြန်မီ ထုတ်ပြန်မည့် namespace ပြောင်းသွားသည်

journal.cli.describe.pipeline.retry.io.file.kind = ထည့်သွင်းချက်သည် သာမန်ဖိုင် မဟုတ်ပါ

journal.cli.describe.pipeline.retry.io.file.reparse = ထည့်သွင်းချက်သည် reparse point ဖြစ်သည်

journal.cli.describe.pipeline.retry.io.fsync = { $path } ၏ အထက်ဖိုင်လမ်းညွှန် fsync ချို့ယွင်းနေသည်: { $error }

journal.cli.describe.pipeline.retry.io.parent.identity = မထုတ်ပြန်မီ တွဲချိတ်ထားသည့် အထက်ဖိုင်လမ်းညွှန် အထောက်အထား ပြောင်းသွားသည်

journal.cli.describe.pipeline.retry.io.parent.kind = အထက်ဖိုင်လမ်းညွှန်သည် တကယ့် ဖိုင်လမ်းညွှန် မဟုတ်ပါ

journal.cli.describe.pipeline.retry.io.parent.rename = မထုတ်ပြန်မီ အထက်ဖိုင်လမ်းညွှန် အမည် ပြောင်းသွားသည်

journal.cli.describe.pipeline.retry.io.parent.reparse = အထက်ဖိုင်လမ်းညွှန်သည် reparse point ဖြစ်သည်

journal.cli.describe.pipeline.retry.io.prepare = ပြင်ဆင်နေစဉ် ယာယီပြင်ဆင်ရာ အထောက်အထား ပြောင်းသွားသည်

journal.cli.describe.pipeline.retry.io.stage.identity = မထုတ်ပြန်မီ ယာယီပြင်ဆင်ရာ အထောက်အထား ပြောင်းသွားသည်

journal.cli.describe.pipeline.retry.io.stage.namespace = မထုတ်ပြန်မီ ယာယီပြင်ဆင်ရာ namespace ပြောင်းသွားသည်

journal.cli.describe.pipeline.retry.io.tmp = သီးခြားအမည်ဖြင့် ယာယီဖိုင် မဖန်တီးနိုင်ပါ

journal.cli.describe.pipeline.retry.journal = စက်တွင်း ပြန်စမ်းမှု၏ ဂျာနယ် မကိုက်ပါ

journal.cli.describe.pipeline.retry.open = { $ocr } ပြန်စမ်းရန် ဗီဒီယိုကို ပြန်ဖွင့်၍မရပါ

journal.cli.describe.pipeline.retry.permission.changed = စက်တွင်း ပြန်စမ်းမှု ခွင့်ပြုချက် ပြောင်းသွားသည်

journal.cli.describe.pipeline.retry.permission.missing = စက်တွင်း ပြန်စမ်းမှု ခွင့်ပြုချက် ပျောက်နေသည်

journal.cli.describe.pipeline.root.canonicalize.journal.root = ဂျာနယ် အမြစ်လမ်းကြောင်းကို စံပုံစံ ပြောင်းရာတွင်: { $detail }

journal.cli.describe.pipeline.root.cloud.files.sync.root.status.could.not.be.verified = { $cloud_files } ထပ်တူညှိ အမြစ်လမ်းကြောင်း အခြေအနေကို အတည်မပြုနိုင်ပါ

journal.cli.describe.pipeline.root.filesystem.is.not.ntfs.or.refs = ဖိုင်စနစ်သည် { $ntfs } သို့မဟုတ် { $refs } မဟုတ်ပါ

journal.cli.describe.pipeline.root.filesystem.type.could.not.be.verified = ဖိုင်စနစ် အမျိုးအစားကို အတည်မပြုနိုင်ပါ

journal.cli.describe.pipeline.root.journal.root.contains.a.reparse.point = ဂျာနယ် အမြစ်လမ်းကြောင်းတွင် reparse point ပါသည်

journal.cli.describe.pipeline.root.journal.root.contains.an.interior.nul = ဂျာနယ် အမြစ်လမ်းကြောင်း အတွင်း၌ { $nul } ပါသည်

journal.cli.describe.pipeline.root.journal.root.has.an.invalid.portable.name = ဂျာနယ် အမြစ်လမ်းကြောင်းတွင် စနစ်စုံ တွင်သုံးရန် မမှန်သော အမည် ပါသည်

journal.cli.describe.pipeline.root.journal.root.is.a.cloud.files.sync.root = ဂျာနယ် အမြစ်လမ်းကြောင်းသည် { $cloud_files } ထပ်တူညှိ အမြစ်လမ်းကြောင်း ဖြစ်သည်

journal.cli.describe.pipeline.root.journal.root.is.a.reparse.point = ဂျာနယ် အမြစ်လမ်းကြောင်းသည် reparse point ဖြစ်သည်

journal.cli.describe.pipeline.root.journal.root.is.on.a.non.local.volume = ဂျာနယ် အမြစ်လမ်းကြောင်းသည် စက်ပြင်ပ volume တွင် ရှိသည်

journal.cli.describe.pipeline.root.journal.root.is.on.a.ram.disk = ဂျာနယ် အမြစ်လမ်းကြောင်းသည် { $ram } ဒစ်ခ်တွင် ရှိသည်

journal.cli.describe.pipeline.root.journal.root.is.on.removable.or.optical.media = ဂျာနယ် အမြစ်လမ်းကြောင်းသည် ဖြုတ်နိုင်သော သို့မဟုတ် အလင်းသုံး မီဒီယာပေါ်တွင် ရှိသည်

journal.cli.describe.pipeline.root.journal.root.must.be.lexically.canonical = ဂျာနယ် အမြစ်လမ်းကြောင်းသည် ရေးထားသည့်အတိုင်း စံပုံစံ ဖြစ်ရမည်

journal.cli.describe.pipeline.root.journal.root.must.use.a.fully.qualified.drive.path = ဂျာနယ် အမြစ်လမ်းကြောင်းတွင် drive ပါသော ဖိုင်လမ်းကြောင်း အပြည့်အစုံ သုံးရမည်

journal.cli.describe.pipeline.root.journal.root.volume.type.is.unknown = ဂျာနယ် အမြစ်လမ်းကြောင်း၏ volume အမျိုးအစားကို မသိပါ

journal.cli.describe.pipeline.root.open.filesystem.root = ဖိုင်စနစ် အမြစ်လမ်းကြောင်းကို ဖွင့်ရာတွင်: { $detail }

journal.cli.describe.pipeline.root.open.journal.directory = ဂျာနယ် ဖိုင်လမ်းညွှန်ကို ဖွင့်ရာတွင်: { $detail }

journal.cli.describe.pipeline.root.open.journal.root = ဂျာနယ် အမြစ်လမ်းကြောင်းကို ဖွင့်ရာတွင်: { $detail }

journal.cli.describe.pipeline.root.open.journal.root.ancestor = ဂျာနယ် အမြစ်လမ်းကြောင်း၏ အထက်အဆင့် ဖိုင်လမ်းညွှန်ကို ဖွင့်ရာတွင်: { $detail }

journal.cli.describe.pipeline.root.open.journal.root.namespace.watch = ဂျာနယ် အမြစ်လမ်းကြောင်း၏ namespace စောင့်စစ်စနစ်ကို ဖွင့်ရာတွင်: { $detail }

journal.cli.describe.pipeline.root.open.verified.drive.root = အတည်ပြုပြီးသော drive အမြစ်လမ်းကြောင်းကို ဖွင့်ရာတွင်: { $detail }

journal.cli.describe.pipeline.root.open.verified.journal.root = အတည်ပြုပြီးသော ဂျာနယ် အမြစ်လမ်းကြောင်းကို ဖွင့်ရာတွင်: { $detail }

journal.cli.describe.pipeline.root.query.journal.root.ancestor.attributes = ဂျာနယ် အမြစ်လမ်းကြောင်း၏ အထက်ဖိုင်လမ်းညွှန် ဂုဏ်သတ္တိများ မေးမြန်းရာတွင်: { $detail }

journal.cli.describe.pipeline.root.query.journal.root.attributes = ဂျာနယ် အမြစ်လမ်းကြောင်း ဂုဏ်သတ္တိများ မေးမြန်းရာတွင်: { $detail }

journal.cli.describe.pipeline.root.query.journal.root.drive.type = ဂျာနယ် အမြစ်လမ်းကြောင်း၏ drive အမျိုးအစား မေးမြန်းရာတွင်: { $detail }

journal.cli.describe.pipeline.root.query.journal.root.identity = ဂျာနယ် အမြစ်လမ်းကြောင်း အထောက်အထား မေးမြန်းရာတွင်: { $detail }

journal.cli.describe.pipeline.root.query.journal.root.namespace.watch.attributes = ဂျာနယ် အမြစ်လမ်းကြောင်း namespace စောင့်စစ်စနစ် ဂုဏ်သတ္တိများ မေးမြန်းရာတွင်: { $detail }

journal.cli.describe.pipeline.root.query.journal.root.namespace.watch.identity = ဂျာနယ် အမြစ်လမ်းကြောင်း namespace စောင့်စစ်စနစ် အထောက်အထား မေးမြန်းရာတွင်: { $detail }

journal.cli.describe.pipeline.root.query.retained.journal.root.attributes = ဆက်ထိန်းထားသည့် ဂျာနယ် အမြစ်လမ်းကြောင်း ဂုဏ်သတ္တိများ မေးမြန်းရာတွင်: { $detail }

journal.cli.describe.pipeline.root.query.retained.journal.root.identity = ဆက်ထိန်းထားသည့် ဂျာနယ် အမြစ်လမ်းကြောင်း အထောက်အထား မေးမြန်းရာတွင်: { $detail }

journal.cli.describe.pipeline.root.query.verified.drive.root.attributes = အတည်ပြုပြီးသော drive အမြစ်လမ်းကြောင်း ဂုဏ်သတ္တိများ မေးမြန်းရာတွင်: { $detail }

journal.cli.describe.pipeline.root.query.verified.drive.root.identity = အတည်ပြုပြီးသော drive အမြစ်လမ်းကြောင်း အထောက်အထား မေးမြန်းရာတွင်: { $detail }

journal.cli.describe.pipeline.root.query.verified.journal.root.attributes = အတည်ပြုပြီးသော ဂျာနယ် အမြစ်လမ်းကြောင်း ဂုဏ်သတ္တိများ မေးမြန်းရာတွင်: { $detail }

journal.cli.describe.pipeline.root.query.verified.journal.root.identity = အတည်ပြုပြီးသော ဂျာနယ် အမြစ်လမ်းကြောင်း အထောက်အထား မေးမြန်းရာတွင်: { $detail }

journal.cli.describe.pipeline.root.read.source.file.identity = မူရင်းဖိုင် အထောက်အထား ဖတ်ရာတွင်: { $detail }

journal.cli.describe.pipeline.root.restat.acquired.journal.root = ရယူထားသည့် ဂျာနယ် အမြစ်လမ်းကြောင်းကို stat ဖြင့် ပြန်စစ်ရာတွင်: { $detail }

journal.cli.describe.pipeline.root.stat.acquired.journal.root = ရယူထားသည့် ဂျာနယ် အမြစ်လမ်းကြောင်းကို stat ဖြင့် စစ်ရာတွင်: { $detail }

journal.cli.describe.pipeline.root.stat.canonical.root.component = စံ အမြစ်လမ်းကြောင်း အစိတ်အပိုင်းကို stat ဖြင့် စစ်ရာတွင်: { $detail }

journal.cli.describe.pipeline.root.stat.opened.canonical.root.component = ဖွင့်ထားသော စံ အမြစ်လမ်းကြောင်း အစိတ်အပိုင်းကို stat ဖြင့် စစ်ရာတွင်: { $detail }

journal.cli.describe.pipeline.root.stat.opened.filesystem.root = ဖွင့်ထားသော ဖိုင်စနစ် အမြစ်လမ်းကြောင်းကို stat ဖြင့် စစ်ရာတွင်: { $detail }

journal.cli.describe.pipeline.row.frame = describe အတန်းတွင် { $frame_key } မပါပါ

journal.cli.describe.pipeline.source.bytes = { $ocr } မူရင်း၏ ဘိုက်များ ပြောင်းသွားသည်

journal.cli.describe.pipeline.source.changed = မထုတ်ပြန်မီ { $ocr } မူရင်း ပြောင်းသွားသည်

journal.cli.describe.pipeline.source.identity = { $ocr } မူရင်း အထောက်အထား ပြောင်းသွားသည်

journal.cli.describe.pipeline.source.open = ဖွင့်နေစဉ် { $ocr } မူရင်း ပြောင်းသွားသည်

journal.cli.describe.pipeline.source.plain = { $ocr } မူရင်းသည် သာမန်ဖိုင် မဟုတ်ပါ

journal.cli.describe.pipeline.temp = describe ယာယီဖိုင် မဖန်တီးနိုင်ပါ

journal.cli.describe.pipeline.timestamp = describe ပုံကွက် { $frame } တွင် အချိန်အမှတ် မပါပါ

journal.cli.describe.pipeline.windows.cleanup = { $detail }၊ ယာယီပြင်ဆင်ရာ { $stage } ကို မဖယ်ရှားနိုင်ပါ: { $error }

journal.cli.describe.pipeline.windows.name.alternate.data.stream = အမည်တွင် : ပါသည်

journal.cli.describe.pipeline.windows.name.control = အမည်တွင် ထိန်းချုပ် အက္ခရာ ပါသည်

journal.cli.describe.pipeline.windows.name.dot.component = '.' နှင့် '..' သည် မှန်ကန်သော အမည် မဟုတ်ပါ

journal.cli.describe.pipeline.windows.name.empty = အမည် အလွတ်ဖြစ်နေသည်

journal.cli.describe.pipeline.windows.name.forbidden.character = အမည်တွင် { $windows } က လက်မခံသော အက္ခရာ ပါသည်

journal.cli.describe.pipeline.windows.name.reserved.device = အမည်ကို { $windows } အတွက် သီးသန့် သတ်မှတ်ထားသည်

journal.cli.describe.pipeline.windows.name.root.or.prefix = အမည်သည် ဆက်စပ်လမ်းကြောင်း အစိတ်အပိုင်း တစ်ခုတည်း ဖြစ်ရမည်

journal.cli.describe.pipeline.windows.name.separator = အမည်တွင် လမ်းကြောင်း ခွဲအမှတ် ပါသည်

journal.cli.describe.pipeline.windows.name.too.long = အမည်သည် { $encoding } ဘိုက် { $length_limit } ကျော်နေသည်

journal.cli.describe.pipeline.windows.name.trailing.dot.or.space = အမည်အဆုံးတွင် အစက် သို့မဟုတ် နေရာလွတ် ပါသည်

journal.cli.describe.pipeline.windows.path.already.exists = အသစ်ဖန်တီးနေစဉ် ထုတ်ပြန်မည့်လမ်းကြောင်း အထက်အဆင့် '{ $component }' ပေါ်လာသည်

journal.cli.describe.pipeline.windows.path.classify.install.source = ထည့်သွင်းမည့် မူရင်းကို အမျိုးအစားခွဲရာတွင်: { $detail }

journal.cli.describe.pipeline.windows.path.component = ထုတ်ပြန်မည့် လမ်းကြောင်းအစိတ်အပိုင်းကို စနစ်စုံတွင် သုံး၍မရပါ: { $detail }

journal.cli.describe.pipeline.windows.path.create.publication.path.ancestor = ထုတ်ပြန်မည့် လမ်းကြောင်း၏ အထက်အဆင့် ဖိုင်လမ်းညွှန် ဖန်တီးရာတွင်: { $detail }

journal.cli.describe.pipeline.windows.path.dot.component = ထုတ်ပြန်မည့် လမ်းကြောင်းတွင် '.' သို့မဟုတ် '..' ပါသည်

journal.cli.describe.pipeline.windows.path.drive.relative = ထုတ်ပြန်မည့် လမ်းကြောင်းသည် drive နှင့် ဆက်စပ်လမ်းကြောင်း ဖြစ်သည်

journal.cli.describe.pipeline.windows.path.empty = ထုတ်ပြန်မည့် လမ်းကြောင်း အလွတ်ဖြစ်နေသည်

journal.cli.describe.pipeline.windows.path.identity.changed = ထုတ်ပြန်မည့် လမ်းကြောင်း အထောက်အထားသည် ဆက်ထိန်းထားသည့် အဆင့် { $level } တွင် ပြောင်းသွားသည်

journal.cli.describe.pipeline.windows.path.identity.mismatch = ထုတ်ပြန်မည့် လမ်းကြောင်း အထက်အဆင့် '{ $component }' အထောက်အထားသည် ဖန်တီးပြီး ပြန်မဖွင့်မီ ပြောင်းသွားသည်

journal.cli.describe.pipeline.windows.path.interior.nul = ထုတ်ပြန်မည့် လမ်းကြောင်း အတွင်း၌ { $nul } ပါသည်

journal.cli.describe.pipeline.windows.path.missing = ထုတ်ပြန်မည့် လမ်းကြောင်းအစိတ်အပိုင်း '{ $component }' မရှိပါ

journal.cli.describe.pipeline.windows.path.move.spelling.diverged = ရွှေ့မည့် လမ်းကြောင်းစာသားက ထုတ်ပြန်မည့် နောက်ဆုံး အထက်ဖိုင်လမ်းညွှန်ကို မညွှန်းတော့ပါ

journal.cli.describe.pipeline.windows.path.not.directory = ထုတ်ပြန်မည့် လမ်းကြောင်း အထက်အဆင့် '{ $component }' သည် ဖိုင်လမ်းညွှန် မဟုတ်ပါ

journal.cli.describe.pipeline.windows.path.not.regular.file = ထုတ်ပြန်မည့် လမ်းကြောင်း နောက်ဆုံးအစိတ်အပိုင်း '{ $component }' သည် သာမန်ဖိုင် မဟုတ်ပါ

journal.cli.describe.pipeline.windows.path.open.install.source = ထည့်သွင်းမည့် မူရင်းကို ဖွင့်ရာတွင်: { $detail }

journal.cli.describe.pipeline.windows.path.open.publication.path.ancestor = ထုတ်ပြန်မည့် လမ်းကြောင်း၏ အထက်အဆင့် ဖိုင်လမ်းညွှန် ဖွင့်ရာတွင်: { $detail }

journal.cli.describe.pipeline.windows.path.open.publication.path.anchor = ထုတ်ပြန်မည့် လမ်းကြောင်း၏ အခြေခံလမ်းကြောင်း ဖွင့်ရာတွင်: { $detail }

journal.cli.describe.pipeline.windows.path.open.publication.path.move.spelling = ထုတ်ပြန်မည့် လမ်းကြောင်း၏ ရွှေ့ရန် စာသားကို ဖွင့်ရာတွင်: { $detail }

journal.cli.describe.pipeline.windows.path.path.too.long = ထုတ်ပြန်မည့် လမ်းကြောင်းသည် တိုးချဲ့အရှည် သတ်မှတ်ဘောင် ကျော်နေသည်

journal.cli.describe.pipeline.windows.path.query.install.path.attributes = ထည့်သွင်းမည့် လမ်းကြောင်း ဂုဏ်သတ္တိများ မေးမြန်းရာတွင်: { $detail }

journal.cli.describe.pipeline.windows.path.query.install.source.identity = ထည့်သွင်းမည့် မူရင်း၏ အထောက်အထား မေးမြန်းရာတွင်: { $detail }

journal.cli.describe.pipeline.windows.path.query.publication.path.attributes = ထုတ်ပြန်မည့် လမ်းကြောင်း ဂုဏ်သတ္တိများ မေးမြန်းရာတွင်: { $detail }

journal.cli.describe.pipeline.windows.path.query.publication.path.identity = ထုတ်ပြန်မည့် လမ်းကြောင်း အထောက်အထား မေးမြန်းရာတွင်: { $detail }

journal.cli.describe.pipeline.windows.path.reopen.publication.path.ancestor = ထုတ်ပြန်မည့် လမ်းကြောင်း၏ အထက်အဆင့် ဖိုင်လမ်းညွှန် ပြန်ဖွင့်ရာတွင်: { $detail }

journal.cli.describe.pipeline.windows.path.reparse.point = ထုတ်ပြန်မည့် လမ်းကြောင်း အထက်အဆင့် '{ $component }' သည် reparse point ဖြစ်သည်

journal.cli.describe.pipeline.windows.path.resolve.publication.path.current.directory = ထုတ်ပြန်မည့် လမ်းကြောင်း၏ လက်ရှိ ဖိုင်လမ်းညွှန်ကို ရှာရာတွင်: { $detail }

journal.cli.describe.pipeline.windows.path.revalidate.install.source.after.classification = အမျိုးအစားခွဲပြီးနောက် ထည့်သွင်းမည့် မူရင်းကို ပြန်စစ်ရာတွင်: { $detail }

journal.cli.describe.pipeline.windows.path.root.only = ထုတ်ပြန်မည့် လမ်းကြောင်းသည် ထုတ်ပြန်ရာမပါဘဲ drive အမြစ်လမ်းကြောင်းသာ ဖြစ်သည်

journal.cli.describe.pipeline.windows.path.rooted.without.drive = ထုတ်ပြန်မည့် လမ်းကြောင်းတွင် အမြစ်ရှိပြီး drive မပါပါ

journal.cli.describe.pipeline.windows.path.unc.or.device.prefix = ထုတ်ပြန်မည့် လမ်းကြောင်းတွင် { $unc } သို့မဟုတ် device ရှေ့ဆက် ပါသည်

journal.cli.describe.pipeline.windows.path.unstable = ထုတ်ပြန်မည့် လမ်းကြောင်းတွင် { $manager } volume { $guid } မပါပါ: { $detail }

journal.cli.describe.pipeline.withdraw = မျက်နှာပြင် { $ocr } ပြန်ရုပ်သိမ်းရန် မပြင်ဆင်နိုင်ပါ: { $detail }

journal.cli.describe.settings.finite = { $setting } သည် အဆုံးရှိသော ကိန်း ဖြစ်ရမည်

journal.cli.describe.settings.importance = { $setting } သည် { $ignore }၊ { $low }၊ { $normal } သို့မဟုတ် { $high } ဖြစ်ရမည်

journal.cli.describe.settings.object = { $setting } သည် object ဖြစ်ရမည်

journal.cli.describe.settings.string = { $setting } သည် စာသား ဖြစ်ရမည်

journal.cli.describe.settings.strings = { $setting } သည် စာသား array ဖြစ်ရမည်

journal.cli.describe.settings.uint = { $setting } သည် အနုတ်လက္ခဏာမပါသော 32-bit ကိန်းပြည့် ဖြစ်ရမည်

journal.cli.describe.stored.error.empty = { $category } အတွက် Markdown တုံ့ပြန်ချက် အလွတ်ဖြစ်နေသည်

journal.cli.describe.stored.error.incomplete = ထုတ်ယူခြင်း မပြီးဆုံးခဲ့ပါ

journal.cli.describe.stored.error.invalid = { $format } တုံ့ပြန်ချက် မမှန်ပါ

journal.cli.describe.stored.error.invalid.category = { $category } အတွက် { $format } တုံ့ပြန်ချက် မမှန်ပါ: { $error }

journal.cli.describe.stored.error.resize = ထုတ်ယူမည့် ပုံကွက်ကို အရွယ်ပြောင်း၍မရပါ

journal.cli.describe.stored.error.schema = { $category } အတွက် ဒေတာဖွဲ့စည်းပုံ စစ်ဆေးချက် မအောင်မြင်ပါ

journal.cli.describe.stored.error.schema.detail = { $category } အတွက် ဒေတာဖွဲ့စည်းပုံ စစ်ဆေးချက် မအောင်မြင်ပါ: { $errors }

journal.cli.describe.stored.error.truncated = { $category } အတွက် Markdown တုံ့ပြန်ချက် ဖြတ်ထားသည်

journal.cli.describe.stored.note.bounded = [{ $mark }: ဂျာနယ်ထဲ မရေးမီ ထုတ်ယူရလဒ်ကို ကန့်သတ်ထားသည် - ပုံမှန်မဟုတ်သော အရှည်ကို ရှင်းထားသည် သို့မဟုတ် ဖြတ်ထားသည်]

journal.cli.describe.stored.note.ocr = မျက်နှာပြင်များမှ မှတ်မိဖတ်ထုတ်ထားသော စာသား ဖြစ်သည်။ မှားဖတ်ထားသည်များ ပါနိုင်သည်။ မြင်ရသည်ကိုသာ ဖော်ပြပြီး ဖတ်ခဲ့သည်၊ ရိုက်ခဲ့သည် သို့မဟုတ် လုပ်ခဲ့သည်ကို မဖော်ပြပါ။ စကားဝှက်နှင့် အခြားလျှို့ဝှက်ချက်များကို တတ်နိုင်သမျှ ဖုံးထားသည်။ မျက်နှာပြင် ဖော်ပြချက်များမှ ချန်ထားသည့်အရာများကို ဤစာသားထဲမှ မဖယ်ရှားပါ။

journal.cli.describe.stored.ocr.heading = { $clock } · { $category }

journal.cli.describe.usage.argument.unknown = usage: { $syntax }{ $line_break }{ $command }: အမှား: မသိသော ပေးသွင်းတန်ဖိုး: { $argument }

journal.cli.describe.usage.backfill.arguments = usage: { $syntax }{ $line_break }{ $command }: အမှား: မျက်နှာဒေတာ နောက်ကြောင်းပြန်ဖြည့်ရန် { $arguments } လိုသည်

journal.cli.describe.usage.backfill.budget = usage: { $syntax }{ $line_break }{ $command }: အမှား: မျက်နှာဒေတာ နောက်ကြောင်းပြန်ဖြည့်ရန် ပမာဏသည် သတ်မှတ်ဘောင် ကျော်နေသည်

journal.cli.describe.usage.backfill.desktop = usage: { $syntax }{ $line_break }{ $command }: အမှား: မျက်နှာဒေတာ နောက်ကြောင်းပြန်ဖြည့်ခြင်းကို ကွန်ပျူတာရှိ ဂျာနယ်တွင်သာ သုံးနိုင်သည်

journal.cli.describe.usage.describe.repeated = usage: { $syntax }{ $line_break }{ $command }: အမှား: { $describe_flag } ကို တစ်ကြိမ်ထက်ပို ပေးထားသည်

journal.cli.describe.usage.file.extra = usage: { $syntax }{ $line_break }{ $command }: အမှား: ဗီဒီယို ဖိုင်လမ်းကြောင်း တစ်ခုသာ ပေးနိုင်သည်

journal.cli.describe.usage.frames.repeated = usage: { $syntax }{ $line_break }{ $command }: အမှား: { $frames_only_flag } ကို တစ်ကြိမ်ထက်ပို ပေးထားသည်

journal.cli.describe.usage.help.extra = usage: { $syntax }{ $line_break }{ $command }: အမှား: { $help_flag } သည် အခြား ပေးသွင်းတန်ဖိုးများကို လက်မခံပါ

journal.cli.describe.usage.jobs.positive = usage: { $syntax }{ $line_break }{ $command }: အမှား: { $jobs_flag } အတွက် သုညထက်ကြီးသော ကိန်းပြည့် လိုသည်

journal.cli.describe.usage.jobs.repeated = usage: { $syntax }{ $line_break }{ $command }: အမှား: { $jobs_flag } ကို တစ်ကြိမ်ထက်ပို ပေးထားသည်

journal.cli.describe.usage.journal.path = usage: { $syntax }{ $line_break }{ $command }: အမှား: { $journal_flag } အတွက် ဖိုင်လမ်းကြောင်း လိုသည်

journal.cli.describe.usage.journal.repeated = usage: { $syntax }{ $line_break }{ $command }: အမှား: { $journal_flag } ကို တစ်ကြိမ်ထက်ပို ပေးထားသည်

journal.cli.describe.usage.mode.required = usage: { $syntax }{ $line_break }{ $command }: အမှား: { $frames_only_flag } သို့မဟုတ် { $describe_flag } တစ်ခုတည်း လိုသည်

journal.cli.describe.usage.redo.mode = usage: { $syntax }{ $line_break }{ $command }: အမှား: { $redo_flag } အတွက် { $describe_flag } လိုသည်

journal.cli.describe.usage.redo.repeated = usage: { $syntax }{ $line_break }{ $command }: အမှား: { $redo_flag } ကို တစ်ကြိမ်ထက်ပို ပေးထားသည်

journal.cli.describe.usage.registry.extra = usage: { $syntax }{ $line_break }{ $command }: အမှား: { $category_registry_flag } သည် အခြား ပေးသွင်းတန်ဖိုးများကို လက်မခံပါ

journal.cli.describe.usage.version.extra = usage: { $syntax }{ $line_break }{ $command }: အမှား: { $version_flag } သည် အခြား ပေးသွင်းတန်ဖိုးများကို လက်မခံပါ

journal.cli.grab.alternatives.days = ရရှိနိုင်သော ရက်များ (အနီးဆုံး 5 ခု):

journal.cli.grab.alternatives.screens = { $day }/{ $stream }/{ $segment } တွင် ရရှိနိုင်သော မျက်နှာပြင်များ:

journal.cli.grab.alternatives.segments = { $day }/{ $stream } တွင် ရရှိနိုင်သော အပိုင်းများ:

journal.cli.grab.alternatives.streams = ရက် { $day } တွင် ရရှိနိုင်သော ဆက်တိုက်ဝင်လာသည့် ဒေတာ:

journal.cli.grab.error.captured.not.analyzed = { $segment } ရှိ မျက်နှာပြင် { $screen } တွင် ဗီဒီယိုရှိသော်လည်း ခွဲခြမ်းစိတ်ဖြာမှု မရှိပါ

journal.cli.grab.error.day.not.found = ရက် { $day } မတွေ့ပါ

journal.cli.grab.error.decode.failed.ids = ဤ ID များ၏ ပုံကွက်ကို ဒီကုဒ် မလုပ်နိုင်ပါ: { $ids }

journal.cli.grab.error.decode.invalid.rgb = ဗီဒီယိုကို ဒီကုဒ် မလုပ်နိုင်ပါ: RGB ပုံကွက် မမှန်ပါ

journal.cli.grab.error.decode.no.video = ဗီဒီယိုကို ဒီကုဒ် မလုပ်နိုင်ပါ: ဗီဒီယို ဆက်တိုက်ဒေတာ မပါပါ

journal.cli.grab.error.decode.video = ဗီဒီယိုကို ဒီကုဒ် မလုပ်နိုင်ပါ: { $error }

journal.cli.grab.error.decoder.init = ဗီဒီယို ဒီကုဒ်စနစ်ကို မစတင်နိုင်ပါ: { $error }

journal.cli.grab.error.force.requires.out = { $force_flag } အတွက် { $out_flag } လိုသည်

journal.cli.grab.error.frame.id.positive = ပုံကွက် ID များသည် သုညထက်ကြီးသော ကိန်းပြည့်များ ဖြစ်ရမည်: '{ $token }' ရသည်

journal.cli.grab.error.frame.id.unique = ပုံကွက် ID များ မထပ်ရပါ: { $frame_id }

journal.cli.grab.error.frame.not.found = { $segment } ရှိ { $screen } တွင် ပုံကွက် ID { $frame_id } မတွေ့ပါ

journal.cli.grab.error.invalid.frame.id = ပုံကွက် ID မမှန်ပါ

journal.cli.grab.error.invalid.level4 = အဆင့် 4 ဒေတာ မမှန်ပါ

journal.cli.grab.error.invalid.level5a = အဆင့် 5a ဒေတာ မမှန်ပါ

journal.cli.grab.error.invalid.render.payload = ပြသရန် ဒေတာ မမှန်ပါ

journal.cli.grab.error.invalid.segment.key = အပိုင်း { $segment } သည် မှန်ကန်သော { $format } ကီး မဟုတ်ပါ

journal.cli.grab.error.io = { $path } ကို ဝင်၍မရပါ: { $error }

journal.cli.grab.error.legacy.schema = မျက်နှာပြင်ဖိုင်သည် frame_id မပါမီ ဒေတာဖွဲ့စည်းပုံကို သုံးသည်၊ ပုံကွက် ရွေး၍မရပါ

journal.cli.grab.error.multiple.ids.require.out = ပုံကွက် ID တစ်ခုထက်ပိုလျှင် { $out_flag } လိုသည်

journal.cli.grab.error.out.exists = ထုတ်မည့် ဖိုင်လမ်းကြောင်း ရှိပြီးသား ({ $force_flag } ကို သုံးပါ): { $paths }

journal.cli.grab.error.out.extension = { $out_flag } သည် { $extensions } ဖြင့် အဆုံးသတ်ရမည်

journal.cli.grab.error.out.filename = ထုတ်မည့် ဖိုင်လမ်းကြောင်းတွင် မှန်ကန်သော ဖိုင်အမည် မပါပါ

journal.cli.grab.error.out.requires.five.tokens = { $out_flag } အတွက် day stream segment screen နှင့် frame-id လိုသည်

journal.cli.grab.error.save.image = ပုံကို မသိမ်းနိုင်ပါ: { $error }

journal.cli.grab.error.screen.not.found = { $day }/{ $stream }/{ $segment } တွင် မျက်နှာပြင် { $screen } မတွေ့ပါ

journal.cli.grab.error.segment.not.found = { $day }/{ $stream } တွင် အပိုင်း { $segment } မတွေ့ပါ
journal.cli.grab.error.segment.two.folders = အပိုင်း { $segment } အတွက် { $day } တွင် ဖိုင်တွဲ နှစ်ခု ရှိပြီး နှစ်ခုစလုံးတွင် မျက်နှာပြင်များ ရှိသည်။ သင် မည်သည့်တစ်ခုကို လိုချင်သည်ကို grab မသိနိုင်သဖြင့် တစ်ခုကို တိုက်ရိုက် ဖွင့်ပါ:

journal.cli.grab.error.stream.not.found = ရက် { $day } တွင် ဆက်တိုက်ဝင်လာသည့် ဒေတာ { $stream } မတွေ့ပါ

journal.cli.grab.error.timestamp.finite = အချိန်အမှတ်သည် အဆုံးရှိသော ကိန်း ဖြစ်ရမည်

journal.cli.grab.error.timestamp.invalid = အချိန်အမှတ် မမှန်ပါ

journal.cli.grab.error.timestamp.range = အချိန်အမှတ် သတ်မှတ်ဘောင် ကျော်နေသည်

journal.cli.grab.error.too.many.tokens = grab သည် နေရာအလိုက် အဝင်တန်ဖိုး 5 ခုအထိ လက်ခံသည်: day stream segment screen frame-id

journal.cli.grab.error.unsupported.level = ထုတ်ပြမှု အဆင့်ကို မပံ့ပိုးပါ

journal.cli.grab.error.unsupported.level.named = ထုတ်ပြမှု အဆင့်ကို မပံ့ပိုးပါ: { $level }

journal.cli.grab.error.video.missing = { $segment } ရှိ မျက်နှာပြင် { $screen } အတွက် မူရင်းဗီဒီယို မတွေ့ပါ

journal.cli.grab.error.video.missing.with.reason = { $reason }၊ ဆက်စပ်အချက်အလက်ကိုသာ { $command } ဖြင့် ကြည့်နိုင်သေးသည်

journal.cli.grab.frame.note.error = အမှား: { $text }

journal.cli.grab.header.abs.time = abs_time

journal.cli.grab.header.connector = ချိတ်ဆက်ပေါက်

journal.cli.grab.header.day = ရက်

journal.cli.grab.header.end = ဆုံးချိန်

journal.cli.grab.header.frame.id = frame_id

journal.cli.grab.header.frames.analyzed = frames_analyzed

journal.cli.grab.header.notes = မှတ်စုများ

journal.cli.grab.header.position = နေရာ

journal.cli.grab.header.primary = primary

journal.cli.grab.header.screen = မျက်နှာပြင်

journal.cli.grab.header.screens = မျက်နှာပြင်များ

journal.cli.grab.header.segment = အပိုင်း

journal.cli.grab.header.segments = အပိုင်းများ

journal.cli.grab.header.start = စချိန်

journal.cli.grab.header.status = အခြေအနေ

journal.cli.grab.header.stream = ဆက်တိုက်ဝင်လာသည့် ဒေတာ

journal.cli.grab.header.streams = ဆက်တိုက်ဝင်လာသည့် ဒေတာများ

journal.cli.grab.header.timestamp = အချိန်အမှတ်

journal.cli.grab.level4.empty = ဤမျက်နှာပြင် ခွဲခြမ်းချက်တွင် သတ်မှတ်ချက်ပြည့် ပုံကွက် မရှိပါ။

journal.cli.grab.level4.footer = စစ်ရန်:             { $inspect_command }{ $line_break }တစ်ကွက် သိမ်းရန်:    { $save_one_command }{ $line_break }အများကြီး သိမ်းရန်: { $save_many_command }{ $line_break }{ $line_break }ပုံကွက် ထုတ်ယူပုံ:{ $line_break }  ပုံကွက်များ သိမ်းရန် grab သည် ဗီဒီယိုကို အစမှ သင်တောင်းသော အမြင့်ဆုံး{ $line_break }  frame_id အထိ ဒီကုဒ်လုပ်သည်။ 7,12,23 ကို တစ်ကြိမ်တည်း သိမ်းခြင်းသည် 23{ $line_break }  တစ်ခုတည်း သိမ်းသကဲ့သို့ပင် ပုံကွက် အရေအတွက် တူညီစွာ ဒီကုဒ်လုပ်သည်။ မျက်နှာပြင်တူမှ ပုံကွက်များကို အတူတကွ တောင်းပါ။{ $line_break }  ပုံကွက်အများကြီး သိမ်းသည့်တိုင် PATH အတွက် ပုံဖိုင်အမည်တစ်ခုကို သုံးပါ။

journal.cli.grab.level4.legacy = ပုံကွက် 0 ကွက် ခွဲခြမ်းထားသည်: ဖိုင်သည် frame_id မပါမီ ဒေတာဖွဲ့စည်းပုံကို သုံးသည်

journal.cli.grab.level4.missing.video = သိမ်း၍မရပါ: { $reason }။{ $line_break }အထက်ရှိ ပုံကွက် ဆက်စပ်အချက်အလက်ကို ဖတ်နိုင်သေးသည်။{ $line_break }{ $line_break }စစ်ရန်: { $command }

journal.cli.grab.level5a.footer = သိမ်းရန်: { $save_command }{ $line_break }အစုလိုက်: { $batch_command }

journal.cli.grab.level5a.frame = ပုံကွက်: { $value }

journal.cli.grab.level5a.jsonl = JSONL: { $value }

journal.cli.grab.level5a.notes = မှတ်စုများ: { $value }

journal.cli.grab.level5a.screen = မျက်နှာပြင်: { $value }

journal.cli.grab.level5a.time = အချိန်: { $value }

journal.cli.grab.level5a.video = ဗီဒီယို: { $value }

journal.cli.grab.missing.reason.offload = အရန်မိတ္တူ ကူးပြီးနောက် မူရင်းဗီဒီယိုကို ဖျက်ခဲ့သည်

journal.cli.grab.missing.reason.owner = မူရင်းဗီဒီယိုကို ဖျက်ခဲ့သည်

journal.cli.grab.missing.reason.policy = သိမ်းထားမှု ဆက်တင်များက မှတ်ပြီးနောက် မူရင်းဗီဒီယိုကို ဖျက်ခဲ့သည်

journal.cli.grab.missing.reason.trash = မူရင်းဗီဒီယို အမှိုက်ပုံးတွင် ရှိသည်၊ ဆက်တင်များမှ ပြန်လည်ရယူနိုင်သည်

journal.cli.grab.missing.reason.unknown = ဂျာနယ်တွင် မူရင်းဗီဒီယို မရှိတော့ပါ

journal.cli.grab.next = ဆက်ရန်: { $command }

journal.cli.grab.saved = သိမ်းပြီး { $path }

journal.cli.grab.status.analyzed = ခွဲခြမ်းပြီး

journal.cli.grab.status.captured = ဗီဒီယို သိမ်းပြီး၊ ခွဲခြမ်းစိတ်ဖြာမှု မရှိပါ

journal.cli.grab.status.missing.offload = ခွဲခြမ်းပြီး၊ အရန်မိတ္တူ ကူးပြီးနောက် မူရင်းဗီဒီယိုကို ဖျက်ခဲ့သည်

journal.cli.grab.status.missing.owner = ခွဲခြမ်းပြီး၊ မူရင်းဗီဒီယိုကို ဖျက်ခဲ့သည်

journal.cli.grab.status.missing.policy = ခွဲခြမ်းပြီး၊ သိမ်းထားမှု ဆက်တင်များက မှတ်ပြီးနောက် မူရင်းဗီဒီယိုကို ဖျက်ခဲ့သည်

journal.cli.grab.status.missing.trash = ခွဲခြမ်းပြီး၊ မူရင်းဗီဒီယို အမှိုက်ပုံးတွင် ရှိသည်

journal.cli.grab.status.missing.unknown = ခွဲခြမ်းပြီး၊ ဂျာနယ်တွင် မူရင်းဗီဒီယို မရှိတော့ပါ

journal.cli.maintenance.backup.erase = အရန်မိတ္တူမှ ဖျက်ခြင်း: { $state } { $removed_field }{ $removed } { $shared_field }{ $shared } { $staying_field }{ $staying } { $unreached_field }{ $unreached } { $pending_field }{ $pending }

journal.cli.maintenance.backup.erase.error.detail = အရန်မိတ္တူမှ ဖျက်ခြင်း: အမှား { $reason_field }{ $reason } { $detail_field }{ $detail }

journal.cli.maintenance.backup.erase.reason = အရန်မိတ္တူမှ ဖျက်ခြင်း: { $state } { $removed_field }{ $removed } { $shared_field }{ $shared } { $staying_field }{ $staying } { $unreached_field }{ $unreached } { $pending_field }{ $pending } { $reason_field }{ $reason }

journal.cli.maintenance.backup.paused = အရန်သိမ်းခြင်း: ကျော်ထားသည်။ အရန်သိမ်းမှုကို ဆိုင်းထားသဖြင့် ဘာမျှ မလုပ်ခဲ့ပါ။ ဆက်လုပ်ရန် `{ $resume }` ကို လုပ်ဆောင်ပါ။

journal.cli.maintenance.backup.prune.error.detail = အရန်မိတ္တူ အဟောင်းရှင်းခြင်း: အမှား { $reason_field }{ $reason } { $detail_field }{ $detail }

journal.cli.maintenance.backup.prune.paused = အရန်မိတ္တူ အဟောင်းရှင်းခြင်း: ကျော်ထားသည်။ အရန်သိမ်းမှုကို ဆိုင်းထား၍ ဘာမျှ မလုပ်ခဲ့ပါ။ ဆက်လုပ်ရန် `{ $resume }` ကို သုံးပါ။


journal.cli.maintenance.backup.unavailable = အရန်သိမ်း ထိန်းသိမ်းမှု ဝန်ဆောင်မှုများ သုံး၍မရပါ။

journal.cli.maintenance.backup.usage.offload = usage: { $command } { $id }{ $options }{ $line_break }{ $command } { $id }: အမှား: မသိသော ပေးသွင်းတန်ဖိုးများ: { $args }

journal.cli.maintenance.backup.usage.routine = usage: { $command } { $id }{ $options }{ $line_break }{ $command } { $id }: အမှား: မသိသော ပေးသွင်းတန်ဖိုးများ: { $args }

journal.cli.maintenance.backup.verify.error.detail = အရန်မိတ္တူ စစ်ဆေးခြင်း: အမှား { $reason_field }{ $reason } { $detail_field }{ $detail }

journal.cli.maintenance.backup.verify.paused = အရန်မိတ္တူ စစ်ဆေးခြင်း: ကျော်ထားသည်။ အရန်သိမ်းမှုကို ဆိုင်းထားသဖြင့် ဘာမျှ မလုပ်ခဲ့ပါ။ ဆက်လုပ်ရန် `{ $resume }` ကို လုပ်ဆောင်ပါ။

journal.cli.maintenance.description.backup.erase = ရွေးထားလျှင် ဖျက်ခဲ့သည့်အရာကို အရန်မိတ္တူများထဲမှပါ ဖယ်ရှားပါ။

journal.cli.maintenance.description.backup.offload = အရန်သိမ်းပြီး အတည်ပြုထားသည့် မူရင်းမီဒီယာကို ရွှေ့သိမ်းပါ။

journal.cli.maintenance.description.backup.prune = ကုဒ်ဝှက်ထားသည့် အရန်မိတ္တူ သိမ်းထားမှု မူဝါဒကို သုံးပါ။

journal.cli.maintenance.description.backup.run = ကုဒ်ဝှက်ထားသည့် အရန်မိတ္တူ သိမ်းပါ။

journal.cli.maintenance.description.backup.verify = ကုဒ်ဝှက်ထားသည့် အရန်မိတ္တူ ပြန်ဖတ်နိုင်မှုကို စစ်ပါ။

journal.cli.maintenance.description.faces.backfill = ယခင်အစည်းအဝေးများ အပါအဝင် အစည်းအဝေးများမှ ပရိုဖိုင်ပုံ အကြံပြုချက်များ မွမ်းမံပါ။

journal.cli.maintenance.description.health.mark.raw = ဖယ်ရှားနိုင်သည့် မူရင်းမီဒီယာကို စာရင်းပြပါ။

journal.cli.maintenance.description.health.prune.logs = လုပ်ဆောင်မှု မှတ်တမ်းအဟောင်းများ ရှင်းပါ။

journal.cli.maintenance.description.retention.owner.voice.originals = "အခြားသူများ၏ အသံများကို ချန်ထား" ဖွင့်ထားစဉ် စီမံခဲ့သည့် မကြာသေးမီ အသံဖိုင်များ၏ မူရင်းအသံကို အပြီးဖျက်ပါ။

journal.cli.maintenance.description.speakers.backfill.labels = ပြောသူ အညွှန်းမပါသေးသော အသံတွင် မော်ဒယ်မသုံးဘဲ ပြောသူအမည် သတ်မှတ်ပါ။

journal.cli.maintenance.description.speakers.backfill.pool = စာသားပြောင်းပြီးသော အသံမှ အသံစာရင်းကို ဖြည့်ပြီး ကိုယ်ပိုင်အသံကို ရှာပါ။

journal.cli.maintenance.description.speakers.candidate.pair.suggestions = အကြံပြုချက်များ မြင်ကွင်းအတွက် လူတစ်ဦးတည်း၏ အသံဖြစ်နိုင်သည့် အသံအတွဲများကို ရှာပါ။

journal.cli.maintenance.description.speakers.consolidate.pool = လူတစ်ဦးတည်း၏ အသံဟု ထင်ရသည့် အမည်မပေးရသေးသော အသံများကို ပေါင်းစည်းပါ။

journal.cli.maintenance.description.speakers.discover.voices = ပြန်ပေါ်လာသည့် အသံများ ရှာဖွေမှု ယာယီမှတ်သားချက်ကို မွမ်းမံပါ။

journal.cli.maintenance.description.speakers.name.variants = အကြံပြုချက်များအတွက် ပြောသူအမည် မူကွဲများ ရှာပါ။

journal.cli.maintenance.description.trash.erase = ရပ်သွား၍ မပြီးခဲ့သော အမှိုက်ပုံးအဆင့်များကို အပြီးလုပ်ပြီး သတ်မှတ်ရက် ပြည့်သည့်အရာကို ဖျက်ပါ။

journal.cli.maintenance.face.generation = မျက်နှာဒေတာ နောက်ကြောင်းပြန်ဖြည့်ရန် ထုတ်လုပ်ခွင့် မရပါ

journal.cli.maintenance.face.log.cache = မျက်နှာ နောက်ကြောင်းပြန်ဖြည့် စစ်ဆေးချက် ယာယီသိမ်းမှု မသိမ်းခဲ့ပါ: { $detail }

journal.cli.maintenance.face.log.deferred = မျက်နှာ ပါဝင်မှု ပြန်လည်ရယူခြင်းကို ဆိုင်းထားသည်: { $detail }

journal.cli.maintenance.face.log.failed = မျက်နှာဒေတာ နောက်ကြောင်းပြန်ဖြည့်၍မရပါ: { $detail }

journal.cli.maintenance.face.priority = မျက်နှာ မှတ်တမ်း ဦးစားပေးအဆင့် မရနိုင်ပါ: { $error }

journal.cli.maintenance.face.reconciliation = မျက်နှာ အချက်အလက် ပြန်ညှိခြင်း: { $error }

journal.cli.maintenance.health.config.days = { $field } သည် သုညထက်ကြီးသော ကိန်းပြည့် ဖြစ်ရမည်

journal.cli.maintenance.health.config.enabled = { $field } သည် boolean ဖြစ်ရမည်

journal.cli.maintenance.health.keep = { $routine }: သိမ်းထားမှု ဆက်တင်များအရ မူရင်းမီဒီယာအားလုံးကို သိမ်းထားသည်။

journal.cli.maintenance.health.mark.entry = { $indent }{ $id }: { $reason }

journal.cli.maintenance.health.mark.refused = { $routine }: အချို့အရာများကို စာရင်းမပြနိုင်ပါ:

journal.cli.maintenance.health.mark.unavailable = { $routine }: စာရင်း မပြုလုပ်နိုင်ပါ: { $error }

journal.cli.maintenance.health.prune.args.missing = usage: { $command } { $syntax }{ $line_break }{ $command }: အမှား: { $flag } အတွက် တန်ဖိုးတစ်ခု လိုသည်

journal.cli.maintenance.health.prune.args.unexpected = usage: { $command } { $syntax }{ $line_break }{ $command }: အမှား: မသိသော ပေးသွင်းတန်ဖိုးများ: { $value }

journal.cli.maintenance.health.prune.halted = { $routine }: { $message }

journal.cli.maintenance.health.prune.missing = ဂျာနယ် ဖိုင်လမ်းညွှန်ကို သုံး၍မရပါ

journal.cli.maintenance.health.prune.queue = လုပ်ဆောင်မှု မှတ်တမ်းတစ်ခု ဖယ်ရှားပြီးသော်လည်း ရှာဖွေမှု အပ်ဒိတ်ကို တန်းမစီနိုင်ပါ: { $error }

journal.cli.maintenance.health.prune.refused = { $routine }: အချို့ မှတ်တမ်းများကို မရှင်းနိုင်ပါ: { $summary }

journal.cli.maintenance.health.prune.refused.unnamed = { $routine }: အချို့ မှတ်တမ်းများကို မရှင်းနိုင်ပါ: သိမ်းထားမှု ကိရိယာက ထည့်သွင်းချက်ကို အမည်မဖော်ဘဲ ငြင်းပယ်သည်။

journal.cli.maintenance.health.prune.unavailable = { $routine }: မှတ်တမ်းများကို မရှင်းနိုင်ပါ: { $error }

journal.cli.maintenance.health.prune.undateable = { $indent }အမှား: ထည့်သွင်းချက်၏ သိမ်းထားမှုရက်ကို သတ်မှတ်၍မရပါ

journal.cli.maintenance.health.prune.unreadable = { $indent }အမှား: { $detail }

journal.cli.maintenance.health.unavailable = ဂျာနယ်၏ ထိန်းသိမ်းမှု ဝန်ဆောင်မှုများ သုံး၍မရပါ။

journal.cli.maintenance.health.usage = usage: { $command } { $id } { $syntax }{ $line_break }{ $command } { $id }: အမှား: မသိသော ပေးသွင်းတန်ဖိုးများ: { $args }

journal.cli.maintenance.help.list = usage: { $syntax }

journal.cli.maintenance.help.root = usage: { $syntax }

journal.cli.maintenance.help.run = usage: { $syntax }

journal.cli.maintenance.help.sync = usage: { $syntax }

journal.cli.maintenance.list.heading.description = ဖော်ပြချက်

journal.cli.maintenance.list.heading.every = တစ်ကြိမ်လျှင်

journal.cli.maintenance.list.heading.id = ID

journal.cli.maintenance.list.heading.runtime = အများဆုံး ကြာချိန်

journal.cli.maintenance.list.heading.status = အခြေအနေ

journal.cli.maintenance.list.status.divergent = ကွဲလွဲနေသည်

journal.cli.maintenance.list.status.missing = ပျောက်နေသည်

journal.cli.maintenance.list.status.nothere = မသက်ဆိုင်ပါ

journal.cli.maintenance.list.status.synced = ထပ်တူညှိပြီး

journal.cli.maintenance.missing.root = usage: { $syntax }{ $line_break }{ $command }: အမှား: အောက်ပါ ပေးသွင်းတန်ဖိုးများ လိုသည်: { $argument }

journal.cli.maintenance.missing.run = usage: { $syntax }{ $line_break }{ $command }: အမှား: အောက်ပါ ပေးသွင်းတန်ဖိုးများ လိုသည်: { $argument }

journal.cli.maintenance.retention.import.owed = ထည့်သွင်းထားသည့် အသံ ရှင်းလင်းမှု မပြီးပါ: { $error }

journal.cli.maintenance.retention.owed = ပိုင်ရှင်အသံ မူရင်းဖိုင် ရှင်းလင်းမှု မပြီးပါ: { $error }

journal.cli.maintenance.retention.summary = { $routine }: ဖျက်ပြီး { $deleted }၊ မှတ်ချက်မရှိဘဲ ဖျက်ပြီး { $deleted_unrecorded }၊ မရှိတော့ { $gone }၊ လုပ်ရန်ကျန် { $owed }၊ အပြီးသိမ်းထား { $refused }၊ သက်သေမပြနိုင် { $not_provable }၊ လုပ်ရန်မရှိ { $not_owed }၊ အလုပ်ရှိ၍ ကျော်ခဲ့ { $skipped }၊ ဖြစ်ရပ်ဖတ်မရ { $unknown }

journal.cli.maintenance.retention.usage = usage: { $id } သည် ပေးသွင်းတန်ဖိုး လက်မခံပါ။

journal.cli.maintenance.routine.unimplemented = { $count_quantity ->
   *[other] ထိန်းသိမ်းမှု အလုပ် { $id } ကို မထည့်ရသေးပါ (လွှဲပေးထားသော ပေးသွင်းတန်ဖိုး { $count } ခု)။
    }

journal.cli.maintenance.routine.unknown = မသိသော ထိန်းသိမ်းမှု အလုပ်: { $id }။ ရနိုင်သည့် အလုပ်များကို ကြည့်ရန် `{ $command }` ကို လုပ်ဆောင်ပါ။

journal.cli.maintenance.schedule.error = { $path } ကို ဖတ်ရာတွင် သို့မဟုတ် အပ်ဒိတ်လုပ်ရာတွင် အမှား: { $error }

journal.cli.maintenance.schedule.io = အချိန်ဇယား I/O မအောင်မြင်ပါ: { $detail }

journal.cli.maintenance.schedule.malformed = { $path } ရှိ အချိန်ဇယား သတ်မှတ်ချက် ပုံစံမှားနေသည်

journal.cli.maintenance.schedule.metadata = မသိသော အချိန်ဇယား ဆက်စပ်အချက်အလက် ကီးများ: { $keys }

journal.cli.maintenance.schedule.shape = { $path }: အချိန်ဇယား သတ်မှတ်ချက်သည် JSON object ဖြစ်ရမည်

journal.cli.maintenance.schedule.state.shape = { $path } ရှိ အချိန်ဇယား အခြေအနေသည် JSON object ဖြစ်ရမည်

journal.cli.maintenance.speakers.discovery.helper = ပြောသူ ရှာဖွေသည့် အကူစနစ် အဆင့် { $stage } တွင် မအောင်မြင်ပါ: { $reason }

journal.cli.maintenance.speakers.discovery.input = ပြောသူ ရှာ၍မရပါ: { $detail }

journal.cli.maintenance.speakers.error.owner.voice.look.failed = ပိုင်ရှင်အသံ ရှာ၍မရပါ: { $error }

journal.cli.maintenance.speakers.error.speaker.candidate.consolidation.failed = ပြောသူ ရွေးစရာများ စုစည်း၍မရပါ: { $error }

journal.cli.maintenance.speakers.error.speaker.candidate.pair.refresh.failed = ပြောသူ ရွေးစရာအတွဲများ မွမ်းမံ၍မရပါ: { $error }

journal.cli.maintenance.speakers.error.speaker.label.backfill.failed = ပြောသူ အညွှန်းများ နောက်ကြောင်းပြန်ဖြည့်၍မရပါ: { $error }

journal.cli.maintenance.speakers.error.speaker.name.variant.refresh.failed = ပြောသူ အမည်မူကွဲများ မွမ်းမံ၍မရပါ: { $error }

journal.cli.maintenance.speakers.not.admitted = ထိန်းသိမ်းမှု စတင်ချိန်တွင် ပြောသူ ရှာဖွေမှု ထုတ်လုပ်ခွင့် မရပါ

journal.cli.maintenance.speakers.usage.backfill.labels = usage: { $command }

journal.cli.maintenance.speakers.usage.backfill.pool = usage: { $command }

journal.cli.maintenance.speakers.usage.candidate.pair.suggestions = usage: { $command }

journal.cli.maintenance.speakers.usage.consolidate.pool = usage: { $command }

journal.cli.maintenance.speakers.usage.discover.voices = usage: { $command }

journal.cli.maintenance.speakers.usage.name.variants = usage: { $command }

journal.cli.maintenance.sync.added = ထည့်ပြီး: { $count }: { $ids }

journal.cli.maintenance.sync.added.empty = ထည့်ပြီး: 0

journal.cli.maintenance.sync.disabled = ပိတ်ထား: { $count }: { $ids }

journal.cli.maintenance.sync.disabled.empty = ပိတ်ထား: 0

journal.cli.maintenance.sync.divergent = ကွဲလွဲနေ: { $count }: { $ids }

journal.cli.maintenance.sync.divergent.empty = ကွဲလွဲနေ: 0

journal.cli.maintenance.sync.removed = ဖယ်ရှားပြီး: { $count }: { $ids }

journal.cli.maintenance.sync.removed.empty = ဖယ်ရှားပြီး: 0

journal.cli.maintenance.sync.synced = ထပ်တူညှိပြီး: { $count }: { $ids }

journal.cli.maintenance.sync.synced.empty = ထပ်တူညှိပြီး: 0

journal.cli.maintenance.sync.warning.disabled = သတိပေးချက်: { $id } အချိန်ဇယား ပိတ်ထားသည်၊ ဆက်ပိတ်ထားသည်

journal.cli.maintenance.sync.warning.divergent = သတိပေးချက်: { $id } အချိန်ဇယား ကွဲလွဲနေသည်၊ မပြောင်းဘဲ ထားသည်

journal.cli.maintenance.trash.erased = အမှိုက်ပုံး: ဖျက်ပြီး { $erased }၊ ပြီးဆုံး { $finished }၊ စောင့်ဆဲ { $waiting }၊ မအောင်မြင် { $failed }

journal.cli.maintenance.trash.error = အမှိုက်ပုံး: { $failure }

journal.cli.maintenance.trash.usage = usage: { $id } သည် ပေးသွင်းတန်ဖိုး လက်မခံပါ။

journal.cli.maintenance.usage.face = usage: { $syntax }{ $line_break }{ $command }: အမှား: မသိသော ပေးသွင်းတန်ဖိုးများ: မမျှော်လင့်သည့် မျက်နှာအချက်အလက် ပြန်ညှိမှု ပေးသွင်းတန်ဖိုးများ

journal.cli.maintenance.usage.unknown = usage: { $syntax }{ $line_break }{ $command }: အမှား: မသိသော ပေးသွင်းတန်ဖိုးများ: { $arguments }

journal.cli.offload.guidance.changed.retry = လုပ်ဆောင်နေစဉ် ဂျာနယ် ပြောင်းသွားသဖြင့် ရွှေ့သိမ်းမှု ရပ်သွားသည်။ ဤကွန်ပျူတာမှ ဘာမျှ မဖယ်ရှားထားပါ။ ထပ်လုပ်ပါ။

journal.cli.offload.guidance.changed.review = လုပ်ဆောင်နေစဉ် သင့်ဂျာနယ် ပြောင်းသွားသဖြင့် ရွှေ့သိမ်းမှု ရပ်သွားသည်။ ဤကွန်ပျူတာမှ ဘာမျှ မဖယ်ရှားခဲ့ပါ။ ဤကိစ္စအတွက် အကူအညီ ရယူပါ။

journal.cli.offload.guidance.clock = လုပ်ဆောင်မှု၏ နာရီကို အတည်မပြုနိုင်ပါ။

journal.cli.offload.guidance.journal = သင့်ဂျာနယ်၏ ဖိုင်တွဲကို အတည်မပြုနိုင်သဖြင့် ရွှေ့သိမ်းမှု ရပ်သွားသည်။ ပြန်လည် လုပ်ဆောင်ပါ။ ထပ်မံ ရပ်သွားပါက အကူအညီ ရယူပါ။

journal.cli.offload.guidance.platform = ဤစနစ်တွင် ရွှေ့သိမ်းမှု လုပ်ဆောင်၍မရပါ။

journal.cli.offload.guidance.start = ရွှေ့သိမ်းမှု မစတင်ခဲ့ပါ။

journal.cli.offload.guidance.tool = ထည့်သွင်းထားသည့် { $solstone } အမိန့်ကို ၎င်းနှင့်အတူ ပါလာသည့် အရန်သိမ်းကိရိယာဖြင့် သုံးပါ။

journal.cli.offload.guidance.unfinished = ရွှေ့သိမ်းမှု မပြီးမီ ရပ်သွားသည်။ သင့်အရန်မိတ္တူထဲရှိ မိတ္တူကို စစ်ဆေးမပြီးမချင်း မူရင်းဖိုင်ကို ဖယ်ရှားမည် မဟုတ်ပါ။ ပြန်လည် လုပ်ဆောင်ပါ။ ထပ်မံ ရပ်သွားပါက အကူအညီ ရယူပါ။

journal.cli.offload.stopped.archive.activity.busy = ရွှေ့သိမ်းမှု ရပ်သွားသည်: အခြား အရန်သိမ်းမှု သို့မဟုတ် ပြန်လည်ရယူမှု လုပ်နေသည်။

journal.cli.offload.stopped.archive.activity.unavailable = ရွှေ့သိမ်းမှု ရပ်သွားသည်: အရန်သိမ်းရန် သို့မဟုတ် ပြန်လည်ရယူရန် အလုပ်ကို မပြင်ဆင်နိုင်ပါ။

journal.cli.offload.stopped.archive.cancelled = ရွှေ့သိမ်းမှု ရပ်သွားသည်: စုစည်းသိမ်းဆည်းမှုကို ပယ်ဖျက်လိုက်သည်။

journal.cli.offload.stopped.archive.clock.changed = ရွှေ့သိမ်းမှု ရပ်သွားသည်: စုစည်းသိမ်းဆည်းမှု၏ နာရီ နောက်ပြန်သွားသည်။

journal.cli.offload.stopped.archive.configuration.changed = ရွှေ့သိမ်းမှု ရပ်သွားသည်: စုစည်းသိမ်းဆည်းမှု သတ်မှတ်ချက် ပြောင်းသွားသည်။

journal.cli.offload.stopped.archive.configuration.unavailable = ရွှေ့သိမ်းမှု ရပ်သွားသည်: စုစည်းသိမ်းဆည်းမှု သတ်မှတ်ချက်ကို မဖတ်နိုင်ပါ။

journal.cli.offload.stopped.archive.credentials.expired = ရွှေ့သိမ်းမှု ရပ်သွားသည်: စုစည်းသိမ်းဆည်းမှု အထောက်အထားများ သက်တမ်းကုန်သည်။

journal.cli.offload.stopped.archive.deadline.exceeded = ရွှေ့သိမ်းမှု ရပ်သွားသည်: စုစည်းသိမ်းဆည်းမှုအတွက် သတ်မှတ်အချိန် ပြည့်သွားသည်။

journal.cli.offload.stopped.archive.invalid.credential.expiry = ရွှေ့သိမ်းမှု ရပ်သွားသည်: စုစည်းသိမ်းဆည်းမှု အထောက်အထားများ၏ သက်တမ်းကုန်ချိန် မမှန်ပါ။

journal.cli.offload.stopped.archive.invalid.selection = ရွှေ့သိမ်းမှု ရပ်သွားသည်: စုစည်းသိမ်းဆည်းရန် အကြွင်းမဲ့ ဖိုင်လမ်းကြောင်း အနည်းဆုံးတစ်ခု ရွေးရမည်။

journal.cli.offload.stopped.archive.journal.identity.changed = ရွှေ့သိမ်းမှု ရပ်သွားသည်: ဂျာနယ်ကို အတည်မပြုနိုင်ပါ။

journal.cli.offload.stopped.archive.not.configured = ရွှေ့သိမ်းမှု ရပ်သွားသည်: စုစည်းဖိုင် အရန်သိမ်းရန် စီစဉ်မထားပါ။

journal.cli.offload.stopped.archive.repository.identity.changed = ရွှေ့သိမ်းမှု ရပ်သွားသည်: အရန်မိတ္တူ မကိုက်တော့ပါ။

journal.cli.offload.stopped.archive.repository.identity.invalid = ရွှေ့သိမ်းမှု ရပ်သွားသည်: အရန်မိတ္တူကို ခွဲခြား၍မရပါ။

journal.cli.offload.stopped.archive.snapshot.identity.invalid = ရွှေ့သိမ်းမှု ရပ်သွားသည်: စုစည်းသိမ်းဆည်းမှုက အခြေအနေမိတ္တူ၏ အထောက်အထား အပြည့်အစုံ မပေးပါ။

journal.cli.offload.stopped.archive.source.unavailable = ရွှေ့သိမ်းမှု ရပ်သွားသည်: ပြင်ဆင်ထားသည့် စုစည်းဖိုင်များကို အတည်မပြုနိုင်ပါ။

journal.cli.offload.stopped.archive.tool.unavailable = ရွှေ့သိမ်းမှု ရပ်သွားသည်: စုစည်းသိမ်းဆည်းရာ ကိရိယာတစ်ခု သုံး၍မရပါ။

journal.cli.offload.stopped.archive.unresolved.activity = ရွှေ့သိမ်းမှု ရပ်သွားသည်: ဂျာနယ်တွင် အရန်သိမ်းရန် သို့မဟုတ် ပြန်လည်ရယူရန် မပြီးသေးသော အလုပ်ရှိသည်။

journal.cli.offload.stopped.creation = ရွှေ့သိမ်းမှု ရပ်သွားသည်: အဆိုပြုချက်များ ပြုလုပ်ခြင်း မပြီးပါ။

journal.cli.offload.stopped.inputs.io = ရွှေ့သိမ်းမှု ရပ်သွားသည်: ဂျာနယ်ထဲရှိ ဖိုင်တစ်ခုကို ဖွင့်၍မရ သို့မဟုတ် ဖတ်၍မရပါ။

journal.cli.offload.stopped.inputs.space = ရွှေ့သိမ်းမှု ရပ်သွားသည်: ဤကွန်ပျူတာတွင် နေရာလွတ် မလုံလောက်ပါ ({ $available } လွတ်၊ { $required } လိုသည်)။

journal.cli.offload.stopped.native.start = ရွှေ့သိမ်းမှု ရပ်သွားသည်: စုစည်းသိမ်းဆည်းမှု စတင်ခြင်း လက်မခံပါ (အခြေအနေ { $status })။

journal.cli.offload.stopped.plan.incomplete = ရွှေ့သိမ်းမှု ရပ်သွားသည်: အဆိုပြုချက်များ ပြင်ဆင်ခြင်း မပြီးပါ။

journal.cli.offload.stopped.planning = ရွှေ့သိမ်းမှု ရပ်သွားသည်: ရွှေ့သိမ်းရန် အဆိုပြုချက်များ မပြင်ဆင်နိုင်ပါ။

journal.cli.offload.stopped.readback = ရွှေ့သိမ်းမှု ရပ်သွားသည်: အရန်မိတ္တူမှ မိတ္တူကို ပြန်ဖတ်၍မရပါ။

journal.cli.offload.stopped.readback.credentials.unavailable = ရွှေ့သိမ်းမှု ရပ်သွားသည်: စုစည်းဖိုင် ဖတ်ရန် အထောက်အထားများ သုံး၍မရပါ။

journal.cli.offload.stopped.readback.incomplete.discovery = ရွှေ့သိမ်းမှု ရပ်သွားသည်: စုစည်းဖိုင်ကို အဆင့်ဆင့် စစ်ရာတွင် အစိတ်အပိုင်း အားလုံး မပါပါ။

journal.cli.offload.stopped.readback.invalid.selection = ရွှေ့သိမ်းမှု ရပ်သွားသည်: ရွေးထားသော စုစည်းဖိုင် မမှန်ပါ။

journal.cli.offload.stopped.readback.native.failure = ရွှေ့သိမ်းမှု ရပ်သွားသည်: စုစည်းသိမ်းထားသည့် ဖိုင်ကို မပြင်ဆင်နိုင်ပါ။

journal.cli.offload.stopped.readback.not.configured = ရွှေ့သိမ်းမှု ရပ်သွားသည်: စုစည်းသိမ်းထားသည့် ဖိုင်များ ဖတ်ရန် စီစဉ်မထားပါ။

journal.cli.offload.stopped.readback.snapshot.node.unavailable = ရွှေ့သိမ်းမှု ရပ်သွားသည်: စုစည်းသိမ်းထားသည့် ဖိုင်ကို အတည်မပြုနိုင်ပါ။

journal.cli.offload.stopped.readback.target.root.changed = ရွှေ့သိမ်းမှု ရပ်သွားသည်: ဂျာနယ်ထဲတွင် ဖိုင်ကို မပြင်ဆင်နိုင်ပါ။

journal.cli.offload.stopped.readback.tool.changed = ရွှေ့သိမ်းမှု ရပ်သွားသည်: ထည့်သွင်းထားသော စုစည်းသိမ်းဆည်းရာ ကိရိယာ ပြောင်းသွားသည်၊ ထပ်စမ်းပါ။

journal.cli.offload.stopped.readback.tool.failed = ရွှေ့သိမ်းမှု ရပ်သွားသည်: စုစည်းဖိုင် ဖတ်သည့် အမိန့် မအောင်မြင်ပါ။

journal.cli.offload.stopped.readback.tool.unavailable = ရွှေ့သိမ်းမှု ရပ်သွားသည်: ထည့်သွင်းထားသော စုစည်းသိမ်းဆည်းရာ ကိရိယာ သုံး၍မရပါ။

journal.cli.offload.stopped.readback.unsupported = ရွှေ့သိမ်းမှု ရပ်သွားသည်: ဤစနစ်တွင် စုစည်းသိမ်းထားသည့် ဖိုင်များ ဖတ်၍မရပါ။

journal.cli.offload.stopped.readback.unsupported.backend = ရွှေ့သိမ်းမှု ရပ်သွားသည်: ဤအရန်သိမ်းရာတွင် စုစည်းသိမ်းထားသည့် ဖိုင်များ ဖတ်ခြင်းကို မပံ့ပိုးပါ။

journal.cli.offload.stopped.readback.unsupported.tool.version = ရွှေ့သိမ်းမှု ရပ်သွားသည်: ထည့်သွင်းထားသော စုစည်းသိမ်းဆည်းရာ ကိရိယာဗားရှင်းကို မပံ့ပိုးပါ။

journal.cli.offload.stopped.record = ရွှေ့သိမ်းမှု ရပ်သွားသည်: ရွှေ့သိမ်းမှု အချက်အလက်ကို မသိမ်းနိုင်ပါ။

journal.cli.offload.stopped.selection = ရွှေ့သိမ်းမှု ရပ်သွားသည်: ရွေးထားသည့် အသံနှင့် မျက်နှာပြင် ဖိုင်များကို အတည်မပြုနိုင်ပါ။

journal.cli.offload.stopped.temporary.copy = ရွှေ့သိမ်းမှု ရပ်သွားသည်: ယာယီမိတ္တူ မပြုလုပ်နိုင်ပါ။

journal.cli.offload.stopped.unfinished.work = ရွှေ့သိမ်းမှု ရပ်သွားသည်: ဂျာနယ်တွင် မပြီးသေးသော အလုပ်ရှိသည်။

journal.cli.reprocess.empty.range = ရက် { $day } မှ { $through } အထိ ဒေတာ မရှိပါ

journal.cli.reprocess.facet.classification = { $path }: ကဏ္ဍ ခွဲခြားမှု မမှန်ပါ

journal.cli.reprocess.facet.utf8 = { $encoding } မဟုတ်သော ကဏ္ဍ

journal.cli.reprocess.help = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $day_line }{ $line_break }{ $line_break }ဂျာနယ်ရှိ အတိတ်ရက်တစ်ရက်ကို ပြန်လည်စီမံလုပ်ဆောင်ရန် ပို့ပါ{ $line_break }{ $line_break }နေရာအလိုက် ပေးသွင်းတန်ဖိုးများ:{ $line_break }{ $day_column }{ $date_format } ပုံစံဖြင့် အတိတ်ရက်{ $line_break }{ $line_break }ရွေးချယ်စရာများ:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_9 }ဤအကူအညီကို ပြပြီး ထွက်ပါ{ $line_break }{ $indent_2 }{ $through_option }{ $gap_2 }ပါဝင်မည့် နောက်ဆုံးရက်ကို { $date_format } ပုံစံဖြင့် ပေးပါ{ $line_break }{ $syntax_continuation_13 }{ $line_break }{ $indent_2 }{ $unit_option }{ $gap_8 }မအောင်မြင်သော နေ့စဉ်လုပ်ဆောင်မှု အဆင့်တစ်ခုကို ပြန်စမ်းရန် တောင်းဆိုပါ{ $line_break }{ $indent_2 }{ $facet_option }{ $gap_6 }အဆင့်၏ ကဏ္ဍ၊ ကဏ္ဍရှိလျှင် ပေးရမည်{ $line_break }{ $indent_2 }{ $from_scratch_option }{ $gap_5 }အမှတ်အသားများ ထားလျက် တစ်နေ့လုံးကို အစမှ ပြန်လုပ်ပါ ({ $line_break }                     ရက်ကို မွမ်းမံပြီးဟု မမှတ်ပါ){ $line_break }{ $indent_2 }{ $mark_updated_option }{ $gap_5 }နေ့စဉ်လုပ်ဆောင်မှုက ရက်ကို ပြန်စီရန် ဒေတာအသစ်ရှိကြောင်း မှတ်ပြီး{ $line_break }                     တန်းစီအလုပ်ကို စတင်ရန် တောင်းဆိုပါ{ $line_break }{ $indent_2 }{ $owed_option }{ $gap_13 }ဘာမျှ မပို့ဘဲ ရက် သို့မဟုတ် ရက်အပိုင်းအခြားတွင် ကျန်နေသော{ $line_break }                     နေ့စဉ်ရလဒ်များနှင့် အကြောင်းရင်းများ ပြပါ{ $line_break }{ $indent_2 }{ $json_option }{ $gap_13 }{ $owed_flag } နှင့် တွဲသုံးလျှင် ရက်တိုင်း၏ အခြေအနေနှင့် အရေအတွက် ပြပါ:{ $line_break }                     အမှတ်အသားများ၊ အကျုံးဝင်မှု၊ ရှိပြီးနေ့စဉ်ရလဒ် အရေအတွက်နှင့်{ $line_break }                     အကြောင်းရင်းအလိုက် ကျန်ရလဒ် အရေအတွက်{ $line_break }{ $indent_2 }{ $verbose_option }{ $gap_6 }အသေးစိတ် ရလဒ်ပြပါ{ $line_break }{ $indent_2 }{ $debug_option }{ $gap_8 }အမှားရှာရန် မှတ်တမ်းဖွင့်ပါ

journal.cli.reprocess.input.day = ရက် မမှန်ပါ: { $day }

journal.cli.reprocess.intent.busy = တောင်းဆိုထားသည့်ရက်ကို အခြား လုပ်ဆောင်စနစ်က ကိုင်တွယ်နေသည်

journal.cli.reprocess.intent.invalid.day = အလုပ်ရက် မမှန်ပါ

journal.cli.reprocess.intent.uncertain = အလုပ်တောင်းဆိုချက် ထုတ်ပြန်ပြီးမပြီး မသေချာပါ: { $outcome }

journal.cli.reprocess.intent.unrecognized = အလုပ်တောင်းဆိုချက်ကို မသိပါ

journal.cli.reprocess.native.arguments = စက်တွင်း { $binary } { $verb } မအောင်မြင်ပါ: ပေးသွင်းတန်ဖိုးများသည် { $encoding } ပုံစံ မမှန်ပါ

journal.cli.reprocess.no.data = ရက် { $day } အတွက် ဒေတာ မရှိပါ

journal.cli.reprocess.no.engine = မော်ဒယ် မရွေးရသေးပါ။ စဉ်းစားမှုတွင် တစ်ခုရွေးပြီး ထပ်စမ်းပါ

journal.cli.reprocess.owed.internal = { $flag } က အစီရင်ခံရုံသာ ဖြစ်သည်၊ { $function } ကို သုံးပါ

journal.cli.reprocess.owed.only = { $owed_flag } က အစီရင်ခံရုံသာ ဖြစ်သည်၊ ဘာမျှ မပို့ထားပါ

journal.cli.reprocess.past.only = reprocess ကို အတိတ်ရက်များအတွက်သာ သုံးနိုင်သည် (ယနေ့နှင့် နောင်ရက်ကို ပြန်လုပ်၍မရပါ)

journal.cli.reprocess.path.utf8 = { $encoding } မဟုတ်သော မူရင်းဖိုင်လမ်းကြောင်း

journal.cli.reprocess.range.plan = { $days_quantity ->
   *[other] { $segments_quantity ->
       *[other] အစမှ ပြန်လည်စီမံလုပ်ဆောင်မည့် အစီအစဉ်:{ $break }ဒေတာရှိသော ရက် { $days } ရက် (အပိုင်း { $segments } ပိုင်း) ကို တန်းစီမည်။ { $top } သို့မဟုတ် { $health } ဖြင့် တိုးတက်မှုကို ကြည့်နိုင်သည်။ ကြီးကြပ်စနစ် ပြန်စလျှင်လည်း တောင်းဆိုချက်များ ရှိနေမည်။ အစမှ ပြန်လုပ်၍ မပြီးနိုင်သည့်ရက်ကို ပုံမှန် ပြန်လည်စီမံလုပ်ဆောင်မှုဖြင့် အပြီးလုပ်မည်။{ $break }ဤရက်များအတွက် နာရီနှင့်ချီ ကြာနိုင်သည်။ အလုပ်တစ်ခုပြီးတိုင်း ယနေ့၏အလုပ်ကို ဦးစားပေးမည်။{ $break }ဆက်ရန် { $yes } ဖြင့် ပြန်လုပ်ပါ
    }
}

journal.cli.reprocess.range.saved = { $days_quantity ->
   *[other] { $segments_quantity ->
       *[other] ရက် { $days } ရက် (အပိုင်း { $segments } ပိုင်း) ကို အစမှ ပြန်လုပ်ရန် တောင်းဆိုချက်များ သိမ်းပြီး{ $break }အခြေအနေတွင် တိုးတက်မှုကို ကြည့်နိုင်သည်၊ ယနေ့၏အလုပ်ကို ဦးစားပေးမည်
    }
}

journal.cli.reprocess.record.invalid = နေ့စဉ် လုပ်ငန်းအဆင့် အချက်အလက် ပုံစံမှားနေသည်: အဆင့်၏ အထောက်အထား မမှန်ပါ

journal.cli.reprocess.record.io = I/O အမှား: { $cause }

journal.cli.reprocess.record.mismatch = နေ့စဉ် လုပ်ငန်းအဆင့် အချက်အလက် ပုံစံမှားနေသည်: { $path } တွင် အထောက်အထား မကိုက်ပါ။ { $expected } အစား { $found } တွေ့သည်

journal.cli.reprocess.retry.accepted = ဤနေ့စဉ်ရလဒ်ကို လက်ခံပြီးသား ဖြစ်သည်

journal.cli.reprocess.retry.disabled = နေ့စဉ် သတ်မှတ်လုပ်ငန်းကို ပိတ်ထားပြီး ဖြစ်သည်

journal.cli.reprocess.retry.invalid.day = ပြန်စမ်းမည့် ရက် မမှန်ပါ

journal.cli.reprocess.retry.invalid.unit = ပြန်စမ်းမည့် လုပ်ငန်းအဆင့် မမှန်ပါ

journal.cli.reprocess.retry.missing = နေ့စဉ် လုပ်ငန်းအဆင့် ပျောက်နေသည်

journal.cli.reprocess.retry.missing.evidence = ဆိုင်းထားသည့် အထောက်အထား ပျောက်နေသည်

journal.cli.reprocess.retry.no.longer.held = အဆင့်ကို ဆိုင်းမထားတော့ပါ

journal.cli.reprocess.retry.not.daily = နေ့စဉ်အလုပ် မဟုတ်ပါ

journal.cli.reprocess.retry.state = ယခုအခြေအနေကို မဖြေရှင်းမချင်း ဤနေ့စဉ်အဆင့်ကို ပြန်စမ်း၍မရပါ

journal.cli.reprocess.schedule.lookback = နေ့စဉ် အချိန်ဇယား ပြန်ကြည့်ကာလသည် { $range } ဘောင်ကျော်နေသည်

journal.cli.reprocess.schema.missing = စကီးမား ညွှန်ကြားချက်၏ ဖိုင်လမ်းကြောင်း မရှိပါ

journal.cli.reprocess.schema.name = စကီးမားကို ဖိုင်အမည်ဖြင့် ပေးရမည်

journal.cli.reprocess.shape.invalid = { $path } ၏ ဖွဲ့စည်းပုံ မမှန်ပါ

journal.cli.reprocess.shape.object = ဖွဲ့စည်းပုံ တွဲဖိုင်သည် object မဟုတ်ပါ

journal.cli.reprocess.shape.written = ရေးထားသည့် မူရင်းဖွဲ့စည်းပုံ မမှန်ပါ: { $path }

journal.cli.reprocess.source.json.object = { $path } သည် { $encoding } object မဟုတ်ပါ

journal.cli.reprocess.source.line.error = { $path } စာကြောင်း { $line }: { $error }

journal.cli.reprocess.source.line.object = { $path } စာကြောင်း { $line } သည် object မဟုတ်ပါ

journal.cli.reprocess.source.symlink = နေ့စဉ် ရင်းမြစ်သည် သင်္ကေတလင့်ခ် ဖြစ်သည်: { $path }

journal.cli.reprocess.source.utf8 = { $encoding } မဟုတ်သော နေ့စဉ် ရင်းမြစ် ဖိုင်လမ်းကြောင်း

journal.cli.reprocess.submitted.mark.updated = { $day } အတွက် reprocess (mark-updated) တောင်းဆိုချက် ပို့ပြီး

journal.cli.reprocess.talent.overrides = { $path } ရှိ သတ်မှတ်လုပ်ငန်း အစားထိုး သတ်မှတ်ချက်များ မဖတ်နိုင်ပါ

journal.cli.reprocess.template.utf8 = { $encoding } မဟုတ်သော ပုံစံခွက်အမည်

journal.cli.reprocess.through.order = { $through_flag } သည် စရက်နှင့် တူရမည် သို့မဟုတ် နောက်ကျရမည်

journal.cli.reprocess.through.required = { $through_flag } အတွက် { $from_scratch_flag } လိုသည်

journal.cli.reprocess.unit.failed = အဆင့်ကို ပြန်လည်စီမံလုပ်ဆောင်၍ မရပါ: { $error }

journal.cli.reprocess.unit.saved = ရက် { $day } တွင် { $unit } ကို ပြန်စမ်းရန် တောင်းဆိုချက် သိမ်းပြီး

journal.cli.reprocess.usage.conflict = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $day_line }{ $line_break }{ $command }: အမှား: { $option } ကို { $previous } နှင့် တွဲမသုံးရပါ

journal.cli.reprocess.usage.missing.day = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $day_line }{ $line_break }{ $command }: အမှား: အောက်ပါ ပေးသွင်းတန်ဖိုးများ လိုသည်: { $positional }

journal.cli.reprocess.usage.missing.value = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $day_line }{ $line_break }{ $command }: အမှား: { $option } အတွက် တန်ဖိုးတစ်ခု လိုသည်

journal.cli.reprocess.usage.requires = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $day_line }{ $line_break }{ $command }: အမှား: { $option } အတွက် { $required } လိုသည်

journal.cli.reprocess.usage.unknown = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $day_line }{ $line_break }{ $command }: အမှား: မသိသော ပေးသွင်းတန်ဖိုးများ: { $arguments }

journal.cli.reprocess.waiting = တောင်းဆိုချက် သိမ်းပြီး၊ လုပ်ဆောင်ရန် နောက်ခံဝန်ဆောင်မှုကို { $start_command } ဖြင့် စတင်ပါ

journal.cli.retention.proposal.eligible = မူဝါဒအရ အကျုံးဝင်မှု: Eligible { $open_brace } anchor: { $anchor }, age_days: { $age_days }, period: Days({ $period_days }) { $close_brace }

journal.cli.retention.proposal.forever = မူဝါဒအရ အကျုံးဝင်မှု: KeptForever

journal.cli.retention.proposal.no.anchor = မူဝါဒအရ အကျုံးဝင်မှု: AnchorMissing { $open_brace } anchor: { $anchor } { $close_brace }

journal.cli.retention.proposal.unrecorded = အဆိုပြုချက် မသိမ်းမီ ဖယ်ရှားမှု မအောင်မြင်ပါ

journal.cli.retention.proposal.young = မူဝါဒအရ အကျုံးဝင်မှု: TooYoung { $open_brace } anchor: { $anchor }, age_days: { $age_days }, period: Days({ $period_days }) { $close_brace }

journal.cli.retention.recovery.activity.binding = ဂျာနယ်ကို စစ်၍မရသဖြင့် ယခုဖျက်ခြင်း ရပ်သွားသည်

journal.cli.retention.recovery.activity.busy = ဂျာနယ်က အခြားအလုပ် လုပ်နေသည်

journal.cli.retention.recovery.activity.hold = ဤဖယ်ရှားမှုကို မဆက်မီ အခြားဂျာနယ် အလုပ်တစ်ခုကို စစ်ဆေးရန်လိုသည်

journal.cli.retention.recovery.activity.reserved = ဤနေရာကို ဂျာနယ်အလုပ်အတွက် ချန်ထားသဖြင့် ဖယ်ရှား၍မရပါ

journal.cli.retention.recovery.path.directory = အသံဖိုင် ရှိရမည့်နေရာတွင် ဖိုင်တွဲရှိနေသည်

journal.cli.retention.recovery.path.invalid = ဤနေရာသည် ဂျာနယ်ထဲရှိ ဖိုင်တစ်ခုကို မညွှန်းပါ

journal.cli.retention.recovery.path.outside = ဂျာနယ်ထဲတွင် မရှိသဖြင့် ဤနေရာကို မပြောင်းထားပါ

journal.cli.retention.recovery.path.permission = ဖိုင်ကို ဖတ်၍မရ သို့မဟုတ် ဖယ်ရှား၍မရပါ။ များသောအားဖြင့် ခွင့်ပြုချက် ပြဿနာကြောင့် ဖြစ်သည်

journal.cli.retention.recovery.path.unavailable = ဖိုင်ကို ဖယ်ရှား၍မရပါ၊ ဂျာနယ်ကို မပြောင်းထားပါ

journal.cli.retention.recovery.record.prepare = ဤဖယ်ရှားမှုအတွက် အချက်အလက် ပြင်ဆင်၍မရပါ

journal.cli.retention.recovery.record.write = ဤဖယ်ရှားမှုအတွက် အချက်အလက် ရေး၍မရပါ

journal.cli.retention.recovery.segment.busy = အခြားပရိုဆက်စ်က ဤအပိုင်းကို လုပ်ဆောင်နေသည်

journal.cli.retention.recovery.segment.gone = ဤအပိုင်းကို ဖယ်ရှားပြီး ဖြစ်သည်

journal.cli.retention.recovery.segment.live.occupied = အပိုင်း၏ မူလနေရာတွင် အသစ်ရေးထားသဖြင့် ထပ်မရေးဘဲ အဟောင်းကို သီးသန့်ထားသည်

journal.cli.retention.recovery.segment.missing = ဂျာနယ်ထဲတွင် ဤအပိုင်း မရှိပါ

journal.cli.retention.recovery.segment.staged = ဤအပိုင်းကို ဖယ်ရှားနေဆဲဖြစ်ပြီး သီးသန့်ထားသည်။ ပြီးသည်အထိ အခြားအပိုင်းများနှင့်အတူ မပြပါ

journal.cli.retention.recovery.segment.unconfirmed = ဖယ်ရှားပြီးကြောင်း အတည်မပြုနိုင်သေးသဖြင့် ဖယ်ရှားပြီးဟု မပြပါ

journal.cli.retention.recovery.segment.unfinished = ဤအပိုင်းကို ယခင်ဖယ်ရှားခဲ့စဉ် မပြီးခဲ့ပါ။ ထပ်မစမ်းမီ အခြေအနေကို စစ်ဆေးရန်လိုသည်

journal.cli.retention.removal.uncertain = ဖျက်ခြင်း မပြီးဆုံးပါ သို့မဟုတ် အတည်မပြုနိုင်ပါ။ ပြန်စစ်ဖြေရှင်းရန် လိုသည်။

journal.cli.schedule.cell.disabled = ပိတ်ထားသည်

journal.cli.schedule.cell.invalid = မမှန်ပါ

journal.cli.schedule.cell.midnight = သန်းခေါင်

journal.cli.schedule.cell.never = မလုပ်ဆောင်ရသေးပါ

journal.cli.schedule.cell.now = ယခု

journal.cli.schedule.config = သတ်မှတ်ချက်: { $path }

journal.cli.schedule.empty = အချိန်ဇယား မသတ်မှတ်ရသေးပါ။{ $line_break }{ $line_break }အချိန်ဇယားများ ထည့်ရန်: { $path }

journal.cli.schedule.error.cmd.invalid = အချိန်ဇယား '{ $name }' တွင် cmd မမှန်ပါ

journal.cli.schedule.error.config.malformed = { $path } ရှိ အချိန်ဇယား သတ်မှတ်ချက် ပုံစံမှားနေသည်

journal.cli.schedule.error.config.not.object = { $path } ရှိ အချိန်ဇယား သတ်မှတ်ချက်သည် JSON object ဖြစ်ရမည်

journal.cli.schedule.error.config.unreadable = { $path } ရှိ အချိန်ဇယား သတ်မှတ်ချက်ကို ဖတ်၍မရပါ

journal.cli.schedule.error.entry.invalid = အချိန်ဇယား '{ $name }' သည် မှန်ကန်သော ထည့်သွင်းချက် မဟုတ်ပါ

journal.cli.schedule.error.state.malformed = { $path } ရှိ အချိန်ဇယားစနစ် အခြေအနေ ပုံစံမှားနေသည်

journal.cli.schedule.error.state.not.object = { $path } ရှိ အချိန်ဇယားစနစ် အခြေအနေသည် JSON object ဖြစ်ရမည်

journal.cli.schedule.error.state.unreadable = { $path } ရှိ အချိန်ဇယားစနစ် အခြေအနေကို ဖတ်၍မရပါ

journal.cli.schedule.header.cmd = အမိန့်

journal.cli.schedule.header.every = တစ်ကြိမ်လျှင်

journal.cli.schedule.header.last.run = နောက်ဆုံးလုပ်ဆောင်မှု

journal.cli.schedule.header.name = အမည်

journal.cli.schedule.header.next.due = နောက်တစ်ကြိမ်

journal.cli.schedule.tag.disabled = [ပိတ်ထားသည်]

journal.cli.schedule.weekly.friday = သောကြာ { $time }

journal.cli.schedule.weekly.monday = တနင်္လာ { $time }

journal.cli.schedule.weekly.saturday = စနေ { $time }

journal.cli.schedule.weekly.sunday = တနင်္ဂနွေ { $time }

journal.cli.schedule.weekly.thursday = ကြာသပတေး { $time }

journal.cli.schedule.weekly.tuesday = အင်္ဂါ { $time }

journal.cli.schedule.weekly.wednesday = ဗုဒ္ဓဟူး { $time }

journal.cli.segment.argument.missing = usage: { $syntax }{ $line_break }{ $command }: အမှား: အောက်ပါ ပေးသွင်းတန်ဖိုးများ လိုသည်: { $input }

journal.cli.segment.argument.unknown = usage: { $syntax }{ $line_break }{ $command }: အမှား: မသိသော ပေးသွင်းတန်ဖိုးများ: { $arguments }

journal.cli.segment.check.backward = နောက်ပြန် အစဉ်ဆက်

journal.cli.segment.check.chain.no.day = { $prev_day_key } မပါဘဲ { $prev_segment_key } သတ်မှတ်ထားသည်

journal.cli.segment.check.chain.no.successor = နောက်အပိုင်း မတွေ့ပါ၊ ဆက်တိုက်ဝင်လာသည့် ဒေတာ အဆုံးလည်း မဟုတ်ပါ

journal.cli.segment.check.chain.previous = ရှေ့အပိုင်း တွေ့သည်

journal.cli.segment.check.chain.start = ရှေ့အပိုင်း မရှိပါ

journal.cli.segment.check.chain.tail = ဆက်တိုက်ဝင်လာသည့် ဒေတာ အဆုံး

journal.cli.segment.check.content.empty = { $audio_file }၊ { $screen_file } သို့မဟုတ် { $browser_files } မရှိပါ

journal.cli.segment.check.content.present = အကြောင်းအရာ ဖိုင်များ ရှိသည်

journal.cli.segment.check.directory.absent = အပိုင်း ဖိုင်လမ်းညွှန် ပျောက်နေသည်

journal.cli.segment.check.directory.exists = ဖိုင်လမ်းညွှန် ရှိသည်

journal.cli.segment.check.directory.missing = ဖိုင်လမ်းညွှန် ပျောက်နေသည်

journal.cli.segment.check.forward = ရှေ့သို့ အစဉ်ဆက်

journal.cli.segment.check.index = အညွှန်း ရှိမရှိ

journal.cli.segment.check.index.absent = ဂျာနယ် အညွှန်း သုံး၍မရပါ

journal.cli.segment.check.index.error = ဂျာနယ် အညွှန်း အမှား: { $error } (လုပ်ဆောင်ရန်: { $index_command })

journal.cli.segment.check.index.missing = အပိုင်းကို အညွှန်းမသွင်းရသေးပါ

journal.cli.segment.check.index.present = အပိုင်းကို အညွှန်းသွင်းပြီး

journal.cli.segment.check.marker.exists = { $stream_file } ရှိသည်

journal.cli.segment.check.marker.invalid = { $stream_file } တွင် { $json_format } မမှန်ပါ

journal.cli.segment.check.marker.missing = { $stream_file } ပျောက်နေသည်

journal.cli.segment.check.marker.no.stream = { $stream_file } တွင် stream အကွက် မပါပါ

journal.cli.segment.check.marker.valid = { $stream_file } မှန်ကန်သည်

journal.cli.segment.check.next = နောက်အပိုင်း { $path }

journal.cli.segment.check.previous.missing = ရှေ့အပိုင်း { $path } ပျောက်နေသည်

journal.cli.segment.day.empty = ရက် { $day } အတွက် အပိုင်း မတွေ့ပါ

journal.cli.segment.guard.activity = ဤပြောင်းလဲမှုကို မဆက်မီ အခြားဂျာနယ် အလုပ်တစ်ခုကို စစ်ဆေးရန်လိုသည်

journal.cli.segment.guard.binding = ဂျာနယ်ကို စစ်၍မရသဖြင့် ဤပြောင်းလဲမှုကို ဆိုင်းထားသည်

journal.cli.segment.guard.reserved = ဤနေရာကို ဂျာနယ်အလုပ်အတွက် ချန်ထားသဖြင့် ပြောင်း၍မရပါ

journal.cli.segment.help.inspect = usage: { $syntax }{ $break }{ $break }နေရာအလိုက် ပေးသွင်းတန်ဖိုးများ:{ $break }{ $option_3 }အပိုင်း ဖိုင်လမ်းကြောင်း: { $example_path } (ဥပမာ{ $break }{ $syntax_line_4 }{ $break }{ $break }ရွေးချယ်စရာများ:{ $break }{ $option_7 }ဤအကူအညီကို ပြပြီး ထွက်ပါ{ $break }{ $option_8 }{ $json_format } ဖြင့် ထုတ်ပါ

journal.cli.segment.help.list = usage: { $syntax }{ $break }{ $syntax_line_1 }{ $break }{ $syntax_line_2 }{ $break }{ $break }နေရာအလိုက် ပေးသွင်းတန်ဖိုးများ:{ $break }{ $option_5 }{ $day_format } ပုံစံဖြင့် ရက်{ $break }{ $break }ရွေးချယ်စရာများ:{ $break }{ $option_8 }ဤအကူအညီကို ပြပြီး ထွက်ပါ{ $break }{ $option_9 }သတ်မှတ် ဆက်တိုက်ဝင်လာသည့် ဒေတာကိုသာ ပြပါ{ $break }{ $option_10 }{ $json_format } ဖြင့် ထုတ်ပါ

journal.cli.segment.help.move = usage: { $syntax }{ $break }{ $syntax_line_1 }{ $break }{ $syntax_line_2 }{ $break }{ $syntax_line_3 }{ $break }{ $break }နေရာအလိုက် ပေးသွင်းတန်ဖိုးများ:{ $break }{ $option_6 }အပိုင်း ဖိုင်လမ်းကြောင်း: { $example_path } (ဥပမာ{ $break }{ $syntax_line_7 }{ $break }{ $break }ရွေးချယ်စရာများ:{ $break }{ $option_10 }ဤအကူအညီကို ပြပြီး ထွက်ပါ{ $break }{ $option_11 }ရွှေ့မည့်ရက် ({ $day_format }){ $break }{ $option_12 }မူလကြာချိန်အတိုင်း အချိန်အသစ် ({ $time_format }){ $break }{ $option_13 }ဘာမျှ မပြောင်းဘဲ အစီအစဉ်ကို ပြပါ{ $break }{ $option_14 }လုပ်ဆောင်နေမှု အသေးစိတ်ကို ပြပါ

journal.cli.segment.help.top = usage: { $syntax }{ $break }{ $break }ဂျာနယ် အပိုင်းများကို စစ်ဆေးပြီး စီမံပါ{ $break }{ $break }နေရာအလိုက် ပေးသွင်းတန်ဖိုးများ:{ $break }{ $syntax_line_5 }{ $break }{ $option_6 }ရက်တစ်ရက်၏ အပိုင်းများကို စာရင်းပြပါ{ $break }{ $option_7 }အပိုင်း၏ ဆက်စပ်အချက်အလက်ကို ပြပါ{ $break }{ $option_8 }အပိုင်း ပြည့်စုံမှန်ကန်မှုကို စစ်ပါ{ $break }{ $option_9 }အပိုင်းကို အခြားရက် သို့မဟုတ် အချိန်သို့ ရွှေ့ပါ{ $break }{ $break }ရွေးချယ်စရာများ:{ $break }{ $option_12 }ဤအကူအညီကို ပြပြီး ထွက်ပါ{ $break }{ $option_13 }အသေးစိတ် ရလဒ်ပြပါ{ $break }{ $option_14 }အမှားရှာရန် မှတ်တမ်းဖွင့်ပါ

journal.cli.segment.help.verify = usage: { $syntax }{ $break }{ $syntax_line_1 }{ $break }{ $break }နေရာအလိုက် ပေးသွင်းတန်ဖိုးများ:{ $break }{ $option_4 }အပိုင်း ဖိုင်လမ်းကြောင်း: { $example_path }{ $break }{ $break }ရွေးချယ်စရာများ:{ $break }{ $option_7 }ဤအကူအညီကို ပြပြီး ထွက်ပါ{ $break }{ $option_8 }ရက်တစ်ရက်၏ အပိုင်းအားလုံးကို အတည်ပြုပါ{ $break }{ $option_9 }{ $json_format } ဖြင့် ထုတ်ပါ

journal.cli.segment.identity.default = အပိုင်းစာရင်း မပြပါ: အမည်ပေးထားသည့် ဆက်တိုက်ဝင်လာသည့် ဒေတာ ဖိုင်လမ်းညွှန် "{ $default_stream }" ကို အချက်အလက် ID အဖြစ် ရေး၍မရပါ: { $path }

journal.cli.segment.identity.duplicate = အပိုင်းစာရင်း မပြပါ: ဆက်တိုက်ဝင်လာသည့် ဒေတာ { $stream } ၏ ကီး { $key } ကို အပိုင်းတစ်ခုထက်ပို၍ သုံးထားသည်

journal.cli.segment.identity.encoding = အပိုင်းစာရင်း မပြပါ: အပိုင်း၏ ဖိုင်လမ်းကြောင်းကို { $encoding } ဖြင့် ဖော်ပြ၍မရပါ: { $path }

journal.cli.segment.identity.refused = အပိုင်းစာရင်း မပြပါ: { $detail }

journal.cli.segment.inspect.chain = အစဉ်ဆက်:

journal.cli.segment.inspect.events = { $quantity ->
   *[other] ဖြစ်ရပ်များ: ထည့်သွင်းချက် { $entries } ခု
}

journal.cli.segment.inspect.events.tracts = { $quantity ->
   *[other] ဖြစ်ရပ်များ: ထည့်သွင်းချက် { $entries } ခု ({ $tracts })
}

journal.cli.segment.inspect.files = ဖိုင်များ ({ $count }):

journal.cli.segment.inspect.index.error = အညွှန်း: အမှား ({ $error }) - လုပ်ဆောင်ရန်: { $index_command }

journal.cli.segment.inspect.index.missing = အညွှန်း: မသွင်းရသေးပါ

journal.cli.segment.inspect.index.unavailable = အညွှန်း: သုံး၍မရပါ

journal.cli.segment.inspect.indexed = { $quantity ->
   *[other] အညွှန်း: သွင်းပြီး (အပိုင်းငယ် { $chunks } ခု)
}

journal.cli.segment.inspect.next = နောက်: { $next }

journal.cli.segment.inspect.next.none = နောက်: (မရှိပါ)

journal.cli.segment.inspect.next.tail = နောက်: (အဆုံး)

journal.cli.segment.inspect.path = အပိုင်း: { $path }

journal.cli.segment.inspect.prev = ရှေ့: { $previous }

journal.cli.segment.inspect.prev.missing = ရှေ့: { $path } [ပျောက်နေသည်]

journal.cli.segment.inspect.prev.none = ရှေ့: (မရှိပါ)

journal.cli.segment.inspect.size = အရွယ်: { $size }

journal.cli.segment.inspect.stream = ဆက်တိုက်ဝင်လာသည့် ဒေတာ:  { $stream }

journal.cli.segment.inspect.stream.seq = ဆက်တိုက်ဝင်လာသည့် ဒေတာ:  { $stream } (အစဉ် { $sequence })

journal.cli.segment.inspect.talents = သတ်မှတ်လုပ်ငန်းများ ({ $count }):

journal.cli.segment.inspect.time = အချိန်:    { $range } ({ $seconds }s)

journal.cli.segment.list.heading.dur = ကြာချိန်

journal.cli.segment.list.heading.files = ဖိုင်များ

journal.cli.segment.list.heading.segment = အပိုင်း

journal.cli.segment.list.heading.size = အရွယ်

journal.cli.segment.list.heading.stream = ဆက်တိုက်ဝင်လာသည့် ဒေတာ

journal.cli.segment.list.heading.talents = သတ်မှတ်လုပ်ငန်းများ

journal.cli.segment.list.heading.time = အချိန်

journal.cli.segment.missing = အပိုင်း မတွေ့ပါ: { $path }

journal.cli.segment.move.day.format = { $to_day_flag } ပုံစံ မမှန်ပါ: { $to_day } ({ $date_format } လိုသည်)

journal.cli.segment.move.directory.created = ဖိုင်လမ်းညွှန် ဖန်တီးပြီး: { $path }

journal.cli.segment.move.directory.exists = ရွှေ့မည့်နေရာ { $destination } ရှိပြီး ဖြစ်သည်၊ ဘာမျှ မပြောင်းထားပါ

journal.cli.segment.move.directory.failed = အဆင့် 1 ဖိုင်လမ်းညွှန် မရွှေ့နိုင်ပါ: { $error }၊ မူရင်းနှင့် အညွှန်းကိုသာ ဆက်သုံးရမည်

journal.cli.segment.move.directory.moved = ဖိုင်လမ်းညွှန် ရွှေ့ပြီး: { $source } -> { $destination }

journal.cli.segment.move.dry = [အစမ်းလုပ်ဆောင်မှု] ဘာမျှ မပြောင်းထားပါ

journal.cli.segment.move.events.none = ပြန်ရေးရန် { $event_file } မရှိပါ

journal.cli.segment.move.events.rewritten = { $quantity ->
   *[other] { $event_file } တွင် စာကြောင်း { $count } ကြောင်း ပြန်ရေးပြီး (day: { $source_day }->{ $destination_day }, segment: { $source }->{ $destination })
}

journal.cli.segment.move.exists = အပိုင်း { $segment } သည် { $day }/{ $stream } တွင် ရှိပြီးသားဖြစ်သည်။ အခြားအချိန် သတ်မှတ်ရန် { $to_time_flag } ကို သုံးပါ။

journal.cli.segment.move.fail.ambiguous = { $quantity ->
   *[other] အဆင့် 3 ရွှေ့ပြီးနောက် ဆက်လာသည့်အပိုင်း ပြင်မှု မကိုက်ပါ: အစဉ်ဆက် မရှင်းပါ၊ ဆက်လာသည့်အပိုင်း { $count } ပိုင်း မပြင်ရသေးပါ
}

journal.cli.segment.move.fail.events = အဆင့် 2 ရွှေ့ပြီးနောက် ဖြစ်ရပ်များ ပြန်ရေးမှု မကိုက်ပါ: { $detail }

journal.cli.segment.move.fail.health.marker = အဆင့် 6 ရွှေ့ပြီးနောက် စနစ်ကျန်းမာရေး အမှတ်အသား မွမ်းမံမှု မကိုက်ပါ: { $detail }

journal.cli.segment.move.fail.search = အဆင့် 5 ရွှေ့ပြီးနောက် ရှာဖွေမှု အပ်ဒိတ် မကိုက်ပါ: အပ်ဒိတ်လုပ်ရန် တန်းစီ၍မရပါ: { $error }

journal.cli.segment.move.fail.successor = အဆင့် 3 ရွှေ့ပြီးနောက် ဆက်လာသည့်အပိုင်း ပြင်မှု မကိုက်ပါ: { $detail }

journal.cli.segment.move.fail.tail.locked = အဆင့် 4 ရွှေ့ပြီးနောက် ဒေတာအဆုံး ပြင်မှု မကိုက်ပါ: ဒေတာအချက်အလက်ကို သော့မခတ်နိုင်ပါ

journal.cli.segment.move.fail.tail.malformed = အဆင့် 4 ရွှေ့ပြီးနောက် ဒေတာအဆုံး ပြင်မှု မကိုက်ပါ: ဒေတာအချက်အလက် ပုံစံမှားနေသည်

journal.cli.segment.move.fail.tail.no.record = အဆင့် 4 ရွှေ့ပြီးနောက် ဒေတာအဆုံး ပြင်မှု မကိုက်ပါ: ဒေတာအချက်အလက် မရှိပါ၊ အထောက်အထားကို ပြန်မရေးထားပါ

journal.cli.segment.move.fail.tail.write = အဆင့် 4 ရွှေ့ပြီးနောက် ဒေတာအဆုံး ပြင်မှု မကိုက်ပါ: တစ်ကြိမ်တည်း အပြီးရေးခြင်း မအောင်မြင်ပါ

journal.cli.segment.move.markers.touched = စနစ်ကျန်းမာရေး အမှတ်အသားများ မွမ်းမံပြီး: { $days }

journal.cli.segment.move.no.duration = မူရင်းအပိုင်း၏ ကီးတွင် ကြာချိန် မပါပါ

journal.cli.segment.move.no.marker = မူရင်းအပိုင်းတွင် { $stream_file } မရှိပါ

journal.cli.segment.move.no.slot = ရက် { $to_day } တွင် { $destination_segment } အနီး အပိုင်းအတွက် နေရာလွတ် မရှိပါ

journal.cli.segment.move.plan = ရွှေ့မည်: { $source } -> { $destination }

journal.cli.segment.move.plan.ambiguous = { $quantity ->
   *[other] ပြင်မည့် ဆက်လာသည့်အပိုင်း: (မရှင်းပါ၊ ဆက်လာသည့် အပိုင်း { $count } ပိုင်း)
}

journal.cli.segment.move.plan.events = { $event_file } စာကြောင်းများ: { $count }

journal.cli.segment.move.plan.index = အညွှန်း အပိုင်းငယ်များ: { $chunks }

journal.cli.segment.move.plan.index.error = အညွှန်းဖတ်ရာတွင် အမှား: { $error } (ဖျက်ပြီး အညွှန်းပြန်သွင်းရန် ကြိုးစားမည်၊ လုပ်ဆောင်ရန်: { $index_command })

journal.cli.segment.move.plan.markers = စနစ်ကျန်းမာရေး အမှတ်အသားများ: { $source_day }၊ { $destination_day }

journal.cli.segment.move.plan.successor = ပြင်မည့် ဆက်လာသည့်အပိုင်း: { $path }

journal.cli.segment.move.plan.tail = ပြင်မည့် ဆက်လာသည့်အပိုင်း: (မရှိပါ - ဒေတာအဆုံး)

journal.cli.segment.move.running = ရွှေ့နေသည်...

journal.cli.segment.move.same = မူရင်းနှင့် ရွှေ့မည့်နေရာ တူနေသည်

journal.cli.segment.move.search.queued = ရှာဖွေမှု အပ်ဒိတ်များ တန်းစီပြီး

journal.cli.segment.move.stream.mismatch = ဆက်တိုက်ဝင်လာသည့် ဒေတာ မကိုက်ပါ: ဖိုင်လမ်းကြောင်းတွင် '{ $path_stream }'၊ { $stream_file } တွင် '{ $marker_stream }'

journal.cli.segment.move.stream.rebuilt = ဆက်တိုက်ဝင်လာသည့် ဒေတာ၏ အခြေအနေ ပြန်တည်ဆောက်ပြီး: { $stream }

journal.cli.segment.move.successor.none = ပြင်ရန် ဆက်လာသည့်အပိုင်း မရှိပါ (ဒေတာအဆုံး)

journal.cli.segment.move.successor.patched = ဆက်လာသည့်အပိုင်း { $path } ကို ပြင်ပြီး

journal.cli.segment.move.talents = { $command } က ထိခဲ့သည့်ရက်များ၏ နေ့စဉ် သတ်မှတ်လုပ်ငန်းများကို ပြန်လုပ်မည်

journal.cli.segment.move.time.format = { $to_time_flag } ပုံစံ မမှန်ပါ: { $time } ({ $time_format } လိုသည်)

journal.cli.segment.path.syntax = အပိုင်း ဖိုင်လမ်းကြောင်းသည် { $path_form } ပုံစံဖြစ်ရမည် (ဥပမာ { $example })

journal.cli.segment.relocation.deleted = အပိုင်းကို ပိုင်ရှင် ဖျက်ခဲ့သည်

journal.cli.segment.relocation.location = အပိုင်းနေရာသည် ရွှေ့ရန် စီစဉ်ထားသည့် နေရာနှင့် မကိုက်ပါ

journal.cli.segment.relocation.marker = အမှတ်အသားကို ဖတ်၍မရပါ

journal.cli.segment.status.pass = အောင်မြင်

journal.cli.segment.verify.day.result = { $quantity ->
   *[other] အနှစ်ချုပ်: စစ်ဆေးမှု { $passed }/{ $total } အောင်မြင်
}

journal.cli.segment.verify.input = { $verb } အတွက် အပိုင်း ဖိုင်လမ်းကြောင်း သို့မဟုတ် { $day_flag } လိုသည်

journal.cli.segment.verify.result = { $quantity ->
   *[other] စစ်ဆေးမှု { $passed }/{ $total } အောင်မြင်
}

journal.cli.share.activities = ရက် { $day } အတွက် { $facet } လုပ်ဆောင်ချက်များ ဖတ်၍မရပါ: { $detail }

journal.cli.share.activity.missing = ရက် { $day } တွင် { $facet } ၌ လုပ်ဆောင်ချက် '{ $activity }' မရှိပါ

journal.cli.share.activity.unmatched = လုပ်ဆောင်ချက် '{ $activity }' သည် { $person } နှင့် မကိုက်ပါ

journal.cli.share.facets = ကဏ္ဍများကို စာရင်းပြ၍မရပါ: { $detail }

journal.cli.share.failure = { $command }: { $detail }

journal.cli.share.help.match = usage: { $syntax }{ $line_break }{ $line_break }ရွေးချယ်စရာများ:{ $line_break }{ $indent_2 }{ $person_option }{ $gap_3 }မှတ်သားထားသည့် အရာ ID သို့မဟုတ် လူတစ်ဦး၏ သီးခြားအမည် သို့မဟုတ် အခြားခေါ်အမည်{ $line_break }{ $indent_2 }{ $day_option }{ $gap_4 }ဖတ်မည့်ရက်{ $line_break }{ $indent_2 }{ $facet_option }{ $gap_5 }ဤကဏ္ဍတစ်ခုတည်း (မူလ: ကဏ္ဍအားလုံး)

journal.cli.share.help.package = usage: { $syntax }{ $line_break }{ $line_break }ရွေးချယ်စရာများ:{ $line_break }{ $indent_2 }{ $person_option }{ $gap_3 }မှတ်သားထားသည့် အရာ ID သို့မဟုတ် လူတစ်ဦး၏ သီးခြားအမည် သို့မဟုတ် အခြားခေါ်အမည်{ $line_break }{ $indent_2 }{ $day_option }{ $gap_4 }လုပ်ဆောင်ချက်၏ ရက်{ $line_break }{ $indent_2 }{ $facet_option }{ $gap_5 }လုပ်ဆောင်ချက်၏ ကဏ္ဍ{ $line_break }{ $indent_2 }{ $activity_option }{ $gap_5 }လုပ်ဆောင်ချက် ID

journal.cli.share.help.root = usage: { $syntax }{ $line_break }{ $line_break }ချိတ်ဆက်ထားသူနှင့် အတူလုပ်ခဲ့သည့် လုပ်ဆောင်ချက်များကို ရှာပြီး မျှဝေမည့်အရာကို အကြိုကြည့်ပါ။{ $line_break }အမိန့်ခွဲ နှစ်ခုလုံးက ဂျာနယ်ကို ဖတ်ရုံသာ ဖြစ်သည်။{ $line_break }{ $line_break }အမိန့်များ:{ $line_break }{ $match_command }လူတစ်ဦးနှင့် ကိုက်ညီသော တစ်ရက်စာလုပ်ဆောင်ချက်များကို { $json } တစ်ကြောင်းစီ စာရင်းပြပါ{ $line_break }{ $package_command }ကိုက်ညီသော လုပ်ဆောင်ချက်တစ်ခု၏ အကျုံးဝင် အနှစ်ချုပ်အစုကို ထုတ်ပြပါ

journal.cli.share.parse.argument = { $command }: အမှား: မသိသော ပေးသွင်းတန်ဖိုး '{ $argument }'

journal.cli.share.parse.duplicate = { $command }: အမှား: { $flag } ကို တစ်ကြိမ်ထက်ပို ပေးထားသည်

journal.cli.share.parse.encoding = { $command }: အမှား: ပေးသွင်းတန်ဖိုးများသည် မှန်ကန်သော { $encoding } ဖြစ်ရမည်

journal.cli.share.parse.missing = { $command }: အမှား: အမိန့်ခွဲတစ်ခု လိုသည်

journal.cli.share.parse.required = { $command }: အမှား: { $option } လိုသည်

journal.cli.share.parse.unknown = { $command }: အမှား: မသိသော အမိန့်ခွဲ '{ $argument }'

journal.cli.share.parse.value = { $command }: အမှား: { $flag } အတွက် တန်ဖိုး လိုသည်

journal.cli.share.provider.activity.unavailable = လုပ်ဆောင်ချက် အနှစ်ချုပ် မရနိုင်ပါ: { $detail }

journal.cli.share.provider.child.cleanup = { $primary } (ရှင်းလင်းခြင်း: { $cleanup })

journal.cli.share.provider.child.exit = ထွက်ကုဒ် { $code }

journal.cli.share.provider.child.exit.signal = ထွက်ကုဒ် { $code } အချက်ပြ { $signal }

journal.cli.share.provider.child.invalid = ပရိုဆက်စ်ခွဲ တုံ့ပြန်ချက် မမှန်ပါ ({ $status }): { $detail }; { $stdin_closed_early_field }{ $early }; { $stdout_field }{ $out }; { $stderr_field }{ $err }

journal.cli.share.provider.child.process = ပရိုဆက်စ် I/O မအောင်မြင်ပါ: { $primary }; { $status_field }{ $status }; { $stdin_closed_early_field }{ $early }; { $stdout_field }{ $out }; { $stderr_field }{ $err }

journal.cli.share.provider.child.process.cleanup = ပရိုဆက်စ် I/O မအောင်မြင်ပါ: { $primary }; { $status_field }{ $status }; { $stdin_closed_early_field }{ $early }; { $stdout_field }{ $out }; { $stderr_field }{ $err }; { $cleanup_field }{ $cleanup }

journal.cli.share.provider.child.protocol = ပရိုတိုကော { $reason } ({ $status }): { $detail }; { $stdin_closed_early_field }{ $early }; { $stdout_field }{ $out }; { $stderr_field }{ $err }

journal.cli.share.provider.child.signal = အချက်ပြ { $signal }

journal.cli.share.provider.child.status.unknown = အခြေအနေ မသိပါ

journal.cli.share.provider.child.truncated = { $bytes } [ဖြတ်ထားသည်]

journal.cli.share.provider.child.unavailable = မရနိုင်ပါ

journal.cli.share.provider.child.unexpected = မမျှော်လင့်သော ပရိုဆက်စ်ခွဲ ({ $status }); { $stdin_closed_early_field }{ $early }; { $stdout_field }{ $out }; { $stderr_field }{ $err }

journal.cli.share.provider.entities.read = မှတ်သားထားသည့် အရာများကို ဖတ်၍မရပါ: { $detail }

journal.cli.share.provider.entity.invalid = ဂျာနယ်ထဲမှ မှတ်သားထားသည့် အရာ { $entity } ကို ဖွင့်၍မရပါ: { $detail }

journal.cli.share.provider.matching = { $entity } အတွက် { $facet }/{ $day }/{ $activity } ကို တိုက်ဆိုင်စစ်ဆေးနေသည်

journal.cli.share.provider.model.unconfigured = မော်ဒယ် မရွေးရသေးပါ။ စဉ်းစားမှုစာမျက်နှာတွင် တစ်ခုရွေးပါ။

journal.cli.share.provider.person.absent = ဤဂျာနယ်တွင် '{ $query }' အမည်ရှိသူ မရှိပါ

journal.cli.share.provider.person.ambiguous = '{ $query }' သည် လူတစ်ဦးထက်ပို၍ ညွှန်းသည် ({ $people })၊ မှတ်သားထားသည့် အရာ ID ကို သုံးပါ

journal.cli.share.provider.presence.unavailable = ရှိမရှိ စစ်ဆေးချက် မရနိုင်ပါ: { $detail }

journal.cli.share.provider.segment.unavailable = အပိုင်း အနှစ်ချုပ် မရနိုင်ပါ: { $detail }

journal.cli.share.provider.talent.invalid = သတ်မှတ်လုပ်ငန်း '{ $talent }' က မမှန်သော { $json } ပြန်ပေးသည်: { $error }

journal.cli.share.provider.talent.prepare = သတ်မှတ်လုပ်ငန်း '{ $talent }': { $detail }

journal.cli.share.provider.talent.timeout.numeric = သတ်မှတ်ချက် '{ $talent }' တွင် ကိန်းမဟုတ်သော { $timeout_s_field } သတ်မှတ်ထားသည်

journal.cli.share.provider.talent.timeout.range = သတ်မှတ်ချက် '{ $talent }' တွင် { $timeout_s_field } သည် ပံ့ပိုးသည့် ဘောင်ကျော်နေသည်

journal.cli.share.provider.talent.tokens = သတ်မှတ်လုပ်ငန်း '{ $talent }' တွင် { $max_output_tokens_field } မသတ်မှတ်ထားပါ

journal.cli.share.provider.talent.type = မပံ့ပိုးသော သတ်မှတ်လုပ်ငန်း အမျိုးအစား: { $kind }

journal.cli.share.provider.talent.unfinished = သတ်မှတ်လုပ်ငန်း '{ $talent }' မပြီးပါ: { $outcome }

journal.cli.share.startup.failed = { $command } မအောင်မြင်ပါ: { $detail }

journal.cli.share.startup.runtime.current = အလုပ်လုပ်မည့် လုပ်ဆောင်ဖိုင်ကို ရှာမရပါ: { $error }

journal.cli.share.startup.runtime.parent = အလုပ်လုပ်မည့် လုပ်ဆောင်ဖိုင်တွင် အထက်ဖိုင်လမ်းညွှန် မရှိပါ: { $path }

journal.cli.share.startup.runtime.root = လုပ်ဆောင်ဖိုင်၏ ဖိုင်လမ်းညွှန်မှ ထည့်သွင်းမှု အမြစ်လမ်းကြောင်းကို ရှာ၍မရပါ: { $path }

journal.cli.share.startup.sibling.missing = { $command } မအောင်မြင်ပါ: အတူပါ လုပ်ဆောင်ဖိုင် ပျောက်နေသည်: { $path }

journal.cli.share.startup.sibling.parent = { $command } မအောင်မြင်ပါ: လက်ရှိ လုပ်ဆောင်ဖိုင်တွင် အထက်ဖိုင်လမ်းညွှန် မရှိပါ

journal.cli.share.transport.child.inspect = မရပ်မီ ပရိုဆက်စ်ခွဲကို စစ်ရာတွင်: { $detail }

journal.cli.share.transport.child.reap = ပရိုဆက်စ်ခွဲ၏ အဆုံးသတ်အခြေအနေ ရယူရာတွင်: { $detail }

journal.cli.share.transport.child.retry = ပရိုဆက်စ်ခွဲ၏ အဆုံးသတ်အခြေအနေ ပြန်လည်ရယူရာတွင်: { $detail }

journal.cli.share.transport.child.terminate = ပရိုဆက်စ်ခွဲကို ရပ်ရာတွင်: { $detail }

journal.cli.share.transport.collector = { $pipe } စုယူစနစ်: { $detail }

journal.cli.share.transport.collector.panic = { $pipe } စုယူစနစ်: thread ပျက်သွားသည်

journal.cli.share.transport.field.array = { $field } သည် array သို့မဟုတ် null ဖြစ်ရမည်

journal.cli.share.transport.field.boolean = { $field } သည် boolean ဖြစ်ရမည်

journal.cli.share.transport.field.optional = { $field } သည် စာသား သို့မဟုတ် null ဖြစ်ရမည်

journal.cli.share.transport.field.string = { $field } သည် စာသားတန်ဖိုး ဖြစ်ရမည်

journal.cli.share.transport.field.strings = { $field } တွင် စာသားများသာ ပါရမည်

journal.cli.share.transport.object = အချက်အလက်သည် { $json } object ဖြစ်ရမည်

journal.cli.share.transport.outcome = တုံ့ပြန်မှု ရလဒ်ကို မပံ့ပိုးပါ

journal.cli.share.transport.pipe.missing = ဆက်သွယ်ပိုက် { $pipe } ကို သုံး၍မရပါ

journal.cli.share.transport.request.empty = { $contents } အလွတ် မဖြစ်ရပါ

journal.cli.share.transport.request.overflow = { $overflow } အတွက် ပထမ အကြောင်းအရာအပိုင်းသည် စာသား ဖြစ်ရမည်

journal.cli.share.transport.schema = အချက်အလက်၏ ဒေတာဖွဲ့စည်းပုံကို မပံ့ပိုးပါ

journal.cli.share.transport.stdout.limit = { $stdout } ကို ဘိုက် { $limit } တွင် ဖြတ်ထားသည်

journal.cli.share.transport.usage = { $usage } လိုသည်

journal.cli.share.transport.worker.channel = ဆက်သွယ်ပိုက် အလုပ်သမား၏ ပြီးဆုံးချက် ချန်နယ်: { $detail }

journal.cli.share.transport.worker.join = { $pipe } အလုပ်သမားကို စောင့်ရာတွင်: thread ပျက်သွားသည်

journal.cli.share.transport.worker.start = { $pipe } အလုပ်သမားကို စတင်ရာတွင်: { $detail }

journal.cli.share.transport.writer = { $stdin } ရေးစနစ်: { $detail }

journal.cli.share.transport.writer.panic = { $stdin } ရေးစနစ်: thread ပျက်သွားသည်

journal.cli.share.usage.match = usage: { $syntax }

journal.cli.share.usage.package = usage: { $syntax }

journal.cli.share.usage.root = usage: { $syntax }

journal.cli.social.failed = အပြီး မလုပ်နိုင်ပါ: { $detail }

journal.cli.social.follow.done = { $sharer } မျှဝေသည့် မျှဝေရာနေရာကို လိုက်ကြည့်နေသည်။

journal.cli.social.receive.added = { $activity_quantity ->
   *[other] { $sharer } က သင့်ထံ လုပ်ဆောင်ချက်အသစ် { $activities } ခု မျှဝေသည်။
}

journal.cli.social.receive.failed = { $sharer } မျှဝေထားသည့် မျှဝေရာနေရာကို ဖတ်၍မရပါ: { $detail }

journal.cli.social.receive.none = { $sharer } ထံမှ အသစ် မရှိပါ။

journal.cli.social.receive.nothing = လိုက်ကြည့်နေသည့် မျှဝေရာနေရာ မရှိသေးပါ။

journal.cli.social.receive.removed = { $activity_quantity ->
   *[other] { $sharer } က လုပ်ဆောင်ချက် { $activities } ခုကို မျှဝေမှု ရပ်လိုက်၍ ဂျာနယ်ထဲတွင် မရှိတော့ပါ။
}

journal.cli.social.receive.updated = { $activity_quantity ->
   *[other] { $sharer } က သင့်ထံ မျှဝေခဲ့သည့် လုပ်ဆောင်ချက် { $activities } ခုကို မွမ်းမံသည်။
}

journal.cli.social.resolve.done = { $account } သည် { $did } ဖြစ်ပြီး { $host } တွင် ထားသည်။

journal.cli.social.share.done = "{ $title }" ကို မျှဝေပြီး။ သူတို့၏ ဂျာနယ်များက လိုက်ကြည့်နိုင်ရန် မျှဝေထားသူများထံ ဤမျှဝေရာနေရာ လိပ်စာကို ပို့ပါ:{ $line_break }{ $space }

journal.cli.social.signed.out = ဝင်မထားပါ။ { $sign_in } ဖြင့် စတင်ပါ

journal.cli.social.signin.declined = ဝင်ရောက်ရန် ငြင်းပယ်ခဲ့သဖြင့် ဘာမျှ မပြောင်းပါ။

journal.cli.social.signin.done = { $account } အဖြစ် ဝင်ရောက်ပြီး။

journal.cli.social.signin.expired = ဝင်ရောက်ခြင်းကို အချိန်မီ မပြီးပါ။ အစမှ စတင်ရန် ပြန်လုပ်ပါ။

journal.cli.social.signin.open = ဝင်ရောက်ရန် ဘရောက်ဇာတွင် ဤလိပ်စာကို ဖွင့်ပါ:{ $line_break }{ $address }

journal.cli.social.status.account = { $host } တွင် { $account } အဖြစ် ဝင်ထားသည်။

journal.cli.social.status.memories = { $memory_quantity ->
   *[other] သင့်ထံ မျှဝေထားသည့် လုပ်ဆောင်ချက် { $memories } ခုကို သိမ်းထားသည်။
}

journal.cli.social.status.shares = { $share_quantity ->
   *[other] လုပ်ဆောင်ချက် { $shares } ခု မျှဝေထားသည်။
}

journal.cli.social.status.spaces = { $space_quantity ->
   *[other] မျှဝေရာနေရာ { $spaces } ခုကို လိုက်ကြည့်နေသည်။
    }

journal.cli.social.sync.current = မျှဝေထားသည့် လုပ်ဆောင်ချက် အားလုံး နောက်ဆုံးအခြေအနေ ရောက်နေသည်။

journal.cli.social.sync.removed = { $activity_quantity ->
   *[other] ဂျာနယ်တွင် မရှိတော့သည့် မျှဝေထားသော လုပ်ဆောင်ချက် { $activities } ခုကို ဖယ်ရှားပြီး။
}

journal.cli.social.sync.updated = { $activity_quantity ->
   *[other] မျှဝေထားသည့် လုပ်ဆောင်ချက် { $activities } ခု မွမ်းမံပြီး။
}

journal.cli.social.unshare.done = ထိုလုပ်ဆောင်ချက်ကို မျှဝေမှု ရပ်ပြီး၊ မျှဝေခဲ့သော မျှဝေရာနေရာ အားလုံးမှ ဖယ်ရှားပြီး ဖြစ်သည်။

journal.cli.social.unshare.unknown = ထိုလုပ်ဆောင်ချက်ကို မျှဝေမထားပါ။

journal.cli.social.usage = usage: { $syntax }{ $line_break }{ $line_break }ကိုယ်ပိုင် Atmosphere အကောင့်ရှိ မျှဝေရာနေရာမှတစ်ဆင့် ဂျာနယ်ထဲမှ လုပ်ဆောင်ချက်တစ်ခုကို ရွေးထားသူများနှင့် မျှဝေပြီး အခြားသူများ မျှဝေသည့် မျှဝေရာနေရာများကို လိုက်ကြည့်ပါ။ ဂျာနယ်သည် သူတို့မျှဝေသမျှကို ကိုယ်ပိုင် အမှတ်တရများနှင့် သီးခြားစီ သိမ်းထားသည်။

journal.cli.speakers.backfill.error.flags.mismatch = လုပ်ဆောင်မှု { $operation_id } အတွက် ပြောင်း၍မရသော နောက်ကြောင်းပြန်ဖြည့်မှု flags မကိုက်ပါ: commit={ $expected_commit } reattribute={ $expected_reattribute } accumulation={ $expected_accumulation } လိုသည်၊ commit={ $got_commit } reattribute={ $got_reattribute } accumulation={ $got_accumulation } ရသည်

journal.cli.speakers.backfill.error.invalid.flags = နောက်ကြောင်းပြန်ဖြည့်ရန် flags မမှန်ပါ: { $detail }

journal.cli.speakers.backfill.error.journal.root = ဂျာနယ် အမြစ်လမ်းကြောင်းကို လက်မခံပါ: { $error }

journal.cli.speakers.backfill.error.ledger = မှတ်တမ်းစာရင်း လုပ်ဆောင်မှု မအောင်မြင်ပါ: { $error }

journal.cli.speakers.backfill.error.lock = နောက်ကြောင်းပြန်ဖြည့်ရန် လုပ်ဆောင်မှုကို သော့မခတ်နိုင်ပါ: { $error }

journal.cli.speakers.backfill.error.not.found = နောက်ကြောင်းပြန်ဖြည့်မှု မတွေ့ပါ: { $id }

journal.cli.speakers.backfill.error.scan = နောက်ကြောင်းပြန်ဖြည့်ရန် စစ်ဆေးမှု မအောင်မြင်ပါ: { $error }

journal.cli.speakers.owner.voice.error.identity.invalid = သတ်မှတ်ထားသည့် ဂျာနယ်ပိုင်ရှင် အထောက်အထားကို လက်မခံပါ

journal.cli.speakers.owner.voice.error.no.candidate = အတည်ပြုရန် အသံ မရှိပါ

journal.cli.speakers.owner.voice.error.no.saved.voice = ဂျာနယ်ပိုင်ရှင်၏ အသံကို မသိမ်းထားပါ

journal.cli.speakers.owner.voice.error.stale.candidate = အတည်ပြုရန် အသံ၏ ဗားရှင်း မကိုက်ညီပါ သို့မဟုတ် အကြိမ်ဟောင်း ဖြစ်နေသည်

journal.cli.speakers.pool.error.centroid.width = ရွေးစရာအစု၏ ဗဟိုဗက်တာ အတိုင်းအတာ မကိုက်ပါ

journal.cli.speakers.pool.error.lock = ရွေးစရာအစုကို သော့ခတ်၍မရပါ: { $error }

journal.cli.speakers.pool.error.read = ရွေးစရာအစုကို ဖတ်၍မရပါ: { $error }

journal.cli.speakers.pool.error.write = ရွေးစရာအစုကို ရေး၍မရပါ: { $error }

journal.cli.speakers.pool.refusal.days.unreadable = အသံစာရင်း ဖြည့်စွက်မှုကို လက်မခံပါ: ဂျာနယ်ရှိ ရက်များကို စာရင်းမပြနိုင်ပါ

journal.cli.speakers.pool.refusal.format.unsupported = အသံစာရင်း ဖြည့်စွက်မှုကို လက်မခံပါ: ဤဗားရှင်းဖြင့် လက်ရှိ အသံစာရင်းပုံစံထဲ ထပ်ထည့်၍မရပါ

journal.cli.speakers.pool.refusal.lock.timeout = အသံစာရင်း ဖြည့်စွက်မှုကို လက်မခံပါ: အသံစာရင်း သော့ခတ်ရန် အချိန်ကုန်သွားသည်

journal.cli.speakers.pool.refusal.lock.timeout.kept = အသံစာရင်း ဖြည့်စွက်မှုကို လက်မခံပါ: အသံစာရင်း သော့ခတ်ရန် အချိန်ကုန်သွားသည်၊ ထည့်ပြီးသားကို သိမ်းထားသည်

journal.cli.speakers.pool.refusal.pool.unreadable = အသံစာရင်း ဖြည့်စွက်မှုကို လက်မခံပါ: အသံစာရင်း ဖတ်၍မရပါ

journal.cli.speakers.pool.refusal.pool.write.failed = အသံစာရင်း ဖြည့်စွက်မှုကို လက်မခံပါ: အသံစာရင်း ရေး၍မရပါ

journal.cli.speakers.pool.refusal.pool.write.failed.kept = အသံစာရင်း ဖြည့်စွက်မှုကို လက်မခံပါ: အသံစာရင်း ရေး၍မရပါ၊ ထည့်ပြီးသားကို သိမ်းထားသည်

journal.cli.speakers.pool.refusal.progress.invalid = အသံစာရင်း ဖြည့်စွက်မှုကို လက်မခံပါ: တိုးတက်ချက်ဖိုင် မမှန်ပါ။ ဂျာနယ်မှ awareness/speaker_candidates_backfill.json ကို ဖယ်ရှားလျှင် ဖြည့်စွက်မှုကို လုံခြုံစွာ ပြန်စသည်

journal.cli.speakers.pool.refusal.progress.unreadable = အသံစာရင်း ဖြည့်စွက်မှုကို လက်မခံပါ: ဖြည့်စွက်မှု တိုးတက်ချက်ဖိုင် ဖတ်၍မရပါ။ ဂျာနယ်ထဲရှိ awareness ဖိုင်တွဲကို ဖတ်နိုင်ကြောင်း စစ်ပါ

journal.cli.speakers.pool.refusal.progress.write.failed = အသံစာရင်း ဖြည့်စွက်မှုကို လက်မခံပါ: ဖြည့်စွက်မှု တိုးတက်ချက်ဖိုင် ရေး၍မရပါ

journal.cli.speakers.pool.refusal.progress.write.failed.kept = အသံစာရင်း ဖြည့်စွက်မှုကို လက်မခံပါ: ဖြည့်စွက်မှု တိုးတက်ချက်ဖိုင် ရေး၍မရပါ၊ ထည့်ပြီးသားကို သိမ်းထားသည်

journal.cli.stats.arguments = usage: { $syntax }{ $line_break }{ $command }: အမှား: မသိသော ပေးသွင်းတန်ဖိုးများ: { $argument }

journal.cli.stats.cause.facet = ကဏ္ဍ သိုလှောင်ရာ အမှား: { $detail }

journal.cli.stats.cause.invalid.day = ရက် { $day } မမှန်ပါ၊ { $date_format } ပုံစံဖြင့် ပြက္ခဒိန်ရက် လိုသည်

journal.cli.stats.cause.io = { $path } ကို ဝင်မရပါ: { $detail }

journal.cli.stats.cause.path = ဂျာနယ် ဖိုင်လမ်းကြောင်း အမှား: { $detail }

journal.cli.stats.cause.read = ဂျာနယ် ဖတ်ရာတွင် အမှား: { $detail }

journal.cli.stats.cause.schema = စာရင်းအင်း အတည်ပြုချက် မအောင်မြင်ပါ: { $schema } က { $actual } ဖြစ်နေသည်၊ { $expected } လိုသည်

journal.cli.stats.cause.timestamp = စာရင်းအင်း အတည်ပြုချက် မအောင်မြင်ပါ: { $timestamp } အလွတ် မဖြစ်ရပါ

journal.cli.stats.cause.validation = စာရင်းအင်း အတည်ပြုချက် မအောင်မြင်ပါ: { $detail }

journal.cli.stats.cause.write = ဂျာနယ်ကို တစ်ကြိမ်တည်း အပြီးရေးရာတွင် အမှား: { $detail }

journal.cli.stats.configuration = ဂျာနယ်၏ နေ့စဉ် သတ်မှတ်ချက်များ ဖွင့်ရာတွင် အမှား: { $error }

journal.cli.stats.day.cache = ရက် { $day } အတွက် ယာယီမှတ်သားချက် မသိမ်းနိုင်ပါ: { $error }

journal.cli.stats.enumerate = ဂျာနယ်ရှိ ရက်များ စာရင်းပြုရာတွင် အမှား: { $error }

journal.cli.stats.help = usage: { $syntax }{ $line_break }{ $line_break }{ $brand } ဂျာနယ်ကို စစ်ပြီး စာရင်းအင်း ထုတ်ပါ{ $line_break }{ $line_break }ရွေးချယ်စရာများ:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_5 }ဤအကူအညီကို ပြပြီး ထွက်ပါ{ $line_break }{ $indent_2 }{ $no_cache_option }{ $gap_5 }ရက်အလိုက် ယာယီသိမ်းခြင်း ပိတ်ပါ (ရက်အားလုံး ပြန်စစ်မည်){ $line_break }{ $indent_2 }{ $verbose_option }{ $gap_2 }အသေးစိတ် ရလဒ်ပြပါ{ $line_break }{ $indent_2 }{ $debug_option }{ $gap_4 }အမှားရှာရန် မှတ်တမ်းဖွင့်ပါ

journal.cli.stats.overrides = စာရင်းအင်း အတည်ပြုချက် မအောင်မြင်ပါ: { $path } ရှိ သတ်မှတ်လုပ်ငန်း အစားထိုး သတ်မှတ်ချက်များ မဖတ်နိုင်ပါ

journal.cli.stats.publication.durable = ထုတ်ပြန်ပြီး၊ ဒစ်ခ်တွင် တည်မြဲမှု မသေချာပါ: { $source }

journal.cli.stats.publication.observed = ထုတ်ပြန်ပြီး၊ တည်ရှိမှု အတည်မပြုနိုင်သေးပါ: { $source }

journal.cli.stats.roots = journal-stats မအောင်မြင်ပါ: { $error }

journal.cli.stats.saved = စာရင်းအင်းကို { $path } တွင် သိမ်းပြီး

journal.cli.stats.tokens.directory = တိုကင် ဖိုင်လမ်းညွှန် မဖတ်နိုင်ပါ: { $path }

journal.cli.stats.tokens.json = { $path } ရှိ တိုကင် { $json_format } မမှန်ပါ: { $error }

journal.cli.stats.tokens.load = { $path } အတွက် တိုကင် ယာယီမှတ်သားချက် ဖွင့်မရပါ: { $error }

journal.cli.stats.tokens.read = { $path } ၏ တိုကင် မဖတ်နိုင်ပါ: { $error }

journal.cli.stats.tokens.save = { $path } အတွက် တိုကင် ယာယီမှတ်သားချက် မသိမ်းနိုင်ပါ: { $error }

journal.cli.stats.validate = { $filename } ကို အတည်ပြုရာတွင် အမှား: { $error }

journal.cli.stats.write = { $filename } ကို ရေးရာတွင် အမှား: { $error }

journal.cli.stats.written = { $days ->
   *[other] { $days } ရက်၏ စာရင်းအင်းကို { $path } တွင် ရေးပြီး
}

journal.cli.streams.arguments = usage: { $syntax }{ $break }{ $command }: အမှား: မသိသော ပေးသွင်းတန်ဖိုးများ: { $arguments }

journal.cli.streams.empty = ဆက်တိုက်ဝင်လာသည့် ဒေတာ မတွေ့ပါ

journal.cli.streams.header.day = နောက်ဆုံးရက်

journal.cli.streams.header.name = အမည်

journal.cli.streams.header.segment = နောက်ဆုံးအပိုင်း

journal.cli.streams.header.sequence = အစဉ်

journal.cli.streams.header.type = အမျိုးအစား

journal.cli.streams.help = usage: { $syntax }{ $paragraph }ဆက်တိုက်ဝင်လာသည့် ဒေတာ၏ အထောက်အထားကို စစ်ဆေးပြီး စီမံပါ{ $paragraph }နေရာအလိုက် ပေးသွင်းတန်ဖိုးများ:{ $break }{ $indent }{ $name_input }{ $name_space }စစ်မည့် ဆက်တိုက်ဝင်လာသည့် ဒေတာအမည် (အားလုံးပြရန် ချန်ထားပါ){ $paragraph }ရွေးချယ်စရာများ:{ $break }{ $indent }{ $help_input }{ $help_space }ဤအကူအညီကို ပြပြီး ထွက်ပါ{ $break }{ $indent }{ $rebuild_input }{ $rebuild_space }အပိုင်းတိုင်း၏ အမှတ်အသားမှ ဆက်တိုက်ဝင်လာသည့် ဒေတာ အခြေအနေကို ပြန်တည်ဆောက်ပါ{ $break }{ $indent }{ $verbose_input }{ $verbose_space }အသေးစိတ် ရလဒ်ပြပါ{ $break }{ $indent }{ $debug_input }{ $debug_space }အမှားရှာရန် မှတ်တမ်းဖွင့်ပါ

journal.cli.streams.inspect.malformed = ဆက်တိုက်ဝင်လာသည့် ဒေတာ { $path } ကို မဖတ်နိုင်ပါ: သိမ်းထားသည့် အချက်အလက် ပုံစံမှားနေသည်

journal.cli.streams.inspect.not.found = ဆက်တိုက်ဝင်လာသည့် ဒေတာ မတွေ့ပါ: { $name }

journal.cli.streams.list.error = ဆက်တိုက်ဝင်လာသည့် ဒေတာများကို စာရင်းမပြနိုင်ပါ: { $error }

journal.cli.streams.marker.sequence = အမှတ်အသား { $path } ကို မဖတ်နိုင်ပါ: အစဉ် မမှန်ပါ

journal.cli.streams.marker.unreadable = အမှတ်အသား { $path } ကို မဖတ်နိုင်ပါ: အမှတ်အသားကို ဖတ်၍မရပါ

journal.cli.streams.rebuild.empty = { $segment_quantity ->
   *[other] ဆက်တိုက်ဝင်လာသည့် ဒေတာ မတွေ့ပါ (အပိုင်း { $segments } ပိုင်း စစ်ပြီး)
}

journal.cli.streams.rebuild.result = { $stream_quantity ->
   *[other] { $segment_quantity ->
       *[other] အပိုင်း { $segments } ပိုင်းမှ ဆက်တိုက်ဝင်လာသည့် ဒေတာ { $streams } ခု ပြန်တည်ဆောက်ပြီး:
    }
}

journal.cli.streams.record.malformed = ဆက်တိုက်ဝင်လာသည့် ဒေတာ အချက်အလက် { $path } ကို မဖတ်နိုင်ပါ: သိမ်းထားသည့် အချက်အလက် ပုံစံမှားနေသည်

journal.cli.streams.repair.ahead = { $stream }: ဆက်တိုက်ဝင်လာသည့် ဒေတာ၏ အစဉ်က အမှတ်အသားများထက် ရှေ့ရောက်နေသည်၊ မပြောင်းထားပါ

journal.cli.streams.repair.locked = { $stream }: { $path } ကို သော့မခတ်နိုင်ပါ၊ မပြောင်းထားပါ

journal.cli.streams.repair.malformed = { $stream }: { $path } ရှိ ဆက်တိုက်ဝင်လာသည့် ဒေတာ အချက်အလက် ပုံစံမှားနေသည်၊ မပြောင်းထားပါ

journal.cli.streams.repair.missing = { $stream }: { $path } တွင် ဆက်တိုက်ဝင်လာသည့် ဒေတာ အချက်အလက် မရှိပါ၊ မပြောင်းထားပါ

journal.cli.streams.repair.write.failed = { $stream }: { $path } ကို မရေးနိုင်ပါ: တစ်ကြိမ်တည်း အပြီးရေးခြင်း မအောင်မြင်ပါ

journal.cli.streams.segments.error = အပိုင်းများကို စာရင်းမပြနိုင်ပါ: { $error }

journal.cli.streams.supervisor = ဂျာနယ် မလည်ပတ်ပါ။ '{ $command }' ဖြင့် စတင်ပြီး ထပ်စမ်းပါ။

journal.cli.talent.compose.facet.missing = ကဏ္ဍ '{ $facet }' မတွေ့ပါ

journal.cli.talent.compose.prompt.path.has.no.parent = သတ်မှတ်လုပ်ငန်း { $talent }: ညွှန်ကြားချက် ဖိုင်လမ်းကြောင်းတွင် အထက်ဖိုင်လမ်းညွှန် မရှိပါ

journal.cli.talent.compose.prompt.path.is.missing = သတ်မှတ်လုပ်ငန်း { $talent }: ညွှန်ကြားချက် ဖိုင်လမ်းကြောင်း မရှိပါ

journal.cli.talent.compose.schema.directory.is.unavailable = သတ်မှတ်လုပ်ငန်း { $talent }: ဒေတာဖွဲ့စည်းပုံ ဖိုင်လမ်းညွှန်ကို သုံး၍မရပါ: { $error }

journal.cli.talent.compose.schema.file.could.not.be.read = သတ်မှတ်လုပ်ငန်း { $talent }: ဒေတာဖွဲ့စည်းပုံ ဖိုင်ကို ဖတ်၍မရပါ: { $error }

journal.cli.talent.compose.schema.file.is.not.a.valid.json.schema = သတ်မှတ်လုပ်ငန်း { $talent }: ဒေတာဖွဲ့စည်းပုံ ဖိုင်သည် မှန်ကန်သော { $schema_format } မဟုတ်ပါ: { $path }

journal.cli.talent.compose.schema.file.is.not.valid.json = သတ်မှတ်လုပ်ငန်း { $talent }: ဒေတာဖွဲ့စည်းပုံ ဖိုင်သည် မှန်ကန်သော { $json } မဟုတ်ပါ: { $path }

journal.cli.talent.compose.schema.file.not.found.cause = သတ်မှတ်လုပ်ငန်း { $talent }: ဒေတာဖွဲ့စည်းပုံ ဖိုင် မတွေ့ပါ: { $error }

journal.cli.talent.compose.schema.file.not.found.path = သတ်မှတ်လုပ်ငန်း { $talent }: ဒေတာဖွဲ့စည်းပုံ ဖိုင် မတွေ့ပါ: { $path }

journal.cli.talent.compose.schema.must.be.a.string.got = သတ်မှတ်လုပ်ငန်း { $talent }: ဒေတာဖွဲ့စည်းပုံသည် စာသား ဖြစ်ရမည်၊ { $type_name } ရသည်: { $value }

journal.cli.talent.compose.schema.path.escapes.talent.directory = သတ်မှတ်လုပ်ငန်း { $talent }: ဒေတာဖွဲ့စည်းပုံ လမ်းကြောင်းသည် သတ်မှတ်လုပ်ငန်း ဖိုင်လမ်းညွှန် အပြင်သို့ ညွှန်းနေသည်: { $path }

journal.cli.talent.compose.schema.path.must.be.relative = သတ်မှတ်လုပ်ငန်း { $talent }: ဒေတာဖွဲ့စည်းပုံ လမ်းကြောင်းသည် ဆက်စပ်လမ်းကြောင်း ဖြစ်ရမည်: { $path }

journal.cli.talent.compose.schema.path.must.not.contain = သတ်မှတ်လုပ်ငန်း { $talent }: ဒေတာဖွဲ့စည်းပုံ လမ်းကြောင်းတွင် '..' မပါရပါ: { $path }

journal.cli.talent.compose.settings = ဂျာနယ် သတ်မှတ်ချက် မဖတ်နိုင်ပါ: { $detail }

journal.cli.talent.config.access.retired = ညွှန်ကြားချက် '{ $talent }' တွင် ရပ်ဆိုင်းထားသော { $access_tier } သတ်မှတ်ထားသည်

journal.cli.talent.config.activities = လုပ်ဆောင်ချက်အလိုက် စီစဉ်သည့် ညွှန်ကြားချက် '{ $talent }' တွင် { $activities } စာရင်း အလွတ်မဖြစ်ရပါ (ကိုက်ရမည့် အမျိုးအစားများ၊ အားလုံးအတွက် { $all_types })။

journal.cli.talent.config.budget.invalid = ညွှန်ကြားချက် '{ $talent }' တွင် { $max_output_tokens } တန်ဖိုး { $value } မမှန်ပါ။ တွဲပါ မော်ဒယ်ဖြင့် တိုင်းထားသည့် အပေါင်းကိန်းပြည့် လိုသည်။

journal.cli.talent.config.budget.required = ညွှန်ကြားချက် '{ $talent }' တွင် လိုအပ်သော { $max_output_tokens } မပါပါ။ တွဲပါ မော်ဒယ်၏ အကြီးဆုံး ရလဒ်ကို တိုင်းပါ၊ 1.5 ဆယူပြီး 256 ၏ ဆတိုးကိန်းသို့ အထက်ဘက် ဝိုင်းယူ သတ်မှတ်ပါ။

journal.cli.talent.config.budget.retired = ညွှန်ကြားချက် '{ $talent }' တွင် ရပ်ဆိုင်းထားသော { $thinking_budget } သတ်မှတ်ထားသည်။ စဉ်းစားမှုကို ပိုင်ရှင်၏ ကိုယ်ပိုင် မော်ဒယ်အတွက် စဉ်းစားမှုစာမျက်နှာတွင်သာ သတ်မှတ်နိုင်သည်။

journal.cli.talent.config.cwd.retired = ညွှန်ကြားချက် '{ $talent }' တွင် ရပ်ဆိုင်းထားသော { $cwd } သတ်မှတ်ထားသည်

journal.cli.talent.config.frontmatter = { $path } မှ ရှေ့ပိုင်း သတ်မှတ်ချက်များကို ခွဲဖတ်၍မရပါ

journal.cli.talent.config.output.required = ညွှန်ကြားချက် '{ $talent }' တွင် type={ $generate } ဖြစ်သော်လည်း လိုအပ်သော { $output } အကွက် မပါပါ။

journal.cli.talent.config.priority = စီစဉ်ထားသည့် ညွှန်ကြားချက် '{ $talent }' တွင် လိုအပ်သော { $priority } အကွက် မပါပါ။ { $schedule } ပါသော ညွှန်ကြားချက်တိုင်းတွင် ဦးစားပေးအဆင့်ကို အတိအကျ သတ်မှတ်ပါ။

journal.cli.talent.config.read = { $path } ကို ဖတ်၍မရပါ: { $error }

journal.cli.talent.config.stat = { $path } ၏ ဖိုင်စနစ် အချက်အလက်ကို stat ဖြင့် မရပါ: { $error }

journal.cli.talent.config.stem = သတ်မှတ်လုပ်ငန်း ဖိုင်အမည်၏ အခြေခံအပိုင်းကို { $encoding } ဖြင့် မဖော်ပြနိုင်ပါ: { $path }

journal.cli.talent.config.type.invalid = ညွှန်ကြားချက် '{ $talent }' တွင် type { $value } မမှန်ပါ။ { $generate } လိုသည်။

journal.cli.talent.config.type.required = ညွှန်ကြားချက် '{ $talent }' တွင် output ရှိသော်လည်း လိုအပ်သော { $type } အကွက် မပါပါ။

journal.cli.talent.daily.accepted.response = လက်ခံထားသည့် တုံ့ပြန်ချက် ပျောက်နေသည်

journal.cli.talent.daily.accepted.result = လက်ခံထားသည့် နေ့စဉ်ရလဒ် ပျောက်နေသည်

journal.cli.talent.daily.artifact.before = မကိုက်ညီမှု: ညွှန်ကြားချက် ပြင်ဆင်ပြီးနောက် လိုအပ်သည့် ဖိုင် ပြောင်းသွားသည်

journal.cli.talent.daily.artifact.changed = မကိုက်ညီမှု: ပြင်ဆင်ပြီးနောက် လိုအပ်သည့် ရလဒ် ပြောင်းသွားသည်

journal.cli.talent.daily.artifact.snapshot = မပြောင်းအောင် သိမ်းထားသည့် လိုအပ်သောဖိုင်၏ အခြေအနေမိတ္တူ ပျောက်နေသည်

journal.cli.talent.daily.artifact.snapshot.invalid = မပြောင်းအောင် သိမ်းထားသော ဖိုင်၏ အခြေအနေမိတ္တူ မမှန်ပါ: { $error }

journal.cli.talent.daily.attempt.day = နေ့စဉ် ကြိုးစားမှု၏ ရက် မပါပါ

journal.cli.talent.daily.attempt.day.invalid = နေ့စဉ် ကြိုးစားမှု၏ ရက် မမှန်ပါ

journal.cli.talent.daily.attempt.mismatch = နေ့စဉ် { $key } မကိုက်ပါ

journal.cli.talent.daily.attempt.token = နေ့စဉ် ကြိုးစားမှု၏ တိုကင် မပါပါ

journal.cli.talent.daily.commit.observer = မှတ်သားထားသည့် အရာ၏ အချက်အလက် အခြေအနေ လိုသည်

journal.cli.talent.daily.commit.suggest = မှတ်သားထားသည့် အရာအတွက် အကြံပြုချက် အခြေအနေ လိုသည်

journal.cli.talent.daily.commit.text = စာသား ရလဒ် လိုသည်

journal.cli.talent.daily.facet.changed = မကိုက်ညီမှု: ညွှန်ကြားချက် ပြင်ဆင်ပြီးနောက် သက်ဆိုင်ရာ ကဏ္ဍ ပြောင်းသွားသည်

journal.cli.talent.daily.facet.identity = မပြောင်းအောင် သိမ်းထားသော ကဏ္ဍ အထောက်အထား မပါပါ

journal.cli.talent.daily.facet.path = ကဏ္ဍရလဒ် ဖိုင်လမ်းကြောင်း မမှန်ပါ

journal.cli.talent.daily.maintenance.changed = မကိုက်ညီမှု: ညွှန်ကြားချက် ပြင်ဆင်ပြီးနောက် နေ့စဉ် အချိန် ပြောင်းသွားသည်

journal.cli.talent.daily.maintenance.output = ထိန်းသိမ်းမှု ရလဒ် မမှန်ပါ: { $error }

journal.cli.talent.daily.maintenance.primary = ထိန်းသိမ်းမှု ရလဒ်တွင် primary မပါပါ

journal.cli.talent.daily.maintenance.snapshot = မပြောင်းအောင် သိမ်းထားသည့် နေ့စဉ် အချိန် မိတ္တူ မပါပါ

journal.cli.talent.daily.observer.changed = မကိုက်ညီမှု: ညွှန်ကြားချက် ပြင်ဆင်ပြီးနောက် တွေ့ရှိချက် ပြောင်းသွားသည်

journal.cli.talent.daily.observer.conflict = မကိုက်ညီမှု: { $error }

journal.cli.talent.daily.observer.entity.gone = မကိုက်ညီမှု: တွေ့ရှိခဲ့သည့် မှတ်သားထားသော အရာ ပျောက်သွားသည်

journal.cli.talent.daily.observer.validation = အတည်ပြုစစ်ဆေးမှု: { $error }

journal.cli.talent.daily.output.outside = နေ့စဉ် ရလဒ်သည် ဂျာနယ်အပြင်တွင် ရှိသည်

journal.cli.talent.daily.output.path = နေ့စဉ် ရလဒ် ဖိုင်လမ်းကြောင်း မမှန်ပါ

journal.cli.talent.daily.owner.alias.claimed = မကိုက်ညီမှု: ပြင်ဆင်ပြီးနောက် အတည်ပြုရန် တင်ထားသော အခြားခေါ်အမည်ကို ယူထားသည်

journal.cli.talent.daily.owner.alias.target.detached = မကိုက်ညီမှု: အခြားခေါ်အမည် ညွှန်းသောအရာကို ဆက်စပ်မထားတော့ပါ

journal.cli.talent.daily.owner.identity.blocked.facet = မကိုက်ညီမှု: အတည်ပြုရန် တင်ထားသော အမည်ကို ဤကဏ္ဍတွင် ဝှက်ထားသည်

journal.cli.talent.daily.owner.identity.blocked.hidden = မကိုက်ညီမှု: မှတ်သားထားသည့် အရာကို ဝှက်ထားသဖြင့် ၎င်း၏ အမည်များ မပြောင်းပါ

journal.cli.talent.daily.owner.identity.blocked.identity = မကိုက်ညီမှု: အတည်ပြုရန် တင်ထားသော အထောက်အထားကို ဝှက်ထားသည်

journal.cli.talent.daily.owner.identity.changed = မကိုက်ညီမှု: ပြင်ဆင်ပြီးနောက် အတည်ပြုရန် တင်ထားသော အထောက်အထား ပြောင်းသွားသည်

journal.cli.talent.daily.owner.identity.deleted = မကိုက်ညီမှု: ပြင်ဆင်ပြီးနောက် အတည်ပြုရန် တင်ထားသော အထောက်အထားကို ဖျက်ထားသည်

journal.cli.talent.daily.owner.identity.disappeared = မကိုက်ညီမှု: အတည်ပြုရန် တင်ထားသော အထောက်အထား ပျောက်သွားသည်

journal.cli.talent.daily.owner.identity.map.group.lost = မကိုက်ညီမှု: အတည်ပြုရန် တင်ထားသည့် { $name } သည် အထောက်အထားမြေပုံ အုပ်စု ပျောက်သွားသော { $directory } နှင့် ကိုက်နေသည်

journal.cli.talent.daily.owner.identity.merged = မကိုက်ညီမှု: ပြင်ဆင်ပြီးနောက် အတည်ပြုရန် တင်ထားသော အထောက်အထားကို အခြားတစ်ခုထဲ ပေါင်းထားသည်

journal.cli.talent.daily.owner.identity.moved = မကိုက်ညီမှု: ပြင်ဆင်ပြီးနောက် အတည်ပြုရန် တင်ထားသော အထောက်အထား ရွှေ့သွားသည်

journal.cli.talent.daily.owner.identity.unreadable = မကိုက်ညီမှု: အတည်ပြုရန် တင်ထားသော { $name } မှ အရာ ID { $slug } ရသည်၊ ၎င်း၏ အထောက်အထား { $directory } ကို ဖတ်၍မရပါ

journal.cli.talent.daily.owner.merge.proposals.changed = မကိုက်ညီမှု: ပြင်ဆင်ပြီးနောက် ပေါင်းစည်းရန် အဆိုပြုချက်များ ပြောင်းသွားသည်

journal.cli.talent.daily.owner.name.matches.multiple = မကိုက်ညီမှု: အတည်ပြုရန် တင်ထားသော { $name } သည် အထောက်အထား { $count } ခုနှင့် အမည်တူနေသည်

journal.cli.talent.daily.owner.no.usable.entity.id = မကိုက်ညီမှု: အတည်ပြုရန် တင်ထားသော { $name } တွင် သုံးနိုင်သည့် အရာ ID မရှိပါ

journal.cli.talent.daily.owner.owning.facet.changed.absent = မကိုက်ညီမှု: သက်ဆိုင်ရာ ကဏ္ဍ မရှိတော့ပါ

journal.cli.talent.daily.owner.owning.facet.changed.invalid = မကိုက်ညီမှု: သက်ဆိုင်ရာ ကဏ္ဍတွင် မှန်ကန်ပြီး တည်ငြိမ်သော အထောက်အထား မရှိပါ

journal.cli.talent.daily.owner.owning.facet.changed.replaced = မကိုက်ညီမှု: ပြင်ဆင်ပြီးနောက် သက်ဆိုင်ရာ ကဏ္ဍကို အစားထိုးထားသည်

journal.cli.talent.daily.owner.principal.grant.refused.exists = မကိုက်ညီမှု: ဂျာနယ် ပိုင်ရှင် ရှိပြီးသားဖြစ်၍ ဤသူကို ပိုင်ရှင်ဟု မမှတ်ပါ

journal.cli.talent.daily.owner.principal.grant.refused.name = မကိုက်ညီမှု: သတ်မှတ်ထားသော ပိုင်ရှင်အမည်သည် ဤသူနှင့် မကိုက်တော့ပါ

journal.cli.talent.daily.owner.principal.settings = ဂျာနယ် ဆက်တင်များကို ဖတ်၍မရသဖြင့် ဤသူကို ပိုင်ရှင်ဟု မမှတ်ခဲ့ပါ

journal.cli.talent.daily.owner.promoted.entity.blocked.hidden = မကိုက်ညီမှု: အတည်ပြုရန် တင်ထားသော မှတ်သားထားသည့် အရာကို ဝှက်ထားသည်

journal.cli.talent.daily.owner.promoted.entity.blocked.name = မကိုက်ညီမှု: အတည်ပြုရန် တင်ထားသော အရာ { $name } ကို ဝှက်ထားသည်

journal.cli.talent.daily.owner.relationship.changed = မကိုက်ညီမှု: ပြင်ဆင်ပြီးနောက် အတည်ပြုရန် တင်ထားသော ဆက်နွယ်မှု ပြောင်းသွားသည်

journal.cli.talent.daily.owner.relationship.occupied = မကိုက်ညီမှု: အတည်ပြုရန် တင်ထားသော { $name } အတွက် ဆက်နွယ်မှု ဖိုင်လမ်းညွှန် { $relationship_dir } လိုသော်လည်း သုံးထားပြီးသား ဖြစ်သည်

journal.cli.talent.daily.packet.absent = နေ့စဉ် ကြိုးစားမှုတွင် မပြောင်းအောင် သိမ်းထားသော အချက်အလက်စု မပါပါ

journal.cli.talent.daily.packet.digest = နေ့စဉ် အချက်အလက်စု၏ ဒိုင်ဂျက်စ် မကိုက်ပါ

journal.cli.talent.daily.packet.scope = နေ့စဉ် အချက်အလက်စု၏ အကျုံးဝင်နယ်ပယ် မကိုက်ပါ

journal.cli.talent.daily.packet.talent = နေ့စဉ် အချက်အလက်စု၏ သတ်မှတ်လုပ်ငန်း မကိုက်ပါ

journal.cli.talent.daily.parse.entities = entities သည် array ဖြစ်ရမည်

journal.cli.talent.daily.parse.output = ရလဒ်ကို JSON အဖြစ် ခွဲဖတ်၍မရပါ: { $error }

journal.cli.talent.daily.publication.plan = ထုတ်ပြန်ရန် သိမ်းထားသော ထုတ်လုပ်ရလဒ်နှင့် အတိအကျ ပြင်ဆင်ထားသည့် အစီအစဉ် လိုသည်

journal.cli.talent.daily.publication.record = ထုတ်ပြန်မှု အချက်အလက် မပါပါ

journal.cli.talent.daily.response.malformed = ဆက်သိမ်းထားသည့် နေ့စဉ် တုံ့ပြန်ချက် ပုံစံမှားနေသည်

journal.cli.talent.daily.retry.scope = နေ့စဉ် ပြန်စမ်းမှု အကျုံးဝင်နယ်ပယ် ပြောင်းသွားသည်

journal.cli.talent.daily.review.aliases = အတည်ပြုရန် အဆိုပြုချက်တွင် အခြားခေါ်အမည်များ မပါပါ

journal.cli.talent.daily.review.eligibility = မပြောင်းအောင် သိမ်းထားသည့် ပြန်စစ်ရန် အကျုံးဝင်မှု မပါပါ

journal.cli.talent.daily.review.hints = မပြောင်းအောင် သိမ်းထားသည့် ပြန်စစ်ရန် အရိပ်အမြွက်များ မပါပါ

journal.cli.talent.daily.review.inputs = မပြောင်းအောင် သိမ်းထားသည့် ပြန်စစ်ခွင့် အဝင်ဒေတာ မပါပါ

journal.cli.talent.daily.review.merges = ပြန်စစ်မှု ရလဒ်တွင် merges မပါပါ

journal.cli.talent.daily.review.name = မပြောင်းအောင် သိမ်းထားသည့် ရွေးချယ်စရာတွင် အမည် မပါပါ

journal.cli.talent.daily.review.owner = မပြောင်းအောင် သိမ်းထားသည့် ပြန်စစ်မှု၏ ပိုင်ရှင် အခြေအနေ မပါပါ

journal.cli.talent.daily.review.promotion = မပြောင်းအောင် သိမ်းထားသည့် အတည်ပြုရန် အဆိုပြုချက်၏ ပိုင်ရှင် အခြေအနေ မပါပါ

journal.cli.talent.daily.review.promotion.changed = မကိုက်ညီမှု: ညွှန်ကြားချက် ပြင်ဆင်ပြီးနောက် အတည်ပြုရန် အဆိုပြုချက်၏ ပိုင်ရှင် အခြေအနေ ပြောင်းသွားသည်

journal.cli.talent.daily.review.promotions = ပြန်စစ်မှု ရလဒ်တွင် promotions မပါပါ

journal.cli.talent.daily.review.proposals = မပြောင်းအောင် သိမ်းထားသည့် အဆိုပြုချက် အခြေအနေ မပါပါ

journal.cli.talent.daily.review.proposals.changed = မကိုက်ညီမှု: ညွှန်ကြားချက် ပြင်ဆင်ပြီးနောက် ပေါင်းစည်းရန် အဆိုပြုချက် ပြောင်းသွားသည်

journal.cli.talent.daily.review.type = မပြောင်းအောင် သိမ်းထားသည့် ရွေးချယ်စရာတွင် အမျိုးအစား မပါပါ

journal.cli.talent.daily.type = မပံ့ပိုးသော သတ်မှတ်လုပ်ငန်း အမျိုးအစား: { $kind }

journal.cli.talent.daily.validation.aliases = အတည်ပြုစစ်ဆေးမှု: အတည်ပြုရန် တင်ထားသော ရွေးချယ်စရာတွင် aliases array ပါရမည်

journal.cli.talent.daily.validation.json = အတည်ပြုစစ်ဆေးမှု: { $shape } JSON မမှန်ပါ: { $error }

journal.cli.talent.daily.validation.maintenance.missing = အတည်ပြုစစ်ဆေးမှု: ထိန်းသိမ်းမှု primary မပါပါ

journal.cli.talent.daily.validation.maintenance.time = အတည်ပြုစစ်ဆေးမှု: ထိန်းသိမ်းမှု primary သည် HH:MM ပုံစံ ဖြစ်ရမည်

journal.cli.talent.daily.validation.merges = အတည်ပြုစစ်ဆေးမှု: ပြန်စစ်မှု merges သည် array ဖြစ်ရမည်

journal.cli.talent.daily.validation.observer = အတည်ပြုစစ်ဆေးမှု: entities:entity_observer အတွက် entities array လိုသည်

journal.cli.talent.daily.validation.promotions = အတည်ပြုစစ်ဆေးမှု: ပြန်စစ်မှု promotions သည် array ဖြစ်ရမည်

journal.cli.talent.daily.validation.suggest = အတည်ပြုစစ်ဆေးမှု: အကြံပြုချက် entities သည် array ဖြစ်ရမည်

journal.cli.talent.daily.write.contract = { $talent } အတွက် နေ့စဉ် ရေးသားမှု စည်းကမ်းကို မပံ့ပိုးပါ

journal.cli.talent.error.list.choice = usage: { $syntax }{ $line_break }{ $program }: အမှား: { $flag } အတွက် ရွေးချယ်မှု မမှန်ပါ: '{ $value }' ({ $choices } မှ ရွေးပါ)

journal.cli.talent.error.list.unknown = usage: { $syntax }{ $line_break }{ $program }: အမှား: မသိသော ပေးသွင်းတန်ဖိုးများ: { $arguments }

journal.cli.talent.error.list.value = usage: { $syntax }{ $line_break }{ $program }: အမှား: { $flag } အတွက် တန်ဖိုးတစ်ခု လိုသည်

journal.cli.talent.error.log.required = usage: { $syntax }{ $line_break }{ $program }: အမှား: အောက်ပါ ပေးသွင်းတန်ဖိုးများ လိုသည်: { $arguments }

journal.cli.talent.error.logs.count = usage: { $syntax }{ $line_break }{ $program }: အမှား: { $count_options } အတွက် ကိန်းပြည့်တန်ဖိုး မမှန်ပါ: '{ $value }'

journal.cli.talent.error.logs.value = usage: { $syntax }{ $line_break }{ $program }: အမှား: { $flag } အတွက် တန်ဖိုးတစ်ခု လိုသည်

journal.cli.talent.error.passages.required = usage: { $syntax }{ $line_break }{ $program }: အမှား: အောက်ပါ ပေးသွင်းတန်ဖိုးများ လိုသည်: { $arguments }

journal.cli.talent.error.passages.unknown = usage: { $syntax }{ $line_break }{ $program }: အမှား: မသိသော ပေးသွင်းတန်ဖိုးများ: { $arguments }

journal.cli.talent.error.passages.value = usage: { $syntax }{ $line_break }{ $program }: အမှား: { $flag } အတွက် တန်ဖိုးတစ်ခု လိုသည်

journal.cli.talent.error.root.choice = usage: { $syntax }{ $line_break }{ $program }: အမှား: { $subcommand } အတွက် ရွေးချယ်မှု မမှန်ပါ: '{ $value }' ({ $choices } မှ ရွေးပါ)

journal.cli.talent.error.root.encoding = usage: { $syntax }{ $line_break }{ $program }: အမှား: ပေးသွင်းတန်ဖိုးများသည် { $encoding } ပုံစံ မမှန်ပါ

journal.cli.talent.error.root.unknown = usage: { $syntax }{ $line_break }{ $program }: အမှား: မသိသော ပေးသွင်းတန်ဖိုးများ: { $arguments }

journal.cli.talent.error.show.required = usage: { $syntax }{ $line_break }{ $program }: အမှား: အောက်ပါ ပေးသွင်းတန်ဖိုးများ လိုသည်: { $arguments }

journal.cli.talent.error.show.unknown = usage: { $syntax }{ $line_break }{ $program }: အမှား: မသိသော ပေးသွင်းတန်ဖိုးများ: { $arguments }

journal.cli.talent.error.show.value = usage: { $syntax }{ $line_break }{ $program }: အမှား: { $flag } အတွက် တန်ဖိုးတစ်ခု လိုသည်

journal.cli.talent.facet.malformed = { $path } တွင် ဒေတာ ပုံစံမှားနေသည်

journal.cli.talent.facet.malformed.line = { $path } ၏ စာကြောင်း { $line } တွင် ဒေတာ ပုံစံမှားနေသည်

journal.cli.talent.facet.object = ကဏ္ဍ သတ်မှတ်ချက်သည် object မဟုတ်ပါ: { $path }

journal.cli.talent.floor.invalid.budget = { $budget } ပျောက်နေသည် သို့မဟုတ် မမှန်ပါ

journal.cli.talent.floor.mismatch = { $entries ->
   *[other] ထည့်သွင်းချက် အရေအတွက် မကိုက်ပါ: ထည့်သွင်းချက် { $entries } ခု ဖတ်ရသော်လည်း { $sources ->
       *[other] ထည့်သွင်းချက် ရင်းမြစ် { $sources } ခု ရှိသည်
    }
}

journal.cli.talent.help.list = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $line_break }ရွေးချယ်စရာများ:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_12 }ဤအကူအညီကို ပြပြီး ထွက်ပါ{ $line_break }{ $syntax_continuation_5 }{ $line_break }                        အချိန်ဇယား အမျိုးအစားအလိုက် စစ်ထုတ်ပါ{ $line_break }{ $syntax_continuation_7 }{ $line_break }                        မူလရင်းမြစ်အလိုက် စစ်ထုတ်ပါ{ $line_break }{ $indent_2 }{ $disabled_option }{ $gap_12 }ပိတ်ထားသည့် မော်ဒယ်ညွှန်ကြားချက်များပါ ပြပါ{ $line_break }{ $indent_2 }{ $json_option }{ $gap_16 }{ $jsonl } ဖြင့် ထုတ်ပါ

journal.cli.talent.help.log = usage: { $syntax }{ $line_break }{ $line_break }နေရာအလိုက် ပေးသွင်းတန်ဖိုးများ:{ $line_break }  { $id }အေးဂျင့် ID{ $line_break }{ $line_break }ရွေးချယ်စရာများ:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_2 }ဤအကူအညီကို ပြပြီး ထွက်ပါ{ $line_break }{ $indent_2 }{ $json_option }{ $gap_6 }မူရင်း { $jsonl } ထုတ်ပါ{ $line_break }{ $indent_2 }{ $full_option }{ $gap_6 }ဖြစ်ရပ်အသေးစိတ်ကို ချဲ့ပြပါ

journal.cli.talent.help.logs = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $line_break }နေရာအလိုက် ပေးသွင်းတန်ဖိုးများ:{ $line_break }  { $agent }သတ်မှတ် အေးဂျင့်ကိုသာ ပြပါ{ $line_break }{ $line_break }ရွေးချယ်စရာများ:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_12 }ဤအကူအညီကို ပြပြီး ထွက်ပါ{ $line_break }{ $syntax_continuation_9 }{ $line_break }                        ပြမည့် လုပ်ဆောင်မှု အကြိမ်ရေ (မူလ: 20){ $line_break }{ $indent_2 }{ $day_option }{ $gap_8 }ဤရက်၏ လုပ်ဆောင်မှုများသာ ပြပါ{ $line_break }{ $indent_2 }{ $daily_option }{ $gap_15 }နေ့စဉ် စီစဉ်ထားသည့် လုပ်ဆောင်မှုများသာ ပြပါ{ $line_break }{ $indent_2 }{ $errors_option }{ $gap_14 }အမှားရှိသည့် လုပ်ဆောင်မှုများသာ ပြပါ{ $line_break }{ $indent_2 }{ $summary_option }{ $gap_13 }အုပ်စုလိုက် အနှစ်ချုပ် ပြပါ

journal.cli.talent.help.passages = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }                           name{ $line_break }{ $line_break }လုပ်ဆောင်ချက် သတ်မှတ်လုပ်ငန်း ဖတ်သည့်ရင်းမြစ်မှ စာပိုဒ်များကို အတိအကျ ကူးပါ။{ $line_break }ရင်းမြစ်အပိုင်း တိုလျှင် မော်ဒယ်ကို မခေါ်ဘဲ အပြည့်ယူသည်။ ရှည်လျှင်{ $line_break }ကူးမည့်စာကို ရွေးရန် မော်ဒယ်ကို တစ်ကြိမ်ခေါ်သည်။ ဂျာနယ်ထဲသို့ စာပိုဒ် မရေးပါ။{ $line_break }မော်ဒယ်ခေါ်မှု၏ သုံးစွဲမှုကို အခြားခေါ်မှုများကဲ့သို့ မှတ်ထားသည်။{ $line_break }{ $line_break }နေရာအလိုက် ပေးသွင်းတန်ဖိုးများ:{ $line_break }  { $name }work သို့မဟုတ် conversation ကဲ့သို့ လုပ်ဆောင်ချက် သတ်မှတ်လုပ်ငန်းအမည်{ $line_break }{ $line_break }ရွေးချယ်စရာများ:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_12 }ဤအကူအညီကို ပြပြီး ထွက်ပါ{ $line_break }{ $indent_2 }{ $json_option }{ $gap_16 }စာပိုဒ်စာတမ်းကို { $json } ဖြင့် ထုတ်ပါ{ $line_break }{ $indent_2 }{ $day_option }{ $gap_8 }လုပ်ဆောင်ချက်၏ ရက်{ $line_break }{ $indent_2 }{ $facet_option }{ $gap_10 }လုပ်ဆောင်ချက်၏ ကဏ္ဍ{ $line_break }{ $indent_2 }{ $activity_option }{ $gap_9 }လုပ်ဆောင်ချက် ID

journal.cli.talent.help.root = usage: { $syntax }{ $line_break }{ $line_break }သတ်မှတ်လုပ်ငန်း မော်ဒယ်ညွှန်ကြားချက်၏ သတ်မှတ်ချက်များကို စစ်ပါ{ $line_break }{ $line_break }နေရာအလိုက် ပေးသွင်းတန်ဖိုးများ:{ $line_break }{ $syntax_continuation_5 }{ $line_break }    { $list }ညွှန်ကြားချက်များကို အချိန်ဇယားအလိုက် စာရင်းပြပါ{ $line_break }    { $show }သတ်မှတ်ညွှန်ကြားချက်၏ အသေးစိတ်ကို ပြပါ{ $line_break }    { $passages }လုပ်ဆောင်ချက်၏ ရင်းမြစ်မှ စာပိုဒ်များ ကူးပါ{ $line_break }    { $logs }မကြာသေးမီ သတ်မှတ်လုပ်ငန်း မှတ်တမ်း ပြပါ{ $line_break }    { $log }အေးဂျင့် လုပ်ဆောင်မှုဖြစ်ရပ်များ ပြပါ{ $line_break }{ $line_break }ရွေးချယ်စရာများ:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_12 }ဤအကူအညီကို ပြပြီး ထွက်ပါ{ $line_break }{ $indent_2 }{ $verbose_option }{ $gap_9 }အသေးစိတ် ရလဒ်ပြပါ{ $line_break }{ $indent_2 }{ $debug_option }{ $gap_11 }အမှားရှာရန် မှတ်တမ်းဖွင့်ပါ

journal.cli.talent.help.show = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }                           name{ $line_break }{ $line_break }နေရာအလိုက် ပေးသွင်းတန်ဖိုးများ:{ $line_break }  { $name }ညွှန်ကြားချက်အမည်{ $line_break }{ $line_break }ရွေးချယ်စရာများ:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_12 }ဤအကူအညီကို ပြပြီး ထွက်ပါ{ $line_break }{ $indent_2 }{ $json_option }{ $gap_16 }{ $jsonl } ဖြင့် ထုတ်ပါ{ $line_break }{ $indent_2 }{ $prompt_option }{ $gap_14 }ညွှန်ကြားချက် နောက်ခံ အပြည့်ပြပါ (အစမ်းလုပ်ဆောင်မှု){ $line_break }{ $indent_2 }{ $day_option }{ $gap_8 }ညွှန်ကြားချက် နောက်ခံအတွက် ရက်{ $line_break }{ $indent_2 }{ $segment_option }{ $gap_2 }အပိုင်းအလိုက် စီစဉ်သည့် ညွှန်ကြားချက်အတွက် အပိုင်း{ $line_break }{ $indent_2 }{ $facet_option }{ $gap_10 }ကဏ္ဍစုံ ညွှန်ကြားချက်အတွက် ကဏ္ဍ{ $line_break }{ $indent_2 }{ $activity_option }{ $gap_9 }လုပ်ဆောင်ချက်အလိုက် စီစဉ်သည့် ညွှန်ကြားချက်အတွက် လုပ်ဆောင်ချက် ID{ $line_break }{ $indent_2 }{ $query_option }{ $gap_10 }ကိရိယာသုံး အေးဂျင့်များအတွက် နမူနာ မေးမြန်းချက်{ $line_break }{ $indent_2 }{ $full_option }{ $gap_16 }မဖြတ်ဘဲ အကြောင်းအရာ အပြည့်ပြပါ

journal.cli.talent.hook.briefing.date.overflow = အနှစ်ချုပ်ရက် သတ်မှတ်ဘောင် ကျော်နေသည်

journal.cli.talent.hook.briefing.failed = မနက်ခင်းအနှစ်ချုပ် ကြိုတင်ချိတ်ဆက်လုပ်ဆောင်မှု မအောင်မြင်ပါ: { $error }

journal.cli.talent.hook.budget = ပြင်ဆင်ထားသော တောင်းဆိုချက်သည် အနည်းဆုံး မော်ဒယ်၏ အဝင်ပမာဏ ဘောင်ကျော်နေသည်

journal.cli.talent.hook.daily.lookback = နေ့စဉ် အချိန်ဇယား ပြန်ကြည့်ကာလသည် { $range } ဘောင်ကျော်နေသည်

journal.cli.talent.hook.day.invalid = ရက် မမှန်ပါ သို့မဟုတ် ဖတ်၍မရပါ: '{ $day }'

journal.cli.talent.hook.day.missing = ရက် မပါပါ

journal.cli.talent.hook.document.stream = စာတမ်း ထည့်သွင်းမှုအပိုင်း မဟုတ်ပါ

journal.cli.talent.hook.entity.minimum = မှတ်သားထားသည့် အရာ { $entity } ၏ အချက်အလက်စုသည် အနည်းဆုံး စာလုံး { $count } ရှိသည်၊ အများဆုံး { $maximum } ဖြစ်သည်

journal.cli.talent.hook.entity.name = မှတ်သားထားသည့် အရာ၏ အမည် မပါပါ

journal.cli.talent.hook.entity.size = မှတ်သားထားသည့် အရာ { $entity } ၏ အချက်အလက်စုသည် စာလုံး { $count } ရှိသည်၊ အများဆုံး { $maximum } ဖြစ်သည်

journal.cli.talent.hook.facet.missing = ကဏ္ဍ မပါပါ

journal.cli.talent.hook.facet.read = ကဏ္ဍ { $facet } ကို ဖတ်၍မရပါ: { $error }

journal.cli.talent.hook.facets.list = ကဏ္ဍများကို စာရင်းပြ၍မရပါ: { $error }

journal.cli.talent.hook.facts.size = မှတ်သားထားသည့် အရာ၏ အချက်အလက် နောက်ခံတွင် စာလုံး { $count } ရှိသည်၊ အများဆုံး { $maximum } ဖြစ်သည်

journal.cli.talent.hook.failure = သတ်မှတ်လုပ်ငန်း '{ $talent }' အတွက် { $phase } ချိတ်ဆက်လုပ်ဆောင်မှု '{ $stage }': { $detail }

journal.cli.talent.hook.identities.read = မှတ်သားထားသည့် အရာများ၏ အထောက်အထားများကို ဖတ်၍မရပါ: { $error }

journal.cli.talent.hook.identity.object = မှတ်သားထားသည့် အရာ၏ အထောက်အထားသည် object မဟုတ်ပါ: { $path }

journal.cli.talent.hook.lookup.control = ဖိုင်လမ်းကြောင်း အစိတ်အပိုင်း '{ $candidate }' မမှန်ပါ: အမည်တွင် ထိန်းချုပ် အက္ခရာ ပါသည်

journal.cli.talent.hook.lookup.dotcomponent = ဖိုင်လမ်းကြောင်း အစိတ်အပိုင်း '{ $candidate }' မမှန်ပါ: { $dot } နှင့် { $parent } သည် မှန်ကန်သော အမည် မဟုတ်ပါ

journal.cli.talent.hook.lookup.empty = ဖိုင်လမ်းကြောင်း အစိတ်အပိုင်း '{ $candidate }' မမှန်ပါ: အမည် အလွတ်ဖြစ်နေသည်

journal.cli.talent.hook.lookup.kind = { $path } သည် ဖိုင်လမ်းညွှန် မဟုတ်ပါ ({ $kind })

journal.cli.talent.hook.lookup.layout = တိုက်ရိုက် ဖွဲ့စည်းပုံအတွက် ဆက်တိုက်ဝင်လာသည့် ဒေတာ "{ $default_stream }" လိုသည်၊ { $stream } ရသည်

journal.cli.talent.hook.lookup.rootorprefix = ဖိုင်လမ်းကြောင်း အစိတ်အပိုင်း '{ $candidate }' မမှန်ပါ: ဆက်စပ်လမ်းကြောင်း အစိတ်အပိုင်း တစ်ခုတည်း ဖြစ်ရမည်

journal.cli.talent.hook.lookup.separator = ဖိုင်လမ်းကြောင်း အစိတ်အပိုင်း '{ $candidate }' မမှန်ပါ: အမည်တွင် လမ်းကြောင်း ခွဲအမှတ် ပါသည်

journal.cli.talent.hook.possible.no.prompt = သတ်မှတ်လုပ်ငန်းအတွက် မော်ဒယ်ညွှန်ကြားချက် မရှိပါ

journal.cli.talent.hook.resolution.absent = ဖြေရှင်းထားသော မသေချာမှု { $ambiguity } က ဤဖြေရှင်းမှုခေါ်ဆိုချက်တွင် မပါသော မှတ်သားထားသည့် အရာ { $entity } ကို ညွှန်းသည်

journal.cli.talent.hook.resolution.hidden = ဖြေရှင်းထားသော မသေချာမှု { $ambiguity } က ဝှက်ထားသည့် မှတ်သားထားသော အရာ { $entity } ကို ညွှန်းသည်

journal.cli.talent.hook.review.changed = ပြင်ဆင်နေစဉ် ပြန်စစ်ရန် အဝင်ဒေတာ ပြောင်းသွားသည်

journal.cli.talent.hook.stream.layout = တိုက်ရိုက် ဖွဲ့စည်းပုံအတွက် ဆက်တိုက်ဝင်လာသည့် ဒေတာ "{ $default_stream }" လိုသည်၊ "{ $stream }" ရသည်

journal.cli.talent.hook.suggest.size = မှတ်သားထားသည့် အရာ အကြံပြုချက် နောက်ခံတွင် စာလုံး { $count } ရှိသည်၊ အများဆုံး { $maximum } ဖြစ်သည်

journal.cli.talent.hook.suggestions.array = အကြံပြုချက် JSON တွင် { $entities } array မပါပါ

journal.cli.talent.hook.suggestions.json = { $path } ရှိ အကြံပြုချက် JSON မမှန်ပါ: { $error }

journal.cli.talent.hook.suggestions.missing = အကြံပြုချက်ဖိုင် မရှိပါ: { $path }

journal.cli.talent.hook.sunday = တောင်းဆိုသည့်ရက် { $day } သည် တနင်္ဂနွေ မဟုတ်ပါ

journal.cli.talent.hook.transcript.bytes = အသံမှ ကူးထားသည့်စာ၏ ဘိုက်များသည် မှန်ကန်သော UTF-8 မဟုတ်ပါ

journal.cli.talent.hook.transcript.read = အသံမှ ကူးထားသည့်စာ { $file } ကို ဖတ်၍မရပါ: { $error }

journal.cli.talent.hook.transcript.utf8 = အသံမှ ကူးထားသည့်စာ { $file } သည် UTF-8 မဟုတ်ပါ: { $error }

journal.cli.talent.hook.week.incomplete = { $end } တွင် ကုန်မည့် အပတ်သည် ယနေ့ { $today } မတိုင်မီ မကုန်သေးပါ

journal.cli.talent.last.age = လွန်ခဲ့သော { $age } က

journal.cli.talent.last.age.duration = လွန်ခဲ့သော { $age } က ({ $duration })

journal.cli.talent.list.empty = စစ်ထုတ်ချက်နှင့် ကိုက်ညီသော ညွှန်ကြားချက် မတွေ့ပါ။

journal.cli.talent.list.group.activity = လုပ်ဆောင်ချက်အလိုက်:

journal.cli.talent.list.group.cadence = အကြိမ်နှုန်းအလိုက်:

journal.cli.talent.list.group.daily = နေ့စဉ်:

journal.cli.talent.list.group.segment = အပိုင်းအလိုက်:

journal.cli.talent.list.group.unscheduled = အချိန်ဇယားမရှိ:

journal.cli.talent.list.group.weekly = အပတ်စဉ်:

journal.cli.talent.list.header.last = နောက်ဆုံးလုပ်ဆောင်မှု

journal.cli.talent.list.header.name = အမည်

journal.cli.talent.list.header.tags = တံဆိပ်များ

journal.cli.talent.list.header.title = ခေါင်းစဉ်

journal.cli.talent.list.tag.disabled = ပိတ်ထားသည်

journal.cli.talent.list.tag.fail = မအောင်မြင်

journal.cli.talent.list.visible = { $count ->
   *[other] ညွှန်ကြားချက် { $count } ခု (ပိတ်ထားသည့် { $hidden } ခုကို မပြပါ၊ { $disabled_flag } ကို သုံးပါ)
}

journal.cli.talent.log.event.thinking = စဉ်းစားမှု

journal.cli.talent.log.event.tool = ကိရိယာ

journal.cli.talent.log.event.updated = မွမ်းမံပြီး

journal.cli.talent.log.missing = သတ်မှတ်လုပ်ငန်း လုပ်ဆောင်မှု မတွေ့ပါ: { $run }

journal.cli.talent.log.tokens = { $result } [အဝင် { $input }/အထွက် { $output }]

journal.cli.talent.logs.day.invalid = { $day_flag } ပုံစံ မမှန်ပါ: { $day }။ { $day_format } လိုသည်။

journal.cli.talent.logs.total = စုစုပေါင်း

journal.cli.talent.outcome.facet.write = FacetEntityWriteError: { $error }

journal.cli.talent.outcome.object = ရလဒ်သည် JSON object မဟုတ်ပါ

journal.cli.talent.outcome.observation.write = ObservationWriteError: { $error }

journal.cli.talent.outcome.observer.entities = entities သည် စာရင်း မဟုတ်ပါ

journal.cli.talent.outcome.observer.parse = ရလဒ်ကို JSON အဖြစ် ခွဲဖတ်၍မရပါ

journal.cli.talent.outcome.review.arrays = ရလဒ်တွင် လိုအပ်သည့် array များ မပါပါ

journal.cli.talent.outcome.review.candidate = EntityReviewCandidateError: { $error }

journal.cli.talent.outcome.review.parse = JSON မမှန်ပါ

journal.cli.talent.passages.generate = ရင်းမြစ်မှ စာပိုဒ်များ generate သို့ မရောက်နိုင်ပါ: { $error }

journal.cli.talent.passages.generate.missing = ရင်းမြစ်မှ စာပိုဒ်များ generate သို့ မရောက်နိုင်ပါ: အတူပါ လုပ်ဆောင်ဖိုင် ပျောက်နေသည်: { $path }

journal.cli.talent.passages.generate.parent = ရင်းမြစ်မှ စာပိုဒ်များ generate သို့ မရောက်နိုင်ပါ: လက်ရှိ လုပ်ဆောင်ဖိုင်အတွက် အထက်ဖိုင်လမ်းညွှန် မရှိပါ

journal.cli.talent.passages.incomplete = ရင်းမြစ် အပိုင်းအချို့တွင် စာပိုဒ် မရှိပါ၊ အပိုင်းတိုင်း၏ ရလဒ်ကို ကြည့်ပါ

journal.cli.talent.passages.unavailable = ရင်းမြစ်မှ စာပိုဒ်များ ရယူ၍မရပါ: { $detail }

journal.cli.talent.passages.unit.failed = # အပိုင်း { $index } · { $kind } · စာပိုဒ် မရှိပါ: { $reason }

journal.cli.talent.passages.unit.failed.time = # အပိုင်း { $index } · { $kind } · { $time } · စာပိုဒ် မရှိပါ: { $reason }

journal.cli.talent.passages.unit.not.attempted = # အပိုင်း { $index } · { $kind } · မစမ်းသေးပါ

journal.cli.talent.passages.unit.not.attempted.time = # အပိုင်း { $index } · { $kind } · { $time } · မစမ်းသေးပါ

journal.cli.talent.passages.unit.passages = { $count ->
   *[other] # အပိုင်း { $index } · { $kind } · စာပိုဒ် { $count } ပိုဒ်
}

journal.cli.talent.passages.unit.passages.time = { $count ->
   *[other] # အပိုင်း { $index } · { $kind } · { $time } · စာပိုဒ် { $count } ပိုဒ်
}

journal.cli.talent.passages.verbatim = ရင်းမြစ်မှ စာသားအတိုင်း:

journal.cli.talent.path.absolute = ဂျာနယ် ဖိုင်လမ်းကြောင်းသည် ဆက်စပ်လမ်းကြောင်း ဖြစ်ရမည်

journal.cli.talent.path.backslash = ဂျာနယ် ဖိုင်လမ်းကြောင်းတွင် / ကို သုံးရမည်

journal.cli.talent.path.component = ဂျာနယ် ဖိုင်လမ်းကြောင်းတွင် မမှန်သော အစိတ်အပိုင်း ပါသည်

journal.cli.talent.path.day = ရက်သည် { $day_format } ပုံစံ ဖြစ်ရမည်

journal.cli.talent.path.empty = ဂျာနယ် ဖိုင်လမ်းကြောင်း အလွတ် မဖြစ်ရပါ

journal.cli.talent.path.escape = { $relative } သည် ဂျာနယ် အမြစ်လမ်းကြောင်း အပြင်သို့ ညွှန်းနေသည် ({ $path } သို့ရောက်သည်)

journal.cli.talent.path.unreadable = ဂျာနယ် ဖိုင်လမ်းကြောင်းကို ဖတ်၍မရပါ

journal.cli.talent.prepare.configuration.name.declares.an.invalid.mobile.local.timeout = သတ်မှတ်ချက် '{ $name }' တွင် မမှန်ကန်သော { $timeout } သတ်မှတ်ထားသည်

journal.cli.talent.prepare.invalid.config.must.have.type.day.or.prompt = သတ်မှတ်ချက် မမှန်ပါ: { $type }၊ { $day } သို့မဟုတ် { $prompt } ပါရမည်

journal.cli.talent.prepare.invalid.config.segment.or.span.requires.day = သတ်မှတ်ချက် မမှန်ပါ: { $segment } သို့မဟုတ် { $span } အတွက် { $day } လိုသည်

journal.cli.talent.prepare.invalid.talent.type.kind = သတ်မှတ်လုပ်ငန်း အမျိုးအစား '{ $kind }' မမှန်ပါ

journal.cli.talent.prepare.memory.incomplete = သီးသန့် အမှတ်တရ နောက်ခံအချက်အလက် မပြည့်စုံပါ

journal.cli.talent.prepare.request.field.field.is.retired = တောင်းဆိုချက်အကွက် '{ $field }' ကို ရပ်ဆိုင်းထားသည်

journal.cli.talent.prepare.request.overrides.field.for.talent.name.are.not.allowed = သတ်မှတ်လုပ်ငန်း '{ $name }' အတွက် '{ $field }' ကို တောင်းဆိုချက်မှ အစားထိုး၍မရပါ ({ $declared } != { $requested })

journal.cli.talent.prepare.request.overrides.for.field.are.not.allowed = '{ $field }' ကို တောင်းဆိုချက်မှ အစားထိုး၍မရပါ၊ စဉ်းစားမှု ဝန်ဆောင်မှုပေးသူနှင့် မော်ဒယ်ကို စဉ်းစားမှုစာမျက်နှာတွင်သာ သတ်မှတ်သည်

journal.cli.talent.prepare.request.overrides.for.field.are.not.allowed.budget = '{ $field }' ကို တောင်းဆိုချက်မှ အစားထိုး၍မရပါ၊ ပမာဏကန့်သတ်ချက်များသည် သတ်မှတ်လုပ်ငန်း တစ်ခုစီအတွက် ဖြစ်သည်

journal.cli.talent.prepare.segment.missing = { $count ->
   *[other] အပိုင်း ဖိုင်လမ်းညွှန်များ မတွေ့ပါ: { $segments }
}

journal.cli.talent.prepare.talent.name.declares.field.in.frontmatter = သတ်မှတ်လုပ်ငန်း '{ $name }' က ရှေ့ပိုင်း သတ်မှတ်ချက်တွင် '{ $field }' သတ်မှတ်ထားသည်၊ စဉ်းစားမှု ဝန်ဆောင်မှုပေးသူနှင့် မော်ဒယ်ကို စဉ်းစားမှုစာမျက်နှာတွင်သာ သတ်မှတ်သည်

journal.cli.talent.prepare.talent.name.declares.outbound.approval.in.frontmatter = သတ်မှတ်လုပ်ငန်း '{ $name }' က ရှေ့ပိုင်း သတ်မှတ်ချက်တွင် { $outbound_approval } သတ်မှတ်ထားသည်၊ ဤအကွက်သည် စတင်ချိန် သတ်မှတ်ချက်အတွက်သာဖြစ်ပြီး သတ်မှတ်လုပ်ငန်း ဖော်ပြချက်မှ ထည့်၍မရပါ

journal.cli.talent.prepare.talent.name.not.found = သတ်မှတ်လုပ်ငန်း '{ $name }' မတွေ့ပါ

journal.cli.talent.prepare.talent.request.missing.name = သတ်မှတ်လုပ်ငန်း တောင်းဆိုချက်တွင် အမည် မပါပါ

journal.cli.talent.preview.all.lines = (စာကြောင်း { $count } ကြောင်း အကုန်ကြည့်ရန် { $full_flag } ကို သုံးပါ)

journal.cli.talent.preview.banner = ဤသတ်မှတ်လုပ်ငန်း ပို့မည့်အရာကို အကြိုပြသည်။ တကယ်လုပ်ဆောင်သကဲ့သို့ စုစည်းပြီး မော်ဒယ်ကို မခေါ်ပါ။

journal.cli.talent.preview.effective = အသုံးပြုမည့် ညွှန်ကြားချက်: { $talent }

journal.cli.talent.preview.empty = (အလွတ်)

journal.cli.talent.preview.instruction = ညွှန်ကြားချက်

journal.cli.talent.preview.no.day = ရက်မပေးသဖြင့် အကြိုပြချက်တွင် မည်သည့်ရက်၏ အပိုင်းမျှ မပါပါ။ ထည့်ပြရန် { $day_flag } { $day_format } ကို ပေးပါ။

journal.cli.talent.preview.omitted = { $count ->
   *[other] ... (စာကြောင်း { $count } ကြောင်း ချန်ထားသည်)
}

journal.cli.talent.preview.omitted.legacy = ... (စာကြောင်း { $count } ကြောင်း ချန်ထားသည်)

journal.cli.talent.preview.prestep = ဤသတ်မှတ်လုပ်ငန်းအတွက် ညွှန်ကြားချက် အကြိုပြရန် မစုစည်းနိုင်ပါ: လိုအပ်သည့် ရှေ့ဆင့်ကို သုံး၍မရပါ။

journal.cli.talent.preview.recovery.choose.a.completed.owner.activity.not.an.anticipated.or.cogi = ခန့်မှန်းထားသော သို့မဟုတ် cogitate အချက်အလက်အစား ပြီးဆုံးသည့် ပိုင်ရှင် လုပ်ဆောင်ချက်ကို ရွေးပါ။

journal.cli.talent.preview.recovery.choose.a.talent.configured.for.this.activity.kind = ဤလုပ်ဆောင်ချက် အမျိုးအစားအတွက် စီစဉ်ထားသော သတ်မှတ်လုပ်ငန်းကို ရွေးပါ။

journal.cli.talent.preview.recovery.choose.a.talent.that.loads.its.activity.s.sources = လုပ်ဆောင်ချက်၏ ရင်းမြစ်များကို ဖွင့်သည့် သတ်မှတ်လုပ်ငန်းကို ရွေးပါ။

journal.cli.talent.preview.recovery.choose.a.talent.that.reads.its.activity.source.without.a.pre = ရှေ့ဆင့်မလိုဘဲ လုပ်ဆောင်ချက် ရင်းမြစ်ကို ဖတ်သည့် သတ်မှတ်လုပ်ငန်းကို ရွေးပါ။

journal.cli.talent.preview.recovery.choose.a.talent.whose.required.pre.step.is.available.in.the = စက်တွင်း လည်ပတ်ပတ်ဝန်းကျင်တွင် လိုအပ်သည့် ရှေ့ဆင့်ကို သုံးနိုင်သော သတ်မှတ်လုပ်ငန်းကို ရွေးပါ။

journal.cli.talent.preview.recovery.choose.a.talent.whose.schedule.is.activity = အချိန်ဇယား { $schedule } ဖြစ်သည့် သတ်မှတ်လုပ်ငန်းကို ရွေးပါ

journal.cli.talent.preview.recovery.choose.an.activity.id.stored.in.the.requested.day.and.facet = တောင်းဆိုထားသည့် ရက်နှင့် ကဏ္ဍတွင် သိမ်းထားသော လုပ်ဆောင်ချက် ID ကို ရွေးပါ။

journal.cli.talent.preview.recovery.choose.an.activity.with.at.least.one.recorded.segment = အပိုင်း အနည်းဆုံးတစ်ခု ပါသည့် လုပ်ဆောင်ချက်ကို ရွေးပါ။

journal.cli.talent.preview.recovery.choose.either.activity.or.segment.not.both = { $activity_flag } သို့မဟုတ် { $segment_flag } အနက် တစ်ခုကိုသာ ရွေးပါ၊ နှစ်ခုလုံး မရွေးရပါ။

journal.cli.talent.preview.recovery.correct.the.activity.preview.input.then.retry.detail = လုပ်ဆောင်ချက် အကြိုကြည့်ရန် အဝင်တန်ဖိုးကို ပြင်ပြီး ထပ်စမ်းပါ: { $detail }

journal.cli.talent.preview.recovery.correct.the.talent.configuration.detail = သတ်မှတ်လုပ်ငန်း သတ်မှတ်ချက်ကို ပြင်ပါ: { $detail }

journal.cli.talent.preview.recovery.make.the.selected.activity.and.talent.eligible.then.retry = ရွေးထားသော လုပ်ဆောင်ချက်နှင့် သတ်မှတ်လုပ်ငန်းကို သတ်မှတ်ချက် ပြည့်မီစေပြီး ထပ်စမ်းပါ။

journal.cli.talent.preview.recovery.make.the.selected.talent.eligible.then.retry = ရွေးထားသော သတ်မှတ်လုပ်ငန်းကို သတ်မှတ်ချက် ပြည့်မီစေပြီး ထပ်စမ်းပါ။

journal.cli.talent.preview.recovery.pass.day.yyyymmdd.facet.name.and.activity.id = { $day_flag } { $yyyymmdd }၊ { $facet_flag } { $name } နှင့် { $activity_flag } ID ကို ပေးပါ။

journal.cli.talent.preview.recovery.pass.day.yyyymmdd.with.activity = { $day_flag } { $yyyymmdd } ကို { $activity_flag } နှင့် တွဲပေးပါ။

journal.cli.talent.preview.recovery.pass.facet.name.with.activity = { $facet_flag } { $name } ကို { $activity_flag } နှင့် တွဲပေးပါ။

journal.cli.talent.preview.recovery.remove.duplicate.records.with.this.id.in.the.requested.day.a = တောင်းဆိုထားသည့် ရက်နှင့် ကဏ္ဍတွင် ဤ ID တူနေသော အချက်အလက်များကို ဖယ်ရှားပါ။

journal.cli.talent.preview.recovery.repair.the.activity.span.so.every.segment.is.a.non.empty.str = အပိုင်းတိုင်း အလွတ်မဟုတ်သည့် စာသားဖြစ်စေရန် လုပ်ဆောင်ချက် အချိန်ပိုင်းကို ပြင်ပါ။

journal.cli.talent.preview.recovery.restore.a.readable.activity.record.file.then.retry.detail = ဖတ်နိုင်သည့် လုပ်ဆောင်ချက် အချက်အလက်ဖိုင်ကို ပြန်လည်ရယူပြီး ထပ်စမ်းပါ: { $detail }

journal.cli.talent.preview.recovery.restore.a.readable.segment.directory.then.retry.detail = ဖတ်နိုင်သည့် အပိုင်း ဖိုင်လမ်းညွှန်ကို ပြန်လည်ရယူပြီး ထပ်စမ်းပါ: { $detail }

journal.cli.talent.preview.recovery.restore.readable.segment.directories.then.retry.detail = ဖတ်နိုင်သည့် အပိုင်း ဖိုင်လမ်းညွှန်များကို ပြန်လည်ရယူပြီး ထပ်စမ်းပါ: { $detail }

journal.cli.talent.preview.recovery.restore.the.selected.activity.segment.then.retry = ရွေးထားသော လုပ်ဆောင်ချက် အပိုင်းကို ပြန်လည်ရယူပြီး ထပ်စမ်းပါ။

journal.cli.talent.preview.skipped = ဤသတ်မှတ်လုပ်ငန်း လုပ်ဆောင်မည် မဟုတ်ပါ: { $reason }

journal.cli.talent.show.body = အကြောင်းအရာ:

journal.cli.talent.show.body.lines = { $count ->
   *[other] စာကြောင်း { $count } ကြောင်း
}

journal.cli.talent.show.hook = ညွှန်ကြားချက် '{ $talent }' သည် ချိတ်ဆက်လုပ်ဆောင်မှုအတွက်ဖြစ်၍ တိုက်ရိုက် မလုပ်ဆောင်နိုင်ပါ။

journal.cli.talent.show.missing = ညွှန်ကြားချက် မတွေ့ပါ: { $talent }

journal.cli.talent.show.missing.path = ညွှန်ကြားချက် မတွေ့ပါ: { $talent }{ $line_break }  ရှာခဲ့သည့်နေရာ: { $path }

journal.cli.talent.show.variables = ကိန်းရှင်များ:

journal.cli.talent.startup.executable = talent မအောင်မြင်ပါ: လက်ရှိ လုပ်ဆောင်ဖိုင်ကို စစ်၍မရပါ: { $error }

journal.cli.talent.startup.package = talent မအောင်မြင်ပါ: ထည့်သွင်းထားသည့် { $package } ပက်ကေ့ချ်ကို ရှာ၍မရပါ

journal.cli.talent.work.duration = Work ရင်းမြစ်၏ ကြာချိန် မမှန်ပါ: { $error }

journal.cli.talent.work.duration.range = Work ရင်းမြစ်၏ ကြာချိန် သတ်မှတ်ဘောင် ကျော်နေသည်

journal.cli.talent.work.interval = Work ရင်းမြစ်၏ အချိန်ပိုင်း မမှန်ပါ: { $error }

journal.cli.talent.work.interval.range = Work ရင်းမြစ်၏ အချိန်ပိုင်း သတ်မှတ်ဘောင် ကျော်နေသည်

journal.cli.talent.work.key = Work ရင်းမြစ်၏ အပိုင်း မမှန်ပါ: { $segment }

journal.cli.talent.work.read = Work အပိုင်း ရလဒ်များကို ဖတ်၍မရပါ: { $error }

journal.cli.talent.work.unavailable = Work ရင်းမြစ်၏ အပိုင်းကို သုံး၍မရပါ: { $day }/{ $segment }

journal.cli.top.crashed.attempts = { $name } (ကြိုးစားမှု: { $attempts })

journal.cli.top.crashed.crashed = { $name } (ရုတ်တရက် ရပ်သွားသည်၊ ကြိုးစားမှု: { $attempts })

journal.cli.top.crashed.heading.attention = စစ်ဆေးရန်လိုသည့် ဝန်ဆောင်မှုများ:

journal.cli.top.crashed.heading.crashed = ရုတ်တရက် ရပ်သွားသည်:

journal.cli.top.crashed.retrying = { $name } (ပြန်စမ်းနေသည်၊ ကြိုးစားမှု: { $attempts })

journal.cli.top.error.apply = တာမီနယ် ပုံစံ သတ်မှတ်၍မရပါ: { $detail }

journal.cli.top.error.journal.config = ဂျာနယ် သတ်မှတ်ချက်: { $detail }

journal.cli.top.error.screen = တာမီနယ် မျက်နှာပြင်ကို ဝင်၍မရပါ: { $detail }

journal.cli.top.error.stdin.not.tty = stdin သည် တာမီနယ် မဟုတ်ပါ

journal.cli.top.error.stdout.not.tty = stdout သည် တာမီနယ် မဟုတ်ပါ

journal.cli.top.error.terminal = တာမီနယ် ပျက်ကွက်မှု: { $detail }

journal.cli.top.error.transport = ဆက်သွယ်ပို့ဆောင်မှု ပျက်ကွက်သည်: { $detail }

journal.cli.top.error.width = တာမီနယ် အကျယ်ကို မရယူနိုင်ပါ: { $detail }

journal.cli.top.error.width.unavailable = တာမီနယ် အကျယ်ကို မရနိုင်ပါ

journal.cli.top.footer.empty = q: ထွက်

journal.cli.top.footer.multi = ↑/↓: ရွှေ့  q: ထွက်


journal.cli.top.header.last.log = နောက်ဆုံးမှတ်တမ်း

journal.cli.top.header.mb = MB

journal.cli.top.header.percent = %

journal.cli.top.header.pid = PID

journal.cli.top.header.runtime = ကြာချိန်

journal.cli.top.header.service = ဝန်ဆောင်မှု

journal.cli.top.header.task = အလုပ်

journal.cli.top.header.uptime = လည်ပတ်နေချိန်

journal.cli.top.malformed.events = ပုံစံမှားနေသည့် ဖြစ်ရပ်များ: { $count } ({ $reason })

journal.cli.top.observe.describe = ဖော်ပြချက်ထုတ်

journal.cli.top.observe.idle = [မလှုပ်ရှား]

journal.cli.top.observe.idle.locked = [မလှုပ်ရှား] သော့ခတ်ထားသည်

journal.cli.top.observe.live.badge = [လက်ခံနေဆဲ]

journal.cli.top.observe.recent = မကြာသေးမီက: { $segments }

journal.cli.top.observe.screencast = မျက်နှာပြင် ဗီဒီယို { $elapsed }

journal.cli.top.observe.tmux.badge = [TMUX]

journal.cli.top.observe.tmux.captures = { $quantity ->
   *[other] မျက်နှာပြင်ပုံကွက် { $count } ကွက်
}

journal.cli.top.observe.transcribe = အသံကို စာသားပြောင်းခြင်း

journal.cli.top.observe.voice = အသံ { $hits }

journal.cli.top.queued = တန်းစီပြီး: { $commands }

journal.cli.top.reconnecting = (ပြန်ချိတ်ဆက်နေသည်)

journal.cli.top.section.observe = လက်ခံရရှိမှု

journal.cli.top.section.think = စဉ်းစားမှု

journal.cli.top.section.thinking.health = စဉ်းစားမှု အခြေအနေ

journal.cli.top.task.status.failed = မအောင်မြင်

journal.cli.top.task.status.gone = မရှိတော့ပါ

journal.cli.top.task.status.ok = အောင်မြင်

journal.cli.top.think.agents = { $total_quantity ->
   *[other] လုပ်ဆောင်မှု { $completed }/{ $total } ကြိမ်
}

journal.cli.top.think.last.failed = { $failed } မအောင်မြင်

journal.cli.top.think.last.prefix = နောက်ဆုံး: { $success } အောင်မြင်

journal.cli.top.think.segments = အပိုင်း { $completed }/{ $total }

journal.cli.top.thinking.checking = (စစ်ဆေးနေသည်)

journal.cli.top.thinking.unavailable = (အခြေအနေ မရနိုင်ပါ)

journal.cli.top.title = solstone လုပ်ဆောင်ချက် စီမံမှု

journal.cli.top.unknown = မသိရသေးပါ

journal.cli.top.waiting.services = (ဝန်ဆောင်မှုများကို စောင့်နေသည်)

journal.cli.top.waiting.status = (အခြေအနေကို စောင့်နေသည်)

journal.cli.top.waiting.think = (စဉ်းစားမှုကို စောင့်နေသည်)

journal.cli.backfill.committed = ရေးသားအတည်ပြုပြီး

journal.cli.backfill.preview = အစမ်းလုပ်ဆောင်မှု (ပြောင်းလဲမှု မရေးခဲ့ပါ)

journal.cli.describe.usage.file.required = usage: { $syntax }{ $line_break }{ $command }: အမှား: အောက်ပါ ပေးသွင်းတန်ဖိုးများ လိုသည်: { $file }

journal.cli.describe.usage.help = အသုံးပြုပုံ: { $syntax }

journal.cli.maintenance.backup.error = အရန်သိမ်းခြင်း: အမှား { $reason_field }{ $reason }

journal.cli.maintenance.backup.error.detail = အရန်သိမ်းခြင်း: အမှား { $reason_field }{ $reason } { $detail_field }{ $detail }

journal.cli.maintenance.backup.ok = အရန်သိမ်းခြင်း: အောင်မြင်သည် { $field }{ $snapshot }

journal.cli.maintenance.backup.prune.error = အရန်မိတ္တူ လိုတာချန်ပြီး ဖြတ်ထုတ်ခြင်း: အမှား { $reason_field }{ $reason }

journal.cli.maintenance.backup.prune.ok = အရန်မိတ္တူ လိုတာချန်ပြီး ဖြတ်ထုတ်ခြင်း: အောင်မြင်သည်

journal.cli.maintenance.backup.prune.skipped = အရန်မိတ္တူ လိုတာချန်ပြီး ဖြတ်ထုတ်ခြင်း: ကျော်ထားသည်

journal.cli.maintenance.backup.skipped = အရန်သိမ်းခြင်း: ကျော်ထားသည်

journal.cli.maintenance.backup.verify.error = အရန်မိတ္တူ အတည်ပြုခြင်း: အမှား { $reason_field }{ $reason }

journal.cli.maintenance.backup.verify.ok = အရန်မိတ္တူ အတည်ပြုခြင်း: အောင်မြင်သည် { $field }{ $subset }

journal.cli.maintenance.backup.verify.skipped = အရန်မိတ္တူ အတည်ပြုခြင်း: ကျော်ထားသည်

journal.cli.maintenance.health.mark.summary = { $routine }: အသစ် { $new } ခု။{ $line_break }  စုစုပေါင်း { $total } ခု။

journal.cli.maintenance.health.prune.args.integer = usage: { $command } { $syntax }{ $line_break }{ $command }: အမှား: ပေးသွင်းတန်ဖိုး { $flag }: မမှန်သော ကိန်းပြည့် တန်ဖိုး: '{ $value }'

journal.cli.maintenance.health.prune.args.positive = { $routine }: { $flag } သည် သုညထက်ကြီးသော ကိန်းပြည့် ဖြစ်ရမည်

journal.cli.maintenance.health.prune.class = { $files_quantity ->
   *[other] { $dirs_quantity ->
       *[other] { $indent }{ $class }: ဖိုင် { $files } ခု၊ ကက်ရှ် ဖိုင်လမ်းညွှန် { $dirs } ခု၊ { $bytes }
    }
}

journal.cli.maintenance.health.prune.disabled = { $routine }: ပိတ်ထားသည်

journal.cli.maintenance.health.prune.preview = { $files_quantity ->
   *[other] { $dirs_quantity ->
       *[other] { $routine }: လည်ပတ်မှုမှတ်တမ်းဖိုင် { $files } ခု၊ ကက်ရှ် ဖိုင်လမ်းညွှန် { $dirs } ခု၊ { $bytes } { $cutoff_field }{ $cutoff } ကို လိုတာချန်ပြီး ဖြတ်ထုတ်မည်
    }
}

journal.cli.maintenance.health.prune.result = { $files_quantity ->
   *[other] { $dirs_quantity ->
       *[other] { $routine }: လည်ပတ်မှုမှတ်တမ်းဖိုင် { $files } ခု၊ ကက်ရှ် ဖိုင်လမ်းညွှန် { $dirs } ခု၊ { $bytes } { $cutoff_field }{ $cutoff } ကို လိုတာချန်ပြီး ဖြတ်ထုတ်ပြီး
    }
}

journal.cli.maintenance.list.empty = ထိန်းသိမ်းမှု အလုပ်များ မတွေ့ပါ။

journal.cli.reprocess.owed.summary = { $owed_quantity ->
   *[other] { $days_quantity ->
       *[other] { $unreadable_quantity ->
           *[other] { $owed } owed output(s) on { $days } past day(s); { $unreadable } unreadable day(s)
        }
    }
}

journal.cli.reprocess.owed.summary.causes = { $owed_quantity ->
   *[other] { $days_quantity ->
       *[other] { $unreadable_quantity ->
           *[other] { $owed } owed output(s) on { $days } past day(s): { $summary }; { $unreadable } unreadable day(s)
        }
    }
}

journal.cli.reprocess.submitted.from.scratch = { $day } အတွက် reprocess (from-scratch) တောင်းဆိုချက် ပို့ပြီး

journal.cli.reprocess.submitted.process.now = { $day } အတွက် reprocess (process-now) တောင်းဆိုချက် ပို့ပြီး

journal.cli.reprocess.unreadable = { $day }  (ဖတ်၍မရပါ: { $error })

journal.cli.maintenance.backup.prune.skipped.reason = အရန်မိတ္တူ လိုတာချန်ပြီး ဖြတ်ထုတ်ခြင်း: ကျော်ထားသည် { $reason_field }{ $reason }

journal.cli.maintenance.backup.taken.over = အရန်သိမ်းခြင်း: သင့်ဂျာနယ်၏ အခြားမိတ္တူတစ်ခုက ကုဒ်ဝှက်ထားသည့် အရန်မိတ္တူကို လွှဲယူလိုက်သဖြင့် ဤနေရာတွင် ပိတ်ထားသည်။ အရန်သိမ်းမှုကို ထပ်မံ မစီစဉ်သတ်မှတ်မီ အကူအညီ ရယူပါ: { $support_link }

journal.cli.offload.stopped.binding.invalid = ရွှေ့သိမ်းမှု ရပ်သွားသည်: သင့်ဂျာနယ်၏ ကုဒ်ဝှက်ထားသည့် အရန်မိတ္တူနှင့် ချိတ်ဆက်မှုကို ငြင်းပယ်ခဲ့သည်။

journal.cli.offload.stopped.binding.superseded = ရွှေ့သိမ်းမှု ရပ်သွားသည်: သင့်ဂျာနယ်၏ အခြားမိတ္တူတစ်ခုက ကုဒ်ဝှက်ထားသည့် အရန်မိတ္တူကို လွှဲယူလိုက်သည်။

journal.cli.offload.stopped.broker.error = ရွှေ့သိမ်းမှု ရပ်သွားသည်: { $company } လည်ပတ်ပေးသော အရန်သိမ်း ဝန်ဆောင်မှုသည် တောင်းဆိုချက်ကို အပြီးမသတ်နိုင်ခဲ့ပါ။

journal.cli.offload.stopped.broker.unreachable = ရွှေ့သိမ်းမှု ရပ်သွားသည်: { $company } လည်ပတ်ပေးသော အရန်သိမ်း ဝန်ဆောင်မှုကို ချိတ်ဆက်မရခဲ့ပါ။


journal.cli.depict.input.kind = ပုံဖိုင် မဟုတ်ပါ: { $path }။ မည်သည့်အရာမျှ မပြောင်းလဲပါ။ ယင်းအစား ပုံဖိုင်ကို ရွေးပါ။

journal.cli.describe.input.kind = မျက်နှာပြင်မှတ်တမ်း သို့မဟုတ် ပုံ မဟုတ်ပါ: { $path }။ မည်သည့်အရာမျှ မပြောင်းလဲပါ။ ယင်းအစား ဗီဒီယို သို့မဟုတ် ပုံဖိုင်ကို ရွေးပါ။

journal.cli.segment.help.move.limits = မူရင်းဖိုင်များကို အရန်မိတ္တူသို့ ရွှေ့သိမ်းထားသည့် အသံနှင့် မျက်နှာပြင် ဖိုင်ကို မူရင်းဖိုင်များ ပြန်မရောက်မချင်း ရွှေ့မရပါ။ ဦးစွာ ထိုဖိုင်၏ ရက်ဖြင့် `{ $command }` ကို လုပ်ဆောင်ပါ။ glow ကို နေရာအသစ်သို့ ရွှေ့မရဘဲ မူလနေရာသို့သာ ပြန်ရွှေ့နိုင်သည်။

journal.cli.segment.move.held.changed = ရွှေ့မှု စတင်နေစဉ် ဤဖိုင်နောက်သို့ နောက်ထပ် အသံနှင့် မျက်နှာပြင် ဖိုင် ရောက်လာသည်၊ သို့မဟုတ် နောက်ဖိုင် ရွှေ့သွားသည်။ မည်သည့်အရာမျှ မပြောင်းလဲပါ။ တူညီသည့် ကွန်မန်းကို ထပ်လုပ်ဆောင်ပါ။

journal.cli.segment.move.held.destination = { $path } ရှိ အသံနှင့် မျက်နှာပြင် ဖိုင်မှ ရွှေ့သိမ်းထားသည့် မူရင်းဖိုင်များကို အရန်မိတ္တူတွင် သိမ်းထားဆဲဖြစ်သဖြင့် ထိုနေရာသို့ မည်သည့်အရာမျှ ရွှေ့မရပါ။ မည်သည့်အရာမျှ မပြောင်းလဲပါ။ အခြားရက် သို့မဟုတ် အချိန်ကို ရွေးပါ။ အသံနှင့် မျက်နှာပြင် ဖိုင်ကို ဤနေရာသို့ ပြန်ရွှေ့မည်ဆိုပါက ဦးစွာ အကူအညီ ရယူပြီး ထိုအချိန်အထိ အရန်မိတ္တူကို မူလအတိုင်း ထားပါ။ ၎င်းကို မပိတ်ပါနှင့်။ သိမ်းရာနေရာကိုလည်း မပြောင်းပါနှင့်။

journal.cli.segment.move.held.source = { $path } ၏ မူရင်းဖိုင်အချို့ကို အရန်မိတ္တူသို့ ရွှေ့သိမ်းထားသဖြင့် ဤအသံနှင့် မျက်နှာပြင် ဖိုင်ကို ရွှေ့ပါက ၎င်းတို့နှင့် အဆက်ပြတ်သွားမည်။ မည်သည့်အရာမျှ မပြောင်းလဲပါ။ ထိုရက်မှ မူရင်းဖိုင်များကို ပြန်ယူရန် `{ $command } { $day }` ကို လုပ်ဆောင်ပြီးမှ အသံနှင့် မျက်နှာပြင် ဖိုင်ကို ရွှေ့ပါ။

journal.cli.segment.move.held.unknown = { $day } အတွက် အရန်မိတ္တူထဲတွင် ပါဝင်သည်များ၏ စာရင်းအချို့ ပျောက်နေသည် သို့မဟုတ် ဖတ်မရပါ။ ထို့ကြောင့် ဤအသံနှင့် မျက်နှာပြင် ဖိုင်ကို ရွှေ့ရန် စိတ်ချရမရ ဂျာနယ်က မပြောနိုင်ပါ။ မည်သည့်အရာမျှ မပြောင်းလဲပါ။ ဤကိစ္စအတွက် အကူအညီ ရယူပြီး ထိုအချိန်အထိ အရန်မိတ္တူကို မူလအတိုင်း ထားပါ။ ၎င်းကို မပိတ်ပါနှင့်။ သိမ်းရာနေရာကိုလည်း မပြောင်းပါနှင့်။

journal.cli.segment.relocation.glow = ဤအရာသည် glow ဖြစ်သည်။ glow ကို နေရာအသစ်သို့ ရွှေ့မရဘဲ မူလနေရာသို့သာ ပြန်ရွှေ့နိုင်သည်။ မည်သည့်အရာမျှ မပြောင်းလဲပါ။

journal.cli.segment.relocation.successor = နောက်လာသည့် အသံနှင့် မျက်နှာပြင် ဖိုင်သည် ဤဖိုင်နောက်တွင် မရှိတော့သဖြင့် နောက်ဖိုင်ကို မူလအတိုင်း ထားခဲ့သည်

journal.cli.offload.stopped.hosted.entitlement.inactive.v2 = ရွှေ့သိမ်းမှု ရပ်သွားသည်: ဝန်ဆောင်မှုစာမျက်နှာတွင် ကုဒ်ဝှက်ထားသည့် အရန်မိတ္တူကို ဖွင့်မထားပါ။

journal.cli.talent.hook.week.arguments = think --weekly ကို --day ရက်စွဲတစ်ခုတည်းနှင့် သုံးပါ။

journal.cli.talent.hook.week.changed = ရက်သတ္တပတ်၏ ပထမနေ့ ပြောင်းသွားသည်။ အပတ်စဉ် အလုပ်ကို ပြန်မလုပ်ဆောင်မီ ဆက်တင်များရှိ နိုင်ငံကို စစ်ဆေးပါ။

journal.cli.talent.hook.week.repair = ဤအပတ်စဉ် ပြင်ဆင်ချက်သည် စောင့်ဆိုင်းနေခြင်း မရှိတော့ပါ။ နောက်ထပ် ပြင်ဆင်ချက် မတောင်းဆိုမီ သိမ်းထားသည့် စာမျက်နှာကို စစ်ဆေးပါ။

journal.cli.talent.hook.week.start = { $day } သည် ရက်သတ္တပတ်တစ်ပတ်၏ အလယ်ပိုင်းတွင် ကျရောက်နေသည်။ ပထမနေ့အဖြစ် { $start } ကို သုံးပါ သို့မဟုတ် ဆက်တင်များရှိ နိုင်ငံကို စစ်ဆေးပါ။

journal.cli.talent.hook.week.unreadable = သင့်ဂျာနယ်သည် { $day } အတွက် သိမ်းထားသည့် ရက်သတ္တပတ်ကို စစ်ဆေးမရပါ။ ထပ်မစမ်းမီ reflections/weekly ရှိ ဖိုင်များကို စစ်ဆေးပါ။

journal.cli.talent.hook.week.wait = သင့်ဂျာနယ်သည် { $day } တွင် စတင်သည့် ရက်သတ္တပတ်ကို အပ်ဒိတ်မလုပ်နိုင်ပါ။ ထပ်မစမ်းမီ သိမ်းထားသည့် စာမျက်နှာနှင့် စောင့်ဆိုင်းနေသည့် ပြင်ဆင်ချက်များကို စစ်ဆေးပါ။

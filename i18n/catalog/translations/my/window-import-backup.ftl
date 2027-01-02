journal.window.backup.age.backup.failed.clock = အရန်သိမ်းရန် ကြိုးစားမှု မအောင်မြင်ပါ · { $recorded_at }

journal.window.backup.age.backup.failed.day = { $quantity ->
    *[other] { $count } ရက်က အရန်သိမ်းရန် ကြိုးစားမှု မအောင်မြင်ပါ
}

journal.window.backup.age.backup.failed.hour = { $quantity ->
    *[other] { $count } နာရီက အရန်သိမ်းရန် ကြိုးစားမှု မအောင်မြင်ပါ
}

journal.window.backup.age.backup.failed.minute = { $quantity ->
    *[other] { $count } မိနစ်က အရန်သိမ်းရန် ကြိုးစားမှု မအောင်မြင်ပါ
}

journal.window.backup.age.backup.failed.month = { $quantity ->
    *[other] { $count } လက အရန်သိမ်းရန် ကြိုးစားမှု မအောင်မြင်ပါ
}

journal.window.backup.age.backup.failed.second = { $quantity ->
    *[other] { $count } စက္ကန့်က အရန်သိမ်းရန် ကြိုးစားမှု မအောင်မြင်ပါ
}

journal.window.backup.age.backup.failed.week = { $quantity ->
    *[other] { $count } ပတ်က အရန်သိမ်းရန် ကြိုးစားမှု မအောင်မြင်ပါ
}

journal.window.backup.age.elapsed.clock = { $recorded_at }

journal.window.backup.age.elapsed.day = { $quantity ->
   *[other] { $count } ရက်က
}

journal.window.backup.age.elapsed.hour = { $quantity ->
   *[other] { $count } နာရီက
}

journal.window.backup.age.elapsed.minute = { $quantity ->
   *[other] { $count } မိနစ်က
}

journal.window.backup.age.elapsed.month = { $quantity ->
   *[other] { $count } လက
}

journal.window.backup.age.elapsed.second = { $quantity ->
   *[other] { $count } စက္ကန့်က
}

journal.window.backup.age.elapsed.week = { $quantity ->
   *[other] { $count } ပတ်က
}

journal.window.backup.capacity.gb = { $amount } { $unit }

journal.window.backup.capacity.gib = { $amount } { $unit }

journal.window.backup.capacity.mb = { $amount } { $unit }

journal.window.backup.capacity.mib = { $amount } { $unit }

journal.window.backup.consent.destination.backup.only.days = { $days_quantity ->
    *[other] ဂျာနယ်ထဲမှ { $days } ရက်စာ ({ $backup_size }) ကို ထိုအရန်မိတ္တူတွင်သာ သိမ်းထားသည်။
}

journal.window.backup.consent.teardown.backup.only.days = { $days_quantity ->
    *[other] { $days } ရက်စာ မူရင်းအဟောင်းများ ({ $backup_size }) ကို အရန်မိတ္တူတွင်သာ သိမ်းထားသဖြင့် ဂျာနယ်က အရန်မိတ္တူကို မဖျက်သေးပါ။ ၎င်းတို့ကို ဦးစွာ ပြန်ယူပြီးမှ အရန်သိမ်းခြင်း ပိတ်ပြီး အရန်မိတ္တူ ဖျက်ရန် ပြန်လာပါ။
}

journal.window.backup.consent.teardown.hosted.backup.only.days = { $days_quantity ->
    *[other] { $days } ရက်စာ မူရင်းအဟောင်းများ ({ $backup_size }) ကို အရန်မိတ္တူတွင်သာ သိမ်းထားသဖြင့် ဂျာနယ်က အရန်မိတ္တူကို မဖျက်သေးပါ။ ၎င်းတို့ကို ဦးစွာ ပြန်ယူပြီးမှ အရန်သိမ်းခြင်း ပိတ်ပြီး အရန်မိတ္တူ ဖျက်ရန် ပြန်လာပါ။ ဤနေရာတွင် အရန်မိတ္တူဖျက်ခြင်းကြောင့် ဝန်ဆောင်မှုစာမျက်နှာတွင် တစ်စုံတစ်ရာ ပြောင်းလဲမည်မဟုတ်ပါ။
}

journal.window.backup.copy.action.labels.backup.now = ယခု အရန်သိမ်း

journal.window.backup.copy.action.labels.cancel = ပယ်ဖျက်

journal.window.backup.copy.action.labels.change.destination = သိုလှောင်ရာ ပြောင်း

journal.window.backup.copy.action.labels.check.cleanup = ပြန်စစ်

journal.window.backup.copy.action.labels.cleanup.blocked = ဂျာနယ်လုပ်ငန်းတစ်ခု ရပ်သွားကြောင်း အတည်မပြုနိုင်ပါ။ ထိုလုပ်ငန်း ရပ်ပြီးမှ အရန်သိမ်းခြင်းကို ဆက်လုပ်နိုင်မည်။

journal.window.backup.copy.action.labels.cleanup.checking = အရန်သိမ်းနိုင်မနိုင် စစ်နေသည်

journal.window.backup.copy.action.labels.cleanup.contended = ခဏနေ ပြန်စစ်ပါ။

journal.window.backup.copy.action.labels.cleanup.waiting = အရန်သိမ်းခြင်း ဆက်လုပ်ရန် စောင့်နေသည်

journal.window.backup.copy.action.labels.confirm.rotated.key = ကီးအသစ် အတည်ပြု

journal.window.backup.copy.action.labels.enable = အရန်သိမ်းခြင်း ဖွင့်

journal.window.backup.copy.action.labels.finish.cleanup = အရန်သိမ်းခြင်းကို အပြီးရပ်

journal.window.backup.copy.action.labels.finish.task = လုပ်ငန်းကို အပြီးရပ်

journal.window.backup.copy.action.labels.finishing.cleanup = အရန်သိမ်းခြင်းကို ရပ်နေသည်…

journal.window.backup.copy.action.labels.finishing.task = လုပ်ငန်းကို ရပ်နေသည်…

journal.window.backup.copy.action.labels.pause = အရန်သိမ်းခြင်း ခေတ္တရပ်

journal.window.backup.copy.action.labels.resume = အရန်သိမ်းခြင်း ဆက်လုပ်

journal.window.backup.copy.action.labels.rotate.key = ပြန်ရယူကီး အစားထိုး

journal.window.backup.copy.action.labels.save.destination = သိုလှောင်ရာ သိမ်း

journal.window.backup.copy.action.labels.save.retention = ဤအရေအတွက်များ သိမ်း

journal.window.backup.copy.action.labels.start = စတင်

journal.window.backup.copy.action.labels.teardown = အရန်သိမ်းခြင်း ပိတ်ပြီး အရန်မိတ္တူ ဖျက်

journal.window.backup.copy.action.labels.try.again = ထပ်စမ်းပါ

journal.window.backup.copy.action.labels.understand = နားလည်ပါသည်

journal.window.backup.copy.action.labels.view.key = ပြန်ရယူကီး ကြည့်

journal.window.backup.copy.brand.lock = သင့်ဂျာနယ်သည် အမြဲ သီးသန့်ဖြစ်ပြီး သင်တစ်ဦးတည်းသာ ပိုင်ဆိုင်ပါသည်။

journal.window.backup.copy.confirm.escape = ကီး ပြန်ကြည့်

journal.window.backup.copy.confirm.prompt = ခုနက မှတ်ထားသည့် ပြန်ရယူကီးကို ထည့်ပါ။

journal.window.backup.copy.destination.edit.checking = သိုလှောင်ရာကို စစ်နေသည်…

journal.window.backup.copy.destination.edit.confirm.action = သိုလှောင်ရာအသစ် သုံး

journal.window.backup.copy.destination.edit.confirm.days.unavailable = ဂျာနယ်၏ ရက်မည်မျှစာကို ထိုအရန်မိတ္တူတွင်သာ သိမ်းထားသည်ကို ယခု မစစ်နိုင်ပါ။

journal.window.backup.copy.destination.edit.confirm.lead = ရှိပြီးသား အရန်မိတ္တူကို မပြောင်းဘဲ နေရာတွင်ပင် ထားမည်။ ပြောင်းပြီးလျှင် ဂျာနယ်က ထိုနေရာတွင် အရန်သိမ်းခြင်း၊ ပြန်ယူခြင်း မလုပ်တော့ပါ။

journal.window.backup.copy.destination.edit.confirm.title = နေရာအသစ်တွင် အရန်သိမ်းမည်လား။

journal.window.backup.copy.destination.edit.keep.hint = လက်ရှိ အထောက်အထားများကို ဆက်သုံးရန် အကွက်နှစ်ခုလုံး ချန်ထားပါ။

journal.window.backup.copy.destination.edit.lead = သိုလှောင်ရာ၊ အထောက်အထားများ သို့မဟုတ် နှစ်ခုလုံးကို ပြောင်းပါ။ ပြန်ရယူကီး မပြောင်းပါ။

journal.window.backup.copy.destination.edit.no.change = ဤသည်မှာ လက်ရှိ သိုလှောင်ရာ ဖြစ်သည်။

journal.window.backup.copy.destination.edit.partial.credentials = နှစ်ခုလုံး ထည့်ပါ။ လက်ရှိ အထောက်အထားများ ဆက်သုံးရန် နှစ်ခုလုံး ချန်ထားပါ။

journal.window.backup.copy.destination.edit.refusals.auth.failed = သိုလှောင်ရာက အထောက်အထားများကို လက်မခံ၍ ဘာမှ မသိမ်းခဲ့ပါ။ အထောက်အထားများကို စစ်ပြီး ထပ်စမ်းပါ။

journal.window.backup.copy.destination.edit.refusals.bucket.not.found = ဤအထောက်အထားများဖြင့် ထိုအမည်ရှိ ဘတ်ကတ်ကို မဖွင့်နိုင်၍ ဘာမှ မသိမ်းခဲ့ပါ။ သိုလှောင်ရာရှိ ဘတ်ကတ်အမည်ကို စစ်ပါ။

journal.window.backup.copy.destination.edit.refusals.destination.unchanged = ဤသည်မှာ လက်ရှိ သိုလှောင်ရာ ဖြစ်သည်။

journal.window.backup.copy.destination.edit.refusals.locked = ထိုနေရာရှိ အရန်မိတ္တူကို သုံးနေ၍ ဘာမှ မသိမ်းခဲ့ပါ။ ခဏနေ ထပ်စမ်းပါ။

journal.window.backup.copy.destination.edit.refusals.repository.key.refused = ထိုနေရာတွင် ပြန်ရယူကီးဖြင့် ဖွင့်မရသည့် အရန်မိတ္တူ ရှိပြီးဖြစ်၍ ဘာမှ မသိမ်းခဲ့ပါ။ အခြား သိုလှောင်ရာ ရွေးပါ။

journal.window.backup.copy.destination.edit.refusals.timeout = သိုလှောင်ရာက အချိန်မီ မတုံ့ပြန်၍ ဘာမှ မသိမ်းခဲ့ပါ။ သိုလှောင်ရာနှင့် အထောက်အထားများကို စစ်ပြီး ထပ်စမ်းပါ။

journal.window.backup.copy.destination.edit.refusals.unreachable = သိုလှောင်ရာကို ဖွင့်မရ၍ ဘာမှ မသိမ်းခဲ့ပါ။ သိုလှောင်ရာနှင့် အထောက်အထားများကို စစ်ပြီး ထပ်စမ်းပါ။

journal.window.backup.copy.destination.edit.saved.credentials = သိမ်းပြီး။ အထောက်အထားအသစ်ဖြင့် အရန်မိတ္တူ ဖွင့်နိုင်သည်။

journal.window.backup.copy.destination.edit.saved.existing = သိမ်းပြီး။ ထိုနေရာတွင် ရှိပြီးသား အရန်သိမ်း သိုလှောင်ရာကို သင့်ဂျာနယ်က ဖွင့်နိုင်သဖြင့် ယင်းကို ဆက်သုံးမည်။ သိမ်းခြင်းသည် မိတ္တူအပြည့် ပါမပါ မစစ်ဆေးသဖြင့် အခြားမိတ္တူများကိုလည်း သိမ်းထားပါ။

journal.window.backup.copy.destination.edit.saved.new = သိမ်းပြီး။ ထိုနေရာတွင် အရန်မိတ္တူ မရှိသေး၍ ဂျာနယ်က အသစ်တစ်ခု ဖန်တီးခဲ့သည်။

journal.window.backup.copy.destination.field.labels.access.key.id = ဝင်သုံးခွင့်ကီး ID

journal.window.backup.copy.destination.field.labels.b2.application.key = အက်ပ်ကီး

journal.window.backup.copy.destination.field.labels.b2.key.id = ကီး ID

journal.window.backup.copy.destination.field.labels.backend = အရန်သိမ်းရာ အမျိုးအစား

journal.window.backup.copy.destination.field.labels.repository = သိုလှောင်ရာ

journal.window.backup.copy.destination.field.labels.secret.access.key = လျှို့ဝှက် ဝင်သုံးခွင့်ကီး

journal.window.backup.copy.destination.modes.byo.desc = ကိုယ်ပိုင် ဘတ်ကတ်နှင့် အထောက်အထားများ။ မူလရွေးချယ်မှု။

journal.window.backup.copy.destination.modes.byo.note = { $slot1 } က ဤလမ်းကြောင်းတွင် လုံးဝ မပါဝင်ပါ။

journal.window.backup.copy.destination.modes.byo.title = ကိုယ်ပိုင်

journal.window.backup.copy.destination.modes.hosted.cta = အရန်သိမ်းရန် ပြင်ဆင် →

journal.window.backup.copy.destination.modes.hosted.desc = စက်ပြင်ပ အပိုင်းကို { $slot1 } က လည်ပတ်ပေးသည်။

journal.window.backup.copy.destination.modes.hosted.note = စက်မှ မထွက်မီ စက်ပေါ်တွင် ကုဒ်ဝှက်ထားသည့် မိတ္တူကိုသာ { $slot1 } က သိမ်းထားသည်။

journal.window.backup.copy.destination.modes.hosted.title = { $slot1 } လည်ပတ်ပေးသည်

journal.window.backup.copy.destination.object.lock.summary = ဘတ်ကတ် ပြင်ဆင်ရန် မှတ်ချက်များ

journal.window.backup.copy.destination.object.lock.warning = ဘတ်ကတ်တွင် Compliance မုဒ်ဖြင့် Object Lock မဖွင့်ပါနှင့်။ အရန်မိတ္တူဟောင်းနှင့် လော့ခ်များ ရှင်းလင်းမှုကို ဟန့်တားသည်။ ပြင်ဆင်မရစေရန် လိုလျှင် Governance မုဒ် သုံးပါ။

journal.window.backup.copy.destination.reason.labels.auth.failed = သိုလှောင်ရာက ကီး သို့မဟုတ် အထောက်အထားများကို လက်မခံပါ။ သိုလှောင်ရာ အသေးစိတ်ကို စစ်ပြီး ထပ်စမ်းပါ။

journal.window.backup.copy.destination.reason.labels.bucket.not.found = ဤအထောက်အထားများဖြင့် ထိုအမည်ရှိ ဘတ်ကတ်ကို မဖွင့်နိုင်ပါ။ သိုလှောင်ရာတွင် သိုလှောင်မှုကီးအမည်အစား ဘတ်ကတ်အမည် သုံးထားကြောင်း စစ်ပါ။ ဘတ်ကတ်မရှိသေးလျှင် သိုလှောင်မှုဝန်ဆောင်မှုတွင် ဦးစွာ ဖန်တီးပါ။

journal.window.backup.copy.destination.reason.labels.locked = သိုလှောင်ရာကို သုံးနေသည်။ ခဏနေ ထပ်စမ်းပါ။

journal.window.backup.copy.destination.reason.labels.repo.exists = သိုလှောင်ရာကို ချိတ်ဆက်နိုင်ပြီး ပြင်ဆင်ပြီးဖြစ်သည်။

journal.window.backup.copy.destination.reason.labels.repo.missing = သိုလှောင်ရာကို ချိတ်ဆက်နိုင်ပြီး ပြင်ဆင်ရန် လိုသည်။

journal.window.backup.copy.destination.reason.labels.timeout = သိုလှောင်ရာက အချိန်မီ မတုံ့ပြန်ပါ။ ခဏနေ ထပ်စမ်းပါ။

journal.window.backup.copy.destination.reason.labels.unreachable = သိုလှောင်ရာကို ချိတ်ဆက်မရပါ။ အရန်သိမ်းရာ နေရာကို စစ်ပြီး ထပ်စမ်းပါ။

journal.window.backup.copy.destination.repository.hint = ဘတ်ကတ်အတွက် restic သိုလှောင်ရာ၊ ဥပမာ { $slot1 }

journal.window.backup.copy.educate.stakes = ပြန်ယူရန် ပြန်ရယူကီး လိုသည်။ ထို့အပြင် သိုလှောင်ရာ အသေးစိတ် သို့မဟုတ် ဝန်ဆောင်မှုစာမျက်နှာသို့ ဝင်ရန် လိုသည်။ ကီးပျောက်လျှင် { $slot1 } အပါအဝင် မည်သူမျှ အရန်မိတ္တူကို ပြန်ယူမပေးနိုင်ပါ။

journal.window.backup.copy.error.intro = ထိုလုပ်ဆောင်ချက် မပြီးမြောက်နိုင်ခဲ့ပါ။ ထပ်စမ်းပါ။ ထပ်မံ ဖြစ်ပွားပါက အကူအညီ ရယူပါ။

journal.window.backup.copy.hosted.location.detail.summary = သိုလှောင်ရာ လိပ်စာအတိအကျ

journal.window.backup.copy.hosted.location.label = { $slot1 } လည်ပတ်ပေးသည့် သိုလှောင်ရာ

journal.window.backup.copy.hosted.manage.label = ဝန်ဆောင်မှုစာမျက်နှာတွင် အရန်မိတ္တူ စီမံ →

journal.window.backup.copy.hosted.open.portal = ဝန်ဆောင်မှုစာမျက်နှာ ဖွင့်

journal.window.backup.copy.hosted.setup.hint = { $slot1 } လည်ပတ်ပေးသော ကုဒ်ဝှက်ထားသည့် အရန်မိတ္တူကို ပြင်ဆင်မည်။ ပွင့်လာသည့် ဝန်ဆောင်မှုစာမျက်နှာတွင် အပြီးဖွင့်ပြီးမှ ပြန်လာပါ။ ဂျာနယ်က စက်တွင်သာ ရှိမည်။ { $slot2 } လည်ပတ်သည့် သိုလှောင်ရာသို့ ကုဒ်ဝှက်မိတ္တူသာ ရောက်ပြီး { $slot3 } က လုံးဝ ဖတ်မရပါ။

journal.window.backup.copy.intro.bullets.item1 = စက်မှ မထွက်မီ စက်ပေါ်တွင် ကုဒ်ဝှက်ထားသည်

journal.window.backup.copy.intro.bullets.item2 = အချိန်မရွေး ရွေးချယ်နိုင်

journal.window.backup.copy.intro.bullets.item3 = အချိန်မရွေး ဖျက်နိုင်

journal.window.backup.copy.intro.optional = ဂျာနယ်က စက်တွင်သာ ရှိသည်။ အရန်သိမ်းရန် စိတ်ကြိုက် ရွေးချယ်နိုင်သည်။

journal.window.backup.copy.intro.steps = ပြန်ရယူကီးကို သိမ်းပြီး ကုဒ်ဝှက်ထားသည့် အရန်မိတ္တူကို ထားမည့်နေရာ ရွေးပါ။ ပြန်ယူရန် ထိုကီးအပြင် သိုလှောင်ရာ အသေးစိတ် လိုသည်။ { $slot1 } လည်ပတ်သည့် သိုလှောင်ရာဆိုလျှင် အသေးစိတ်အစား ဝန်ဆောင်မှုစာမျက်နှာသို့ ဝင်နိုင်သည်။

journal.window.backup.copy.intro.subtitle = ဂျာနယ်၏ မိတ္တူတစ်ခုကို လုံခြုံရာတွင် ကုဒ်ဝှက်သိမ်းပါ။ သင်တစ်ဦးတည်း ဖတ်နိုင်သည်။

journal.window.backup.copy.intro.title = ကုဒ်ဝှက်ထားသည့် အရန်မိတ္တူ

journal.window.backup.copy.key.clipboard.caveat = ကူးယူလျှင် ပြန်ရယူကီးကို ကလစ်ဘုတ်တွင် ထားမည်။ ကီးသိမ်းပြီးလျှင် ကလစ်ဘုတ်ကို ရှင်းပါ။

journal.window.backup.copy.key.continue = ဆက်လုပ်

journal.window.backup.copy.key.copy.failed = ပြန်ရယူကီးကို မကူးနိုင်ခဲ့ပါ။ ဆက်မလုပ်မီ ဖိုင်အဖြစ် သိမ်းပါ သို့မဟုတ် ချရေးပါ။

journal.window.backup.copy.key.copy.label = ကူးယူ

journal.window.backup.copy.key.pm.caution = ယုံကြည်သည့် စကားဝှက် စီမံကိရိယာထဲတွင်သာ ပြန်ရယူကီးကို သိမ်းပါ။ { $slot1 } က မည်သည့်ကိရိယာကိုမျှ အထူးအကြံမပြုပါ။

journal.window.backup.copy.key.save.failed = ပြန်ရယူကီးကို မသိမ်းနိုင်ခဲ့ပါ။ ဆက်မလုပ်မီ ကူးယူပါ သို့မဟုတ် ချရေးပါ။

journal.window.backup.copy.key.save.key = ပြန်ရယူကီး သိမ်း

journal.window.backup.copy.key.theft.honesty = ပြန်ရယူကီးရထားသူတိုင်း အရန်မိတ္တူတစ်ခုလုံးကို ဖတ်နိုင်သည်။ ပင်မစကားဝှက်ကဲ့သို့ သိမ်းပါ။

journal.window.backup.copy.management.destructive.action = အရန်သိမ်းခြင်း ပိတ်ပြီး အရန်မိတ္တူ ဖျက်

journal.window.backup.copy.management.destructive.caption = ကုဒ်ဝှက်ထားသည့် အရန်မိတ္တူကို ဖျက်ပြီး အသစ်ထပ်အရန်သိမ်းခြင်းကို ရပ်မည်။ ဂျာနယ်ကို မထိပါ။

journal.window.backup.copy.management.pause.caption = ဆက်လုပ်သည်အထိ အရန်သိမ်းခြင်း၊ နမူနာရွေးစစ်ခြင်း၊ ရှင်းလင်းခြင်းနှင့် မီဒီယာ ရွှေ့သိမ်းခြင်း ရပ်မည်။ အရန်မိတ္တူ၊ ကီးများနှင့် မှတ်တမ်း မပြောင်းပါ။

journal.window.backup.copy.management.pause.title = အရန်သိမ်းခြင်း ခေတ္တရပ်

journal.window.backup.copy.management.paused.body = ဆက်လုပ်သည်အထိ အရန်သိမ်းခြင်း မလုပ်ဆောင်ပါ။ သင့်အရန်မိတ္တူ ယခင်အတိုင်း ရှိနေသည်။

journal.window.backup.copy.management.paused.hosted.note = ခေတ္တရပ်ခြင်းဖြင့် ဝန်ဆောင်မှုစာမျက်နှာရှိ ကုဒ်ဝှက်ထားသည့် အရန်မိတ္တူကို မပိတ်ပါ။

journal.window.backup.copy.management.paused.title = အရန်သိမ်းခြင်း ခေတ္တရပ်ထားသည်

journal.window.backup.copy.management.retention.hint = သင့်ဂျာနယ်သည် နာရီ၊ ရက်၊ အပတ်နှင့် လ တစ်ခုစီမှ အသစ်ဆုံး မိတ္တူကို ဤအရေအတွက်အထိ သိမ်းထားသည်။ ရှင်းလင်းမှုက ကျန်ရှိသည်များကို ဖယ်ရှားနိုင်သည်။

journal.window.backup.copy.management.retention.labels.daily = နေ့စဉ်

journal.window.backup.copy.management.retention.labels.hourly = နာရီတိုင်း

journal.window.backup.copy.management.retention.labels.monthly = လစဉ်

journal.window.backup.copy.management.retention.labels.weekly = အပတ်စဉ်

journal.window.backup.copy.management.rotate.confirm.action = ကီး အစားထိုး

journal.window.backup.copy.management.rotate.confirm.body = မထွက်မီ နောက်မျက်နှာပြင်တွင် ကီးအသစ်ကို သိမ်းပြီး အတည်ပြုပါ။ ကီးအဟောင်းကို အစားထိုးပြီးပါက နောက်တစ်ကြိမ် အရန်သိမ်းခြင်း မပြီးမချင်း ထိုကီးနှစ်ခုလုံးဖြင့် ကွန်ပျူတာအသစ်တွင် သင့်ဂျာနယ်ကို ပြန်ယူ၍ မရပါ။ အရန်သိမ်းခြင်းကို ခဏရပ်ထားပါက အရန်မိတ္တူတစ်ခု ပြုလုပ်ရန် အရန်သိမ်းခြင်း ဆက်လုပ်ပါ။

journal.window.backup.copy.management.rotate.confirm.cancel = လက်ရှိကီး ဆက်သုံး

journal.window.backup.copy.management.rotate.confirm.title = ပြန်ရယူကီးကို အစားထိုးမည်လား။

journal.window.backup.copy.management.rotate.key.caption = ကီးကို အစားထိုးပြီးပါက ကီးအဟောင်းဖြင့် သင့်အရန်မိတ္တူကို ပြန်ယူ၍ မရတော့ပါ။ ဤနေရာတွင် ကီးအသစ် ဖန်တီးရန် ကီးအဟောင်း မလိုပါ။ သင့်အရန်မိတ္တူသည် မပျက်စီးဘဲ ရှိနေပြီး နောက်တစ်ကြိမ် အရန်သိမ်းရာတွင် အသစ်ထပ်တိုးသည်များကိုသာ ထည့်သွင်းသည်။ ယခင်သိုလှောင်ရာတွင် အရန်မိတ္တူတစ်ခု ချန်ထားခဲ့ပါက ထိုအချိန်က သုံးခဲ့သည့် ကီးကို ဆက်သိမ်းထားပါ။

journal.window.backup.copy.management.rotate.key.summary = ပြန်ရယူကီး အစားထိုး

journal.window.backup.copy.management.status.labels.backup.attempt.unknown = နောက်ဆုံး အရန်သိမ်းရန် ကြိုးစားမှုကို မသိရသေးပါ။

journal.window.backup.copy.management.status.labels.backup.history.note = ဤသည်မှာ ယခင်ရလဒ် ဖြစ်သည်။ လက်ရှိ သိုလှောင်ရာတွင် မည်သည့်အရာ သိမ်းထားကြောင်း သို့မဟုတ် စစ်ဆေးထားခြင်း ရှိမရှိကို အတည်မပြုနိုင်ပါ။

journal.window.backup.copy.management.status.labels.backup.history.unknown = နောက်ဆုံး အောင်မြင်ခဲ့သည့် အရန်သိမ်းမှုကို မသိရသေးပါ။

journal.window.backup.copy.management.status.labels.destination = အရန်မိတ္တူ သိမ်းထားရာ

journal.window.backup.copy.management.status.labels.disabled = ပိတ်ထားသည်

journal.window.backup.copy.management.status.labels.enabled = ဖွင့်ထားသည်

journal.window.backup.copy.management.status.labels.last.backup = နောက်ဆုံး အရန်သိမ်းရန် ကြိုးစားမှု

journal.window.backup.copy.management.status.labels.last.prune = နောက်ဆုံး ရှင်းလင်းမှု

journal.window.backup.copy.management.status.labels.last.successful.backup = နောက်ဆုံး အောင်မြင်ခဲ့သည့် အရန်သိမ်းမှု

journal.window.backup.copy.management.status.labels.last.verification = နောက်ဆုံး နမူနာရွေးစစ်မှု

journal.window.backup.copy.management.status.labels.not.available = မရနိုင်သေးပါ

journal.window.backup.copy.management.status.labels.not.yet = မရှိသေးပါ

journal.window.backup.copy.management.status.labels.retention = သိမ်းထားမည့် မိတ္တူ အရေအတွက်

journal.window.backup.copy.management.status.labels.setup = ပြန်ရယူကီး ပြင်ဆင်

journal.window.backup.copy.management.teardown.cancel.action = အရန်မိတ္တူ ဆက်သိမ်းထား

journal.window.backup.copy.management.teardown.confirm.action = အရန်မိတ္တူ ဖျက်

journal.window.backup.copy.management.teardown.confirm.prompt = အတည်ပြုရန် delete ဟု ရိုက်ပါ။

journal.window.backup.copy.management.teardown.gate.hosted.unavailable.lead = မူရင်းအဟောင်းများသည် ဤအရန်မိတ္တူတွင်သာ ရှိမရှိ သင့်ဂျာနယ်က မစစ်နိုင်ခဲ့ပါ။ မည်သည့်အရာကိုမျှ မဖျက်မီ ပြန်စစ်မည်ဖြစ်ပြီး ထိုနေရာတွင်သာ ရှိနေနိုင်သည့် မူရင်းတစ်ခုခု တွေ့လျှင် သို့မဟုတ် မစစ်နိုင်သေးလျှင် ရပ်မည်။ ထိုသို့ မဟုတ်ပါက ကုဒ်ဝှက်ထားသည့် အရန်မိတ္တူကို အပြီးဖျက်ပြီး အရန်သိမ်းမှု အသစ်များကို ရပ်မည်။ သင့်ဂျာနယ်ကို မထိပါ။ ဤနေရာတွင် ဤအရန်မိတ္တူကို ဖျက်ခြင်းကြောင့် ဝန်ဆောင်မှုစာမျက်နှာတွင် မည်သည့်အရာမျှ ပြောင်းလဲမည် မဟုတ်ပါ။

journal.window.backup.copy.management.teardown.gate.hosted.zero.lead = ကုဒ်ဝှက်ထားသည့် အရန်မိတ္တူကို အပြီးဖျက်ပြီး အသစ်ထပ်အရန်သိမ်းခြင်းကို ရပ်မည်။ ဂျာနယ်ကို မထိပါ။ ဤနေရာတွင် အရန်မိတ္တူဖျက်ခြင်းကြောင့် ဝန်ဆောင်မှုစာမျက်နှာတွင် တစ်စုံတစ်ရာ ပြောင်းလဲမည်မဟုတ်ပါ။

journal.window.backup.copy.management.teardown.gate.unavailable.lead = မူရင်းအဟောင်းများသည် ဤအရန်မိတ္တူတွင်သာ ရှိမရှိ သင့်ဂျာနယ်က မစစ်နိုင်ခဲ့ပါ။ မည်သည့်အရာမျှ မဖျက်မီ ပြန်စစ်မည်ဖြစ်ပြီး ထိုနေရာတွင်သာ ရှိနိုင်သည့် မူရင်းတစ်ခုခု တွေ့လျှင် သို့မဟုတ် မစစ်နိုင်သေးလျှင် ရပ်မည်။ ထိုသို့ မဟုတ်ပါက ကုဒ်ဝှက်ထားသည့် အရန်မိတ္တူကို ဖျက်ပြီး အရန်သိမ်းမှုအသစ်များ ရပ်မည်၊ သို့သော် ဗားရှင်းအဟောင်း သို့မဟုတ် သော့ခတ်ထားသည့် မိတ္တူများသည် ထိုနေရာတွင် မရှင်းမချင်း သိုလှောင်မှု ဝန်ဆောင်မှုပေးသူထံတွင် ကျန်နေနိုင်သည်။ သင့်ဂျာနယ်ကို မထိပါ။

journal.window.backup.copy.management.teardown.gate.zero.lead = ကုဒ်ဝှက်ထားသည့် အရန်မိတ္တူကို ဖျက်ပြီး အသစ်ထပ်အရန်သိမ်းခြင်းကို ရပ်မည်။ ဗားရှင်းအဟောင်း သို့မဟုတ် သော့ခတ်ထားသည့် မိတ္တူများသည် သိုလှောင်မှုဝန်ဆောင်မှုတွင် ရှင်းမချင်း ကျန်နေနိုင်သည်။ ဂျာနယ်ကို မထိပါ။

journal.window.backup.copy.management.teardown.hosted.done = အရန်သိမ်းခြင်းကို ပိတ်ပြီး အရန်မိတ္တူကို ဖျက်ထားသည်။ ကုဒ်ဝှက်ထားသည့် အရန်မိတ္တူကို ဝန်ဆောင်မှုစာမျက်နှာတွင် စီမံပါ။

journal.window.backup.copy.management.teardown.restore.first.action = မူရင်းအဟောင်းများ ဦးစွာ ပြန်ယူ

journal.window.backup.copy.offload.action.error = မီဒီယာ ရွှေ့သိမ်းမှု ထိုလုပ်ဆောင်ချက်ကို မပြီးမြောက်နိုင်ခဲ့ပါ။ ထပ်စမ်းပါ။ ထပ်မံ ဖြစ်ပွားပါက အကူအညီ ရယူပါ။

journal.window.backup.copy.offload.actions.check.preparation = ပြင်ဆင်မှု စစ်

journal.window.backup.copy.offload.actions.disable = မီဒီယာ ရွှေ့သိမ်းခြင်း ပိတ်

journal.window.backup.copy.offload.actions.enable = မီဒီယာ ရွှေ့သိမ်းခြင်း ဖွင့်

journal.window.backup.copy.offload.actions.prepare = မိတ္တူများ ပြင်ဆင်

journal.window.backup.copy.offload.actions.restore.day = ဤရက်စာ ပြန်ယူ

journal.window.backup.copy.offload.actions.review.originals = မူရင်းများ စစ်ဆေး

journal.window.backup.copy.offload.actions.save = ကန့်သတ်ချက်များ သိမ်း

journal.window.backup.copy.offload.backup.only.label = အရန်မိတ္တူတွင်သာ သိမ်းထားသည်

journal.window.backup.copy.offload.disable.note = ဖယ်ရှားနိုင်သည့် မူရင်းအဟောင်းများကို စာရင်းမပြတော့ပါ။ အရန်မိတ္တူထဲ ရှိပြီးသား မူရင်းအဟောင်းများသည် ရှိနေသည့်နေရာတွင် ဆက်ရှိသည်။

journal.window.backup.copy.offload.enable.hint = အရန်မိတ္တူ နမူနာရွေးစစ်မှု အောင်မြင်ပြီးလျှင် သင့်ဂျာနယ်၏ ကွန်ပျူတာမှ မီဒီယာအဟောင်း မည်မျှ ရွှေ့ထုတ်နိုင်မည်ကို ရွေးပါ။

journal.window.backup.copy.offload.help.budget.gb = အရန်သိမ်းထားသည့် မူရင်းအဟောင်းများကို ဖယ်ရှားရန် စာရင်းမတင်မီ မူရင်းမီဒီယာ (အသံ၊ ဗီဒီယိုနှင့် မျက်နှာပြင်ပုံကွက်များ) အတွက် သင့်ဂျာနယ်၏ ကွန်ပျူတာပေါ်ရှိ အများဆုံး နေရာပမာဏ။

journal.window.backup.copy.offload.help.floor.gb = သင့်ဂျာနယ်၏ ဒရိုက်ဗ်တွင် ချန်ထားမည့် အနည်းဆုံး နေရာလွတ်။

journal.window.backup.copy.offload.invalid.limits = ကန့်သတ်ချက်တိုင်းတွင် သုညထက်ကြီးသည့် ကိန်းထည့်ပြီး ပြန်သိမ်းပါ။

journal.window.backup.copy.offload.labels.budget.gb = မူရင်းမီဒီယာအတွက် နေရာကန့်သတ်ချက်

journal.window.backup.copy.offload.labels.budget.short = နေရာကန့်သတ်ချက်

journal.window.backup.copy.offload.labels.days = ရွှေ့သိမ်းပြီး ရက်များ

journal.window.backup.copy.offload.labels.device.free = နေရာလွတ်

journal.window.backup.copy.offload.labels.device.total = စုစုပေါင်း နေရာ

journal.window.backup.copy.offload.labels.floor.gb = အနည်းဆုံး ချန်မည့်နေရာလွတ်

journal.window.backup.copy.offload.labels.floor.short = အနည်းဆုံးပမာဏ

journal.window.backup.copy.offload.labels.known = ယခုအထိ ရေတွက်ပြီး

journal.window.backup.copy.offload.labels.last.completed = နောက်ဆုံး ပြီးစီးမှု

journal.window.backup.copy.offload.labels.last.offload = နောက်ဆုံး ရွှေ့သိမ်းမှု

journal.window.backup.copy.offload.labels.last.restore = နောက်ဆုံး ပြန်ယူမှု

journal.window.backup.copy.offload.labels.last.verify = နောက်ဆုံး နမူနာရွေးစစ်မှု

journal.window.backup.copy.offload.labels.raw.media = သင့်ဂျာနယ်၏ ကွန်ပျူတာရှိ မူရင်း မီဒီယာဖိုင်များ

journal.window.backup.copy.offload.labels.under.one.mb = 1 { $slot1 } အောက်

journal.window.backup.copy.offload.labels.under.one.mib = 1 { $slot1 } အောက်

journal.window.backup.copy.offload.messages.degraded = အရန်မိတ္တူထဲရှိ အချက်အလက်စာရင်းကို အပြည့်အစုံ မဖတ်နိုင်ပါ။ ဤရက်များတွင် ပြထားသည်ထက် ပိုများနိုင်သည်။

journal.window.backup.copy.offload.messages.empty.days = မီဒီယာ ရွှေ့မသိမ်းရသေးပါ။

journal.window.backup.copy.offload.messages.incomplete = မီဒီယာ စုစုပေါင်းပမာဏအချို့ မရနိုင်ပါ။

journal.window.backup.copy.offload.messages.saved = သိမ်းပြီး

journal.window.backup.copy.offload.not.ready = မီဒီယာ မရွှေ့သိမ်းမီ ကုဒ်ဝှက်ထားသည့် အရန်မိတ္တူကို ဖွင့်ပြီး ပြန်ရယူကီး အတည်ပြုပါ။

journal.window.backup.copy.offload.paused.enable.note = မီဒီယာ ရွှေ့သိမ်းခြင်း ဖွင့်ရန် အရန်သိမ်းခြင်း ဆက်လုပ်ပါ။

journal.window.backup.copy.offload.paused.note = အရန်သိမ်းခြင်းနှင့်အတူ မီဒီယာ ရွှေ့သိမ်းခြင်းပါ ခေတ္တရပ်ထားသည်။ ဆက်လုပ်သည်အထိ သင့်ဂျာနယ်၏ ကွန်ပျူတာမှ မီဒီယာ မရွှေ့ပါ။

journal.window.backup.copy.offload.preparation.checking = ပြင်ဆင်မှုကို စစ်နေသည်…

journal.window.backup.copy.offload.preparation.failed = ပြင်ဆင်မှုကို စစ်ဆေးရန်လိုသည်။ နောက်ဆုံး ရွှေ့သိမ်းမှုရလဒ်ကို ကြည့်ပါ။

journal.window.backup.copy.offload.preparation.finished = နောက်ဆုံး ရွှေ့သိမ်းမှုရလဒ်နှင့် အကြံပြုထားသည့် မူရင်းများကို ကြည့်ပါ။

journal.window.backup.copy.offload.preparation.pending = နောက်ဆုံးရလဒ် မရနိုင်သေးပါ။ ပြန်စစ်ပါ။

journal.window.backup.copy.offload.preparation.unavailable = ပြင်ဆင်မှုကို ယခု အတည်မပြုနိုင်ပါ။ နောက်တစ်ခု မစမီ ပြန်စစ်ပါ။

journal.window.backup.copy.offload.prepare.hint = ပြန်စစ်ရန် ကုဒ်ဝှက် မိတ္တူများကို ပြင်ဆင်ပါ။ ဖယ်ရှားမည့် မူရင်းများကို မူရင်းများ မြင်ကွင်းတွင် ရွေးပါ။

journal.window.backup.copy.offload.reason.unavailable = အကြောင်းရင်းကို ဤနေရာတွင် မကြည့်နိုင်ပါ။

journal.window.backup.copy.offload.restore.reason.labels.archive.unbound = ဖိုင်အချို့ မည်သည့် အရန်မိတ္တူတွင် ရှိသည်ကို သင့်ဂျာနယ် မသိနိုင်သဖြင့် ထိုဖိုင်များကို ပြန်မယူခဲ့ပါ။

journal.window.backup.copy.offload.restore.reason.labels.auth.failed = သင့်ဂျာနယ် သုံးသည့် ကီးက သင့်အရန်မိတ္တူကို ဖွင့်၍ မရပါ။

journal.window.backup.copy.offload.restore.reason.labels.backup.not.ready = သင့်အရန်မိတ္တူကို စီစဉ်သတ်မှတ်မထားသဖြင့် ၎င်းမှ ဘာမှ ပြန်ယူ၍ မရပါ။

journal.window.backup.copy.offload.restore.reason.labels.failed = မီဒီယာ ပြန်ယူမှု မပြီးမီ ရပ်သွားသည်။

journal.window.backup.copy.offload.restore.reason.labels.insufficient.free.space = မီဒီယာ ပြန်ယူမီ သင့်ဂျာနယ်၏ ကွန်ပျူတာတွင် နေရာလွတ် ပိုလိုအပ်သည်။

journal.window.backup.copy.offload.restore.reason.labels.ledger.degraded = သင့်အရန်မိတ္တူထဲတွင် ဘာရှိကြောင်း မှတ်တမ်းအချို့ကို ဖတ်၍ မရသဖြင့် မည်သည့်အရာကို ပြန်ယူရမည်ကို သင့်ဂျာနယ် မသိနိုင်ပါ။

journal.window.backup.copy.offload.restore.reason.labels.legacy.read.failed = ဂျာနယ်ဗားရှင်းအဟောင်းက ရွှေ့သိမ်းခဲ့သည့် မီဒီယာ၏ အရန်မိတ္တူကို မဖတ်နိုင်၍ ပြန်မယူခဲ့ပါ။

journal.window.backup.copy.offload.restore.reason.labels.legacy.review.held = ဂျာနယ်ဗားရှင်းအဟောင်းက ရွှေ့သိမ်းခဲ့သည့် မီဒီယာကို အရန်မိတ္တူနှင့် မတိုက်စစ်နိုင်၍ ပြန်မယူခဲ့ပါ။

journal.window.backup.copy.offload.restore.reason.labels.legacy.verification.failed = ဂျာနယ်ဗားရှင်းအဟောင်းက ရွှေ့သိမ်းခဲ့သည့် မီဒီယာ၏ အရန်မိတ္တူက ၎င်း၏မှတ်တမ်းနှင့် မကိုက်၍ ပြန်မယူခဲ့ပါ။

journal.window.backup.copy.offload.restore.reason.labels.locked = သင့်ဂျာနယ် သို့မဟုတ် သင့်အရန်မိတ္တူ အလုပ်များနေသဖြင့် မီဒီယာ ပြန်ယူမှု ရပ်သွားသည်။ မိနစ်အနည်းငယ်အကြာတွင် ထပ်စမ်းပါ။ ထပ်မံ ဖြစ်ပွားပါက အကူအညီ ရယူပါ။

journal.window.backup.copy.offload.restore.reason.labels.missing.file.after.restore = မီဒီယာ ပြန်ယူမှု ပြီးသော်လည်း ဖိုင်တစ်ဖိုင် လိုနေသေးသည်။

journal.window.backup.copy.offload.restore.reason.labels.nothing.to.restore = ထိုရက်အတွက် ပြန်ယူရန် ဘာမှမရှိပါ။

journal.window.backup.copy.offload.restore.reason.labels.repo.missing = သင့်ဂျာနယ်သည် သတ်မှတ်ထားသည့် သိုလှောင်ရာတွင် သင့်အရန်မိတ္တူကို ရှာမတွေ့ပါ။

journal.window.backup.copy.offload.restore.reason.labels.restore.conflict = ဤမီဒီယာအချို့ ထားရမည့်နေရာတွင် အခြားဖိုင်ရှိနေသည်။ ရှိပြီးသားဖိုင်ကို ဆက်သိမ်းထားပြီး အရန်မိတ္တူမှ ပြန်မယူခဲ့ပါ။

journal.window.backup.copy.offload.restore.reason.labels.restore.held = သင့်ဂျာနယ်သည် မီဒီယာ ပြန်ယူမှုကို ဆက်လုပ်၍ မရပါ။

journal.window.backup.copy.offload.restore.reason.labels.restore.not.published = မီဒီယာအချို့ကို ဂျာနယ်ထဲ ပြန်မထည့်နိုင်ခဲ့ပါ။ ၎င်းတို့နေရာတွင် ဘာမှ မထည့်ထားပါ။ နောက်မှ ထပ်စမ်းပါ။

journal.window.backup.copy.offload.restore.reason.labels.segment.missing = ဖိုင်အချို့ သက်ဆိုင်သည့် အသံနှင့် မျက်နှာပြင် ဖိုင်သည် သင့်ဂျာနယ်တွင် မရှိတော့သဖြင့် ထိုဖိုင်များကို ပြန်မယူခဲ့ပါ။

journal.window.backup.copy.offload.restore.reason.labels.timeout = သင့်အရန်မိတ္တူ တုံ့ပြန်ချိန် ကြာလွန်းသဖြင့် မီဒီယာ ပြန်ယူမှု ရပ်သွားသည်။

journal.window.backup.copy.offload.restore.reason.labels.verification.failed = ပြန်ယူသည့် မီဒီယာသည် အရန်မိတ္တူ၏ စစ်ဆေးတန်ဖိုးနှင့် မကိုက်ပါ။

journal.window.backup.copy.offload.restore.report.dispositions.already.present = သင့်ဂျာနယ်တွင် ရှိပြီးသား

journal.window.backup.copy.offload.restore.report.dispositions.conflict = ရှိပြီးသား ဖိုင်ကို ဆက်သိမ်းထားသည်

journal.window.backup.copy.offload.restore.report.dispositions.published = ပြန်ယူပြီး

journal.window.backup.copy.offload.restore.report.dispositions.unattempted = မစမ်းရသေးပါ

journal.window.backup.copy.offload.restore.report.dispositions.unverified = ရလဒ် အတည်မပြုရသေးပါ

journal.window.backup.copy.offload.restore.report.files = ဖိုင်အလိုက် ရလဒ်

journal.window.backup.copy.offload.restore.report.held = စစ်ဆေးရန် လိုနေသေးသည်

journal.window.backup.copy.offload.result.labels.error = မအောင်မြင်

journal.window.backup.copy.offload.result.labels.ok = ပြီးပြီ

journal.window.backup.copy.offload.result.labels.partial = တစ်စိတ်တစ်ပိုင်း ပြီးပြီ

journal.window.backup.copy.offload.result.labels.skipped = မလုပ်ဆောင်ခဲ့ပါ

journal.window.backup.copy.offload.result.labels.stalled = မပြီးနိုင်ခဲ့ပါ

journal.window.backup.copy.offload.result.labels.unknown = ရလဒ် မရနိုင်ပါ

journal.window.backup.copy.offload.stakes = ထို့နောက် ရက်ဟောင်းများ၏ မိတ္တူကို အရန်မိတ္တူတွင်သာ သိမ်းထားမည်။ ပြန်ရယူကီးပျောက်လျှင် { $slot1 } အပါအဝင် မည်သူမျှ ပြန်မယူပေးနိုင်ပါ။

journal.window.backup.copy.offload.stakes.v2 = မီဒီယာ ရွှေ့သိမ်းမှုသည် မူရင်းအဟောင်းများကို မူရင်းများ မြင်ကွင်းတွင် စာရင်းပြသည်။ ထိုနေရာတွင် အတည်ပြုသည်အထိ သင့်ဂျာနယ်၏ ကွန်ပျူတာမှ မည်သည့်အရာမျှ မဖယ်ရှားပါ။ ထို့နောက် ကုဒ်ဝှက်ထားသည့် အရန်မိတ္တူတွင်သာ တစ်ခုတည်းသော မိတ္တူ ရှိပြီး သင့်ပြန်ရယူကီးဖြင့်သာ ဖွင့်နိုင်သည်။

journal.window.backup.copy.offload.stall.reason.labels.archive.failed = မီဒီယာ ရွှေ့သိမ်းမှုသည် မူရင်းအဟောင်းများကို သင့်အရန်မိတ္တူထဲသို့ မထည့်နိုင်ခဲ့ပါ။

journal.window.backup.copy.offload.stall.reason.labels.backup.failing = မီဒီယာ မရွှေ့သိမ်းမီ မကြာသေးမီက အောင်မြင်စွာ ကုဒ်ဝှက် အရန်သိမ်းထားရန် လိုသည်။

journal.window.backup.copy.offload.stall.reason.labels.backup.not.ready = မီဒီယာ မရွှေ့သိမ်းမီ ကုဒ်ဝှက် အရန်သိမ်းခြင်းကို အပြီးပြင်ဆင်ရန် လိုသည်။

journal.window.backup.copy.offload.stall.reason.labels.confirm.failed = မီဒီယာ ရွှေ့သိမ်းမှုသည် သင့်အရန်မိတ္တူထဲတွင် ဘာရှိကြောင်း အတည်မပြုနိုင်ခဲ့ပါ။

journal.window.backup.copy.offload.stall.reason.labels.confirm.tool.failed = မီဒီယာ ရွှေ့သိမ်းမှုသည် သင့်အရန်မိတ္တူကို ဖတ်၍ မရခဲ့ပါ။

journal.window.backup.copy.offload.stall.reason.labels.locked = မီဒီယာ ရွှေ့သိမ်းမှုက အရန်မိတ္တူ ထိန်းသိမ်းမှု ပြီးရန် စောင့်နေသည်။

journal.window.backup.copy.offload.stall.reason.labels.unexpected.error = မမျှော်လင့်ထားသည့် အကြောင်းတစ်ခုကြောင့် မီဒီယာ ရွှေ့သိမ်းမှု ရပ်သွားသည်။

journal.window.backup.copy.offload.stall.reason.labels.verification.failed = နောက်ဆုံး အရန်မိတ္တူ နမူနာရွေးစစ်မှု မအောင်မြင်ပါ။ အောင်မြင်မှ မီဒီယာ ရွှေ့သိမ်းမည်။

journal.window.backup.copy.offload.stall.reason.labels.verification.missing = မီဒီယာ ရွှေ့သိမ်းမှု မစတင်မီ အရန်မိတ္တူ နမူနာရွေးစစ်မှု အောင်မြင်ရန် လိုအပ်သည်။

journal.window.backup.copy.offload.stall.reason.labels.verification.overdue = အရန်မိတ္တူ နမူနာရွေးစစ်မှု အချိန်ကျော်နေသည်။ မီဒီယာ ရွှေ့သိမ်းမှုသည် နမူနာရွေးစစ်မှု အသစ်ကို စောင့်မည်။

journal.window.backup.copy.offload.stalled.lead = ရွှေ့သိမ်းမှု မပြီးနိုင်ခဲ့ပါ။

journal.window.backup.copy.offload.title = မီဒီယာ ရွှေ့သိမ်းမှု

journal.window.backup.copy.offload.unavailable.lead = ရွှေ့သိမ်းမှု အခြေအနေကို ယခု မဖတ်နိုင်ပါ။

journal.window.backup.copy.offload.unsupported = ဤဂျာနယ်အတွက် မီဒီယာ ရွှေ့သိမ်းမှု မရနိုင်ပါ။

journal.window.backup.copy.offload.verification.integrity.failed = အရန်မိတ္တူ၏ ပြည့်စုံမှန်ကန်မှု စစ်ဆေးချက် မအောင်မြင်ပါ။ မိတ္တူ ပျက်စီးနေနိုင်သည်။

journal.window.backup.copy.operation.reason.labels.auth.failed = ထိုပြန်ရယူကီးဖြင့် အရန်မိတ္တူ ဖွင့်မရပါ။ ကီးကို ဦးစွာ စစ်ပြီးမှ သိုလှောင်ရာ အသေးစိတ်ကို စစ်ပါ။

journal.window.backup.copy.operation.reason.labels.backup.busy = အခြား အရန်သိမ်းလုပ်ငန်း လုပ်နေပြီးဖြစ်သည်။ ခဏနေ ထပ်စမ်းပါ။

journal.window.backup.copy.operation.reason.labels.backup.not.confirmed = အရန်သိမ်းခြင်း မဖွင့်မီ ပြန်ရယူကီးကို အတည်ပြုပါ။

journal.window.backup.copy.operation.reason.labels.backup.only.held = မီဒီယာအချို့ကို အရန်မိတ္တူတွင်သာ သိမ်းထား၍ အရန်မိတ္တူကို မပြောင်းခဲ့ပါ။ အကုန်ပြန်ယူပြီးမှ ထပ်စမ်းပါ။

journal.window.backup.copy.operation.reason.labels.backup.only.unplaced = သင့်အရန်မိတ္တူတွင်သာ ရှိသည့် မီဒီယာအဟောင်းအချို့ကို သင့်ဂျာနယ်ရှိ အသံနှင့် မျက်နှာပြင် ဖိုင်နှင့် ကိုက်ညီအောင် တွဲ၍ မရသဖြင့် ပြန်ယူမရပါ။ အရန်မိတ္တူကို မပြောင်းလဲခဲ့ပါ။ သင့်ဂျာနယ်ကို ရွှေ့ထား သို့မဟုတ် မိတ္တူကူးထားပါက ပျောက်နေသည့် ရက်များကို ပြန်ထည့်ပြီး ထပ်စမ်းပါ။

journal.window.backup.copy.operation.reason.labels.backup.operation.failed = ထိုလုပ်ဆောင်ချက် မပြီးမြောက်နိုင်ခဲ့ပါ။ ထပ်စမ်းပါ။ ထပ်မံ ဖြစ်ပွားပါက အကူအညီ ရယူပါ။

journal.window.backup.copy.operation.reason.labels.backup.paused = အရန်သိမ်းခြင်း ခေတ္တရပ်ထားသည်။ ဆက်လုပ်ပြီး ထပ်စမ်းပါ။

journal.window.backup.copy.operation.reason.labels.backup.unavailable = အရန်သိမ်းဝန်ဆောင်မှုကို ချိတ်ဆက်မရပါ။ စတင်ပြီး ထပ်စမ်းပါ။

journal.window.backup.copy.operation.reason.labels.body.rebuild.failed = ဂျာနယ်ကို ပြန်ယူပြီးသော်လည်း ခန္ဓာကိုယ်ဆိုင်ရာ မှတ်တမ်းကို ထိုဂျာနယ်မှ ပြန်မတည်ဆောက်နိုင်ပါ။ ပြန်ယူမှုကို အပြီးမသတ်ခဲ့ပါ။

journal.window.backup.copy.operation.reason.labels.broker.error = ကုဒ်ဝှက် အရန်သိမ်းစနစ်က သုံးနိုင်သည့် ဆက်တင်များ မပြန်ပေးပါ။ ခဏနေ ထပ်စမ်းပါ။

journal.window.backup.copy.operation.reason.labels.broker.unreachable = ကုဒ်ဝှက် အရန်သိမ်းစနစ်ကို ချိတ်ဆက်မရပါ။ ချိတ်ဆက်မှုကို စစ်ပြီး ထပ်စမ်းပါ။

journal.window.backup.copy.operation.reason.labels.cleanup.pending = အရန်သိမ်းလုပ်ငန်း ရပ်သွားကြောင်း အတည်မပြုနိုင်ပါ။ အခြား အရန်သိမ်းလုပ်ဆောင်ချက်များ စောင့်နေသည်။

journal.window.backup.copy.operation.reason.labels.destination.unsupported = သင့်အရန်မိတ္တူ ဆက်တင်များ မပြည့်စုံသဖြင့် သင့်ဂျာနယ် မချိတ်ဆက်နိုင်ဘဲ အရန်မိတ္တူကို မပြောင်းလဲခဲ့ပါ။ ဤကိစ္စအတွက် အကူအညီ ရယူပါ။

journal.window.backup.copy.operation.reason.labels.expired = အတည်ပြုမှု အချိန်ကြာလွန်းသည်။ ထပ်စမ်းပါ။

journal.window.backup.copy.operation.reason.labels.failed = ထိုလုပ်ဆောင်ချက် မပြီးမြောက်နိုင်ခဲ့ပါ။ ထပ်စမ်းပါ။ ထပ်မံ ဖြစ်ပွားပါက အကူအညီ ရယူပါ။

journal.window.backup.copy.operation.reason.labels.hosted.entitlement.inactive = ဝန်ဆောင်မှုစာမျက်နှာတွင် ကုဒ်ဝှက်ထားသည့် အရန်မိတ္တူကို ဖွင့်ပြီး ထပ်စမ်းပါ။

journal.window.backup.copy.operation.reason.labels.incomplete = အရန်သိမ်းလုပ်ဆောင်ချက် မပြီးခဲ့ပါ။ ထပ်စမ်းနိုင်သည်။

journal.window.backup.copy.operation.reason.labels.integrity.failed = သင့်ဂျာနယ်ကို ပြန်ယူပြီးသော်လည်း အရန်မိတ္တူသည် အချက်အလက် မှန်ကန်ပြည့်စုံမှု စစ်ဆေးချက် မအောင်မြင်သဖြင့် ပျက်စီးနေနိုင်သည်။

journal.window.backup.copy.operation.reason.labels.integrity.unverified = သင့်ဂျာနယ်ကို ပြန်ယူပြီးသော်လည်း နောက်ဆက်တွဲ စစ်ဆေးမှုက အရန်မိတ္တူ ပျက်စီးမှု မရှိကြောင်း အတည်မပြုနိုင်ပါ။

journal.window.backup.copy.operation.reason.labels.invalid.config.value = သုည သို့မဟုတ် အပေါင်းကိန်းပြည့်များ ထည့်ပြီး ပြန်သိမ်းပါ။

journal.window.backup.copy.operation.reason.labels.invalid.key = ထိုပြန်ရယူကီးဖြင့် အရန်မိတ္တူ ဖွင့်မရပါ။ သိမ်းထားသည့် မိတ္တူထဲမှ ကီးကို ပြန်ထည့်ပါ။

journal.window.backup.copy.operation.reason.labels.invalid.operation.for.state = အရန်သိမ်းစနစ် ပြင်ဆင်နေသည့် အဆင့်ကို ပြီးအောင်လုပ်ပြီး ထပ်စမ်းပါ။

journal.window.backup.copy.operation.reason.labels.invalid.request.value = သိုလှောင်ရာ အသေးစိတ်ကို စစ်ပြီး ထပ်စမ်းပါ။

journal.window.backup.copy.operation.reason.labels.locked = သိုလှောင်ရာကို သုံးနေသည်။ ခဏနေ ထပ်စမ်းပါ။

journal.window.backup.copy.operation.reason.labels.malformed = တုံ့ပြန်ချက်ကို ဖတ်မရပါ။ ဂျာနယ်ကို အပ်ဒိတ်လုပ်ပြီး ထပ်စမ်းပါ။

journal.window.backup.copy.operation.reason.labels.missing.required.field = လိုအပ်သည့် အကွက်များကို ဖြည့်ပြီး ထပ်စမ်းပါ။

journal.window.backup.copy.operation.reason.labels.network.error = ဝန်ဆောင်မှုစာမျက်နှာကို ချိတ်ဆက်မရပါ။ ချိတ်ဆက်မှုကို စစ်ပြီး ထပ်စမ်းပါ။

journal.window.backup.copy.operation.reason.labels.offload.record.unavailable = အရန်မိတ္တူသို့ ရွှေ့သိမ်းခဲ့သည့် မီဒီယာမှတ်တမ်းကို မတွေ့ပါ သို့မဟုတ် ဖတ်မရပါ။ အရန်မိတ္တူကို မပြောင်းခဲ့ပါ။ ဂျာနယ်ကို ရွှေ့ခဲ့လျှင် သို့မဟုတ် မိတ္တူကူးခဲ့လျှင် ၎င်း၏ health ဖိုင်တွဲကို ပြန်ထည့်ပြီး ထပ်စမ်းပါ။

journal.window.backup.copy.operation.reason.labels.recovery.key.mismatch = ပြန်ရယူကီးနှင့် မကိုက်ပါ။ သိမ်းထားသည့် မိတ္တူထဲမှ ကီးကို ပြန်ထည့်ပါ။

journal.window.backup.copy.operation.reason.labels.repo.missing = ထိုနေရာတွင် အရန်မိတ္တူ သိုလှောင်ရာကို မတွေ့ပါ။

journal.window.backup.copy.operation.reason.labels.repository.unsupported = သိုလှောင်ရာသည် ရွေးထားသည့် အရန်သိမ်းရာ အမျိုးအစားအလိုက် { $slot1 } သို့မဟုတ် { $slot2 } ဖြင့် စရမည် (ဥပမာ { $slot3 } သို့မဟုတ် { $slot4 })။

journal.window.backup.copy.operation.reason.labels.restore.prepare.expired = အတည်ပြုမှု အချိန်ကြာလွန်းသည်။ ထပ်စမ်းပါ။

journal.window.backup.copy.operation.reason.labels.snapshot.catalog.invalid = အရန်မိတ္တူ စာရင်းကို မဖတ်နိုင်ပါ၊ သို့မဟုတ် ထိုအရန်မိတ္တူသည် စာရင်းထဲတွင် မရှိတော့ပါ။ ထပ်စမ်းပါ။

journal.window.backup.copy.operation.reason.labels.snapshot.selection.ambiguous = ကိုက်ညီသည့် အရန်မိတ္တူ တစ်ခုထက်ပိုနေသဖြင့် မည်သည့်အရာမျှ ပြန်မယူခဲ့ပါ။ ထပ်စမ်းပါ။

journal.window.backup.copy.operation.reason.labels.storage.unreached = အရန်မိတ္တူ ပိတ်ခြင်းနှင့် ဖျက်ခြင်း ရပ်သွားပြီး ယခုအကြိမ်တွင် မည်သည့်အရာမျှ မဖျက်ခဲ့ပါ။ ထပ်စမ်းပါ။ ဆက်လက် ရပ်နေပါက ချိတ်ဆက်မှုနှင့် အရန်မိတ္တူ သိုလှောင်ရာကို စစ်ဆေးပါ။

journal.window.backup.copy.operation.reason.labels.teardown.tool.unavailable = သင့်ဂျာနယ်နှင့် ပါလာသည့် အရန်သိမ်းပရိုဂရမ်ကို သုံး၍ မရသဖြင့် အရန်မိတ္တူကို မပြောင်းလဲခဲ့ပါ။ သင့်ဂျာနယ်၏ ကွန်ပျူတာကို ပြန်စတင်ပြီး ထပ်စမ်းပါ။ မပြေလည်ပါက သင့်ဂျာနယ်ကို ပြန်ထည့်သွင်းပါ။

journal.window.backup.copy.operation.reason.labels.timeout = သိုလှောင်ရာက အချိန်မီ မတုံ့ပြန်ပါ။ ခဏနေ ထပ်စမ်းပါ။

journal.window.backup.copy.phase.labels.cleanup.pending = အရန်သိမ်းမှု စစ်ဆေးရန်လိုသည်

journal.window.backup.copy.phase.labels.degraded = ပြန်ယူပြီး၊ စစ်ဆေးအတည်မပြုရသေးပါ

journal.window.backup.copy.phase.labels.done = ပြီးပြီ

journal.window.backup.copy.phase.labels.empty = မပြင်ဆင်ရသေးပါ

journal.window.backup.copy.phase.labels.error = မပြီးနိုင်ခဲ့ပါ

journal.window.backup.copy.phase.labels.loading = ဖွင့်နေသည်…

journal.window.backup.copy.phase.labels.refused = ပြန်ယူ၍ မရခဲ့ပါ

journal.window.backup.copy.phase.labels.restoring = ဂျာနယ် ပြန်ယူနေသည်…

journal.window.backup.copy.phase.labels.rotating = ပြန်ရယူကီးအသစ် ဖန်တီးနေသည်…

journal.window.backup.copy.phase.labels.setting.up = အရန်သိမ်းရန် ပြင်ဆင်နေသည်…

journal.window.backup.copy.phase.labels.tearing.down = ဦးစွာ စစ်ဆေးနေသည်၊ ထို့နောက် ပိတ်မည်…

journal.window.backup.copy.restore.expectation = ပမာဏများလျှင် ပြန်ယူရန် အချိန်ကြာနိုင်သည်။ ပြန်ယူနေစဉ် ဤစာမျက်နှာကို ဖွင့်ထားနိုင်သည်။

journal.window.backup.copy.restore.hosted.byo.desc = ကိုယ်ပိုင်သိုလှောင်ရာကို ပေးထားသည့် အထောက်အထားများဖြင့် ချိတ်ဆက်သည်။

journal.window.backup.copy.restore.hosted.choose.lane = ပြန်ယူမည့် ကုဒ်ဝှက်ထားသည့် မိတ္တူသည် မည်သည့်နေရာတွင် ရှိသနည်း။

journal.window.backup.copy.restore.hosted.errors.auth.failed = ထိုပြန်ရယူကီးဖြင့် အရန်မိတ္တူ ဖွင့်မရပါ။ ကီးကို စစ်ပြီး ထပ်ဝင်ပါ။

journal.window.backup.copy.restore.hosted.errors.cancelled = ပြန်ယူခြင်းကို ပယ်ဖျက်ခဲ့သည်။ ထပ်စမ်းနိုင်သည်။

journal.window.backup.copy.restore.hosted.key.label = ပြန်ရယူကီး

journal.window.backup.copy.restore.hosted.key.reassurance = ဤဂျာနယ်က ကီးကို သုံးပြီး { $slot1 } သို့ လုံးဝ မပို့ပါ။

journal.window.backup.copy.restore.hosted.operated.desc = ဝန်ဆောင်မှုစာမျက်နှာမှတစ်ဆင့် { $slot1 } လည်ပတ်ပေးသည့် သိုလှောင်ရာသို့ ချိတ်ဆက်သည်။

journal.window.backup.copy.restore.hosted.popup.preflight.failed = ဝင်ရောက်ရန် ဝင်းဒိုး မပွင့်ပါ။ ဘရောက်ဇာက ပိတ်ဆို့ထားခြင်း ရှိမရှိ စစ်ပြီး ထပ်စမ်းပါ။

journal.window.backup.copy.restore.hosted.primary = ပြန်ယူရန် ဝင် →

journal.window.backup.copy.restore.hosted.state.b = ဝန်ဆောင်မှုစာမျက်နှာတွင် ပြန်ယူရန် အတည်ပြုမည့်အချိန်ကို စောင့်နေသည်…

journal.window.backup.copy.restore.hosted.state.b.refused.hosted.backup.expired = ကုဒ်ဝှက် အရန်သိမ်းခြင်း ရပ်ပြီး ရက် 30 ပြည့်ချိန်တွင် ထိုမိတ္တူကို { $slot1 } က ဖျက်ခဲ့သည်။

journal.window.backup.copy.restore.hosted.state.b.refused.no.hosted.backup = သုံးထားသည့် ဝင်ရောက်ရန် မှတ်ပုံတင်ထားမှုအတွက် ကုဒ်ဝှက်မိတ္တူကို { $slot1 } က သိမ်းမထားပါ။

journal.window.backup.copy.restore.hosted.status.retryable = ပြဿနာတစ်ခု ဖြစ်သွားသည်။ ထပ်စမ်းနိုင်သည်။

journal.window.backup.copy.service.name = ကုဒ်ဝှက်ထားသည့် အရန်မိတ္တူ

journal.window.backup.copy.status.last.backup.never.run = သင့်ဂျာနယ်၏ ကွန်ပျူတာတွင် ပြီးမြောက်ထားသည့် အရန်သိမ်းမှု မှတ်တမ်း မရှိပါ

journal.window.backup.detail.bin.directory = လက်ရှိ ပရိုဂရမ်ဖိုင်သည် { $bin_directory } ဖိုင်လမ်းညွှန်ထဲတွင် မရှိပါ

journal.window.backup.detail.bin.parent = လက်ရှိ ပရိုဂရမ်ဖိုင်တွင် အပေါ်ဆင့် ဖိုင်လမ်းညွှန် မရှိပါ

journal.window.backup.detail.package.root = ပက်ကေ့ချ်၏ အမြစ်ဖိုင်လမ်းညွှန်ကို မတွေ့ပါ

journal.window.backup.detail.path.line.break = ဂျာနယ် လမ်းကြောင်းထဲတွင် စာကြောင်းခွဲသင်္ကေတ ပါနေသည်

journal.window.backup.erasure.paused.count = { $things_quantity ->
    *[other] အပြီးဖျက်ပြီးသည့် အရာ { $things } ခုကို အရန်မိတ္တူများမှ ဖယ်ရှားရန် အရန်သိမ်းခြင်း ဆက်လုပ်သည်အထိ စောင့်နေသည်။
}

journal.window.backup.erasure.running.count = { $things_quantity ->
    *[other] အပြီးဖျက်ပြီးသည့် အရာ { $things } ခုကို အရန်မိတ္တူများမှ ဖယ်ရှားနေသည်…
}

journal.window.backup.link.label.backup.details.in.health = စနစ်ကျန်းမာရေးတွင် အရန်သိမ်းမှု အသေးစိတ် →

journal.window.backup.link.label.backup.details.in.status = အခြေအနေတွင် အရန်သိမ်းမှု အသေးစိတ် →

journal.window.backup.link.label.open.export = ထုတ်ယူရာ စာမျက်နှာ ဖွင့်

journal.window.backup.notice.failure.auth.failed = ဂျာနယ်၏ ကီးဖြင့် သိုလှောင်ရာရှိ အရန်မိတ္တူကို ဖွင့်မရပါ။ စစ်ရန် အရန်မိတ္တူကို ဖွင့်ပါ။

journal.window.backup.notice.failure.binding.invalid = ဂျာနယ်မှ ကုဒ်ဝှက် အရန်သိမ်းစနစ်သို့ ချိတ်ဆက်မှုကို လက်မခံပါ။ အသေးစိတ်ကြည့်ရန် အရန်မိတ္တူကို ဖွင့်ပါ။

journal.window.backup.notice.failure.broker.unreachable = ကုဒ်ဝှက် အရန်သိမ်းစနစ်ကို ချိတ်ဆက်မရပါ။ အသေးစိတ်ကြည့်ရန် အရန်မိတ္တူကို ဖွင့်ပါ။

journal.window.backup.notice.failure.hosted.entitlement.inactive = ဝန်ဆောင်မှုစာမျက်နှာတွင် ကုဒ်ဝှက်ထားသည့် အရန်မိတ္တူကို မဖွင့်ရသေးပါ။ အသေးစိတ်ကြည့်ရန် အရန်မိတ္တူကို ဖွင့်ပါ။

journal.window.backup.notice.failure.locked = အရန်သိမ်းရာတွင် ထိန်းသိမ်းမှု လုပ်နေသည်။ အသေးစိတ်ကြည့်ရန် အရန်မိတ္တူကို ဖွင့်ပါ။

journal.window.backup.notice.failure.rclone.unavailable = ဂျာနယ်ရှိရာတွင် ကုဒ်ဝှက် အရန်သိမ်းစနစ်အတွက် လိုသည့် အစိတ်အပိုင်းတစ်ခု မရှိပါ။ အသေးစိတ်ကြည့်ရန် အရန်မိတ္တူကို ဖွင့်ပါ။

journal.window.backup.notice.failure.repo.missing = သိုလှောင်ရာတွင် အရန်မိတ္တူ မတွေ့ပါ။ စစ်ရန် အရန်မိတ္တူကို ဖွင့်ပါ။

journal.window.backup.notice.failure.repository.unsupported = အရန်သိမ်း ဆက်တင်များရှိ သိုလှောင်ရာက သိုလှောင်မှုနှင့် မကိုက်ပါ။ ပြောင်းရန် အရန်မိတ္တူကို ဖွင့်ပါ။

journal.window.backup.notice.failure.restic.unavailable = ဂျာနယ်ရှိရာတွင် ကုဒ်ဝှက် အရန်သိမ်းစနစ် မလည်ပတ်နိုင်ပါ။ အသေးစိတ်ကြည့်ရန် အရန်မိတ္တူကို ဖွင့်ပါ။

journal.window.backup.notice.failure.timeout = နောက်ဆုံး ကြိုးစားမှု အချိန်ကုန်သွားသည်။ အသေးစိတ်ကြည့်ရန် အရန်မိတ္တူကို ဖွင့်ပါ။

journal.window.backup.notice.failure.unknown = နောက်ဆုံး ကြိုးစားမှု အမှားတစ်ခုကြောင့် ရပ်သွားသည်။ အသေးစိတ်ကြည့်ရန် အရန်မိတ္တူကို ဖွင့်ပါ။

journal.window.backup.notice.recovery.complete = နောက်ဆုံး အရန်သိမ်းမှု ပြီးပြီ။ အသေးစိတ်ကြည့်ရန် အရန်မိတ္တူကို ဖွင့်ပါ။

journal.window.backup.notice.recovery.incomplete = နောက်ဆုံး အရန်သိမ်းမှု ပြီးသော်လည်း ဂျာနယ်၏ အစိတ်အပိုင်းအချို့ကို ဖတ်မရခဲ့ပါ။ အသေးစိတ်ကြည့်ရန် အရန်မိတ္တူကို ဖွင့်ပါ။

journal.window.backup.notice.title.cleared = အရန်သိမ်းခြင်း ပြန်အလုပ်လုပ်နေပြီ

journal.window.backup.notice.title.raised = အရန်သိမ်းခြင်း ဆက်တိုက် မအောင်မြင်ပါ

journal.window.backup.offload.capacity.suggested = အကြံပြု ပမာဏ { $suggested_size }

journal.window.backup.offload.days.show.all = { $days_quantity ->
    *[other] { $days } ရက်လုံး ပြ
}

journal.window.backup.offload.restore.capacity.expectation = အရန်မိတ္တူမှ { $restore_size } ပြန်ယူနေသည်။ ပမာဏများလျှင် အချိန်ကြာနိုင်သည်။

journal.window.backup.offload.restore.day.accessible.name = { $day } ရက်စာ ပြန်ယူ

journal.window.backup.offload.restore.effects = { $files_quantity ->
   *[other] ပြန်ယူသည့်ဖိုင်: { $files } · သင့်ဂျာနယ်၏ ကွန်ပျူတာတွင် တိုးလာသည့်ပမာဏ: { $size }
}

journal.window.backup.response.backup.refusal.a.backup.can.t.start.because = သင့်ဂျာနယ်၏ နောက်ကွယ်ဝန်ဆောင်မှု မလည်ပတ်သဖြင့် အရန်သိမ်းခြင်း မစတင်နိုင်ပါ။ သင့်ဂျာနယ်၏ ကွန်ပျူတာကို ပြန်စတင်ပြီး ထပ်စမ်းပါ။ ဆက်ဖြစ်နေပါက အကူအညီ ရယူပါ။

journal.window.backup.response.backup.refusal.a.backup.couldn.t.be.set = ထိုနေရာတွင် အရန်သိမ်းရန် မပြင်ဆင်နိုင်ခဲ့ပါ။ ဘာမှ မသိမ်းခဲ့ပါ။

journal.window.backup.response.backup.refusal.a.required.field.is.missing = လိုအပ်သည့် အကွက်တစ်ခု မပါပါ။

journal.window.backup.response.backup.refusal.backup.can.t.be.turned.on = ပြန်ရယူကီး အတည်မပြုမချင်း အရန်သိမ်းခြင်း ဖွင့်မရပါ။

journal.window.backup.response.backup.refusal.detail.backup.is.disabled = အရန်သိမ်းခြင်း ပိတ်ထားသည်

journal.window.backup.response.backup.refusal.detail.backup.is.off = အရန်သိမ်းခြင်း ပိတ်နေသည်

journal.window.backup.response.backup.refusal.detail.backup.is.paused = အရန်သိမ်းခြင်း ခေတ္တရပ်ထားသည်

journal.window.backup.response.backup.refusal.detail.backup.keys.are.missing = အရန်သိမ်းကီးများ မရှိပါ

journal.window.backup.response.backup.refusal.detail.configure.a.destination.first = သိုလှောင်ရာကို ဦးစွာ ပြင်ဆင်ပါ

journal.window.backup.response.backup.refusal.detail.hosted.backup.has.no.destination.to = ဝန်ဆောင်မှုပေါ်ရှိ အရန်သိမ်းရာတွင် ပြောင်းနိုင်သည့် သိုလှောင်ရာ မရှိပါ

journal.window.backup.response.backup.refusal.detail.invalid.region = ဒေသ မမှန်ပါ

journal.window.backup.response.backup.refusal.detail.media.offload.is.not.available.on = ဤဂျာနယ်အတွက် မီဒီယာ ရွှေ့သိမ်းမှု မရနိုင်ပါ

journal.window.backup.response.backup.refusal.detail.no.recovery.key.yet = ပြန်ရယူကီး မရှိသေးပါ

journal.window.backup.response.backup.refusal.detail.nothing.was.saved = ဘာမှ မသိမ်းခဲ့ပါ

journal.window.backup.response.backup.refusal.detail.own.storage.backup.isn.t.on = ကိုယ်ပိုင် သိုလှောင်ရာတွင် အရန်သိမ်းခြင်း မဖွင့်ရသေးပါ

journal.window.backup.response.backup.refusal.detail.repository.must.start.with.the.backend = သိုလှောင်ရာသည် အရန်သိမ်းရာ အမျိုးအစားအမည်ဖြင့် စရမည်

journal.window.backup.response.backup.refusal.detail.unsupported.backend = ဤအရန်သိမ်းရာ အမျိုးအစားကို မသုံးနိုင်ပါ

journal.window.backup.response.backup.refusal.one.of.those.values.couldn.t = ထိုတန်ဖိုးများထဲမှ တစ်ခုကို သုံး၍မရပါ။

journal.window.backup.response.backup.refusal.restore.couldn.t.start = ပြန်ယူခြင်း မစနိုင်ခဲ့ပါ။

journal.window.backup.response.backup.refusal.that.action.isn.t.available.in = လက်ရှိ အခြေအနေတွင် ထိုလုပ်ဆောင်ချက်ကို မသုံးနိုင်ပါ။

journal.window.backup.response.backup.refusal.that.day.couldn.t.be.used = ထိုရက်ကို သုံး၍မရပါ။

journal.window.backup.response.backup.refusal.that.didn.t.match.your.recovery = ပြန်ရယူကီးနှင့် မကိုက်ပါ။

journal.window.backup.response.backup.refusal.that.request.didn.t.finish = ထိုတောင်းဆိုချက် မပြီးပါ။

journal.window.backup.response.backup.refusal.that.s.a.different.repository.confirm = အခြား သိုလှောင်ရာ ဖြစ်သည်။ ၎င်းကို သုံးရန် ပြောင်းလဲမှုကို အတည်ပြုပါ။

journal.window.backup.response.backup.refusal.that.s.already.your.destination = ဤသည်မှာ လက်ရှိ သိုလှောင်ရာ ဖြစ်သည်။

journal.window.backup.response.backup.refusal.that.setting.couldn.t.be.saved = တန်ဖိုးတစ်ခု မမှန်သောကြောင့် ထိုဆက်တင်ကို မသိမ်းနိုင်ပါ။

journal.window.backup.response.backup.refusal.the.restore.from.encrypted.backup.couldn = ကုဒ်ဝှက်ထားသည့် အရန်မိတ္တူမှ ပြန်ယူရန် မပြင်ဆင်နိုင်ခဲ့ပါ။

journal.window.backup.response.backup.refusal.the.restore.from.encrypted.backup.didn = ကုဒ်ဝှက်ထားသည့် အရန်မိတ္တူမှ ပြန်ယူခြင်း မပြီးခဲ့ပါ။

journal.window.backup.response.backup.refusal.this.journal.already.has.a.hosted = ဤဂျာနယ်ကို sol pbc လည်ပတ်ပေးသော ကုဒ်ဝှက်ထားသည့် အရန်မိတ္တူနှင့် ချိတ်ထားပြီးဖြစ်သည်။

journal.window.backup.response.destination.result.message.a.backup.there.doesn.t.open = ထိုနေရာရှိ အရန်မိတ္တူကို ဤဂျာနယ်၏ ကီးဖြင့် ဖွင့်မရပါ

journal.window.backup.response.destination.result.message.backup.destination.is.reachable.and.needs = အရန်သိမ်းရာကို ချိတ်ဆက်နိုင်ပြီး ပြင်ဆင်ရန် လိုသည်

journal.window.backup.response.destination.result.message.backup.repository.is.reachable = အရန်မိတ္တူ သိုလှောင်ရာကို ချိတ်ဆက်နိုင်သည်

journal.window.backup.response.destination.result.message.could.not.reach.the.backup.destination = အရန်သိမ်းရာကို ချိတ်ဆက်မရပါ

journal.window.backup.response.destination.result.message.repository.is.locked.try.again.shortly = သိုလှောင်ရာကို သော့ခတ်ထားသည်။ ခဏနေ ထပ်စမ်းပါ

journal.window.backup.response.destination.result.message.repository.password.was.rejected = သိုလှောင်ရာ စကားဝှက်ကို လက်မခံပါ

journal.window.backup.response.destination.result.message.the.destination.rejected.the.credentials = သိုလှောင်ရာက အထောက်အထားများကို လက်မခံပါ

journal.window.backup.response.destination.result.message.these.credentials.can.t.open.a = ဤအထောက်အထားများဖြင့် ထိုအမည်ရှိ ဘတ်ကတ်ကို ဖွင့်မရပါ

journal.window.backup.response.detail.missing.field = လိုနေသည်{ $slot1 }{ $name }

journal.window.backup.response.detail.missing.request.body = တောင်းဆိုချက်၏ အဓိကစာသား မပါပါ

journal.window.backup.response.hosted.restore.handoff.refusal.detail.a.hosted.restore.handoff.is.already = ဝန်ဆောင်မှုပေါ်မှ ပြန်ယူရန် လွှဲပေးမှုကို ပြင်ဆင်နေပြီးဖြစ်သည်။

journal.window.backup.response.hosted.restore.handoff.refusal.detail.that.hosted.restore.handoff.capability.has = ဝန်ဆောင်မှုပေါ်မှ ပြန်ယူရန် လွှဲပေးခွင့် သက်တမ်းကုန်သွားသည်။

journal.window.backup.response.hosted.restore.handoff.refusal.detail.that.hosted.restore.handoff.capability.is = ဝန်ဆောင်မှုပေါ်မှ ပြန်ယူရန် လွှဲပေးခွင့် မမှန်ပါ။

journal.window.backup.response.hosted.restore.handoff.refusal.detail.that.hosted.restore.handoff.is.not = ဝန်ဆောင်မှုပေါ်မှ ပြန်ယူရန် လွှဲပေးမှုသည် ဤအဆင့်အတွက် အဆင်သင့် မဖြစ်သေးပါ။

journal.window.backup.response.hosted.restore.handoff.refusal.detail.the.hosted.restore.handoff.is.no = ဝန်ဆောင်မှုပေါ်မှ ပြန်ယူရန် လွှဲပေးမှုကို သုံးမရတော့ပါ။

journal.window.backup.response.offload.change.partial = မီဒီယာ ရွှေ့သိမ်းမှု အပြောင်းအလဲ မပြီးနိုင်ခဲ့ပါ။ စာမျက်နှာကို ပြန်ဖွင့်ပြီးမှ ထပ်စမ်းပါ။

journal.window.backup.response.pause.message = အရန်သိမ်းခြင်း ခေတ္တရပ်ထားသည်။ ဦးစွာ ၎င်းကို ဆက်လုပ်ပါ။

journal.window.backup.response.storage.retention.result.your.b2.bucket.only.hides.deleted = B2 ဘတ်ကတ်က ဘတ်ကတ်တစ်ခုလုံးအတွက် ဖိုင်သက်တမ်းစည်းမျဉ်းဖြင့် မဖယ်ရှားလျှင် ဖျက်ထားသည့် ဖိုင်များကို ဖျောက်ထားရုံသာ ဖြစ်သည်။ စည်းမျဉ်းထည့်သည်အထိ သို့မဟုတ် ကိုယ်တိုင်ဖျက်သည်အထိ အရန်မိတ္တူများ ထိုနေရာ၌ ကျန်မည်။

journal.window.backup.response.storage.retention.result.your.bucket.can.lock.files.against = ဘတ်ကတ်က ဖိုင်များကို ဖျက်မရအောင် သော့ခတ်နိုင်သည်။ သော့ခတ်မှု ကုန်ဆုံးပြီး ထိုဗားရှင်းများကို ကိုယ်တိုင်ဖျက်သည်အထိ သို့မဟုတ် ဝန်ဆောင်မှု၏ စည်းမျဉ်းများက ဖယ်ရှားသည်အထိ အရန်မိတ္တူများ ကျန်မည်။

journal.window.backup.response.storage.retention.result.your.journal.couldn.t.check.whether = သိုလှောင်ရာက ဖျက်ထားသည့် ဖိုင်များကို ဆက်သိမ်းထားခြင်းရှိမရှိ ဂျာနယ်က မစစ်နိုင်ခဲ့ပါ။ အရန်မိတ္တူ မကျန်ကြောင်း သေချာစေရန် ဘတ်ကတ်၏ ဗားရှင်းသိမ်းမှု၊ ဖိုင်သက်တမ်းနှင့် သော့ခတ်မှု ဆက်တင်များကို စစ်ပါ။

journal.window.backup.response.storage.retention.result.your.storage.keeps.earlier.versions.of = သိုလှောင်ရာက ဖျက်ထားသည့် ဖိုင်များ၏ ဗားရှင်းအဟောင်းများကို သိမ်းထားသည်။ ထိုဗားရှင်းများကို ကိုယ်တိုင်ဖျက်သည်အထိ သို့မဟုတ် ဝန်ဆောင်မှု၏ စည်းမျဉ်းများက ဖယ်ရှားသည်အထိ အရန်မိတ္တူများ ဘတ်ကတ်ထဲတွင် ကျန်မည်။

journal.window.backup.response.tool.manifest.invalid = ထည့်သွင်းထားသည့် ဂျာနယ်၏ အစိတ်အပိုင်းတစ်ခု ပျက်စီးနေသည်။ ဂျာနယ်ကို ပြန်တပ်ဆင်ပါ။

journal.window.backup.response.tool.manifest.missing = ထည့်သွင်းထားသည့် ဂျာနယ်၏ အစိတ်အပိုင်းတစ်ခု မရှိပါ။ ဂျာနယ်ကို ပြန်တပ်ဆင်ပါ။

journal.window.backup.response.tool.member.unreadable = တပ်ဆင်ထားသည့် ဂျာနယ်၏ အစိတ်အပိုင်းတစ်ခုကို ဖတ်မရပါ။ ဆက်ဖြစ်နေလျှင် ဂျာနယ်ကို ပြန်တပ်ဆင်ပါ။

journal.window.backup.response.tool.package.mismatch = တပ်ဆင်ထားသည့် ဂျာနယ် အစိတ်အပိုင်းများ မကိုက်ပါ။ ခုနက အပ်ဒိတ်လုပ်ခဲ့လျှင် ဂျာနယ်ကို ပြန်စပါ။ မဟုတ်လျှင် ပြန်တပ်ဆင်ပါ။

journal.window.backup.response.tool.restart.update = အပ်ဒိတ် အပြီးသတ်ရန် ဂျာနယ်ကို ပြန်စပါ။

journal.window.backup.response.tool.screen.ocr.unavailable = ဤကွန်ပျူတာတွင် မျက်နှာပြင်စာသား ဖတ်ခြင်းကို မရနိုင်ပါ။

journal.window.backup.response.tool.unsafe.path = တပ်ဆင်ထားသည့် ဂျာနယ်၏ အစိတ်အပိုင်းတစ်ခု ပုံစံမမှန်ပါ။ ဂျာနယ်ကို ပြန်တပ်ဆင်ပါ။

journal.window.backup.response.tool.unsupported.location = ဤဂျာနယ်မိတ္တူကို တပ်ဆင်ထားသည့် ပက်ကေ့ချ်မှ မလည်ပတ်သောကြောင့် ၎င်း၏ဖိုင်များကို မစစ်နိုင်ပါ။

journal.window.backup.response.tool.wrong.product = ဤနေရာတွင် တပ်ဆင်ထားသည်မှာ ဂျာနယ် မဟုတ်ပါ။ ဂျာနယ်ကို ပြန်တပ်ဆင်ပါ။

journal.window.backup.response.tool.wrong.target = ဂျာနယ်ကို အခြား ကွန်ပျူတာအမျိုးအစားအတွက် တည်ဆောက်ထားသည်။ ဤစက်အတွက် ဗားရှင်းကို ပြန်တပ်ဆင်ပါ။

journal.window.backup.status.activity.active.label = { $operation_kind ->
    [setup] အရန်သိမ်းရန် ပြင်ဆင်မှု · လုပ်ဆောင်နေသည်
    [rotate] ပြန်ရယူကီး ပြောင်းမှု · လုပ်ဆောင်နေသည်
    [stop] အရန်သိမ်းခြင်း ပိတ်မှု · လုပ်ဆောင်နေသည်
    [restore] ပြန်ယူမှု · လုပ်ဆောင်နေသည်
    [prepare] မိတ္တူ ပြင်ဆင်မှု · လုပ်ဆောင်နေသည်
    *[approve] စုစည်းဖိုင် အတည်ပြုမှု · လုပ်ဆောင်နေသည်
}

journal.window.backup.status.activity.active.sentence = { $operation_kind ->
    [setup] အရန်သိမ်းရန် ပြင်ဆင်မှု · လုပ်ဆောင်နေသည်။
    [rotate] ပြန်ရယူကီး ပြောင်းမှု · လုပ်ဆောင်နေသည်။
    [stop] အရန်သိမ်းခြင်း ပိတ်မှု · လုပ်ဆောင်နေသည်။
    [restore] ပြန်ယူမှု · လုပ်ဆောင်နေသည်။
    [prepare] မိတ္တူ ပြင်ဆင်မှု · လုပ်ဆောင်နေသည်။
    *[approve] စုစည်းဖိုင် အတည်ပြုမှု · လုပ်ဆောင်နေသည်။
}

journal.window.backup.status.activity.cancelled.label = { $operation_kind ->
    [setup] အရန်သိမ်းရန် ပြင်ဆင်မှု · ပယ်ဖျက်ပြီး
    [rotate] ပြန်ရယူကီး ပြောင်းမှု · ပယ်ဖျက်ပြီး
    [stop] အရန်သိမ်းခြင်း ပိတ်မှု · ပယ်ဖျက်ပြီး
    [restore] ပြန်ယူမှု · ပယ်ဖျက်ပြီး
    [prepare] မိတ္တူ ပြင်ဆင်မှု · ပယ်ဖျက်ပြီး
    *[approve] စုစည်းဖိုင် အတည်ပြုမှု · ပယ်ဖျက်ပြီး
}

journal.window.backup.status.activity.cancelled.sentence = { $operation_kind ->
    [setup] အရန်သိမ်းရန် ပြင်ဆင်မှု · ပယ်ဖျက်ပြီး။
    [rotate] ပြန်ရယူကီး ပြောင်းမှု · ပယ်ဖျက်ပြီး။
    [stop] အရန်သိမ်းခြင်း ပိတ်မှု · ပယ်ဖျက်ပြီး။
    [restore] ပြန်ယူမှု · ပယ်ဖျက်ပြီး။
    [prepare] မိတ္တူ ပြင်ဆင်မှု · ပယ်ဖျက်ပြီး။
    *[approve] စုစည်းဖိုင် အတည်ပြုမှု · ပယ်ဖျက်ပြီး။
}

journal.window.backup.status.activity.cancelling.label = { $operation_kind ->
    [setup] အရန်သိမ်းရန် ပြင်ဆင်မှု · ပယ်ဖျက်နေသည်
    [rotate] ပြန်ရယူကီး ပြောင်းမှု · ပယ်ဖျက်နေသည်
    [stop] အရန်သိမ်းခြင်း ပိတ်မှု · ပယ်ဖျက်နေသည်
    [restore] ပြန်ယူမှု · ပယ်ဖျက်နေသည်
    [prepare] မိတ္တူ ပြင်ဆင်မှု · ပယ်ဖျက်နေသည်
    *[approve] စုစည်းဖိုင် အတည်ပြုမှု · ပယ်ဖျက်နေသည်
}

journal.window.backup.status.activity.cancelling.sentence = { $operation_kind ->
    [setup] အရန်သိမ်းရန် ပြင်ဆင်မှု · ပယ်ဖျက်နေသည်။
    [rotate] ပြန်ရယူကီး ပြောင်းမှု · ပယ်ဖျက်နေသည်။
    [stop] အရန်သိမ်းခြင်း ပိတ်မှု · ပယ်ဖျက်နေသည်။
    [restore] ပြန်ယူမှု · ပယ်ဖျက်နေသည်။
    [prepare] မိတ္တူ ပြင်ဆင်မှု · ပယ်ဖျက်နေသည်။
    *[approve] စုစည်းဖိုင် အတည်ပြုမှု · ပယ်ဖျက်နေသည်။
}

journal.window.backup.status.activity.cleanup.label = { $operation_kind ->
    [setup] အရန်သိမ်းရန် ပြင်ဆင်မှု · ရှင်းလင်းပြီးစီးရန် စောင့်နေသည်
    [rotate] ပြန်ရယူကီး ပြောင်းမှု · ရှင်းလင်းပြီးစီးရန် စောင့်နေသည်
    [stop] အရန်သိမ်းခြင်း ပိတ်မှု · ရှင်းလင်းပြီးစီးရန် စောင့်နေသည်
    [restore] ပြန်ယူမှု · ရှင်းလင်းပြီးစီးရန် စောင့်နေသည်
    [prepare] မိတ္တူ ပြင်ဆင်မှု · ရှင်းလင်းပြီးစီးရန် စောင့်နေသည်
    *[approve] စုစည်းဖိုင် အတည်ပြုမှု · ရှင်းလင်းပြီးစီးရန် စောင့်နေသည်
}

journal.window.backup.status.activity.cleanup.sentence = { $operation_kind ->
    [setup] အရန်သိမ်းရန် ပြင်ဆင်မှု · ရှင်းလင်းပြီးစီးရန် စောင့်နေသည်။
    [rotate] ပြန်ရယူကီး ပြောင်းမှု · ရှင်းလင်းပြီးစီးရန် စောင့်နေသည်။
    [stop] အရန်သိမ်းခြင်း ပိတ်မှု · ရှင်းလင်းပြီးစီးရန် စောင့်နေသည်။
    [restore] ပြန်ယူမှု · ရှင်းလင်းပြီးစီးရန် စောင့်နေသည်။
    [prepare] မိတ္တူ ပြင်ဆင်မှု · ရှင်းလင်းပြီးစီးရန် စောင့်နေသည်။
    *[approve] စုစည်းဖိုင် အတည်ပြုမှု · ရှင်းလင်းပြီးစီးရန် စောင့်နေသည်။
}

journal.window.backup.status.activity.completed.label = { $operation_kind ->
    [setup] အရန်သိမ်းရန် ပြင်ဆင်မှု · ပြီးပြီ
    [rotate] ပြန်ရယူကီး ပြောင်းမှု · ပြီးပြီ
    [stop] အရန်သိမ်းခြင်း ပိတ်မှု · ပြီးပြီ
    [restore] ပြန်ယူမှု · ပြီးပြီ
    [prepare] မိတ္တူ ပြင်ဆင်မှု · ပြီးပြီ
    *[approve] စုစည်းဖိုင် အတည်ပြုမှု · ပြီးပြီ
}

journal.window.backup.status.activity.degraded.label = { $operation_kind ->
    [setup] အရန်သိမ်းရန် ပြင်ဆင်မှု · ပြီးပြီ၊ ပြဿနာများရှိသည်
    [rotate] ပြန်ရယူကီး ပြောင်းမှု · ပြီးပြီ၊ ပြဿနာများရှိသည်
    [stop] အရန်သိမ်းခြင်း ပိတ်မှု · ပြီးပြီ၊ ပြဿနာများရှိသည်
    [restore] ပြန်ယူမှု · ပြီးပြီ၊ ပြဿနာများရှိသည်
    [prepare] မိတ္တူ ပြင်ဆင်မှု · ပြီးပြီ၊ ပြဿနာများရှိသည်
    *[approve] စုစည်းဖိုင် အတည်ပြုမှု · ပြီးပြီ၊ ပြဿနာများရှိသည်
}

journal.window.backup.status.activity.degraded.sentence = { $operation_kind ->
    [setup] အရန်သိမ်းရန် ပြင်ဆင်မှု · ပြီးပြီ၊ ပြဿနာများရှိသည်။
    [rotate] ပြန်ရယူကီး ပြောင်းမှု · ပြီးပြီ၊ ပြဿနာများရှိသည်။
    [stop] အရန်သိမ်းခြင်း ပိတ်မှု · ပြီးပြီ၊ ပြဿနာများရှိသည်။
    [restore] ပြန်ယူမှု · ပြီးပြီ၊ ပြဿနာများရှိသည်။
    [prepare] မိတ္တူ ပြင်ဆင်မှု · ပြီးပြီ၊ ပြဿနာများရှိသည်။
    *[approve] စုစည်းဖိုင် အတည်ပြုမှု · ပြီးပြီ၊ ပြဿနာများရှိသည်။
}

journal.window.backup.status.activity.failed.label = { $operation_kind ->
    [setup] အရန်သိမ်းရန် ပြင်ဆင်မှု · မပြီးနိုင်ခဲ့ပါ
    [rotate] ပြန်ရယူကီး ပြောင်းမှု · မပြီးနိုင်ခဲ့ပါ
    [stop] အရန်သိမ်းခြင်း ပိတ်မှု · မပြီးနိုင်ခဲ့ပါ
    [restore] ပြန်ယူမှု · မပြီးနိုင်ခဲ့ပါ
    [prepare] မိတ္တူ ပြင်ဆင်မှု · မပြီးနိုင်ခဲ့ပါ
    *[approve] စုစည်းဖိုင် အတည်ပြုမှု · မပြီးနိုင်ခဲ့ပါ
}

journal.window.backup.status.activity.failed.sentence = { $operation_kind ->
    [setup] အရန်သိမ်းရန် ပြင်ဆင်မှု · မပြီးနိုင်ခဲ့ပါ။
    [rotate] ပြန်ရယူကီး ပြောင်းမှု · မပြီးနိုင်ခဲ့ပါ။
    [stop] အရန်သိမ်းခြင်း ပိတ်မှု · မပြီးနိုင်ခဲ့ပါ။
    [restore] ပြန်ယူမှု · မပြီးနိုင်ခဲ့ပါ။
    [prepare] မိတ္တူ ပြင်ဆင်မှု · မပြီးနိုင်ခဲ့ပါ။
    *[approve] စုစည်းဖိုင် အတည်ပြုမှု · မပြီးနိုင်ခဲ့ပါ။
}

journal.window.backup.status.activity.refused.label = { $operation_kind ->
    [setup] အရန်သိမ်းရန် ပြင်ဆင်မှု · မစနိုင်ခဲ့ပါ
    [rotate] ပြန်ရယူကီး ပြောင်းမှု · မစနိုင်ခဲ့ပါ
    [stop] အရန်သိမ်းခြင်း ပိတ်မှု · မစနိုင်ခဲ့ပါ
    [restore] ပြန်ယူမှု · မစနိုင်ခဲ့ပါ
    [prepare] မိတ္တူ ပြင်ဆင်မှု · မစနိုင်ခဲ့ပါ
    *[approve] စုစည်းဖိုင် အတည်ပြုမှု · မစနိုင်ခဲ့ပါ
}

journal.window.backup.status.activity.refused.sentence = { $operation_kind ->
    [setup] အရန်သိမ်းရန် ပြင်ဆင်မှု · မစနိုင်ခဲ့ပါ။
    [rotate] ပြန်ရယူကီး ပြောင်းမှု · မစနိုင်ခဲ့ပါ။
    [stop] အရန်သိမ်းခြင်း ပိတ်မှု · မစနိုင်ခဲ့ပါ။
    [restore] ပြန်ယူမှု · မစနိုင်ခဲ့ပါ။
    [prepare] မိတ္တူ ပြင်ဆင်မှု · မစနိုင်ခဲ့ပါ။
    *[approve] စုစည်းဖိုင် အတည်ပြုမှု · မစနိုင်ခဲ့ပါ။
}

journal.window.backup.status.activity.subscription.label = { $operation_kind ->
    [setup] အရန်သိမ်းရန် ပြင်ဆင်မှု · ဝန်ဆောင်မှုစာမျက်နှာတွင် အပြီးသတ်ရန် စောင့်နေသည်
    [rotate] ပြန်ရယူကီး ပြောင်းမှု · ဝန်ဆောင်မှုစာမျက်နှာတွင် အပြီးသတ်ရန် စောင့်နေသည်
    [stop] အရန်သိမ်းခြင်း ပိတ်မှု · ဝန်ဆောင်မှုစာမျက်နှာတွင် အပြီးသတ်ရန် စောင့်နေသည်
    [restore] ပြန်ယူမှု · ဝန်ဆောင်မှုစာမျက်နှာတွင် အပြီးသတ်ရန် စောင့်နေသည်
    [prepare] မိတ္တူ ပြင်ဆင်မှု · ဝန်ဆောင်မှုစာမျက်နှာတွင် အပြီးသတ်ရန် စောင့်နေသည်
    *[approve] စုစည်းဖိုင် အတည်ပြုမှု · ဝန်ဆောင်မှုစာမျက်နှာတွင် အပြီးသတ်ရန် စောင့်နေသည်
}

journal.window.backup.status.activity.subscription.sentence = { $operation_kind ->
    [setup] အရန်သိမ်းရန် ပြင်ဆင်မှု · ဝန်ဆောင်မှုစာမျက်နှာတွင် အပြီးသတ်ရန် စောင့်နေသည်။
    [rotate] ပြန်ရယူကီး ပြောင်းမှု · ဝန်ဆောင်မှုစာမျက်နှာတွင် အပြီးသတ်ရန် စောင့်နေသည်။
    [stop] အရန်သိမ်းခြင်း ပိတ်မှု · ဝန်ဆောင်မှုစာမျက်နှာတွင် အပြီးသတ်ရန် စောင့်နေသည်။
    [restore] ပြန်ယူမှု · ဝန်ဆောင်မှုစာမျက်နှာတွင် အပြီးသတ်ရန် စောင့်နေသည်။
    [prepare] မိတ္တူ ပြင်ဆင်မှု · ဝန်ဆောင်မှုစာမျက်နှာတွင် အပြီးသတ်ရန် စောင့်နေသည်။
    *[approve] စုစည်းဖိုင် အတည်ပြုမှု · ဝန်ဆောင်မှုစာမျက်နှာတွင် အပြီးသတ်ရန် စောင့်နေသည်။
}

journal.window.backup.status.attempt.earlier.setup = မှတ်ထားသည့် နောက်ဆုံး အရန်သိမ်းမှုက အခြား သိုလှောင်ရာ သို့မဟုတ် အထောက်အထားများ သုံးခဲ့သည်။

journal.window.backup.status.backup.off = အရန်သိမ်းခြင်း ပိတ်နေသည်။

journal.window.backup.status.backup.off.superseded = အရန်သိမ်းခြင်း ပိတ်ထားသည်။ ဂျာနယ်၏ အခြားမိတ္တူတစ်ခုက ကုဒ်ဝှက်ထားသည့် အရန်မိတ္တူကို လွှဲယူလိုက်သည်။

journal.window.backup.status.check.result.date.known.label = { $outcome ->
    [completed] ပြီးပြီ၊ { $recorded_at }
    [failed] မအောင်မြင်ပါ၊ { $recorded_at }
    [never-recorded] ပြီးစီးခဲ့သည့် မှတ်တမ်းမရှိပါ၊ { $recorded_at }
    *[could-not-run] မလုပ်ဆောင်နိုင်ခဲ့ပါ၊ { $recorded_at }
}

journal.window.backup.status.check.result.date.known.sentence = { $outcome ->
    [completed] ပြီးပြီ၊ { $recorded_at }။
    [failed] မအောင်မြင်ပါ၊ { $recorded_at }။
    [never-recorded] ပြီးစီးခဲ့သည့် မှတ်တမ်းမရှိပါ၊ { $recorded_at }။
    *[could-not-run] မလုပ်ဆောင်နိုင်ခဲ့ပါ၊ { $recorded_at }။
}

journal.window.backup.status.check.result.date.unknown.label = { $outcome ->
    [completed] ပြီးပြီ၊ ရက်စွဲ မသိရသေးပါ
    [failed] မအောင်မြင်ပါ၊ ရက်စွဲ မသိရသေးပါ
    [never-recorded] ပြီးစီးခဲ့သည့် မှတ်တမ်းမရှိပါ၊ ရက်စွဲ မသိရသေးပါ
    *[could-not-run] မလုပ်ဆောင်နိုင်ခဲ့ပါ၊ ရက်စွဲ မသိရသေးပါ
}

journal.window.backup.status.check.result.date.unknown.sentence = { $outcome ->
    [completed] ပြီးပြီ၊ ရက်စွဲ မသိရသေးပါ။
    [failed] မအောင်မြင်ပါ၊ ရက်စွဲ မသိရသေးပါ။
    [never-recorded] ပြီးစီးခဲ့သည့် မှတ်တမ်းမရှိပါ၊ ရက်စွဲ မသိရသေးပါ။
    *[could-not-run] မလုပ်ဆောင်နိုင်ခဲ့ပါ၊ ရက်စွဲ မသိရသေးပါ။
}

journal.window.backup.status.copy.setup = { $state ->
    [current] ဤမိတ္တူကို လက်ရှိ သိုလှောင်ရာနှင့် အထောက်အထားများ သုံးပြီး အရန်သိမ်းခဲ့သည်။
    [earlier] ဤမိတ္တူကို အခြား သိုလှောင်ရာ သို့မဟုတ် အထောက်အထားများ သုံးပြီး အရန်သိမ်းခဲ့သည်။
    *[unknown] ဤမိတ္တူကို လက်ရှိ သိုလှောင်ရာနှင့် အထောက်အထားများ သုံးခဲ့ခြင်းရှိမရှိ ဂျာနယ်က မသိနိုင်ပါ။
}

journal.window.backup.status.fact.last.check = နောက်ဆုံး နမူနာရွေးစစ်မှု

journal.window.backup.status.fact.last.success = နောက်ဆုံး အောင်မြင်သည့် မိတ္တူ

journal.window.backup.status.fact.latest.attempt = နောက်ဆုံး ကြိုးစားမှု

journal.window.backup.status.fact.name = အရန်မိတ္တူ

journal.window.backup.status.fact.off = ပိတ်ထားသည်

journal.window.backup.status.fact.on = ဖွင့်ထားသည်

journal.window.backup.status.fact.operation = လုပ်ဆောင်မှု

journal.window.backup.status.last.attempt.completed.date = နောက်ဆုံး အရန်သိမ်းမှုသည် { $completed_at } တွင် ပြီးစီးခဲ့သည်။

journal.window.backup.status.outcome.unknown = မသိရသေးပါ

journal.window.backup.status.paused.label.date = ကိုယ်တိုင် ခေတ္တရပ်ထားသည်၊ { $paused_at }

journal.window.backup.status.paused.on.date = { $paused_at } တွင် အရန်သိမ်းခြင်းကို ကိုယ်တိုင် ခေတ္တရပ်ထားသည်။

journal.window.backup.status.schedule.configuration = { $state ->
    [scheduled] အလိုအလျောက် အရန်သိမ်းချိန် သတ်မှတ်ထားသည်။
    [off] အလိုအလျောက် အရန်သိမ်းချိန် မသတ်မှတ်ထားပါ။
    *[unknown] အလိုအလျောက် အရန်သိမ်းမည့် အချိန်ဇယားကို မသိရသေးပါ။
}

journal.window.backup.status.visible.text.technical.details = နည်းပညာ အသေးစိတ်

journal.window.backup.status.window.explanation.another.copy.of.your.journal.took = ဂျာနယ်၏ အခြားမိတ္တူတစ်ခုက ကုဒ်ဝှက်ထားသည့် အရန်မိတ္တူကို လွှဲယူလိုက်သည်။

journal.window.backup.status.window.explanation.backup.is.on.the.latest.attempt = အရန်သိမ်းခြင်း ဖွင့်ထားသည်။ နောက်ဆုံး ကြိုးစားမှုကို မသိရသေးပါ။

journal.window.backup.status.window.explanation.backup.status.is.unavailable.right.now = လောလောဆယ် အရန်မိတ္တူ အခြေအနေ မရနိုင်ပါ။

journal.window.backup.status.window.explanation.encrypted.backup.can.t.reach.storage = ကုဒ်ဝှက်ထားသည့် အရန်မိတ္တူသည် သင့်ဂျာနယ်၏ ကွန်ပျူတာမှ သိုလှောင်ရာကို မချိတ်ဆက်နိုင်ပါ။

journal.window.backup.status.window.explanation.encrypted.backup.can.t.run.on = သင့်ဂျာနယ်၏ ကွန်ပျူတာတွင် ကုဒ်ဝှက်ထားသည့် အရန်မိတ္တူကို မလည်ပတ်နိုင်ပါ။

journal.window.backup.status.window.explanation.encrypted.backup.couldn.t.be.reached = ကုဒ်ဝှက် အရန်သိမ်းစနစ်ကို ချိတ်ဆက်မရပါ။

journal.window.backup.status.window.explanation.encrypted.backup.didn.t.return.usable = အရန်သိမ်းရန် လိုအပ်သည့် ဆက်တင်များကို သင့်ဂျာနယ်က မရယူနိုင်ပါ။

journal.window.backup.status.window.explanation.encrypted.backup.isn.t.turned.on = ဝန်ဆောင်မှုစာမျက်နှာတွင် ကုဒ်ဝှက်ထားသည့် အရန်မိတ္တူကို မဖွင့်ရသေးပါ။

journal.window.backup.status.window.explanation.it.ran.out.of.time = အချိန်ကုန်သွားသည်။

journal.window.backup.status.window.explanation.paused.by.you.date.isn.t = ကိုယ်တိုင် ခေတ္တရပ်ထားသည်၊ ရက်စွဲ မသိရသေးပါ

journal.window.backup.status.window.explanation.some.of.your.journal.couldn.t = ဂျာနယ်၏ အစိတ်အပိုင်းအချို့ကို မဖတ်နိုင်၍ သိမ်းထားသည့် မိတ္တူ မပြည့်စုံပါ။

journal.window.backup.status.window.explanation.the.backup.key.couldn.t.open = အရန်သိမ်းကီးဖြင့် သိုလှောင်ရာကို ဖွင့်မရပါ။

journal.window.backup.status.window.explanation.the.backup.lock.was.already.held = သင့်အရန်မိတ္တူကို အခြားအရန်သိမ်းအလုပ် တစ်ခု သို့မဟုတ် ကြားတွင် ရပ်သွားသည့် အလုပ်တစ်ခုက သော့ခတ်ထားသည်။

journal.window.backup.status.window.explanation.the.backup.tool.stopped.for.a = အရန်သိမ်းကိရိယာ ရပ်သွားသည်။ အကြောင်းရင်း မဖော်ပြပါ။

journal.window.backup.status.window.explanation.the.backup.tool.stopped.with.an = အရန်သိမ်း ကိရိယာသည် အမှားတစ်ခုကြောင့် ရပ်သွားသည်။

journal.window.backup.status.window.explanation.the.last.recorded.backup.spot.check = မှတ်တမ်းရှိ နောက်ဆုံး နမူနာရွေးစစ်မှု မအောင်မြင်ပါ။

journal.window.backup.status.window.explanation.the.latest.recorded.backup.attempt.failed = မှတ်တမ်းရှိ နောက်ဆုံး အရန်သိမ်းရန် ကြိုးစားမှု မအောင်မြင်ပါ။

journal.window.backup.status.window.explanation.the.latest.recorded.backup.copy.is = မှတ်တမ်းရှိ နောက်ဆုံး အရန်မိတ္တူ မပြည့်စုံပါ။

journal.window.backup.status.window.explanation.the.reason.wasn.t.recorded = အကြောင်းရင်းကို မှတ်မထားခဲ့ပါ။

journal.window.backup.status.window.explanation.the.repository.in.your.backup.settings = သိုလှောင်ရာသည် ၎င်း၏အမျိုးအစားအလိုက် { $slot1 } သို့မဟုတ် { $slot2 } ဖြင့် မစ၍ အရန်သိမ်းခြင်း ရပ်သွားသည်။ သိုလှောင်ရာကို { $slot3 } သို့မဟုတ် { $slot4 } ဖြင့် စသော နေရာသို့ ပြောင်းပါ

journal.window.backup.status.window.explanation.these.are.recorded.results.they.don = ဤသည်မှာ သင့်ဂျာနယ် မှတ်ထားခဲ့သည့် အချက်ဖြစ်ပြီး အရန်မိတ္တူကို အသစ် စစ်ဆေးမှု မဟုတ်ပါ။

journal.window.backup.status.window.explanation.this.computer.can.t.set.up = သင့်ဂျာနယ်၏ ကွန်ပျူတာသည် ကုဒ်ဝှက်ထားသည့် အရန်မိတ္တူကို စီစဉ်သတ်မှတ်ခြင်း သို့မဟုတ် ပြန်ယူခြင်း မလုပ်နိုင်ပါ။

journal.window.backup.status.window.explanation.this.computer.s.link.to.encrypted = ကုဒ်ဝှက်ထားသည့် အရန်မိတ္တူသို့ သင့်ဂျာနယ်၏ ချိတ်ဆက်မှုကို လက်မခံပါ။

journal.window.backup.status.window.explanation.you.paused.backup.the.date.isn = အရန်သိမ်းခြင်းကို ကိုယ်တိုင် ခေတ္တရပ်ထားသည်။ ရက်စွဲ မသိရသေးပါ။

journal.window.backup.status.window.explanation.your.backup.destination.couldn.t.be = အရန်သိမ်းရာကို ရှာမတွေ့ပါ။

journal.window.backup.storage.user.backend = ကိုယ်ပိုင် သိုလှောင်ရာ · { $storage_backend }

journal.window.backup.verification.parts.checked = { $parts_quantity ->
    *[other] အရန်မိတ္တူ အပိုင်း { $parts } ပိုင်းထဲမှ 1 ပိုင်း စစ်ပြီးပါပြီ။
}

journal.window.backup.verification.parts.checked.all = ယခုအပတ်တွင် အရန်မိတ္တူ တစ်ခုလုံးကို စစ်ပြီးပါပြီ။

journal.window.backup.visible.text.checking.backup.status = အရန်သိမ်းမှု အခြေအနေကို စစ်နေသည်…

journal.window.backup.visible.text.loading.backup.settings = အရန်သိမ်း ဆက်တင်များ ဖွင့်နေသည်…

journal.window.backup.visible.text.need.a.one.time.portable.zip = ဆက်တိုက် အရန်သိမ်းမည့်အစား တစ်ကြိမ်သုံး သယ်ယူနိုင်သည့် ZIP ဖိုင် လိုပါသလား။

journal.window.backup.visible.text.older.files.moved.off.this.computer = ဖိုင်အဟောင်းများကို သင့်ဂျာနယ်၏ ကွန်ပျူတာမှ ရွှေ့ထားသည်။ ထိုနေရာတွင် ရှိနေသေးသည့် ဖိုင်များလည်း အရန်မိတ္တူအပြည့်တွင် ပါသည်။

journal.window.backup.window.explanation.a.backup.waits.until.this.finishes = ယင်းပြီးသည်အထိ အရန်သိမ်းခြင်းကို ဆိုင်းထားသည်။ ဤစာမျက်နှာမှ ထွက်နိုင်သည်။

journal.window.export.action.prepare.full = မိတ္တူအပြည့် ပြင်ဆင်

journal.window.export.action.prepare.light = စီမံပြီး မီဒီယာမပါသည့် မိတ္တူ ပြင်ဆင်

journal.window.export.breakdown.always.excluded = စီမံလုပ်ဆောင်မှုမှတ်တမ်း၊ ပြန်တည်ဆောက်နိုင်သည့် ရှာဖွေမှုအညွှန်းများ၊ ကက်ရှ်များ၊ လော့ခ်ဖိုင်များနှင့် ယာယီဖိုင်များ မပါပါ။

journal.window.export.breakdown.col.category = အမျိုးအစား

journal.window.export.breakdown.col.size = အရွယ်အစား

journal.window.export.breakdown.col.status = ဤမိတ္တူထဲတွင်

journal.window.export.breakdown.counting = ရေတွက်နေသည်…

journal.window.export.breakdown.external.note = မူရင်းများ မသိမ်းရန် ရွေးထားသည့် ရင်းမြစ်များတွင် ဂျာနယ်က ထုတ်ယူထားသည့် အချက်အလက်နှင့် ကိုးကားချက်များ ပါသည်။

journal.window.export.breakdown.intro = အသံနှင့် မျက်နှာပြင် ဖိုင်တစ်ခုကို သင့်ဂျာနယ်တွင် အသံမှ ကူးထားသည့်စာ သို့မဟုတ် ဖော်ပြချက် ရှိပြီးမှ၊ သို့မဟုတ် ယင်းဖိုင် ဗလာဖြစ်ကြောင်း ဂျာနယ်က အတည်ပြုပြီးမှသာ ချန်ထားနိုင်သည်။

journal.window.export.breakdown.offloaded.amount = { $size } · { $days }

journal.window.export.breakdown.offloaded.note = ဤဂျာနယ်တွင် မသိမ်းထားပါ။ ရွှေ့သိမ်းမှုမှတ်တမ်းနှင့် အရန်သိမ်း ဆက်တင်များကို ZIP ဖိုင်ထဲတွင် ထည့်ထားမည်။

journal.window.export.breakdown.offloaded.title = အရန်မိတ္တူတွင်သာ ရှိပြီးသား

journal.window.export.breakdown.processed.note = { $files }၊ ထည့်သွင်းထားသည့် အသံအပါအဝင် · အသံမှ ကူးထားသည့်စာနှင့် ဖော်ပြချက်များ ဆက်ပါရှိသည်

journal.window.export.breakdown.processed.title = စီမံလုပ်ဆောင်ပြီးသည့် အသံနှင့် ဗီဒီယို

journal.window.export.breakdown.rest.note = { $files } · အသံမှ ကူးထားသည့်စာများ၊ အနှစ်ချုပ်များ၊ ဓာတ်ပုံများ၊ သိမ်းထားသည့် ထည့်သွင်းမှုမူရင်းများ၊ ဆက်တင်များနှင့် အထောက်အထားများ

journal.window.export.breakdown.rest.title = အခြားအရာအားလုံး

journal.window.export.breakdown.status.backup = အရန်မိတ္တူတွင်သာ ရှိသည်

journal.window.export.breakdown.status.included = ပါဝင်သည်

journal.window.export.breakdown.status.none = မရှိပါ

journal.window.export.breakdown.status.omitted = ချန်ထားသည်

journal.window.export.breakdown.status.unreadable = မှတ်တမ်းကို ဖတ်မရပါ

journal.window.export.breakdown.summary = ပါဝင်သည့်အရာနှင့် ချန်ထားသည့်အရာ

journal.window.export.breakdown.unknown = မသိရသေးပါ

journal.window.export.breakdown.unprocessed.note = { $files } · မစီမံရသေး၊ မအောင်မြင်ခဲ့ သို့မဟုတ် ဂျာနယ်၏ စစ်ဆေးချက်များအရ သိမ်းထားသည်

journal.window.export.breakdown.unprocessed.title = အခြား အသံနှင့် ဗီဒီယို

journal.window.export.browser.hint = ဤမိတ္တူကို သိမ်းမည့်နေရာတွင် { $size } ခန့် လွတ်ရန် လိုသည်။

journal.window.export.browser.started.body = ဖိုင် သိမ်းမည့်နေရာနှင့် ပြီးချိန်ကို ဘရောက်ဇာ သို့မဟုတ် အက်ပ်က ကိုင်တွယ်သည်။ ရပ်သွားပါက ထိုနေရာတွင် ဆက်လုပ်ပါ၊ သို့မဟုတ် မိတ္တူ အသင့်ရှိနေစဉ် "မိတ္တူ ဒေါင်းလုဒ်လုပ်" ကို ပြန်ရွေးပါ။

journal.window.export.browser.started.title = ဒေါင်းလုဒ် စတင်ပြီး

journal.window.export.busy.other = အခြားစက်တစ်လုံးက ဂျာနယ်မိတ္တူကို ပြင်ဆင်နေသည် သို့မဟုတ် ဒေါင်းလုဒ်လုပ်နေသည်။ ပြီးမှ ထပ်စမ်းပါ။

journal.window.export.cancelled.body = မပြီးသေးသည့် မိတ္တူကို ဖယ်ရှားပြီး { $drive } တွင် နေရာလွတ်သွားသည်။

journal.window.export.cancelled.title = ပြင်ဆင်မှု ပယ်ဖျက်ပြီး

journal.window.export.check.again = ပြန်စစ်

journal.window.export.days.count = { $count ->
    *[other] { $count } ရက်
}

journal.window.export.days.formatted = { $quantity ->
       *[other] { $count } ရက်
    }

journal.window.export.disambig.backup = အရန်သိမ်းခြင်း — သတ်မှတ်ချိန်အတိုင်း ကုဒ်ဝှက်ထားသည့် မိတ္တူများ ဆက်သိမ်းသည်။ အရန်မိတ္တူ စာမျက်နှာတွင် ပြင်ဆင်ပါ သို့မဟုတ် ပြန်ယူပါ။

journal.window.export.disambig.export = ထုတ်ယူခြင်း — ဤဂျာနယ်၏ တစ်ကြိမ်သုံး သယ်ယူနိုင်သည့် ZIP ဖိုင်။ ဆက်တင်များနှင့် အထောက်အထားများ ပါသည်။

journal.window.export.disambig.merge = ပေါင်းစည်း: အခြားဂျာနယ်မှ ရက်များ၊ မှတ်သားထားသည့် အရာများ၊ ကဏ္ဍများနှင့် ထည့်သွင်းမှုများကို ဤဂျာနယ်၏ ဆက်တင်များနှင့် ချိတ်ဆက်မှုများကို မပြောင်းဘဲ ဤဂျာနယ်ထဲသို့ ပေါင်းထည့်သည်။ ထည့်သွင်းမှု စာမျက်နှာတွင် စတင်ပါ။

journal.window.export.disambig.summary = ထုတ်ယူမည်လား၊ အရန်သိမ်းမည်လား၊ ပေါင်းစည်းမည်လား။

journal.window.export.drive.journal = ဂျာနယ်ရှိရာ ဒရိုက်ဗ်

journal.window.export.drive.label.journal = ဂျာနယ် ဒရိုက်ဗ်

journal.window.export.drive.label.temp = ဂျာနယ်၏ ယာယီဒရိုက်ဗ်

journal.window.export.drive.temp = ဂျာနယ်၏ ယာယီဒရိုက်ဗ်

journal.window.export.err.checksum.action = ထပ်သိမ်းကြည့်

journal.window.export.err.checksum.body = ဒေါင်းလုဒ်ဖိုင်ကို စစ်ဆေးအတည်ပြု၍ မရသဖြင့် ထိုနေရာရှိ ဖိုင်များကို ယခင်အတိုင်း ထားခဲ့သည်။ ထပ်သိမ်းကြည့်ပါ။

journal.window.export.err.checksum.title = သိမ်းထားသည့်ဖိုင်က ဂျာနယ်နှင့် မကိုက်ပါ

journal.window.export.err.copy.unconfirmed.action = လက်ရှိမိတ္တူ စစ်

journal.window.export.err.copy.unconfirmed.body = ပြင်ဆင်ထားသည့် မိတ္တူတူပင် ဖြစ်ကြောင်း အတည်မပြုနိုင်၍ မပြီးသေးသည့် သိမ်းဆည်းမှုကို ရှင်းလိုက်သည်။ ထိုနေရာတွင် ရှိပြီးသား ဖိုင်များကို ယခင်အတိုင်း ထားခဲ့သည်။ ထပ်မသိမ်းမီ လက်ရှိမိတ္တူကို စစ်ပါ။

journal.window.export.err.copy.unconfirmed.title = ပြင်ဆင်ထားသည့် ဤမိတ္တူကို အတည်မပြုနိုင်ခဲ့ပါ

journal.window.export.err.dest.write.body = ဒရိုက်ဗ်နှင့် ချိတ်ဆက်မှု ပြတ်တောက်သွားသည် သို့မဟုတ် ရေးရန် လက်မခံပါ။ ပြန်ချိတ်ပြီး ထိုနေရာတွင် ထပ်သိမ်းပါ သို့မဟုတ် အခြားနေရာ ရွေးပါ။

journal.window.export.err.dest.write.title = ရွေးထားသည့် ဒရိုက်ဗ်သို့ အပြီး မရေးနိုင်ခဲ့ပါ

journal.window.export.err.erased.body = အမှိုက်ပုံးထဲမှ အရာများကို အပြီးဖျက်ခဲ့၍ ယခင် ပြင်ဆင်ထားသည့် မိတ္တူကို ဖယ်ရှားခဲ့သည်။ အဆင်သင့်ဖြစ်လျှင် မိတ္တူအသစ် ပြင်ဆင်ပါ။

journal.window.export.err.erased.title = အမှိုက်ပုံးမှ အပြီးဖျက်ပြီးနောက် ပြင်ဆင်ထားသည့် မိတ္တူကို ဖယ်ရှားခဲ့သည်

journal.window.export.err.expired.action = မိတ္တူအသစ် ပြင်ဆင်

journal.window.export.err.expired.body = 24 နာရီကြာ မသုံး၍ နေရာလွတ်ရန် ဤမိတ္တူကို ဖယ်ရှားခဲ့သည်။ အဆင်သင့်ဖြစ်လျှင် မိတ္တူအသစ် ပြင်ဆင်ပါ။

journal.window.export.err.expired.title = ပြင်ဆင်ထားသည့် မိတ္တူ သက်တမ်းကုန်ပြီ

journal.window.export.err.generic.body = ပြင်ဆင်မှု ကြားတွင် ပြတ်တောက်သွားသဖြင့် မပြီးသေးသည့် ZIP ဖိုင်ကို မသိမ်းခဲ့ပါ။ ထပ်စမ်းပါ။ ထပ်မံ ရပ်သွားပါက အကူအညီ ရယူပါ။

journal.window.export.err.generic.title = ဤမိတ္တူကို မပြင်ဆင်နိုင်ခဲ့ပါ

journal.window.export.err.no.space.action = စီမံပြီး မီဒီယာမပါသည့် မိတ္တူ ရွေး

journal.window.export.err.no.space.macos = မပြီးသေးသည့် မိတ္တူကို ဖယ်ရှား၍ နေရာလွတ်သွားသည်။ စီမံပြီး မီဒီယာမပါသည့် မိတ္တူကို စမ်းပါ၊ သို့မဟုတ် mac ရှိ ဂျာနယ်အက်ပ်၏ စီမံခန့်ခွဲရေး တာမီနယ်မှ ပြင်ပဒရိုက်ဗ်သို့ တိုက်ရိုက် ထုတ်ယူပါ။

journal.window.export.err.no.space.macos.light = မပြီးသေးသည့် မိတ္တူကို ဖယ်ရှား၍ နေရာလွတ်သွားသည်။ { $drive } တွင် နေရာလွတ်အောင်လုပ်ပါ၊ သို့မဟုတ် mac ရှိ ဂျာနယ်အက်ပ်၏ စီမံခန့်ခွဲရေး တာမီနယ်မှ ပြင်ပဒရိုက်ဗ်သို့ တိုက်ရိုက် ထုတ်ယူပါ။

journal.window.export.err.no.space.other = မပြီးသေးသည့် မိတ္တူကို ဖယ်ရှား၍ နေရာလွတ်သွားသည်။ စီမံပြီး မီဒီယာမပါသည့် မိတ္တူကို စမ်းပါ၊ သို့မဟုတ် ဂျာနယ်ရှိ ကွန်ပျူတာ၏ တာမီနယ်မှ ပြင်ပဒရိုက်ဗ်သို့ တိုက်ရိုက် ထုတ်ယူပါ။

journal.window.export.err.no.space.other.light = မပြီးသေးသည့် မိတ္တူကို ဖယ်ရှား၍ နေရာလွတ်သွားသည်။ { $drive } တွင် နေရာလွတ်အောင်လုပ်ပါ၊ သို့မဟုတ် ဂျာနယ်ရှိ ကွန်ပျူတာ၏ တာမီနယ်မှ ပြင်ပဒရိုက်ဗ်သို့ တိုက်ရိုက် ထုတ်ယူပါ။

journal.window.export.err.no.space.title = { $drive } တွင် နေရာကုန်သွားသည်

journal.window.export.err.revoked.body = ဂျာနယ်က ဤစက်ကို လက်မခံတော့၍ လွှဲပြောင်းမှု ရပ်သွားပြီး ပြင်ဆင်ထားသည့် မိတ္တူကို ဖယ်ရှားခဲ့သည်။ ဤစက်ကို ပြန်တွဲချိတ်ပြီး မိတ္တူအသစ် ပြင်ဆင်ပါ။

journal.window.export.err.revoked.title = ဤစက်က ဂျာနယ်ကို ချိတ်ဆက်မရပါ

journal.window.export.err.source.changed.action = ထပ်ပြင်ဆင်

journal.window.export.err.source.changed.body = ချုံ့၍ မပြီးမီ ဂျာနယ်ထဲတွင် အပြောင်းအလဲ ဖြစ်ခဲ့၍ မပြီးသေးသည့် ZIP ဖိုင်ကို မသိမ်းခဲ့ပါ။ ထပ်ပြင်ဆင်ကြည့်ပါ။

journal.window.export.err.source.changed.title = ချုံ့နေစဉ် ဂျာနယ် ပြောင်းသွားသည်

journal.window.export.files.count = { $count ->
    *[other] ဖိုင် { $count } ဖိုင်
}

journal.window.export.files.formatted = { $quantity ->
       *[other] ဖိုင် { $count } ဖိုင်
    }

journal.window.export.measuring.initial = သင့်ဂျာနယ်ကို ရေတွက်နေသည်။ ကြီးမားပါက အချိန်အတန်ကြာနိုင်သည်။

journal.window.export.mode.full.label = မိတ္တူအပြည့်

journal.window.export.mode.full.restore = ဤမိတ္တူမှ ပြန်ယူလျှင် ဂျာနယ်ကို ယခုအတိုင်း ပြန်ရမည်။ ဤဂျာနယ်ထဲရှိ အသံဖိုင်များကို ဖွင့်ခြင်းနှင့် ပြန်စီမံလုပ်ဆောင်ခြင်းလည်း ပါသည်။

journal.window.export.mode.full.summary = ဤဂျာနယ်တွင် လက်ရှိရှိသမျှ — ရက်များ၊ အနှစ်ချုပ်များ၊ မှတ်သားထားသည့် အရာများ၊ ကဏ္ဍများ၊ အသံမှ ကူးထားသည့်စာများ၊ မူရင်း အသံနှင့် ဗီဒီယို၊ ဓာတ်ပုံများ၊ ထည့်သွင်းမှုများ၊ ဆက်တင်များနှင့် အထောက်အထားများ။

journal.window.export.mode.group.label = မိတ္တူ အမျိုးအစား

journal.window.export.mode.light.label = စီမံပြီး မီဒီယာ မပါ

journal.window.export.mode.light.restore = ချန်ထားသည်များကို အရန်မိတ္တူတွင်ပါ သိမ်းထားမှသာ ဖွင့်နိုင် သို့မဟုတ် ပြန်စီမံလုပ်ဆောင်နိုင်မည်။

journal.window.export.mode.light.summary = ဂျာနယ်က စီမံလုပ်ဆောင်ပြီးသည့် အသံနှင့် ဗီဒီယိုများကို ချန်ထားသည်။ ဆက်တင်များနှင့် အထောက်အထားများ အပါအဝင် အခြားအရာအားလုံး ဆက်ပါရှိသည်။

journal.window.export.mode.needs.space = နေရာ ပိုလိုသည်

journal.window.export.mode.savings = စီမံလုပ်ဆောင်ပြီးသည့် အသံနှင့် ဗီဒီယို { $size } ကို ချန်ထားမည်

journal.window.export.move.step1 = ဤမိတ္တူကို သိမ်းပါ သို့မဟုတ် ဒေါင်းလုဒ်လုပ်ပါ။ ပြီးကြောင်း အတည်ပြုပါ။ အပ်ဒိတ်လုပ်ထားသည့် solstone အက်ပ်များတွင် "မိတ္တူ သိမ်း…" ကို သုံးလျှင် အက်ပ်က စစ်ပေးသည်။ အခြားနည်းဖြင့် သိမ်းထားလျှင် SHA-256 စစ်ဆေးတန်ဖိုးကို စစ်ပါ။

journal.window.export.move.step2 = ဂျာနယ်အသစ် မစမီ ဂျာနယ်အဟောင်းကို ရပ်ပါ။ နှစ်ခုလုံးကို တစ်ချိန်တည်း မလည်ပတ်ပါနှင့်။

journal.window.export.move.step3 = ကွန်ပျူတာအသစ်တွင် ZIP ဖိုင်ကို ဖြည်ပါ။ ဂျာနယ် ပြင်ဆင်ချိန်တွင် ထိုဖိုင်တွဲကို ရွေးပါ။ မကြာသေးသည့် ရက်အချို့နှင့် ကွန်ရက်၊ အရန်သိမ်းမှု အခြေအနေကို စစ်ပါ။

journal.window.export.move.step4 = ဂျာနယ်အသစ် ပုံမှန်လည်ပတ်လာလျှင် ယာယီ ZIP ဖိုင်ကို ဖျက်ပြီး မိတ္တူအဟောင်းကို အသုံးရပ်ပါ။

journal.window.export.move.summary = ဂျာနယ်ကို ကွန်ပျူတာအသစ်သို့ ရွှေ့မည်လား။

journal.window.export.offload.degraded.body = အသံနှင့် မျက်နှာပြင် ဖိုင်အဟောင်းအချို့သည် သင့်အရန်မိတ္တူတွင်သာ ရှိပြီး ဤ ZIP ဖိုင်တွင် မပါခြင်း ဖြစ်နိုင်သည်။ သင့်အရန်မိတ္တူကို ဆက်သိမ်းထားပြီး ဤဂျာနယ်ကို အသုံးမရပ်မီ အကူအညီ ရယူပါ။

journal.window.export.offload.degraded.title = မီဒီယာ ရွှေ့သိမ်းမှု ရွှေ့ခဲ့သည့် အရာများ၏ မှတ်တမ်းအပြည့်အစုံကို ဖတ်၍ မရပါ

journal.window.export.offload.healthy.body = ရွှေ့သိမ်းထားသည့် အသံနှင့် မျက်နှာပြင် ဖိုင် { $size } က ဤဂျာနယ်ထဲတွင် မရှိသလို ဤ ZIP ဖိုင်တွင်လည်း ပါမည်မဟုတ်ပါ။ အရန်သိမ်း ဆက်တင်များနှင့် ရွှေ့သိမ်းမှုမှတ်တမ်း ပါသည်။ အရန်မိတ္တူနှင့် ပြန်ရယူကီး ရှိပါက ပြန်ယူထားသည့် ဂျာနယ်က ထိုရက်များကို ပြန်ယူနိုင်သည်။

journal.window.export.offload.healthy.link = အရန်မိတ္တူမှ ရက်များကို ဦးစွာ ပြန်ယူ

journal.window.export.offload.healthy.title = အသံနှင့် မျက်နှာပြင် ဖိုင်အဟောင်း { $days } စာက အရန်မိတ္တူတွင်သာ ရှိသည်

journal.window.export.offload.paused.body = ရွှေ့သိမ်းထားသည့် အသံနှင့် မျက်နှာပြင် ဖိုင် { $size } က ဤဂျာနယ်ထဲတွင် မရှိသလို ဤ ZIP ဖိုင်တွင်လည်း ပါမည်မဟုတ်ပါ။ အရန်သိမ်းခြင်း ခေတ္တရပ်ထားသည်။ ဤဂျာနယ်ကို အသုံးမရပ်မီ အရန်သိမ်းခြင်း ဆက်လုပ်ပါ သို့မဟုတ် အရန်မိတ္တူကို စစ်ပါ။

journal.window.export.offload.paused.title = အသံနှင့် မျက်နှာပြင် ဖိုင်အဟောင်း { $days } စာက ခေတ္တရပ်ထားသည့် အရန်မိတ္တူတွင်သာ ရှိသည်

journal.window.export.offload.unreachable.body = ရွှေ့သိမ်းထားသည့် အသံနှင့် မျက်နှာပြင် ဖိုင် { $size } က ဤဂျာနယ်ထဲတွင် မရှိသလို ဤ ZIP ဖိုင်တွင်လည်း ပါမည်မဟုတ်ပါ။ ယခု အရန်မိတ္တူကို ချိတ်ဆက် မရပါ။ ဤဂျာနယ်ကို အသုံးမရပ်မီ အရန်မိတ္တူကို စစ်ပါ။

journal.window.export.offload.unreachable.title = အသံနှင့် မျက်နှာပြင် ဖိုင်အဟောင်း { $days } စာက ချိတ်ဆက်၍ မရသည့် အရန်မိတ္တူတွင်သာ ရှိသည်

journal.window.export.open.backup = အရန်မိတ္တူ ဖွင့်

journal.window.export.preparing.background = ဂျာနယ်က ဤမိတ္တူကို နောက်ကွယ်တွင် ပြင်ဆင်နေသည်။ ဤဝင်းဒိုးကို ပိတ်နိုင်သည်၊ သို့မဟုတ် ဤစာမျက်နှာမှ ထွက်ပြီး အသင့်ဖြစ်ချိန် ပြန်လာနိုင်သည်။

journal.window.export.preparing.cancel = ပြင်ဆင်မှု ပယ်ဖျက်

journal.window.export.preparing.cancelling = ပယ်ဖျက်ပြီး နေရာလွတ်အောင် လုပ်နေသည်…

journal.window.export.preparing.full = မိတ္တူအပြည့် ပြင်ဆင်နေသည်

journal.window.export.preparing.light = စီမံပြီး မီဒီယာမပါသည့် မိတ္တူ ပြင်ဆင်နေသည်

journal.window.export.preparing.progress = { $total } အနက် { $done } ချုံ့ပြီး · { $files_total } အနက် { $files_done }

journal.window.export.preparing.scanning = မချုံ့မီ ဂျာနယ်ကို စစ်နေသည်…

journal.window.export.preparing.verifying = ပြင်ဆင်ထားသည့် မိတ္တူကို စစ်နေသည်…

journal.window.export.ready.changed.body = ဤမိတ္တူကို ဒေါင်းလုဒ်လုပ်နိုင်ဆဲ ဖြစ်သည်။ သို့မဟုတ် အသစ်ပြင်ဆင်ရန် ဤမိတ္တူကို စွန့်ပစ်နိုင်သည်။

journal.window.export.ready.changed.title = ဤမိတ္တူကို ပြင်ဆင်ပြီးနောက် ဂျာနယ် ပြောင်းသွားသည်

journal.window.export.ready.checksum.copied = ကူးယူပြီး

journal.window.export.ready.checksum.copy = စစ်ဆေးတန်ဖိုး ကူးယူ

journal.window.export.ready.contents.full = ပါဝင်သည့်အရာများ — { $days }၊ { $files }၊ ဤဂျာနယ်၏ မူရင်း အသံနှင့် ဗီဒီယို၊ ဓာတ်ပုံများ၊ သိမ်းထားသည့် ထည့်သွင်းမှုများ၊ ဆက်တင်များနှင့် အထောက်အထားများ။

journal.window.export.ready.contents.light = ပါဝင်သည့်အရာများ — { $days }၊ { $files }၊ အသံမှ ကူးထားသည့်စာများ၊ အနှစ်ချုပ်များ၊ ဓာတ်ပုံများ၊ သိမ်းထားသည့် ထည့်သွင်းမှုများ၊ မစီမံရသေးသည့် မီဒီယာ၊ ဆက်တင်များနှင့် အထောက်အထားများ။ ချန်ထားသည်မှာ စီမံပြီး အသံနှင့် ဗီဒီယို { $omitted_size } ({ $omitted_files }) ဖြစ်သည်။

journal.window.export.ready.contents.summary = ဤမိတ္တူတွင် ပါသည်များကို စစ်

journal.window.export.ready.credentials = ဤမိတ္တူတွင် ဆက်တင်များနှင့် အထောက်အထားများ ပါသည်။ သိမ်းထားသည့်ဖိုင်ကို သီးသန့်ကီးကဲ့သို့ ထိန်းသိမ်းပြီး သိမ်းပြီးသည်နှင့် ပြင်ဆင်ထားသည့် မိတ္တူကို စွန့်ပစ်ပါ။ 24 နာရီကြာ အသုံးမပြုသည့် မိတ္တူကို အလိုအလျောက် ဖယ်ရှားမည်။

journal.window.export.ready.discard = မိတ္တူ စွန့်ပစ်

journal.window.export.ready.discard.active = ဒေါင်းလုဒ်လုပ်နေဆဲ ဖြစ်သည်။ မစွန့်ပစ်မီ လွှဲပြောင်းမှုကို ဦးစွာ ရပ်ပါ သို့မဟုတ် ပြီးသည်အထိ စောင့်ပါ။

journal.window.export.ready.discard.keep = ဆက်သိမ်းထား

journal.window.export.ready.discard.prompt = ပြင်ဆင်ထားသည့် ဤမိတ္တူကို စွန့်ပစ်ပြီး { $drive } တွင် { $size } လွတ်အောင် လုပ်မည်လား။

journal.window.export.ready.discarded.body = { $drive } တွင် { $size } လွတ်သွားသည်။

journal.window.export.ready.discarded.title = ပြင်ဆင်ထားသည့် မိတ္တူကို စွန့်ပစ်ပြီး

journal.window.export.ready.download = မိတ္တူ ဒေါင်းလုဒ်လုပ်

journal.window.export.ready.meta = { $mode } · { $size } · { $when } တွင် ပြင်ဆင်ခဲ့သည်

journal.window.export.ready.save = မိတ္တူ သိမ်း…

journal.window.export.ready.title = မိတ္တူ အသင့်ဖြစ်ပြီ

journal.window.export.space.both.macos = { $drive } တွင် { $free } လွတ်နေသည်။ မိတ္တူအသေးကို ပြင်ဆင်ရန်ပင် { $light } ခန့် လိုသည်။ { $drive } တွင် နေရာလွတ်အောင်လုပ်ပါ။ သို့မဟုတ် mac ရှိ ဂျာနယ်အက်ပ်၏ စီမံခန့်ခွဲရေး တာမီနယ်မှ ပြင်ပဒရိုက်ဗ်သို့ တိုက်ရိုက် ထုတ်ယူပါ။

journal.window.export.space.both.other = { $drive } တွင် { $free } လွတ်နေသည်။ မိတ္တူအသေးကို ပြင်ဆင်ရန်ပင် { $light } ခန့် လိုသည်။ { $drive } တွင် နေရာလွတ်အောင်လုပ်ပါ။ သို့မဟုတ် ဂျာနယ်ရှိ ကွန်ပျူတာ၏ တာမီနယ်မှ ပြင်ပဒရိုက်ဗ်သို့ တိုက်ရိုက် ထုတ်ယူပါ။

journal.window.export.space.both.title = { $drive } တွင် နေရာလွတ် မလောက်ပါ

journal.window.export.space.choose.another = အခြားနေရာ ရွေး

journal.window.export.space.cli.macos = ဂျာနယ် လည်ပတ်နေသည့် mac ပေါ်ရှိ ဂျာနယ်အက်ပ်၏ ဂျာနယ်မီနူးတွင် "စီမံခန့်ခွဲရေး တာမီနယ် ဖွင့်" ကို ရွေးပြီး ဤအမိန့်ကို သုံးပါ။ ဂျာနယ်ရှိ ကွန်ပျူတာတွင် ဒုတိယမိတ္တူ မပြင်ဆင်ဘဲ ပြင်ပဒရိုက်ဗ်သို့ တိုက်ရိုက် ရေးပေးမည်။

journal.window.export.space.cli.other = ဂျာနယ် လည်ပတ်နေသည့် ကွန်ပျူတာ၏ တာမီနယ်တွင် ဤအမိန့်ကို သုံးပါ။ ဂျာနယ်ရှိ ကွန်ပျူတာတွင် ဒုတိယမိတ္တူ မပြင်ဆင်ဘဲ ပြင်ပဒရိုက်ဗ်သို့ တိုက်ရိုက် ရေးပေးမည်။

journal.window.export.space.cli.summary = ပြင်ပဒရိုက်ဗ်သို့ တိုက်ရိုက် ထုတ်ယူ

journal.window.export.space.device.desktop.body = ဤမိတ္တူသည် { $needed } ရှိပြီး ထိုဒရိုက်ဗ်တွင် { $free } လွတ်နေသည်။ အခြားဒရိုက်ဗ် ရွေးပါ၊ သို့မဟုတ် စီမံပြီး မီဒီယာမပါသည့် မိတ္တူ ({ $light }) ပြင်ဆင်ပါ။

journal.window.export.space.device.desktop.body.light = ဤမိတ္တူသည် { $needed } ရှိပြီး ထိုဒရိုက်ဗ်တွင် { $free } လွတ်နေသည်။ နေရာပိုလွတ်သည့် အခြားဒရိုက်ဗ်ကို ရွေးပါ။

journal.window.export.space.device.desktop.title = ရွေးထားသည့် ဒရိုက်ဗ်တွင် နေရာလွတ် မလောက်ပါ

journal.window.export.space.device.mobile.body = ဤမိတ္တူသည် { $needed } ရှိပြီး ဤစက်တွင် { $free } လွတ်နေသည်။ စီမံပြီး မီဒီယာမပါသည့် မိတ္တူ ({ $light }) ရွေးပါ၊ ပြင်ပဒရိုက်ဗ်သို့ သိမ်းပါ သို့မဟုတ် ကွန်ပျူတာမှ ဒေါင်းလုဒ်လုပ်ပါ။

journal.window.export.space.device.mobile.body.light = ဤမိတ္တူသည် { $needed } ရှိပြီး ဤစက်တွင် { $free } လွတ်နေသည်။ နေရာလွတ်အောင်လုပ်ပါ၊ ပြင်ပဒရိုက်ဗ်သို့ သိမ်းပါ သို့မဟုတ် ကွန်ပျူတာမှ ဒေါင်းလုဒ်လုပ်ပါ။

journal.window.export.space.device.mobile.title = ဤစက်တွင် နေရာလွတ် မလောက်ပါ

journal.window.export.space.ok = { $drive } တွင် { $free } လွတ်သည် · မိတ္တူပြင်ဆင်ရန် { $needed } ခန့် လိုသည်

journal.window.export.space.switch.light = စီမံပြီး မီဒီယာမပါသည့် မိတ္တူ ရွေး

journal.window.export.space.tight.macos = မိတ္တူအပြည့် ပြင်ဆင်ရန် { $drive } တွင် { $needed } ခန့် လိုပြီး { $free } လွတ်နေသည်။ ဤနေရာတွင် စီမံပြီး မီဒီယာမပါသည့် မိတ္တူ ({ $light }) ပြင်ဆင်နိုင်သည်။ သို့မဟုတ် mac ရှိ ဂျာနယ်အက်ပ်၏ စီမံခန့်ခွဲရေး တာမီနယ်မှ မိတ္တူအပြည့်ကို ပြင်ပဒရိုက်ဗ်သို့ တိုက်ရိုက် ရေးနိုင်သည်။

journal.window.export.space.tight.other = မိတ္တူအပြည့် ပြင်ဆင်ရန် { $drive } တွင် { $needed } ခန့် လိုပြီး { $free } လွတ်နေသည်။ ဤနေရာတွင် စီမံပြီး မီဒီယာမပါသည့် မိတ္တူ ({ $light }) ပြင်ဆင်နိုင်သည်။ သို့မဟုတ် ဂျာနယ်ရှိ ကွန်ပျူတာ၏ တာမီနယ်မှ မိတ္တူအပြည့်ကို ပြင်ပဒရိုက်ဗ်သို့ တိုက်ရိုက် ရေးနိုင်သည်။

journal.window.export.space.tight.title = မိတ္တူအပြည့်အတွက် { $drive } တွင် နေရာလွတ် မလောက်ပါ

journal.window.export.subtitle = ဆက်သိမ်းထားရန် သို့မဟုတ် အခြားကွန်ပျူတာသို့ ရွှေ့ရန် ဂျာနယ်၏ သယ်ယူနိုင်သည့် ZIP ဖိုင်ကို ပြင်ဆင်ပါ။

journal.window.export.title = ထုတ်ယူ

journal.window.export.transfer.awake = သိမ်းနေစဉ် ဤကွန်ပျူတာ အိပ်စက်မုဒ်သို့ မဝင်အောင် ထားနေသည်။

journal.window.export.transfer.cancel = သိမ်းခြင်း ပယ်ဖျက်

journal.window.export.transfer.cleanup.body = သိမ်းထားသည့် မိတ္တူကို စစ်ဆေးအတည်ပြုပြီးပါပြီ။ ပြင်ဆင်ထားသည့် မိတ္တူကို ဖယ်ရှားလျှင် ဒစ်နေရာ လွတ်သွားပြီး အထောက်အထားမိတ္တူ အပိုကိုပါ ဖယ်ရှားမည်။

journal.window.export.transfer.cleanup.discard = ပြင်ဆင်ထားသည့် မိတ္တူ စွန့်ပစ်

journal.window.export.transfer.cleanup.keep = 24 နာရီ သိမ်းထား

journal.window.export.transfer.cleanup.title = { $drive } တွင် { $size } ကို ယခု လွတ်အောင် လုပ်မည်လား။

journal.window.export.transfer.destination = သိမ်းမည့်နေရာ — { $dest }

journal.window.export.transfer.handed.body = သိမ်းပြီးကြောင်း Files အက်ပ်တွင် စစ်ပါ။ နေရာလွတ်ရန် ပြင်ဆင်ထားသည့် မိတ္တူကို ဤနေရာတွင် စွန့်ပစ်ပါ။

journal.window.export.transfer.handed.provider.body = သိမ်းပြီးကြောင်း ထိုနေရာတွင် စစ်ပါ။ နေရာလွတ်ရန် ပြင်ဆင်ထားသည့် မိတ္တူကို ဤနေရာတွင် စွန့်ပစ်ပါ။

journal.window.export.transfer.handed.provider.title = မိတ္တူကို ရွေးထားသည့်နေရာသို့ လွှဲပေးပြီး

journal.window.export.transfer.handed.title = မိတ္တူကို Files သို့ လွှဲပေးပြီး

journal.window.export.transfer.mobile.keep.open = ပမာဏများစွာ လွှဲပြောင်းနေစဉ် solstone အက်ပ်ကို ဖွင့်ထားပါ၊ သို့မဟုတ် ခေတ္တရပ်ပြီး နောက်မှ ဆက်လုပ်ပါ။

journal.window.export.transfer.pause = ခဏရပ်

journal.window.export.transfer.paused.body = { $total } အနက် { $done } ကို ယခုထိ သိမ်းပြီးပါပြီ။ ဤစက်တွင် လုပ်ပြီးသမျှကို သိမ်းထားပြီး ရပ်ခဲ့သည့်နေရာမှ ဆက်လုပ်မည်။

journal.window.export.transfer.paused.disconnected = ဂျာနယ်နှင့် ချိတ်ဆက်မှု ပြတ်သွားသည်။ ပြန်ချိတ်ဆက်ပြီးသည့်အခါ "လွှဲပြောင်းမှု ဆက်လုပ်" ကို ရွေးပါ။

journal.window.export.transfer.paused.relay = ရီလေးသို့ ပြောင်းသွားသည်။ စက်တွင်းကွန်ရက်ပြင်ပတွင် ပမာဏများစွာ လွှဲပြောင်းရန် ပိုကြာသည်။

journal.window.export.transfer.paused.title = လွှဲပြောင်းမှု ခေတ္တရပ်ထားသည်

journal.window.export.transfer.progress.lan = { $total } အနက် { $done } · { $rate } · စက်တွင်းကွန်ရက်မှတစ်ဆင့်

journal.window.export.transfer.progress.plain = { $total } အနက် { $done }

journal.window.export.transfer.progress.relay = { $total } အနက် { $done } · { $rate } · ရီလေးမှတစ်ဆင့်

journal.window.export.transfer.resume = လွှဲပြောင်းမှု ဆက်လုပ်

journal.window.export.transfer.reveal.explorer = File Explorer တွင် ပြ

journal.window.export.transfer.reveal.files = Files တွင် ပြ

journal.window.export.transfer.reveal.finder = Finder တွင် ပြ

journal.window.export.transfer.rolling = လွှဲပြောင်းနေစဉ် ဤမိတ္တူက အသင့် ဆက်ရှိနေမည်။

journal.window.export.transfer.saved.body = { $size } ကို သိမ်းပြီး ဂျာနယ်၏ စစ်ဆေးတန်ဖိုးနှင့် တိုက်စစ် အတည်ပြုထားသည်။

journal.window.export.transfer.saved.title = မိတ္တူကို သိမ်းပြီး စစ်ဆေးအတည်ပြုပြီး

journal.window.export.transfer.saving.computer = ဤကွန်ပျူတာသို့ သိမ်းနေသည်

journal.window.export.transfer.saving.device = ဤစက်သို့ သိမ်းနေသည်

journal.window.export.transfer.saving.mac = ဤ mac သို့ သိမ်းနေသည်

journal.window.export.transfer.verifying = သိမ်းထားသည့် ဖိုင်ကို စစ်နေသည်…

journal.window.handoff.sme.already.enabled.detail = solstone.me ဖွင့်ထားပြီးဖြစ်သည်

journal.window.handoff.sme.consent.link.prepare.failed.detail = solstone.me စဖွင့်၍ မရခဲ့ပါ။ ထပ်စမ်းပါ။

journal.window.handoff.sme.outcome.guidance.expired = 15 မိနစ်ခန့်အတွင်း တောင်းဆိုမှုကို ခွင့်မပြုခဲ့ပါ။ အဆင်သင့်ဖြစ်လျှင် solstone.me ကို ထပ်ဖွင့်ပါ။

journal.window.handoff.sme.outcome.guidance.local.error = ဤကွန်ပျူတာတွင် solstone.me ဖွင့်ခြင်း အပြီးမသတ်နိုင်ခဲ့ပါ။ ထပ်စမ်းပါ။

journal.window.handoff.sme.outcome.guidance.malformed = services.solstone.app မှ တုံ့ပြန်ချက်ကို ဤကွန်ပျူတာက နားမလည်ပါ။ ခဏနေ ထပ်စမ်းပါ။

journal.window.handoff.sme.outcome.guidance.needs.subscription = ဝန်ဆောင်မှုစာမျက်နှာတွင် အပြီးဖွင့်ပြီးမှ ဤနေရာသို့ ပြန်လာကာ solstone.me ကို ထပ်ဖွင့်ပါ။

journal.window.handoff.sme.outcome.guidance.network.error = services.solstone.app ကို ချိတ်ဆက်၍ မရပါ။ ဤကွန်ပျူတာ၏ ချိတ်ဆက်မှုကို စစ်ပြီး ထပ်စမ်းပါ။

journal.window.handoff.sme.outcome.guidance.revoked = အဆင်သင့်ဖြစ်လျှင် ထပ်စမ်းပါ။

journal.window.handoff.spl.outcome.guidance.expired = ဤဖွင့်သုံးရန်လင့်ခ် အလုပ်မလုပ်တော့ပါ။ ဖွင့်သုံးခြင်းကို အစမှ ပြန်စပါ။

journal.window.handoff.spl.outcome.guidance.local.error = စက်တွင်း ဝန်ဆောင်မှု အခြေအနေကို ရေးမရပါ။ ဂျာနယ်၏ ခွင့်ပြုချက်များကို စစ်ပြီး ထပ်စမ်းပါ။

journal.window.handoff.spl.outcome.guidance.malformed = ဝန်ဆောင်မှု တုံ့ပြန်ချက်ကို နားမလည်ပါ။ solstone ကို အပ်ဒိတ်လုပ်ပြီး ထပ်စမ်းပါ။

journal.window.handoff.spl.outcome.guidance.network.error = ဝန်ဆောင်မှုကို ချိတ်ဆက်၍ မရပါ။ ကွန်ရက် ချိတ်ဆက်နိုင်မနိုင် စစ်ပြီး ထပ်စမ်းပါ။

journal.window.handoff.spl.outcome.guidance.pending = တောင်းဆိုချက် ပြီးဆုံးနေစဉ် ခွင့်ပြုချက် စာမျက်နှာကို ဖွင့်ထားပါ။

journal.window.handoff.spl.outcome.guidance.relay.identity.conflict = ဤဂျာနယ်ကို အခြားအထောက်အထားဖြင့် ပြင်ဆင်ထားပြီး ဖြစ်သည်။ ပြန်သတ်မှတ်ရန် အကူအညီဌာနကို ဆက်သွယ်ပြီး ထပ်စမ်းပါ။

journal.window.handoff.spl.outcome.guidance.relay.rotation.unsupported = ဤဂျာနယ်၏ လုံခြုံရေးကီး ပြောင်းသွားပြီး အလိုအလျောက် ပြန်မှတ်ပုံတင်၍ မရသေးပါ။ အကူအညီဌာနကို ဆက်သွယ်ပါ။

journal.window.handoff.spl.outcome.guidance.relay.unavailable = သီးသန့်ကွန်ရက် ဝန်ဆောင်မှုကို ယခု မသုံးနိုင်ပါ။ ခဏနေ ထပ်စမ်းပါ။

journal.window.handoff.spl.outcome.guidance.revoked = သဘောတူခွင့်ပြုချက် မပေးခဲ့ပါ။ အဆင်သင့်ဖြစ်လျှင် ကနဦး စီစဉ်သတ်မှတ်မှုအသစ် စတင်ပါ။

journal.window.handoff.spl.private.link.already.enabled.detail = သီးသန့်ကွန်ရက်ကို ဖွင့်ထားပြီး ဖြစ်သည်

journal.window.handoff.spl.private.link.consent.link.prepare.failed.detail = သဘောတူခွင့်ပြုရန် လင့်ခ်ကို မပြင်ဆင်နိုင်ခဲ့ပါ

journal.window.handoff.spl.relay.rejected.with.status = ရီလေးက သီးသန့်ကွန်ရက်ကို အပြီးသတ် မပြင်ဆင်နိုင်ခဲ့ပါ (အမှား { $http_status })။

journal.window.handoff.spp.expired = လျှို့ဝှက် စီမံလုပ်ဆောင်မှု မဖွင့်ရသေးပါ။ ဘရောက်ဇာတွင် အပြီးမလုပ်မီ ဖွင့်ရန်လင့်ခ် သက်တမ်းကုန်သွားသည်။ အစမှစရန် ထပ်ဖွင့်ပါ။

journal.window.handoff.spp.local.error = လျှို့ဝှက် စီမံလုပ်ဆောင်မှု မဖွင့်ရသေးပါ။ ဂျာနယ်က ဆက်တင်ကို မသိမ်းနိုင်ခဲ့ပါ။ ထပ်ဖွင့်ပါ။

journal.window.handoff.spp.malformed = လျှို့ဝှက် စီမံလုပ်ဆောင်မှု မဖွင့်ရသေးပါ။ ဝန်ဆောင်မှုစာမျက်နှာမှ တုံ့ပြန်ချက်ကို ဂျာနယ်က ဖတ်မရပါ။ ထပ်ဖွင့်ပါ။ ဆက်ဖြစ်နေလျှင် ဂျာနယ်ကို အပ်ဒိတ်လုပ်ပါ။

journal.window.handoff.spp.network.error = လျှို့ဝှက် စီမံလုပ်ဆောင်မှု မဖွင့်ရသေးပါ။ ဂျာနယ်က ဝန်ဆောင်မှုစာမျက်နှာကို ချိတ်ဆက်မရပါ။ ဂျာနယ်ရှိသည့် ကွန်ပျူတာ၏ ချိတ်ဆက်မှုကို စစ်ပြီး ထပ်ဖွင့်ပါ။

journal.window.handoff.spp.not.verified = ဟာ့ဒ်ဝဲ မှန်ကန်ကြောင်း သက်သေပြချက်ကို မစစ်ဆေးရသေးပါ။ စစ်ဆေးပြီးမှ စဉ်းစားမှု လုပ်ဆောင်နိုင်မည်။

journal.window.handoff.spp.pending = ဘရောက်ဇာတွင် ဖွင့်ခြင်းကို အပြီးသတ်ပါ။

journal.window.handoff.spp.revoked = လျှို့ဝှက် စီမံလုပ်ဆောင်မှု မဖွင့်ရသေးပါ။ အဆင်သင့်ဖြစ်လျှင် ထပ်ဖွင့်ပါ။

journal.window.import.accessible.label.notebook = မှတ်စုစာအုပ်

journal.window.import.accessible.name.choose.file.to.upload = အပ်လုဒ်တင်မည့် ဖိုင်ရွေး

journal.window.import.accessible.name.close = ပိတ်

journal.window.import.accessible.name.filter.by.month = လအလိုက် စစ်ထုတ်

journal.window.import.answer.yes = ဟုတ်ကဲ့

journal.window.import.apple.export.too.large = ထုတ်ယူထားသည့်ဖိုင်သည် ဤစာမျက်နှာတွင် တင်နိုင်သည့် အများဆုံး 4.3 { $slot1 } ထက် ကြီးသည်။ ဤအမိန့်ကို သုံးပါ။ { $slot2 }

journal.window.import.apple.words.cancel.cancel = ပယ်ဖျက်

journal.window.import.apple.words.keeps.running.this.keeps.running.if.you.close = ဤစာမျက်နှာကို ပိတ်လျှင်လည်း ဆက်လုပ်နေမည်။ မှတ်တမ်းရှည်လျှင် တစ်နာရီနှင့်အထက် ကြာနိုင်သည်။

journal.window.import.apple.words.reading.reading.your.export = ထုတ်ယူထားသည့်ဖိုင်ကို ဖတ်နေသည်…

journal.window.import.body.facet.apple.ask.make.body = ကိုယ်လက်လေ့ကျင့်ခန်း၊ အိပ်စက်မှုနှင့် အခြား ခန္ဓာကိုယ်ဆိုင်ရာ အချက်အလက်များအတွက် ခန္ဓာကိုယ်ကဏ္ဍ ဖန်တီးမည်လား။

journal.window.import.body.facet.apple.ask.named = ကိုယ်လက်လေ့ကျင့်ခန်း၊ အိပ်စက်မှုနှင့် အခြား ခန္ဓာကိုယ်ဆိုင်ရာ အချက်အလက်များကို { $facet_name } ဟု အမည်ပေးထားသည့် ကဏ္ဍတွင် သိမ်းမည်လား။

journal.window.import.body.facet.apple.ask.unmute = ခန္ဓာကိုယ်ကဏ္ဍကို ရပ်နားထားသည်။ ကိုယ်လက်လေ့ကျင့်ခန်း၊ အိပ်စက်မှုနှင့် အခြား ခန္ဓာကိုယ်ဆိုင်ရာ အချက်အလက်များအတွက် ပြန်ဖွင့်မည်လား။

journal.window.import.body.facet.apple.files.named = ဤထုတ်ယူဖိုင်ထဲရှိ အားလုံးကို လုပ်ဆောင်ချက်စာမျက်နှာတွင် ရှိပြီးသားများ အပါအဝင် { $facet_name } အောက်တွင် စာရင်းသွင်းထားမည်။ ထိုအထဲမှ အများဆုံး မည်မျှ ရွှေ့နိုင်သည်ကို အစမ်းကြည့်ချက်တွင် ဖော်ပြထားသည်။

journal.window.import.body.facet.apple.no.means = ငြင်းပယ်ပါက ကိုယ်လက်လေ့ကျင့်ခန်းအသစ်များနှင့် အိပ်စက်မှုအသစ်များကို လုပ်ဆောင်ချက်စာမျက်နှာတွင် မဖော်ပြသလို အချို့ကဏ္ဍများသာ ကြည့်ခွင့်ရှိသည့် အေးဂျင့်များလည်း မမြင်ရပါ။ ရှာဖွေမှုနှင့် ခန္ဓာကိုယ် စာမျက်နှာတွင် ဆက်မြင်ရမည်။

journal.window.import.body.facet.apple.none.hint = ဤထည့်သွင်းမှုမှ ကိုယ်လက်လေ့ကျင့်ခန်းအသစ်များနှင့် အိပ်စက်မှုအသစ်များကို လုပ်ဆောင်ချက်စာမျက်နှာတွင် မဖော်ပြသလို အချို့ကဏ္ဍများသာ ကြည့်ခွင့်ရှိသည့် အေးဂျင့်များလည်း မမြင်ရပါ။ ရှာဖွေမှုနှင့် ခန္ဓာကိုယ် စာမျက်နှာတွင် ဆက်မြင်ရမည်။

journal.window.import.body.facet.shared.answer.failed = အဖြေကို မသိမ်းနိုင်ခဲ့ပါ။ ထပ်စမ်းပါ။

journal.window.import.body.facet.shared.ask.make.body = ကိုယ်လက်လေ့ကျင့်ခန်းများအတွက် ခန္ဓာကိုယ်ကဏ္ဍ ဖန်တီးမည်လား။

journal.window.import.body.facet.shared.ask.named = ကိုယ်လက်လေ့ကျင့်ခန်းများကို { $facet_name } ဟု အမည်ပေးထားသည့် ကဏ္ဍတွင် သိမ်းမည်လား။

journal.window.import.body.facet.shared.ask.unmute = ခန္ဓာကိုယ်ကဏ္ဍကို ရပ်နားထားသည်။ ကိုယ်လက်လေ့ကျင့်ခန်းများအတွက် ပြန်ဖွင့်မည်လား။

journal.window.import.body.facet.shared.files.named = ဤဒေါင်းလုဒ်ထဲရှိ ကိုယ်လက်လေ့ကျင့်ခန်းအားလုံးကို လုပ်ဆောင်ချက်စာမျက်နှာတွင် ရှိပြီးသားများ အပါအဝင် { $facet_name } အောက်တွင် စာရင်းသွင်းထားမည်။ ထိုအထဲမှ မည်မျှ ရွှေ့မည်ကို အစမ်းကြည့်ချက်တွင် ဖော်ပြထားသည်။

journal.window.import.body.facet.shared.heading = ကဏ္ဍ

journal.window.import.body.facet.shared.no = မလုပ်ပါ

journal.window.import.body.facet.shared.no.means = ငြင်းပယ်ပါက ကိုယ်လက်လေ့ကျင့်ခန်းအသစ်များကို လုပ်ဆောင်ချက်စာမျက်နှာတွင် မဖော်ပြပါ။ ၎င်းတို့မှ လူများ သို့မဟုတ် အရာများ မထွက်လာသလို အချို့ကဏ္ဍများသာ ကြည့်ခွင့်ရှိသည့် အေးဂျင့်များလည်း မမြင်ရပါ။ ရှာဖွေမှုနှင့် ခန္ဓာကိုယ် စာမျက်နှာတွင် ဆက်မြင်ရမည်။

journal.window.import.body.facet.shared.none.hint = ဤထည့်သွင်းမှုမှ ကိုယ်လက်လေ့ကျင့်ခန်းအသစ်များကို လုပ်ဆောင်ချက်စာမျက်နှာတွင် မဖော်ပြပါ။ ၎င်းတို့မှ လူများ သို့မဟုတ် အရာများ မထွက်လာသလို အချို့ကဏ္ဍများသာ ကြည့်ခွင့်ရှိသည့် အေးဂျင့်များလည်း မမြင်ရပါ။ ရှာဖွေမှုနှင့် ခန္ဓာကိုယ် စာမျက်နှာတွင် ဆက်မြင်ရမည်။

journal.window.import.body.facet.shared.none.option = ကဏ္ဍ မထားပါ

journal.window.import.body.facet.shared.offer.changed = ကြည့်ပြီးနောက် ကဏ္ဍမေးခွန်း ပြောင်းသွား၍ အဖြေကို မသိမ်းခဲ့ပါ။ ကတ်တွင် လက်ရှိအခြေအနေကို ပြထားသည်။

journal.window.import.body.facet.shared.this.import = ဤထည့်သွင်းမှုအတွက် ကဏ္ဍ

journal.window.import.body.facet.shared.unanswered = ကဏ္ဍမေးခွန်းကို ဦးစွာ ဖြေပြီး အစမ်းပြန်ကြည့်ပါ။

journal.window.import.body.facet.shared.yes = ဟုတ်ကဲ့

journal.window.import.body.history.busy = { $reason }{ $slot1 }ပြီးလျှင် ထုတ်ယူထားသည့်ဖိုင်ကို ထပ်ထည့်သွင်းပါ။

journal.window.import.body.history.carried = မပြီးမီ ရပ်သွားသည်။{ $slot1 }{ $time } မှ ထည့်သွင်းမှုက ဆက်လုပ်ခဲ့သည်။

journal.window.import.body.history.carried.running = မပြီးမီ ရပ်သွားသည်။{ $slot1 }{ $time } မှ ထည့်သွင်းမှုက ဆက်လုပ်နေသည်။

journal.window.import.body.history.followed.done = မပြီးမီ ရပ်သွားသည်။{ $slot1 }{ $time } မှ ထည့်သွင်းမှုက{ $slot2 }နောက်မှ လုပ်ဆောင်ခဲ့သည်။

journal.window.import.body.history.followed.running = မပြီးမီ ရပ်သွားသည်။{ $slot1 }{ $time } မှ ထည့်သွင်းမှုက{ $slot2 }ယခု လုပ်ဆောင်နေသည်။

journal.window.import.body.history.partly.saved.many = ဂျာနယ်၏ အပိုင်း { $count }{ $slot1 }ခုကို အပြီးမသိမ်းနိုင်ခဲ့ပါ။ { $slot2 } မှ ထုတ်ယူထားသည့် ဖိုင်တစ်ခုခုကို ထပ်ထည့်သွင်းလျှင် ၎င်းတို့ကို ထပ်စမ်းမည်။

journal.window.import.body.history.partly.saved.one = ဂျာနယ် အပိုင်း 1 ခု အပြီးမသိမ်းနိုင်ခဲ့ပါ။ { $slot1 } ထုတ်ယူဖိုင်တစ်ခုခု ထပ်ထည့်သွင်းလျှင် ထိုအပိုင်းကို ထပ်စမ်းမည်။

journal.window.import.body.history.partly.saved.unknown = ဂျာနယ် အပိုင်းအချို့ အပြီးမသိမ်းနိုင်ခဲ့ပါ။ { $slot1 } မှ ထုတ်ယူထားသည့် ဖိုင်တစ်ခုခု ထပ်ထည့်သွင်းလျှင် ၎င်းတို့ကို ထပ်စမ်းမည်။

journal.window.import.body.history.stopped.default = မပြီးမီ ရပ်သွားသည်။ အပြီးသတ်ရန် ထုတ်ယူထားသည့်ဖိုင်ကို ထပ်ထည့်သွင်းပါ။

journal.window.import.body.history.time.label = { $month }{ $slot1 }{ $day }၊{ $slot2 }{ $clock }

journal.window.import.body.label.didnt.start = မစခဲ့ပါ

journal.window.import.body.label.failed = မထည့်သွင်းခဲ့ပါ

journal.window.import.body.label.partly.saved = တစ်စိတ်တစ်ပိုင်း သိမ်းပြီး

journal.window.import.body.label.saved = သိမ်းပြီး

journal.window.import.body.label.stopped = ရပ်သွားသည်

journal.window.import.body.phase.words.place.sorting.what.it.read = ဖတ်ခဲ့သည့် အချက်အလက်ကို စီနေသည်

journal.window.import.body.phase.words.repair.checking.what.an.earlier.import.left = ယခင် ထည့်သွင်းမှုမှ ကျန်ခဲ့သည့် အချက်အလက်ကို စစ်နေသည်

journal.window.import.body.phase.words.retry.trying.again.what.didn.t.save = မသိမ်းနိုင်ခဲ့သည့် အချက်အလက်ကို ထပ်သိမ်းနေသည်

journal.window.import.body.phase.words.scan.reading.your.export = ထုတ်ယူထားသည့်ဖိုင်ကို ဖတ်နေသည်

journal.window.import.body.phase.words.write.saving = သိမ်းနေသည်

journal.window.import.body.status.reason.busy = အခြား { $slot1 } ထည့်သွင်းမှု လုပ်ဆောင်နေ၍ ယခုထည့်သွင်းမှု မစခဲ့ပါ။

journal.window.import.body.status.reason.disk.full = မပြီးမီ ဂျာနယ် လည်ပတ်နေသည့် ကွန်ပျူတာ၏ ဒစ် ပြည့်သွားသည်။

journal.window.import.body.status.reason.export.incomplete = ထုတ်ယူထားသည့်ဖိုင် မပြည့်စုံပုံရ၍ ဘာမှ မသိမ်းခဲ့ပါ။ { $slot1 } မှ ထပ်ထုတ်ယူပြီး မိတ္တူအသစ်ကို ထည့်သွင်းပါ။

journal.window.import.body.status.reason.export.too.large = ဖြည်လိုက်လျှင် ဤဖိုင်က တစ်ကြိမ်လျှင် ဖတ်နိုင်သည့် အများဆုံး 68.7 { $slot1 } ထက် ကြီးသည်။

journal.window.import.body.status.reason.export.unreadable = ထုတ်ယူထားသည့်ဖိုင်ကို မဖတ်နိုင်ခဲ့ပါ။ { $slot1 } မှ ထပ်ထုတ်ယူပြီး မိတ္တူအသစ်ကို ထည့်သွင်းပါ။

journal.window.import.body.status.reason.facet = ရွေးထားသည့် ကဏ္ဍကို ရပ်နားထား၍ သို့မဟုတ် မရှိတော့၍ ဘာမှ မထည့်သွင်းခဲ့ပါ။

journal.window.import.body.status.reason.go.ahead = သဘောတူခွင့်ပြုချက် မရ၍ ဘာမှ မထည့်သွင်းခဲ့ပါ။

journal.window.import.body.status.reason.no.room = ဂျာနယ် လည်ပတ်နေသည့် ကွန်ပျူတာတွင် စရန် နေရာမလုံလောက်၍ ဘာမှ မထည့်သွင်းခဲ့ပါ။ နေရာလွတ်အောင်လုပ်ပြီး ထုတ်ယူထားသည့်ဖိုင်ကို ထပ်ထည့်သွင်းပါ။

journal.window.import.body.status.reason.not.started = မစခဲ့၍ ဘာမှ မထည့်သွင်းခဲ့ပါ။

journal.window.import.body.status.reason.not.this.import = ယခုထည့်သွင်းမှုတွင် ထိုဖိုင်မပါ၍ ဘာမှ မထည့်သွင်းခဲ့ပါ။

journal.window.import.body.status.reason.other = မပြီးမီ ရပ်သွားသည်။

journal.window.import.body.status.reason.permission = ထုတ်ယူထားသည့်ဖိုင်ကို ဂျာနယ်က ဖွင့်ခွင့် မရခဲ့ပါ။

journal.window.import.body.status.reason.preview.again = အစမ်းကြည့်ပြီးနောက် ကဏ္ဍ၊ စံတော်ချိန်ဇုန် သို့မဟုတ် ထုတ်ယူထားသည့်ဖိုင် ပြောင်းသွား၍ ဘာမှ မထည့်သွင်းခဲ့ပါ။ { $slot1 } ကတ်မှ ထပ်ထည့်သွင်းပါ။

journal.window.import.body.status.reason.whole.export = { $slot1 } ထည့်သွင်းမှုက ထုတ်ယူထားသည့်ဖိုင် တစ်ခုလုံးကို အမြဲဖတ်သည်။ ဘာမှ မထည့်သွင်းခဲ့ပါ။

journal.window.import.body.status.reason.windows.not.saving = ဂျာနယ်၏ အပိုင်းများကို ဆက်တိုက် မသိမ်းနိုင်ခြင်း များလွန်း၍ ရပ်သွားသည်။

journal.window.import.body.status.stop.disk = { $reason }{ $slot1 }နေရာလွတ်အောင်လုပ်ပြီး ထုတ်ယူထားသည့်ဖိုင်ကို ထပ်ထည့်သွင်းပါ။

journal.window.import.body.status.stop.resume = { $reason }{ $slot1 }အပြီးသတ်ရန် ထုတ်ယူထားသည့်ဖိုင်ကို ထပ်ထည့်သွင်းပါ။

journal.window.import.body.status.upload.limit.mac = ထုတ်ယူထားသည့်ဖိုင်သည် ဤစာမျက်နှာတွင် တင်နိုင်သည့် အများဆုံး 4.3 { $slot1 } ထက် ကြီးသည်။ ဂျာနယ်အက်ပ်၏ ဂျာနယ်မီနူးတွင် "စီမံခန့်ခွဲရေး တာမီနယ် ဖွင့်" ကို ရွေးပြီး ဤအမိန့်ကို သုံးပါ။ { $slot2 }

journal.window.import.body.status.upload.limit.other = ထုတ်ယူထားသည့်ဖိုင်သည် ဤစာမျက်နှာတွင် တင်နိုင်သည့် အများဆုံး 4.3 { $slot1 } ထက် ကြီးသည်။ ဂျာနယ် လည်ပတ်နေသည့် ကွန်ပျူတာ၏ တာမီနယ်တွင် ဤအမိန့်ကို သုံးပါ။ { $slot2 }

journal.window.import.bulk.keep.file = ဤဖိုင်၏ မိတ္တူတစ်ခု သိမ်းထား

journal.window.import.bulk.keep.zip = { $slot1 } တစ်ခုလုံး၏ မိတ္တူတစ်ခု သိမ်းထား

journal.window.import.bulk.paused = ယခင်ရက်များကို စီမံလုပ်ဆောင်ခြင်းအား ခဏရပ်ထားသည်။ ဆက်မလုပ်မချင်း ထိုရက်များသည် စောင့်နေမည်။

journal.window.import.bulk.thoughts.zero = အတွေး 0 ခု

journal.window.import.button.label.check.status = အခြေအနေ စစ်ဆေး

journal.window.import.button.label.choose.folder = ဖိုင်တွဲ ရွေး

journal.window.import.button.label.next = ရှေ့သို့

journal.window.import.button.label.prev = နောက်သို့

journal.window.import.button.label.preview.import = ထည့်သွင်းမှု အစမ်းကြည့်

journal.window.import.button.label.validate = မှန်ကန်မှု စစ်

journal.window.import.catalog.empty = "{ $query }" နှင့် ကိုက်ညီသည့် ထည့်သွင်းကိရိယာ မရှိပါ။

journal.window.import.catalog.facets.aria = ထည့်သွင်းကိရိယာများကို အမျိုးအစားအလိုက် စစ်

journal.window.import.catalog.heading = အက်ပ် သို့မဟုတ် ထုတ်ယူထားသည့် ဖိုင်မှ ထည့်သွင်းရန်

journal.window.import.catalog.reset = ထည့်သွင်းကိရိယာ အားလုံး ပြ

journal.window.import.catalog.search.aria = ထည့်သွင်းကိရိယာများ ရှာဖွေ

journal.window.import.catalog.search.clear = ရှာဖွေမှု ရှင်း

journal.window.import.catalog.search.placeholder = အက်ပ် သို့မဟုတ် ဖိုင်ပုံစံ ရှာဖွေရန်…

journal.window.import.column.heading.entries = ထည့်သွင်းချက်များ

journal.window.import.column.heading.file = ဖိုင်

journal.window.import.column.heading.imported.at = ထည့်သွင်းချိန်

journal.window.import.column.heading.imported.to = ထည့်သွင်းရာ

journal.window.import.column.heading.source = ရင်းမြစ်

journal.window.import.column.heading.status = အခြေအနေ

journal.window.import.consent.import.removal.erasenow.erase.now = ယခု အပြီးဖျက်

journal.window.import.consent.import.removal.found.detected.entities.drop.it.too.and = တွေ့ထားသည့် မှတ်သားသည့်အရာများမှ ယင်းကို ဖယ်ပြီး ယင်းမှ အသံနမူနာများ သိထားသည့်အသံများမှ ထွက်မည်။ ပြုစုနေသည့် မှတ်သားသည့်အရာများ ဆက်ရှိပြီး ၎င်းတို့အကြောင်း ဂျာနယ် ရေးထားစာတွင် ယင်းအကြောင်း ဆက်ပါနိုင်သည်။

journal.window.import.consent.import.removal.found.detected.entities.drop.it.too.and.variant2 = တွေ့ထားသည့် မှတ်သားသည့်အရာများမှ ယင်းကို ဖယ်ပြီး ယင်းမှ အသံနမူနာများ သိထားသည့်အသံများမှ ထွက်မည်။ ပြုစုနေသည့် မှတ်သားသည့်အရာများကို အပြီးမဖျက်ပါ။ ၎င်းတို့အကြောင်း ဂျာနယ် ရေးထားစာတွင် ယင်းအကြောင်း ဆက်ပါနိုင်သည်။

journal.window.import.consent.import.removal.foundmany.detected.entities.drop.them.too.and = တွေ့ထားသည့် မှတ်သားသည့်အရာများမှ ယင်းတို့ကို ဖယ်ပြီး ယင်းတို့မှ အသံနမူနာများ သိထားသည့်အသံများမှ ထွက်မည်။ ပြုစုနေသည့် မှတ်သားသည့်အရာများ ဆက်ရှိပြီး ၎င်းတို့အကြောင်း ဂျာနယ် ရေးထားစာတွင် ယင်းတို့အကြောင်း ဆက်ပါနိုင်သည်။

journal.window.import.consent.import.removal.foundmany.detected.entities.drop.them.too.and.variant2 = တွေ့ထားသည့် မှတ်သားသည့်အရာများမှ ယင်းတို့ကို ဖယ်ပြီး ယင်းတို့မှ အသံနမူနာများ သိထားသည့်အသံများမှ ထွက်မည်။ ပြုစုနေသည့် မှတ်သားသည့်အရာများကို အပြီးမဖျက်ပါ။ ၎င်းတို့အကြောင်း ဂျာနယ် ရေးထားစာတွင် ယင်းတို့အကြောင်း ဆက်ပါနိုင်သည်။

journal.window.import.consent.import.removal.lead.this.erases.the.import.s.own = ဤထည့်သွင်းမှု၏ ကိုယ်ပိုင်အရာများကို အပြီးဖျက်မည်။

journal.window.import.consent.import.removal.lead.this.moves.the.import.s.own = ယခုထည့်သွင်းမှုနှင့်သာ သက်ဆိုင်သည့် အောက်ပါတို့ကို ရွှေ့မည်။

journal.window.import.consent.import.removal.movetotrash.move.to.trash = အမှိုက်ပုံးသို့ ရွှေ့

journal.window.import.consent.import.removal.ownmany.this.erases.each.import.s.own = ထည့်သွင်းမှုတစ်ခုစီ၏ ကိုယ်ပိုင် အပိုင်းများ၊ သိမ်းထားသည့် မူရင်းဖိုင်နှင့် ထည့်သွင်းမှုမှတ်တမ်းရှိ ၎င်း၏အတန်းကို အပြီးဖျက်မည်။

journal.window.import.consent.import.removal.ownmany.this.moves.each.import.s.own = ထည့်သွင်းမှုတစ်ခုစီ၏ ကိုယ်ပိုင် အပိုင်းများ၊ သိမ်းထားသည့် မူရင်းဖိုင်နှင့် ထည့်သွင်းမှုမှတ်တမ်းရှိ ၎င်း၏အတန်းကို ရွှေ့မည်။

journal.window.import.consent.import.removal.reach.it.leaves.your.journal.now.and = ယခု ဂျာနယ်မှ ဖယ်ရှားမည်။ ပြန်လည်ရယူ၍ မရပါ။

journal.window.import.consent.import.removal.reach.it.leaves.your.journal.now.and.variant2 = ယခု ဂျာနယ်မှ ဖယ်ရှားပြီး အမှိုက်ပုံးထဲတွင် ထားမည်။ ထို့နောက် အပြီးဖျက်မည်။ အပြီးမဖျက်မီ ပြန်ယူနိုင်သည်။

journal.window.import.consent.import.removal.reachmany.they.leave.your.journal.now.and = ဂျာနယ်မှ ယခု ဖယ်ရှားမည်။ ပြန်လည်ရယူ၍ မရပါ။

journal.window.import.consent.import.removal.reachmany.they.leave.your.journal.now.and.variant2 = ယခု ဂျာနယ်ထဲမှ ဖယ်ပြီး အမှိုက်ပုံးထဲ ထားမည်။ ထို့နောက် အပြီးဖျက်မည်။ ထိုအချိန်မတိုင်မီ တစ်ခုစီကို ပြန်လည်ရယူနိုင်သည်။

journal.window.import.consent.import.removal.sharedset.some.of.what.they.brought.in = ယခုထည့်သွင်းမှုများမှ အချက်အလက်အချို့ ကျန်နိုင်သည်။ ဂျာနယ်ထဲသို့ ယခင် ထည့်သွင်းမှုတစ်ခုက ထည့်ထားခဲ့၍ ထိုထည့်သွင်းမှုနှင့်အတူ ရှိမည်။

journal.window.import.consent.import.removal.sharedset.some.of.what.they.brought.in.variant2 = ယခုထည့်သွင်းမှုများမှ အချက်အလက်အချို့ကို အပြီးမဖျက်ဘဲ ဆက်သိမ်းထားနိုင်သည်။ ဂျာနယ်ထဲသို့ ယခင် ထည့်သွင်းမှုတစ်ခုက ထည့်ထားခဲ့၍ ထိုထည့်သွင်းမှုနှင့်အတူ ရှိမည်။

journal.window.import.consent.import.removal.sharedunknown.some.of.what.it.brought.in = ယခုထည့်သွင်းမှုမှ အချက်အလက်အချို့ ကျန်နိုင်သည်။ ဂျာနယ်ထဲသို့ ယခင် ထည့်သွင်းမှုတစ်ခုက ထည့်ထားခဲ့၍ ထိုထည့်သွင်းမှုနှင့်အတူ ရှိမည်။

journal.window.import.consent.import.removal.sharedunknown.some.of.what.it.brought.in.variant2 = ယခုထည့်သွင်းမှုမှ အချက်အလက်အချို့ကို အပြီးမဖျက်ဘဲ ဆက်သိမ်းထားနိုင်သည်။ ဂျာနယ်ထဲသို့ ယခင် ထည့်သွင်းမှုတစ်ခုက ထည့်ထားခဲ့၍ ထိုထည့်သွင်းမှုနှင့်အတူ ရှိမည်။

journal.window.import.consent.import.removal.stays.activities.made.from.it.drop.it = ယင်းမှ လုပ်သည့် လုပ်ဆောင်ချက်များမှ ယင်းကို ယခု ဖယ်မည်။ ထိုရက်များနှင့် အပတ်များ ဖော်ပြချက်များလည်း ရှာဖွေမှုမှ ထွက်မည်။ ပြီးနောက် ဂျာနယ်က သင်ရွေးထားသည့် စဉ်းစားမှုဖြင့် ကျန်သည်များမှ ထိုစာများကို ပြန်ရေးမည်။

journal.window.import.consent.import.removal.staysbody.activities.summaries.and.entities.made.from = ဤထည့်သွင်းမှုမှ ဆင်းသက်သည့် လုပ်ဆောင်ချက်၊ အနှစ်ချုပ်နှင့် မှတ်သားထားသည့် အရာများကို ဂျာနယ်၏ အခြားနေရာများမှ အပြီးမဖျက်ပါ။ ၎င်းကို ဖော်ပြထားနိုင်သေးသည်။

journal.window.import.consent.import.removal.staysbody.activities.summaries.and.entities.made.from.variant2 = ဤထည့်သွင်းမှုမှ ဆင်းသက်သည့် လုပ်ဆောင်ချက်၊ အနှစ်ချုပ်နှင့် မှတ်သားထားသည့် အရာများ ဂျာနယ်ထဲရှိ မူလနေရာတွင် ဆက်ရှိမည်။ ၎င်းကို ဖော်ပြထားနိုင်သေးသည်။

journal.window.import.consent.import.removal.staysbodymany.activities.summaries.and.entities.made.from = ဤထည့်သွင်းမှုများမှ ဆင်းသက်သည့် လုပ်ဆောင်ချက်၊ အနှစ်ချုပ်နှင့် မှတ်သားထားသည့် အရာများကို ဂျာနယ်၏ အခြားနေရာများမှ အပြီးမဖျက်ပါ။ ၎င်းတို့ကို ဖော်ပြထားနိုင်သေးသည်။

journal.window.import.consent.import.removal.staysbodymany.activities.summaries.and.entities.made.from.variant2 = ဤထည့်သွင်းမှုများမှ ဆင်းသက်သည့် လုပ်ဆောင်ချက်၊ အနှစ်ချုပ်နှင့် မှတ်သားထားသည့် အရာများ ဂျာနယ်ထဲရှိ မူလနေရာတွင် ဆက်ရှိမည်။ ၎င်းတို့ကို ဖော်ပြထားနိုင်သေးသည်။

journal.window.import.consent.import.removal.staysmany.activities.made.from.them.drop.them = ယင်းတို့မှ လုပ်သည့် လုပ်ဆောင်ချက်များမှ ယင်းတို့ကို ယခု ဖယ်မည်။ ထိုရက်နှင့် အပတ် ဖော်ပြချက်များလည်း ရှာဖွေမှုမှ ထွက်မည်။ ပြီးနောက် ဂျာနယ်က သင်ရွေးထားသည့် စဉ်းစားမှုဖြင့် ကျန်သည်များမှ ထိုစာများကို ပြန်ရေးမည်။

journal.window.import.consent.import.removal.title.delete.this.import = ဤထည့်သွင်းမှုကို ဖျက်မည်လား။

journal.window.import.consent.import.removal.title.erase.this.import.now = ဤထည့်သွင်းမှုကို ယခု အပြီးဖျက်မည်လား။

journal.window.import.consent.import.removal.tooknothing.everything.it.brought.in.stays.and = ယခုထည့်သွင်းခဲ့သမျှကို အပြီးမဖျက်ဘဲ ဆက်သိမ်းထားမည်။ ဂျာနယ်ထဲသို့ ယခင် ထည့်သွင်းမှုတစ်ခုက ထည့်ထားခဲ့၍ ထိုထည့်သွင်းမှုနှင့်အတူ ရှိမည်။

journal.window.import.consent.import.removal.tooknothing.everything.it.brought.in.stays.because = ယခုထည့်သွင်းခဲ့သမျှ ဆက်ကျန်မည်။ ဂျာနယ်ထဲသို့ ယခင် ထည့်သွင်းမှုတစ်ခုက ထည့်ထားခဲ့၍ ထိုထည့်သွင်းမှုနှင့်အတူ ရှိမည်။

journal.window.import.consent.removal.again.apple.health.erase = Apple Health မှ ထုတ်ယူထားသည့် ဖိုင်တိုင်းတွင် မှတ်တမ်းအပြည့်အစုံ ပါသည်။ တစ်ဖိုင် ထပ်ထည့်သွင်းလျှင် ယခု အပြီးဖျက်လိုက်သည့် အချက်အလက်များ ပြန်ပါလာမည်။

journal.window.import.consent.removal.again.apple.health.move = Apple Health မှ ထုတ်ယူထားသည့် ဖိုင်တိုင်းတွင် မှတ်တမ်းအပြည့်အစုံ ပါသည်။ တစ်ဖိုင် ထပ်ထည့်သွင်းလျှင် ယခု ဖျက်လိုက်သည့် အချက်အလက်များ ပြန်ပါလာမည်။

journal.window.import.consent.removal.again.oura.erase = Oura နှင့် ထပ်တူညှိလျှင် ယခု အပြီးဖျက်လိုက်သည့် အချက်အလက်များ မပါပါ။ ထိုအချက်အလက်များ၏ ရက်အပိုင်းအခြားကို သတ်မှတ်ပြီး ထပ်တူညှိခိုင်းလျှင် ပြန်ပါလာမည်။

journal.window.import.consent.removal.again.oura.move = Oura နှင့် ထပ်တူညှိလျှင် ယခု ဖျက်လိုက်သည့် အချက်အလက်များ မပါပါ။ ထိုအချက်အလက်များ၏ ရက်အပိုင်းအခြားကို သတ်မှတ်ပြီး ထပ်တူညှိခိုင်းလျှင် ပြန်ပါလာမည်။

journal.window.import.consent.removal.again.strava.erase = Strava ဒေါင်းလုဒ်တစ်ခု ထပ်ထည့်သွင်းလျှင် ယခု အပြီးဖျက်လိုက်သည့် ကိုယ်လက်လေ့ကျင့်ခန်းများ ပြန်ပါလာမည်။

journal.window.import.consent.removal.again.strava.move = Strava ဒေါင်းလုဒ်တစ်ခု ထပ်ထည့်သွင်းလျှင် ယခု ဖျက်လိုက်သည့် ကိုယ်လက်လေ့ကျင့်ခန်းများ ပြန်ပါလာမည်။

journal.window.import.consent.removal.multiple.erase = { $quantity ->
    *[other] ထည့်သွင်းမှု { $import_count } ခုကို ယခု အပြီးဖျက်မည်လား။
}

journal.window.import.consent.removal.multiple.move = { $quantity ->
    *[other] ထည့်သွင်းမှု { $import_count } ခုကို ဖျက်မည်လား။
}

journal.window.import.consent.removal.storage.total = စုစုပေါင်း ပမာဏ { $storage }

journal.window.import.content.fallback.activity.numbered = လုပ်ဆောင်ချက် { $number }

journal.window.import.content.fallback.audio = အသံ ထည့်သွင်းမှု

journal.window.import.content.fallback.conversation.numbered = စကားပြောဆိုမှု { $number }

journal.window.import.content.fallback.conversation.segment = စကားပြောဆိုမှု အပိုင်း

journal.window.import.content.fallback.event.untitled = အမည်မရှိသည့် အစီအစဉ်

journal.window.import.content.fallback.image = ပုံ ထည့်သွင်းမှု

journal.window.import.content.fallback.note = မှတ်စု

journal.window.import.content.month.heading.count = { $quantity ->
    *[other] { $month } { $year }၊ { $count } ခု
}

journal.window.import.content.speaker.assistant = လက်ထောက်

journal.window.import.content.speaker.human = လူ

journal.window.import.content.speaker.unknown = မသိရပါ

journal.window.import.content.speaker.you = သင်

journal.window.import.content.type.audio = အသံ

journal.window.import.content.type.conversation = စကားပြောခန်း

journal.window.import.content.type.document = စာရွက်စာတမ်း

journal.window.import.content.type.event = အစီအစဉ်

journal.window.import.content.type.highlight.group = အထူးမှတ်ချက်များ

journal.window.import.content.type.image = ပုံ

journal.window.import.content.type.note = မှတ်စု

journal.window.import.content.type.pdf = pdf

journal.window.import.day.one.conflicts = ဗားရှင်း ကွဲလွဲနေသည့် မှတ်တမ်းများ

journal.window.import.day.one.damaged = ဖတ်၍မရသည့် ပူးတွဲဖိုင်များ

journal.window.import.day.one.files = ဤ { $slot2 } ထဲရှိ ဖိုင်များကို ဂျာနယ်က မဖတ်နိုင်ခဲ့ပါ။ { $slot1 } မှ ထုတ်ယူဖိုင်အသစ်ဖြင့် ထပ်စမ်းပါ။

journal.window.import.day.one.future = ယနေ့နောက်ပိုင်း ရက်စွဲတပ်ထားသည့် မှတ်တမ်းများ

journal.window.import.day.one.identity = { $slot1 } ID မပါသည့် မှတ်တမ်းများ

journal.window.import.day.one.invalid = ဤထုတ်ယူဖိုင်ထဲရှိ မှတ်တမ်းများကို ဂျာနယ်က မဖတ်နိုင်ခဲ့ပါ။ { $slot1 } မှ ထုတ်ယူဖိုင်အသစ်ဖြင့် ထပ်စမ်းပါ။

journal.window.import.day.one.matched = ဂျာနယ်ထဲ ရှိပြီးသား မှတ်တမ်းများ

journal.window.import.day.one.missing = ထုတ်ယူဖိုင်ထဲတွင် ပျောက်ဆုံးနေသည့် ပူးတွဲဖိုင်များ

journal.window.import.day.one.removed = ယခင်က ဖယ်ရှားထားသည့် မှတ်တမ်းများ

journal.window.import.day.one.saved = { $slot1 } မှတ်တမ်းတစ်ခုကို မည်သည့်နေရာတွင် သိမ်းထားခဲ့ကြောင်း ဂျာနယ်က မခွဲခြားနိုင်ခဲ့ပါ။

journal.window.import.day.one.size = ဤထုတ်ယူဖိုင်သည် ဖတ်ရန် အလွန်ကြီးမားသည်။ ပိုသေးသည့် { $slot1 } ထုတ်ယူဖိုင်ဖြင့် စမ်းကြည့်ပါ။

journal.window.import.day.one.unlinked = ကိုက်ညီသည့် မှတ်တမ်း မရှိသော ဖိုင်များ

journal.window.import.day.one.unplaced = သုံး၍ရသည့် ရက်စွဲ မပါသော မှတ်တမ်းများ

journal.window.import.day.one.unsupported = ဂျာနယ် မဖတ်နိုင်သည့် ဖိုင်ပုံစံဖြင့် ရှိနေသော ပူးတွဲဖိုင်များ

journal.window.import.day.one.verify = ဤထုတ်ယူဖိုင်ထဲရှိ ပူးတွဲဖိုင်တစ်ခုကို ဂျာနယ်က အတည်မပြုနိုင်ခဲ့ပါ။

journal.window.import.day.one.version = ဂျာနယ်သည် ဗားရှင်း 1.0 ပုံစံရှိ { $slot1 } { $slot2 } ထုတ်ယူဖိုင်များကို ဖတ်နိုင်သည်။

journal.window.import.daylio.added = {
    $count ->
    *[other] မှတ်တမ်း { $count } ခု ထည့်ပြီး။
    }

journal.window.import.daylio.choice.add = { $sample } ကို သီးခြား မှတ်တမ်းတစ်ခုအဖြစ် ထည့်

journal.window.import.daylio.choice.edit = ဤ Daylio မှတ်တမ်းဖြင့် { $sample } ကို အပ်ဒိတ်လုပ်

journal.window.import.daylio.choice.include = { $sample } ကို ထည့်သွင်း

journal.window.import.daylio.choice.keep = { $sample } အတွက် ဂျာနယ်ထဲ ရှိပြီးသား မှတ်တမ်းကို ဆက်သိမ်း

journal.window.import.daylio.choice.keep.on = { $when } ရှိ ဤမှတ်တမ်းကို ဆက်သိမ်း

journal.window.import.daylio.choice.move.to = ဤမှတ်တမ်းကို { $when } သို့ ရွှေ့

journal.window.import.daylio.choice.omit = { $sample } ကို ချန်ထား

journal.window.import.daylio.choice.replace = { $sample } ကို ဤအကြိုမြင်ကွင်းတွင် ပြထားသည့် အချိန်သို့ ရွှေ့ပါ။

journal.window.import.daylio.conflict = ထိုရက်များ ပြောင်းလဲသွားသည်။ မည်သည့်အရာမျှ မရေးသွင်းခဲ့ပါ။

journal.window.import.daylio.days = {
    $count ->
    *[other] { $count } ရက်။
    }

journal.window.import.daylio.edited = {
    $count ->
    *[other] မှတ်တမ်း { $count } ခု အပ်ဒိတ်လုပ်ပြီး။
    }

journal.window.import.daylio.fold.ask = { $when } သည် နှစ်ကြိမ် ဖြစ်ပွားခဲ့သည်။ မည်သည့်အချိန်ကို ဆိုလိုပါသနည်း။

journal.window.import.daylio.fold.earlier = အစောပိုင်း တစ်ခု

journal.window.import.daylio.fold.later = နောက်ပိုင်း တစ်ခု

journal.window.import.daylio.interrupted = ထည့်သွင်းမှု မပြီးမီ ရပ်သွားသည်။ ထပ်စမ်းရန် ဖိုင်သည် ဤနေရာတွင် ရှိနေဆဲဖြစ်သည်။

journal.window.import.daylio.kept = မူရင်းဖိုင်သည် ဂျာနယ်ထဲတွင် ဆက်ရှိနေသည်။

journal.window.import.daylio.moved = {
    $count ->
    *[other] မှတ်တမ်း { $count } ခု ရွှေ့ပြီး။
    }

journal.window.import.daylio.page = စာမျက်နှာ

journal.window.import.daylio.review.add = {
    $count ->
    *[other] ထည့်မည့် မှတ်တမ်း { $count } ခု။
    }

journal.window.import.daylio.review.move = {
    $count ->
    *[other] ရွှေ့မည့် မှတ်တမ်း { $count } ခု။
    }

journal.window.import.daylio.review.omit = {
    $count ->
    *[other] ချန်ထားမည့် မှတ်တမ်း { $count } ခု။
    }

journal.window.import.daylio.review.update = {
    $count ->
    *[other] အပ်ဒိတ်လုပ်မည့် မှတ်တမ်း { $count } ခု။
    }

journal.window.import.daylio.row.date = မှတ်တမ်း { $record } ရှိ ရက်စွဲကို မဖတ်နိုင်ခဲ့ပါ။

journal.window.import.daylio.row.fields = မှတ်တမ်း { $record } တွင် CSV ခေါင်းစီးထက် ကော်လံအရေအတွက် ကွဲလွဲနေသည်။

journal.window.import.daylio.row.gap = ရွေးထားသည့် အချိန်ဇုန်တွင် နာရီက မှတ်တမ်း { $record } ရှိ အချိန်ကို ကျော်သွားခဲ့သည်။

journal.window.import.daylio.row.time = မှတ်တမ်း { $record } ရှိ အချိန်ကို မဖတ်နိုင်ခဲ့ပါ။

journal.window.import.daylio.selection = ထည့်သွင်းရန် ရွေးချယ်မှုတစ်ခုကို မရနိုင်တော့ပါ။ ရွေးချယ်မှုများကို ပြန်စစ်ပြီး ထပ်စမ်းပါ။

journal.window.import.daylio.skipped = {
    $count ->
    *[other] မှတ်တမ်း { $count } ခု ချန်လှပ်ထားခဲ့သည်။
    }

journal.window.import.daylio.stale = ဤအကြိုမြင်ကွင်းသည် ဂျာနယ်နှင့် မကိုက်ညီတော့ပါ။ ထည့်သွင်းမှုကို ထပ်မံ စစ်ဆေးပါ။

journal.window.import.daylio.unchanged = မှတ်တမ်းအသစ် မထည့်ခဲ့ပါ။

journal.window.import.daylio.zone = အချိန်ဇုန်

journal.window.import.daylio.zone.unknown = အချိန်ဇုန် { $zone } ကို မှတ်မိသိရှိနိုင်ခြင်း မရှိပါ။

journal.window.import.detail.content.attendees = { $quantity ->
    *[other] တက်ရောက်သူ { $count } ယောက်
}

journal.window.import.detail.content.duration.minutes = { $minutes } မိနစ်

journal.window.import.detail.content.highlights = { $quantity ->
    *[other] အထူးမှတ်ချက် { $count } ခု
}

journal.window.import.detail.content.messages = { $quantity ->
    *[other] စာ { $count } စောင်
}

journal.window.import.detail.content.summary.count = { $quantity ->
    *[other] { $source_name }၊ { $count } ခု
}

journal.window.import.detail.count.entities = { $quantity ->
    *[other] မှတ်သားထားသည့် အရာ { $count } ခု
}

journal.window.import.detail.count.entries = { $quantity ->
   *[other] ထည့်သွင်းချက် { $count } ခု
}

journal.window.import.detail.count.files = { $quantity ->
    *[other] ဖိုင် { $count } ဖိုင်
}

journal.window.import.detail.duration.completed.day = { $quantity ->
    *[other] { $count } ရက်အတွင်း ပြီးစီးခဲ့သည်
}

journal.window.import.detail.duration.completed.hour = { $quantity ->
    *[other] { $count } နာရီအတွင်း ပြီးစီးခဲ့သည်
}

journal.window.import.detail.duration.completed.minute = { $quantity ->
    *[other] { $count } မိနစ်အတွင်း ပြီးစီးခဲ့သည်
}

journal.window.import.detail.duration.completed.short = တစ်မိနစ်မပြည့်မီ ပြီးစီးခဲ့သည်

journal.window.import.detail.duration.elapsed.day = { $quantity ->
   *[other] { $count } ရက်
}

journal.window.import.detail.duration.elapsed.hour = { $quantity ->
    *[other] { $count } နာရီ
}

journal.window.import.detail.duration.elapsed.minute = { $quantity ->
    *[other] { $count } မိနစ်
}

journal.window.import.detail.duration.elapsed.short = တစ်မိနစ်မပြည့်

journal.window.import.detail.heading.timestamp = ထည့်သွင်းမှု · { $date } · { $clock_time }

journal.window.import.detail.merge.body.days.hidden = { $quantity ->
   *[other] စုစည်းဖိုင်ထဲတွင် ခန္ဓာကိုယ်ဆိုင်ရာ အချက်အလက် { $count } ရက်စာကို ဖျောက်ထားခဲ့သဖြင့် ဤဂျာနယ်တွင်လည်း ဖျောက်ထားသည်။
}

journal.window.import.detail.merge.clock.hours = { $quantity ->
   *[other] { $source } မှ { $count } နာရီစာ အချက်အလက်များကို အချိန်မှားပြီး ပြနိုင်သည်။ ဤဂျာနယ်က { $source } အတွက် သိမ်းထားသည့် စံတော်ချိန်ဇုန်နှင့် မတူသည့် ဇုန်တွင် သိမ်းခဲ့ခြင်းကြောင့် ဖြစ်သည်။
}

journal.window.import.detail.merge.clock.under.hour = { $source } မှ တစ်နာရီမပြည့်သည့် အချက်အလက်များကို အချိန်မှားပြီး ပြနိုင်သည်။ ဤဂျာနယ်က { $source } အတွက် သိမ်းထားသည့် စံတော်ချိန်ဇုန်နှင့် မတူသည့် ဇုန်တွင် သိမ်းခဲ့ခြင်းကြောင့် ဖြစ်သည်။

journal.window.import.detail.merge.copied = { $quantity ->
    *[other] { $count } ခု မိတ္တူကူးပြီး
}

journal.window.import.detail.merge.errored = { $quantity ->
    *[other] { $count } ခုတွင် အမှားဖြစ်
}

journal.window.import.detail.merge.links.left.out = { $quantity ->
    *[other] မှတ်သားထားသည့် အရာများ၏ ဆက်စပ်မှု { $count } ခု ချန်လှပ်ထားခဲ့သည်
}

journal.window.import.detail.merge.owner.collision = ဤဂျာနယ်ကို { $journal_owner } ပိုင်သည်။ ထည့်သွင်းလိုက်သည့် ဂျာနယ်တွင် ပိုင်ရှင်အဖြစ် { $archive_owner } ကို ဖော်ပြထားသည်။ ဤဂျာနယ်၏ ပိုင်ရှင် မပြောင်းပါ။ အခြားသူကို သာမန် မှတ်သားထားသည့် အရာအဖြစ် ထည့်ထားသည်။

journal.window.import.detail.merge.owner.collision.staged = ဤဂျာနယ်ကို { $journal_owner } ပိုင်သည်။ ထည့်သွင်းလိုက်သည့် ဂျာနယ်တွင် ပိုင်ရှင်အဖြစ် { $archive_owner } ကို ဖော်ပြထားသည်။ ဤဂျာနယ်၏ ပိုင်ရှင် မပြောင်းပါ။ အခြားသူ၏ အချက်အလက်ကို ဆိုင်းထားပြီး မထည့်ခဲ့ပါ။

journal.window.import.detail.merge.skipped = { $quantity ->
    *[other] { $count } ခု ကျော်သွားသည်
}

journal.window.import.detail.merge.staged = { $quantity ->
       *[other] { $count } ခု ဆိုင်းထားပြီး မထည့်ခဲ့ပါ
    }

journal.window.import.detail.merge.staged.omitted = { $quantity ->
       *[other] နောက်ထပ် { $count } ခု ဆိုင်းထားသည်
    }

journal.window.import.detail.preview.other.units = { $count } { $unit }

journal.window.import.detail.preview.pages.unavailable = { $quantity ->
    *[other] စာမျက်နှာ { $count } မျက်နှာကို မထုတ်ယူနိုင်ခဲ့ပါ
}

journal.window.import.detail.preview.recordings = { $recording_quantity ->
    *[other] { $day_quantity ->
        *[other] { $days } ရက်အတွင်း အပိုင်း { $recordings } ခု
    }
}

journal.window.import.detail.provenance.importer = { $source_type } ထည့်သွင်းကိရိယာ

journal.window.import.detail.provenance.processed = { $finished_at } တွင် စီမံလုပ်ဆောင်ပြီး

journal.window.import.drop.already.imported = ဂျာနယ်ထဲတွင် ရှိပြီးဖြစ်သည်။

journal.window.import.drop.analyzing = { $filename } ကို စစ်ဆေးနေသည်…

journal.window.import.drop.aria = ထည့်သွင်းရန် ဖိုင်များ ဆွဲချပါ

journal.window.import.drop.choose = ဖိုင်များ ရွေးပါ…

journal.window.import.drop.clear = ရှင်း

journal.window.import.drop.confirm.cta = အသေးစိတ် အတည်ပြု

journal.window.import.drop.continue.cta = { $source } ဖြင့် ဆက်လုပ်

journal.window.import.drop.error.generic = ဤဖိုင်ကို မဖတ်နိုင်ခဲ့ပါ။ ထပ်စမ်းပါ။

journal.window.import.drop.fallback = { $source } · { $filename }

journal.window.import.drop.heading = ဤနေရာတွင် ဖိုင်များ ချပါ

journal.window.import.drop.open.existing = ရှိပြီးသား ထည့်သွင်းမှု ဖွင့်

journal.window.import.drop.override.error = ထည့်သွင်းကိရိယာ ပြောင်း၍မရပါ။ ထပ်စမ်းပါ။

journal.window.import.drop.override.label = ထည့်သွင်းကိရိယာ မှားနေပါသလား။

journal.window.import.drop.override.saving = ထည့်သွင်းကိရိယာ ပြောင်းနေသည်…

journal.window.import.drop.paste = စာသား ကူးထည့်

journal.window.import.drop.recognized = { $source } · { $filename } ကို မှတ်မိသိရှိပြီး

journal.window.import.drop.review.cta = မထည့်သွင်းမီ ပြန်စစ်

journal.window.import.drop.subtitle = Day One၊ Google Takeout၊ ChatGPT၊ PDF၊ အသံ သို့မဟုတ် ပုံများ — မည်သည့်အရာဖြစ်ကြောင်း ဂျာနယ်က ခွဲခြားပေးသည်။

journal.window.import.drop.sync.prompt.ics.body = iphone၊ ipad သို့မဟုတ် android ပေါ်ရှိ solstone အက်ပ်မှ ပြက္ခဒိန် အစီအစဉ်များကို အဆက်မပြတ် ထည့်သွင်းနိုင်သည်၊ သို့မဟုတ် ဤဖိုင်ကို တစ်ကြိမ်သာ ထည့်သွင်းနိုင်သည်။

journal.window.import.drop.sync.prompt.ics.heading = ပြက္ခဒိန် အစီအစဉ်များကို အဆက်မပြတ် ထည့်မည်လား၊ သို့မဟုတ် ဤဖိုင်ကို တစ်ကြိမ်သာ ထည့်မည်လား။

journal.window.import.drop.sync.prompt.ics.once = ဤဖိုင်ကို တစ်ကြိမ်သာ ထည့်သွင်း

journal.window.import.drop.sync.prompt.ics.sync = ရင်းမြစ်များတွင် ပြက္ခဒိန် ကြည့်

journal.window.import.field.label.context = ဆက်စပ်အကြောင်းအရာ

journal.window.import.field.label.date = ရက်စွဲ

journal.window.import.field.label.keep.originals = မူရင်းများ သိမ်းထား

journal.window.import.field.label.manifest.filename = ဖိုင်စာရင်းအမည်

journal.window.import.field.label.source = ရင်းမြစ်

journal.window.import.field.label.time.zone.in.recording.filenames = အသံဖိုင်အမည်များ၏ စံတော်ချိန်ဇုန်

journal.window.import.field.placeholder.e.g.paste.from.notes.app = ဥပမာ မှတ်စုအက်ပ်မှ ကူးထည့်ပါ

journal.window.import.field.placeholder.e.g.rae.lunch.with.joe = ဥပမာ rae က joe နှင့် နေ့လယ်စာစား

journal.window.import.field.placeholder.e.g.weekly.planning = ဥပမာ အပတ်စဉ် အစီအစဉ်

journal.window.import.field.placeholder.paste.text.here = ဤနေရာတွင် စာသား ကူးထည့်ပါ…

journal.window.import.field.placeholder.search.items = အရာများ ရှာပါ…

journal.window.import.guide.apple.health.line1 = { $slot1 } မှ ဖိုင်ထုတ်ယူပါ

journal.window.import.guide.apple.health.line11 = မထည့်သွင်းမီ

journal.window.import.guide.apple.health.line13 = ကိုယ်လက်လေ့ကျင့်ခန်း၊ အိပ်စက်မှု၊ သတိကပ် လေ့ကျင့်ချိန်၊ နှလုံးခုန်နှုန်းနှင့် အခြားတိုင်းတာချက်များ၊ ခြေလှမ်း၊ အကွာအဝေး စသည့် နေ့စဉ်စုစုပေါင်းများ၊ အစားအစာ၊ ရောဂါလက္ခဏာ စသည့် မှတ်တမ်းများကို ဖတ်သည်။ အခြားအရာအားလုံးကို ချန်လှပ်ထားပြီး ကျော်သွားသည့် အခြားမှတ်တမ်းအမျိုးအစားများကို အနှစ်ချုပ်တွင် ဖော်ပြသည်။ ဖတ်ထားသည့် အချက်အလက်ကို ဂျာနယ်ဖိုင်တွဲတွင် သိမ်း၍ ဖိုင်တွဲကို မိတ္တူကူးလျှင် ပါသွားမည်။ ကုဒ်ဝှက် အရန်သိမ်းပါက အရန်မိတ္တူတွင်လည်း ပါမည်။ ထုတ်ယူထားသည့်ဖိုင်ကို ထည့်သွင်းပြီးနောက် မသိမ်းပါ။

journal.window.import.guide.apple.health.line15 = တူညီသည့် ထုတ်ယူဖိုင်ကို ထပ်ထည့်သွင်းပါက ဖျက်ထားသည်များကိုသာ ပြန်ပါလာမည်။ အသစ်ထွက်သည့် ထုတ်ယူဖိုင်သည် အသစ်များကိုပါ ထပ်ထည့်သည်။ ခန္ဓာကိုယ် စာမျက်နှာတွင် ဖျောက်ထားသည့် ရက်သည် ဆက်လက် ဖျောက်ထားမည်။

journal.window.import.guide.apple.health.line3.v2 = iphone တွင် **Health** အက်ပ်ကို ဖွင့်ပါ

journal.window.import.guide.apple.health.line4.v2 = **Summary** ကို နှိပ်ပြီး ညာဘက်အပေါ်ရှိ ပုံ သို့မဟုတ် အမည်အတိုကို နှိပ်ပါ

journal.window.import.guide.apple.health.line5.v2 = **Export All Health Data** ကို နှိပ်ပြီး **Export** ကို နှိပ်ပါ။ မှတ်တမ်းရှည်လျှင် အချိန်ကြာနိုင်၍ ပြီးသည်အထိ အက်ပ်ကို ဖွင့်ထားပါ

journal.window.import.guide.apple.health.line6 = { $slot1 } ကို သင်အပ်လုဒ်တင်နေသည့် စက်သို့ ပို့ပါ။ mac သို့ { $slot2 } ဖြင့် ပို့နိုင်သည်၊ သို့မဟုတ် Files တွင် သိမ်းပြီး ကူးယူနိုင်သည်

journal.window.import.guide.apple.health.line7 = ဤနေရာတွင် အပ်လုဒ်တင်ပါ

journal.window.import.guide.apple.health.line9 = ချက်ချင်းနီးပါး ပြီးသွားပြီး ဖိုင် အလွန်သေးလျှင် ထုတ်ယူမှု မအောင်မြင်ပါ။ ထပ်ထုတ်ယူပါ။

journal.window.import.guide.apple.journal.line1 = { $slot1 } ထုတ်ယူဖိုင် ရယူပါ

journal.window.import.guide.apple.journal.line11 = တူညီသည့် ထုတ်ယူဖိုင်ကို ထပ်မံ ထည့်သွင်းပါက ဤနေရာတွင် ရှိပြီးသား မှတ်တမ်းများ၊ ဓာတ်ပုံများနှင့် အသံဖမ်းချက်များကို ကျော်သွားပြီး ပိုသစ်သည့် ထုတ်ယူဖိုင်က ပြောင်းလဲထားသည်များ သို့မဟုတ် အသစ်များကို ထည့်ပေးသည်။ ထည့်သွင်းပြီးနောက် ထုတ်ယူဖိုင် ကိုယ်တိုင်ကို မသိမ်းထားပါ။

journal.window.import.guide.apple.journal.line3.v2 = iphone သို့မဟုတ် ipad တွင် **Settings** ဖွင့်ပါ၊ **Apps**၊ **Journal**၊ ထို့နောက် **Export All Journal Entries** ကို နှိပ်ပြီး { $slot1 } ဖိုင်တွဲကို **Files** တွင် သိမ်းပါ။

journal.window.import.guide.apple.journal.line4.v2 = mac တွင် **Journal** ကို ဖွင့်ပါ၊ **File > Export** ကို ရွေးပြီး { $slot1 } ဖိုင်တွဲကို သိမ်းပါ။

journal.window.import.guide.apple.journal.line5 = ဤနေရာတွင် အပ်လုဒ်လုပ်ရန် { $slot1 } ဖိုင်တွဲကို .zip အဖြစ် ချုံ့ပါ၊ သို့မဟုတ် သင့် iphone၊ ipad သို့မဟုတ် mac ပေါ်ရှိ solstone အက်ပ်မှတစ်ဆင့် ဖိုင်တွဲကို ထည့်သွင်းပါ။

journal.window.import.guide.apple.journal.line7 = မထည့်သွင်းမီ

journal.window.import.guide.apple.journal.line9 = ဤထည့်သွင်းမှုသည် သင့်ထည့်သွင်းချက်များ၊ တုံ့ပြန်ရန် တောင်းဆိုချက်များ၊ စိတ်ခံစားချက်များ၊ နေရာများ၊ ကိုယ်လက်လေ့ကျင့်ခန်း ကတ်များ၊ ဓာတ်ပုံများနှင့် အသံဖိုင်များကို ဖတ်သည်။ အသံဖိုင်များကို နောက်ကွယ်တွင် စာသားပြောင်းပေးသည်။ HEIC ဓာတ်ပုံများ ပါဝင်စေရန် သင့် iphone၊ ipad သို့မဟုတ် mac ပေါ်ရှိ solstone အက်ပ်မှတစ်ဆင့် ဖိုင်တွဲကို ထည့်သွင်းပါ။ ထိုအက်ပ်က သင့်ဂျာနယ်ထဲသို့ မထည့်မီ JPEG သို့ ပြောင်းပေးသည်။ .zip ဖိုင်ကို တိုက်ရိုက် အပ်လုဒ်လုပ်ပါက HEIC ဓာတ်ပုံများကို ကျော်သွားပြီး မည်မျှ ချန်လှပ်ထားခဲ့ကြောင်း ဖော်ပြမည်။

journal.window.import.guide.chatgpt.line1 = { $slot1 } မှ မှတ်တမ်းကို ထုတ်ယူပါ

journal.window.import.guide.chatgpt.line3 = [{ $slot1 }]({ $slot2 }) ကို ဖွင့်ပါ

journal.window.import.guide.chatgpt.line4 = ဘယ်ဘက်အောက်ထောင့်ရှိ ပရိုဖိုင် အိုင်ကွန်ကို နှိပ်ပါ

journal.window.import.guide.chatgpt.line5 = { $slot1 } ကို ရွေးပါ

journal.window.import.guide.chatgpt.line6 = { $slot1 } သို့ သွားပါ

journal.window.import.guide.chatgpt.line7 = { $slot1 } ကို နှိပ်ပါ

journal.window.import.guide.chatgpt.line8 = ဒေါင်းလုဒ်လင့်ခ်ပါသည့် အီးမေးလ် ရောက်လာမည်။ မိနစ်အနည်းငယ် ကြာနိုင်သည်

journal.window.import.guide.chatgpt.line9 = အီးမေးလ်ထဲမှ { $slot1 } ဖိုင်ကို ဒေါင်းလုဒ်လုပ်ပါ

journal.window.import.guide.claude.line1 = { $slot1 } မှ မှတ်တမ်းကို ထုတ်ယူပါ

journal.window.import.guide.claude.line3 = [{ $slot1 }]({ $slot2 }) ကို ဖွင့်ပါ

journal.window.import.guide.claude.line4 = ဘယ်ဘက်အောက်ထောင့်ရှိ ပရိုဖိုင် အိုင်ကွန်ကို နှိပ်ပါ

journal.window.import.guide.claude.line5 = { $slot1 } ကို ရွေးပါ

journal.window.import.guide.claude.line6 = ဘေးဘက်စာရင်းတွင် { $slot1 } ကို ရွေးပြီး { $slot2 } အပိုင်းအထိ ရွှေ့ပါ

journal.window.import.guide.claude.line7 = { $slot1 } ကို နှိပ်ပါ

journal.window.import.guide.claude.line8 = ဒေါင်းလုဒ်လင့်ခ်ပါသည့် အီးမေးလ် ရောက်လာမည်

journal.window.import.guide.claude.line9 = အီးမေးလ်ထဲမှ { $slot1 } ဖိုင်ကို ဒေါင်းလုဒ်လုပ်ပါ

journal.window.import.guide.day.one.copy = မူရင်းကို ဆက်သိမ်းထားပါက ရွေးထားသည့် ရက်စွဲများ ပြင်ပရှိ မှတ်တမ်းများအပါအဝင် { $slot1 } တစ်ခုလုံးကို သိမ်းပေးမည်။

journal.window.import.guide.day.one.export = { $slot1 } တွင် ဂျာနယ်ကို { $slot2 } အဖြစ် ထုတ်ယူပြီး ထည့်သွင်းလိုသည့် မီဒီယာများ ထည့်ပါ။ ထုတ်ယူဖိုင်ကို zip ချုံ့ထားမြဲ ထားပါ။

journal.window.import.guide.day.one.review = ဂျာနယ်က { $slot1 } ကို စစ်ဆေးပြီးသည်နှင့် ထည့်သွင်းမှုကြောင့် ပြောင်းလဲမည့် ရက်အရေအတွက်ကို ကြည့်ရန် ရက်စွဲအပိုင်းအခြား ရွေးပါ။

journal.window.import.guide.daylio.export = { $slot1 } တွင် { $slot2 } ကို ဖွင့်ပြီး { $slot3 }၊ ထို့နောက် { $slot4 } ကို ရွေးပါ။

journal.window.import.guide.daylio.media = ဓာတ်ပုံများနှင့် အသံမှတ်စုများသည် { $slot1 } တွင် ကျန်ရှိမည်။ { $slot2 } တွင် မှတ်တမ်းများကို စာသားအဖြစ် ပါဝင်သည်။

journal.window.import.guide.daylio.share = ဖိုင်ကို solstone အက်ပ်သို့ မျှဝေပါ သို့မဟုတ် ဤနေရာတွင် ရွေးပါ။

journal.window.import.guide.daylio.title = { $slot1 } ထုတ်ယူဖိုင် ရယူပါ

journal.window.import.guide.facebook.download = ဖိုင်များ အသင့်ဖြစ်လျှင် { $slot1 } က အသိပေးမည်။ လင့်ခ်များ သက်တမ်းကုန်တတ်၍ မကြာမီ ဒေါင်းလုဒ်လုပ်ပါ။

journal.window.import.guide.facebook.encrypted = အစမှအဆုံး ကုဒ်ဝှက်ထားသည့် { $slot1 } ချတ်များသည် သီးခြား ဒေါင်းလုဒ်တွင် ပါသည်။ ဤထည့်သွင်းမှုတွင် ထို { $slot2 } ကို ထည့်သွင်း၍ မရပါ။

journal.window.import.guide.facebook.format = ဖော်မတ်အဖြစ် { $slot1 } ကို ရွေးပြီး ရက်စွဲအပိုင်းအခြားအဖြစ် အချိန်အားလုံးကို ရွေးပါ။ အခြားအရာများ ရွေးထားပြီး ဖြစ်နေနိုင်သည်။

journal.window.import.guide.facebook.left = သင့်ဂျာနယ်သည် ပို့စ်များနှင့် အယ်လ်ဘမ်များရှိ ပုံများ၏ မိတ္တူအသေးများကို သိမ်းသည်၊ သင်ရွေးချယ်လျှင် ချတ်ပုံများ၏ မိတ္တူအသေးများကိုလည်း သိမ်းသည်။ ဗီဒီယို၊ { $slot1 } အသံမက်ဆေ့ချ်နှင့် မူရင်းအရွယ်အစား ပုံများ မပါဝင်ပါ။

journal.window.import.guide.facebook.open = { $slot1 } တွင် ဆက်တင်များကို ဖွင့်ပြီး အချက်အလက်များ ထုတ်ယူရန် ရွေးချယ်စရာကို ရှာပါ။ သင့်စက်သို့ ထုတ်ယူရန် ရွေးပါ။

journal.window.import.guide.facebook.several = { $slot1 } တစ်ခုထက်ပို၍ ရပါက သင့်ပို့စ်များ သို့မဟုတ် ချတ်များ ပါသည့် ဖိုင်ဖြင့် စတင်ပါ။ ပုံများနှင့် ဗီဒီယိုများသာ ပါသည့် ဖိုင်များကို ထည့်သွင်းမှု မစတင်မီ ၎င်းတွင် ထည့်နိုင်သည်။

journal.window.import.guide.facebook.sign.in = ထည့်သွင်းပြီးနောက် ဂျာနယ်သည် { $slot1 } ကို မသိမ်းထားပါ။ ဒေါင်းလုဒ်လုပ်ထားသည့်ဖိုင်တွင် သိမ်းထားသည့် { $slot2 } လက်မှတ်ထိုးဝင်မှု ပါနိုင်၍ ပြီးလျှင် ဖျက်ပါ။

journal.window.import.guide.gemini.line1 = { $slot1 } မှ မှတ်တမ်းကို ထုတ်ယူပါ

journal.window.import.guide.gemini.line10 = ရပြီဆိုလျှင် { $slot1 } ဖိုင်ကို ဒေါင်းလုဒ်လုပ်ပါ

journal.window.import.guide.gemini.line3 = [{ $slot1 }]({ $slot2 }) သို့ သွားပါ

journal.window.import.guide.gemini.line4 = { $slot1 } ကို နှိပ်ပါ

journal.window.import.guide.gemini.line5 = အောက်သို့ ရွှေ့ပြီး { $slot1 } ကိုသာ ရွေးပါ

journal.window.import.guide.gemini.line6 = { $slot1 } ကို နှိပ်ပြီး { $slot2 } မှလွဲ၍ အခြားရွေးထားသည်များကို ဖြုတ်ပါ

journal.window.import.guide.gemini.line7 = { $slot1 } ကို နှိပ်ပါ။ အောက်သို့ ရွှေ့ပြီး { $slot2 } ကို နှိပ်ပါ

journal.window.import.guide.gemini.line8 = { $slot1 }၊ ဖိုင်အမျိုးအစား { $slot2 } နှင့် လိုချင်သည့် ဖိုင်အရွယ်အစားကို ရွေးပါ

journal.window.import.guide.gemini.line9 = { $slot1 } ကို နှိပ်ပါ။ မှတ်တမ်းပမာဏပေါ် မူတည်၍ မိနစ်ပိုင်းမှ နာရီပိုင်းအထိ ကြာနိုင်သည်

journal.window.import.guide.ics.line1 = { $slot1 }

journal.window.import.guide.ics.line10 = ထုတ်ယူလိုသည့် ပြက္ခဒိန်ကို ဘေးဘက်စာရင်းတွင် ရွေးပါ

journal.window.import.guide.ics.line11 = { $slot1 } သို့ သွားပါ

journal.window.import.guide.ics.line12 = { $slot1 } ဖိုင်ကို သိမ်းပါ

journal.window.import.guide.ics.line13 = ဤနေရာတွင် အပ်လုဒ်တင်ပါ

journal.window.import.guide.ics.line15 = { $slot1 }

journal.window.import.guide.ics.line17 = [{ $slot1 } ပြက္ခဒိန်]({ $slot2 }) ကို ဖွင့်ပါ

journal.window.import.guide.ics.line18 = { $slot1 } သို့ သွားပါ

journal.window.import.guide.ics.line19 = { $slot1 } ကို ရွေးပါ

journal.window.import.guide.ics.line20 = { $slot1 } အောက်တွင် ပြက္ခဒိန်ကို ရွေးပြီး { $slot2 } ကို ရွေးပါ

journal.window.import.guide.ics.line21 = ဒေါင်းလုဒ်လုပ်ရန် { $slot1 } လင့်ခ်ကို နှိပ်ပါ

journal.window.import.guide.ics.line22 = { $slot1 } ဖိုင်ကို ဤနေရာတွင် အပ်လုဒ်တင်ပါ

journal.window.import.guide.ics.line3 = [{ $slot1 } ဆက်တင်များ]({ $slot2 }) ကို ဖွင့်ပါ

journal.window.import.guide.ics.line4 = { $slot1 } ကို နှိပ်ပါ။ ပြက္ခဒိန်တစ်ခုစီအတွက် { $slot3 } ဖိုင်များပါသည့် { $slot2 } ဖိုင်ကို ဒေါင်းလုဒ်လုပ်မည်

journal.window.import.guide.ics.line5 = { $slot1 } ဖိုင်ကို ဤနေရာတွင် အပ်လုဒ်တင်ပါ

journal.window.import.guide.ics.line7 = { $slot1 }

journal.window.import.guide.ics.line9 = Mac တွင် { $slot1 } အက်ပ်ကို ဖွင့်ပါ

journal.window.import.guide.journal.archive.line1 = ဂျာနယ် ရွှေ့ခြင်း

journal.window.import.guide.journal.archive.line3 = ရွှေ့လိုသည့် ဂျာနယ်၏ ထည့်သွင်းမှုစာမျက်နှာကို ဖွင့်ပါ။

journal.window.import.guide.journal.archive.line4 = { $slot1 } ကို ရွေးပြီး { $slot2 } ကို ရွေးပါ။

journal.window.import.guide.journal.archive.line5 = ဒေါင်းလုဒ်လုပ်ထားသည့် { $slot1 } ကို ဤဂျာနယ်သို့ ယူလာပါ။

journal.window.import.guide.journal.archive.line6 = { $slot1 } ကို ဤနေရာတွင် တင်ပါ။ ပါဝင်သည့်ရက်များကို စစ်ရန် { $slot2 } ကို ရွေးပြီး ပေါင်းစည်းရန် { $slot3 } ကို ရွေးပါ။

journal.window.import.guide.journal.archive.line8 = အခြားဂျာနယ်က အခြားကွန်ပျူတာတွင် ရှိလျှင် ထိုဂျာနယ်၏ ထည့်သွင်းမှုစာမျက်နှာမှ { $slot1 } ကို ဦးစွာ ဒေါင်းလုဒ်လုပ်ပြီး ဤနေရာတွင် တင်ပါ။

journal.window.import.guide.journal.archive.v2.heading = အခြားဂျာနယ်မှ ထုတ်ယူထားသည့်ဖိုင်ကို ပေါင်းစည်း

journal.window.import.guide.journal.archive.v2.intro = ပေါင်းစည်းလျှင် ဤဂျာနယ်ထဲသို့ ထပ်ထည့်မည်။ မည်သည့်အရာကိုမျှ ယခင်အခြေအနေသို့ ပြန်မပြောင်းနိုင်ပါ။

journal.window.import.guide.journal.archive.v2.note = .zip ဖိုင်သည် ဖတ်နိုင်သည့် ဂျာနယ်မိတ္တူ ဖြစ်သည်။ ပေါင်းစည်းပြီးလျှင် ဒေါင်းလုဒ်များထဲမှ ဖယ်ရှားပါ။

journal.window.import.guide.journal.archive.v2.step1 = အခြားဂျာနယ်တွင် .zip မိတ္တူအပြည့် ပြင်ဆင်ရန် ထုတ်ယူရာ စာမျက်နှာကို ဖွင့်ပါ။

journal.window.import.guide.journal.archive.v2.step2 = ထို .zip ဖိုင်ကို ဤကွန်ပျူတာသို့ ယူလာပြီး အောက်တွင် အပ်လုဒ်တင်ပါ။

journal.window.import.guide.journal.archive.v2.step3 = ဖိုင်ထဲတွင် ပါသည့်အရာများကို စစ်ရန် အစမ်းကြည့်ကို ရွေးပါ။ ဤဂျာနယ်ထဲသို့ ပေါင်းစည်းရန် အတည်ပြုပါ။

journal.window.import.guide.linkedin.also = ဤထည့်သွင်းမှုသည် သင့်ဆောင်းပါးများ၊ ထောက်ခံချက်များ၊ ပရိုဖိုင်နှင့် သင် ရေးခဲ့သည့် ချတ်များကိုလည်း ထည့်သွင်းသည်။

journal.window.import.guide.linkedin.choose = ပိုကြီးသည့် ဒေတာစုစည်းဖိုင်ကို ရွေးပြီး တောင်းဆိုပါ။ ပိုသေးသည့် ရွေးချယ်စရာများတွင် သင့်ပို့စ်များ၊ မှတ်ချက်များနှင့် တုံ့ပြန်မှုများ မပါဝင်ပါ။

journal.window.import.guide.linkedin.discard = ထည့်သွင်းပြီးနောက် ဂျာနယ်သည် { $slot1 } ကို မသိမ်းထားပါ။ ဒေါင်းလုဒ်လုပ်ထားသည့်ဖိုင်တွင် သင့်မက်ဆေ့ချ်များနှင့် အကောင့်အသေးစိတ် ကျန်ရှိနေနိုင်၍ ပြီးလျှင် ဖျက်ပါ။

journal.window.import.guide.linkedin.download = ထိုအီးမေးလ် ရပြီးနောက် မကြာမီ { $slot1 } ကို ဒေါင်းလုဒ်လုပ်ပါ။ လင့်ခ်သည် 72 နာရီအကြာတွင် အလုပ်မလုပ်တော့ပါ။

journal.window.import.guide.linkedin.left = ပုံများ၊ ဗီဒီယိုများ သို့မဟုတ် မက်ဆေ့ချ်များတွင် ပို့ထားသည့် ဖိုင်များကို မထည့်သွင်းပါ။

journal.window.import.guide.linkedin.open = ကွန်ပျူတာတွင် { $slot1 } ၏ ဒေတာ ကိုယ်ရေးကိုယ်တာ လုံခြုံမှု ဆက်တင်များကို ဖွင့်ပြီး သင့်ဒေတာမိတ္တူ ရယူရန် ရွေးချယ်စရာကို ရှာပါ။

journal.window.import.guide.linkedin.wait = { $slot1 } သည် အီးမေးလ်တစ်စောင်ကို မိနစ်ပိုင်းအတွင်း ပို့နိုင်ပြီး နောက်တစ်စောင်ကို အများဆုံး နှစ်ရက်အကြာတွင် ပို့နိုင်သည်။ အားလုံးပါဝင်သည့် ဒုတိယအီးမေးလ်ကို စောင့်ပါ။

journal.window.import.guide.mem.open = ကွန်ပျူတာပေါ်ရှိ { $slot1 } တွင် ဆက်တင်များကို ဖွင့်ပြီး "{ $slot2 }" ကို ရွေးကာ "{ $slot3 }" ကို ရွေးပါ။

journal.window.import.guide.mem.choose = "{ $slot1 }" ကို ရွေးပြီး ထုတ်ယူမှုကို စတင်ပါ။

journal.window.import.guide.mem.download = အဆင်သင့်ဖြစ်လျှင် { $slot1 } ကို ဒေါင်းလုဒ်လုပ်ပြီး မပြောင်းလဲဘဲ ထည့်သွင်းပါ။ ဖြည်မထားပါနှင့်။

journal.window.import.guide.mem.also = မှတ်စုတစ်ခုစီသည် { $slot1 } တွင် သင်ဖန်တီးခဲ့သည့်နေ့သို့ ၎င်း၏ စုစည်းမှုအမည်များနှင့်အတူ ရောက်ပါသည်။ ၎င်း၏ပုံများလည်း ထိုနေ့သို့ပင် ရောက်ပါသည်။ အစည်းအဝေး စာသားမှတ်တမ်းကို မှတ်စုထဲတွင် ပါလျှင် သို့မဟုတ် မှတ်စုက လင့်ခ်ချိတ်ထားသည့် စာသားဖိုင်ထဲတွင် ပါလျှင် ထည့်သွင်းပါသည်။

journal.window.import.guide.mem.left = အသံဖမ်းမှတ်တမ်းများ၊ PDF များနှင့် အခြားဖိုင်များကို မထည့်သွင်းနိုင်သေးပါ။ သင့်အသံဖမ်းမှတ်တမ်းများကို သိမ်းထားရန် အသံဖမ်းမှတ်တမ်းများကို ရွေးပြီး ဒုတိယအကြိမ် ထုတ်ယူကာ ထို { $slot1 } ကို သိမ်းထားပါ။

journal.window.import.guide.mem.discard = ထည့်သွင်းပြီးနောက် ဂျာနယ်သည် ၎င်း၏ { $slot1 } မိတ္တူကို ဖျက်ပါသည်။ ဒေါင်းလုဒ်လုပ်ထားသည့်ဖိုင်ကို သိမ်းထားပါ။ { $slot2 } သည် 2027 ခုနှစ် ဇန်နဝါရီ 15 ရက်တွင် ပိတ်မည်ဖြစ်ပြီး ထို့နောက် ထပ်မံ ထုတ်ယူ၍ မရတော့ပါ။

journal.window.import.guide.step.number = အဆင့် { $step_number }

journal.window.import.guide.strava.line1 = { $slot1 } မှ ဖိုင်ဒေါင်းလုဒ်လုပ်ပါ

journal.window.import.guide.strava.line10 = ဓာတ်ပုံနှင့် အခြားအရာများ ပါ၍ ဒေါင်းလုဒ်ဖိုင် ကြီးနိုင်သည်။ ဤထည့်သွင်းမှုက အထဲရှိ ကိုယ်လက်လေ့ကျင့်ခန်းစာရင်း { $slot1 } ကိုသာ ဖွင့်သည်။ အခြားအရာများကို မတင်လိုလျှင် ဖိုင်ကို ဖြည်ပြီး ထိုဖိုင်ကိုသာ တင်ပါ။

journal.window.import.guide.strava.line12 = မထည့်သွင်းမီ

journal.window.import.guide.strava.line14 = ကိုယ်လက်လေ့ကျင့်ခန်းများကို ဂျာနယ်ဖိုင်တွဲတွင် သိမ်းသည်။ ဖိုင်တွဲကို မိတ္တူကူးလျှင် ၎င်းတို့ပါပြီး ကုဒ်ဝှက် အရန်သိမ်းပါက အရန်မိတ္တူထဲတွင်လည်း ပါသည်။ ထည့်သွင်းပြီးနောက် { $slot1 } ဒေါင်းလုဒ်ဖိုင်ကို မသိမ်းထားပါ။

journal.window.import.guide.strava.line3 = ကွန်ပျူတာတွင် strava.com သို့ ဝင်ပါ။ { $slot1 } က ဝဘ်ဆိုက်တွင်သာ ဒေါင်းလုဒ်ပေးသည်။ အက်ပ်တွင် မရပါ

journal.window.import.guide.strava.line4 = ညာဘက်အပေါ်ရှိ အမည်ပေါ်သို့ ညွှန်တံတင်ပြီး { $slot1 } ကို ရွေးပါ

journal.window.import.guide.strava.line5 = { $slot1 } ကို ရွေးပြီး { $slot3 } အောက်တွင် { $slot2 } ကို ရွေးပါ

journal.window.import.guide.strava.line6 = { $slot1 } ကို ရွေးပါ

journal.window.import.guide.strava.line7 = { $slot1 } က လင့်ခ်ကို အီးမေးလ်ဖြင့် ပို့မည်။ နာရီအနည်းငယ် ကြာနိုင်သည်။ { $slot2 } ဖိုင်ကို ဒေါင်းလုဒ်လုပ်ပါ

journal.window.import.guide.strava.line8 = ဤနေရာတွင် အပ်လုဒ်တင်ပါ

journal.window.import.handoff.busy = အက်ပ်က ဖိုင်များ ထည့်နေဆဲဖြစ်သည်။ ခဏနေ ထပ်စမ်းပါ။

journal.window.import.handoff.cancelled = ဖိုင် မရွေးထားပါ

journal.window.import.handoff.date = ရက်စွဲ ရွေးပါ။ ဂျာနယ်ကို ရွေးစေလိုလျှင် အကွက်ကို ချန်ထားပါ။

journal.window.import.handoff.delivered = { $name } ဂျာနယ်ထဲ ရောက်ပါပြီ

journal.window.import.handoff.device = { $device } မှ

journal.window.import.handoff.health.expiry = ဆိုင်းထားသည့် မိတ္တူကို ဂျာနယ်က မဖယ်ရှားမီ ဤထုတ်ယူထားသည့်ဖိုင်ကို တစ်နာရီအတွင်း စစ်ဆေးပါ။

journal.window.import.handoff.health.review = Apple Health ထည့်သွင်းမှု စစ်ဆေး

journal.window.import.handoff.health.unavailable = ထုတ်ယူထားသည့် ဤဖိုင်ကို ဖွင့်မရပါ။ စစ်ဆေးရန် ထပ်ရွေးပါ။

journal.window.import.handoff.notebook = မှတ်စုစာအုပ် အမည် (မဖြည့်လည်းရသည်)

journal.window.import.handoff.origin.android = android အတွက် solstone အက်ပ်မှ

journal.window.import.handoff.origin.browser = ဘရောက်ဇာမှ

journal.window.import.handoff.origin.cli = အမိန့်ပေးလိုင်းမှ

journal.window.import.handoff.origin.desktop = ကွန်ပျူတာမှ

journal.window.import.handoff.origin.ios = iphone နှင့် ipad အတွက် solstone အက်ပ်မှ

journal.window.import.handoff.origin.linux = linux အတွက် solstone အက်ပ်မှ

journal.window.import.handoff.origin.macos = mac အတွက် solstone အက်ပ်မှ

journal.window.import.handoff.origin.mobile = မိုဘိုင်းစက်မှ

journal.window.import.handoff.origin.windows = windows အတွက် solstone အက်ပ်မှ

journal.window.import.handoff.refused = အက်ပ်က ဤဖိုင်ကို မထည့်နိုင်ခဲ့ပါ။ ထပ်စမ်းပါ။

journal.window.import.handoff.sending = { $name } ကို ပို့နေသည်

journal.window.import.handoff.waiting = { $name } ကို ပို့ရန် စောင့်နေသည်

journal.window.import.history.archive.left.out = { $quantity ->
    *[other] စုစည်းဖိုင်ထဲမှ { $count } ခု ချန်လှပ်ထားခဲ့သည်
}

journal.window.import.history.archive.processing = { $quantity ->
    *[other] { $count } ခု စီမံလုပ်ဆောင်ရန် စောင့်နေသည်
}

journal.window.import.history.archive.rejected = { $quantity ->
    *[other] အပိုင်း { $count } ခု လက်မခံပါ
}

journal.window.import.history.archive.remaining = { $quantity ->
    *[other] { $count } ခု သိမ်းရန် ကျန်သည်
}

journal.window.import.history.archive.saved = { $quantity ->
    *[other] အပိုင်း { $count } ခု သိမ်းပြီး
}

journal.window.import.history.archive.unavailable = { $quantity ->
    *[other] { $count } ခု မရနိုင်ပါ
}

journal.window.import.history.count.entries.unknown = {
    $import_quantity ->
    *[other] ထည့်သွင်းမှု { $imports } ခု၊ အရေအတွက် မရနိုင်ပါ။
}

journal.window.import.history.count.summary = { $import_quantity ->
    *[other] { $entry_quantity ->
        *[other] ထည့်သွင်းမှု { $imports } ခု၊ ထည့်သွင်းချက် { $entries } ခု။
    }
}

journal.window.import.history.load.more.count = { $total_quantity ->
    *[other] { $shown_quantity ->
        *[other] နောက်ထပ်ပြ ({ $total_count } ခုအနက် { $shown_count } ခု ပြထားသည်)
    }
}

journal.window.import.history.stalled.import = ဆက်မလုပ်နိုင်ဘဲ ရပ်နေသည်။ 10 မိနစ်အတွင်း အခြေအနေ မပြောင်းပါ။ ထည့်သွင်းမှု ID { $import_id }။

journal.window.import.import.delete.copy.back.back = နောက်သို့

journal.window.import.import.delete.copy.bodyunknown.the.body.data.it.brought.in = ထည့်သွင်းခဲ့သည့် ခန္ဓာကိုယ်ဆိုင်ရာ အချက်အလက်

journal.window.import.import.delete.copy.busy.this.is.already.being.moved.or = ရွှေ့နေဆဲ သို့မဟုတ် အပြီးဖျက်နေဆဲ ဖြစ်သည်။ တစ်မိနစ်ခန့်အကြာတွင် စာမျက်နှာ ပြန်တင်ပြီး စစ်ဆေးပါ။

journal.window.import.import.delete.copy.cancel.cancel = ပယ်ဖျက်

journal.window.import.import.delete.copy.delete.delete = ဖျက်

journal.window.import.import.delete.copy.done.done = ပြီးပြီ

journal.window.import.import.delete.copy.eraseimporting.this.wasn.t.erased.because.it = ထည့်သွင်းနေဆဲဖြစ်၍ အပြီးမဖျက်ခဲ့ပါ။ ထည့်သွင်းပြီးမှ ထပ်စမ်းပါ။

journal.window.import.import.delete.copy.eraseother.this.wasn.t.erased.try.again = အပြီးမဖျက်ခဲ့ပါ။ ထပ်စမ်းပါ။

journal.window.import.import.delete.copy.hideday.a.day.you.hide.on.the = ခန္ဓာကိုယ် စာမျက်နှာတွင် ဖျောက်ထားသည့် ရက်သည် ပြန်ထည့်သွင်းပါက သို့မဟုတ် ပြန်ထပ်တူညှိပါက ဆက်လက် ဖျောက်ထားမည်။

journal.window.import.import.delete.copy.importing.this.wasn.t.moved.because.it = ထည့်သွင်းနေဆဲဖြစ်၍ မရွှေ့ခဲ့ပါ။ ထည့်သွင်းပြီးမှ ထပ်စမ်းပါ။

journal.window.import.import.delete.copy.message.it.may.already.be.back.in = ဂျာနယ်ထဲ ပြန်ရောက်နေပြီ ဖြစ်နိုင်သည်။ စာမျက်နှာ ပြန်တင်ပြီး စစ်ဆေးပါ။

journal.window.import.import.delete.copy.message.it.may.already.be.erased.reload = အပြီးဖျက်ပြီး ဖြစ်နိုင်သည်။ စာမျက်နှာ ပြန်တင်ပြီး စစ်ဆေးပါ။

journal.window.import.import.delete.copy.message.it.may.already.be.in.the = အမှိုက်ပုံးထဲ ရောက်နေပြီ ဖြစ်နိုင်သည်။ စာမျက်နှာ ပြန်တင်ပြီး စစ်ဆေးပါ။

journal.window.import.import.delete.copy.message.it.s.back.in.your.journal = ဂျာနယ်ထဲ ပြန်ရောက်ပြီ။

journal.window.import.import.delete.copy.message.it.s.in.the.trash.you = အမှိုက်ပုံးထဲတွင် ရှိသည်။ ထိုနေရာမှ ထပ်စမ်းနိုင်သည်။

journal.window.import.import.delete.copy.message.it.s.still.in.the.trash = အမှိုက်ပုံးထဲတွင် ရှိနေဆဲဖြစ်သည်။ ထိုနေရာမှ ထပ်စမ်းနိုင်သည်။

journal.window.import.import.delete.copy.message.it.s.still.in.your.journal = သင့်ဂျာနယ်ထဲတွင် ရှိနေသေးသည်။

journal.window.import.import.delete.copy.message.they.may.already.be.back.in = ဂျာနယ်ထဲ ပြန်ရောက်နေပြီ ဖြစ်နိုင်သည်။ စာမျက်နှာ ပြန်တင်ပြီး စစ်ဆေးပါ။

journal.window.import.import.delete.copy.message.they.may.already.be.erased.reload = အပြီးဖျက်ပြီး ဖြစ်နိုင်သည်။ စာမျက်နှာ ပြန်တင်ပြီး စစ်ဆေးပါ။

journal.window.import.import.delete.copy.message.they.may.already.be.in.the = အမှိုက်ပုံးထဲ ရောက်နေပြီ ဖြစ်နိုင်သည်။ စာမျက်နှာ ပြန်တင်ပြီး စစ်ဆေးပါ။

journal.window.import.import.delete.copy.message.they.re.back.in.your.journal = ဂျာနယ်ထဲ ပြန်ရောက်ပြီ။

journal.window.import.import.delete.copy.message.they.re.still.in.the.trash = အမှိုက်ပုံးထဲတွင် ရှိနေဆဲဖြစ်သည်။ ထိုနေရာမှ ထပ်စမ်းနိုင်သည်။

journal.window.import.import.delete.copy.oneunknown.any.of.its.segments.waiting.in = အမှိုက်ပုံးထဲတွင် သီးသန့် ရှိနေသည့် ၎င်း၏ အပိုင်းများကိုပါ တစ်ပါတည်း အပြီးဖျက်မည်။

journal.window.import.import.delete.copy.opentrash.open.trash = အမှိုက်ပုံး ဖွင့်

journal.window.import.import.delete.copy.originalunknown.any.original.file.it.kept = သိမ်းထားသည့် မူရင်းဖိုင်

journal.window.import.import.delete.copy.other.this.wasn.t.moved.try.again = မရွှေ့ခဲ့ပါ။ ထပ်စမ်းပါ။

journal.window.import.import.delete.copy.recover.recover = ပြန်လည်ရယူ

journal.window.import.import.delete.copy.row.its.row.in.your.import.history = ထည့်သွင်းမှုမှတ်တမ်းရှိ ၎င်း၏အတန်း

journal.window.import.import.delete.copy.segmentsunknown.the.segments.it.brought.in = ထည့်သွင်းခဲ့သည့် အပိုင်းများ

journal.window.import.import.delete.copy.select.select = ရွေး

journal.window.import.import.delete.copy.selectall.select.all = အားလုံး ရွေး

journal.window.import.import.delete.copy.title.couldn.t.erase.those = အပြီးမဖျက်နိုင်ခဲ့ပါ

journal.window.import.import.delete.copy.title.couldn.t.move.that.to.the = အမှိုက်ပုံးသို့ မရွှေ့နိုင်ခဲ့ပါ

journal.window.import.import.delete.copy.title.couldn.t.move.those.to.the = ထိုအရာများကို အမှိုက်ပုံးသို့ ရွှေ့၍မရပါ

journal.window.import.import.delete.copy.title.couldn.t.recover.those = ထိုအရာများကို ပြန်လည်ရယူ၍မရပါ

journal.window.import.import.delete.copy.title.moved.to.the.trash = အမှိုက်ပုံးသို့ ရွှေ့ပြီး

journal.window.import.import.delete.copy.title.your.journal.didn.t.answer = ဂျာနယ်က မတုံ့ပြန်ပါ

journal.window.import.import.delete.copy.workoutsunknown.the.workouts.it.brought.in = ထည့်သွင်းခဲ့သည့် ကိုယ်လက်လေ့ကျင့်ခန်းများ

journal.window.import.import.source.names.audio.archive.audio.archive = အသံမှတ်တမ်းစု

journal.window.import.import.source.names.audio.audio.folder = အသံဖိုင်တွဲ

journal.window.import.import.source.names.document.document = စာရွက်စာတမ်း

journal.window.import.import.source.names.ics.calendar = ပြက္ခဒိန်

journal.window.import.import.source.names.image.image = ပုံ

journal.window.import.import.source.names.journal.archive.journal = ဂျာနယ်

journal.window.import.import.source.names.quick.quick.import = အမြန်ထည့်သွင်းမှု

journal.window.import.import.source.names.recording.meeting.audio = အစည်းအဝေးအသံ

journal.window.import.import.source.names.text.text = စာသား

journal.window.import.import.view.choose.the.time.zone.in.the = အသံဖိုင်အမည်များ၏ စံတော်ချိန်ဇုန်ကို ရွေးပါ သို့မဟုတ် ဖိုင်စာရင်းအမည် ထည့်ပါ။

journal.window.import.import.view.could.not.read.the.archive.size = စုစည်းဖိုင်၏ ပမာဏကို ဖတ်မရပါ

journal.window.import.import.view.could.not.read.the.import.size = ထည့်သွင်းမည့် ပမာဏကို ဖတ်မရပါ

journal.window.import.import.view.import.failed = ထည့်သွင်းမှု မအောင်မြင်ပါ

journal.window.import.import.view.import.status.unavailable = ထည့်သွင်းမှု အခြေအနေ မရနိုင်ပါ

journal.window.import.import.view.import.unconfirmed = ထည့်သွင်းမှုကို အတည်မပြုရသေးပါ

journal.window.import.import.view.nothing.new = အသစ် မရှိပါ

journal.window.import.import.view.path.not.found = ဖိုင်လမ်းကြောင်း မတွေ့ပါ

journal.window.import.import.view.please.enter.the.path.to.your = ဖိုင်တွဲ၏ လမ်းကြောင်းကို ထည့်ပါ။

journal.window.import.import.view.please.select.a.file.to.import = ထည့်သွင်းမည့် ဖိုင်ကို ရွေးပါ။

journal.window.import.import.view.recordings.saved = ထည့်သွင်းမှု သိမ်းပြီး

journal.window.import.import.view.recordings.saved.processing.continues = အသံဖိုင်များ သိမ်းပြီး၊ ဆက်စီမံနေသည်

journal.window.import.import.view.validation.failed = မှန်ကန်မှု စစ်ဆေးချက် မအောင်မြင်ပါ

journal.window.import.journal.archive.confirm.action = ဂျာနယ်ထဲသို့ ပေါင်းစည်း

journal.window.import.journal.archive.confirm.body.days = { $days_quantity ->
    *[other] ဤဂျာနယ်ထဲသို့ { $days } ရက်စာ၊ လူများ၊ ကဏ္ဍများနှင့် ထည့်သွင်းမှုများ ဝင်လာမည်။ ပေါင်းစည်းပြီးလျှင် မူလအတိုင်း ပြန်ထား၍ မရသလို ထည့်သွင်းမှုတစ်ခုအဖြစ်လည်း ဖယ်ရှား၍ မရပါ။ ဤဂျာနယ်၏ ဆက်တင်များ၊ ချိတ်ဆက်မှုများနှင့် အရန်မိတ္တူတို့ ယခင်အတိုင်း ရှိမည်။
}

journal.window.import.journal.archive.confirm.body.generic = ဤဂျာနယ်ထဲသို့ ရက်အလိုက် မှတ်တမ်းများ၊ လူများ၊ ကဏ္ဍများနှင့် ထည့်သွင်းမှုများ ဝင်လာမည်။ ပေါင်းစည်းပြီးလျှင် မူလအတိုင်း ပြန်ထား၍ မရသလို ထည့်သွင်းမှုတစ်ခုအဖြစ်လည်း ဖယ်ရှား၍ မရပါ။ ဤဂျာနယ်၏ ဆက်တင်များ၊ ချိတ်ဆက်မှုများနှင့် အရန်မိတ္တူတို့ ယခင်အတိုင်း ရှိမည်။

journal.window.import.journal.archive.confirm.cancel = သီးခြားစီ ထား

journal.window.import.journal.archive.confirm.title = ထုတ်ယူထားသည့် ဤဖိုင်ကို ဂျာနယ်ထဲသို့ ပေါင်းစည်းမည်လား။

journal.window.import.journal.archive.start.merge = ပေါင်းစည်းမှု စတင်

journal.window.import.keep.description = Google Takeout ထုတ်ယူမှုမှ Google Keep မှတ်စုများ၊ စစ်ဆေးရန်စာရင်းများ၊ ပူးတွဲဖိုင်များနှင့် Blogger ဘလော့ဂ်များကို ထည့်သွင်းပါ

journal.window.import.keep.guide = Google Takeout တွင် Keep၊ Blogger သို့မဟုတ် နှစ်ခုလုံးကို ရွေးပြီး ZIP အဖြစ် ထုတ်ယူပါ။ ဝင်လာမည့်အရာများကို ပြန်စစ်ရန် ထို ZIP ကို ဤနေရာတွင် ရွေးပါ။ Keep မှတ်စုများအတွက် ပူးတွဲဖိုင် မိတ္တူများကို သိမ်းထားမည်လားလည်း ရွေးနိုင်သည်။

journal.window.import.keep.name = Google Takeout

journal.window.import.keep.pick = Google Takeout ZIP ကို ရွေးပါ

journal.window.import.label.source.obsidian = { $slot1 }

journal.window.import.label.source.oura = { $slot1 }

journal.window.import.label.source.plaud = { $slot1 }

journal.window.import.link.label.back.to.imports = ← ထည့်သွင်းမှုများသို့

journal.window.import.link.label.back.to.sources = ← ရင်းမြစ်များသို့

journal.window.import.link.label.browse.by.kind = အမျိုးအစားအလိုက် ကြည့်

journal.window.import.link.label.browse.what.was.imported = ထည့်သွင်းထားသည်များ လှန်ကြည့် →

journal.window.import.link.label.choose.a.source = ရင်းမြစ် ရွေး →

journal.window.import.link.label.download.this.journal = ဤဂျာနယ်ကို ဒေါင်းလုဒ်လုပ်

journal.window.import.link.label.import.another.source = နောက်ထပ် ရင်းမြစ် ထည့်သွင်း

journal.window.import.link.label.open.export = ထုတ်ယူရာ စာမျက်နှာ ဖွင့်

journal.window.import.link.label.see.it.in.the.body.app = ခန္ဓာကိုယ် စာမျက်နှာတွင် ကြည့် →

journal.window.import.link.label.see.when.your.devices.last.added.something = စက်များမှ နောက်ဆုံး ထည့်ခဲ့သည့်အချိန် ကြည့် →

journal.window.import.link.label.view.imported.content = ထည့်သွင်းထားသည်များ ကြည့်

journal.window.import.option.label.all.months = လအားလုံး

journal.window.import.option.label.all.sources = ရင်းမြစ်အားလုံး

journal.window.import.option.label.choose.a.time.zone = စံတော်ချိန်ဇုန် ရွေး

journal.window.import.owner.desc.import.from.any.source.above = အထက်ပါ ရင်းမြစ်တစ်ခုခုမှ ထည့်သွင်းပါ။

journal.window.import.owner.heading.couldn.t.load.your.import.history = ထည့်သွင်းမှုမှတ်တမ်းကို ဖွင့်မရပါ

journal.window.import.owner.heading.no.imports.match.this.filter = စစ်ထုတ်မှုနှင့် ကိုက်သည့် ထည့်သွင်းမှု မရှိပါ

journal.window.import.owner.heading.no.imports.yet = ထည့်သွင်းမှု မရှိသေးပါ

journal.window.import.owner.message.check.your.import.history.before.trying = ထပ်မစမ်းမီ ထည့်သွင်းမှုမှတ်တမ်းကို စစ်ပါ။

journal.window.import.owner.title.upload.interrupted = အပ်လုဒ် ပြတ်တောက်သွားသည်

journal.window.import.ox.detail.add.zip.adding = ထို { $slot1 } မှ ပုံများကို ထည့်နေသည်…

journal.window.import.ox.detail.add.zip.button = အခြား { $slot1 } တစ်ခု ထည့်ပါ

journal.window.import.ox.detail.add.zip.done = ဤထည့်သွင်းမှုတွင် ပုံများပါသည့် { $slot1 } တစ်ခုကို သင် ထည့်ခဲ့သည်။

journal.window.import.ox.detail.add.zip.hint = { $slot2 } သည် ထုတ်ယူဖိုင်တစ်ခုကို { $slot1 } အများအပြားအဖြစ် ခွဲနိုင်သည်။ ပုံများနှင့် ဗီဒီယိုများသာ ပါသည့် ဖိုင်များကို ထည့်သွင်းမှု မစတင်မီ ဤနေရာတွင် ထည့်ပါ။

journal.window.import.ox.detail.back.to.imports = ထည့်သွင်းမှုများသို့ ပြန်သွား

journal.window.import.ox.detail.checking = { $name } တွင် ပါသည့်အရာကို စစ်နေသည်…

journal.window.import.ox.detail.context.hint = နောက်မှ ပိုရှာရလွယ်စေရန် ဤအရာအကြောင်း မှတ်စုတို

journal.window.import.ox.detail.context.label = နောက်ခံအကြောင်းအရာ (မဖြည့်လည်းရသည်)

journal.window.import.ox.detail.discard.body = မစရသေးသည့် ဖိုင်ကို ဂျာနယ်မှ ဖယ်ရှားမည်။ ဘာမှ မထည့်သွင်းရသေးပါ။

journal.window.import.ox.detail.discard.button = ဆိုင်းထားသည့် မိတ္တူ စွန့်ပစ်

journal.window.import.ox.detail.discard.cancel = ပယ်ဖျက်

journal.window.import.ox.detail.discard.confirm = မသိမ်းဘဲ ပယ်

journal.window.import.ox.detail.discard.title = ဆိုင်းထားသည့် ဤမိတ္တူကို စွန့်ပစ်မည်လား။

journal.window.import.ox.detail.expired.badge = သက်တမ်းကုန်ပြီ

journal.window.import.ox.detail.expired.body = တစ်နာရီကြာအောင် မစခဲ့၍ ဆိုင်းထားသည့် ဤမိတ္တူကို ဖယ်ရှားခဲ့သည်။

journal.window.import.ox.detail.expired.recovery = solstone အက်ပ်မှ ထည့်ခဲ့လျှင် ထပ်ပို့ရန် ထိုအက်ပ်တွင် ထည့်သွင်းမှုကို ဖွင့်ပါ။ သို့မဟုတ် ထည့်သွင်းမှုများသို့ ပြန်သွားပြီး ဖိုင်ပြန်ရွေးပါ။

journal.window.import.ox.detail.expiry.note = မစဘဲ ထွက်သွားလျှင် ဂျာနယ်က ဆိုင်းထားသည့် မိတ္တူကို တစ်နာရီအကြာတွင် ဖယ်ရှားမည်။

journal.window.import.ox.detail.facet.label = မည်သည့်ကဏ္ဍတွင် ထည့်မည်နည်း။

journal.window.import.ox.detail.found.heading = ဂျာနယ်က တွေ့သည့်အရာများ

journal.window.import.ox.detail.keep.originals.hint = ဤထည့်သွင်းမှုနှင့် နောက်ပိုင်း ဤအမျိုးအစား ထည့်သွင်းမှုများအတွက် အကျုံးဝင်သည်။ ပိတ်ထားလျှင် အပ်လုဒ်တင်ထားသည့် မိတ္တူများကို ဖတ်ပြီးနောက် ဂျာနယ်မှ ဖယ်ရှားမည်။ ယခင် ထည့်သွင်းမှုများ ယခင်အတိုင်း ရှိမည်။

journal.window.import.ox.detail.no.facet = ကဏ္ဍ မထားပါ

journal.window.import.ox.detail.nothing.new = ဤဖိုင်မှ ထည့်သွင်းရန် အသစ်မရှိပါ။

journal.window.import.ox.detail.space.available = { $need } ခန့် လိုသည် · ဂျာနယ်ရှိရာတွင် { $free } လွတ်နေသည်

journal.window.import.ox.detail.space.insufficient = ဤဖိုင်ကို ထည့်သွင်းရန် ဂျာနယ်ရှိရာတွင် နေရာလွတ် မလောက်ပါ။ ထိုနေရာတွင် လွတ်အောင်လုပ်ပြီး ထပ်စမ်းပါ။

journal.window.import.ox.detail.try.preview.again = အစမ်းပြန်ကြည့်

journal.window.import.ox.discard.already.started = ထည့်သွင်းမှု စတင်ပြီး သို့မဟုတ် စီမံလုပ်ဆောင်ပြီး ဖြစ်သည်

journal.window.import.ox.discard.import.active = ထည့်သွင်းမှု လုပ်ဆောင်နေသည်

journal.window.import.ox.discard.import.locked = ထည့်သွင်းမှုကို သော့ခတ်ထားသည်

journal.window.import.ox.discard.journal.busy = ဂျာနယ် အလုပ်များနေသည်

journal.window.import.ox.discard.metadata.unverified = ထည့်သွင်းမှု၏ မက်တာဒေတာကို အတည်မပြုနိုင်ပါ

journal.window.import.ox.discard.not.waiting = ထည့်သွင်းမှုသည် စတင်ရန် စောင့်မနေတော့ပါ

journal.window.import.ox.history.review.link = စစ်ဆေးပြီး အတည်ပြု

journal.window.import.ox.status.ready.to.review = ပြန်စစ်နိုင်ပြီ

journal.window.import.ox.tray.attention.badge = စစ်ဆေးရန်လိုသည်

journal.window.import.ox.tray.attention.remove = ဖယ်ရှားရန် solstone အက်ပ်တွင် ထည့်သွင်းမှုကို ဖွင့်ပါ။

journal.window.import.ox.tray.attention.retryable = ထပ်စမ်းရန် သို့မဟုတ် ဖယ်ရှားရန် solstone အက်ပ်တွင် ထည့်သွင်းမှုကို ဖွင့်ပါ။

journal.window.import.ox.tray.completed.summary = ပြီးပြီ · { $summary }

journal.window.import.ox.tray.heading = ဤစက်မှ

journal.window.import.ox.tray.in.journal = သင့်ဂျာနယ်ထဲတွင် ရှိသည်

journal.window.import.ox.tray.in.journal.stage = သင့်ဂျာနယ်ထဲတွင် ရှိသည် · { $stage }

journal.window.import.ox.tray.review.action = စစ်ဆေးပြီး အတည်ပြု

journal.window.import.ox.tray.review.detail = ဂျာနယ်ထဲတွင် သိမ်းထားသည်။ စတင်ရန် အစမ်းကြည့်ပြီး အတည်ပြုပါ။

journal.window.import.ox.tray.review.heading = ပြန်စစ်ရန် စောင့်နေသည်

journal.window.import.ox.tray.sending.device = { $device } မှ ပို့နေသည်…

journal.window.import.ox.tray.sending.generic = သင့်ဂျာနယ်ထဲ ပို့နေသည်…

journal.window.import.ox.tray.view.import = ထည့်သွင်းမှု ကြည့်

journal.window.import.ox.tray.waiting = solstone အက်ပ်ထဲတွင် စောင့်နေသည်

journal.window.import.preview.apple.daily.totals = { $quantity ->
    *[other] နေ့စဉ် စုစုပေါင်းစာရင်း { $count } ခု
}

journal.window.import.preview.apple.daily.totals.label = { $quantity ->
    *[other] နေ့စဉ် စုစုပေါင်းစာရင်းများ
}

journal.window.import.preview.apple.left.out = { $quantity ->
    *[other] ချန်လှပ်ထားသည့် အခြားအမျိုးအစား { $count } မျိုးကို အနှစ်ချုပ်တွင် ပြထားသည်
}

journal.window.import.preview.apple.logged = { $quantity ->
    *[other] မှတ်တမ်းတင်ထားသည့် ထည့်သွင်းချက် { $count } ခု
}

journal.window.import.preview.apple.logged.label = { $quantity ->
    *[other] မှတ်တမ်းတင်ထားသည့် ထည့်သွင်းချက်များ
}

journal.window.import.preview.apple.mindful = { $quantity ->
    *[other] သတိကပ် လေ့ကျင့်မှု { $count } ကြိမ်
    }

journal.window.import.preview.apple.mindful.label = { $quantity ->
    *[other] သတိကပ် လေ့ကျင့်မှုများ
    }

journal.window.import.preview.apple.move.listed = {
    $quantity ->
    *[other] ခွင့်ပြုပါက လုပ်ဆောင်ချက်စာမျက်နှာတွင် ရှိပြီးသား သိမ်းထားသည့် အချက်အလက် အများဆုံး { $count } ခုကို ဤထည့်သွင်းမှု၏ ကဏ္ဍသို့ ရွှေ့နိုင်သည်
}

journal.window.import.preview.apple.nights = { $quantity ->
    *[other] အိပ်စက်မှု အဆင့်များမှ စုစည်းထားသည့် ည { $count } ည
}

journal.window.import.preview.apple.nights.label = { $quantity ->
    *[other] အိပ်စက်မှု အဆင့်များမှ စုစည်းထားသည့် ညများ
}

journal.window.import.preview.apple.readings = { $quantity ->
   *[other] တိုင်းတာချက် { $count } ခု
}

journal.window.import.preview.apple.readings.label = { $quantity ->
    *[other] တိုင်းတာချက်များ
}

journal.window.import.preview.apple.workouts = { $quantity ->
    *[other] ကိုယ်လက်လေ့ကျင့်ခန်း { $count } ကြိမ်
}

journal.window.import.preview.apple.workouts.label = { $quantity ->
    *[other] ကိုယ်လက်လေ့ကျင့်ခန်းများ
}

journal.window.import.preview.archive.days = { $quantity ->
   *[other] { $count } ရက်
}

journal.window.import.preview.archive.left.out = { $quantity ->
    *[other] { $count } ခု ချန်လှပ်ထားခဲ့သည်
}

journal.window.import.preview.archive.recording.bytes = { $quantity ->
    *[other] အသံဖိုင် { $count } ဘိုက်
}

journal.window.import.preview.archive.saved = { $quantity ->
    *[other] သိမ်းပြီးသား အသံအပိုင်း { $count } ခု
}

journal.window.import.preview.archive.source.files = { $quantity ->
    *[other] မူရင်းဖိုင် { $count } ဖိုင်
}

journal.window.import.preview.date.range = { $first_date } မှ { $last_date } အထိ

journal.window.import.preview.skipped = { $quantity ->
    *[other] { $count } ခု ကျော်သွားသည်
}

journal.window.import.preview.storage.available = နေရာလွတ် { $needed } ခန့် လိုပြီး { $free } လွတ်နေသည်

journal.window.import.preview.workouts.move.listed = {
    $quantity ->
    *[other] လုပ်ဆောင်ချက်စာမျက်နှာတွင် ရှိပြီးသား ကိုယ်လက်လေ့ကျင့်ခန်း { $count } ကြိမ်ကို { $sources } မှ ဤထည့်သွင်းမှု၏ ကဏ္ဍသို့ ရွှေ့မည်
}

journal.window.import.progress.archive.left.out = { $quantity ->
    *[other] { $count } ခု ချန်လှပ်ထားခဲ့သည်
}

journal.window.import.progress.archive.processed = { $quantity ->
    *[other] { $count } ခု စီမံလုပ်ဆောင်ပြီး
}

journal.window.import.progress.archive.processing = { $quantity ->
    *[other] { $count } ခု စီမံလုပ်ဆောင်ရန် စောင့်နေသည်
}

journal.window.import.progress.archive.remaining = { $quantity ->
    *[other] { $count } ခု သိမ်းရန် ကျန်သည်
}

journal.window.import.progress.archive.saved = { $quantity ->
    *[other] အသံအပိုင်း { $count } ခု သိမ်းပြီး
}

journal.window.import.progress.body.days = { $days_total } ရက်အနက် { $days_done } ရက်မြောက်

journal.window.import.progress.completed.pages = { $quantity ->
    *[other] တစ်စိတ်တစ်ပိုင်း ထုတ်ယူပြီး (စာမျက်နှာ { $count } မျက်နှာ မရနိုင်ပါ)
}

journal.window.import.progress.completed.time = { $elapsed_time } ကြာခဲ့သည်

journal.window.import.progress.count.entities = { $quantity ->
    *[other] မှတ်သားထားသည့် အရာ { $count } ခု
}

journal.window.import.progress.count.entities.found = { $quantity ->
    *[other] မှတ်သားထားသည့် အရာ { $count } ခု တွေ့သည်
}

journal.window.import.progress.count.entries = { $quantity ->
   *[other] ထည့်သွင်းချက် { $count } ခု
}

journal.window.import.progress.date.end = { $last_date } အထိ

journal.window.import.progress.date.start = { $first_date } မှ

journal.window.import.progress.items.ratio = { $total_quantity ->
    *[other] { $processed }/{ $total } ခု
}

journal.window.import.progress.reading.source = { $source } ကို ဖတ်နေသည်…

journal.window.import.progress.repeat.document = နောက်ထပ် စာရွက်စာတမ်း ထည့်သွင်း

journal.window.import.progress.repeat.image = နောက်ထပ် ပုံ ထည့်သွင်း

journal.window.import.progress.stage.saving = သိမ်းနေသည်…

journal.window.import.progress.thinking.held = {
    $quantity ->
    *[other] { $count } ခု ဆိုင်းထားသည် · { $health_link_start }အခြေအနေတွင် ပြန်စစ်{ $health_link_end }
}

journal.window.import.progress.thinking.held.status = { $quantity ->
    *[other] { $count } ခု ဆိုင်းထားသည် · { $health_link_start }အခြေအနေတွင် စစ်ဆေး{ $health_link_end }
}

journal.window.import.progress.thinking.ready = { $total_quantity ->
    *[other] အပိုင်း { $total } ခုအနက် { $ready } ခု ရှာနိုင်ပြီ
}

journal.window.import.progress.thinking.unreadable = { $quantity ->
    *[other] { $count } ခု မစစ်ဆေးနိုင်ခဲ့ပါ
}

journal.window.import.progress.thinking.waiting = { $quantity ->
    *[other] { $count } ခု စောင့်နေသည်
}

journal.window.import.progress.time.elapsed = { $elapsed_time } ကြာပြီ

journal.window.import.progress.time.hours.minutes = { $hours } နာရီ { $minutes } မိနစ်

journal.window.import.progress.time.minutes.seconds = { $minutes } မိနစ် { $seconds } စက္ကန့်

journal.window.import.progress.time.seconds = { $seconds } စက္ကန့်

journal.window.import.progress.time.stage.total = { $stage_time } (စုစုပေါင်း { $total_time })

journal.window.import.removal.date.imported = ထည့်သွင်းခဲ့သည်: { $day }

journal.window.import.removal.items.body.day = { $day } ၏ ခန္ဓာကိုယ်ဆိုင်ရာ အချက်အလက်

journal.window.import.removal.items.body.span = { $first_day } မှ { $last_day } အထိ ခန္ဓာကိုယ်ဆိုင်ရာ အချက်အလက်

journal.window.import.removal.items.originals = { $quantity ->
    *[other] သိမ်းထားခဲ့သည့် မူရင်းဖိုင် { $original_count } ဖိုင်
}

journal.window.import.removal.items.segment.day = { $quantity ->
    *[other] { $day } မှ အပိုင်း { $segment_count } ခု
}

journal.window.import.removal.items.segment.span = { $quantity ->
    *[other] { $first_day } မှ { $last_day } အထိ အပိုင်း { $segment_count } ခု
}

journal.window.import.removal.items.workout.day = { $quantity ->
    *[other] { $day } မှ ကိုယ်လက်လေ့ကျင့်ခန်း { $workout_count } ကြိမ်
}

journal.window.import.removal.items.workout.span = { $quantity ->
    *[other] { $first_day } မှ { $last_day } အထိ ကိုယ်လက်လေ့ကျင့်ခန်း { $workout_count } ကြိမ်
}

journal.window.import.removal.receipt.erased.import = ထည့်သွင်းမှုကို ဂျာနယ်မှ အပြီးဖျက်ပြီး

journal.window.import.removal.receipt.erased.imports = { $quantity ->
    *[other] ထည့်သွင်းမှု { $import_count } ခုကို ဂျာနယ်မှ အပြီးဖျက်ပြီး
}

journal.window.import.removal.receipt.gone.more = { $quantity ->
    *[other] နောက်ထပ် { $no_longer_listed } ခု စာရင်းထဲတွင် မရှိတော့ပါ။
}

journal.window.import.removal.receipt.import.erase.failed = ထည့်သွင်းမှုကို အပြီးမဖျက်နိုင်ခဲ့ပါ

journal.window.import.removal.receipt.import.recover.failed = ထည့်သွင်းမှုကို ပြန်လည်မရယူနိုင်ခဲ့ပါ

journal.window.import.removal.receipt.marked = { $quantity ->
    *[other] { $marked_count } ခု မရွှေ့နိုင်၍ အောက်တွင် အမှတ်အသား ပြထားသည်။
}

journal.window.import.removal.receipt.moved.imports = { $quantity ->
    *[other] ထည့်သွင်းမှု { $import_count } ခုကို အမှိုက်ပုံးသို့ ရွှေ့ပြီး
}

journal.window.import.removal.receipt.none.erased.note = { $quantity ->
    *[other] အောက်တွင် သို့မဟုတ် အမှိုက်ပုံးထဲတွင် ရှာပါ။
}

journal.window.import.removal.receipt.none.gone = { $quantity ->
    *[other] ဤစာရင်းထဲတွင် မရှိတော့ပါ။
}

journal.window.import.removal.receipt.none.still = { $quantity ->
    *[other] { $still_listed } ခု ဂျာနယ်ထဲတွင် ရှိနေဆဲဖြစ်ပြီး အောက်တွင် အမှတ်အသား ပြထားသည်။
}

journal.window.import.removal.receipt.others.gone = { $quantity ->
    *[other] ကျန်သည်များ ဤစာရင်းထဲတွင် မရှိတော့ပါ။
}

journal.window.import.removal.receipt.part.erased.note = { $quantity ->
    *[other] ကျန်သည်များကို အပြီးမဖျက်ခဲ့ပါ။ အောက်တွင် သို့မဟုတ် အမှိုက်ပုံးထဲတွင် ရှာပါ။
}

journal.window.import.removal.receipt.part.recovered.note = { $quantity ->
    *[other] ကျန်သည်များ အမှိုက်ပုံးထဲတွင် ရှိနေဆဲဖြစ်သည်။ ထိုနေရာမှ ထပ်စမ်းနိုင်သည်။
}

journal.window.import.removal.receipt.partial.erase = { $quantity ->
    *[other] { $completed_quantity ->
        *[other] { $import_count } ခုအနက် { $completed_count } ခု အပြီးဖျက်ပြီး
    }
}

journal.window.import.removal.receipt.partial.move = { $quantity ->
    *[other] { $completed_quantity ->
        *[other] { $import_count } ခုအနက် { $completed_count } ခုကို အမှိုက်ပုံးသို့ ရွှေ့ပြီး
    }
}

journal.window.import.removal.receipt.partial.recover = { $quantity ->
    *[other] { $completed_quantity ->
        *[other] { $import_count } ခုအနက် { $completed_count } ခု ပြန်လည်ရယူပြီး
    }
}

journal.window.import.removal.receipt.recovered.import = ထည့်သွင်းမှု ပြန်လည်ရယူပြီး

journal.window.import.removal.receipt.recovered.imports = { $quantity ->
    *[other] ထည့်သွင်းမှု { $import_count } ခု ပြန်လည်ရယူပြီး
}

journal.window.import.removal.receipt.still = { $quantity ->
    *[other] { $still_listed } ခုကို မရွှေ့နိုင်ခဲ့၍ ဂျာနယ်ထဲတွင် ရှိနေဆဲဖြစ်သည်။ အောက်တွင် အမှတ်အသား ပြထားသည်။
}

journal.window.import.removal.shared.erase = { $quantity ->
    *[other] { $shared_days } ရက်စာထဲမှ ထည့်သွင်းခဲ့သည့် အချက်အလက်အချို့ကို အပြီးမဖျက်ဘဲ ဆက်သိမ်းထားမည်။ ဂျာနယ်ထဲသို့ ယခင်ထည့်သွင်းမှုတစ်ခုက ထည့်ထားခဲ့သောကြောင့် ထိုထည့်သွင်းမှုနှင့်အတူ ရှိနေမည်။
}

journal.window.import.removal.shared.move = { $quantity ->
    *[other] { $shared_days } ရက်စာထဲမှ ထည့်သွင်းခဲ့သည့် အချက်အလက်အချို့ ဆက်ကျန်မည်။ ဂျာနယ်ထဲသို့ ယခင်ထည့်သွင်းမှုတစ်ခုက ထည့်ထားခဲ့သောကြောင့် ထိုထည့်သွင်းမှုနှင့်အတူ ရှိနေမည်။
}

journal.window.import.removal.waiting.many.imports = { $quantity ->
    *[other] ထိုထည့်သွင်းမှုများမှ အမှိုက်ပုံးထဲတွင် သီးသန့်ရှိနေသည့် အပိုင်း { $waiting_segments } ခုကိုပါ တစ်ပါတည်း အပြီးဖျက်မည်။
}

journal.window.import.removal.waiting.one.import = { $quantity ->
    *[other] ထိုထည့်သွင်းမှုမှ အမှိုက်ပုံးထဲတွင် သီးသန့်ရှိနေသည့် အပိုင်း { $waiting_segments } ခုကိုပါ တစ်ပါတည်း အပြီးဖျက်မည်။
}

journal.window.import.response.apple.insufficient.space = စနစ်အရ ဤထည့်သွင်းမှုအတွက်{ $slot1 }{ $need }{ $slot2 }ခန့် လွတ်ရန်လိုပြီး ဒစ်တွင်{ $slot3 }{ $free }{ $slot4 }လွတ်နေသည်။{ $slot5 }{ $difference } ခန့် လွတ်အောင်လုပ်ပြီးမှ စတင်ပါ။

journal.window.import.response.apple.journal.heic.skipped = {
    $quantity ->
    *[other] HEIC ဓာတ်ပုံ { $count } ပုံကို ချန်လှပ်ထားခဲ့သည်။ HEIC ဓာတ်ပုံများ ပါဝင်စေရန် သင့် iphone၊ ipad သို့မဟုတ် mac ပေါ်ရှိ solstone အက်ပ်မှတစ်ဆင့် ဖိုင်တွဲကို ထည့်သွင်းပါ။
}

journal.window.import.response.error.a.required.field.is.missing = လိုအပ်သည့် အကွက်တစ်ခု မပါပါ။

journal.window.import.response.error.add.already.there = ထို { $slot1 } ထဲက ပုံများကို ထည့်ပြီးသား ဖြစ်သည်။

journal.window.import.response.error.add.encrypted.chats = ထို { $slot1 } သည် သင့် ကုဒ်ဝှက်ထားသည့် ချတ်များ၏ သီးခြား ဒေါင်းလုဒ်ဖြစ်ပြီး ထိုချတ်များကို ထည့်သွင်း၍ မရသေးပါ။

journal.window.import.response.error.add.holds.records = ထို { $slot1 } ထဲတွင် ပို့စ်၊ ချတ် သို့မဟုတ် အခြားလှုပ်ရှားမှုများ ပါသဖြင့် သီးခြား ထည့်သွင်းရမည်။ ၎င်းထဲတွင် ဤထည့်သွင်းမှုနှင့် သက်ဆိုင်သည့် ပုံများရှိလျှင် ထည့်၍ မရပါ။

journal.window.import.response.error.add.no.space = သင့်ဂျာနယ် လည်ပတ်နေသည့် ကွန်ပျူတာတွင် ထို { $slot1 } ကို ထည့်ရန် နေရာလွတ် မလုံလောက်ပါ။ နေရာလွတ်အောင်လုပ်ပြီး ထပ်ထည့်ပါ။

journal.window.import.response.error.add.none.wanted = ထို { $slot1 } ထဲက ပုံများထဲတွင် သင် ထည့်သွင်းရန် ရွေးထားသည့် ပို့စ်များ၊ ချတ်များနှင့် သက်ဆိုင်သည့်ပုံ မရှိပါ။

journal.window.import.response.error.add.not.waiting = ဤထည့်သွင်းမှုကို အခြားတစ်နေရာမှ စတင်ခဲ့၍ ဖြစ်စေ၊ ဖယ်ရှားခဲ့၍ ဖြစ်စေ၊ ပြောင်းလဲခဲ့၍ ဖြစ်စေ ထို { $slot1 } ကို မထည့်ခဲ့ပါ။ လက်ရှိအခြေအနေကို ကြည့်ရန် သင့်ထည့်သွင်းမှုများသို့ ပြန်သွားပါ။

journal.window.import.response.error.add.several.folders = ထို { $slot1 } ထဲတွင် ဒေါင်းလုဒ် တစ်ခုထက်ပို၍ ပါသဖြင့် ဘာမျှ မထည့်ခဲ့ပါ။ { $slot1 } တစ်ခုစီကို { $slot2 } က ပေးခဲ့သည့်အတိုင်း ထည့်ပါ။

journal.window.import.response.error.add.too.large = ထို { $slot1 } ကိုပါ ထည့်လျှင် ထည့်သွင်းမည့် ဒေတာပမာဏ များလွန်းသွားမည်။ ဤနေရာတွင် ပိုတိုသည့် ရက်အပိုင်းအခြားကို ရွေးပြီး ထို { $slot1 } ကို ပြန်ထည့်ပါ၊ သို့မဟုတ် ဤနေရာတွင် ရှိပြီးသား ဒေတာဖြင့် စတင်ထည့်သွင်းပါ။

journal.window.import.response.error.add.unreadable = ထို { $slot1 } ကို သို့မဟုတ် ၎င်းထဲမှ လိုအပ်သည့် ပုံများကို ဖတ်၍ မရပါ။ ထပ်မံ ဒေါင်းလုဒ်လုပ်ပြီး ဤနေရာတွင် ထည့်ပါ။

journal.window.import.response.error.could.not.read.progress = ထည့်သွင်းမှု ပြီးစီးမှုအခြေအနေကို ဖတ်မရပါ

journal.window.import.response.error.one.of.those.values.couldn.t = ထိုတန်ဖိုးများထဲမှ တစ်ခုကို သုံး၍မရပါ။

journal.window.import.response.error.something.changed.so.choose.the.source = တစ်စုံတစ်ရာ ပြောင်းသွား၍ ရင်းမြစ်ကို ပြန်ရွေးပါ။

journal.window.import.response.error.that.action.isn.t.available.in = လက်ရှိ အခြေအနေတွင် ထိုလုပ်ဆောင်ချက်ကို မသုံးနိုင်ပါ။

journal.window.import.response.error.that.archive.couldn.t.be.previewed = ထိုစုစည်းဖိုင်ကို အစမ်းကြည့်မရခဲ့ပါ။

journal.window.import.response.error.that.delete.couldn.t.be.read = ဖျက်ရန် တောင်းဆိုမှုကို ဖတ်မရ၍ မည်သည့်အရာမျှ မဖျက်ခဲ့ပါ။

journal.window.import.response.error.that.file.is.too.large.to = ထိုဖိုင်က ထည့်သွင်းရန် ကြီးလွန်းသည်။

journal.window.import.response.error.that.file.isn.t.available = ထိုဖိုင် မရနိုင်ပါ။

journal.window.import.response.error.that.import.couldn.t.be.moved = ထိုထည့်သွင်းမှုကို မရွှေ့နိုင်၍ ဘာမှ မဖျက်ခဲ့ပါ။

journal.window.import.response.error.that.import.couldn.t.be.started = ထိုထည့်သွင်းမှု ရှိပြီးဖြစ်၍ မစနိုင်ခဲ့ပါ။

journal.window.import.response.error.that.import.isn.t.in.your = ထိုထည့်သွင်းမှုကို ဂျာနယ်ထဲတွင် မတွေ့ပါ။

journal.window.import.response.error.that.import.metadata.couldn.t.be = ထိုထည့်သွင်းမှု၏ မက်တာဒေတာကို အပ်ဒိတ်လုပ်၍ မရခဲ့ပါ။

journal.window.import.response.error.that.import.metadata.couldn.t.be.variant2 = ထိုထည့်သွင်းမှု၏ မက်တာဒေတာကို ဖတ်မရခဲ့ပါ။

journal.window.import.response.error.that.imported.content.couldn.t.be = ထည့်သွင်းထားသည့် အကြောင်းအရာကို ဖတ်မရခဲ့ပါ။

journal.window.import.response.error.the.import.could.not.be.prepared = ထည့်သွင်းရန် မပြင်ဆင်နိုင်ခဲ့ပါ။

journal.window.import.response.error.there.are.no.files.to.bring = ထည့်သွင်းရန် ဖိုင်မရှိပါ။

journal.window.import.response.error.there.is.nothing.new.in.this = ဤရင်းမြစ်တွင် ထပ်ထည့်ရန် အသစ် မရှိပါ။

journal.window.import.response.error.there.s.nothing.to.browse.for = ဤထည့်သွင်းမှုတွင် လှန်ကြည့်ရန် ဘာမှမရှိပါ။

journal.window.import.response.error.this.export.is.over.gb.in = ထုတ်ယူထားသည့်ဖိုင်က 2 { $slot1 } ကျော်သည်။ { $slot2 } တွင် အပိုင်းငယ်များခွဲပြီး ထပ်ထုတ်ယူပါ။

journal.window.import.response.error.this.import.can.t.be.deleted = ဤထည့်သွင်းမှုကို ဤနေရာတွင် ဖျက်မရပါ။

journal.window.import.response.error.this.import.has.already.started = ဤထည့်သွင်းမှု စတင်ပြီးဖြစ်သည်။

journal.window.import.response.error.this.import.or.its.source.wasn = ဤထည့်သွင်းမှု သို့မဟုတ် ၎င်း၏ ရင်းမြစ်ကို မတွေ့၍ ရင်းမြစ် ပြန်ရွေးပါ။

journal.window.import.response.error.this.import.s.source.or.date = ဤထည့်သွင်းမှု၏ ရင်းမြစ် သို့မဟုတ် ရက်စွဲ မမှန်ပါ။

journal.window.import.response.error.this.journal.couldn.t.be.exported = ဤဂျာနယ်ကို ထုတ်ယူ၍ မရခဲ့ပါ။

journal.window.import.response.error.this.looks.like.a.strava.download = { $slot1 } ဒေါင်းလုဒ်ဖိုင်နှင့် တူ၍ ဂျာနယ်က မသိမ်းခဲ့ပါ။ ကိုယ်လက်လေ့ကျင့်ခန်းများကိုသာ ဖတ်ရန် { $slot2 } ကတ်ကို သုံးပါ။

journal.window.import.response.error.your.journal.can.t.open.heic = ဂျာနယ်က { $slot1 } သို့မဟုတ် { $slot2 } ဓာတ်ပုံများကို တိုက်ရိုက် ဖွင့်မရပါ။ ဖုန်း သို့မဟုတ် ကွန်ပျူတာရှိ solstone အက်ပ်မှ ထည့်ပါ၊ သို့မဟုတ် { $slot3 } သို့ ဦးစွာ ပြောင်းပါ။

journal.window.import.response.error.your.journal.couldn.t.finish.that = ဂျာနယ်က ဖျက်ခြင်းကို အပြီးမလုပ်နိုင်ခဲ့ပါ။ စာမျက်နှာ ပြန်တင်ပြီး စစ်ဆေးပါ။

journal.window.import.response.error.your.journal.couldn.t.move.that = ဂျာနယ်က အမှိုက်ပုံးသို့ မရွှေ့နိုင်၍ မည်သည့်အရာမျှ မဖျက်ခဲ့ပါ။

journal.window.import.response.error.your.journal.s.background.service.isn = ဂျာနယ်၏ နောက်ကွယ်ဝန်ဆောင်မှု မလည်ပတ်ပါ။ စတင်ပြီး ထပ်စမ်းပါ။

journal.window.import.response.evernote.count.attachment = { $quantity ->
    *[other] ပူးတွဲဖိုင် { $count } ဖိုင်
}

journal.window.import.response.evernote.count.note = { $quantity ->
    *[other] မှတ်စု { $count } ခု
}

journal.window.import.response.evernote.empty = ထုတ်ယူထားသည့်ဖိုင်တွင် မှတ်စုမရှိပါ။

journal.window.import.response.evernote.ended.empty = ဖိုင်က မပြီးမီ အဆုံးသတ်သွားသည်။ မှတ်စု 0 ခု ဝင်လာသည်။

journal.window.import.response.evernote.finish.already.in.journal = ဤမှတ်စုများ ဂျာနယ်ထဲတွင် ရှိပြီးသား ဖြစ်သည်။

journal.window.import.response.evernote.finish.attachments = { $quantity ->
    *[other] ထိုမှတ်စုများနှင့်အတူ ပူးတွဲဖိုင် { $count } ဖိုင် ပါလာသည်။
}

journal.window.import.response.evernote.finish.attachments.single.note = { $quantity ->
    *[other] ထိုမှတ်စုနှင့်အတူ ပူးတွဲဖိုင် { $count } ဖိုင် ပါလာသည်။
}

journal.window.import.response.evernote.finish.brought.in = { $quantity ->
    *[other] မှတ်စု { $count } ခု ထည့်သွင်းပြီးပါပြီ။
}

journal.window.import.response.evernote.finish.brought.in.both = { $new_part } { $changed_part }

journal.window.import.response.evernote.finish.brought.in.changed = { $quantity ->
    *[other] ရှိပြီးသား မှတ်စု { $count } ခု၏ အပြောင်းအလဲများကို ထည့်သွင်းခဲ့သည်။
}

journal.window.import.response.evernote.finish.dated.after.today = { $quantity ->
    *[other] ယနေ့ထက် နောက်ကျသည့် ရက်စွဲပါ မှတ်စု { $count } ခု ချန်လှပ်ထားခဲ့သည်။
}

journal.window.import.response.evernote.finish.ended.early = { $quantity ->
    *[other] ဖိုင်က မပြီးမီ အဆုံးသတ်သွားသည်။ မှတ်စု { $count } ခု ဝင်လာသည်။
}

journal.window.import.response.evernote.finish.no.date = { $quantity ->
    *[other] ရက်စွဲမပါသည့် မှတ်စု { $count } ခု ချန်လှပ်ထားခဲ့သည်။
}

journal.window.import.response.evernote.notebook = အမည်တူ မှတ်စုများကို အတူထားမည်။

journal.window.import.response.evernote.preview.dated = { $first } မှ { $last } အထိ၊ { $notes }။ { $attachments }။

journal.window.import.response.evernote.preview.encrypted = { $quantity ->
    *[other] မှတ်စု { $count } ခုတွင် ကုဒ်ဝှက်ထားသည့် အပိုင်းပါ၍ ထိုအပိုင်းများကို ချန်လှပ်ထားမည်။
}

journal.window.import.response.evernote.preview.undated = { $notes }။ { $attachments }။

journal.window.import.response.evernote.type = ဤဖိုင်သည် { $slot1 } မှ ထုတ်ယူထားသည့် ဖိုင်မဟုတ်ပါ။

journal.window.import.response.originals.read = ဤရွေးချယ်မှုကို ဖွင့်မရပါ။

journal.window.import.response.originals.unknown.source = မသိသည့် ထည့်သွင်းမှုရင်းမြစ်

journal.window.import.response.originals.write = ဤရွေးချယ်မှုကို မသိမ်းနိုင်ခဲ့ပါ။ ထပ်စမ်းပါ။

journal.window.import.response.preview.apple.go.ahead = { $slot1 } မှ ထုတ်ယူထားသည့်ဖိုင်ကို သိမ်းရန် ခွင့်ပြုချက် လို၍ ဘာမှ မထည့်သွင်းခဲ့ပါ။{ $slot2 }{ $where }: { $slot3 }{ $slot4 }

journal.window.import.response.preview.apple.other.records = { $slot1 } မှတ်တမ်းများ

journal.window.import.response.preview.archive.other.files = စုစည်းဖိုင်ထဲမှ အခြားဖိုင်များ

journal.window.import.response.preview.embedded.body = { $slot1 } မှ ဖိုင်များနှင့် { $slot2 } ဒေတာကို ကွန်ပျူတာပေါ်ရှိ ဂျာနယ်က ထည့်သွင်းပေးရ၍ ဘာမှ မထည့်သွင်းခဲ့ပါ။

journal.window.import.response.preview.force.day = သတိပေးချက်။ ဤဖိုင်၏ ရက်စွဲမှာ{ $slot1 }{ $fileday } ဖြစ်ပြီး ယခင် ထည့်သွင်းမှုတွင်{ $slot2 }{ $previous } ကို သုံးခဲ့သည်။ ယခု { $slot3 } ထည့်သွင်းမှုတွင်{ $slot4 }{ $planned } ကို သုံးမည်။ ရှိပြီးသား အပိုင်းများကို မရွှေ့ပါ။{ $slot5 }

journal.window.import.response.removal.set.failed = ဂျာနယ်က အမှိုက်ပုံးသို့ မရွှေ့နိုင်ခဲ့ပါ။

journal.window.import.response.removal.set.held = { $reason }။

journal.window.import.response.removal.set.not.allowed = ဤထည့်သွင်းမှုကို ဤနေရာတွင် ဖျက်မရပါ။

journal.window.import.response.removal.set.unreadable = ဤထည့်သွင်းမှု၏ အစိတ်အပိုင်းတစ်ခုကို ဖတ်မရ၍ ဘာမှ မဖျက်ခဲ့ပါ

journal.window.import.scope.audio.video = အသံ သို့မဟုတ် ဗီဒီယို

journal.window.import.scope.blog.export = ဘလော့ဂ် ထုတ်ယူဖိုင်

journal.window.import.scope.calendar.file = ပြက္ခဒိန် ဖိုင်

journal.window.import.scope.desktop.export.zip = ထုတ်ယူ ZIP · ကွန်ပျူတာတွင် အကောင်းဆုံး

journal.window.import.scope.document.file = စာရွက်စာတမ်း

journal.window.import.scope.export.csv = CSV ထုတ်ယူဖိုင်

journal.window.import.scope.export.zip = ZIP ထုတ်ယူဖိုင်

journal.window.import.scope.export.zip.csv = ZIP သို့မဟုတ် CSV ဖိုင်

journal.window.import.scope.export.zip.json = ZIP သို့မဟုတ် JSON ဖိုင်

journal.window.import.scope.image.file = ပုံ

journal.window.import.scope.local.folder = စက်တွင်း ဖိုင်တွဲ

journal.window.import.scope.notebook.file = မှတ်စုစာအုပ် ဖိုင်

journal.window.import.scope.paste.text = ကူးထည့်ထားသည့် စာသား

journal.window.import.section.heading.confirm.import.details = ထည့်သွင်းမှု အသေးစိတ် အတည်ပြု

journal.window.import.section.heading.import.history = ထည့်သွင်းမှုမှတ်တမ်း

journal.window.import.section.heading.quick.import = အမြန်ထည့်သွင်းမှု

journal.window.import.section.heading.sync.sources = ထပ်တူညှိသည့် ရင်းမြစ်များ

journal.window.import.selection.additional = { $quantity ->
    *[other] နှင့် နောက်ထပ် { $additional_count } ခု
}

journal.window.import.selection.count = { $quantity ->
    *[other] { $selected_count } ခု ရွေးထားသည်
}

journal.window.import.selection.file.name = { $file_name } ကို ရွေး

journal.window.import.source.apple.health.description = { $slot1 } ထုတ်ယူဖိုင်မှ ကိုယ်လက်လေ့ကျင့်ခန်း၊ အိပ်စက်မှုနှင့် တိုင်းတာချက်များ ထည့်သွင်းပါ

journal.window.import.source.apple.health.name = { $slot1 }

journal.window.import.source.apple.health.upload.prompt = iphone ရှိ Health အက်ပ်မှ export.zip ကို အပ်လုဒ်တင်ပါ

journal.window.import.source.apple.journal.description = { $slot1 } ထုတ်ယူဖိုင်မှ မှတ်တမ်းများ၊ ဓာတ်ပုံများနှင့် အသံဖမ်းချက်များ ထည့်သွင်းပါ

journal.window.import.source.apple.journal.name = { $slot1 }

journal.window.import.source.apple.journal.upload.prompt = iphone၊ ipad သို့မဟုတ် mac မှ { $slot1 } ကို အပ်လုဒ်တင်ပါ

journal.window.import.source.apple.notes.name = { $slot1 }

journal.window.import.source.audio.archive.description = { $slot1 } အသံဖိုင်များကို မူရင်းအသံသွင်းချိန်နှင့်အတူ ထည့်သွင်းပါ

journal.window.import.source.audio.archive.name = အသံမှတ်တမ်းစု

journal.window.import.source.audio.archive.upload.prompt = အသံဖိုင်တွဲ၏ လမ်းကြောင်းအပြည့်အစုံကို ကူးထည့်ပါ

journal.window.import.source.blog.description = ဘလော့ဂ်ဟောင်းမှ ပို့စ်များနှင့် မှတ်ချက်များကို ဂျာနယ်ထဲ ထည့်

journal.window.import.source.blog.name = ဘလော့ဂ်ဟောင်းများ

journal.window.import.source.blog.upload.prompt = ဘလော့ဂ် ထုတ်ယူဖိုင်ကို ရွေးပါ

journal.window.import.source.chatgpt.description = { $slot1 } မှ စကားပြောဆိုမှု မှတ်တမ်းကို ထည့်သွင်းပါ

journal.window.import.source.chatgpt.name = { $slot1 }

journal.window.import.source.chatgpt.upload.prompt = { $slot1 } မှ ထုတ်ယူထားသည့် { $slot2 } ဖိုင်ကို အပ်လုဒ်တင်ပါ

journal.window.import.source.claude.description = { $slot1 } မှ စကားပြောဆိုမှု မှတ်တမ်းကို ထည့်သွင်းပါ

journal.window.import.source.claude.name = { $slot1 }

journal.window.import.source.claude.upload.prompt = { $slot1 } မှ ထုတ်ယူထားသည့် { $slot2 } ဖိုင်ကို အပ်လုဒ်တင်ပါ

journal.window.import.source.day.one.description = { $slot1 } ဂျာနယ်မှ မှတ်တမ်းများနှင့် ပူးတွဲဖိုင်များ

journal.window.import.source.day.one.name = { $slot1 }

journal.window.import.source.day.one.upload.prompt = { $slot1 } { $slot2 } ထုတ်ယူဖိုင်မှ { $slot3 } ကို ရွေးပါ

journal.window.import.source.daylio.choose = { $slot1 } { $slot2 } ဖိုင်ကို ရွေးပါ

journal.window.import.source.daylio.description = { $slot1 } တွင် သိမ်းထားသည့် စိတ်ခံစားချက်များ၊ လုပ်ဆောင်ချက်များနှင့် မှတ်စုများ ထည့်သွင်းပါ

journal.window.import.source.daylio.name = { $slot1 }

journal.window.import.source.document.description = { $slot1 } စာရွက်စာတမ်း ထည့်သွင်းပါ

journal.window.import.source.document.name = စာရွက်စာတမ်း

journal.window.import.source.document.upload.prompt = { $slot1 } ဖိုင် အပ်လုဒ်တင်ပါ

journal.window.import.source.evernote.description = { $slot1 } မှ ထုတ်ယူထားသည့် မှတ်စုများကို ထည့်သွင်းပါ

journal.window.import.source.evernote.name = { $slot1 }

journal.window.import.source.evernote.upload.prompt = { $slot1 } မှ ထုတ်ယူထားသည့်ဖိုင်ကို အပ်လုဒ်တင်ပါ

journal.window.import.source.facebook.description = { $slot1 } ထုတ်ယူဖိုင်မှ ပို့စ်များ၊ မှတ်ချက်များ၊ အစီအစဉ်များနှင့် ချတ်များ

journal.window.import.source.facebook.name = { $slot1 }

journal.window.import.source.facebook.upload.prompt = { $slot1 } ထုတ်ယူဖိုင်မှ { $slot2 } ကို ရွေးပါ

journal.window.import.source.gemini.description = Google { $slot1 } မှ လုပ်ဆောင်ချက်မှတ်တမ်းကို ထည့်သွင်းပါ

journal.window.import.source.gemini.name = { $slot1 }

journal.window.import.source.gemini.upload.prompt = { $slot1 } မှ { $slot2 } ဖိုင်ကို အပ်လုဒ်တင်ပါ

journal.window.import.source.ics.description = { $slot1 }၊ { $slot2 } သို့မဟုတ် { $slot3 } မှ အစီအစဉ်များကို ထည့်သွင်းပါ

journal.window.import.source.ics.name = ပြက္ခဒိန်

journal.window.import.source.ics.upload.prompt = { $slot1 } ဖိုင် သို့မဟုတ် ထုတ်ယူထားသည့် { $slot2 } ဖိုင်ကို အပ်လုဒ်တင်ပါ

journal.window.import.source.image.description = ဓာတ်ပုံ သို့မဟုတ် မျက်နှာပြင်ပုံ ထည့်ပါ။ အထဲတွင် ပါသည့်အရာကို မော်ဒယ်က ဖော်ပြပေးမည်။

journal.window.import.source.image.name = ပုံ

journal.window.import.source.image.upload.prompt = ပုံတစ်ပုံ အပ်လုဒ်တင်ပါ ({ $slot1 }၊ { $slot2 }၊ { $slot3 }၊ { $slot4 })

journal.window.import.source.journal.archive.description = အခြားဂျာနယ်မှ ထုတ်ယူထားသည့် ဂျာနယ်ဖိုင်အပြည့်ကို ထည့်သွင်းပါ

journal.window.import.source.journal.archive.name = ဂျာနယ်

journal.window.import.source.journal.archive.upload.prompt = ဂျာနယ်မှ ထုတ်ယူထားသည့် { $slot1 } ဖိုင်ကို အပ်လုဒ်တင်ပါ

journal.window.import.source.linkedin.description = { $slot1 } ထုတ်ယူဖိုင်မှ ပို့စ်များ၊ မှတ်ချက်များ၊ အဆက်အသွယ်များ၊ အစီအစဉ်များနှင့် မက်ဆေ့ချ်များ

journal.window.import.source.linkedin.name = { $slot1 }

journal.window.import.source.linkedin.upload.prompt = { $slot2 } ထုတ်ယူဖိုင်မှ { $slot1 } ကို ရွေးပါ

journal.window.import.source.mem.name = { $slot1 }

journal.window.import.source.mem.description = { $slot1 } ထုတ်ယူဖိုင်မှ မှတ်စုများနှင့် ပုံများ

journal.window.import.source.mem.upload.prompt = { $slot2 } ထုတ်ယူဖိုင်မှ { $slot1 } ကို ရွေးပါ

journal.window.import.source.quick.description = အမြန်ထည့်သွင်းရန် စာသားကူးထည့်ပါ၊ သို့မဟုတ် ဖိုင်တစ်ခုခု ဆွဲချပါ

journal.window.import.source.quick.name = အမြန်ထည့်သွင်းမှု

journal.window.import.source.quick.upload.prompt = စာသား ကူးထည့်ပါ၊ သို့မဟုတ် ဖိုင်တစ်ခု ဆွဲချပါ

journal.window.import.source.recording.description = အစည်းအဝေး သို့မဟုတ် စကားပြောဆိုမှုမှ အသံကို ထည့်သွင်းပါ

journal.window.import.source.recording.name = အစည်းအဝေးအသံ

journal.window.import.source.recording.upload.prompt = အသံ၊ ဗီဒီယို သို့မဟုတ် ပုံဖိုင်ကို အပ်လုဒ်တင်ပါ

journal.window.import.source.strava.description = { $slot1 } ဒေါင်းလုဒ်ဖိုင်မှ ကိုယ်လက်လေ့ကျင့်ခန်းများကို ထည့်သွင်းပါ

journal.window.import.source.strava.name = { $slot1 }

journal.window.import.source.strava.upload.prompt = { $slot1 } ဒေါင်းလုဒ် { $slot2 } ဖိုင်ကို အပ်လုဒ်တင်ပါ၊ သို့မဟုတ် အထဲမှ { $slot3 } ကိုသာ တင်ပါ

journal.window.import.stage.names.audio.segmenting.splitting.audio = အသံကို အပိုင်းခွဲနေသည်…

journal.window.import.stage.names.cleanup.finishing.up = အပြီးသတ်နေသည်…

journal.window.import.stage.names.detection.detecting.content.type = အကြောင်းအရာ အမျိုးအစား ရှာနေသည်…

journal.window.import.stage.names.entities.merging.entities = မှတ်သားထားသည့် အရာများ ပေါင်းစည်းနေသည်…

journal.window.import.stage.names.execution.reading.the.import = ထည့်သွင်းသည့် အချက်အလက်ကို ဖတ်နေသည်…

journal.window.import.stage.names.facets.merging.facets = ကဏ္ဍများ ပေါင်းစည်းနေသည်…

journal.window.import.stage.names.importing.reading.the.import = ထည့်သွင်းသည့် အချက်အလက်ကို ဖတ်နေသည်…

journal.window.import.stage.names.imports.copying.prior.imports = ယခင် ထည့်သွင်းမှုများကို မိတ္တူကူးနေသည်…

journal.window.import.stage.names.indexing.building.search.index = ရှာဖွေမှုအညွှန်း တည်ဆောက်နေသည်…

journal.window.import.stage.names.initialization.preparing = ပြင်ဆင်နေသည်…

journal.window.import.stage.names.processing.processing.entries = ထည့်သွင်းချက်များကို စီမံလုပ်ဆောင်နေသည်…

journal.window.import.stage.names.segmenting.preparing.segments = အပိုင်းများ ပြင်ဆင်နေသည်…

journal.window.import.stage.names.segments.merging.segments = အပိုင်းများ ပေါင်းစည်းနေသည်…

journal.window.import.stage.names.transcribing.transcribing.audio = အသံကို စာသားပြောင်းနေသည်…

journal.window.import.stage.names.transcription.transcribing.audio = အသံကို စာသားပြောင်းနေသည်…

journal.window.import.stage.names.writing.writing.to.journal = ဂျာနယ်ထဲ ရေးနေသည်…

journal.window.import.status.completed = ပြီးပြီ

journal.window.import.status.conflict.already.imported = ဤဖိုင်ကို ထည့်သွင်းထားပြီးဖြစ်သည်။ အစိတ်အပိုင်းတစ်ခု ဖျက်ထားလျှင် အမှိုက်ပုံးမှ ပြန်လည်ရယူပါ။ သို့မဟုတ် ထည့်သွင်းမှုတစ်ခုလုံး ဖျက်ပြီး ဖိုင်ကို ထပ်ထည့်သွင်းပါ။

journal.window.import.status.conflict.already.started = ဤထည့်သွင်းမှု စတင်ပြီးဖြစ်သည်။ ထည့်သွင်းမှုများတွင် ပြီးစီးမှုအခြေအနေကို စစ်ပါ။

journal.window.import.status.conflict.changed = ဤထည့်သွင်းမှု ပြောင်းသွားသည်။ စာမျက်နှာ ပြန်ဖွင့်ပြီး ထပ်စမ်းပါ။

journal.window.import.status.error.failed = ထည့်သွင်းမှု မအောင်မြင်ပါ

journal.window.import.status.error.never.completed = ထည့်သွင်းမှု မပြီးစီးခဲ့ပါ

journal.window.import.status.error.unavailable = ထည့်သွင်းမှု အခြေအနေ မရနိုင်ပါ

journal.window.import.status.error.unconfirmed = ထည့်သွင်းမှု ပြီးစီးကြောင်း အတည်မပြုနိုင်ခဲ့ပါ။

journal.window.import.status.error.with.stage = { $error } ({ $stage })

journal.window.import.status.failed = မအောင်မြင်

journal.window.import.status.pending = စောင့်နေသည်

journal.window.import.status.running = လည်ပတ်နေသည်

journal.window.import.status.stage.execution = ဖိုင်ကို စီမံလုပ်ဆောင်ခြင်း

journal.window.import.status.stage.finalization = အပြီးသတ်ခြင်း

journal.window.import.status.stage.interrupted = ကြားတွင် ရပ်သွားသည်

journal.window.import.status.stage.publication = သင့်ဂျာနယ်တွင် သိမ်းဆည်းခြင်း

journal.window.import.status.stage.storage = သိမ်းထားသည့် အခြေအနေကို စစ်ဆေးခြင်း

journal.window.import.status.stage.timeout = စောင့်ချိန်ကုန်ခြင်း

journal.window.import.status.status.unavailable = အခြေအနေ မရနိုင်ပါ

journal.window.import.status.stopped = ရပ်သွားသည်

journal.window.import.status.text.any.supported.file = လက်ခံသည့် ဖိုင်တစ်ခုခု

journal.window.import.status.text.failed = မအောင်မြင်

journal.window.import.status.text.paste.the.full.path.to.your = ဖိုင်တွဲ၏ လမ်းကြောင်းအပြည့်အစုံကို ကူးထည့်ပါ

journal.window.import.status.text.please.provide.a.file.or.paste = ဖိုင်တစ်ခု ပေးပါ သို့မဟုတ် စာသား ကူးထည့်ပါ

journal.window.import.status.text.select.a.file.to.import = ထည့်သွင်းမည့် ဖိုင်ရွေး

journal.window.import.status.text.the.date.is.required.before.starting = မစမီ ရက်စွဲ ထည့်ရန်လိုသည်။

journal.window.import.status.text.unknown.error = မသိရသေးသည့် အမှား

journal.window.import.status.text.validation.failed = မှန်ကန်မှု စစ်ဆေးချက် မအောင်မြင်ပါ

journal.window.import.status.unconfirmed = အတည်မပြုရသေးပါ

journal.window.import.strings.activities.activities = လုပ်ဆောင်ချက်များ

journal.window.import.strings.artifact.paths.artifact.paths = ထွက်လာသည့် ဖိုင်လမ်းကြောင်းများ

journal.window.import.strings.body.didnt.start.didn.t.start = မစခဲ့ပါ

journal.window.import.strings.body.failed.not.brought.in = မထည့်သွင်းခဲ့ပါ

journal.window.import.strings.body.partly.saved.partly.saved = တစ်စိတ်တစ်ပိုင်း သိမ်းပြီး

journal.window.import.strings.body.stopped.stopped = ရပ်သွားသည်

journal.window.import.strings.check.status.check.status = အခြေအနေ စစ်ဆေး

journal.window.import.strings.checking.status.checking.status = အခြေအနေ စစ်ဆေးနေသည်…

journal.window.import.strings.collision.title.owner.identity.differs.between.journals = ဂျာနယ်နှစ်ခု၏ ပိုင်ရှင် အထောက်အထား မတူပါ

journal.window.import.strings.completed.at.completed.at = ပြီးစီးချိန်

journal.window.import.strings.completed.completed = ပြီးပြီ

journal.window.import.strings.created.files.created.files = ဖန်တီးထားသည့် ဖိုင်များ

journal.window.import.strings.date.range.date.range = ရက်စွဲ အပိုင်းအခြား

journal.window.import.strings.date.source.date.source = ရက်စွဲ ရင်းမြစ်

journal.window.import.strings.date.source.fallback.import.time.no.date.in.photo = ထည့်သွင်းချိန် (ဓာတ်ပုံတွင် ရက်စွဲမရှိပါ)

journal.window.import.strings.date.source.owner.chosen.by.you = ကိုယ်တိုင် ရွေးထားသည်

journal.window.import.strings.date.source.photo.from.photo = ဓာတ်ပုံမှ

journal.window.import.strings.decisions.decisions = ဆုံးဖြတ်ချက်များ

journal.window.import.strings.delete.import.delete.this.import = ဤထည့်သွင်းမှုကို ဖျက်

journal.window.import.strings.detected.time.detected.time = တွေ့ရှိသည့်အချိန်

journal.window.import.strings.drawer.unavailable.drawer.renderer.unavailable = ဘေးအကွက်ကို ပြသသည့် အစိတ်အပိုင်း မရနိုင်ပါ

journal.window.import.strings.entities.entities = မှတ်သားထားသည့် အရာများ

journal.window.import.strings.entries.entries = ထည့်သွင်းချက်များ

journal.window.import.strings.error.error = အမှား

journal.window.import.strings.facets.facets = ကဏ္ဍများ

journal.window.import.strings.failed.at.failed.at = မအောင်မြင်ခဲ့သည့်အချိန်

journal.window.import.strings.failed.failed = မအောင်မြင်

journal.window.import.strings.failed.line.failed.while.processing = စီမံလုပ်ဆောင်စဉ် မအောင်မြင်ပါ

journal.window.import.strings.failed.stage.failed.stage = မအောင်မြင်ခဲ့သည့် အဆင့်

journal.window.import.strings.file.file = ဖိုင်

journal.window.import.strings.file.size.file.size = ဖိုင်ပမာဏ

journal.window.import.strings.files.created.files.created = ဖန်တီးထားသည့် ဖိုင်များ

journal.window.import.strings.files.files = ဖိုင်များ

journal.window.import.strings.has.gaps.contains.gaps = လိုနေသည့် အပိုင်းများရှိသည်

journal.window.import.strings.image.description.gap.detail.image.saved.without.visual.description = ပုံကို သိမ်းပြီး၊ ပုံအကြောင်း ဖော်ပြချက်မပါပါ

journal.window.import.strings.import.time.import.time = ထည့်သွင်းချိန်

journal.window.import.strings.imports.imports = ထည့်သွင်းမှုများ

journal.window.import.strings.merge.highlights.merge.highlights = ပေါင်းစည်းမှု အထူးမှတ်ချက်များ

journal.window.import.strings.merge.summary.merge.summary = ပေါင်းစည်းမှု အနှစ်ချုပ်

journal.window.import.strings.mime.type.mime.type = mime အမျိုးအစား

journal.window.import.strings.not.started.not.started = မစတင်ရသေးပါ

journal.window.import.strings.nothing.to.import.nothing.to.import = ထည့်သွင်းရန် ဘာမှမရှိပါ

journal.window.import.strings.original.file.original.file = မူရင်းဖိုင်

journal.window.import.strings.pending.pending = စောင့်နေသည်

journal.window.import.strings.photo.fallback.notice.no.date.in.photo.placed.at = ဓာတ်ပုံတွင် ရက်စွဲ မပါပါ · ထည့်သွင်းချိန်တွင် နေရာချထားသည်

journal.window.import.strings.preparing.preview.preparing.preview = အစမ်းကြည့်ရန် ပြင်ဆင်နေသည်…

journal.window.import.strings.preview.failed.couldn.t.prepare.a.preview.try = အစမ်းကြည့်ရန် မပြင်ဆင်နိုင်ခဲ့ပါ။ ထပ်စမ်းပါ။

journal.window.import.strings.preview.import.preview.import = ထည့်သွင်းမှု အစမ်းကြည့်

journal.window.import.strings.processing.facts.processing.facts = စီမံလုပ်ဆောင်မှု အသေးစိတ်

journal.window.import.strings.processing.processing = စီမံလုပ်ဆောင်နေသည်…

journal.window.import.strings.profile.link.review.profile.settings = ပရိုဖိုင် ဆက်တင်များ စစ်ဆေး

journal.window.import.strings.raw.payload.raw.payload = မပြင်ဆင်ရသေးသည့် မူရင်းဒေတာ

journal.window.import.strings.running.running = လည်ပတ်နေသည်

journal.window.import.strings.saved.saved = သိမ်းပြီး

journal.window.import.strings.segments.segments = အပိုင်းများ

journal.window.import.strings.setting.setting = ဆက်တင်

journal.window.import.strings.source.source = ရင်းမြစ်

journal.window.import.strings.staged.entities.staged.entities = မှတ်သားထားသည့် အရာများ (ဆိုင်းထားပြီး မထည့်ခဲ့ပါ)

journal.window.import.strings.staging.staging = ကြိုတင်ပြင်ဆင်မှု

journal.window.import.strings.start.import.start.import = ထည့်သွင်းခြင်း စတင်

journal.window.import.strings.start.unconfirmed.couldn.t.confirm.whether.the.import = ထည့်သွင်းမှု စ မစကို အတည်မပြုနိုင်ပါ။ အခြားဘာမှ မလုပ်မီ အခြေအနေကို စစ်ပါ။

journal.window.import.strings.start.unknown.detail.this.file.is.saved.but.its = ဖိုင်ကို သိမ်းထားသည်။ ထည့်သွင်းမှု စ မစကို မှတ်တမ်းက အတည်မပြုပါ။

journal.window.import.strings.start.unknown.start.status.unknown = စတင်မှု အခြေအနေကို မသိရသေးပါ

journal.window.import.strings.starting.starting = စတင်နေသည်…

journal.window.import.strings.status.failed.couldn.t.load.the.import.s = ထည့်သွင်းမှု အခြေအနေကို ဖွင့်မရပါ။ ပြန်စစ်ပါ။

journal.window.import.strings.status.unavailable.import.status.unavailable = ထည့်သွင်းမှု အခြေအနေ မရနိုင်ပါ

journal.window.import.strings.summary.errors.summary.errors = အနှစ်ချုပ် အမှားများ

journal.window.import.strings.target.day.target.day = သတ်မှတ်ရက်

journal.window.import.strings.unavailable.pages.unavailable.pages = မရနိုင်သည့် စာမျက်နှာများ

journal.window.import.strings.unconfirmed.explanation.this.import.couldn.t.be.confirmed = ထည့်သွင်းမှု ပြီးစီးကြောင်း အတည်မပြုနိုင်ခဲ့ပါ။

journal.window.import.strings.unconfirmed.import.unconfirmed = ထည့်သွင်းမှုကို အတည်မပြုရသေးပါ

journal.window.import.strings.untimed.transcript = ဤဖိုင်ထဲတွင် စကားပြောအလှည့် အချိန်များ မတွေ့သဖြင့် ဖိုင်တစ်ခုလုံးကို ထည့်သွင်းမှု စတင်ချိန်တွင် အပိုင်းတစ်ခုတည်းအဖြစ် သိမ်းထားပြီး စာကြောင်းတိုင်း ရေးထားသည့်အတိုင်း ရှိသည်။ သင့်အသံမှ ကူးထားသည့်စာတွင် ဂျာနယ် မဖတ်နိုင်သေးသည့်ပုံစံဖြင့် အချိန် မှတ်ထားပါက { $ask_start }ထည့်ပေးရန် တောင်းဆိုပါ{ $ask_end }။

journal.window.import.strings.upload.facts.upload.facts = အပ်လုဒ် အသေးစိတ်

journal.window.import.strings.uploaded.at.uploaded.at = အပ်လုဒ်တင်ချိန်

journal.window.import.strings.view.day.view.that.day = ထိုရက်ကို ကြည့်

journal.window.import.switcher.lede = ထည့်သွင်းရန် ရွေးထားသည့် ဖိုင်များနှင့် ထုတ်ယူထားသည့် ဖိုင်များ။

journal.window.import.switcher.review.sr = ({ $count } ခု စစ်ဆေးနိုင်ပြီ)

journal.window.import.transfer.action.cancel = ပယ်ဖျက်

journal.window.import.transfer.browser.note = ပြီးသည်အထိ ဤစာမျက်နှာကို ဖွင့်ထားပါ။ ရပ်သွားပါက ဤဘရောက်ဇာတွင် ဖိုင်တူကို ပြန်ရွေးလျှင် ရပ်ခဲ့ရာမှ ဆက်ပို့မည်။

journal.window.import.transfer.checking = { $filename } · ဖိုင်တစ်ခုလုံးကို စစ်နေသည်

journal.window.import.transfer.detail.progress = { $filename } · { $total } အနက် { $sent } ({ $percent }%)

journal.window.import.transfer.discard.action = အပ်လုဒ်ကို စွန့်ပစ်

journal.window.import.transfer.discard.body.device = ဂျာနယ်သို့ တင်ထားပြီးသည့် { $sent } ကို စွန့်ပစ်မည်။ အပ်လုဒ်ကို အစမှ ပြန်တင်ရမည်။ { $device } ပေါ်တွင် ဘာမှ မပြောင်းပါ။

journal.window.import.transfer.discard.body.empty = ဤအပ်လုဒ်ကို ရပ်မည်။ အစမှ ပြန်တင်ရမည်။ စက်ပေါ်တွင် ဘာမှ မပြောင်းပါ။

journal.window.import.transfer.discard.body.generic = ဂျာနယ်သို့ တင်ထားပြီးသည့် { $sent } ကို စွန့်ပစ်မည်။ အပ်လုဒ်ကို အစမှ ပြန်တင်ရမည်။ စက်ပေါ်တွင် ဘာမှ မပြောင်းပါ။

journal.window.import.transfer.discard.keep.paused = ခေတ္တရပ်ထားသည့် အပ်လုဒ်ကို ဆက်သိမ်းထား

journal.window.import.transfer.discard.keep.uploading = အပ်လုဒ် ဆက်တင်

journal.window.import.transfer.discard.title = ဤအပ်လုဒ်ကို စွန့်ပစ်မည်လား။

journal.window.import.transfer.error.expired = မပြီးသေးသည့် ဤထည့်သွင်းမှုကို ဆက်လုပ်မရတော့ပါ။ အစမှ ပြန်စမ်းပါ။

journal.window.import.transfer.error.integrity = ဖိုင် အပြည့်အစုံ မရောက်ခဲ့ပါ။ ပြန်ပို့ကြည့်ပါ။

journal.window.import.transfer.error.no.space = { $total } ရှိသည့် ဖိုင်အတွက် ယခု နေရာမလောက်ပါ။ ဂျာနယ်ရှိရာတွင် နေရာလွတ်အောင်လုပ်ပါ၊ သို့မဟုတ် မပြီးသေးသည့် ထည့်သွင်းမှုများ ပယ်ဖျက်ပြီး ထပ်စမ်းပါ။

journal.window.import.transfer.paused.device.detail = { $filename } · { $total } အနက် { $sent } · { $device } မှ ပြန်ပို့လျှင် ဤနေရာမှ ဆက်မည်

journal.window.import.transfer.paused.device.heading = ခေတ္တရပ်ထားသည် · { $device } မှ

journal.window.import.transfer.paused.generic.detail = { $filename } · { $total } အနက် { $sent } · ပြန်ပို့လျှင် ဤနေရာမှ ဆက်မည်

journal.window.import.transfer.paused.generic.heading = ခေတ္တရပ်ထားသည် · တွဲချိတ်ထားသည့် စက်မှ

journal.window.import.transfer.paused.other.browser.detail = { $filename } · { $total } အနက် { $sent } · ဤနေရာမှ ဆက်ရန် ထိုဘရောက်ဇာတွင် ဖိုင်တူကို ပြန်ရွေးပါ

journal.window.import.transfer.paused.other.browser.heading = ခေတ္တရပ်ထားသည် · ဘရောက်ဇာတစ်ခုမှ

journal.window.import.transfer.paused.retrying.detail = { $filename } · { $total } အနက် { $sent } · ဤစာမျက်နှာ ဖွင့်ထားသရွေ့ ဆက်ကြိုးစားမည်

journal.window.import.transfer.paused.this.browser.detail = { $filename } · { $total } အနက် { $sent } · ဤနေရာမှ ဆက်ရန် ဤဘရောက်ဇာတွင် ဖိုင်တူကို ပြန်ရွေးပါ

journal.window.import.transfer.paused.this.browser.heading = ခေတ္တရပ်ထားသည် · ဤဘရောက်ဇာမှ

journal.window.import.transfer.receiving.browser = ဘရောက်ဇာတစ်ခုမှ လက်ခံနေသည်

journal.window.import.transfer.receiving.device = { $device } မှ လက်ခံနေသည်

journal.window.import.transfer.receiving.generic = တွဲချိတ်ထားသည့် စက်မှ လက်ခံနေသည်

journal.window.import.transfer.sending.this.browser = ဤဘရောက်ဇာမှ ပို့နေသည်

journal.window.import.unit.record = သိမ်းထားသည့် အချက်အလက်

journal.window.import.unit.records = သိမ်းထားသည့် အချက်အလက်များ

journal.window.import.upload.accepted.formats = { $formats } ကို လက်ခံသည်

journal.window.import.upload.duplicate.running = ဤထည့်သွင်းမှုကို လုပ်ဆောင်နေပြီးဖြစ်သည်။

journal.window.import.upload.duplicate.running.named = ဤထည့်သွင်းမှုကို { $import_id } အဖြစ် လုပ်ဆောင်နေပြီးဖြစ်သည်။

journal.window.import.upload.duplicate.saved = ဤဖိုင်ကို ပြင်ဆင်ထားပြီးဖြစ်သည်။

journal.window.import.upload.duplicate.saved.named = ဤဖိုင်ကို { $import_id } အဖြစ် ပြင်ဆင်ထားပြီးဖြစ်သည်။

journal.window.import.upload.saved.named = { $name } · သိမ်းပြီး

journal.window.import.upload.saved.setup.unconfirmed = { $name } ကို သိမ်းပြီးသော်လည်း ထည့်သွင်းရန် ပြင်ဆင်မှုကို အတည်မပြုနိုင်ခဲ့ပါ။ ထပ်မရွေးမီ ထည့်သွင်းမှုများကို စစ်ပါ။

journal.window.import.visible.text.a.short.note.about.what.this = နောက်မှ ပိုရှာရလွယ်စေရန် ဤအရာအကြောင်း မှတ်စုတို

journal.window.import.visible.text.checking.import = ထည့်သွင်းမှုကို စစ်နေသည်…

journal.window.import.visible.text.completed = ပြီးပြီ

journal.window.import.visible.text.configure.and.start = ရွေးစရာများ

journal.window.import.visible.text.contains.gaps = လိုနေသည့် အပိုင်းများရှိသည်

journal.window.import.visible.text.content = အကြောင်းအရာ

journal.window.import.visible.text.couldn.t.check.status.reload.to = အခြေအနေကို မစစ်နိုင်ပါ။ စာမျက်နှာ ပြန်ဖွင့်ပြီး ထပ်စမ်းပါ။

journal.window.import.visible.text.couldn.t.load.import.details = ထည့်သွင်းမှု အသေးစိတ်ကို ဖွင့်မရပါ။

journal.window.import.visible.text.couldn.t.load.more.imports = နောက်ထပ် ထည့်သွင်းမှုများကို ဖွင့်မရပါ။

journal.window.import.visible.text.couldn.t.load.this.choice.reopen = ဤရွေးချယ်မှုကို ဖွင့်မရပါ။ ထည့်သွင်းမှု ပြန်ဖွင့်ပြီး ထပ်စမ်းပါ။

journal.window.import.visible.text.couldn.t.save.this.choice.try = ဤရွေးချယ်မှုကို မသိမ်းနိုင်ခဲ့ပါ။ ထပ်စမ်းပါ။

journal.window.import.visible.text.date.range = ရက်အပိုင်းအခြား —

journal.window.import.visible.text.drop.a.file.here.or.choose = ဖိုင်တစ်ခု ဤနေရာသို့ ဆွဲချပါ၊ သို့မဟုတ် ရွေးပါ

journal.window.import.visible.text.duration = ကြာချိန် —

journal.window.import.visible.text.entities.seeded = အစပြု ဖန်တီးထားသည့် အရာများ —

journal.window.import.visible.text.entries.written = ရေးထားသည့် ထည့်သွင်းချက်များ —

journal.window.import.visible.text.error = အမှား —

journal.window.import.visible.text.error.loading.content = အကြောင်းအရာ ဖွင့်ရာတွင် အမှားဖြစ်

journal.window.import.visible.text.error.loading.content.variant2 = အကြောင်းအရာ ဖွင့်ရာတွင် အမှားဖြစ်

journal.window.import.visible.text.folder.saved.but.import.setup.could = ဖိုင်တွဲကို သိမ်းပြီးသော်လည်း ထည့်သွင်းရန် ပြင်ဆင်မှုကို အတည်မပြုနိုင်ခဲ့ပါ။ ထပ်မရွေးမီ ထည့်သွင်းမှုများကို စစ်ပါ။

journal.window.import.visible.text.import.id = ထည့်သွင်းမှု ID —

journal.window.import.visible.text.leave.this.empty.to.use.recording = အသံဖိုင်အမည်များကို သုံးရန် ဤအကွက်ကို ချန်ထားပါ။ ဖိုင်စာရင်းနှင့် အသံဖိုင်များ ရွေးထားသည့် ဖိုင်တွဲထဲတွင် အတူရှိရမည်။ ဖိုင်စာရင်းတွင် သီးသန့်အချိန် သတ်မှတ်နိုင်သည်။

journal.window.import.visible.text.loading = ဖွင့်နေသည်…

journal.window.import.visible.text.loading.content = အကြောင်းအရာ ဖွင့်နေသည်…

journal.window.import.visible.text.loading.imports = ထည့်သွင်းမှုများ ဖွင့်နေသည်…

journal.window.import.visible.text.no.content.available = အကြောင်းအရာ မရနိုင်ပါ

journal.window.import.visible.text.no.creation.date.was.found.in = ဤဖိုင်တွင် ဖန်တီးသည့်ရက်စွဲ မတွေ့ပါ။ ရက်စွဲ ရွေးပါ သို့မဟုတ် အပ်လုဒ်တင်သည့်ရက်ကို သုံးပါ။

journal.window.import.visible.text.no.items.found = ဘာမှ မတွေ့ပါ

journal.window.import.visible.text.optional = (မဖြည့်လည်းရသည်)

journal.window.import.visible.text.original.saved.description.unavailable = မူရင်း သိမ်းပြီး (ဖော်ပြချက် မရနိုင်ပါ)

journal.window.import.visible.text.overview = အကျဉ်းမြင်ကွင်း

journal.window.import.visible.text.overview.unavailable = ခြုံငုံကြည့်ရန် အကြောင်းအရာ မရနိုင်ပါ

journal.window.import.visible.text.paste.text.or.drop.a.file = စာသား ကူးထည့်ပါ၊ သို့မဟုတ် ဖိုင်တစ်ခု ဆွဲချပါ။ မထည့်သွင်းမီ ရက်စွဲကို အတည်ပြုရမည်။

journal.window.import.visible.text.preparing.preview = အစမ်းကြည့်ရန် ပြင်ဆင်နေသည်…

journal.window.import.visible.text.preview.import = ထည့်သွင်းမှု အစမ်းကြည့်

journal.window.import.visible.text.preview.then.merge.your.archive = စုစည်းဖိုင်ကို အစမ်းကြည့်ပြီး ပေါင်းစည်းပါ

journal.window.import.visible.text.preview.your.recordings = အသံဖိုင်များ အစမ်းကြည့်

journal.window.import.visible.text.progress = တိုးတက်မှု

journal.window.import.visible.text.ready.to.sync.recordings.into.your = အသံဖိုင်များကို ဂျာနယ်ထဲ ပို့ရန် အသင့်ဖြစ်ပြီ။

journal.window.import.visible.text.saving.folder.this.can.take.a = ဖိုင်တွဲကို သိမ်းနေသည်… ဖိုင်တွဲကြီးလျှင် အချိန်ကြာနိုင်သည်။

journal.window.import.visible.text.select.this.tab.to.browse.imported = ထည့်သွင်းထားသည့် အကြောင်းအရာကို လှန်ကြည့်ရန် ဤတဘ်ကို ရွေးပါ

journal.window.import.visible.text.stalled = ဆက်မလုပ်နိုင်ဘဲ ရပ်နေသည်

journal.window.import.visible.text.stalled.no.updates.in.minutes = ဆက်မလုပ်နိုင်ဘဲ ရပ်နေသည်။ 10 မိနစ်အတွင်း အခြေအနေ မပြောင်းပါ။

journal.window.import.visible.text.start.import = ထည့်သွင်းခြင်း စတင်

journal.window.import.visible.text.starting = စတင်နေသည်

journal.window.import.visible.text.status.unavailable = အခြေအနေ မရနိုင်ပါ

journal.window.import.visible.text.still.working = လုပ်ဆောင်နေဆဲ…

journal.window.import.visible.text.the.zip.includes.your.settings.and = ZIP ဖိုင်တွင် ဆက်တင်များနှင့် အထောက်အထားများ ပါသည်။ စီမံလုပ်ဆောင်မှုမှတ်တမ်း၊ ပြန်တည်ဆောက်နိုင်သည့် အညွှန်းနှင့် ကက်ရှ်၊ လော့ခ်နှင့် ယာယီဖိုင်များ မပါပါ။ ပေါင်းစည်းမှုတွင် လက်ခံဂျာနယ်၏ ဆက်တင်များနှင့် ချိတ်ဆက်မှုများ ဆက်ရှိမည်။

journal.window.import.visible.text.this.import.could.not.be.confirmed = ဤထည့်သွင်းမှုကို အတည်မပြုနိုင်ခဲ့ပါ။ ထပ်မရွေးမီ ထည့်သွင်းမှုများကို စစ်ပါ။

journal.window.import.visible.text.this.import.couldn.t.be.confirmed = ထည့်သွင်းမှု ပြီးစီးကြောင်း အတည်မပြုနိုင်ခဲ့ပါ။

journal.window.import.visible.text.this.pdf.uses.its.own.dates = ဤ { $slot1 } ဖိုင်က ၎င်း၏ ရက်စွဲများကို သုံးသည်။ ဖိုင်အတွက် ရက်စွဲတစ်ခု ရွေးနိုင်သည်။

journal.window.import.visible.text.to.take.a.copy.out.of.this.journal = ဤဂျာနယ်မှ မိတ္တူထုတ်ယူရန် ထုတ်ယူရာ စာမျက်နှာတွင် ပြင်ဆင်ပါ။

journal.window.import.visible.text.turn.this.on.if.you.want = ဤထည့်သွင်းမှုနှင့် နောက်ပိုင်း ဤအမျိုးအစား ထည့်သွင်းမှုများအတွက် အကျုံးဝင်သည်။ ပိတ်ထားလျှင် အပ်လုဒ်တင်ထားသည့် မိတ္တူများကို ဖတ်ပြီးနောက် ဂျာနယ်မှ ဖယ်ရှားမည်။ ယခင် ထည့်သွင်းမှုများ ယခင်အတိုင်း ရှိမည်။

journal.window.import.visible.text.unconfirmed = အတည်မပြုရသေးပါ

journal.window.import.visible.text.unknown.import.source = မသိသည့် ထည့်သွင်းမှုရင်းမြစ်

journal.window.import.visible.text.upload.your.file = ဖိုင် အပ်လုဒ်တင်

journal.window.import.visible.text.uploading.your.file.keep.this.page = ဖိုင် အပ်လုဒ်တင်နေသည်… ပြီးသည်အထိ စာမျက်နှာကို ဖွင့်ထားပါ။

journal.window.import.visible.text.validate = မှန်ကန်မှု စစ်

journal.window.import.visible.text.validating = မှန်ကန်မှု စစ်နေသည်

journal.window.import.waiting.heading = ပြန်စစ်ရန် စောင့်နေသည်

journal.window.import.waiting.review = ပြန်စစ်

journal.window.import.window.explanation.could.not.preview.this.import = ဤထည့်သွင်းမှုကို အစမ်းကြည့်မရပါ

journal.window.import.window.explanation.failed.to.save.import = ထည့်သွင်းမှုကို မသိမ်းနိုင်ခဲ့ပါ

journal.window.import.window.explanation.failed.to.save.import.settings = ထည့်သွင်းမှု ဆက်တင်များကို မသိမ်းနိုင်ခဲ့ပါ

journal.window.import.window.explanation.failed.to.start.import = ထည့်သွင်းမှုကို မစနိုင်ခဲ့ပါ

journal.window.import.window.explanation.malformed.import.history.response = ထည့်သွင်းမှုမှတ်တမ်း တုံ့ပြန်ချက် ပုံစံမမှန်ပါ

journal.window.import.window.explanation.stalled.no.updates.in.minutes = ဆက်မလုပ်နိုင်ဘဲ ရပ်နေသည်၊ 10 မိနစ်အတွင်း အခြေအနေ မပြောင်းပါ

journal.window.import.window.explanation.thinking.progress.is.unavailable = စဉ်းစားမှု ပြီးစီးမှုအခြေအနေ မရနိုင်ပါ

journal.window.ingest.notice.app.newer = ထိုစက်ရှိ solstone အက်ပ်က ဂျာနယ်ထက် ပိုသစ်သည်။ ဂျာနယ်ကို အပ်ဒိတ်လုပ်ပါ။

journal.window.ingest.notice.app.older = ထိုစက်ရှိ solstone အက်ပ်က ဂျာနယ်အတွက် ဟောင်းလွန်းသည်။ ထိုစက်တွင် solstone အက်ပ်ကို အပ်ဒိတ်လုပ်ပါ။

journal.window.ingest.notice.cleared.named = ဂျာနယ်က { $device_name } မှ အပ်လုဒ်များကို ပြန်လက်ခံနေသည်

journal.window.ingest.notice.cleared.unnamed = ဂျာနယ်က စက်တစ်လုံးမှ အပ်လုဒ်များကို ပြန်လက်ခံနေသည်

journal.window.ingest.notice.raised.named = ဂျာနယ်က { $device_name } မှ အပ်လုဒ်များကို လက်မခံပါ

journal.window.ingest.notice.raised.unnamed = ဂျာနယ်က စက်တစ်လုံးမှ အပ်လုဒ်များကို လက်မခံပါ

journal.window.ingest.notice.tmux.newer = ထိုစက်ရှိ tmux အတွက် solstone က ဂျာနယ်ထက် ပိုသစ်သည်။ ဂျာနယ်ကို အပ်ဒိတ်လုပ်ပါ။

journal.window.ingest.notice.tmux.older = ထိုစက်ရှိ tmux အတွက် solstone က ဂျာနယ်အတွက် ဟောင်းလွန်းသည်။ tmux အတွက် solstone ကို အပ်ဒိတ်လုပ်ပါ။

journal.window.link.absent = ဂျာနယ်ထဲတွင် မရှိပါ။

journal.window.link.back = ← နောက်သို့

journal.window.link.heading = ဤရင်းမြစ်ကို ဖွင့်မရပါ

journal.window.link.invalid = ဂျာနယ်က ဤလင့်ခ်ကို မဖွင့်ပါ။

journal.window.link.open.journal = ဂျာနယ်ကို ဖွင့်

journal.window.link.read.error = ဤရင်းမြစ်ကို ဂျာနယ်က မစစ်နိုင်ခဲ့ပါ။

journal.window.link.try.again = ထပ်စမ်းပါ

journal.window.link.unsupported = ဤရင်းမြစ် အမျိုးအစားကို ဂျာနယ်က မပြနိုင်ပါ။

journal.window.link.wrong.journal.detail = အခြားဂျာနယ်အတွက် ဖြစ်နိုင်သည်၊ သို့မဟုတ် လင့်ခ် ပြောင်းသွားနိုင်သည်။

journal.window.link.wrong.journal.heading = ဤလင့်ခ်ကို ဤနေရာတွင် ဖွင့်မရပါ။

journal.window.stored.attachment.entry.numbered.audio = { $title } (အသံဖမ်းချက် { $index })

journal.window.stored.attachment.entry.numbered.pdf = { $title } (PDF { $index })

journal.window.stored.attachment.entry.numbered.video = { $title } (ဗီဒီယို { $index })

journal.window.stored.body.summary.activities.no.facet = {
    $quantity ->
    *[other] ကိုယ်လက်လေ့ကျင့်ခန်း၊ အိပ်စက်ခဲ့သည့်ညနှင့် သတိကပ် လေ့ကျင့်မှုတို့ထဲမှ { $count } ခုသည် သက်ဆိုင်ရာ ဂျာနယ်အပိုင်းများတွင် ကဏ္ဍမရှိသဖြင့် လုပ်ဆောင်ချက်စာမျက်နှာတွင် မဖော်ပြပါ။
}

journal.window.stored.body.summary.activities.refreshed = { $quantity ->
    *[other] ဤထည့်သွင်းမှုတွင် ကိုယ်လက်လေ့ကျင့်ခန်း၊ အိပ်စက်ခဲ့သည့်ညနှင့် သတိကပ် လေ့ကျင့်မှုတို့ထဲမှ { $count } ခု၏ အချိန် သို့မဟုတ် အမျိုးအစား ပြောင်းခဲ့သည်။ ယခု ပြောင်းထားသည့်အတိုင်း ပြသည်။
    }

journal.window.stored.body.summary.activities.refused = ကိုယ်လက်လေ့ကျင့်ခန်း၊ အိပ်စက်ခဲ့သည့်ည သို့မဟုတ် သတိကပ် လေ့ကျင့်မှုအချို့ကို { $facets } အောက်တွင် မပြနိုင်ခဲ့ပါ။ နောက်ထည့်သွင်းမှုတွင် ထပ်စမ်းမည်။

journal.window.stored.body.summary.activities.shown = { $quantity ->
    *[other] ကိုယ်လက်လေ့ကျင့်ခန်း၊ အိပ်စက်ခဲ့သည့်ညနှင့် သတိကပ် လေ့ကျင့်မှုတို့ထဲမှ { $count } ခုကို သက်ဆိုင်ရာရက်များတွင် ယခု ပြသည်။
    }

journal.window.stored.body.summary.counts.base = { $written } ရေးပြီး၊ { $unchanged } မပြောင်းပါ၊ { $unreadable } ကို ဖတ်မရ၍ မပြောင်းခဲ့ပါ။

journal.window.stored.body.summary.counts.stayed = { $written } ရေးပြီး၊ { $unchanged } မပြောင်းပါ၊ { $stayed_deleted } က ဖျက်ထားဆဲ၊ { $unreadable } ကို ဖတ်မရ၍ မပြောင်းခဲ့ပါ။

journal.window.stored.body.summary.deferred = { $quantity ->
    *[other] { $source } က ထည့်သွင်းချက် { $count } ခုကို သန်းခေါင်ချိန် တစ်ဖက်သို့ ရွှေ့ခဲ့သည်။ ဂျာနယ်က ပထမ သိမ်းခဲ့သည့် အချိန်ကို ဆက်သုံးသည်။
}

journal.window.stored.body.summary.earlier.waiting = { $quantity ->
    *[other] ယခင် Strava ကိုယ်လက်လေ့ကျင့်ခန်း { $count } ကြိမ်ကို အပ်ဒိတ်မလုပ်နိုင်သေးပါ။ အပ်ဒိတ်မလုပ်မချင်း ဤထည့်သွင်းမှုမှ အချက်အလက်များအနီးတွင် နှစ်ခါ ပေါ်နိုင်သည်။
}

journal.window.stored.body.summary.entries.stayed.deleted = { $quantity ->
    *[other] ထည့်သွင်းချက် { $count } ခု ထည့်ရမည့် ဂျာနယ် အပိုင်းကို ဖျက်ထား၍ မထည့်ခဲ့ပါ။
}

journal.window.stored.body.summary.facet.chosen = ထည့်သွင်းချက်အသစ်များကို { $facet } ကဏ္ဍတွင် သိမ်းထားသည်။

journal.window.stored.body.summary.facet.none = ဤထည့်သွင်းမှုအတွက် ကဏ္ဍ မရွေးထားပါ။ ကဏ္ဍမရှိသည့် ထည့်သွင်းချက်များကို ဂျာနယ်တစ်ခုလုံး ဖတ်ခွင့်ရှိသည့် အေးဂျင့်က ဖတ်နိုင်သည်။ ရွေးထားသည့် ကဏ္ဍများသာ ဖတ်ခွင့်ရှိသည့် အေးဂျင့်က ဖတ်မရပါ။

journal.window.stored.body.summary.facets.another = အခြားကဏ္ဍ

journal.window.stored.body.summary.facets.earlier.only = ယခင်က သိမ်းထားသည့်နေရာ

journal.window.stored.body.summary.facets.many = { $rest } နှင့် { $last } ကဏ္ဍများ

journal.window.stored.body.summary.facets.one = { $facet } ကဏ္ဍ

journal.window.stored.body.summary.facets.with.earlier = { $named } နှင့် ယခင်က သိမ်းထားသည့်နေရာ

journal.window.stored.body.summary.heading = # { $source } ထည့်သွင်းမှု

journal.window.stored.body.summary.held.back.reading = { $quantity ->
    *[other] တိုင်းတာချက် { $count } ခု ထည့်ရမည့် ဂျာနယ် အပိုင်းကို ဖတ်မရ၍ မထည့်ခဲ့ပါ။
}

journal.window.stored.body.summary.hole.converging = - { $endpoint }၊ { $place }: Oura တွင် ပြောင်းထား၍ ဂျာနယ်က အချိန်အသစ်သို့ အပြီးမရွှေ့ရသေးပါ။ ဤရက်ကို ထပ်တောင်းသည့် ထည့်သွင်းမှုတွင် အပြီးရွှေ့မည်

journal.window.stored.body.summary.hole.deferred = - { $endpoint }၊ { $place }: Oura က သန်းခေါင်ချိန် တစ်ဖက်သို့ ရွှေ့ခဲ့သည်။ ဂျာနယ်က ပထမ သိမ်းခဲ့သည့် အချိန်ကို ဆက်သုံးသည်

journal.window.stored.body.summary.hole.held.back = - { $endpoint }၊ { $place }: မထည့်ရသေးပါ။ ဖတ်မရခဲ့သည့် ဂျာနယ် အပိုင်းတွင် ရှိပြီးသား ဖြစ်နိုင်သည်။ ဤရက်ကို ထပ်တောင်းသည့် ထည့်သွင်းမှုတွင် ထပ်စမ်းမည်

journal.window.stored.body.summary.hole.moved.far = - { $endpoint }၊ { $place }: Oura က တစ်ရက်ထက်ပို ရွှေ့ခဲ့သည်။ ဂျာနယ်က ပထမ သိမ်းခဲ့သည့် နေရာတွင်သာ ဆက်ထားသည်

journal.window.stored.body.summary.hole.record.refused = - { $endpoint }၊ { $place }: သက်ဆိုင်သည့်ရက်တွင် မပြနိုင်ခဲ့ပါ။ ဤရက်ကို ထပ်တောင်းသည့် ထည့်သွင်းမှုတွင် ထပ်စမ်းမည်

journal.window.stored.body.summary.hole.unreadable = - { $endpoint }၊ { $place }: ထည့်ရမည့် ဂျာနယ် အပိုင်းကို ဖတ်မရပါ။ ဤရက်ကို ထပ်တောင်းသည့် ထည့်သွင်းမှုတွင် ထပ်စမ်းမည်

journal.window.stored.body.summary.joined.hidden = { $quantity ->
    *[other] ဖျောက်ထားသည့် ကိုယ်လက်လေ့ကျင့်ခန်းနှင့် အချက်အလက် { $count } ခု ပေါင်းသွား၍ ၎င်းတို့ကိုပါ ဖျောက်ထားသည်။
}

journal.window.stored.body.summary.kept.facet = { $quantity ->
    *[other] ဂျာနယ်၏ အပိုင်း { $count } ခုတွင် ယခင်ထည့်သွင်းမှုမှ ကဏ္ဍရှိပြီးသားဖြစ်၍ ဤထည့်သွင်းမှုမှ အချက်အလက်ကို ထိုကဏ္ဍအောက်တွင်လည်း ဖတ်နိုင်သည်။
}

journal.window.stored.body.summary.kept.unfiled = ယခင်ထည့်သွင်းချက်အချို့မှာ ကဏ္ဍ မရှိသေးပါ။ ဂျာနယ်တစ်ခုလုံး ဖတ်ခွင့်ရှိသည့် အေးဂျင့်ကသာ ၎င်းတို့ကို ဖတ်နိုင်သည်။

journal.window.stored.body.summary.listed.moved = {
    $quantity ->
    *[other] လုပ်ဆောင်ချက်စာမျက်နှာတွင် ရှိပြီးသား သိမ်းထားသည့် အချက်အလက် { $count } ခုကို { $facets } မှ ဤထည့်သွင်းမှု၏ ကဏ္ဍသို့ ရွှေ့ခဲ့သည်။
}

journal.window.stored.body.summary.listed.over.none.none.shown = { $quantity ->
    *[other] စာရင်းထဲမှ ဘာမှ မရွှေ့ခဲ့ပါ။ အချက်အလက် { $count } ခု ရွှေ့ရမည်ဖြစ်ပြီး ယခင်က တစ်ခုမျှ ပြမထားပါ။
}

journal.window.stored.body.summary.listed.over.none.shown = { $quantity ->
    *[other] စာရင်းထဲမှ ဘာမှ မရွှေ့ခဲ့ပါ။ အချက်အလက် { $count } ခု ရွှေ့ရမည်ဖြစ်ပြီး ယခင်က { $shown } ဟု ပြခဲ့သည်။
}

journal.window.stored.body.summary.listed.over.some.none.shown = { $quantity ->
    *[other] စာရင်းထဲမှ ကျန်အချက်အလက်များက ယခင်နေရာတွင်သာ ရှိသည်။ စုစုပေါင်း { $count } ခု ရွှေ့ရမည်ဖြစ်ပြီး ယခင်က တစ်ခုမျှ ပြမထားပါ။
}

journal.window.stored.body.summary.listed.over.some.shown = { $quantity ->
    *[other] စာရင်းထဲမှ ကျန်အချက်အလက်များက ယခင်နေရာတွင်သာ ရှိသည်။ စုစုပေါင်း { $count } ခု ရွှေ့ရမည်ဖြစ်ပြီး ယခင်က { $shown } ဟု ပြခဲ့သည်။
}

journal.window.stored.body.summary.metric.daily.activity = နေ့စဉ် လှုပ်ရှားမှု

journal.window.stored.body.summary.metric.daily.cardiovascular.age = နှလုံးသွေးကြော အသက်

journal.window.stored.body.summary.metric.daily.readiness = အဆင်သင့်ဖြစ်မှု

journal.window.stored.body.summary.metric.daily.resilience = ပြန်လည်နာလန်ထူနိုင်စွမ်း

journal.window.stored.body.summary.metric.daily.sleep = အိပ်စက်မှု ရမှတ်များ

journal.window.stored.body.summary.metric.daily.spo2 = သွေးတွင်း အောက်ဆီဂျင်

journal.window.stored.body.summary.metric.daily.stress = စိတ်ဖိစီးမှု

journal.window.stored.body.summary.metric.heartrate = နှလုံးခုန်နှုန်း

journal.window.stored.body.summary.metric.rest.mode.period = အနားယူသည့် ကာလများ

journal.window.stored.body.summary.metric.ring.configuration = လက်စွပ် အသေးစိတ်

journal.window.stored.body.summary.metric.session = လုပ်ဆောင်ခဲ့သည့် အကြိမ်များ

journal.window.stored.body.summary.metric.sleep.time = အကြံပြု အိပ်ရာဝင်ချိန်များ

journal.window.stored.body.summary.metric.tags = အမှတ်တပ်စာများ

journal.window.stored.body.summary.metric.vo2.max = VO2 max

journal.window.stored.body.summary.metric.workout = ကိုယ်လက်လေ့ကျင့်ခန်းများ

journal.window.stored.body.summary.moved = { $quantity ->
    *[other] { $source } က ထည့်သွင်းချက် { $count } ခု၏ အချိန်များကို ပြောင်းထားသည်။ ဂျာနယ်က ၎င်းတို့ကို အချိန်အသစ်အတိုင်း ပြသည်။
}

journal.window.stored.body.summary.moved.far = { $quantity ->
    *[other] { $source } က ထည့်သွင်းချက် { $count } ခုကို တစ်ရက်ထက်ပို ရွှေ့ခဲ့သည်။ ဂျာနယ်က ပထမ သိမ်းခဲ့သည့် နေရာတွင်သာ ဆက်ထားသည်။
}

journal.window.stored.body.summary.oura.days.heartrate = { $from } မှ { $to } အထိ

journal.window.stored.body.summary.oura.days.other = { $from } မှ { $to } အထိ Oura ရက်များ

journal.window.stored.body.summary.oura.empty = - { $endpoint }: အလွတ်၊ { $days } အတွက် ဘာမှမရှိပါ

journal.window.stored.body.summary.oura.failed = - { $endpoint }: မအောင်မြင်ပါ — { $error }

journal.window.stored.body.summary.oura.failed.part.way = - { $endpoint }: လမ်းတစ်ဝက်တွင် မအောင်မြင်ပါ။ { $through } အထိ အပြည့် ဖတ်ပြီးနောက် { $error }

journal.window.stored.body.summary.oura.read.entries = { $quantity ->
    *[other] - { $endpoint }: { $days } အတွက် ထည့်သွင်းချက် { $count } ခု ဖတ်ပြီး
}

journal.window.stored.body.summary.oura.read.heartrate = { $quantity ->
    *[other] - { $endpoint }: { $days } အတွက် တိုင်းတာချက် { $count } ခု ဖတ်ပြီး
}

journal.window.stored.body.summary.oura.refusal.documented = "{ $scope }" ခွင့်ပြုချက် လိုသည်။ ထည့်သွင်းရန် Oura ကို ပြန်ချိတ်ပြီး ခွင့်ပြုပါ

journal.window.stored.body.summary.oura.refusal.named = { $scopes } ခွင့်ပြုချက် လိုကြောင်း Oura က ပြောသည်။ ထည့်သွင်းရန် Oura ကို ပြန်ချိတ်ပြီး ခွင့်ပြုပါ

journal.window.stored.body.summary.oura.refusal.not.named = မည်သည့် ခွင့်ပြုချက် လိုသည်ကို Oura က မပြောပါ

journal.window.stored.body.summary.oura.refusal.said = Oura ၏ တုံ့ပြန်ချက်: { $detail }

journal.window.stored.body.summary.oura.refused = - { $endpoint }: လက်မခံပါ — { $why }

journal.window.stored.body.summary.oura.refused.part.way = - { $endpoint }: လမ်းတစ်ဝက်တွင် လက်မခံတော့ပါ။ { $through } အထိ အပြည့် ဖတ်ပြီးနောက် { $why }

journal.window.stored.body.summary.oura.through.day = Oura ရက် { $day }

journal.window.stored.body.summary.overlapping.nights = ဤထည့်သွင်းမှုထဲမှ Oura ၏ ညမှတ်တမ်း { $count } ခုသည် အခြားညနှင့် အချိန်ထပ်နေသည်။ တစ်ခုစီကို Oura ပေးသည့်အတိုင်း သိမ်းထားသည်။ ပြောင်းသွားသည့်ညကို Oura က အသစ်တစ်ခုအဖြစ် မှတ်ထားလျှင် နှစ်ညလုံး ပေါ်မည်။

journal.window.stored.body.summary.placed.zone = { $zone } ဖြင့် ရက်နှင့် အချိန်များကို သတ်မှတ်ထားသည်။

journal.window.stored.body.summary.refiled = { $quantity ->
    *[other] ဂျာနယ်၏ အပိုင်း { $count } ခုတွင် အချက်အလက် ရှိပြီးသားဖြစ်သည်။ ယခု ထိုအချက်အလက်ကို ယခင်ကဏ္ဍအစား ဤကဏ္ဍတွင် သိမ်းထားသည်။
}

journal.window.stored.body.summary.replaced = ဤထည့်သွင်းမှု မပြီးမီ နောက်ထည့်သွင်းမှုတစ်ခုက အစားထိုးခဲ့သည်။

journal.window.stored.body.summary.retained.revisions = { $quantity ->
    *[other] အပ်ဒိတ်လုပ်ထားသည့် ထည့်သွင်းချက် { $count } ခုကို ယခင်အတိုင်း { $facets } အောက်တွင် ဆက်သိမ်းထားသည်။
}

journal.window.stored.body.summary.section.couldnt.be.read = ## ဖတ်မရခဲ့ပါ

journal.window.stored.body.summary.section.from.oura = ## Oura မှ

journal.window.stored.body.summary.section.held.back = ## ဆိုင်းထားသည်

journal.window.stored.body.summary.section.held.back.intro = မထည့်ရသေးပါ။ တစ်ခုစီက ဖတ်မရခဲ့သည့် ဂျာနယ် အပိုင်းတစ်ခုတွင် ရှိပြီးသား ဖြစ်နိုင်သည်။ နောက်ထည့်သွင်းမှုတွင် ထပ်စမ်းမည်။

journal.window.stored.body.summary.section.not.read = ## မဖတ်ခဲ့ပါ

journal.window.stored.body.summary.section.not.saved.yet = ## မသိမ်းရသေးပါ

journal.window.stored.body.summary.section.not.written.in.full = ## အပြည့်အစုံ မရေးနိုင်ခဲ့ပါ

journal.window.stored.body.summary.section.not.written.in.full.intro = Oura က ဤအရာများအတွက် တုံ့ပြန်ခဲ့သော်လည်း ဂျာနယ်က အားလုံး မရေးနိုင်ခဲ့ပါ။

journal.window.stored.body.summary.section.read = ## ဖတ်ပြီး

journal.window.stored.body.summary.split.rows = { $quantity ->
    *[other] ထည့်သွင်းချက်အသစ် { $count } ခုကို အချိန်ပိုင်းတူ ယခင်ထည့်သွင်းချက်များနှင့် သီးသန့် သိမ်းထားသည်။ တစ်ခုစီ၏ ကဏ္ဍ ဆက်ရှိမည်။
}

journal.window.stored.body.summary.stage.end.before.start = မစမီ အဆုံးသတ်ထားသည်

journal.window.stored.body.summary.stage.row.too.large = သိမ်းရန် ကြီးလွန်းသည်

journal.window.stored.body.summary.stage.span.too.long = အချိန်အပိုင်းအခြား ရှည်လွန်းသည်

journal.window.stored.body.summary.stage.time = ဂျာနယ် ဖတ်နိုင်သည့် အချိန် မပါပါ

journal.window.stored.body.summary.stage.type = ဂျာနယ် ဖတ်နိုင်သည့် အမျိုးအစား မပါပါ

journal.window.stored.body.summary.strava.added.and.updated = { $quantity ->
    *[other] { $added }၊ နောက်ဆုံး ထည့်သွင်းမှုနောက်ပိုင်း ပြောင်းသည့် ကိုယ်လက်လေ့ကျင့်ခန်း { $updated } ကြိမ်ကို အပ်ဒိတ်လုပ်ခဲ့သည်။
}

journal.window.stored.body.summary.strava.added.count = { $quantity ->
    *[other] ကိုယ်လက်လေ့ကျင့်ခန်း { $count } ကြိမ် ထည့်ပြီး
}

journal.window.stored.body.summary.strava.added.none = ကိုယ်လက်လေ့ကျင့်ခန်းအသစ် မရှိပါ။

journal.window.stored.body.summary.strava.added.only = { $quantity ->
    *[other] ကိုယ်လက်လေ့ကျင့်ခန်း { $count } ကြိမ် ထည့်ပြီး။
}

journal.window.stored.body.summary.strava.conversion.moves.open = { $quantity ->
    *[other] အချက်အလက် { $count } ခုကို အပြီး မရွှေ့နိုင်သေးပါ။ ဂျာနယ် နောက်တစ်ကြိမ်စချိန်တွင် ထပ်စမ်းမည်။ ထို့နောက် ပြင်ဆင်နိုင်သည်။
}

journal.window.stored.body.summary.strava.conversion.no.workout = { $quantity ->
    *[other] ယခင် အချက်အလက် { $count } ခုကို ယခင်အတိုင်း ထားခဲ့သည်။ မည်သည့် ကိုယ်လက်လေ့ကျင့်ခန်းနှင့် သက်ဆိုင်သည်ကို ဂျာနယ်က အတည်မပြုနိုင်ခဲ့ပါ။
}

journal.window.stored.body.summary.strava.conversion.waiting = ယခင် ကိုယ်လက်လေ့ကျင့်ခန်းအချို့ကို အပ်ဒိတ်မလုပ်နိုင်သေးပါ။ ဂျာနယ် နောက်တစ်ကြိမ်စချိန်တွင် ထပ်စမ်းမည်။

journal.window.stored.body.summary.strava.facet.chosen = ဤထည့်သွင်းမှုအတွက် { $facet } ကဏ္ဍကို ရွေးထားသည်။

journal.window.stored.body.summary.strava.facet.chosen.none = ဤထည့်သွင်းမှုအတွက် ကဏ္ဍ မရွေးခဲ့ပါ။ ကဏ္ဍမရှိသည့် ကိုယ်လက်လေ့ကျင့်ခန်းကို လုပ်ဆောင်ချက်စာမျက်နှာတွင် မဖော်ပြသလို ယင်းမှ လူများ သို့မဟုတ် အရာများ မထွက်လာပါ။ အချို့ကဏ္ဍများသာ ကြည့်ခွင့်ရှိသည့် အေးဂျင့်များလည်း မမြင်ရပါ။ ရှာဖွေမှုနှင့် ခန္ဓာကိုယ် စာမျက်နှာတွင် ဆက်မြင်ရမည်။

journal.window.stored.body.summary.strava.facet.default = ကိုယ်လက်လေ့ကျင့်ခန်းအသစ်များကို Strava ထည့်သွင်းမှုများအတွက် ရွေးထားသည့် { $facet } ကဏ္ဍတွင် သိမ်းထားသည်။

journal.window.stored.body.summary.strava.facet.unset = ဤထည့်သွင်းမှုနှင့် Strava ထည့်သွင်းမှုများအတွက် ကဏ္ဍ မရွေးထား၍ သို့မဟုတ် သတ်မှတ်ထားသည့် ကဏ္ဍကို ရပ်နားထား၍ သို့မဟုတ် မရှိတော့၍ ကိုယ်လက်လေ့ကျင့်ခန်းအသစ်များတွင် ကဏ္ဍမရှိပါ။ ကဏ္ဍမရှိသည့် ကိုယ်လက်လေ့ကျင့်ခန်းကို လုပ်ဆောင်ချက်စာမျက်နှာတွင် မဖော်ပြသလို ယင်းမှ လူများ သို့မဟုတ် အရာများ မထွက်လာပါ။ အချို့ကဏ္ဍများသာ ကြည့်ခွင့်ရှိသည့် အေးဂျင့်များလည်း မမြင်ရပါ။ ရှာဖွေမှုနှင့် ခန္ဓာကိုယ် စာမျက်နှာတွင် ဆက်မြင်ရမည်။

journal.window.stored.body.summary.strava.filed = { $quantity ->
    *[other] ကိုယ်လက်လေ့ကျင့်ခန်း { $count } ကြိမ်ကို ယခု { $facet } တွင် သိမ်းထားသည်။
}

journal.window.stored.body.summary.strava.filed.one.moved = ကိုယ်လက်လေ့ကျင့်ခန်း 1 ကြိမ်ကို ယခု { $facet } တွင် သိမ်းထားသည်။ အခြားကဏ္ဍမှ ရွှေ့ခဲ့သည်။

journal.window.stored.body.summary.strava.filed.some.moved = { $quantity ->
    *[other] ကိုယ်လက်လေ့ကျင့်ခန်း { $count } ကြိမ်ကို ယခု { $facet } တွင် သိမ်းထားသည်။ ထိုအထဲမှ { $moved } ကြိမ်ကို အခြားကဏ္ဍမှ ရွှေ့ခဲ့သည်။
}

journal.window.stored.body.summary.strava.kept.filed = { $quantity ->
    *[other] ကိုယ်လက်လေ့ကျင့်ခန်း { $count } ကြိမ်ကို ယခင်အတိုင်း { $facet } တွင် ဆက်သိမ်းထားသည်။
}

journal.window.stored.body.summary.strava.kept.sensed = {
    $quantity ->
    *[other] လုပ်ဆောင်ချက်စာမျက်နှာတွင် ဖော်ပြထားပြီးဖြစ်သဖြင့် ကိုယ်လက်လေ့ကျင့်ခန်း { $count } ကြိမ်ကို ယခင်နေရာတွင်သာ ဆက်ထားသည်။
}

journal.window.stored.body.summary.strava.kept.unreadable = {
    $quantity ->
    *[other] သက်ဆိုင်ရာ နေ့၏ လုပ်ဆောင်ချက်စာမျက်နှာတွင် ဖော်ပြထားသည်များကို သင့်ဂျာနယ်က ဖတ်မရခဲ့သဖြင့် ကိုယ်လက်လေ့ကျင့်ခန်း { $count } ကြိမ်ကို ယခင်နေရာတွင်သာ ဆက်ထားသည်။ ထပ်ထည့်သွင်းပါက ထပ်စမ်းမည်။
}

journal.window.stored.body.summary.strava.listed.moved = { $quantity ->
    *[other] ကိုယ်လက်လေ့ကျင့်ခန်း { $count } ကြိမ်ကို { $facets } မှ ဤထည့်သွင်းမှု၏ ကဏ္ဍသို့ ရွှေ့ခဲ့သည်။
}

journal.window.stored.body.summary.strava.listed.over.none.shown = { $quantity ->
    *[other] သိမ်းထားပြီးသား ကိုယ်လက်လေ့ကျင့်ခန်းများကို မရွှေ့ခဲ့ပါ။ { $count } ကြိမ် ရွှေ့မည်ဖြစ်သော်လည်း ယခင်က တစ်ခုမျှ ပြမထားပါ။
}

journal.window.stored.body.summary.strava.listed.over.shown = { $quantity ->
    *[other] သိမ်းထားပြီးသား ကိုယ်လက်လေ့ကျင့်ခန်းများကို မရွှေ့ခဲ့ပါ။ { $count } ကြိမ် ရွှေ့မည်ဖြစ်ပြီး ယခင်က { $shown } ဟု ပြခဲ့သည်။
}

journal.window.stored.body.summary.strava.names.cached = { $quantity ->
    *[other] ကိုယ်လက်လေ့ကျင့်ခန်း { $count } ကြိမ်၏ စာသားကို ယခင် ထည့်သွင်းမှုတစ်ခုတွင် ဖတ်ခဲ့သည်။
}

journal.window.stored.body.summary.strava.names.created = { $quantity ->
    *[other] ကိုယ်လက်လေ့ကျင့်ခန်းများမှ လူနှင့် အရာ { $count } ခုကို ထည့်ခဲ့သည်။
}

journal.window.stored.body.summary.strava.names.elsewhere = { $quantity ->
    *[other] ကိုယ်လက်လေ့ကျင့်ခန်း { $count } ကြိမ်၏ စာသားကို မဖတ်ခဲ့ပါ။ အခြားထည့်သွင်းမှုတစ်ခုက ကိုယ်လက်လေ့ကျင့်ခန်း စာသားများကို ဖတ်နေသည်။ ထပ်ထည့်သွင်းချိန်တွင် ဖတ်မည်။
}

journal.window.stored.body.summary.strava.names.failed = { $quantity ->
    *[other] ကိုယ်လက်လေ့ကျင့်ခန်း { $count } ကြိမ်ကို မဖတ်နိုင်ခဲ့ပါ။ ထပ်ထည့်သွင်းလျှင် ထပ်စမ်းမည်။
}

journal.window.stored.body.summary.strava.names.none.created = ဤတစ်ကြိမ် လူများ၊ အရာများကို မထည့်ခဲ့ပါ။

journal.window.stored.body.summary.strava.names.promotion.unavailable = ဂျာနယ်က ကဏ္ဍများကို မဖတ်နိုင်၍ ဤတစ်ကြိမ် လူများ၊ အရာများကို မထည့်နိုင်ခဲ့ပါ။ ထပ်ထည့်သွင်းလျှင် ထပ်စမ်းမည်။

journal.window.stored.body.summary.strava.names.read = { $quantity ->
    *[other] ကိုယ်လက်လေ့ကျင့်ခန်း { $count } ကြိမ်၏ စာသားတွင် ပါသည့် လူများ၊ ကိရိယာများကို ရှာရန် မူရင်းစာသားကို ဖတ်ခဲ့သည်။
}

journal.window.stored.body.summary.strava.names.set.aside = { $quantity ->
    *[other] ကိုယ်လက်လေ့ကျင့်ခန်း { $count } ကြိမ်၏ စာသားကို မဖတ်ခဲ့ပါ။ ရပ်နားထားသည့် သို့မဟုတ် မရှိတော့သည့် ကဏ္ဍတွင် သိမ်းထားသည်။ ထိုကဏ္ဍ ပြန်ဖွင့်လျှင် သို့မဟုတ် အခြားကဏ္ဍသို့ ထည့်သွင်းလျှင် ဖတ်မည်။
    }

journal.window.stored.body.summary.strava.names.store.unavailable = ကိုယ်လက်လေ့ကျင့်ခန်းများမှ မှတ်သားခဲ့သည်များကို ဂျာနယ်က ဖွင့်ခြင်း သို့မဟုတ် သိမ်းခြင်း မလုပ်နိုင်ခဲ့ပါ။ ထိုထဲမှ လူများ၊ ကိရိယာများ အားလုံးကို ဤတစ်ကြိမ်တွင် မဖတ်နိုင်ခဲ့ပါ သို့မဟုတ် မထည့်နိုင်ခဲ့ပါ။ ထပ်ထည့်သွင်းလျှင် ထပ်စမ်းမည်။

journal.window.stored.body.summary.strava.names.waiting.lane = { $quantity ->
    *[other] ကိုယ်လက်လေ့ကျင့်ခန်း { $count } ကြိမ်၏ စာသားကို ဤတစ်ကြိမ် မဖတ်ခဲ့ပါ။ ထိုစာသားကို ဖတ်ခွင့်ရှိသည့် စဉ်းစားမှုကို မပြင်ဆင်ရသေးပါ။ ပြင်ဆင်ပြီး ထပ်ထည့်သွင်းလျှင် ဖတ်မည်။
}

journal.window.stored.body.summary.strava.names.waiting.no.condition = { $quantity ->
    *[other] ကိုယ်လက်လေ့ကျင့်ခန်း { $count } ကြိမ်၏ စာသားကို ဤတစ်ကြိမ် မဖတ်ခဲ့ပါ။ ဂျာနယ်က စီမံလုပ်ဆောင်ချိန်ကို စောင့်ပြီး ထိုအချိန်ကို မသတ်မှတ်ရသေးပါ။ သတ်မှတ်ပြီး ထပ်ထည့်သွင်းလျှင် ဖတ်မည်။
}

journal.window.stored.body.summary.strava.names.waiting.settings = { $quantity ->
    *[other] ကိုယ်လက်လေ့ကျင့်ခန်း { $count } ကြိမ်၏ စာသားကို ဤတစ်ကြိမ် မဖတ်ခဲ့ပါ။ ဂျာနယ်၏ ဆက်တင်များကို ဖတ်မရ၍ ထပ်ထည့်သွင်းချိန်တွင် ဖတ်မည်။
}

journal.window.stored.body.summary.strava.names.waiting.stopped = { $quantity ->
    *[other] ကိုယ်လက်လေ့ကျင့်ခန်း { $count } ကြိမ်၏ စာသားကို ဤတစ်ကြိမ် မဖတ်ခဲ့ပါ။ ထပ်ထည့်သွင်းချိန်တွင် ဖတ်မည်။
}

journal.window.stored.body.summary.strava.names.waiting.window = { $quantity ->
    *[other] ကိုယ်လက်လေ့ကျင့်ခန်း { $count } ကြိမ်၏ စာသားကို ဤတစ်ကြိမ် မဖတ်ခဲ့ပါ။ စီမံလုပ်ဆောင်ချိန်အတွင်း ထည့်သွင်းလျှင် ဖတ်မည်။
}

journal.window.stored.body.summary.strava.records.no.facet = {
    $quantity ->
    *[other] ကိုယ်လက်လေ့ကျင့်ခန်း { $count } ကြိမ်တွင် ကဏ္ဍမရှိသဖြင့် လုပ်ဆောင်ချက်စာမျက်နှာတွင် မဖော်ပြပါ။
}

journal.window.stored.body.summary.strava.records.refused = ဤတစ်ကြိမ်တွင် ကိုယ်လက်လေ့ကျင့်ခန်းအားလုံးကို လုပ်ဆောင်ချက်စာမျက်နှာတွင် မဖော်ပြနိုင်ခဲ့ပါ။ ထပ်ထည့်သွင်းပါက ထပ်စမ်းမည်။

journal.window.stored.body.summary.strava.records.written = {
    $quantity ->
    *[other] ကိုယ်လက်လေ့ကျင့်ခန်း { $count } ကြိမ်ကို သက်ဆိုင်ရာရက်၏ လုပ်ဆောင်ချက်စာမျက်နှာတွင် အသစ် ဖော်ပြထားသည်။
}

journal.window.stored.body.summary.strava.replaced = { $quantity ->
    *[other] ဂျာနယ်ဗားရှင်းအဟောင်းက အချိန်မှားထားခဲ့သည့် ကိုယ်လက်လေ့ကျင့်ခန်း { $count } ကြိမ်ကို အချိန်မှန်တွင် ပြန်ထားသည်။
}

journal.window.stored.body.summary.strava.section.activities = ## လုပ်ဆောင်ချက်များ

journal.window.stored.body.summary.strava.section.facet = ## ကဏ္ဍ

journal.window.stored.body.summary.strava.section.people.and.gear = ## လူများနှင့် ကိရိယာများ

journal.window.stored.body.summary.strava.updated.only = { $quantity ->
    *[other] ကိုယ်လက်လေ့ကျင့်ခန်းအသစ် မရှိပါ။ နောက်ဆုံး ထည့်သွင်းမှုနောက်ပိုင်း ပြောင်းသည့် ကိုယ်လက်လေ့ကျင့်ခန်း { $updated } ကြိမ်ကို အပ်ဒိတ်လုပ်ခဲ့သည်။
}

journal.window.stored.body.summary.took.facet = { $quantity ->
    *[other] ဂျာနယ်၏ အပိုင်း { $count } ခုက Oura ရွှေ့ထည့်လိုက်သည့် ထည့်သွင်းချက်၏ ကဏ္ဍကို အသီးသီး ရရှိခဲ့သည်။ ထိုအပိုင်းများထဲမှ အချက်အလက်ကို ထိုကဏ္ဍအောက်တွင် ဖတ်နိုင်သည်။
}

journal.window.stored.body.summary.unsure.bullet = { $quantity ->
    *[other] - { $endpoint }: { $count } ခု မထည့်ခဲ့ပါ။ { $days } မှ ဖျက်ထားသည့် အချက်အလက်တွင် ပါခဲ့ခြင်းရှိမရှိကို ဂျာနယ်က မသိနိုင်ပါ
}

journal.window.stored.body.summary.windows.count = { $quantity ->
    *[other] ဂျာနယ်၏ အပိုင်း { $count } ခု
}

journal.window.stored.daylio.activities.line = { $daylio } ထဲရှိ လုပ်ဆောင်ချက်များ · { $activities }

journal.window.stored.daylio.field = { $name }: { $value }

journal.window.stored.daylio.mood.line = { $daylio } ထဲရှိ စိတ်ခံစားချက် · { $mood }

journal.window.stored.document.calls.count = { $quantity ->
    *[other] မော်ဒယ် ခေါ်သုံးမှု { $count } ကြိမ်
}

journal.window.stored.document.date = **ရက်စွဲ:** { $date } ({ $source })

journal.window.stored.document.engine.unknown = မသိရသေးပါ

journal.window.stored.document.extraction = **ထုတ်ယူမှု:** { $engine } — စာသားအလွှာ { $text_layer }၊ မော်ဒယ်ဖြင့် ထုတ်ယူ { $model_extracted }၊ { $pages } အနက် မရနိုင် { $unavailable }၊ ပုံဖော်ပြချက်ပါ { $image_described }၊ { $model_calls }

journal.window.stored.document.extraction.recognized = **ထုတ်ယူမှု:** { $engine } — စာသားအလွှာ { $text_layer }၊ စာသားဖတ်ယူ { $recognized }၊ မော်ဒယ်ဖြင့် ထုတ်ယူ { $model_extracted }၊ { $pages } အနက် မရနိုင် { $unavailable }၊ ပုံဖော်ပြချက်ပါ { $image_described }၊ { $model_calls }

journal.window.stored.document.marker.image.description = > [ပုံဖော်ပြချက် — မော်ဒယ်ဖြင့် ဖန်တီးထားသည်]

journal.window.stored.document.marker.image.description.raster = > [ပုံဖော်ပြချက် — မော်ဒယ်ဖြင့် ဖန်တီးထားသည်၊ မူရင်း: { $path }]

journal.window.stored.document.marker.image.description.unavailable.no.raster = > [ပုံဖော်ပြချက် မရနိုင်ပါ — { $reason }၊ စာမျက်နှာပုံ ဖန်တီး၍ မရခဲ့ပါ]

journal.window.stored.document.marker.image.description.unavailable.raster = > [ပုံဖော်ပြချက် မရနိုင်ပါ — { $reason }၊ စာမျက်နှာပုံကို { $path } တွင် သိမ်းထားသည်]

journal.window.stored.document.marker.image.description.unavailable.stripped = > [ပုံဖော်ပြချက် မရနိုင်ပါ — { $reason }]

journal.window.stored.document.marker.model.extracted = > [မော်ဒယ်ဖြင့် စာမျက်နှာပုံမှ ထုတ်ယူထားသည် — အမှားပါနိုင်သည်]

journal.window.stored.document.marker.model.extracted.raster = > [မော်ဒယ်ဖြင့် စာမျက်နှာပုံမှ ထုတ်ယူထားသည် — အမှားပါနိုင်သည်၊ မူရင်း: { $path }]

journal.window.stored.document.marker.page.text.unavailable.no.raster = > [စာမျက်နှာစာသား မရနိုင်ပါ — { $reason }၊ စာမျက်နှာပုံ ဖန်တီး၍ မရခဲ့ပါ]

journal.window.stored.document.marker.page.text.unavailable.raster = > [စာမျက်နှာစာသား မရနိုင်ပါ — { $reason }၊ စာမျက်နှာပုံကို { $path } တွင် သိမ်းထားသည်]

journal.window.stored.document.marker.page.text.unavailable.stripped = > [စာမျက်နှာစာသား မရနိုင်ပါ — { $reason }]

journal.window.stored.document.page.heading = ## စာမျက်နှာ { $page }

journal.window.stored.document.pages = **စာမျက်နှာ:** { $count }

journal.window.stored.document.pages.count = { $quantity ->
    *[other] စာမျက်နှာ { $count } မျက်နှာ
}

journal.window.stored.document.type = **အမျိုးအစား:** စာရွက်စာတမ်း

journal.window.stored.document.worker.warnings = **ထုတ်ယူကိရိယာ သတိပေးချက်များ:**

journal.window.stored.event.all.day.multi = { $quantity ->
    *[other] **{ $date }** ({ $days } ရက်)
}

journal.window.stored.event.all.day.single = **{ $date }** (တစ်နေ့လုံး)

journal.window.stored.event.preview.all.day = တစ်နေ့လုံး

journal.window.stored.event.preview.days = { $quantity ->
    *[other] { $days } ရက်
}

journal.window.stored.event.repeats = ထပ်ဖြစ်မည့် အစီအစဉ်: { $rule }

journal.window.stored.event.rrule.count = { $quantity ->
    *[other] { $base }၊ { $count } ကြိမ်
}

journal.window.stored.event.rrule.daily = နေ့စဉ်

journal.window.stored.event.rrule.every.days = { $interval } ရက်တစ်ကြိမ်

journal.window.stored.event.rrule.every.months = { $interval } လတစ်ကြိမ်

journal.window.stored.event.rrule.every.weeks = { $interval } ပတ်တစ်ကြိမ်

journal.window.stored.event.rrule.every.years = { $interval } နှစ်တစ်ကြိမ်

journal.window.stored.event.rrule.in.months = { $base }၊ { $months } တွင်

journal.window.stored.event.rrule.month.apr = ဧပြီ

journal.window.stored.event.rrule.month.aug = ဩဂုတ်

journal.window.stored.event.rrule.month.dec = ဒီဇင်ဘာ

journal.window.stored.event.rrule.month.feb = ဖေဖော်ဝါရီ

journal.window.stored.event.rrule.month.jan = ဇန်နဝါရီ

journal.window.stored.event.rrule.month.jul = ဇူလိုင်

journal.window.stored.event.rrule.month.jun = ဇွန်

journal.window.stored.event.rrule.month.mar = မတ်

journal.window.stored.event.rrule.month.may = မေ

journal.window.stored.event.rrule.month.nov = နိုဝင်ဘာ

journal.window.stored.event.rrule.month.oct = အောက်တိုဘာ

journal.window.stored.event.rrule.month.sep = စက်တင်ဘာ

journal.window.stored.event.rrule.monthly = လစဉ်

journal.window.stored.event.rrule.on.days = { $base }၊ { $days } တွင်

journal.window.stored.event.rrule.on.monthday = { $base }၊ ရက် { $days } တွင်

journal.window.stored.event.rrule.until = { $base }၊ { $until } အထိ

journal.window.stored.event.rrule.weekday.fri = သောကြာ

journal.window.stored.event.rrule.weekday.mon = တနင်္လာ

journal.window.stored.event.rrule.weekday.sat = စနေ

journal.window.stored.event.rrule.weekday.sun = တနင်္ဂနွေ

journal.window.stored.event.rrule.weekday.thu = ကြာသပတေး

journal.window.stored.event.rrule.weekday.tue = အင်္ဂါ

journal.window.stored.event.rrule.weekday.wed = ဗုဒ္ဓဟူး

journal.window.stored.event.rrule.weekly = အပတ်စဉ်

journal.window.stored.event.rrule.yearly = နှစ်စဉ်

journal.window.stored.event.timed.duration = **{ $when }** ({ $minutes } မိနစ်)

journal.window.stored.event.where = နေရာ — { $location }

journal.window.stored.event.with = ပါဝင်သူ: { $names }

journal.window.stored.evernote.attachment.missing = ဤထုတ်ယူထားသည့်ဖိုင်တွင် ပူးတွဲဖိုင်တစ်ခု လိုနေသည်။

journal.window.stored.evernote.attachment.oversized = ပူးတွဲဖိုင်တစ်ခုက 25 MB ကျော်၍ ချန်ထားခဲ့သည်။

journal.window.stored.evernote.attachment.unmatched = ပူးတွဲဖိုင်တစ်ခုသည် ဤမှတ်စုနှင့် မကိုက်၍ ချန်ထားခဲ့သည်။

journal.window.stored.evernote.author = ရေးသူ: { $author }

journal.window.stored.evernote.encrypted = ဤမှတ်စု၏ အပိုင်းတစ်ခုကို Evernote တွင် ကုဒ်ဝှက်ထားသည်။ ထိုအပိုင်းကို မထည့်ခဲ့ပါ။

journal.window.stored.evernote.tags = အမှတ်တပ်စာများ: { $tags }

journal.window.stored.evernote.task.due = { $title }၊ နောက်ဆုံးရက် { $due }

journal.window.stored.evernote.url = url: { $url }

journal.window.stored.image.caption = **ပုံစာ:**

journal.window.stored.image.date = **ရက်စွဲ:** { $date }

journal.window.stored.image.description.header = > [ပုံဖော်ပြချက် — မော်ဒယ်ဖြင့် ရယူထားသည်]

journal.window.stored.image.description.unavailable = > မရနိုင်ပါ — { $reason }

journal.window.stored.image.dimensions = **အတိုင်းအတာ:** { $width }×{ $height }

journal.window.stored.image.entry.numbered = { $title } (ဓာတ်ပုံ { $index })

journal.window.stored.image.entry.untitled = { $source } · { $date }

journal.window.stored.image.format = **ဖိုင်ပုံစံ:** { $format }

journal.window.stored.image.type = **အမျိုးအစား:** ပုံ

journal.window.import.takeoutphotos.action.cancel = ထည့်သွင်းမှု ပယ်ဖျက်
journal.window.import.takeoutphotos.action.confirm = { $quantity ->
   *[other] ဓာတ်ပုံ { $display } ပုံ ထည့်သွင်း
}
journal.window.import.takeoutphotos.action.confirmremaining = { $quantity ->
   *[other] ကျန်ရှိသည့် ဓာတ်ပုံ { $display } ပုံ ထည့်သွင်း
}
journal.window.import.takeoutphotos.action.finish = ထည့်သွင်းမှု အပြီးသတ်
journal.window.import.takeoutphotos.action.tryagain = ထပ်စမ်းပါ
journal.window.import.takeoutphotos.action.viewimport = ဤထည့်သွင်းမှုကို ကြည့်
journal.window.import.takeoutphotos.back = ထည့်သွင်းမှုများသို့ ပြန်သွား
journal.window.import.takeoutphotos.cancelled.heading = ထည့်သွင်းမှု ပယ်ဖျက်ပြီး
journal.window.import.takeoutphotos.cancelled.nomore = ဓာတ်ပုံများ ထပ်မဝင်တော့ပါ။ သင့်ထုတ်ယူထားသည့်ဖိုင်သည် ရှိနေသည့်နေရာတွင်ပင် ဆက်ရှိမည်။
journal.window.import.takeoutphotos.cancelled.none = သင့်ဂျာနယ်ထဲသို့ မည်သည့်အရာမျှ မထည့်သွင်းခဲ့ပါ။ သင့်ထုတ်ယူထားသည့်ဖိုင်သည် ရှိနေသည့်နေရာတွင်ပင် ဆက်ရှိမည်။
journal.window.import.takeoutphotos.checked = { $quantity ->
   *[other] ဓာတ်ပုံ { $display } ပုံကို မူလနေရာတွင်ပင် စစ်ဆေးပြီး။
}
journal.window.import.takeoutphotos.confirmed.body = အတည်ပြုပြီး။ သင့်ကွန်ပျူတာရှိ solstone အက်ပ်သည် ယခု ရွေးထားသည့် ဓာတ်ပုံများကို ထည့်သွင်းနိုင်ပြီဖြစ်သည်။ တိုးတက်မှုကို ကြည့်ရှုရန် solstone အက်ပ်သို့ ပြန်သွားပါ။ သင့်ထုတ်ယူထားသည့်ဖိုင်သည် သင့်အဓိကမိတ္တူအဖြစ် ရှိနေသည့်နေရာတွင်ပင် ဆက်ရှိမည်။
journal.window.import.takeoutphotos.confirmed.bodydevice = အတည်ပြုပြီး။ { $device } ရှိ solstone အက်ပ်သည် ယခု ရွေးထားသည့် ဓာတ်ပုံများကို ထည့်သွင်းနိုင်ပြီဖြစ်သည်။ တိုးတက်မှုကို ကြည့်ရှုရန် solstone အက်ပ်သို့ ပြန်သွားပါ။ သင့်ထုတ်ယူထားသည့်ဖိုင်သည် သင့်အဓိကမိတ္တူအဖြစ် ရှိနေသည့်နေရာတွင်ပင် ဆက်ရှိမည်။
journal.window.import.takeoutphotos.confirmed.heading = သင့် Google Takeout ဓာတ်ပုံများကို ထည့်သွင်းနေသည်
journal.window.import.takeoutphotos.confirmed.waitingclaim = solstone အက်ပ်က ၎င်းတို့ကို စတင်ထည့်သွင်းသည်အထိ စောင့်နေသည်။
journal.window.import.takeoutphotos.fromdevice = { $device } မှ
journal.window.import.takeoutphotos.heading = Google Takeout ဓာတ်ပုံများ ပြန်စစ်
journal.window.import.takeoutphotos.heading.finish = Google Takeout ဓာတ်ပုံများ ထည့်သွင်းမှု အပြီးသတ်
journal.window.import.takeoutphotos.heading.resuming = ကျန်ရှိသည့် Google Takeout ဓာတ်ပုံများကို အတည်ပြု
journal.window.import.takeoutphotos.idle.body = သင့်ကွန်ပျူတာရှိ solstone အက်ပ်၏ ထည့်သွင်းမှုအပိုင်းမှ စကင်ဖတ်မှု စတင်ပြီးနောက် ထိုနေရာမှ ပြန်စစ်ရန် လင့်ခ်ကို ဖွင့်ပါ။
journal.window.import.takeoutphotos.idle.heading = ပြန်စစ်ရန် စောင့်နေသည့် Google Takeout ဓာတ်ပုံ မရှိပါ
journal.window.import.takeoutphotos.leftout.ambiguous = ရက်စွဲ သို့မဟုတ် ကိုက်ညီချက် မရှင်းလင်း
journal.window.import.takeoutphotos.leftout.busymoments = ဓာတ်ပုံအများအပြား ရိုက်ထားသည့် အခိုက်အတန့်များမှ ပုံအပိုများ
journal.window.import.takeoutphotos.leftout.footer = ချန်လှပ်ထားသည့် မည်သည့်အရာအတွက်မျှ ဓာတ်ပုံအကြောင်းအရာကို မသိမ်းထားပါ။ သင့်ထုတ်ယူထားသည့်ဖိုင် မပြောင်းလဲဘဲ ဆက်ရှိမည်။
journal.window.import.takeoutphotos.leftout.localdups = ဤထုတ်ယူထားသည့်ဖိုင်အတွင်း ထပ်နေသည့် မိတ္တူများ
journal.window.import.takeoutphotos.leftout.localdupsnote = ထုတ်ယူထားသည့်ဖိုင်အတွင်းရှိ အပိုမိတ္တူများကို စက်တွင်း၌ သီးခြားဓာတ်ပုံများအဖြစ် မသတ်မှတ်ထားပါ
journal.window.import.takeoutphotos.leftout.neardups = ဆင်တူလွန်းသည့် ပုံများ
journal.window.import.takeoutphotos.leftout.noise = ချန်လှပ်ထားသည့် အခြားဓာတ်ပုံများ
journal.window.import.takeoutphotos.leftout.other = ချန်လှပ်ထားသည့် အခြားအရာများ
journal.window.import.takeoutphotos.leftout.outsiderange = ရွေးထားသည့် ရက်အပိုင်းအခြား ပြင်ပ
journal.window.import.takeoutphotos.leftout.rejected = အမှိုက်ပုံးထဲတွင် ရှိသည် သို့မဟုတ် ဖယ်ထုတ်ထားသည်
journal.window.import.takeoutphotos.leftout.screenshots = မျက်နှာပြင်ပုံများ
journal.window.import.takeoutphotos.leftout.shared = မျှဝေထားသည့် ဓာတ်ပုံများ
journal.window.import.takeoutphotos.leftout.sharednote = မျှဝေထားသည့် ဓာတ်ပုံများ သို့မဟုတ် တွဲဖက်ထံမှ ဓာတ်ပုံများအနက် သင်က အကြိုက်ဆုံးအဖြစ် အမှတ်အသား မပြုထားသည့် ပုံများ
journal.window.import.takeoutphotos.leftout.trigger = { $quantity ->
   *[other] အရာ { $display } ခု ချန်လှပ်ထားသည်
}
journal.window.import.takeoutphotos.leftout.uncertain = မူလရင်းမြစ် သို့မဟုတ် အသေးစိတ် မသေချာ
journal.window.import.takeoutphotos.leftout.undated = ရိုက်ကူးရက်စွဲ မပါ
journal.window.import.takeoutphotos.leftout.undatednote = ယုံကြည်စိတ်ချရသည့် ရိုက်ကူးရက်စွဲ မပါသော အရာများကို ချန်ထားသည်
journal.window.import.takeoutphotos.leftout.unreadable = ဖတ်မရသည့် အရာများ
journal.window.import.takeoutphotos.leftout.unsupportedformat = မပံ့ပိုးသည့် ပုံစံရှိ ဓာတ်ပုံများ
journal.window.import.takeoutphotos.leftout.unsupportedformatnote = JPEG နှင့် PNG မဟုတ်သည့် HEIC ကဲ့သို့သော ပုံစံများ
journal.window.import.takeoutphotos.leftout.videos = ဗီဒီယိုများ
journal.window.import.takeoutphotos.localdups = { $quantity ->
   *[other] ဤထုတ်ယူထားသည့်ဖိုင်အတွင်း ထပ်နေသည့် မိတ္တူ { $display } ခုကို စက်တွင်း၌ သီးခြားဓာတ်ပုံအဖြစ် မသတ်မှတ်ခဲ့ပါ။
}
journal.window.import.takeoutphotos.pinnedrange = ယခင် ရွေးချယ်မှုမှ ရက်အပိုင်းအခြားကို ဆက်ထားသည်: { $range }။
journal.window.import.takeoutphotos.range.all = အားလုံး
journal.window.import.takeoutphotos.range.allsince = အားလုံး ({ $earliest } မှစ၍)
journal.window.import.takeoutphotos.range.empty = ဤရက်အပိုင်းအခြားတွင် ရွေးထားသည့် ဓာတ်ပုံ မရှိပါ။ ဓာတ်ပုံများ ထည့်သွင်းရန် ပိုကျယ်သည့် ရက်အပိုင်းအခြား ရွေးပါ။
journal.window.import.takeoutphotos.range.heading = ထည့်သွင်းမည့် ရက်စွဲများ
journal.window.import.takeoutphotos.range.oneyear = ပြီးခဲ့သည့် 1 နှစ်
journal.window.import.takeoutphotos.range.sixmonths = ပြီးခဲ့သည့် 6 လ
journal.window.import.takeoutphotos.range.thirtydays = ပြီးခဲ့သည့် ရက် 30
journal.window.import.takeoutphotos.recap.leftout = { $quantity ->
   *[other] ရွေးထားသည့် ဓာတ်ပုံ { $display } ပုံကို သင့်ဂျာနယ်တွင် ယခင်က ချန်လှပ်ထားခဲ့သဖြင့် ဆက်ချန်လှပ်ထားသည်။
}
journal.window.import.takeoutphotos.recap.matched = { $quantity ->
   *[other] ရွေးထားသည့် ဓာတ်ပုံ { $display } ပုံသည် သင့်ဂျာနယ်တွင် ရှိပြီးသား ဓာတ်ပုံများနှင့် ကိုက်ညီသဖြင့် ဆက်စပ်ထားသည်။
}
journal.window.import.takeoutphotos.recap.received = { $quantity ->
   *[other] ဓာတ်ပုံ { $display } ပုံသည် သင့်ဂျာနယ်ထဲသို့ ရောက်ရှိပြီးဖြစ်၍ ထိုနေရာတွင် ဆက်ရှိမည်။
}
journal.window.import.takeoutphotos.recap.suppressed = { $quantity ->
   *[other] ရွေးထားသည့် ဓာတ်ပုံ { $display } ပုံကို သင့်ဂျာနယ်မှ ယခင်က ဖယ်ရှားခဲ့သဖြင့် ဆက်ချန်ထားသည်။
}
journal.window.import.takeoutphotos.resuming.lostack = ရွေးထားသည့် ဓာတ်ပုံတစ်ပုံစီ၏ အခြေအနေကို သင့်ဂျာနယ်က သိရှိပြီးဖြစ်သည်။ နောက်ထပ် ဓာတ်ပုံများ မပို့ဘဲ ဤထည့်သွင်းမှုကို အပြီးသတ်ရန် အတည်ပြုပါ။
journal.window.import.takeoutphotos.resuming.remaining = { $quantity ->
   *[other] ထည့်သွင်းရန် ဓာတ်ပုံ { $display } ပုံ ကျန်ရှိနေသည်။
}
journal.window.import.takeoutphotos.stale.body = ဤပြန်စစ်ခြင်းသည် ပြီးစီးသွားခြင်း၊ ပယ်ဖျက်ထားခြင်း သို့မဟုတ် သက်တမ်းကုန်သွားခြင်း ဖြစ်နိုင်သည်။ သင့်ကွန်ပျူတာရှိ solstone အက်ပ်၏ ထည့်သွင်းမှုအပိုင်းမှ စကင်ဖတ်မှု သို့မဟုတ် ပြန်စကင်ဖတ်မှု စတင်ပါ။
journal.window.import.takeoutphotos.stale.heading = ဤပြန်စစ်ရန် လင့်ခ်ကို သုံး၍မရတော့ပါ
journal.window.import.takeoutphotos.stalenotice = ဤပြန်စစ်ခြင်းတွင် အပြောင်းအလဲရှိသဖြင့် နောက်ဆုံး အရေအတွက်များကို အောက်တွင် ဖော်ပြထားသည်။
journal.window.import.takeoutphotos.summary.plain = { $quantity ->
   *[other] သင့်ဂျာနယ်က အမှတ်ရဖွယ် ဓာတ်ပုံ { $display } ပုံ ရွေးထားသည်။
}
journal.window.import.takeoutphotos.summary.single = { $quantity ->
   *[other] သင့်ဂျာနယ်က အမှတ်ရဖွယ် ဓာတ်ပုံ { $display } ပုံ ရွေးထားသည် ({ $date })။
}
journal.window.import.takeoutphotos.summary.span = သင့်ဂျာနယ်က အမှတ်ရဖွယ် ဓာတ်ပုံ { $display } ပုံ ရွေးထားသည် ({ $earliest } မှ { $latest } အထိ)။
journal.window.import.takeoutphotos.tgznote = အတည်ပြုပြီးနောက် သင့်ကွန်ပျူတာတွင် TGZ စုစည်းဖိုင်များကို ဒုတိယအကြိမ် ဖတ်ရန် လိုအပ်သည်။
journal.window.import.takeoutphotos.thinkingnotsetup = စဉ်းစားမှုကို မစီစဉ်သတ်မှတ်ရသေးပါ။ သို့သော် ဤဓာတ်ပုံများသည် ယခုပင် ဝင်လာနိုင်ပြီး ဖော်ပြချက်များ ရရှိရန် စောင့်နေမည်။
journal.window.import.takeoutphotos.unavailable.body = သင့်ဂျာနယ်သည် Google Takeout ဓာတ်ပုံ ပြန်စစ်ခြင်းကို မပံ့ပိုးသေးပါ။ သင့်ဂျာနယ်ကို အပ်ဒိတ်လုပ်ပြီးနောက် သင့်ကွန်ပျူတာရှိ solstone အက်ပ်၏ ထည့်သွင်းမှုအပိုင်းမှ စကင်ဖတ်မှု စတင်ပါ။
journal.window.import.takeoutphotos.unavailable.heading = Google Takeout ဓာတ်ပုံများ ပြန်စစ်ရန် သင့်ဂျာနယ်ကို အပ်ဒိတ်လုပ်ပါ
journal.window.import.takeoutphotos.units.days = { $quantity ->
   *[other] { $display } ရက်
}
journal.window.import.takeoutphotos.units.gloss = ရှာဖွေနိုင်ရန် ဓာတ်ပုံအသစ်တစ်ပုံစီအတွက် ဖော်ပြချက်ကို တစ်ကြိမ်သာ ဖန်တီးသည်။ သင့်ဂျာနယ်က ရှိပြီးသားပုံနှင့် အတိအကျ ကိုက်ညီကြောင်း တွေ့ရှိပါက ဓာတ်ပုံ ရောက်ရှိချိန်တွင် နောက်ထပ် မိတ္တူ မထည့်ဘဲ ထိုပုံနှင့် ဆက်စပ်ပေးသည်။ မကြာသေးမီက ရက်များကို ဦးစွာ စီမံလုပ်ဆောင်ပြီး ထို့ထက်စောသည့် ရက်များကို ရက်စွဲအသစ်ဆုံးမှ အဟောင်းဆုံးအထိ အစဉ်လိုက် စီမံလုပ်ဆောင်သည်။ သင့်ထုတ်ယူထားသည့်ဖိုင်သည် သင့်အဓိကမိတ္တူအဖြစ် ရှိနေသည့်နေရာတွင်ပင် ဆက်ရှိမည်။
journal.window.import.takeoutphotos.units.heading = ဤထည့်သွင်းမှုမှ စီမံလုပ်ဆောင်မည့် အရာများ
journal.window.import.takeoutphotos.units.photos = { $quantity ->
   *[other] ဓာတ်ပုံ { $display } ပုံ
}
journal.window.import.takeoutphotos.units.segments = { $quantity ->
   *[other] အပိုင်း { $display } ခုခန့်
}
journal.window.import.takeoutphotos.units.thoughts = { $quantity ->
   *[other] စဉ်းစားချက် { $display } ခုခန့်
}
journal.window.import.takeoutphotos.unreadableskipped = { $quantity ->
   *[other] စကင်ဖတ်စဉ် အရာ { $display } ခုကို ဖတ်မရသဖြင့် ကျော်သွားသည်။
}
journal.window.import.takeoutphotos.unsupportedskipped = { $quantity ->
   *[other] စကင်ဖတ်စဉ် မပံ့ပိုးသည့် ပုံစံရှိ ဓာတ်ပုံ { $display } ပုံကို ကျော်သွားသည်။
}
journal.window.import.takeoutphotos.updateerror = ဤပြန်စစ်ခြင်းကို အပ်ဒိတ်လုပ်ရန် သင့်ဂျာနယ်ကို ချိတ်ဆက်မရပါ။ ထပ်စမ်းပါ။
journal.window.import.status.stage.detect = ဖိုင်ကို စစ်ဆေးခြင်း
journal.window.import.status.stage.unknown = စီမံလုပ်ဆောင်ခြင်း
journal.window.import.strings.stage.stage = အဆင့်
journal.window.import.status.failed.line.execution = ဖိုင်ကို စီမံလုပ်ဆောင်စဉ် မအောင်မြင်ပါ
journal.window.import.status.failed.line.publication = သင့်ဂျာနယ်တွင် သိမ်းဆည်းစဉ် မအောင်မြင်ပါ
journal.window.import.status.unconfirmed.line.publication = သင့်ဂျာနယ်တွင် သိမ်းဆည်းပြီးကြောင်း အတည်မပြုနိုင်ခဲ့ပါ
journal.window.import.status.unconfirmed.line.finalization = ပြီးစီးကြောင်း အတည်မပြုနိုင်ခဲ့ပါ
journal.window.import.status.failed.line.timeout = မပြီးစီးမီ စောင့်ချိန်ကုန်သွားသည်
journal.window.import.status.unconfirmed.line.timeout = အတည်မပြုနိုင်မီ စောင့်ချိန်ကုန်သွားသည်
journal.window.import.status.unconfirmed.line.interrupted = မပြီးစီးမီ ကြားတွင် ရပ်သွားသည်
journal.window.import.status.unavailable.line.storage = သိမ်းထားသည့် အခြေအနေကို မစစ်နိုင်ခဲ့ပါ
journal.window.import.status.failed.line.detect = ဖိုင်ကို စစ်ဆေးစဉ် မအောင်မြင်ပါ
journal.window.import.detail.failed.lead.execution = ဖိုင်ကို စီမံလုပ်ဆောင်စဉ် ဤထည့်သွင်းမှု မအောင်မြင်ခဲ့ပါ။
journal.window.import.detail.failed.lead.publication = သင့်ဂျာနယ်တွင် သိမ်းဆည်းစဉ် ဤထည့်သွင်းမှု မအောင်မြင်ခဲ့ပါ။
journal.window.import.detail.unconfirmed.lead.publication = ဤထည့်သွင်းမှု သိမ်းဆည်းပြီးစီးကြောင်း သင့်ဂျာနယ်က အတည်မပြုနိုင်ခဲ့ပါ။
journal.window.import.detail.unconfirmed.lead.finalization = ဤထည့်သွင်းမှု ပြီးစီးကြောင်း သင့်ဂျာနယ်က အတည်မပြုနိုင်ခဲ့ပါ။
journal.window.import.detail.failed.lead.timeout = မပြီးစီးမီ ဤထည့်သွင်းမှု စောင့်ချိန်ကုန်သွားသည်။
journal.window.import.detail.unconfirmed.lead.timeout = ဤထည့်သွင်းမှု ပြီးစီးကြောင်း သင့်ဂျာနယ်က အတည်မပြုနိုင်မီ စောင့်ချိန်ကုန်သွားသည်။
journal.window.import.detail.unconfirmed.lead.interrupted = မပြီးစီးမီ ဤထည့်သွင်းမှု ကြားတွင် ရပ်သွားသည်။
journal.window.import.detail.unavailable.lead.storage = ဤထည့်သွင်းမှု၏ သိမ်းထားသည့် အခြေအနေကို သင့်ဂျာနယ်က မစစ်နိုင်ခဲ့ပါ။
journal.window.import.detail.failed.lead.detect = ဖိုင်ကို စစ်ဆေးစဉ် ဤထည့်သွင်းမှု မအောင်မြင်ခဲ့ပါ။
journal.window.import.detail.failed.lead.generic = စီမံလုပ်ဆောင်စဉ် ဤထည့်သွင်းမှု မအောင်မြင်ခဲ့ပါ။
journal.window.import.detail.outcome.next.execution = ဖိုင်သည် ပုံမှန်အတိုင်း ပွင့်ကြောင်းနှင့် ပံ့ပိုးသည့် ဖိုင်ပုံစံ ဖြစ်ကြောင်း စစ်ဆေးပြီး ဤဖိုင်ကို ထပ်မံ မထည့်သွင်းမီ သင့်ဂျာနယ်ကို စစ်ဆေးပါ။
journal.window.import.detail.outcome.next.detect = ဖိုင်သည် ပုံမှန်အတိုင်း ပွင့်ကြောင်းနှင့် ပံ့ပိုးသည့် ဖိုင်ပုံစံ ဖြစ်ကြောင်း စစ်ဆေးပြီး ထပ်မံ ထည့်သွင်းကြည့်ပါ။
journal.window.import.detail.outcome.next.publication.failed = သင့်ဂျာနယ်တွင် နေရာလွတ် ရှိကြောင်း စစ်ဆေးပြီး ဤဖိုင်ကို ထပ်မံ မထည့်သွင်းမီ ဤဖိုင်မှ တစ်စုံတစ်ရာ ရှိနေပြီး ဖြစ်မဖြစ် စစ်ဆေးပါ။
journal.window.import.detail.outcome.next.check.before.reimport = ဤဖိုင်ကို ထပ်မံ မထည့်သွင်းမီ ဤဖိုင်မှ တစ်စုံတစ်ရာ ဂျာနယ်ထဲတွင် ရှိနေပြီး ဖြစ်မဖြစ် စစ်ဆေးပါ။
journal.window.import.detail.outcome.next.timeout = ထပ်မံ မကြိုးစားမီ ဤဖိုင်မှ တစ်စုံတစ်ရာ ရှိနေပြီး ဖြစ်မဖြစ် သိရန် သင့်ဂျာနယ်ကို စစ်ဆေးပါ။
journal.window.import.detail.outcome.next.interrupted = ဤထည့်သွင်းမှု လုပ်ဆောင်နေစဉ် သင့်ဂျာနယ် ပြန်လည်စတင်ခဲ့ခြင်း ဖြစ်နိုင်သည်။ ဤဖိုင်ကို ထပ်မံ မထည့်သွင်းမီ ဤဖိုင်မှ တစ်စုံတစ်ရာ ရှိနေပြီး ဖြစ်မဖြစ် စစ်ဆေးပါ။
journal.window.import.detail.outcome.next.reload.or.check = ဤစာမျက်နှာကို ပြန်ဖွင့်ပါ၊ သို့မဟုတ် ဤဖိုင်မှ တစ်စုံတစ်ရာ ရှိနေပြီး ဖြစ်မဖြစ် သိရန် သင့်ဂျာနယ်ကို စစ်ဆေးပါ။
journal.window.import.detail.outcome.next.failed.generic = ဖိုင်နှင့် သင့်ဂျာနယ်ကို စစ်ဆေးပြီး ထပ်မံ ထည့်သွင်းကြည့်ပါ။
journal.window.import.link.label.view.import.details = ထည့်သွင်းမှု အသေးစိတ် ကြည့်
journal.window.backup.history.details = ဤအရန်မိတ္တူ အကြောင်း
journal.window.backup.verification.passed = စစ်ဆေးခဲ့သည့် အချက်အလက်များတွင် ပြဿနာ မတွေ့ပါ

journal.window.import.history.label.added = ထည့်ချိန်

journal.window.backup.copy.operation.reason.labels.backup.running = အရန်သိမ်း အလုပ်တစ်ခု လည်ပတ်နေသဖြင့် မည်သည့်အရာကိုမျှ မပိတ်ခဲ့၊ မဖျက်ခဲ့ပါ။ ပြီးဆုံးသည်အထိ စောင့်ပြီး ထပ်စမ်းပါ။

journal.window.backup.copy.operation.reason.labels.teardown.not.started = သင့်အရန်မိတ္တူကို ပိတ်ခြင်းနှင့် ဖျက်ခြင်းကို စတင်မရခဲ့ပါ။ အရန်မိတ္တူကို မပြောင်းလဲခဲ့ပါ။ ထပ်စမ်းပါ။ ဆက်လက် စတင်မရပါက အကူအညီ ရယူပါ။

journal.window.backup.copy.operation.reason.labels.teardown.partial = သင့်အရန်မိတ္တူကို ပိတ်ခြင်းနှင့် ဖျက်ခြင်း တစ်ဝက်တွင် ရပ်သွားသဖြင့် အချို့ သို့မဟုတ် အားလုံး ဖျက်ပြီးဖြစ်နိုင်သည်။ အရန်သိမ်းခြင်း ဖွင့်ထားဆဲဖြစ်ပါက အပြီးသတ်ရန် ထပ်စမ်းပါ။ ထပ်မံ ရပ်သွားပါက အကူအညီ ရယူပါ။

journal.window.import.detail.merge.entities.created = { $quantity ->
   *[other] { $count } ခု ဖန်တီးပြီး
    }

journal.window.import.detail.merge.entities.merged = { $quantity ->
   *[other] { $count } ခု ပေါင်းစည်းပြီး
    }

journal.window.import.detail.merge.facets.created = { $quantity ->
   *[other] { $count } ခု ဖန်တီးပြီး
    }

journal.window.import.detail.merge.facets.merged = { $quantity ->
   *[other] { $count } ခု ပေါင်းစည်းပြီး
    }

journal.window.import.detail.merge.imports.copied = { $quantity ->
   *[other] { $count } ခု မိတ္တူကူးပြီး
    }

journal.window.import.detail.merge.imports.skipped = { $quantity ->
   *[other] { $count } ခု ကျော်သွားသည်
    }

journal.window.stored.body.summary.retained.unfiled = { $quantity ->
   *[other] အပ်ဒိတ်လုပ်ထားသည့် ထည့်သွင်းချက် { $count } ခုသည် ကဏ္ဍ မရှိဘဲ ဆက်ရှိနေသည်။
    }

journal.window.stored.body.summary.strava.kept.unfiled = { $quantity ->
   *[other] ကိုယ်လက်လေ့ကျင့်ခန်း { $count } ခုသည် ကဏ္ဍ မရှိဘဲ ဆက်ရှိနေသည်။
    }

journal.window.stored.event.rrule.nth.fri = { $position ->
    [first] ပထမ သောကြာ
    [second] ဒုတိယ သောကြာ
    [third] တတိယ သောကြာ
    [fourth] စတုတ္ထ သောကြာ
    [fifth] ပဉ္စမ သောကြာ
   *[last] နောက်ဆုံး သောကြာ
    }

journal.window.stored.event.rrule.nth.mon = { $position ->
    [first] ပထမ တနင်္လာ
    [second] ဒုတိယ တနင်္လာ
    [third] တတိယ တနင်္လာ
    [fourth] စတုတ္ထ တနင်္လာ
    [fifth] ပဉ္စမ တနင်္လာ
   *[last] နောက်ဆုံး တနင်္လာ
    }

journal.window.stored.event.rrule.nth.sat = { $position ->
    [first] ပထမ စနေ
    [second] ဒုတိယ စနေ
    [third] တတိယ စနေ
    [fourth] စတုတ္ထ စနေ
    [fifth] ပဉ္စမ စနေ
   *[last] နောက်ဆုံး စနေ
    }

journal.window.stored.event.rrule.nth.sun = { $position ->
    [first] ပထမ တနင်္ဂနွေ
    [second] ဒုတိယ တနင်္ဂနွေ
    [third] တတိယ တနင်္ဂနွေ
    [fourth] စတုတ္ထ တနင်္ဂနွေ
    [fifth] ပဉ္စမ တနင်္ဂနွေ
   *[last] နောက်ဆုံး တနင်္ဂနွေ
    }

journal.window.stored.event.rrule.nth.thu = { $position ->
    [first] ပထမ ကြာသပတေး
    [second] ဒုတိယ ကြာသပတေး
    [third] တတိယ ကြာသပတေး
    [fourth] စတုတ္ထ ကြာသပတေး
    [fifth] ပဉ္စမ ကြာသပတေး
   *[last] နောက်ဆုံး ကြာသပတေး
    }

journal.window.stored.event.rrule.nth.tue = { $position ->
    [first] ပထမ အင်္ဂါ
    [second] ဒုတိယ အင်္ဂါ
    [third] တတိယ အင်္ဂါ
    [fourth] စတုတ္ထ အင်္ဂါ
    [fifth] ပဉ္စမ အင်္ဂါ
   *[last] နောက်ဆုံး အင်္ဂါ
    }

journal.window.stored.event.rrule.nth.wed = { $position ->
    [first] ပထမ ဗုဒ္ဓဟူး
    [second] ဒုတိယ ဗုဒ္ဓဟူး
    [third] တတိယ ဗုဒ္ဓဟူး
    [fourth] စတုတ္ထ ဗုဒ္ဓဟူး
    [fifth] ပဉ္စမ ဗုဒ္ဓဟူး
   *[last] နောက်ဆုံး ဗုဒ္ဓဟူး
    }

journal.window.stored.event.rrule.on.nth = { $base }၊ { $days } တွင်

journal.window.backup.copy.destination.edit.refusals.setup.cut.short = ထိုနေရာရှိ ယခင် စီစဉ်သတ်မှတ်မှုသည် ကြားတွင် ရပ်သွားပြီး အပြီးမသတ်နိုင်သဖြင့် မည်သည့်အရာမျှ မသိမ်းခဲ့ပါ။ သင့်ဘတ်ကတ်ထဲမှ ဗလာ ဖိုင်တွဲတစ်ခုကို သုံးပါ။

journal.window.backup.copy.destination.existing.action = ဤအရန်မိတ္တူကို သုံး

journal.window.backup.copy.destination.existing.back = အခြား သိုလှောင်ရာ ထည့်

journal.window.backup.copy.destination.existing.lead = ထိုနေရာတွင် သင့်ဂျာနယ်၏ အရန်မိတ္တူ ရှိနှင့်ပြီးဖြစ်သည်။ ၎င်းကို သုံးလျှင် မိတ္တူအသစ်များကို ထိုထဲရှိ မိတ္တူများတွင် ထပ်ထည့်မည်။

journal.window.backup.copy.destination.existing.saved = သိမ်းပြီး။ ထိုနေရာတွင် သင့်ဂျာနယ်၏ အရန်မိတ္တူ ရှိနှင့်ပြီးဖြစ်သဖြင့် အရန်သိမ်းမှုကို ဖွင့်ချိန်တွင် ယင်းအကြောင်း မေးမည်။

journal.window.backup.copy.destination.existing.shared = အခြား ကွန်ပျူတာပေါ်ရှိ သင့်ဂျာနယ် မိတ္တူတစ်ခုကလည်း ထိုနေရာသို့ အရန်သိမ်းနေပါက ကွန်ပျူတာနှစ်လုံးသည် အရန်မိတ္တူ တစ်ခုတည်းကို မျှသုံးနေသည်: တစ်လုံးတွင် အရန်သိမ်းမှုကို ပိတ်ပြီး ဖျက်လိုက်လျှင် နှစ်လုံးလုံးအတွက် ဖျက်မည်။

journal.window.backup.copy.destination.existing.title = ထိုနေရာတွင် ရှိပြီးသား အရန်မိတ္တူကို သုံးမည်လား။

journal.window.backup.copy.destination.in.use.saved = အရန်သိမ်းမှုကို ဖွင့်လျှင် သိမ်းထားသည့် သိုလှောင်ရာကို သုံးမည်:

journal.window.backup.copy.destination.in.use.unsaved = အရန်သိမ်းမှုကို မဖွင့်မီ ဤသိုလှောင်ရာကို သိမ်းပါ၊ သို့မဟုတ် သိမ်းထားသည့် သိုလှောင်ရာကို သုံးရန် ဤအကွက်များကို ရှင်းလင်းပါ:

journal.window.backup.copy.destination.in.use.unsaved.first = အရန်သိမ်းမှုကို မဖွင့်မီ ဤသိုလှောင်ရာကို သိမ်းပါ။

journal.window.backup.copy.destination.reason.labels.repository.key.refused = ထိုနေရာတွင် သင့်ပြန်ရယူကီးဖြင့် ဖွင့်မရသည့် အရန်မိတ္တူ ရှိနှင့်ပြီးဖြစ်သည်။ အခြား သိုလှောင်ရာတစ်ခု ရွေးပါ။

journal.window.backup.copy.destination.reason.labels.setup.cut.short = ထိုနေရာရှိ ယခင် စီစဉ်သတ်မှတ်မှုသည် ကြားတွင် ရပ်သွားပြီး အပြီးမသတ်နိုင်ပါ။ သင့်ဘတ်ကတ်ထဲမှ ဗလာ ဖိုင်တွဲတစ်ခုကို သုံးပါ။

journal.window.backup.copy.operation.reason.labels.backup.changed = လုပ်ဆောင်နေစဉ် သင့်အရန်မိတ္တူ သို့မဟုတ် သင့်ဂျာနယ်ထဲတွင် တစ်စုံတစ်ရာ ပြောင်းလဲသွားသဖြင့် ဤတစ်ကြိမ်တွင် မည်သည့်အရာမျှ မဖျက်ခဲ့ပါ။ ထပ်စမ်းပါ။

journal.window.backup.copy.operation.reason.labels.backup.unread = မီဒီယာ ရွှေ့သိမ်းမှုက သင့်အရန်မိတ္တူထဲသို့ မည်သည့်အရာများ ရွှေ့ထည့်ခဲ့သည်ကို သင့်ဂျာနယ်သည် ၎င်း၏ မှတ်ထားချက်မှ မသိနိုင်သကဲ့သို့ စစ်ရှာရန် သင့်အရန်မိတ္တူကိုလည်း မကြည့်နိုင်ခဲ့ပါ၊ ထို့ကြောင့် ဤတစ်ကြိမ်တွင် မည်သည့်အရာမျှ မဖျက်ခဲ့ပါ။ ထပ်စမ်းပါ၊ ဆက်လက် ရပ်နေပါက သင့်ချိတ်ဆက်မှုနှင့် အရန်မိတ္တူ သိုလှောင်မှုကို စစ်ဆေးပါ။

journal.window.backup.copy.operation.reason.labels.portal.error = ဝန်ဆောင်မှုစာမျက်နှာက သင့်ဂျာနယ် သုံးနိုင်သည့် အဖြေတစ်ခု မပေးခဲ့ပါ။ ခဏအကြာတွင် ထပ်စမ်းပါ။

journal.window.backup.copy.operation.reason.labels.restored.unconfirmed = သင့်ဂျာနယ်ကို ပြန်ယူပြီးဖြစ်သော်လည်း အရန်သိမ်း ဆက်တင်များကို အတည်မပြုနိုင်ပါ။ ကုဒ်ဝှက်ထားသည့် အရန်မိတ္တူ ဖွင့်ထားခြင်း ရှိမရှိ စစ်ဆေးပါ။

journal.window.backup.offload.restore.unreadable.file = သင့်အရန်မိတ္တူမှ ဖတ်မရပါ

journal.window.backup.offload.restore.unreadable.files = { $files_quantity ->
    *[other] ဖိုင် { $files } ဖိုင်ကို သင့်အရန်မိတ္တူမှ ဖတ်မရခဲ့ပါ။
    }

journal.window.backup.offload.restore.unreadable.heading = အားလုံးကို ပြန်မယူနိုင်ခဲ့ပါ

journal.window.backup.offload.restore.unreadable.step = ထပ်စမ်းရန် "ဤရက်စာ ပြန်ယူ" ကို ရွေးပါ။ ထိုသို့ လုပ်သော်လည်း အားလုံး ပြန်မရပါက အကူအညီ ရယူပါ။ အားလုံး ပြန်မရမချင်း သင့်အရန်မိတ္တူကို မူလအတိုင်း ထားပါ: ပိတ်ခြင်း သို့မဟုတ် သိုလှောင်ရာ ပြောင်းခြင်း မပြုပါနှင့်။ ၎င်းတွင် ပြန်မရသေးသည့် အရာများ၏ တစ်ခုတည်းသော မိတ္တူ ရှိနေနိုင်သည်။

journal.window.backup.response.backup.refusal.your.destination.changed.since = သင့်ကို မေးခဲ့ပြီးနောက် အရန်မိတ္တူ သိုလှောင်ရာ ပြောင်းလဲသွားသဖြင့် မည်သည့်အရာမျှ မဖွင့်ခဲ့၊ မသိမ်းခဲ့ပါ။

journal.window.backup.response.destination.result.message.saved.without.being.checked = သိမ်းပြီးသော်လည်း မစစ်ဆေးခဲ့ပါ: အရန်သိမ်း ပရိုဂရမ် မစတင်ခဲ့ပါ

journal.window.backup.response.destination.result.message.your.journal.already.has.a.backup = ထိုနေရာတွင် သင့်ဂျာနယ်၏ အရန်မိတ္တူ ရှိနှင့်ပြီးဖြစ်သည်

journal.window.backup.status.check.unfinished.date.known = အပြီးမသတ်နိုင်ခဲ့ပါ၊ { $recorded_at }

journal.window.backup.status.check.unfinished.date.unknown = အပြီးမသတ်နိုင်ခဲ့ပါ၊ ရက်စွဲ မသိရသေးပါ

journal.window.backup.status.check.unfinished.weekly.date.known = အပြီးမသတ်နိုင်ခဲ့ပါ၊ { $recorded_at }။ သင့်ဂျာနယ်သည် အပတ်စဉ် ပြန်စစ်သည်။

journal.window.backup.status.check.unfinished.weekly.date.unknown = အပြီးမသတ်နိုင်ခဲ့ပါ၊ ရက်စွဲ မသိရသေးပါ။ သင့်ဂျာနယ်သည် အပတ်စဉ် ပြန်စစ်သည်။

journal.window.backup.status.last.attempt.completed.next.due = { $state ->
    [passed] နောက်ဆုံး အရန်သိမ်းမှုသည် { $completed_at } တွင် ပြီးစီးခဲ့သည်။ နောက်တစ်ကြိမ်သည် { $due_at } တွင် ပြုလုပ်ရန် ဖြစ်သော်လည်း မပြီးသေးပါ။
   *[ahead] နောက်ဆုံး အရန်သိမ်းမှုသည် { $completed_at } တွင် ပြီးစီးခဲ့သည်။ နောက်တစ်ကြိမ်သည် { $due_at } တွင် ပြုလုပ်ရန် ဖြစ်သည်။
    }

journal.window.backup.status.no.message = ဤအရာနှင့်အတူ အမှားမက်ဆေ့ချ် မသိမ်းထားခဲ့ပါ။

journal.window.backup.status.schedule.next.due = { $state ->
    [passed] နောက်အရန်သိမ်းမှုသည် { $due_at } တွင် ပြုလုပ်ရန် ဖြစ်သော်လည်း မပြီးသေးပါ။
   *[ahead] နောက်အရန်သိမ်းမှုသည် { $due_at } တွင် ပြုလုပ်ရန် ဖြစ်သည်။
    }

journal.window.backup.status.step.check.cannot.finish = စစ်ဆေးမှုကို အပြီးမသတ်နိုင်သေးပါ။ ယင်းသည် သင့်အရန်မိတ္တူ ပျက်စီးနေသည်ဟု မဆိုလိုသော်လည်း ဤကိစ္စအတွက် အကူအညီ ရယူပါ။

journal.window.backup.status.step.check.computer.online = သင့်ဂျာနယ်၏ ကွန်ပျူတာ အွန်လိုင်းတွင် ရှိမရှိ စစ်ဆေးပါ။ ရှိနေပါက အကူအညီ ရယူပါ။

journal.window.backup.status.step.check.not.explained = သင့်ဂျာနယ်၏ ဗားရှင်းအဟောင်းက ဤစစ်ဆေးမှု မအောင်မြင်သည့် အကြောင်းရင်းကို မသိမ်းခဲ့သဖြင့် သင့်အရန်မိတ္တူ ပျက်စီးနေခြင်း ရှိမရှိ မပြောနိုင်ပါ။ နောက်အပတ် စစ်ဆေးမှု အောင်မြင်ပါက ဤသတိပေးချက် ပျောက်သွားမည်။ ထို့နောက်လည်း ရှိနေသေးပါက အကူအညီ ရယူပါ။

journal.window.backup.status.step.check.storage = သင့်သိုလှောင်မှု သို့မဟုတ် ၎င်း၏ အထောက်အထားများ ပြောင်းလဲသွားပါက အရန်မိတ္တူတွင် "သိုလှောင်ရာ ပြောင်း" ကို ရွေးပါ။ အခြားမည်သည့်ကိစ္စမဆို အကူအညီ ရယူပါ။

journal.window.backup.status.step.find.storage = သင့်ဘတ်ကတ်နှင့် ဖိုင်တွဲ ရှိနေသေးခြင်း ရှိမရှိ စစ်ဆေးပါ။ ရွှေ့သွားပါက အရန်မိတ္တူတွင် "သိုလှောင်ရာ ပြောင်း" ကို ရွေးပါ။ မရှိတော့ပါက အသစ်တစ်ခု မစီစဉ်သတ်မှတ်မီ အကူအညီ ရယူပါ။

journal.window.backup.status.step.get.help = ဤကိစ္စအတွက် အကူအညီ ရယူပါ။

journal.window.backup.status.step.key.is.kept = ဤကီးကို သင့်ဂျာနယ်ကိုယ်တိုင် သိမ်းထားသည်။ ၎င်းသည် သင့်ပြန်ရယူကီး မဟုတ်သဖြင့် သင် စစ်ဆေးရန် သို့မဟုတ် အစားထိုးရန် မလိုပါ။ ဤကိစ္စအတွက် အကူအညီ ရယူပါ။

journal.window.backup.status.step.leave.damaged = စစ်ဆေးမှုက အရန်မိတ္တူတွင် ပျက်စီးမှု တွေ့ရှိခဲ့သည်။ ဤကိစ္စအတွက် အကူအညီ ရယူပြီး ထိုအချိန်အထိ အရန်မိတ္တူကို မူလအတိုင်း ထားပါ: ပိတ်ခြင်း သို့မဟုတ် သိုလှောင်ရာ ပြောင်းခြင်း မပြုပါနှင့်။ သင့်ဂျာနယ်ထဲတွင် ရှိနေသေးသည့် အရာများကို သီးခြားမိတ္တူ သိမ်းရန် ထုတ်ယူပါ။

journal.window.backup.status.step.leave.replaced.storage = ဤစစ်ဆေးမှုသည် ယခင်က သင် သုံးခဲ့သည့် သိုလှောင်မှုကို စစ်ဆေးခြင်း ဖြစ်သည်။ မူရင်းအဟောင်းအချို့ ထိုနေရာတွင်သာ ရှိနေနိုင်သဖြင့် မူလအတိုင်း ထားပြီး ဤကိစ္စအတွက် အကူအညီ ရယူပါ။

journal.window.backup.status.step.link.again = ဤသည် သင့်ဂျာနယ်၏ မိတ္တူအဟောင်း ဖြစ်ပါက ၎င်းကို ရပ်ပါ၊ မချိတ်ဆက်ပါနှင့်။ မဟုတ်ပါက အရန်သိမ်းခြင်း မြင်ကွင်း ဖွင့်၍ "အရန်သိမ်းရန် ပြင်ဆင်" ရွေးပြီး ပြန်ချိတ်ဆက်ပါ။ sol pbc ထံတွင် သင့်အရန်မိတ္တူအဟောင်း မရှိတော့ပါက အသစ်တစ်ခု စတင်မည်။ ချိတ်ဆက်မှု ထပ်မံ ငြင်းပယ်ခံရပါက အကူအညီ ရယူပါ။

journal.window.backup.status.step.moved.computer = သင့်ဂျာနယ်ကို အခြား ကွန်ပျူတာသို့ ရွှေ့ထားပါက ဤနေရာတွင် လုပ်ဆောင်ရန် မလိုပါ။ ဤကွန်ပျူတာမှ အရန်သိမ်းလိုပါက သို့မဟုတ် အခြား မိတ္တူတစ်ခု ရှိသည်ကို မသိပါက အရန်သိမ်းမှုကို ထပ်မံ မစီစဉ်သတ်မှတ်မီ အကူအညီ ရယူပါ။

journal.window.backup.status.step.reload = ထပ်စမ်းရန် ဤစာမျက်နှာကို ပြန်ဖွင့်ပါ။ ဤအခြေအနေ ဆက်ရှိနေပါက အကူအညီ ရယူပါ။

journal.window.backup.status.step.restart.computer = သင့်ဂျာနယ်၏ ကွန်ပျူတာကို ပြန်စတင်ပါ။ ဤအခြေအနေ ဆက်ရှိနေပါက အကူအညီ ရယူပါ။

journal.window.backup.status.step.stay.online = အရန်သိမ်းမှု တစ်ကြိမ် ပြီးသည်အထိ သင့်ဂျာနယ်ကို အွန်လိုင်းတွင် ဆက်ထားပါ။ အချိန်ကုန်နေဆဲဖြစ်ပါက အကူအညီ ရယူပါ။

journal.window.backup.status.step.try.by.hand = ထပ်စမ်းရန် အရန်မိတ္တူတွင် "ယခု အရန်သိမ်း" ကို ရွေးပါ။ ဤသို့ ထပ်မံ ဖြစ်ပွားပါက အကူအညီ ရယူပါ။

journal.window.backup.status.step.turn.on.in.portal = ထိုနေရာတွင် ဖွင့်လိုက်ပါက အရန်သိမ်းမှုသည် အလိုအလျောက် ပြန်စတင်မည်။ ကုဒ်ဝှက်ထားသည့် အရန်မိတ္တူ ရပ်သွားပြီး ရက် 30 အကြာတွင် sol pbc သည် ၎င်းထံရှိ အရန်မိတ္တူကို ဖျက်သည်။

journal.window.backup.status.step.turn.on.in.portal.then.try = ထိုနေရာတွင် ဖွင့်ပြီးနောက် အရန်မိတ္တူတွင် "ယခု အရန်သိမ်း" ကို ရွေးပါ။ ကုဒ်ဝှက်ထားသည့် အရန်မိတ္တူ ရပ်သွားပြီး ရက် 30 အကြာတွင် sol pbc သည် ၎င်းထံရှိ အရန်မိတ္တူကို ဖျက်သည်။

journal.window.backup.status.step.wait = သင့်ဂျာနယ်သည် အလိုအလျောက် ထပ်စမ်းမည်။ ဤအခြေအနေ ဆက်ရှိနေပါက အကူအညီ ရယူပါ။

journal.window.backup.teardown.question.again = သင့်ဂျာနယ် တွေ့ရှိသည့်အရာသည် သင် အတည်ပြုခဲ့သည့်အရာနှင့် မကိုက်ညီသဖြင့် ဤအချက်ကို ပြန်စစ်ပါ။ သင့်အရန်မိတ္တူထဲရှိ အချို့အရာများသည် အခြားမည်သည့်နေရာတွင်မျှ မရှိခြင်း ဖြစ်နိုင်သည်။ ဤတစ်ကြိမ်တွင် မည်သည့်အရာမျှ မဖျက်ခဲ့ပါ။

journal.window.backup.teardown.question.copies = { $files_quantity ->
    *[other] မီဒီယာ ရွှေ့သိမ်းမှုက မူရင်းအဟောင်း { $files } ဖိုင် ({ $details }) ကို သင့်အရန်မိတ္တူသို့ ကူးယူခဲ့ပြီး သင့်ဂျာနယ်တွင် ဆက်ရှိနေသည့် အသံဖိုင်များနှင့် ကိုက်ညီမှု မတွေ့နိုင်ပါ။
    }

journal.window.backup.teardown.question.details.day = { $size }၊ { $date } တွင် အပ်လုဒ်လုပ်ထားသည်

journal.window.backup.teardown.question.details.range = { $size }၊ { $first } မှ { $last } အထိ အပ်လုဒ်လုပ်ထားသည်

journal.window.backup.teardown.question.details.undated = { $size }၊ အပ်လုဒ်လုပ်သည့် ရက်စွဲ မသိရသေးပါ

journal.window.backup.teardown.question.keep = သင့်အရန်မိတ္တူကို ဖျက်လိုက်လျှင် ဤအရာအားလုံးကိုပါ ဖျက်မည်။ သင့်ဂျာနယ်သည် ၎င်းကို အရန်မိတ္တူမှ ပြန်မယူနိုင်သဖြင့် အားလုံးကို ဦးစွာ ပြန်ယူခြင်းကလည်း ကယ်တင်နိုင်မည် မဟုတ်ပါ။ ဆက်သိမ်းထားရန် အရန်မိတ္တူကို ဆက်ထားပါ။ မည်သည့်အရာမျှ မဖျက်ဘဲ အရန်သိမ်းမှု အသစ်များကို ရပ်ရန် ယင်းအစား အရန်သိမ်းခြင်း ခေတ္တရပ်ပါ။

journal.window.backup.teardown.question.lead = သင့်အရန်မိတ္တူထဲရှိ အချို့အရာများသည် အခြားမည်သည့်နေရာတွင်မျှ မရှိခြင်း ဖြစ်နိုင်သဖြင့် သင့်ကို မေးရန် သင့်ဂျာနယ်က ရပ်တန့်ထားသည်။ ဤတစ်ကြိမ်တွင် မည်သည့်အရာမျှ မဖျက်ခဲ့ပါ။

journal.window.backup.teardown.question.others = { $backups_quantity ->
    *[other] သင့်အရန်မိတ္တူ သိုလှောင်မှုတွင် သင့်ဂျာနယ် မသိသည့် အရန်မိတ္တူ { $backups } ခု ({ $details }) လည်း ရှိနေသည်။
    }

journal.window.backup.teardown.question.size.unknown = အရွယ်အစား မသိရသေးပါ

journal.window.backup.teardown.question.unlooked = သင့်ဂျာနယ်သည် အရန်မိတ္တူ တစ်ခုလုံးကို မကြည့်ရှုနိုင်ခဲ့သဖြင့် ၎င်းမသိသည့် အရာများ ထိုနေရာတွင် ရှိနေနိုင်သည်။

journal.window.export.offload.unconfirmed.body = ရွှေ့သိမ်းထားသည့် အသံနှင့် မျက်နှာပြင် ဖိုင် { $size } သည် ဤဂျာနယ်တွင် မရှိဘဲ ဤ ZIP ဖိုင်တွင် ပါဝင်မည် မဟုတ်ပါ။ သင့်အရန်မိတ္တူက ယင်းတို့ကို ပြန်ယူနိုင်ကြောင်း သင့်ဂျာနယ်သည် အတည်မပြုနိုင်ပါ။ ဤဂျာနယ်ကို အသုံးမရပ်မီ အရန်မိတ္တူကို ဖွင့်ပြီး ယင်းတို့ကို ပြန်ယူစမ်းပါ။

journal.window.export.offload.unconfirmed.title = အသံနှင့် မျက်နှာပြင် ဖိုင်အဟောင်း { $days } စာကို ပြန်ယူနိုင်ကြောင်း အတည်မပြုနိုင်ပါ

journal.window.export.ready.meta.dated = { $mode } · { $size } · { $day } { $time } တွင် ပြင်ဆင်ခဲ့သည်

journal.window.export.sized.counting.again = { $measured_at } တွင် ရေတွက်ခဲ့သည် · { $days } · { $files }။ ယခု ထပ်မံ ရေတွက်နေသည်။

journal.window.export.sized.on.date = { $measured_at } တွင် ရေတွက်ခဲ့သည် · { $days } · { $files }

journal.window.import.removal.receipt.erase.when.many = { $when ->
    [today] ပြန်လည်ရယူခြင်း မပြုပါက ယင်းတို့ကို ယနေ့ အပြီးဖျက်မည်။
    [tomorrow] ပြန်လည်ရယူခြင်း မပြုပါက ယင်းတို့ကို မနက်ဖြန် အပြီးဖျက်မည်။
   *[date] ပြန်လည်ရယူခြင်း မပြုပါက ယင်းတို့ကို { $erase_day } တွင် အပြီးဖျက်မည်။
    }

journal.window.import.removal.receipt.erase.when.one = { $when ->
    [today] ပြန်လည်ရယူခြင်း မပြုပါက ယနေ့ အပြီးဖျက်မည်။
    [tomorrow] ပြန်လည်ရယူခြင်း မပြုပါက မနက်ဖြန် အပြီးဖျက်မည်။
   *[date] ပြန်လည်ရယူခြင်း မပြုပါက { $erase_day } တွင် အပြီးဖျက်မည်။
    }

journal.window.backup.copy.destination.edit.refusals.access = သင့်သိုလှောင်ရာက ဝင်ရောက်အသုံးပြုခွင့်ကို ငြင်းပယ်သဖြင့် ဘာမှ မသိမ်းခဲ့ပါ။ ဘတ်ကတ်အမည်ကို စစ်ပါ။ ဤအထောက်အထားများဖြင့် ထိုနေရာတွင် ဖတ်၊ ရေး၊ ဖျက်နိုင်ကြောင်းလည်း စစ်ပါ။

journal.window.backup.copy.destination.edit.refusals.backup.key.refused = သင့်သိုလှောင်ရာက ဤအထောက်အထားများကို လက်ခံခဲ့သော်လည်း သင့်ဂျာနယ်၏ ကိုယ်ပိုင်ကီးက ထိုနေရာရှိ အရန်မိတ္တူကို ဖွင့်၍ မရသဖြင့် ဘာမှ မသိမ်းခဲ့ပါ။ ဤကိစ္စအတွက် အကူအညီ ရယူပါ။

journal.window.backup.copy.destination.reason.labels.access = သင့်သိုလှောင်ရာက ဝင်ရောက်အသုံးပြုခွင့်ကို ငြင်းပယ်သည်။ ဘတ်ကတ်အမည်ကို စစ်ပါ။ ဤအထောက်အထားများဖြင့် ထိုနေရာတွင် ဖတ်၊ ရေး၊ ဖျက်နိုင်ကြောင်းလည်း စစ်ပါ။

journal.window.backup.copy.destination.reason.labels.credentials.refused = သိုလှောင်ရာက အထောက်အထားများကို လက်မခံပါ။ ၎င်းတို့ကို စစ်ပြီး ထပ်စမ်းပါ။

journal.window.backup.copy.management.rotate.failed.changing = ပြန်ရယူကီးအသစ်သို့ ပြောင်းလဲခြင်း မပြီးမြောက်ခဲ့ပါ။ "ပြန်ရယူကီး ကြည့်" ကို ရွေး၍ ကီးအသစ်ကို သိမ်းပြီး ကီးအဟောင်းကိုလည်း ဆက်သိမ်းထားပါ။ ထိုကီးအသစ်ဖြင့်ပင် အပြီးသတ်ရန် ကီးကို ထပ်မံ အစားထိုးပါ။ မပြေလည်ပါက အကူအညီ ရယူပါ။

journal.window.backup.copy.management.rotate.failed.replaced = "ပြန်ရယူကီး ကြည့်" ကို ရွေးပြီး ပြသသည့် ကီးကို သိမ်းပါ။ ယင်းသည် ယခု သင့်ပြန်ရယူကီးဖြစ်ပြီး ယင်းဖြင့် အရန်သိမ်းခြင်း ပြီးပါက ပြန်ယူနိုင်သည်။

journal.window.backup.copy.management.rotate.failed.unchanged = သင့်ပြန်ရယူကီးကို အစားမထိုးခဲ့ပါ။ သိမ်းထားပြီးသား ကီးကို ဆက်သိမ်းထားပါ။

journal.window.backup.copy.management.status.labels.last.prune.failed = မပြီးမြောက်ခဲ့ပါ

journal.window.backup.copy.offload.restore.reason.labels.destination.admission.failed = သင့်ဂျာနယ်သည် သင့်အရန်မိတ္တူကို ဖွင့်၍ မရခဲ့ပါ။

journal.window.backup.copy.offload.restore.reason.labels.hosted.entitlement.inactive = ဝန်ဆောင်မှုစာမျက်နှာတွင် ကုဒ်ဝှက်ထားသည့် အရန်မိတ္တူကို ဖွင့်မထားသဖြင့် မီဒီယာ ပြန်ယူမှု ရပ်သွားသည်။

journal.window.backup.copy.offload.restore.reason.labels.segment.identity = ဖိုင်အချို့ကို သင့်ဂျာနယ်ရှိ အသံနှင့် မျက်နှာပြင် ဖိုင်တစ်ခုခုနှင့် ကိုက်ညီအောင် တွဲ၍ မရသဖြင့် ထိုဖိုင်များကို ပြန်မယူခဲ့ပါ။

journal.window.backup.copy.operation.reason.labels.backup.setup.changed = ပြန်ရယူကီးအသစ်သို့ ပြောင်းလဲခြင်း မပြီးမီ သင့်အရန်မိတ္တူ၏ စီစဉ်သတ်မှတ်မှု ပြောင်းသွားသဖြင့် ကီးကို ထပ်မံ အစားထိုးခြင်းဖြင့် ပြီးမြောက်နိုင်မည် မဟုတ်ပါ။ "ပြန်ရယူကီး ကြည့်" ကို ရွေး၍ ကီးအသစ်ကို သိမ်းပြီး ကီးအဟောင်းကိုလည်း ဆက်သိမ်းထားပါ။ ထို့နောက် အကူအညီ ရယူပါ။

journal.window.backup.copy.operation.reason.labels.destination.changed = လုပ်ဆောင်နေစဉ် သင့်အရန်မိတ္တူ၏ ဆက်တင်များ ပြောင်းသွားသဖြင့် ရပ်သွားသည်။ ထပ်စမ်းပါ။

journal.window.backup.copy.operation.reason.labels.journal.busy = သင့်ဂျာနယ်အပေါ် အခြားပြောင်းလဲမှုတစ်ခု လုပ်ဆောင်နေဆဲဖြစ်သည်။ ခဏအကြာတွင် ထပ်စမ်းပါ။

journal.window.backup.copy.operation.reason.labels.pds.recovery.bound = သင့်ဂျာနယ်၏ ကိုယ်ပိုင် ဒေတာဆာဗာသည် ဤပြန်ရယူကီးအပေါ် မှီခိုနေသဖြင့် ပြန်ရယူကီးကို အစားထိုး၍ မရပါ။

journal.window.backup.copy.operation.reason.labels.recovery.key.refused = သင့်ဂျာနယ်တွင် ရှိသည့် ပြန်ရယူကီးက ဤအရန်မိတ္တူကို မဖွင့်နိုင်သဖြင့် ဤနေရာတွင် ကီးကို အစားထိုး၍ မရပါ။ ဤကိစ္စအတွက် အကူအညီ ရယူပါ။

journal.window.backup.copy.operation.reason.labels.teardown.unknown = ပိတ်ခြင်း မည်မျှအထိ ရောက်သွားကြောင်း သင့်ဂျာနယ် မသိနိုင်သဖြင့် သင့်အရန်မိတ္တူ၏ အချို့ သို့မဟုတ် အားလုံး ဖျက်ပြီးဖြစ်နိုင်သည်။ သင့်ဂျာနယ်ကို ပြန်စတင်ပြီး "အရန်သိမ်းခြင်း" မြင်ကွင်းကို ပြန်ဖွင့်ပါ။ အရန်သိမ်းခြင်း ဖွင့်ထားဆဲဖြစ်ပါက အပြီးသတ်ရန် ထပ်စမ်းပါ။

journal.window.backup.offload.restore.step.again = သင့်အရန်မိတ္တူမှ ဘာမှ မဖယ်ရှားခဲ့ပါ။ ထပ်စမ်းပါ။ ထပ်မံ ဖြစ်ပွားပါက အကူအညီ ရယူပါ။

journal.window.backup.offload.restore.step.conflict = သင့်ဂျာနယ်ထဲရှိ ဖိုင်သည် သင်လိုချင်သည့် ဖိုင် မဟုတ်ပါက အကူအညီ ရယူပါ။ ထိုအချိန်အထိ သင့်အရန်မိတ္တူကို မူလအတိုင်း ထားပါ။

journal.window.backup.offload.restore.step.keep = ဤကိစ္စအတွက် အကူအညီ ရယူပါ။ ထိုအချိန်အထိ သင့်အရန်မိတ္တူကို မူလအတိုင်း ထားပါ: ပိတ်ခြင်း သို့မဟုတ် သိုလှောင်ရာ ပြောင်းခြင်း မပြုပါနှင့်။ ၎င်းတွင် ပြန်မရခဲ့သည့် အရာများ၏ တစ်ခုတည်းသော မိတ္တူ ရှိနေနိုင်သည်။

journal.window.backup.offload.restore.step.online = သင့်အရန်မိတ္တူမှ ဘာမှ မဖယ်ရှားခဲ့ပါ။ သင့်ဂျာနယ်၏ ကွန်ပျူတာ အွန်လိုင်းရှိမရှိ စစ်ပြီး ထပ်စမ်းပါ။ ထပ်မံ ဖြစ်ပွားပါက အကူအညီ ရယူပါ။

journal.window.backup.offload.restore.step.portal = ထိုနေရာတွင် ပြန်ဖွင့်ပြီး ထပ်စမ်းပါ။ ကုဒ်ဝှက်ထားသည့် အရန်မိတ္တူ ရပ်ပြီး ရက် 30 အကြာတွင် sol pbc သည် ၎င်းသိမ်းထားသည့် အရန်မိတ္တူကို ဖျက်မည်။

journal.window.backup.offload.restore.step.restart = သင့်အရန်မိတ္တူမှ ဘာမှ မဖယ်ရှားခဲ့ပါ။ သင့်ဂျာနယ်ကို ပြန်စတင်ပြီး ထပ်စမ်းပါ။ ထပ်မံ ဖြစ်ပွားပါက အကူအညီ ရယူပါ။

journal.window.backup.offload.restore.step.space = သင့်အရန်မိတ္တူမှ ဘာမှ မဖယ်ရှားခဲ့ပါ။ သင့်ဂျာနယ်၏ ကွန်ပျူတာတွင် နေရာလွတ် အနည်းငယ် ရအောင် လုပ်ပြီး ထပ်စမ်းပါ။ ထပ်မံ ဖြစ်ပွားပါက အကူအညီ ရယူပါ။

journal.window.backup.offload.stopped.step.daily = သင့်အရန်မိတ္တူထဲရှိ မိတ္တူကို စစ်ဆေးမပြီးမချင်း မူရင်းဖိုင်ကို ဖယ်ရှားမည် မဟုတ်ပါ။ နေ့တိုင်း ထပ်စမ်းမည်။ ဆက်ဖြစ်နေပါက အကူအညီ ရယူပါ။

journal.window.backup.offload.stopped.step.once = သင့်အရန်မိတ္တူထဲရှိ မိတ္တူကို စစ်ဆေးမပြီးမချင်း မူရင်းဖိုင်ကို ဖယ်ရှားမည် မဟုတ်ပါ။ ထပ်မံ ဖြစ်ပွားပါက အကူအညီ ရယူပါ။

journal.window.backup.response.destination.result.message.the.destination.refused.access = သိုလှောင်ရာက ဝင်ရောက်အသုံးပြုခွင့် ငြင်းပယ်သည်

journal.window.backup.restored.aside = { $files_quantity ->
   *[other] သင့်ဂျာနယ်ကို ပြန်ယူချိန်တွင် အသံနှင့် မျက်နှာပြင် ဖိုင်တစ်ခုခုနှင့် ကိုက်ညီအောင် တွဲ၍ မရသည့် ဖိုင် { $files } ဖိုင်ကို ဘေးဖယ်ထားသည်။ ၎င်းတို့သည် ပြန်လိုချင်သည့် အသံနှင့် မျက်နှာပြင် ဖိုင်များ သို့မဟုတ် နောက်ပိုင်းတွင် အပြီးဖျက်ခဲ့ပြီးသား အရာတစ်ခု၏ မိတ္တူများ ဖြစ်နိုင်သည်။
}

journal.window.backup.restored.aside.step = { $files_quantity ->
   *[other] ပြန်ထည့်ရန် သို့မဟုတ် ဖယ်ရှားရန် အကူအညီ ရယူပါ။
}

journal.window.backup.restored.aside.stored = { $files_quantity ->
   *[other] သင့်အရန်မိတ္တူ၏ သိုလှောင်ရာတွင်လည်း ၎င်းတို့ ရှိနေနိုင်ဆဲ ဖြစ်သည်။
}

journal.window.backup.restored.hide = ဤအရာကို ဖျောက်

journal.window.backup.restored.untold = { $files_quantity ->
   *[other] သင့်ဂျာနယ်ကို ပြန်ယူချိန်တွင် ဖိုင် { $files } ဖိုင် ပြန်မပါလာဘဲ ရည်ရွယ်ချက်ရှိရှိ ဖယ်ရှားထားခြင်း ဟုတ်မဟုတ်ကို သင့်ဂျာနယ် မသိနိုင်ပါ။ ၎င်းတို့ကို ရှာဖွေရန် အကူအညီ ရယူပြီး ရှာဖွေပြီးသည်အထိ သင့်အရန်မိတ္တူ၏ သိုလှောင်ရာကို ဆက်သိမ်းထားပါ: ထိုနေရာတွင် ရှိနေနိုင်ဆဲ ဖြစ်သည်။
}

journal.window.backup.restored.untold.unknown = သင့်ဂျာနယ်ကို ပြန်ယူချိန်တွင် ပျောက်နေသည့် ဖိုင်များ ရှိမရှိ စစ်ဆေးမရခဲ့ပါ။ ရှိနိုင်သည့် ဖိုင်များကို ရှာဖွေရန် အကူအညီ ရယူပြီး ရှာဖွေပြီးသည်အထိ သင့်အရန်မိတ္တူ၏ သိုလှောင်ရာကို ဆက်သိမ်းထားပါ: ထိုနေရာတွင် ရှိနေနိုင်ဆဲ ဖြစ်သည်။

journal.window.export.err.busy.body = အခြားမိတ္တူတစ်ခုကို ပြင်ဆင်နေ သို့မဟုတ် ဒေါင်းလုဒ်လုပ်နေဆဲဖြစ်သည်။ ၎င်းပြီးဆုံးမှ ထပ်စမ်းပါ။

journal.window.export.err.busy.title = အခြားမိတ္တူတစ်ခု လုပ်ဆောင်နေသည်

journal.window.export.err.download.body = ပြင်ဆင်ထားသည့် ZIP ဖိုင် ပျောက်နေ သို့မဟုတ် ဖတ်၍ မရပါ။ မိတ္တူအသစ်တစ်ခု ပြင်ဆင်ပါ။ ထပ်မံ ဖြစ်ပွားပါက အကူအညီ ရယူပါ။

journal.window.export.err.download.title = ဤမိတ္တူကို ဒေါင်းလုဒ်လုပ်မရခဲ့ပါ

journal.window.import.consent.removal.never.started.many = ၎င်းတို့ မည်သည့်အခါမျှ မစတင်ခဲ့သဖြင့် သင့်ဂျာနယ်ထဲသို့ ဘာမှ မထည့်သွင်းခဲ့ပါ။

journal.window.import.consent.removal.never.started.one = ၎င်း မည်သည့်အခါမျှ မစတင်ခဲ့သဖြင့် သင့်ဂျာနယ်ထဲသို့ ဘာမှ မထည့်သွင်းခဲ့ပါ။

journal.window.import.consent.removal.never.started.own.erase = ဤလုပ်ဆောင်ချက်က ထည့်သွင်းမှုတစ်ခုစီ သိမ်းထားသည့် မူရင်းဖိုင်နှင့် သင့်ထည့်သွင်းမှု ယခင်မှတ်တမ်းထဲရှိ ၎င်း၏ အတန်းကို အပြီးဖျက်မည်။

journal.window.import.consent.removal.never.started.own.move = ဤလုပ်ဆောင်ချက်က ထည့်သွင်းမှုတစ်ခုစီ သိမ်းထားသည့် မူရင်းဖိုင်နှင့် သင့်ထည့်သွင်းမှု ယခင်မှတ်တမ်းထဲရှိ ၎င်း၏ အတန်းကို ရွှေ့မည်။

journal.window.import.detail.audio.gap.part = အသံဖိုင်၏ { $start } မှ { $end } အထိ

journal.window.import.detail.audio.gap.recording = { $recorded } မှ အသံဖိုင်၏ { $start } မှ { $end } အထိ

journal.window.import.detail.audio.gap.said = { $quantity ->
   *[other] အသံဖိုင် { $count } ဖိုင်၏ အစိတ်အပိုင်းအချို့ကို ဖတ်၍ မရခဲ့သဖြင့် သင့်ဂျာနယ်ထဲတွင် မပါပါ။ တစ်ခုစီ၏ ကျန်အပိုင်းများ ပါဝင်သည်။
}

journal.window.import.detail.audio.gap.step.app = မူရင်းဖိုင် { $app } တွင် ရှိနေသေးပါက ပျောက်နေသည့် အပိုင်းကို စစ်ဆေးရန် ထိုနေရာတွင် ဖွင့်နားထောင်ပါ။ သင့်ဂျာနယ်က ထပ်စမ်းမည် မဟုတ်ပါ။

journal.window.import.detail.audio.gap.step.file = မူရင်းဖိုင် ရှိနေသေးပါက ပျောက်နေသည့် အပိုင်းကို စစ်ဆေးရန် ဖွင့်နားထောင်ပါ။ သင့်ဂျာနယ်က ထပ်စမ်းမည် မဟုတ်ပါ။

journal.window.import.detail.details.label = အသေးစိတ်

journal.window.import.history.count.imports = { $import_quantity ->
   *[other] ထည့်သွင်းမှု { $imports } ခု
}

journal.window.import.import.delete.copy.waits.erase = အခြားထည့်သွင်းမှု သို့မဟုတ် ဖျက်မှုတစ်ခု လုပ်ဆောင်နေဆဲဖြစ်သဖြင့် ဤအရာကို အပြီးမဖျက်ခဲ့ပါ။ ၎င်းပြီးဆုံးမှ ထပ်စမ်းပါ။

journal.window.import.import.delete.copy.waits.move = အခြားထည့်သွင်းမှု သို့မဟုတ် ဖျက်မှုတစ်ခု လုပ်ဆောင်နေဆဲဖြစ်သဖြင့် ဤအရာကို မရွှေ့ခဲ့ပါ။ ၎င်းပြီးဆုံးမှ ထပ်စမ်းပါ။

journal.window.import.removal.date.added = { $day } တွင် ထည့်ထားသည်

journal.window.import.import.delete.copy.originals.go.many = အမှိုက်ပုံးထဲတွင် ရှိနေသည့် ၎င်းတို့၏ အပိုင်းများမှ မူရင်း မီဒီယာဖိုင်များကိုပါ တစ်ပါတည်း အပြီးဖျက်မည်။

journal.window.import.import.delete.copy.originals.go.one = အမှိုက်ပုံးထဲတွင် ရှိနေသည့် ၎င်း၏ အပိုင်းများမှ မူရင်း မီဒီယာဖိုင်များကိုပါ တစ်ပါတည်း အပြီးဖျက်မည်။

journal.window.import.import.delete.copy.originals.stay.many = ၎င်းတို့၏ အပိုင်းများမှ ပျက်စီးနေသည့် မူရင်းဖိုင်များသည် အပြီးဖျက်မည့် ရက်စွဲအထိ အမှိုက်ပုံးထဲတွင် ဆက်ရှိမည်။ ထည့်သွင်းမှုများကို အပြီးဖျက်ပြီးပါက ထိုမူရင်းဖိုင်များကို ပြန်လည်ရယူမရပါ။

journal.window.import.import.delete.copy.originals.stay.one = ၎င်း၏ အပိုင်းများမှ ပျက်စီးနေသည့် မူရင်းဖိုင်များသည် အပြီးဖျက်မည့် ရက်စွဲအထိ အမှိုက်ပုံးထဲတွင် ဆက်ရှိမည်။ ထည့်သွင်းမှုကို အပြီးဖျက်ပြီးပါက ၎င်းတို့ကို ပြန်လည်ရယူမရပါ။

journal.window.import.import.delete.copy.shared.note =
    { $day }၊ { $time } ထည့်သွင်းချက်၏ သိမ်းထားသည့် အချက်အလက် ပျက်စီးနေသဖြင့် ဤအရာ ဆက်ရှိနေသည်။ အခြားထည့်သွင်းမှုနှင့် မျှသုံးထားသည့် ထိုထည့်သွင်းချက်သည် ကျန်ရှိသည့် တစ်ခုတည်းသော မိတ္တူ ဖြစ်နိုင်သည်။ အမှတ်တရများ မြင်ကွင်းတွင် ထိုထည့်သွင်းချက်ကို ဖျက်ပြီးမှ ထပ်စမ်းပါ။

journal.window.import.leave.file.question = ရွေးထားသည့် ဖိုင်ကို မထည့်သွင်းရသေးပါ။ ယခု ထွက်သွားပါက ထပ်ရွေးရန် လိုအပ်မည်။ ထွက်မည်လား။

journal.window.backup.offload.storage.elsewhere = သင့်ဂျာနယ်သည် { $dates } မှ အသံနှင့် မျက်နှာပြင် ဖိုင်အချို့ကို ယခင်သိုလှောင်ရာသို့ အရန်သိမ်းထားသည်။ ထိုသိုလှောင်ရာကို ဆက်သိမ်းထားပါ။ ယင်းသို့ ပြန်ပြောင်းနိုင်ပါက ထိုနေရာတွင် ထိုအသံနှင့် မျက်နှာပြင် ဖိုင်များကို ပြန်ယူကြည့်နိုင်သည်။

journal.window.backup.offload.storage.restore = သင့်ဂျာနယ်သည် ယခု သုံးနေသည့် အရန်မိတ္တူထဲရှိ အသံနှင့် မျက်နှာပြင် ဖိုင်များကို ပြန်ယူရန် ကြိုးစားမည်။

journal.window.backup.offload.storage.skipped = သင့်ဂျာနယ်က ယခင်သိုလှောင်ရာသို့ အရန်သိမ်းထားသည့် အသံနှင့် မျက်နှာပြင် ဖိုင်အချို့ ပြန်မရပါ။

journal.window.backup.offload.storage.unknown = သင့်ဂျာနယ်သည် { $dates } မှ အသံနှင့် မျက်နှာပြင် ဖိုင်အချို့ မည်သည့် အရန်မိတ္တူတွင် ရှိသည်ကို မသိနိုင်ပါ။ မသိရမချင်း ယခင် အရန်သိမ်း သိုလှောင်ရာများကို ဆက်သိမ်းထားပါ။

journal.window.backup.offload.storage.elsewhere.days = { $days_quantity ->
   *[other] သင့်ဂျာနယ်သည် မတူညီသည့် ရက် { $days } ရက်မှ အသံနှင့် မျက်နှာပြင် ဖိုင်အချို့ကို ယခင်သိုလှောင်ရာသို့ အရန်သိမ်းထားသည်။ ထိုသိုလှောင်ရာကို ဆက်သိမ်းထားပါ။ ယင်းသို့ ပြန်ပြောင်းနိုင်ပါက ထိုနေရာတွင် ထိုအသံနှင့် မျက်နှာပြင် ဖိုင်များကို ပြန်ယူကြည့်နိုင်သည်။
}

journal.window.backup.offload.storage.unknown.days = { $days_quantity ->
   *[other] သင့်ဂျာနယ်သည် မတူညီသည့် ရက် { $days } ရက်မှ အသံနှင့် မျက်နှာပြင် ဖိုင်အချို့ မည်သည့် အရန်မိတ္တူတွင် ရှိသည်ကို မသိနိုင်ပါ။ မသိရမချင်း ယခင် အရန်သိမ်း သိုလှောင်ရာများကို ဆက်သိမ်းထားပါ။
}

journal.window.import.ox.detail.document.choice = ဤဖိုင်သည် သင့်ဂျာနယ် သိသည့် ထုတ်ယူဖိုင် မဟုတ်ပါ။ ဖတ်ရန်နှင့် ရှာရန်အတွက် စာရွက်စာတမ်းအဖြစ် ထည့်သွင်းနိုင်သေးသည်။

journal.window.backup.linked.chronicle = chronicle သည် လင့်ခ်ချိတ်ထားသည့် ဖိုင်တွဲ ဖြစ်သဖြင့် အရန်သိမ်းခြင်း ရပ်သွားသည်။ အရန်သိမ်းခြင်းတွင် ယင်း၏ အကြောင်းအရာများကို ထည့်သွင်းမရပါ။

journal.window.backup.linked.folders = နောက်ဆုံး အရန်သိမ်းခြင်းက ဤဖိုင်တွဲများ၏ လင့်ခ်များကို သိမ်းခဲ့သော်လည်း ယင်းတို့၏ အကြောင်းအရာများကို ချန်ထားခဲ့သည်: { $folders }

journal.window.import.detail.merge.choices.hidden = စုစည်းဖိုင်တွင် ဖျောက်ထားသည့် နေရာများ သို့မဟုတ် အမည်များကို ဤနေရာတွင်လည်း ဖျောက်ထားသည်။

journal.window.backup.copy.action.labels.confirm.key = ကီး အတည်ပြု

journal.window.backup.copy.management.rotate.confirm.leak = သင့်အရန်မိတ္တူကို ဖွင့်ကြည့်ပြီးသူ သို့မဟုတ် ကူးယူပြီးသူသည် ၎င်းတို့ကူးယူထားသည့် အရာများကို ဆက်လက်ဖတ်ရှုနိုင်သည်။ ယင်းကို သိမ်းထားသည့် နေရာသို့လည်း ဝင်ရောက်နိုင်ပါက ကျန်ရှိသည့် အကြောင်းအရာနှင့် အရန်မိတ္တူအသစ်တိုင်းကို ဖတ်ရှုနိုင်ပြီး အားလုံးကို ဖျက်နိုင်ဖွယ် ရှိသည်။

journal.window.backup.copy.management.rotate.confirm.leak.hosted = သင်အဖြစ် ဝန်ဆောင်မှုစာမျက်နှာသို့ လက်မှတ်ထိုးဝင်နိုင်သူ မည်သူမဆို သင့်အရန်မိတ္တူ သိမ်းထားရာနေရာသို့ ရောက်ရှိနိုင်သည်။ အခြားတစ်ဦး ဝင်ရောက်နိုင်ပါက ကီးကို အစားမထိုးမီ ထိုနေရာတွင် ၎င်း၏ ဝင်ရောက်ခွင့်ကို ပိတ်ပါ။ လက်မှတ်ထိုးဝင်ရန် ကုဒ်များသည် သင့်အီးမေးလ်သို့ ရောက်ရှိသဖြင့် သင့်အီးမေးလ်ကို သင်တစ်ဦးတည်းသာ ဖွင့်နိုင်ကြောင်း သေချာစေပါ။ ထို့နောက် ဝန်ဆောင်မှုစာမျက်နှာတွင် သင့်ကိုယ်ပိုင်မဟုတ်သည့် အီးမေးလ်လိပ်စာ သို့မဟုတ် ပတ်စ်ကီး မှန်သမျှကို ဖယ်ရှားပြီး အခြားစက်တိုင်းကို စနစ်မှ ထွက်စေပါ။ တစ်ခုခုကို ဖယ်ရှားမရပါက မည်သို့ပင်ဖြစ်စေ ကီးကို အစားထိုးပြီး အကူအညီ ရယူပါ။ ဤအဆင့်များမတိုင်မီ အစားထိုးပြီးဖြစ်သော်လည်း ယခု ကီးကို အစားထိုးပါ။ သင့်အရန်မိတ္တူကို ဖွင့်ကြည့်ပြီးသူသည် နောက်ထပ် 3 ရက်အထိ သိမ်းထားရာနေရာသို့ ဆက်လက်ဝင်ရောက်နိုင်ဖွယ်ရှိပြီး နောက်တစ်ကြိမ် အရန်မိတ္တူတွင် သင့်ကီးအသစ်ကို တွေ့နိုင်သည်။ တစ်စုံတစ်ဦး ဖွင့်ကြည့်ခဲ့နိုင်ဖွယ် ရှိပါက 3 ရက်အကြာတွင် ကီးကို နောက်တစ်ကြိမ် ထပ်မံအစားထိုးပါ။

journal.window.backup.copy.management.rotate.confirm.leak.own = ၎င်းတို့ကို သင့်သိုလှောင်မှုသို့ မဝင်ရောက်နိုင်စေရန် ဦးစွာ ကီးအစားထိုးခြင်းကို အပြီးသတ်ပြီး ကီးအသစ်ကို သိမ်းပါ။ ထို့နောက် သင့်သိုလှောင်မှု ဝန်ဆောင်မှုပေးသူထံတွင် အထောက်အထားအသစ်များ ဖန်တီးပြီး "သိုလှောင်ရာ ပြောင်း" ဖြင့် ဤနေရာတွင် ထည့်သွင်းကာ အဟောင်းများကို ထိုနေရာ၌ ချက်ချင်း ဖျက်ပါ။

journal.window.backup.copy.management.rotate.confirm.leak.title = အခြားတစ်ဦးထံတွင် သင့်ကီးအဟောင်း ရှိနိုင်ပါက အစားထိုးရုံဖြင့် မလုံလောက်နိုင်ပါ

journal.window.backup.copy.management.rotate.confirm.leak.wait = ဤအရာကို ဦးစွာ အပြီးသတ်ပါ။ ပြီးဆုံးပါက တစ်စုံတစ်ဦးကို သင့်သိုလှောင်မှုသို့ မဝင်ရောက်နိုင်စေရန် မည်သို့လုပ်ဆောင်ရမည်ကို ဤနေရာတွင် ဖတ်ရှုနိုင်သည်။

journal.window.backup.copy.management.rotate.failed.left = သင့်အရန်မိတ္တူ၏ စီစဉ်သတ်မှတ်မှု ပြောင်းလဲသွားခြင်း သို့မဟုတ် စစ်ဆေးမရခြင်းတို့ကြောင့် ပြန်ရယူကီးကို အစားမထိုးခဲ့ပါ။ "ပြန်ရယူကီး အစားထိုး" ကို ထပ်မံရွေးချယ်ပြီး ဖော်ပြထားသည်ကို ဦးစွာ ဖတ်ရှုပါ။ ဤသို့ ထပ်မံဖြစ်ပွားပါက အကူအညီ ရယူပါ။

journal.window.backup.copy.management.rotate.left.at = သင့်ယခင် သိုလှောင်ရာ "{ $where }" တွင် ကီးပြောင်းလဲမှု မပြီးဆုံးခဲ့ပါ။

journal.window.backup.copy.management.rotate.left.body = ဤနေရာတွင် သင့်ကီးကို အစားထိုးနိုင်သည်။ သင့်ယခင် အရန်မိတ္တူ ရှိနေဆဲဖြစ်ပါက ကီးကို အစားထိုးသည့်အခါ သင့်ဂျာနယ်သည် ယင်းကို စွန့်လွှတ်မည်: ထိုအရန်မိတ္တူကို နောက်တစ်ကြိမ် ပြန်သုံးမရနိုင်ပါ၊ သင့်ကီးအသစ်ဖြင့် ဖွင့်၍မရနိုင်ပါ၊ ကီးအဟောင်း ရှိသူတစ်ဦးကမူ ဖွင့်နိုင်ဆဲဖြစ်သည်။ ယင်းကို လိုအပ်နိုင်သေးပါက ဦးစွာ အကူအညီ ရယူပါ။

journal.window.backup.copy.management.rotate.left.earlier = သင့်ယခင် သိုလှောင်ရာတွင် ကီးပြောင်းလဲမှု မပြီးဆုံးခဲ့ပါ။

journal.window.backup.copy.management.rotate.left.hosted = sol pbc လည်ပတ်ပေးသော သင့်ယခင် ကုဒ်ဝှက်ထားသည့် အရန်မိတ္တူတွင် ကီးပြောင်းလဲမှု မပြီးဆုံးခဲ့ပါ။

journal.window.backup.copy.management.rotate.left.refused = သင့်ဂျာနယ်သည် ဤသိုလှောင်ရာသို့ အရန်သိမ်းမရသဖြင့် မည်သည့်အရာမျှ မသိမ်းခဲ့ပါ။ ယင်းတွင် ယခင် ပြန်ရယူကီး လိုအပ်သည့် အရန်မိတ္တူ ရှိနေနိုင်သည် သို့မဟုတ် စစ်ဆေးမရခဲ့ပါ။ ထပ်စမ်းပါ သို့မဟုတ် အခြားဘတ်ကတ် သို့မဟုတ် ဖိုင်တွဲတစ်ခုကို ရွေးပါ။ မရပါက အကူအညီ ရယူပါ။

journal.window.backup.copy.management.rotate.left.refused.enable = သင့်ဂျာနယ်သည် ဤသိုလှောင်ရာသို့ အရန်သိမ်းမရပါ။ ယင်းတွင် သင် ပြန်ရယူကီးကို အစားထိုးချိန်၌ သင့်ဂျာနယ်က စွန့်လွှတ်ခဲ့သည့် အရန်မိတ္တူ ရှိနေသည်။ အခြားဘတ်ကတ် သို့မဟုတ် ဖိုင်တွဲတစ်ခုကို ရွေးပါ။

journal.window.backup.copy.management.rotate.left.refused.hosted = သင့်ဂျာနယ်သည် sol pbc လည်ပတ်ပေးသော သင့်ယခင် ကုဒ်ဝှက်ထားသည့် အရန်မိတ္တူသို့ ပြန်သွားမရပါ သို့မဟုတ် ယင်းကို စစ်ဆေးမရခဲ့ပါ။ ထပ်စမ်းပါ၊ မရပါက အကူအညီ ရယူပါ။

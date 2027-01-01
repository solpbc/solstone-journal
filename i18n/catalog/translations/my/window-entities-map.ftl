journal.window.entities.accessible.label.dismiss = ပိတ်

journal.window.entities.accessible.name.close = ပိတ်

journal.window.entities.accessible.name.entity.folders = မှတ်သားထားသည့် အရာများ၏ ဖိုင်တွဲများ

journal.window.entities.accessible.name.search.detected.entities = ရှာတွေ့သော မှတ်သားထားသည့် အရာများကို ရှာဖွေ

journal.window.entities.accessible.name.search.entities = မှတ်သားထားသည့် အရာများကို ရှာဖွေ

journal.window.entities.accessible.name.search.entity.cards = မှတ်သားထားသည့် အရာကတ်များကို ရှာဖွေ

journal.window.entities.accessible.name.sort.entities = မှတ်သားထားသည့် အရာများကို စီ

journal.window.entities.button.detail.reattach = ပြန်ထည့်

journal.window.entities.button.label.attach.to.facet = ကဏ္ဍနှင့် ဆက်စပ်

journal.window.entities.button.label.cancel = ပယ်ဖျက်

journal.window.entities.button.label.detach = ချန်ထား

journal.window.entities.button.label.hide = ဖျောက်

journal.window.entities.button.label.next = ရှေ့သို့

journal.window.entities.button.label.previous = နောက်သို့

journal.window.entities.button.label.save.changes = ပြောင်းလဲမှုများ သိမ်း

journal.window.entities.column.heading.description = ဖော်ပြချက်

journal.window.entities.column.heading.name = အမည်

journal.window.entities.connections.calendar.last.day = { $day }

journal.window.entities.connections.evidence.show.more = { $shown_quantity ->
    *[other] { $total_quantity ->
        *[other] { $total }
        } ခုအနက် { $shown } ခု ပြထားသည်။ ထပ်ကြည့်
    }

journal.window.entities.connections.row.attendance = { $total_quantity ->
    *[other] အတူတက်ရောက်ခဲ့သည့် အစီအစဉ် { $total } ခု · { $day }
    }

journal.window.entities.connections.row.direct = { $total_quantity ->
        *[other] ထည့်သွင်းချက် { $total } ခု · { $day }
    }

journal.window.entities.connections.summary = { $direct_quantity ->
    *[other] တိုက်ရိုက်အထောက်အထားရှိသည် { $direct } ခု · အတူပါဝင်ခဲ့သည့် အစီအစဉ်များမှသာ { $shared_quantity ->
        *[other] { $shared }
        } ခု
    }

journal.window.entities.connections.summary.with.calendar = { $direct_quantity ->
    *[other] တိုက်ရိုက်အထောက်အထားရှိသည် { $direct } ခု · အတူပါဝင်ခဲ့သည့် အစီအစဉ်များမှသာ { $shared_quantity ->
        *[other] { $shared }
        } ခု · သင့်ပြက္ခဒိန်မှသာ { $calendar_quantity ->
        *[other] { $calendar }
        } ခု
    }

journal.window.entities.connections.you.calendar.latest = သင့်ပြက္ခဒိန်တွင်သာ ရှိသည် · နောက်ဆုံး { $day }

journal.window.entities.copy.cards.empty = ဤကဏ္ဍထဲတွင် မှတ်သားထားသည့် အရာ မရှိသေးပါ။ ဆက်ထားလိုသည်ကို အောက်တွင် ကြယ်ပွင့်တပ်ပါ သို့မဟုတ် ကိုယ်တိုင် တစ်ခု ထည့်ပါ။

journal.window.entities.copy.conn.ambiguous = ဤအချက်က မှတ်သားထားသည့် အရာ တစ်ခုထက်ပိုပြီး ကိုက်ညီနိုင်သည်။

journal.window.entities.copy.conn.calendar.only = ပြက္ခဒိန်တွင်သာ

journal.window.entities.copy.conn.empty = ဆက်နွယ်ချက် မရှိသေးပါ။ ဤမှတ်သားထားသည့် အရာကို အခြားသူ သို့မဟုတ် အခြားအရာတစ်ခုနှင့်အတူ တွေ့ရလျှင် ဆက်နွယ်ချက် ပေါ်လာမည်။

journal.window.entities.copy.conn.events.only = အစီအစဉ်များတွင်သာ

journal.window.entities.copy.conn.evidence.caption = နောက်ခံ ထည့်သွင်းချက်များ — အထောက်အထားသာ ဖြစ်ပြီး ကောက်ချက်မဟုတ်ပါ

journal.window.entities.copy.conn.evidence.failed = ဤထည့်သွင်းချက်များကို ဖွင့်မရပါ။ ထပ်စမ်းပါ။

journal.window.entities.copy.conn.evidence.more = { $slot2 } ခုအနက် { $slot1 } ခု ပြထားသည်။ ထပ်ကြည့်

journal.window.entities.copy.conn.evidence.view.entity = မှတ်သားထားသည့် အရာကို ကြည့် →

journal.window.entities.copy.conn.horizon = နေရာတစ်ခုတည်းတွင် ရှိခဲ့ချိန်မှ ဆက်နွယ်ချက်များက { $slot1 } အထိသာ ပြန်ကြည့်နိုင်သည်။ ယခင် { $slot2 } ရက်က သင့်ဂျာနယ်ထဲ ရှိနေသေးသည်။ ထိုဆက်နွယ်ချက်များကို မဖန်တီးရသေးပါ။

journal.window.entities.copy.conn.horizon.one = နေရာတစ်ခုတည်းတွင် ရှိခဲ့ချိန်မှ ဆက်နွယ်ချက်များက { $slot1 } အထိသာ ပြန်ကြည့်နိုင်သည်။ ယခင်ရက်တစ်ရက်က သင့်ဂျာနယ်ထဲ ရှိနေသေးသည်။ ထိုဆက်နွယ်ချက်များကို မဖန်တီးရသေးပါ။

journal.window.entities.copy.conn.index.action = စနစ်ကျန်းမာရေး စစ်ဆေး →

journal.window.entities.copy.conn.index.status.action = ဂျာနယ် အခြေအနေ စစ်ဆေး →

journal.window.entities.copy.conn.index.unavailable = ဆက်နွယ်ချက်များ လောလောဆယ် မရနိုင်ပါ။

journal.window.entities.copy.conn.kind.chip.words.mentioned = ထည့်ပြောချက်များ

journal.window.entities.copy.conn.kind.words.attended.with = အစီအစဉ်များ

journal.window.entities.copy.conn.kind.words.co.present = အတူရှိခဲ့သည်

journal.window.entities.copy.conn.kind.words.created = ဖန်တီးခဲ့သည်

journal.window.entities.copy.conn.kind.words.family.of = မိသားစု

journal.window.entities.copy.conn.kind.words.knows = သိကျွမ်းသည်

journal.window.entities.copy.conn.kind.words.mentioned = ထည့်ပြောခဲ့သည်

journal.window.entities.copy.conn.kind.words.messaged.with = မက်ဆေ့ချ်ပို့ခဲ့သည်

journal.window.entities.copy.conn.kind.words.other = ဆက်နွယ်သည်

journal.window.entities.copy.conn.kind.words.party.of = ပါဝင်ပတ်သက်သည်

journal.window.entities.copy.conn.kind.words.reports.to = တင်ပြချက် ဆက်နွယ်မှု

journal.window.entities.copy.conn.kind.words.scheduled.with = အချိန်သတ်မှတ်ထားသည်

journal.window.entities.copy.conn.kind.words.spoke.with = စကားပြောခဲ့သည်

journal.window.entities.copy.conn.kind.words.uses = အသုံးပြုသည်

journal.window.entities.copy.conn.kind.words.works.at = အလုပ်လုပ်ရာ နေရာ

journal.window.entities.copy.conn.kind.words.works.with = အတူအလုပ်လုပ်သည်

journal.window.entities.copy.conn.label.fallbacks.co.present = နေရာတစ်ခုတည်းတွင် ရှိခဲ့ချိန်

journal.window.entities.copy.conn.label.fallbacks.mentioned = စကားဝိုင်းတွင် ထည့်ပြောခဲ့သည်

journal.window.entities.copy.conn.label.fallbacks.spoke.with = စကားဝိုင်းတစ်ခု

journal.window.entities.copy.conn.load.failed = ဆက်နွယ်ချက်များကို ဖွင့်မရပါ။ ထပ်စမ်းပါ။

journal.window.entities.copy.conn.row.meta = အခိုက်အတန့် { $slot1 } ခု · { $slot2 }

journal.window.entities.copy.conn.row.meta.attendance = အတူတက်ရောက်ခဲ့သည့် အစီအစဉ် { $slot1 } ခု · { $slot2 }

journal.window.entities.copy.conn.row.meta.one = အခိုက်အတန့် 1 ခု · { $slot1 }

journal.window.entities.copy.conn.row.meta.one.attendance = အတူတက်ရောက်ခဲ့သည့် အစီအစဉ် 1 ခု · { $slot1 }

journal.window.entities.copy.conn.row.meta.scheduled = { $slot1 }

journal.window.entities.copy.conn.source.words.calendar = ပြက္ခဒိန်အစီအစဉ်များ

journal.window.entities.copy.conn.source.words.co.presence = အတူရှိခဲ့သည့် အခိုက်အတန့်များ

journal.window.entities.copy.conn.source.words.document = စာရွက်စာတမ်းများ

journal.window.entities.copy.conn.source.words.event.legacy = ယခင် ပြက္ခဒိန်အစီအစဉ်များ

journal.window.entities.copy.conn.source.words.mention = စကားဝိုင်း

journal.window.entities.copy.conn.source.words.messaging = မက်ဆေ့ချ်များ

journal.window.entities.copy.conn.source.words.participation = လုပ်ဆောင်ချက်မှတ်တမ်းများ

journal.window.entities.copy.conn.source.words.speaker = စကားဝိုင်း

journal.window.entities.copy.conn.summary = တိုက်ရိုက်အထောက်အထား { $slot1 } ခု · အတူပါဝင်သည့် အစီအစဉ်မှသာ { $slot2 } ခု

journal.window.entities.copy.conn.summary.calendar = သင့်ပြက္ခဒိန်မှသာ { $slot1 } ခု

journal.window.entities.copy.conn.with.you.eyebrow = သင်နှင့်အတူ

journal.window.entities.copy.conn.with.you.failed = ဤမှတ်သားထားသည့် အရာနှင့် ပတ်သက်သည့် ကိုယ်ပိုင်မှတ်တမ်းကို ယခု စစ်ဆေးမရပါ။

journal.window.entities.copy.conn.with.you.toggle = ထည့်သွင်းချက်များ ကြည့် ›

journal.window.entities.copy.detach.confirm = { $slot1 } ကို { $slot2 } ပြင်ပတွင် ထားမည်လား။ ဂျာနယ်ထဲတွင် ဆက်ရှိမည်ဖြစ်ပြီး အချိန်မရွေး ပြန်ထည့်နိုင်သည်။

journal.window.entities.copy.detach.done = { $slot1 } ပြင်ပတွင် ထားပြီး။ { $slot2 } သည် သင့်ဂျာနယ်ထဲတွင် ရှိနေသေးသည်။

journal.window.entities.copy.detach.find.action = ဂျာနယ်ထဲတွင် ပြန်ရှာ →

journal.window.entities.copy.detach.reattach.action = ပြန်ထည့် →

journal.window.entities.copy.detected.all.hidden = ဤနေရာတွင် မကြာသေးမီက တွေ့ခဲ့သမျှကို ဖျောက်ထားသည်။

journal.window.entities.copy.detected.empty = ဘာမှမရှိသေးပါ။ ဂျာနယ်ထဲ အကြောင်းအရာများ ထည့်လာသည်နှင့်အမျှ လူများ၊ နေရာများနှင့် အရာများ ဤနေရာတွင် ပေါ်လာမည်။

journal.window.entities.copy.detected.hidden.badge = ဖျောက်ထားသည်

journal.window.entities.copy.detected.hidden.count = { $slot2 } ထဲတွင် အမည် { $slot1 } ခု ဖျောက်ထားသည်

journal.window.entities.copy.detected.hidden.count.one = { $slot1 } ထဲတွင် အမည် 1 ခု ဖျောက်ထားသည်

journal.window.entities.copy.detected.hidden.heading = { $slot1 } ထဲတွင် ဖျောက်ထားသည်

journal.window.entities.copy.detected.hidden.last = နောက်ဆုံး တွေ့ခဲ့ချိန် { $slot1 }

journal.window.entities.copy.detected.hidden.lede = ဖျောက်ထားသည့်အမည်သည် ဂျာနယ်ထဲတွင် ဆက်ရှိမည်။ အကြိမ်မည်မျှ ပြန်ပေါ်လာစေကာမူ ဖျောက်ထားမည်။ ဤနေရာရှိ ထိုအမည်၏ တွေ့ရှိချက်များကို ရှာဖွေမှုမှ ချန်ထားမည်။ ချိတ်ဆက်ထားသည့် အေးဂျင့်များ ရယူမရပါ။ ဂျာနယ်က ဤကဏ္ဍထဲသို့လည်း ထိုအမည်ကို ထည့်မည်မဟုတ်ပါ။

journal.window.entities.copy.detected.hidden.show = ဖျောက်ထားသည်များ ပြ

journal.window.entities.copy.detected.hidden.stop.show = ဖျောက်ထားသည်များ မပြတော့ပါ

journal.window.entities.copy.detected.hide.action = { $slot2 } ထဲတွင် { $slot1 } ကို ဖျောက်

journal.window.entities.copy.detected.hide.done = { $slot2 } ထဲတွင် { $slot1 } ကို ဖျောက်ထားသည်။

journal.window.entities.copy.detected.hide.done.detail = အကြိမ်မည်မျှ ပြန်ပေါ်လာစေကာမူ ထိုအမည်ကို ဆက်ဖျောက်ထားမည်။

journal.window.entities.copy.detected.hide.failed = { $slot1 } ကို ဖျောက်မရပါ။ ဘာမှ မပြောင်းလဲပါ။

journal.window.entities.copy.detected.hide.no.search = ဤကဏ္ဍရှိ ဤအမည် တွေ့ရှိချက်များကို ရှာဖွေမှုနှင့် ချိတ်ဆက်အေးဂျင့်များ တွေ့နိုင်သေးသည်။

journal.window.entities.copy.detected.hide.try.again = ထပ်စမ်းပါ

journal.window.entities.copy.detected.still.hidden = { $slot1 } သည် ဖျောက်ထားသည့် မှတ်သားထားသည့် အရာ { $slot2 } နှင့် ကိုက်ညီဆဲ။

journal.window.entities.copy.detected.still.hidden.open = { $slot1 } ကို ဖွင့်

journal.window.entities.copy.detected.unhide = ပြန်ပြ

journal.window.entities.copy.detected.unhide.failed = { $slot1 } ကို ပြန်ပြမရပါ။ ဘာမှ မပြောင်းလဲပါ။

journal.window.entities.copy.detected.unreadable = တွေ့ရှိချက်များကို ဤနေရာတွင် ပြမရပါ။ ဤကဏ္ဍထဲ ဖျောက်ခဲ့သည့် အမည်များကို ဂျာနယ်က ဖတ်မရပါ။

journal.window.entities.copy.faces.busy = ဂျာနယ်က မျက်နှာဆိုင်ရာ အချက်အလက်များကို စီမံလုပ်ဆောင်နေသဖြင့် ဘာမှ မပြောင်းလဲပါ။

journal.window.entities.copy.faces.change = ပရိုဖိုင်ပုံ ပြောင်း

journal.window.entities.copy.faces.changed = စာမျက်နှာဖွင့်ပြီးနောက် ဤအချက် ပြောင်းသွားသဖြင့် ပြန်မရုပ်သိမ်းခဲ့ပါ။

journal.window.entities.copy.faces.chosen.alt = { $slot1 } ၏ ပရိုဖိုင်ပုံ

journal.window.entities.copy.faces.confirmed.lede = { $slot1 } အတွက် ဤပရိုဖိုင်ပုံကို ရွေးထားသည်။

journal.window.entities.copy.faces.disabled = ပရိုဖိုင်ပုံ အကြံပြုချက်များ ပိတ်ထားသဖြင့် ဘာမှ မပြောင်းလဲပါ။

journal.window.entities.copy.faces.dismissed.lede = { $slot1 } အတွက် ပရိုဖိုင်ပုံ မရွေးထားပါ။ { $slot2 } ဖြစ်နိုင်သည့် အခြားမျက်နှာများ တွေ့လာလျှင် ဤနေရာတွင် ပေါ်လာနိုင်သည်။

journal.window.entities.copy.faces.done.chosen = { $slot1 } အတွက် ပရိုဖိုင်ပုံ သိမ်းပြီး။

journal.window.entities.copy.faces.done.dismissed = { $slot1 } အတွက် ပရိုဖိုင်ပုံ မရှိပါ။

journal.window.entities.copy.faces.done.rejected = အိုကေ၊ ဤပုံက { $slot1 } မဟုတ်ပါ။

journal.window.entities.copy.faces.face.alt = { $slot1 } အစည်းအဝေးမှ { $slot2 } ဖြစ်နိုင်သည့် မျက်နှာ

journal.window.entities.copy.faces.facet.hint = { $slot1 } အတွက် ပရိုဖိုင်ပုံ ရွေး

journal.window.entities.copy.faces.failed = သိမ်းမရပါ။

journal.window.entities.copy.faces.from.day = { $slot1 } အစည်းအဝေးမှ

journal.window.entities.copy.faces.gone = ဤမျက်နှာကို ရယူမရတော့ပါ။

journal.window.entities.copy.faces.heading = ပရိုဖိုင်ပုံ

journal.window.entities.copy.faces.load.failed = ဤမျက်နှာများကို ဖွင့်မရပါ။

journal.window.entities.copy.faces.merge.reason = အစည်းအဝေးများမှ မျက်နှာပုံများအရ ဤလူများက တစ်ဦးတည်း ဖြစ်နိုင်သည်။

journal.window.entities.copy.faces.none = ဤထဲတွင် မပါပါ

journal.window.entities.copy.faces.not.them = { $slot1 } မဟုတ်

journal.window.entities.copy.faces.possible.lede = သင့်အစည်းအဝေးများမှ ဤမျက်နှာများက { $slot1 } ဖြစ်နိုင်သည်။ တစ်ပုံမရွေးမချင်း မည်သည့်ပုံမျှ မသုံးပါ။

journal.window.entities.copy.faces.possible.title = { $slot1 } အတွက် ပရိုဖိုင်ပုံ ရွေး

journal.window.entities.copy.faces.refresh = အသစ်ပြန်တင်

journal.window.entities.copy.faces.remove = ပရိုဖိုင်ပုံ မသုံးပါ

journal.window.entities.copy.faces.retry = ထပ်စမ်းပါ

journal.window.entities.copy.faces.see.others = အခြားတစ်ခု ရွေး

journal.window.entities.copy.faces.settings.link = ဆက်တင်များထဲတွင် ဖွင့်

journal.window.entities.copy.faces.show.again = ပြန်ရုပ်သိမ်း

journal.window.entities.copy.faces.source.anchored = အမည်၏ ဘေးတွင်

journal.window.entities.copy.faces.source.box = ၎င်း၏ ဗီဒီယိုအကွက်ထဲတွင်

journal.window.entities.copy.faces.stale = စာမျက်နှာဖွင့်ပြီးနောက် ဤအချက် ပြောင်းသွားသဖြင့် ဘာမှ မသိမ်းခဲ့ပါ။

journal.window.entities.copy.faces.suggested.badge = အကြံပြုထားသည်

journal.window.entities.copy.faces.suggested.lede = ဂျာနယ်က အစည်းအဝေးမှတ်တမ်းများမှ ဤမျက်နှာကို ရွေးထားသည်။ အတည်မပြုမချင်း အကြံပြုချက်သာ ဖြစ်သည်။

journal.window.entities.copy.faces.suggested.lede.photos = ဂျာနယ်က အစည်းအဝေးများမှ ဤပရိုဖိုင်ပုံကို ရွေးထားသည်။ အတည်မပြုမချင်း အကြံပြုချက်သာ ဖြစ်သည်။

journal.window.entities.copy.faces.suggested.title = ဤပုံထဲရှိသူသည် { $slot1 } ဖြစ်ပါသလား။

journal.window.entities.copy.faces.unconfirmed.alt = အစည်းအဝေးတစ်ခုမှ { $slot1 } ဖြစ်နိုင်သည့် မျက်နှာ၊ အတည်မပြုရသေးပါ

journal.window.entities.copy.faces.unconfirmed.badge = အတည်မပြုရသေး

journal.window.entities.copy.faces.undo = ပြန်ရုပ်သိမ်း

journal.window.entities.copy.faces.undone = ပြန်ရုပ်သိမ်းပြီး။

journal.window.entities.copy.faces.use = ဤပရိုဖိုင်ပုံ သုံး

journal.window.entities.copy.faces.yes = ဟုတ်သည်၊ ဤပရိုဖိုင်ပုံ သုံး

journal.window.entities.copy.grid.clear.range = အပိုင်းအခြား ဖယ်ရှား

journal.window.entities.copy.grid.day.one = ရက်

journal.window.entities.copy.grid.day.other = ရက်

journal.window.entities.copy.grid.default.day = နောက်ဆုံးရက် — { $slot1 }

journal.window.entities.copy.grid.lede = { $slot3 } { $slot4 } အတွင်း { $slot2 } { $slot1 } ခု

journal.window.entities.copy.grid.range = { $slot1 } – { $slot2 }

journal.window.entities.copy.grid.show.all = { $slot2 } { $slot1 } ခုလုံး ပြ

journal.window.entities.copy.grid.title = အချိန်အလိုက် မှတ်စုများ

journal.window.entities.copy.grid.unit.none = မည်သည့်အရာမျှ မရှိသေးပါ

journal.window.entities.copy.grid.unit.one = မှတ်စု

journal.window.entities.copy.grid.unit.other = မှတ်စုများ

journal.window.entities.copy.hide.pane.help = ဖျောက်ထားသည့်စာရင်းသို့ ရွှေ့ပြီး ထိုမှ ပြန်ပြနိုင်သည်။ သိမ်းထားသည့် မှတ်စုများနှင့် ကဏ္ဍများရှိ အမည်တွေ့ရှိချက်များကို ရှာဖွေမှုမှ ဖယ်ပြီး ချိတ်ဆက်အေးဂျင့်များ ရယူမရပါ။

journal.window.entities.copy.obs.disclosure = မှတ်စု { $slot2 } ခုအနက် နောက်ဆုံး { $slot1 } ခုကို ပြထားသည်

journal.window.entities.copy.obs.empty = { $slot1 } နှင့် ပတ်သက်ပြီး ဘာမှမရှိသေးပါ။

journal.window.entities.copy.obs.heading = မှတ်စုများ

journal.window.entities.copy.obs.load.failed = ဤမှတ်စုများကို ဖွင့်မရပါ။ ထပ်စမ်းပါ →

journal.window.entities.copy.obs.source.link.title = ဤရက်ကို ကြည့်

journal.window.entities.copy.scope.empty.action = ဂျာနယ် တစ်ခုလုံးကို ပြ

journal.window.entities.copy.scope.empty.body = ဤကဏ္ဍထဲတွင် လူ၊ နေရာနှင့် ပရောဂျက်များ ဂျာနယ်၌ ရှိလာသည်နှင့် မှတ်သားထားသည့် အရာများ ပေါ်လာမည်။

journal.window.entities.copy.scope.empty.title = { $slot1 } ထဲတွင် ဘာမှမရှိသေးပါ။

journal.window.entities.copy.scope.facet.missing = ထိုကဏ္ဍက ဂျာနယ်ထဲတွင် မရှိတော့သဖြင့် ယခု ဂျာနယ်တစ်ခုလုံးကို ပြထားသည်။

journal.window.entities.copy.scope.showing = ပြနေသည်

journal.window.entities.copy.trust.action.failed = မှတ်သားထားသည့် အရာကို ပြောင်းခြင်း မပြီးပါ။

journal.window.entities.copy.trust.heading = ပေါင်းစည်းမှုနှင့် အခြားခေါ်အမည်များ

journal.window.entities.copy.trust.history.change = { $slot1 } → { $slot2 }

journal.window.entities.copy.trust.history.empty = အထောက်အထားမှတ်တမ်း မရှိသေးပါ။

journal.window.entities.copy.trust.history.heading = ဗားရှင်းမှတ်တမ်း

journal.window.entities.copy.trust.history.suggested.by = { $slot1 } က အကြံပြုခဲ့သည်

journal.window.entities.copy.trust.history.summary = { $slot1 } · { $slot2 } · { $slot3 }

journal.window.entities.copy.trust.identity.none = ယခင်အထောက်အထား မရှိပါ

journal.window.entities.copy.trust.identity.summary = { $slot1 } · { $slot2 } · အခြားခေါ်အမည် — { $slot3 }

journal.window.entities.copy.trust.load.failed = ပေါင်းစည်းမှု အသေးစိတ်ကို ဖွင့်မရပါ။ ထပ်စမ်းပါ။

journal.window.entities.copy.trust.merge.action = ပေါင်းစည်းမည့်ပုံ အစမ်းကြည့်

journal.window.entities.copy.trust.merge.confirm = { $slot1 } ကို { $slot2 } ထဲ ပေါင်းစည်းမည်လား။ ပေါင်းစည်းမှုကို ပြန်ရုပ်သိမ်းမရပါ။

journal.window.entities.copy.trust.merge.confirm.action = ပေါင်းစည်းရန် အတည်ပြု

journal.window.entities.copy.trust.merge.done = ပေါင်းစည်းပြီး။

journal.window.entities.copy.trust.merge.label = ပေါင်းစည်းမည့် နေရာ

journal.window.entities.copy.trust.preview.counts = ထည့်မည့် အသံနမူနာ — { $slot1 } · ပေါင်းစည်းပြီး နမူနာ — { $slot2 } · ပေါင်းစည်းမည့်အမည်အောက်မှ မှတ်စု — { $slot3 } · ပြောင်းမည့် ပြောသူအညွှန်း — { $slot4 } · ပြောင်းမည့် လုပ်ဆောင်ချက်မှတ်တမ်း — { $slot5 }

journal.window.entities.copy.trust.preview.summary = ထည့်မည့် အခြားခေါ်အမည် — { $slot1 } · ထည့်မည့် အီးမေးလ်လိပ်စာ — { $slot2 }

journal.window.entities.copy.trust.restore.action = ဤဗားရှင်းကို ပြန်ယူ

journal.window.entities.copy.trust.restore.confirm = ဤဗားရှင်းမှ အထောက်အထားကို ပြန်ယူမည်လား။ လက်ရှိအထောက်အထားက မှတ်တမ်းတွင် ဆက်ရှိမည်။

journal.window.entities.copy.trust.suggestion.summary = { $slot1 } → { $slot2 } · { $slot3 }

journal.window.entities.copy.trust.suggestions.empty = ဤမှတ်သားထားသည့် အရာအတွက် မဆုံးဖြတ်ရသေးသော ပေါင်းစည်းအကြံပြုချက် မရှိပါ။

journal.window.entities.copy.trust.suggestions.heading = မဆုံးဖြတ်ရသေးသည့် ပေါင်းစည်းရန် အကြံပြုချက်များ

journal.window.entities.copy.voice.changed = ထိုနမူနာ ပြောင်းသွားပါပြီ။ မဖယ်ရှားမီ စာရင်းကို အသစ်ပြန်တင်ပါ။

journal.window.entities.copy.voice.empty = ဤလူအတွက် အသံနမူနာ သိမ်းထားခြင်း မရှိပါ။

journal.window.entities.copy.voice.error = ထိုအသံနမူနာများကို ဖတ်မရ သို့မဟုတ် ပြောင်းမရပါ။ ထပ်စမ်းပါ။

journal.window.entities.copy.voice.heading = အသံနမူနာများ

journal.window.entities.copy.voice.loading = အသံနမူနာများ ဖွင့်နေသည်…

journal.window.entities.copy.voice.more = ထပ်ကြည့်

journal.window.entities.copy.voice.open = အသံဖိုင် ဖွင့်

journal.window.entities.copy.voice.owner.notice = သင့်အသံကို အခြားသူများ၏ အသံနမူနာများနှင့် သီးခြားစီ ပြောသူများ စာမျက်နှာတွင် စီမံနိုင်သည်။

journal.window.entities.copy.voice.owner.open.speakers = ပြောသူများ ဖွင့်

journal.window.entities.copy.voice.remove = ဖယ်ရှား

journal.window.entities.copy.voice.remove.cancel = နမူနာကို ဆက်သိမ်းထား

journal.window.entities.copy.voice.remove.confirm = နမူနာ ဖယ်ရှား

journal.window.entities.copy.voice.remove.last.confirm = နောက်ဆုံးနမူနာ ဖယ်ရှား

journal.window.entities.copy.voice.remove.title = ဤအသံနမူနာကို ဖယ်ရှားမည်လား။

journal.window.entities.copy.voice.retry = ထပ်စမ်းပါ

journal.window.entities.curation.browse.bridge.add = သဲလွန်စများ ထည့်

journal.window.entities.curation.browse.bridge.empty = { $facet_name } ထဲတွင် အမည် မရှိသေးပါ။

journal.window.entities.curation.browse.bridge.listed = { $quantity ->
    *[other] ဤအမည်များအနက် { $count } ခုက { $facet_name } ထဲ အခိုက်အတန့်များ နေရာချရာတွင် ကူညီသည့် သဲလွန်စများ ဖြစ်သည်။
    }

journal.window.entities.curation.browse.bridge.review = သဲလွန်စများ ပြန်စစ်

journal.window.entities.curation.browse.bridge.shared = { $facet_name } မှ အမည်များကို သဲလွန်စအဖြစ် မသုံးရသေးပါ။

journal.window.entities.curation.browse.bridge.why = အကြောင်းရင်း ကြည့်

journal.window.entities.curation.facets.add.back = ပြန်ထည့်

journal.window.entities.curation.facets.add.back.tip.none = { $entity_name } ကို { $facet_name } ထဲ ပြန်ထည့်မည်

journal.window.entities.curation.facets.add.back.tip.notes = { $quantity ->
    *[other] { $facet_name } မှ သိမ်းထားသည့် မှတ်စု { $count } ခုကို ပြန်ယူမည်
    }

journal.window.entities.curation.facets.add.context = ဆက်စပ်အကြောင်းအရာ ထည့်

journal.window.entities.curation.facets.add.submit = ထည့်

journal.window.entities.curation.facets.add.trigger = + ကဏ္ဍထဲ ထည့်

journal.window.entities.curation.facets.clue.pill = { $facet_name } အတွက် သဲလွန်စ

journal.window.entities.curation.facets.clues.link = သဲလွန်စ စာရင်း

journal.window.entities.curation.facets.context.placeholder = ဤကဏ္ဍနှင့် { $entity_name } မည်သို့ ဆက်နွယ်ကြောင်း မှတ်စု (ထည့်လိုလျှင်)

journal.window.entities.curation.facets.edit.context = ဆက်စပ်အကြောင်းအရာ ပြင်

journal.window.entities.curation.facets.keep.out = ချန်ထား

journal.window.entities.curation.facets.kept.out.label = ချန်ထားသည့် နေရာများ

journal.window.entities.curation.facets.move = ရွှေ့မည့် နေရာ…

journal.window.entities.curation.facets.none.active = လက်ရှိ မည်သည့်ကဏ္ဍတွင်မျှ မပါဝင်ပါ။

journal.window.entities.curation.facets.subtitle = ဂျာနယ်ထဲတွင် { $entity_name } နှင့် သက်ဆိုင်သည့် နေရာများ။ ကဏ္ဍတစ်ခုက { $entity_name } ကို ၎င်း၏ အရေးကြီးဆုံး သဲလွန်စ 20 ထဲမှ တစ်ခုအဖြစ် သုံးလျှင် အောက်တွင် အမှတ်ပြထားသည်။

journal.window.entities.curation.lifecycle.delete.button = ဖျက်

journal.window.entities.curation.lifecycle.delete.desc =
    { $entity_name } နှင့် သိမ်းထားသည့် မှတ်စုများကို အမှိုက်ပုံးထဲ ရွှေ့မည်။ အပြီးမဖျက်မချင်း ထိုနေရာမှ ပြန်လည်ရယူနိုင်သည်။ နောက်ရက်များတွင် ထိုအမည် ပြန်ပေါ်လာလျှင် ဂျာနယ်က ပြန်တွေ့နိုင်သည်။ ထိုသို့ မဖြစ်စေရန် ယင်းအစား ဖျောက်ခြင်းကို သုံးပါ။

journal.window.entities.curation.lifecycle.delete.hide.instead = အစား ဖျောက်

journal.window.entities.curation.lifecycle.delete.title = ဖျက်ပြီး အမှိုက်ပုံးထဲ ရွှေ့

journal.window.entities.curation.lifecycle.heading = ဖျောက် သို့မဟုတ် ဖျက်

journal.window.entities.curation.lifecycle.hidden.banner = { $entity_name } ကို ဖျောက်ထားသည်။ { $entity_name } ကို ပြန်မပြမချင်း { $entity_name } အကြောင်း သိမ်းထားသည့် မှတ်စုများနှင့် ကဏ္ဍများရှိ အမည်တွေ့ရှိချက်များကို ရှာဖွေမှု၊ သဲလွန်စများနှင့် ချိတ်ဆက်ထားသည့် အေးဂျင့်များတွင် မရနိုင်ပါ။

journal.window.entities.curation.lifecycle.hide.button = ဖျောက်

journal.window.entities.curation.lifecycle.hide.desc = { $entity_name } ကို ကဏ္ဍအားလုံးနှင့် သဲလွန်စများမှ ဖယ်မည်။ { $entity_name } အကြောင်း သိမ်းထားသည့် မှတ်စုများနှင့် ကဏ္ဍများရှိ အမည်တွေ့ရှိချက်များကို ရှာဖွေမှုနှင့် ချိတ်ဆက်ထားသည့် အေးဂျင့်များတွင် မရတော့ပါ။ ဂျာနယ်က ထိုအမည်ကို ထိုကဏ္ဍများထဲ ပြန်ထည့်မည်လည်း မဟုတ်၊ ပြမည်လည်း မဟုတ်ပါ။ ဖျောက်ထားသည့်စာရင်းတွင် { $entity_name } ကို အချိန်မရွေး ပြန်ပြနိုင်သည်။

journal.window.entities.curation.lifecycle.hide.title = ဂျာနယ်မှ ဖျောက်

journal.window.entities.curation.lifecycle.unhide.button = ပြန်ပြ

journal.window.entities.curation.notes.add.facet.label = ထည့်မည့် ကဏ္ဍ

journal.window.entities.curation.notes.add.placeholder = { $entity_name } အကြောင်း ဂျာနယ် မှတ်ထားရန် မှတ်စု ရေးပါ

journal.window.entities.curation.notes.add.submit = မှတ်စု သိမ်း

journal.window.entities.curation.notes.add.trigger = + မှတ်စု ထည့်

journal.window.entities.curation.notes.edit.cancel = ပယ်ဖျက်

journal.window.entities.curation.notes.edit.helper = နေ့စဉ် အပ်ဒိတ်များက ပြင်ဆင်ထားသည့် မှတ်စုကို ထပ်မရေးပါ။ ယခင်ရက်များကို ပြန်ဖတ်လျှင်လည်း ယခင်စကားလုံးများ ပြန်ပေါ်မလာပါ။

journal.window.entities.curation.notes.edit.save = သိမ်း

journal.window.entities.curation.notes.edited.tag = တည်းဖြတ်ထားသည်

journal.window.entities.curation.notes.error.hide = မှတ်စုကို ဖျောက်မရပါ။ ထပ်စမ်းပါ။

journal.window.entities.curation.notes.error.move = မှတ်စုကို ရွှေ့မရပါ။ ထပ်စမ်းပါ။

journal.window.entities.curation.notes.error.restore = မှတ်စုကို ပြန်ယူမရပါ။ ထပ်စမ်းပါ။

journal.window.entities.curation.notes.error.save = မှတ်စုကို သိမ်းမရပါ။ ထပ်စမ်းပါ။

journal.window.entities.curation.notes.filter.all = အားလုံး ({ $count })

journal.window.entities.curation.notes.hidden.restore = ပြန်ယူ

journal.window.entities.curation.notes.hidden.summary = { $quantity ->
    *[other] ဖျောက်ထားသည့် မှတ်စု { $count } ခု
    }

journal.window.entities.curation.notes.hide.toast = မှတ်စုများ၊ ရှာဖွေမှုနှင့် သဲလွန်စများတွင် မပေါ်အောင် မှတ်စုကို ဖျောက်ထားသည်။

journal.window.entities.curation.notes.hide.undo = ပြန်ရုပ်သိမ်း

journal.window.entities.curation.notes.menu.edit = ပြင်

journal.window.entities.curation.notes.menu.hide = မှတ်စု ဖျောက်

journal.window.entities.curation.notes.menu.label = မှတ်စုအတွက် လုပ်ဆောင်ချက်များ

journal.window.entities.curation.notes.menu.move = ရွှေ့မည့် နေရာ…

journal.window.entities.curation.notes.move.effect = ဤမှတ်စုကို { $to_facet } ထဲ ရွှေ့မည်။ { $entity_name } က { $to_facet } ထဲ မပါသေးလျှင် ထိုအမည်ကိုပါ ထိုနေရာတွင် ထည့်မည်။

journal.window.entities.curation.notes.move.heading = ဤမှတ်စုကို ရွှေ့မည့်နေရာ

journal.window.entities.delete.all.items.gone = { $removed_quantity ->
    *[other] ဤစာရင်းတွင် မရှိတော့ပါ။
    }

journal.window.entities.delete.couldn.t.erase.that = ထိုမှတ်သားထားသည့် အရာကို အပြီးဖျက်မရပါ။

journal.window.entities.delete.couldn.t.recover.that = ထိုမှတ်သားထားသည့် အရာကို ပြန်လည်ရယူမရပါ။

journal.window.entities.delete.detail.action.help = { $action_start }ဖျက်{ $action_end }{ $description_start }လိုက်လျှင် ဤမှတ်သားထားသည့် အရာကို အမှိုက်ပုံးထဲ ရွှေ့သွားပြီး အပြီးမဖျက်မချင်း ပြန်လည်ရယူနိုင်သည်။{ $description_end }

journal.window.entities.delete.erased.from.your.journal = { $total_quantity ->
    *[other] သင့်ဂျာနယ်မှ မှတ်သားထားသည့် အရာ { $total } ခု အပြီးဖျက်ပြီး
    }

journal.window.entities.delete.erased.of = { $processed_quantity ->
    *[other] { $total_quantity ->
        *[other] { $total }
        } ခုအနက် { $processed } ခု အပြီးဖျက်ပြီး
    }

journal.window.entities.delete.facet.many.its.place.and.notes.in = { $facets_quantity ->
        *[other] ကဏ္ဍ { $facets } ခုတွင် ရှိသည့် နေရာနှင့် မှတ်စုများ
    }

journal.window.entities.delete.gone.more.many.more.are.no.longer.listed = { $gone_quantity ->
    *[other] နောက်ထပ် { $gone } ခု စာရင်းတွင် မရှိတော့ပါ။
    }

journal.window.entities.delete.items.find.after.failed.erase = { $remaining_quantity ->
       *[other] အောက်တွင် သို့မဟုတ် အမှိုက်ပုံးထဲတွင် ရှာပါ။
    }

journal.window.entities.delete.many.delete.entities = { $total_quantity ->
    *[other] မှတ်သားထားသည့် အရာ { $total } ခုကို ဖျက်မည်လား။
    }

journal.window.entities.delete.many.erase.entities.now = { $total_quantity ->
    *[other] မှတ်သားထားသည့် အရာ { $total } ခုကို ယခု အပြီးဖျက်မည်လား။
    }

journal.window.entities.delete.marked.many.couldn.t.be.moved.and = { $remaining_quantity ->
    *[other] { $remaining } ခု ရွှေ့မရပါ။ အောက်တွင် အမှတ်ပြထားသည်။
    }

journal.window.entities.delete.more.and.more = { $more_quantity ->
    *[other] နှင့် နောက်ထပ် { $more } ခု
    }

journal.window.entities.delete.moved.of.to.the = { $processed_quantity ->
    *[other] { $total_quantity ->
        *[other] { $total }
        } ခုအနက် { $processed } ခုကို အမှိုက်ပုံးထဲ ရွှေ့ပြီး
    }

journal.window.entities.delete.moved.to.the.trash = { $total_quantity ->
    *[other] မှတ်သားထားသည့် အရာ { $total } ခုကို အမှိုက်ပုံးထဲ ရွှေ့ပြီး
    }

journal.window.entities.delete.none.still.many.are.still.in.your.journal = { $remaining_quantity ->
    *[other] { $remaining } ခု သင့်ဂျာနယ်ထဲတွင် ရှိနေသေးသည်။ အောက်တွင် အမှတ်ပြထားသည်။
    }

journal.window.entities.delete.noun.erased.from.your.journal = သင့်ဂျာနယ်မှ မှတ်သားထားသည့် အရာကို အပြီးဖျက်ပြီး

journal.window.entities.delete.other.items.gone = { $other_quantity ->
    *[other] ကျန်အရာများ ဤစာရင်းတွင် မရှိတော့ပါ။
    }

journal.window.entities.delete.partial.items.not.erased = { $remaining_quantity ->
       *[other] ကျန်သည်များကို အပြီးမဖျက်ခဲ့ပါ။ အောက်တွင် သို့မဟုတ် အမှိုက်ပုံးထဲတွင် ရှာပါ။
    }

journal.window.entities.delete.partial.items.not.recovered = { $remaining_quantity ->
       *[other] ကျန်သည်များ အမှိုက်ပုံးထဲတွင် ရှိနေဆဲဖြစ်သည်။ ထိုနေရာမှ ထပ်စမ်းနိုင်သည်။
    }

journal.window.entities.delete.pick.label.select.name = { $entity_name } ကို ရွေး

journal.window.entities.delete.recovered.count = { $total_quantity ->
    *[other] မှတ်သားထားသည့် အရာ { $total } ခု ပြန်လည်ရယူပြီး
    }

journal.window.entities.delete.recovered.of = { $processed_quantity ->
    *[other] { $total_quantity ->
        *[other] { $total }
        } ခုအနက် { $processed } ခု ပြန်လည်ရယူပြီး
    }

journal.window.entities.delete.recovered.one = မှတ်သားထားသည့် အရာ ပြန်လည်ရယူပြီး

journal.window.entities.delete.selected.selected = { $selected_quantity ->
    *[other] { $selected } ခု ရွေးထားသည်
    }

journal.window.entities.delete.still.many.couldn.t.be.moved.and = { $remaining_quantity ->
    *[other] { $remaining } ခု ရွှေ့မရဘဲ သင့်ဂျာနယ်ထဲတွင် ရှိနေသေးသည်။ အောက်တွင် အမှတ်ပြထားသည်။
    }

journal.window.entities.detail.aliases.other.names = အခြားခေါ်အမည်: { $aliases }

journal.window.entities.detail.facets.count = { $facets_quantity ->
    *[other] ကဏ္ဍ { $facets } ခု
    }

journal.window.entities.detail.hero.clue.title = ဤအမည်က အခိုက်အတန့်များကို { $facet } ထဲ ခွဲထည့်ရန် ကူညီပေးသည်။

journal.window.entities.detail.id.description = ဤအမည်က ID တစ်ခုနှင့် တူသည်။

journal.window.entities.detail.last.mentioned.date = နောက်ဆုံး ထည့်ပြောခဲ့ချိန် — { $day }

journal.window.entities.detail.last.mentioned.full.day = နောက်ဆုံး ထည့်ပြောခဲ့ချိန် — { $day }

journal.window.entities.detail.last.message.date = နောက်ဆုံး မက်ဆေ့ချ် — { $day }

journal.window.entities.detail.last.spoke.or.met.date = နောက်ဆုံး စကားပြောခဲ့ချိန် သို့မဟုတ် တွေ့ခဲ့ချိန် — { $day }

journal.window.entities.detected.hidden.heading = { $facet_name } ထဲတွင် ဖျောက်ထားသည်

journal.window.entities.detected.hidden.in.facet = { $hidden_quantity ->
    *[other] { $facet_name } ထဲတွင် အမည် { $hidden } ခု ဖျောက်ထားသည်
    }

journal.window.entities.detected.hidden.last.detected = နောက်ဆုံး တွေ့ခဲ့ချိန် { $day }

journal.window.entities.detected.hidden.reappeared = { $entity_name } သည် ဖျောက်ထားသည့် မှတ်သားထားသည့် အရာ { $matched_name } နှင့် ကိုက်ညီနေသေးသည်။

journal.window.entities.detected.hidden.reappeared.open = { $matched_name } ကို ဖွင့်

journal.window.entities.detected.hide.action = { $facet_name } ထဲတွင် { $entity_name } ကို ဖျောက်

journal.window.entities.detected.hide.done = { $facet_name } ထဲတွင် { $entity_name } ကို ဖျောက်ထားသည်။

journal.window.entities.detected.hide.failed = { $entity_name } ကို ဖျောက်မရပါ။ ဘာမှ မပြောင်းလဲပါ။

journal.window.entities.detected.page.range = { $total_quantity ->
    *[other] ရှာတွေ့သော မှတ်သားထားသည့် အရာ { $total } ခုအနက် { $first }–{ $last } ခု ပြထားသည်
    }

journal.window.entities.detected.unhide.failed = { $entity_name } ကို ပြန်ပြမရပါ။ ဘာမှ မပြောင်းလဲပါ။

journal.window.entities.edit.type.leave.person.warning = လူအမျိုးအစားမှ ပြောင်းလျှင် ဤထည့်သွင်းချက်အတွက် ပြောသူကို အလိုအလျောက် တိုက်ဆိုင်စစ်ဆေးမှုနှင့် ပရိုဖိုင်ပုံအတွက် မျက်နှာ တိုက်ဆိုင်စစ်ဆေးမှု ပိတ်သွားမည်။ လူအမျိုးအစားသို့ ပြန်ပြောင်းလျှင် သိမ်းထားသည့် နမူနာများက သင့်ဂျာနယ်ထဲတွင် ရှိနေမည်။

journal.window.entities.entity.delete.copy.again.if.your.journal.finds.it.again = နောက်မှ ဂျာနယ်က ဤအမည်ကို ပြန်တွေ့လျှင် မှတ်သားထားသည့် အရာအသစ်အဖြစ် ထည့်မည်။

journal.window.entities.entity.delete.copy.again.many.any.of.them.your.journal.finds = နောက်မှ ဂျာနယ်က ၎င်းတို့ထဲမှ တစ်ခုခုကို ပြန်တွေ့လျှင် မှတ်သားထားသည့် အရာအသစ်အဖြစ် ထည့်မည်။

journal.window.entities.entity.delete.copy.back.back = နောက်သို့

journal.window.entities.entity.delete.copy.busy.something.else.is.changing.it.right = အခြားလုပ်ဆောင်မှုတစ်ခုက ဤအရာကို ယခု ပြောင်းလဲနေသည်။ တစ်မိနစ်ကြာလျှင် ထပ်စမ်းပါ။

journal.window.entities.entity.delete.copy.busy.something.else.is.changing.this.right = ယခု အခြားလုပ်ဆောင်မှုတစ်ခုက ပြောင်းနေသဖြင့် ဤတစ်ခုကို မရွှေ့ခဲ့ပါ။ တစ်မိနစ်ကြာလျှင် ထပ်စမ်းပါ။

journal.window.entities.entity.delete.copy.busy.something.else.is.changing.this.right.variant2 = ယခု အခြားလုပ်ဆောင်မှုတစ်ခုက ပြောင်းနေသဖြင့် ဤတစ်ခုကို အပြီးမဖျက်ခဲ့ပါ။ တစ်မိနစ်ကြာလျှင် ထပ်စမ်းပါ။

journal.window.entities.entity.delete.copy.button.delete = ဖျက်

journal.window.entities.entity.delete.copy.cancel.cancel = ပယ်ဖျက်

journal.window.entities.entity.delete.copy.delete.delete = ဖျက်

journal.window.entities.entity.delete.copy.details.its.details.and.version.history = အသေးစိတ်နှင့် ဗားရှင်းမှတ်တမ်း

journal.window.entities.entity.delete.copy.done.done = ပြီးပြီ

journal.window.entities.entity.delete.copy.erase.now.erase.now = ယခု အပြီးဖျက်

journal.window.entities.entity.delete.copy.facet.one.its.place.and.notes.in.facet = ကဏ္ဍ 1 ခုထဲမှ နေရာနှင့် မှတ်စုများ

journal.window.entities.entity.delete.copy.facet.unknown.its.place.and.notes.in.each = ကဏ္ဍတိုင်းထဲမှ နေရာနှင့် မှတ်စုများ

journal.window.entities.entity.delete.copy.gone.it.s.no.longer.in.your = ဤအရာသည် ဂျာနယ်ထဲတွင် မရှိတော့ပါ။

journal.window.entities.entity.delete.copy.last.facet.your.journal.needs.at.least.one = ဂျာနယ်တွင် ရပ်မနားထားသည့် ကဏ္ဍ အနည်းဆုံးတစ်ခု လိုသည်။

journal.window.entities.entity.delete.copy.lead.this.erases.the.entity.s.own = ဤမှတ်သားထားသည့် အရာ၏ အောက်ပါအချက်များကို အပြီးဖျက်မည်

journal.window.entities.entity.delete.copy.lead.this.moves.the.entity.s.own = ဤမှတ်သားထားသည့် အရာ၏ အောက်ပါအချက်များကို ရွှေ့မည်

journal.window.entities.entity.delete.copy.move.to.trash.move.to.trash = အမှိုက်ပုံးသို့ ရွှေ့

journal.window.entities.entity.delete.copy.open.trash.open.trash = အမှိုက်ပုံး ဖွင့်

journal.window.entities.entity.delete.copy.other.this.wasn.t.erased.try.again = အပြီးမဖျက်ခဲ့ပါ။ ထပ်စမ်းပါ။

journal.window.entities.entity.delete.copy.other.this.wasn.t.moved.try.again = မရွှေ့ခဲ့ပါ။ ထပ်စမ်းပါ။

journal.window.entities.entity.delete.copy.own.many.this.erases.each.one.s.own = တစ်ခုစီ၏ အသေးစိတ်၊ ဗားရှင်းမှတ်တမ်း၊ ကဏ္ဍတိုင်းရှိ နေရာနှင့် မှတ်စုများ၊ ဂျာနယ်တွင် ၎င်းတို့၏ အသံများအကြောင်း သိမ်းထားသမျှ ရှိလျှင် အပြီးဖျက်မည်။

journal.window.entities.entity.delete.copy.own.many.this.moves.each.one.s.own = တစ်ခုစီ၏ အသေးစိတ်၊ ဗားရှင်းမှတ်တမ်း၊ ကဏ္ဍတိုင်းရှိ နေရာနှင့် မှတ်စုများ၊ ဂျာနယ်တွင် ၎င်းတို့၏ အသံများအကြောင်း သိမ်းထားသမျှ ရှိလျှင် ရွှေ့မည်။

journal.window.entities.entity.delete.copy.principal.this.is.you.so.it.can = ဤသူသည် သင်ဖြစ်ပြီး သင့်ကိုယ်ပိုင် မှတ်သားထားသည့် အရာကို ဖျက်မရပါ။

journal.window.entities.entity.delete.copy.reach.it.leaves.your.journal.now.and = ဤမှတ်သားထားသည့် အရာသည် ယခု ဂျာနယ်မှ ထွက်ပြီး ပြန်လည်ရယူ၍ မရပါ။

journal.window.entities.entity.delete.copy.reach.it.leaves.your.journal.now.and.variant2 = ဤမှတ်သားထားသည့် အရာသည် ယခု ဂျာနယ်မှ ထွက်ပြီး အမှိုက်ပုံးထဲတွင် အပြီးဖျက်ရန် စောင့်မည်။ ထိုအချိန်အထိ ပြန်လည်ရယူနိုင်သည်။

journal.window.entities.entity.delete.copy.reach.many.they.leave.your.journal.now.and = ဂျာနယ်မှ ယခု ဖယ်ရှားမည်။ ပြန်လည်ရယူ၍ မရပါ။

journal.window.entities.entity.delete.copy.reach.many.they.leave.your.journal.now.and.variant2 = ယခု ဂျာနယ်ထဲမှ ဖယ်ပြီး အမှိုက်ပုံးထဲ ထားမည်။ ထို့နောက် အပြီးဖျက်မည်။ ထိုအချိန်မတိုင်မီ တစ်ခုစီကို ပြန်လည်ရယူနိုင်သည်။

journal.window.entities.entity.delete.copy.record.damaged.your.journal.couldn.t.update.its = မှတ်သားထားသည့် အရာများစာရင်းကို ဂျာနယ်က အပ်ဒိတ်လုပ်မရပါ။ ဘာမှ မရွှေ့ခဲ့ပါ။

journal.window.entities.entity.delete.copy.record.damaged.your.journal.couldn.t.update.its.variant2 = မှတ်သားထားသည့် အရာများစာရင်းကို ဂျာနယ်က အပ်ဒိတ်လုပ်မရပါ။ ဘာမှ အပြီးမဖျက်ခဲ့ပါ။

journal.window.entities.entity.delete.copy.record.damaged.your.journal.couldn.t.update.its.variant3 = မှတ်သားထားသည့် အရာများစာရင်းကို ဂျာနယ်က အပ်ဒိတ်လုပ်မရသဖြင့် ဤအရာကို မရွှေ့ခဲ့ပါ။

journal.window.entities.entity.delete.copy.record.damaged.your.journal.couldn.t.update.its.variant4 = မှတ်သားထားသည့် အရာများစာရင်းကို ဂျာနယ်က အပ်ဒိတ်လုပ်မရသဖြင့် ဤအရာကို အပြီးမဖျက်ခဲ့ပါ။

journal.window.entities.entity.delete.copy.recover.recover = ပြန်လည်ရယူ

journal.window.entities.entity.delete.copy.select.all.page.select.all.on.this.page = ဤစာမျက်နှာပေါ်တွင် အားလုံး ရွေး

journal.window.entities.entity.delete.copy.select.all.select.all = အားလုံး ရွေး

journal.window.entities.entity.delete.copy.select.select = ရွေး

journal.window.entities.entity.delete.copy.stays.many.transcripts.summaries.and.activities.elsewhere.in = ဂျာနယ်အခြားနေရာရှိ အသံမှ ကူးထားသည့်စာများ၊ အနှစ်ချုပ်နှင့် လုပ်ဆောင်ချက်များကို အပြီးမဖျက်ပါ။ ၎င်းတို့အကြောင်း ပါနေနိုင်သေးသည်။

journal.window.entities.entity.delete.copy.stays.many.transcripts.summaries.and.activities.elsewhere.in.variant2 = ဂျာနယ်အခြားနေရာရှိ အသံမှ ကူးထားသည့်စာများ၊ အနှစ်ချုပ်နှင့် လုပ်ဆောင်ချက်များ မူလနေရာတွင် ရှိမည်။ ၎င်းတို့အကြောင်း ပါနေနိုင်သေးသည်။

journal.window.entities.entity.delete.copy.stays.transcripts.summaries.and.activities.elsewhere.in = ဂျာနယ်အခြားနေရာရှိ အသံမှ ကူးထားသည့်စာများ၊ အနှစ်ချုပ်နှင့် လုပ်ဆောင်ချက်များကို အပြီးမဖျက်ပါ။ ဤအမည် ပါနေနိုင်သေးသည်။

journal.window.entities.entity.delete.copy.stays.transcripts.summaries.and.activities.elsewhere.in.variant2 = ဂျာနယ်၏ အခြားနေရာများရှိ အသံမှ ကူးထားသည့်စာများ၊ အနှစ်ချုပ်များနှင့် လုပ်ဆောင်ချက်များ မူလနေရာတွင် ဆက်ရှိမည်။ ဤအမည် ပါနေနိုင်သေးသည်။

journal.window.entities.entity.delete.copy.voice.unknown.what.your.journal.keeps.about.its = သိမ်းထားသည့် အသံ၊ ရှိလျှင်

journal.window.entities.entity.delete.copy.voice.what.your.journal.keeps.about.its = သိမ်းထားသည့် အသံ

journal.window.entities.faces.chosen.alt = { $entity_name } ၏ ပရိုဖိုင်ပုံ

journal.window.entities.faces.confirmed.lede = { $entity_name } အတွက် ဤပရိုဖိုင်ပုံကို ရွေးထားသည်။

journal.window.entities.faces.dismissed.lede = { $entity_name } အတွက် ပရိုဖိုင်ပုံ မရွေးထားပါ။ { $entity_name } ဖြစ်နိုင်သည့် အခြားမျက်နှာများ တွေ့လာလျှင် ဤနေရာတွင် ပေါ်လာနိုင်သည်။

journal.window.entities.faces.done.chosen = { $entity_name } အတွက် ပရိုဖိုင်ပုံ သိမ်းပြီး။

journal.window.entities.faces.done.dismissed = { $entity_name } အတွက် ပရိုဖိုင်ပုံ မရှိပါ။

journal.window.entities.faces.done.rejected = အိုကေ၊ ဤပုံက { $entity_name } မဟုတ်ပါ။

journal.window.entities.faces.face.alt = { $day } အစည်းအဝေးမှ { $entity_name } ဖြစ်နိုင်သည့် မျက်နှာ

journal.window.entities.faces.facet.hint = { $entity_name } အတွက် ပရိုဖိုင်ပုံ ရွေး

journal.window.entities.faces.from.day = { $day } အစည်းအဝေးမှ

journal.window.entities.faces.from.photo.day = { $day } ရက်က ဓာတ်ပုံမှ

journal.window.entities.faces.meeting.alt.photos = { $day } အစည်းအဝေးမှ { $entity_name } ဖြစ်နိုင်သည့် ပရိုဖိုင်ပုံ

journal.window.entities.faces.not.them = { $entity_name } မဟုတ်

journal.window.entities.faces.photo.alt = { $day } ရက်က ဓာတ်ပုံမှ { $entity_name } ဖြစ်နိုင်သည့် ပရိုဖိုင်ပုံ

journal.window.entities.faces.possible.lede = သင့်အစည်းအဝေးများမှ ဤမျက်နှာများက { $entity_name } ဖြစ်နိုင်သည်။ တစ်ပုံကို မရွေးမချင်း မည်သည့်ပုံကိုမျှ အသုံးမပြုပါ။

journal.window.entities.faces.possible.lede.photos = အစည်းအဝေးများ သို့မဟုတ် ဓာတ်ပုံများမှ ဤပရိုဖိုင်ပုံများက { $entity_name } ဖြစ်နိုင်သည်။ တစ်ပုံကို မရွေးမချင်း မည်သည့်ပုံကိုမျှ အသုံးမပြုပါ။

journal.window.entities.faces.possible.title = { $entity_name } အတွက် ပရိုဖိုင်ပုံ ရွေး

journal.window.entities.faces.suggested.title = ဤပုံထဲရှိသူသည် { $entity_name } ဖြစ်ပါသလား။

journal.window.entities.faces.unconfirmed.alt = အစည်းအဝေးတစ်ခုမှ { $entity_name } ဖြစ်နိုင်သည့် မျက်နှာ၊ အတည်မပြုရသေးပါ

journal.window.entities.faces.unconfirmed.alt.photos = အစည်းအဝေး သို့မဟုတ် ဓာတ်ပုံမှ { $entity_name } ဖြစ်နိုင်သည့် ပရိုဖိုင်ပုံ၊ အတည်မပြုရသေးပါ

journal.window.entities.facet.detach.confirm = { $entity_name } ကို { $facet_name } မှ ချန်ထားမည်လား။ ဂျာနယ်ထဲမှ မည်သည့်အရာမျှ မထွက်ပါ။ { $entity_name } ကို အချိန်မရွေး ပြန်ထည့်နိုင်သည်။

journal.window.entities.facet.detach.confirm.many = { $total_quantity ->
        *[other] မှတ်သားထားသည့် အရာ { $total } ခုကို { $facet_name } မှ ချန်ထားမည်လား။ ဂျာနယ်ထဲမှ မည်သည့်အရာမျှ မထွက်ပါ။ အချိန်မရွေး ပြန်ထည့်နိုင်သည်။
    }

journal.window.entities.facet.detach.done = { $facet_name } မှ ချန်ထားပြီး။ { $entity_name } သည် သင့်ဂျာနယ်ထဲတွင် ရှိနေသေးသည်။

journal.window.entities.facet.detach.set.done = { $total_quantity ->
        *[other] မှတ်သားထားသည့် အရာ { $total } ခုကို { $facet_name } မှ ချန်ထားပြီး။ ဂျာနယ်ထဲမှ မည်သည့်အရာမျှ မထွက်ခဲ့ပါ။
    }

journal.window.entities.facet.detach.set.none = ၎င်းတို့ထဲမှ မည်သည့်အရာကိုမျှ { $facet_name } မှ ချန်ထားမရပါ။

journal.window.entities.facet.detach.set.part = { $total_quantity ->
        *[other] မှတ်သားထားသည့် အရာ { $total } ခုအနက် { $done } ခုကို { $facet_name } မှ ချန်ထားပြီး။
    }

journal.window.entities.facet.detach.set.still = { $remaining_quantity ->
        *[other] { $remaining } ခု မပြောင်းလဲဘဲ ရွေးထားဆဲဖြစ်သဖြင့် ထပ်စမ်းနိုင်သည်။
    }

journal.window.entities.facet.empty.heading = { $facet_name } ထဲတွင် ဘာမှမရှိသေးပါ။

journal.window.entities.facet.membership.list = { $leading_facets } နှင့် { $final_facet } ထဲတွင်

journal.window.entities.facet.membership.single = { $facet_name } ထဲတွင်

journal.window.entities.field.label.alternative.names.akas = အခြားခေါ်အမည်များ (AKAs)

journal.window.entities.field.label.description = ဖော်ပြချက်

journal.window.entities.field.label.name = အမည်

journal.window.entities.field.label.type = အမျိုးအစား

journal.window.entities.field.placeholder.alias1.alias2.alias3 = အခြားအမည် 1၊ အခြားအမည် 2၊ အခြားအမည် 3

journal.window.entities.field.placeholder.e.g.lead.engineer.on.the = ဥပမာ ပရောဂျက်၏ ဦးဆောင်အင်ဂျင်နီယာ၊ အရောင်းအတွက် အဓိကဆက်သွယ်ရသူ…

journal.window.entities.field.placeholder.enter.description = ဖော်ပြချက် ထည့်…

journal.window.entities.field.placeholder.search.entities = မှတ်သားထားသည့် အရာများကို ရှာဖွေ…

journal.window.entities.field.placeholder.type.a.name.to.find.it = ရှာရန် အမည်ရိုက်ထည့်ပါ

journal.window.entities.folder.all = အားလုံး

journal.window.entities.folder.companies = အဖွဲ့အစည်းများ

journal.window.entities.folder.duplicates = ထပ်နေသည့်အရာ ဖြစ်နိုင်ခြေများ

journal.window.entities.folder.hidden = ဖျောက်ထားသည်

journal.window.entities.folder.other = အခြား

journal.window.entities.folder.people = လူများ

journal.window.entities.folder.projects = ပရောဂျက်များ

journal.window.entities.folder.places = နေရာများ

journal.window.entities.places.folder.note = သင့်ဂျာနယ်တွင် ပါလာသည့် နေရာများ ဖြစ်သည်။ ထိုနေရာတွင် သင်ရှိခဲ့ခြင်း ရှိ၊ မရှိနှင့် မသက်ဆိုင်ပါ။

journal.window.entities.connections.came.up.word = တူညီသည့် ထည့်သွင်းချက်များတွင်

journal.window.entities.connections.came.up.you = သင်ပါဝင်သည့် ထည့်သွင်းချက်များတွင်

journal.window.entities.connections.came.up.disclosure = { $names_quantity ->
   *[other] တူညီသည့် ထည့်သွင်းချက်များတွင် ပါလာသည့် အမည် { $names } ခု
}

journal.window.entities.folder.tools = ကိရိယာများ

journal.window.entities.heading.couldn.t.load.entities = မှတ်သားထားသည့် အရာများကို ဖွင့်မရပါ

journal.window.entities.heading.that.search.couldn.t.be.run = ရှာဖွေမှု မလုပ်ဆောင်နိုင်ပါ

journal.window.entities.heading.this.entity.couldn.t.be.loaded = ဤမှတ်သားထားသည့် အရာကို ဖွင့်မရပါ

journal.window.entities.hide.already.absent.count = { $existing_quantity ->
    *[other] { $existing } ခု ဖျောက်ထားပြီးသား သို့မဟုတ် မရှိတော့ပါ။
    }

journal.window.entities.hide.detail.action.help = { $action_start }ဖျောက်{ $action_end }{ $description_start }လိုက်လျှင် ဤမှတ်သားထားသည့် အရာကို ဖျောက်ထားသည့်စာရင်းထဲ ရွှေ့သွားပြီး ထိုနေရာမှ ပြန်ပြနိုင်သည်။ သိမ်းထားသည့် မှတ်စုများနှင့် ကဏ္ဍများရှိ အမည်တွေ့ရှိချက်များကို ရှာဖွေမှုမှ ဖယ်ရှားမည်။ ချိတ်ဆက်ထားသည့် အေးဂျင့်များလည်း ၎င်းတို့ကို ရယူမရတော့ပါ။{ $description_end }

journal.window.entities.hide.done.count = { $hidden_quantity ->
    *[other] မှတ်သားထားသည့် အရာ { $hidden } ခုကို ဖျောက်ပြီး။
    }

journal.window.entities.hide.partial = { $remaining_quantity ->
    *[other] { $total_quantity ->
        *[other] { $total }
        } ခုအနက် { $hidden_quantity ->
        *[other] { $hidden }
        } ခုကို ဖျောက်ပြီး။ ကျန်အရာများကို မဖျောက်ရသေးပါ။
    }

journal.window.entities.hide.paused.records = { $records_quantity ->
    *[other] သင့်ဂျာနယ်ထဲတွင် သိမ်းထားသည့် အချက်အလက် { $records } ခုကို ဖတ်မရသဖြင့် ဖျောက်ခြင်းကို ခဏရပ်ထားသည် ({ $paths })။
    }

journal.window.entities.hide.progress = { $done_quantity ->
    *[other] ဖျောက်နေသည်… { $total_quantity ->
        *[other] { $total }
        } ခုအနက် { $done } ခု
    }

journal.window.entities.hide.record.error = သင့်ဂျာနယ်ထဲတွင် သိမ်းထားသည့် အချက်အလက်တစ်ခုကို ဖတ်မရသဖြင့် ဖျောက်မရပါ ({ $record_detail })။

journal.window.entities.hide.selection.count = { $selected_quantity ->
    *[other] { $selected } ခု ဖျောက်
    }

journal.window.entities.hide.selection.progress = { $done_quantity ->
    *[other] ဖျောက်နေသည်… { $total_quantity ->
        *[other] { $total }
        } ခုအနက် { $done } ခု
    }

journal.window.entities.hide.undo.done = { $restored_quantity ->
    *[other] မှတ်သားထားသည့် အရာ { $restored } ခု ပြန်ထားပြီး။
    }

journal.window.entities.hide.undo.partial = { $failed_quantity ->
    *[other] { $total_quantity ->
        *[other] { $total }
        } ခုအနက် { $restored_quantity ->
        *[other] { $restored }
        } ခု ပြန်ထားပြီး။ { $failed } ခုကို ပြန်ထားမရပါ။ ဖျောက်ထားသည့်စာရင်းတွင် ရှိနေသေးသည်။
    }

journal.window.entities.hide.undo.progress = { $restored_quantity ->
    *[other] ပြန်ထားနေသည်… { $total_quantity ->
        *[other] { $total }
        } ခုအနက် { $restored } ခု
    }

journal.window.entities.hide.undo.records.missing.one.entity = { $records_quantity ->
        *[other] သင့်ဂျာနယ်ထဲတွင် သိမ်းထားသည့် အချက်အလက် { $records } ခု ဖတ်မရသဖြင့် ကဏ္ဍအချို့ ပြန်မပါလာနိုင်ပါ ({ $paths })။
    }

journal.window.entities.hide.undo.records.missing.several.entities = { $records_quantity ->
    *[other] သင့်ဂျာနယ်ထဲတွင် သိမ်းထားသည့် အချက်အလက် { $records } ခု ဖတ်မရသဖြင့် ပြန်ပေါ်လာသည့် အရာအချို့တွင် ကဏ္ဍအားလုံး မပါလာနိုင်ပါ ({ $paths })။
    }

journal.window.entities.hide.undo.stopped = { $restored_quantity ->
    *[other] { $total_quantity ->
        *[other] { $total }
        } ခုအနက် { $restored } ခု ပြန်ထားပြီးမှ ပြန်ရုပ်သိမ်းမှု ရပ်သွားသည်။ ကျန်အရာများ ဖျောက်ထားသည့်စာရင်းတွင် ရှိနေသေးသည်။
    }

journal.window.entities.link.label.back.to.entities = ← မှတ်သားထားသည့် အရာများဆီ ပြန်သွား

journal.window.entities.link.label.edit = ပြင်

journal.window.entities.link.label.in.all.facets = ကဏ္ဍအားလုံးထဲတွင် →

journal.window.entities.list.heading.facet = { $facet_name } ထဲမှ မှတ်သားထားသည့် အရာများ

journal.window.entities.list.last.mentioned.short.day = နောက်ဆုံး ထည့်ပြောခဲ့ချိန် — { $day }

journal.window.entities.list.page.range = { $total } ခုအနက် { $first }–{ $last }

journal.window.entities.list.results.count = { $matched_quantity ->
    *[other] မှတ်သားထားသည့် အရာ { $total_quantity ->
        *[other] { $total }
        } ခုအနက် { $matched } ခု
    }

journal.window.entities.list.select.all.count = { $total_quantity ->
    *[other] { $total } ခုလုံး ရွေး
    }

journal.window.entities.list.selected.count = {
    $selected_quantity ->
    *[other] {
        $total_quantity ->
        *[other] { $total } ခုအနက် { $selected } ခု ရွေးထားသည်
    }
}

journal.window.entities.list.sort.name = အမည်အလိုက်

journal.window.entities.list.sort.recent = လတ်တလော

journal.window.entities.list.sort.type = အမျိုးအစားအလိုက်

journal.window.entities.merge.confirm.none = ပေါင်းစည်း

journal.window.entities.merge.confirm.selection = { $selected_quantity ->
    *[other] { $selected } ခု ပေါင်းစည်း
    }

journal.window.entities.merge.evidence.meeting.photos = အစည်းအဝေး ဓာတ်ပုံများအရ ဤလူများက တစ်ဦးတည်း ဖြစ်နိုင်သည်။

journal.window.entities.merge.evidence.name.variant = အမည်နှစ်ခု ဆင်တူသည်

journal.window.entities.merge.evidence.same.email = နှစ်ခုလုံးတွင် အီးမေးလ်လိပ်စာ တူနေသည်

journal.window.entities.merge.evidence.shared.alias = နှစ်ခုလုံးကို အမည်တူဖြင့် သိထားသည်

journal.window.entities.merge.keep.done = { $total_quantity ->
    *[other] { $total } တွဲကို သီးခြားစီ ထားပြီး။
    }

journal.window.entities.merge.keep.none = သီးခြားစီ ထား

journal.window.entities.merge.keep.partial = { $failed_quantity ->
    *[other] { $total_quantity ->
        *[other] { $total } တွဲ
        } အနက် { $processed_quantity ->
        *[other] { $processed }
        } တွဲကို သီးခြားစီ ထားပြီး။ { $failed } တွဲ စာရင်းတွင် ရှိနေသေးသည်။
    }

journal.window.entities.merge.keep.selection = { $selected_quantity ->
    *[other] { $selected } တွဲကို သီးခြားစီ ထား
    }

journal.window.entities.merge.merge.done = { $total_quantity ->
    *[other] { $total } တွဲ ပေါင်းစည်းပြီး။
    }

journal.window.entities.merge.merge.partial = { $failed_quantity ->
    *[other] { $total_quantity ->
        *[other] { $total } တွဲ
        } အနက် { $processed_quantity ->
        *[other] { $processed }
        } တွဲ ပေါင်းစည်းပြီး။ { $failed } တွဲ ပေါင်းစည်းမရပါ။
    }

journal.window.entities.merge.pair.confirm.aria = { $pairs_quantity ->
    *[other] { $pairs } တွဲ ပေါင်းစည်းမည်လား။
    }

journal.window.entities.merge.pair.confirm.heading = { $pairs_quantity ->
    *[other] { $pairs } တွဲ ပေါင်းစည်းမည်လား။
    }

journal.window.entities.merge.preview.direction = { $source_name } ကို { $target_name } ထဲ ပေါင်းစည်းမည်

journal.window.entities.merge.preview.direction.keep.aka = { $source_name } ကို { $target_name } ထဲ ပေါင်းစည်းမည် · "{ $source_name }" ကို အခြားခေါ်အမည်အဖြစ် ဆက်ထားမည်

journal.window.entities.merge.preview.failed = ပေါင်းစည်းမှု အစမ်းကြည့်ချက်ကို ဖွင့်၍ မရပါ။ ဘာမှ မပြောင်းလဲခဲ့ပါ။

journal.window.entities.merge.progress = { $done_quantity ->
    *[other] ပေါင်းစည်းနေသည်… { $total_quantity ->
        *[other] { $total }
        } ခုအနက် { $done } ခု
    }

journal.window.entities.merge.progress.initial = { $total_quantity ->
    *[other] ပေါင်းစည်းနေသည်… { $total } ခုအနက် 0 ခု
    }

journal.window.entities.merge.unmerged.pair.count = { $pairs_quantity ->
    *[other] နောက်ထပ် { $pairs } တွဲကို ပေါင်းစည်းခြင်းမရှိဘဲ စာရင်းမှ ဖယ်မည်။ တစ်တွဲစီတွင် အထက်တွင် ပေါင်းစည်းရာ၌ ပါသွားသည့် မှတ်သားထားသည့် အရာတစ်ခုစီ ပါဝင်သည်။
    }

journal.window.entities.message.it.may.already.be.back.in = ဤအရာသည် ဂျာနယ်ထဲ ပြန်ရောက်နေပြီ ဖြစ်နိုင်သည်။ စာမျက်နှာ ပြန်တင်ပြီး စစ်ဆေးပါ။

journal.window.entities.message.it.may.already.be.erased.reload = ဤအရာကို အပြီးဖျက်ပြီး ဖြစ်နိုင်သည်။ စာမျက်နှာ ပြန်တင်ပြီး စစ်ဆေးပါ။

journal.window.entities.message.it.may.already.be.in.the = ဤအရာသည် အမှိုက်ပုံးထဲ ရောက်နေပြီ ဖြစ်နိုင်သည်။ စာမျက်နှာ ပြန်တင်ပြီး စစ်ဆေးပါ။

journal.window.entities.message.it.s.back.in.your.journal = ဂျာနယ်ထဲ ပြန်ရောက်ပြီ။

journal.window.entities.message.it.s.in.the.trash.you = ဤအရာသည် အမှိုက်ပုံးထဲတွင် ရှိသည်။ ထိုနေရာမှ ထပ်စမ်းနိုင်သည်။

journal.window.entities.message.it.s.still.in.the.trash = အမှိုက်ပုံးထဲတွင် ရှိနေဆဲဖြစ်သည်။ ထိုနေရာမှ ထပ်စမ်းနိုင်သည်။

journal.window.entities.message.it.s.still.in.your.journal = သင့်ဂျာနယ်ထဲတွင် ရှိနေသေးသည်။

journal.window.entities.message.they.may.already.be.back.in = ဂျာနယ်ထဲ ပြန်ရောက်နေပြီ ဖြစ်နိုင်သည်။ စာမျက်နှာ ပြန်တင်ပြီး စစ်ဆေးပါ။

journal.window.entities.message.they.may.already.be.erased.reload = အပြီးဖျက်ပြီး ဖြစ်နိုင်သည်။ စာမျက်နှာ ပြန်တင်ပြီး စစ်ဆေးပါ။

journal.window.entities.message.they.may.already.be.in.the = အမှိုက်ပုံးထဲ ရောက်နေပြီ ဖြစ်နိုင်သည်။ စာမျက်နှာ ပြန်တင်ပြီး စစ်ဆေးပါ။

journal.window.entities.message.they.re.back.in.your.journal = ဂျာနယ်ထဲ ပြန်ရောက်ပြီ။

journal.window.entities.message.they.re.still.in.the.trash = အမှိုက်ပုံးထဲတွင် ရှိနေဆဲဖြစ်သည်။ ထိုနေရာမှ ထပ်စမ်းနိုင်သည်။

journal.window.entities.notes.count = { $notes_quantity ->
    *[other] မှတ်စု { $notes } ခု
    }

journal.window.entities.notes.none = မှတ်စု မရှိပါ

journal.window.entities.observation.coverage = { $observations_quantity ->
   *[other] { $days_quantity ->
       *[other] { $days } ရက်
    } အတွင်း မှတ်စု { $observations } ခု
    }

journal.window.entities.observation.disclosure = { $visible_quantity ->
   *[other] မှတ်စု { $total_quantity ->
       *[other] { $total } ခု
    } အနက် နောက်ဆုံး { $visible } ခုကို ပြထားသည်
    }

journal.window.entities.observation.grid.count = { $quantity ->
   *[other] မှတ်စု { $count } ခု
    }

journal.window.entities.observation.latest.day = နောက်ဆုံးရက် — { $day }

journal.window.entities.observation.none.with.entity = ဤနေရာတွင် { $entity_name } အကြောင်း မှတ်စု မရှိသေးပါ။

journal.window.entities.observation.range = { $start_day } – { $end_day }

journal.window.entities.observation.show.all = { $observations_quantity ->
   *[other] မှတ်စု { $observations } ခုလုံး ပြ
    }

journal.window.entities.response.type.choices = { $choices } သို့မဟုတ် { $last } ကို ရွေးပါ။

journal.window.entities.response.alias.conflict = အခြားခေါ်အမည် "{ $alias }" သည် မှတ်သားထားသည့် အရာ "{ $conflicting_name }" နှင့် တိုက်ဆိုင်နေသည်။

journal.window.entities.response.alias.conflict.rename = အခြားခေါ်အမည် "{ $alias }" သည် မှတ်သားထားသည့် အရာ "{ $conflicting_name }" နှင့် တိုက်ဆိုင်နေသည်

journal.window.entities.response.ambiguity.dismiss.status = { $ambiguity_status } အခြေအနေဖြစ်နေသည့် မသေချာသော ကိုက်ညီချက်ကို ပိတ်မရပါ။

journal.window.entities.response.ambiguity.file.corrupt = မသေချာသော ကိုက်ညီချက်ဖိုင် { $file_path } ထဲတွင် ပျက်စီးနေသည့် အချက်အလက်တစ်ကြောင်း ပါသည်။

journal.window.entities.response.candidate.facet.already.exists = ကဏ္ဍ "{ $facet }" ရှိပြီးသား ဖြစ်သည်

journal.window.entities.response.candidate.facet.candidate.accept.failed = ရွေးစရာကို လက်ခံမရပါ

journal.window.entities.response.candidate.facet.candidate.dismiss.failed = ရွေးစရာကို ပိတ်မရပါ

journal.window.entities.response.candidate.facet.candidate.read.failed = ရွေးစရာကို ဖတ်မရပါ

journal.window.entities.response.candidate.facet.facet.creation.failed = ကဏ္ဍကို ဖန်တီးမရပါ

journal.window.entities.response.candidate.facet.facet.lookup.failed = ကဏ္ဍကို ရှာမရပါ

journal.window.entities.response.candidate.facet.slug.invalid = ကဏ္ဍအမည် "{ $facet }" မမှန်ပါ။ စာလုံးအသေးဖြင့် ရေးပြီး အက္ခရာဖြင့် စရမည်။ အက္ခရာ၊ ဂဏန်း၊ တုံးတို သို့မဟုတ် အောက်မျဉ်းများသာ ပါနိုင်သည်။

journal.window.entities.response.candidate.not.found = ရွေးစရာကို ရှာမတွေ့ပါ

journal.window.entities.response.candidate.record.missing = ပေါင်းစည်းရန် ရွေးစရာနှင့် ကိုက်ညီသည့် အသုံးပြုဆဲ အချက်အလက် မရှိပါ

journal.window.entities.response.candidate.status.accept = အခြေအနေ{ $slot1 }{ $status } ဖြစ်နေသည့် ရွေးစရာကို လက်ခံမရပါ

journal.window.entities.response.candidate.status.dismiss = အခြေအနေ{ $slot1 }{ $status } ဖြစ်နေသည့် ရွေးစရာကို ပိတ်မရပါ

journal.window.entities.response.candidate.status.preview = အခြေအနေ{ $slot1 }{ $status } ဖြစ်နေသည့် ရွေးစရာကို အစမ်းကြည့်မရပါ

journal.window.entities.response.delete.refusal.ambiguities.unreadable = ဂျာနယ်ထဲမှ မသေချာသော ကိုက်ညီချက်များကို ဖတ်မရပါ

journal.window.entities.response.delete.refusal.bad.request = ထိုဖျက်ရန် တောင်းဆိုချက်ကို ဖတ်မရပါ

journal.window.entities.response.delete.refusal.busy = ဂျာနယ် အလုပ်များနေသည်။ ခဏနေမှ ထပ်စမ်းပါ

journal.window.entities.response.delete.refusal.failed = ဂျာနယ်က ဤအရာကို အမှိုက်ပုံးထဲ ရွှေ့မရပါ

journal.window.entities.response.delete.refusal.gone = ထိုမှတ်သားထားသည့် အရာက ဂျာနယ်ထဲတွင် မရှိပါ

journal.window.entities.response.delete.refusal.link.unreadable = ကဏ္ဍဆက်စပ်မှုတစ်ခုကို ဖတ်မရပါ

journal.window.entities.response.delete.refusal.principal = ကိုယ်တိုင်ကို ဖျက်မရပါ

journal.window.entities.response.delete.refusal.record.damaged = ဂျာနယ်တွင် ဖျက်ထားသည့် မှတ်သားထားသည့် အရာများစာရင်းကို အပ်ဒိတ်လုပ်မရပါ

journal.window.entities.response.detail.access.denied = ဝင်ရောက်အသုံးပြုခွင့် မရှိပါ

journal.window.entities.response.detail.after.id.and.offset.cannot.be.used.together = { $slot1 } နှင့် offset ကို အတူ သုံးမရပါ

journal.window.entities.response.detail.after.id.must.be.a.non.negative.integer = { $slot1 } သည် အနုတ်မပါသည့် ကိန်းပြည့် ဖြစ်ရမည်

journal.window.entities.response.detail.aka.is.required = aka လိုအပ်သည်

journal.window.entities.response.detail.ambiguity.dismiss.failed = မသေချာသော ကိုက်ညီချက်ကို ပိတ်မရပါ

journal.window.entities.response.detail.ambiguity.id.is.required = { $slot1 } လိုအပ်သည်

journal.window.entities.response.detail.ambiguity.not.found = မသေချာသော ကိုက်ညီချက်ကို ရှာမတွေ့ပါ

journal.window.entities.response.detail.ambiguity.read.failed = မသေချာသော ကိုက်ညီချက်ကို ဖတ်မရပါ

journal.window.entities.response.detail.ambiguity.resolve.failed = မသေချာသော ကိုက်ညီချက်ကို ဖြေရှင်းမရပါ

journal.window.entities.response.detail.batch.block.failed = တစ်စုလုံး ပိတ်ဆို့မရပါ

journal.window.entities.response.detail.batch.unblock.failed = တစ်စုလုံး ပိတ်ဆို့မှု ဖြုတ်မရပါ

journal.window.entities.response.detail.body.is.not.valid.json = အဓိကစာသားက တရားဝင် { $slot1 } မဟုတ်ပါ

journal.window.entities.response.detail.body.must.be.a.json.object = တောင်းဆိုချက်ကို { $slot1 } object ပုံစံဖြင့် ပေးရမည်

journal.window.entities.response.detail.candidate.read.failed = ရွေးစရာကို ဖတ်မရပါ

journal.window.entities.response.detail.content.is.required = content လိုအပ်သည်

journal.window.entities.response.detail.couldn.t.hide.entity = မှတ်သားထားသည့် အရာကို ဖျောက်မရပါ

journal.window.entities.response.detail.couldn.t.unhide.entity = မှတ်သားထားသည့် အရာကို ပြန်ပြမရပါ

journal.window.entities.response.detail.day.is.required = day လိုအပ်သည်

journal.window.entities.response.detail.description.is.required = description လိုအပ်သည်

journal.window.entities.response.detail.detected.entity.activity.is.unavailable = တွေ့ရှိသော မှတ်သားထားသည့် အရာ၏ လုပ်ဆောင်ချက် မရနိုင်ပါ

journal.window.entities.response.detail.detected.entity.not.found = တွေ့ရှိသော မှတ်သားထားသည့် အရာကို ရှာမတွေ့ပါ

journal.window.entities.response.detail.detected.entity.save.failed = တွေ့ရှိသော မှတ်သားထားသည့် အရာကို သိမ်းမရပါ

journal.window.entities.response.detail.detected.entity.update.failed = တွေ့ရှိသော မှတ်သားထားသည့် အရာကို အပ်ဒိတ်လုပ်မရပါ

journal.window.entities.response.detail.detected.read.failed = တွေ့ရှိချက်ကို ဖတ်မရပါ

journal.window.entities.response.detail.detections.can.t.be.shown.here.which.names.are = မည်သည့်အမည်များ ဖျောက်ထားသည်ကို ဖတ်မရသဖြင့် တွေ့ရှိချက်များကို ဤနေရာတွင် ပြမရပါ

journal.window.entities.response.detail.entity.alias.update.failed = မှတ်သားထားသည့် အရာ၏ အခြားခေါ်အမည်ကို အပ်ဒိတ်လုပ်မရပါ

journal.window.entities.response.detail.entity.already.exists = မှတ်သားထားသည့် အရာ ရှိပြီးသား ဖြစ်သည်

journal.window.entities.response.detail.entity.already.exists.in.destination.facet.use.merge.to = မှတ်သားထားသည့် အရာသည် ရွှေ့မည့် ကဏ္ဍတွင် ရှိပြီးသား ဖြစ်သည်။ ပေါင်းရန် { $slot1 } သုံးပါ။

journal.window.entities.response.detail.entity.busy = မှတ်သားထားသည့် အရာကို အခြားလုပ်ဆောင်မှုက ပြောင်းနေသည်

journal.window.entities.response.detail.entity.create.failed = မှတ်သားထားသည့် အရာကို ဖန်တီးမရပါ

journal.window.entities.response.detail.entity.data.directory.not.found.in.source.facet = မူလကဏ္ဍထဲတွင် မှတ်သားထားသည့် အရာ၏ ဒေတာဖိုင်လမ်းညွှန်ကို ရှာမတွေ့ပါ။

journal.window.entities.response.detail.entity.description.update.failed = မှတ်သားထားသည့် အရာ၏ ဖော်ပြချက်ကို အပ်ဒိတ်လုပ်မရပါ

journal.window.entities.response.detail.entity.detach.failed = ဤမှတ်သားထားသည့် အရာကို ချန်ထားမရပါ

journal.window.entities.response.detail.entity.hidden = မှတ်သားထားသည့် အရာကို ဖျောက်ထားသည်

journal.window.entities.response.detail.entity.id.is.required = { $slot1 } လိုအပ်သည်

journal.window.entities.response.detail.entity.is.required = entity လိုအပ်သည်

journal.window.entities.response.detail.entity.move.failed = မှတ်သားထားသည့် အရာကို ရွှေ့မရပါ

journal.window.entities.response.detail.entity.name.is.invalid = မှတ်သားထားသည့် အရာ၏ အမည် မမှန်ပါ

journal.window.entities.response.detail.entity.not.found = မှတ်သားထားသည့် အရာကို ရှာမတွေ့ပါ

journal.window.entities.response.detail.entity.not.found.in.facet = ကဏ္ဍထဲတွင် မှတ်သားထားသည့် အရာကို ရှာမတွေ့ပါ

journal.window.entities.response.detail.entity.not.found.variant2 = မှတ်သားထားသည့် အရာကို ရှာမတွေ့ပါ

journal.window.entities.response.detail.entity.read.failed = မှတ်သားထားသည့် အရာကို ဖတ်မရပါ

journal.window.entities.response.detail.entity.restore.failed = မှတ်သားထားသည့် အရာကို ပြန်ယူမရပါ

journal.window.entities.response.detail.entity.search.index.is.busy = မှတ်သားထားသည့် အရာများ၏ ရှာဖွေမှုအညွှန်း အလုပ်များနေသည်

journal.window.entities.response.detail.entity.search.index.is.stale = မှတ်သားထားသည့် အရာများ၏ ရှာဖွေအညွှန်း ဟောင်းနေသည်

journal.window.entities.response.detail.entity.search.index.is.unavailable = မှတ်သားထားသည့် အရာများ၏ ရှာဖွေမှုအညွှန်း မရနိုင်ပါ

journal.window.entities.response.detail.entity.update.failed = မှတ်သားထားသည့် အရာကို အပ်ဒိတ်လုပ်မရပါ

journal.window.entities.response.detail.entity.with.this.name.already.exists.in.facet = ဤအမည်နှင့် မှတ်သားထားသည့် အရာ ကဏ္ဍထဲတွင် ရှိပြီးသား ဖြစ်သည်

journal.window.entities.response.detail.evidence.is.required = evidence လိုအပ်သည်

journal.window.entities.response.detail.exclude.name.is.required = { $slot1 } လိုအပ်သည်

journal.window.entities.response.detail.facet.is.required = facet လိုအပ်သည်

journal.window.entities.response.detail.facet.not.found = ကဏ္ဍကို ရှာမတွေ့ပါ

journal.window.entities.response.detail.facet.read.failed = ကဏ္ဍကို ဖတ်မရပါ

journal.window.entities.response.detail.from.facet.is.required = { $slot1 } လိုအပ်သည်

journal.window.entities.response.detail.grid.read.failed = ဇယားကွက်ကို ဖတ်မရပါ

journal.window.entities.response.detail.group.resolve.failed = အုပ်စုကို ဖြေရှင်းမရပါ

journal.window.entities.response.detail.hidden.must.be.include.exclude.or.only = { $slot1 } သည် { $slot2 }၊ { $slot3 } သို့မဟုတ် { $slot4 } ဖြစ်ရမည်

journal.window.entities.response.detail.history.read.failed = မှတ်တမ်းကို ဖတ်မရပါ

journal.window.entities.response.detail.history.version.was.not.found = မှတ်တမ်းထဲမှ ဗားရှင်းကို ရှာမတွေ့ပါ

journal.window.entities.response.detail.ids.elements.must.be.strings = ids ထဲမှ တန်ဖိုးများက စာသား ဖြစ်ရမည်

journal.window.entities.response.detail.ids.is.required = ids လိုအပ်သည်

journal.window.entities.response.detail.ids.must.be.an.array = ids သည် array ဖြစ်ရမည်

journal.window.entities.response.detail.index.plate.task.failed = အညွှန်းပြား အလုပ် မအောင်မြင်ပါ

journal.window.entities.response.detail.invalid.detected.entity = တွေ့ရှိသော မှတ်သားထားသည့် အရာ မမှန်ပါ

journal.window.entities.response.detail.invalid.target.kind = ပစ်မှတ် အမျိုးအစား မမှန်ပါ

journal.window.entities.response.detail.journal.read.failed = ဂျာနယ်ကို ဖတ်မရပါ

journal.window.entities.response.detail.limit.bounded.two.hundred = limit သည် 0 နှင့် 200 ကြား ဖြစ်ရမည်

journal.window.entities.response.detail.limit.is.required = limit လိုအပ်သည်

journal.window.entities.response.detail.limit.must.be.an.integer = limit သည် ကိန်းပြည့် ဖြစ်ရမည်

journal.window.entities.response.detail.member.ids.is.required = { $slot1 } လိုအပ်သည်

journal.window.entities.response.detail.member.ids.must.contain.only.strings = { $slot1 } ထဲတွင် စာသားများသာ ပါရမည်

journal.window.entities.response.detail.member.ids.must.not.be.empty = { $slot1 } ထဲတွင် အနည်းဆုံး တစ်ခု ပါရမည်

journal.window.entities.response.detail.merge.candidate.accept.failed = ပေါင်းစည်းရန် ရွေးစရာကို လက်ခံမရပါ

journal.window.entities.response.detail.merge.candidate.dismiss.failed = ပေါင်းစည်းရန် ရွေးစရာကို ပိတ်မရပါ

journal.window.entities.response.detail.merge.candidate.record.failed = ပေါင်းစည်းရန် ရွေးစရာကို သိမ်းဆည်းမရပါ

journal.window.entities.response.detail.merge.commit.failed = ပေါင်းစည်းမည့်ပုံကို အတည်ပြုမရပါ

journal.window.entities.response.detail.merge.preview.failed = ပေါင်းစည်းမည့်ပုံကို အစမ်းကြည့်မရပါ

journal.window.entities.response.detail.missing.name.key = { $slot1 } မပါပါ

journal.window.entities.response.detail.name.is.required = အမည် လိုအပ်သည်

journal.window.entities.response.detail.no.data.provided = ဒေတာ မပေးထားပါ

journal.window.entities.response.detail.observation.content.cannot.be.empty = တွေ့ရှိချက် အကြောင်းအရာတွင် အနည်းဆုံး တစ်ခုခု ပါရမည်

journal.window.entities.response.detail.observation.entity.lookup.failed = တွေ့ရှိချက်နှင့် ဆိုင်သော မှတ်သားထားသည့် အရာကို ရှာမရပါ

journal.window.entities.response.detail.offset.must.be.a.non.negative.integer = offset သည် အနုတ်မပါသည့် ကိန်းပြည့် ဖြစ်ရမည်

journal.window.entities.response.detail.offset.must.not.be.negative = offset သည် အနုတ်တန်ဖိုး မဖြစ်ရပါ

journal.window.entities.response.detail.old.name.and.new.name.are.required = { $slot1 } နှင့် { $slot2 } လိုအပ်သည်

journal.window.entities.response.detail.operation.is.required = operation လိုအပ်သည်

journal.window.entities.response.detail.operation.must.be.a.string = operation သည် စာသား ဖြစ်ရမည်

journal.window.entities.response.detail.recorded.entity.choice.is.absent.from.this.facet = မှတ်တမ်းထဲတွင် ရွေးထားသည့် မှတ်သားထားသည့် အရာက ဤကဏ္ဍထဲတွင် မရှိပါ

journal.window.entities.response.detail.recorded.entity.choice.is.hidden = မှတ်တမ်းထဲတွင် ရွေးထားသည့် မှတ်သားထားသည့် အရာကို ဖျောက်ထားသည်

journal.window.entities.response.detail.request.body.could.not.be.read = တောင်းဆိုချက်၏ အဓိကစာသားကို ဖတ်မရပါ

journal.window.entities.response.detail.resolution.task.failed = ဖြေရှင်းရန် အလုပ် မအောင်မြင်ပါ

journal.window.entities.response.detail.restore.is.not.available = ပြန်ယူခြင်း မရနိုင်ပါ

journal.window.entities.response.detail.review.item.not.found = ပြန်စစ်ရန် အရာကို ရှာမတွေ့ပါ

journal.window.entities.response.detail.review.read.failed = ပြန်စစ်ချက်ကို ဖတ်မရပါ

journal.window.entities.response.detail.review.restore.failed = ပြန်စစ်ချက်ကို ပြန်ယူမရပါ

journal.window.entities.response.detail.review.sweep.failed = ပြန်စစ်ရန် အနှံ့စစ်ဆေးမှု မအောင်မြင်ပါ

journal.window.entities.response.detail.revision.is.required = revision လိုအပ်သည်

journal.window.entities.response.detail.since.must.be.a.yyyymmdd.day = since သည် { $slot1 } ပုံစံ ရက်စွဲ ဖြစ်ရမည်

journal.window.entities.response.detail.sort.must.be.activity.or.name = { $slot1 } သည် { $slot2 } သို့မဟုတ် { $slot3 } ဖြစ်ရမည်

journal.window.entities.response.detail.source.and.target.resolve.to.the.same.entity = မူလနှင့် ပစ်မှတ် နှစ်ခုလုံးက မှတ်သားထားသည့် အရာတစ်ခုတည်းကို ညွှန်းနေသည်။

journal.window.entities.response.detail.source.is.required = source လိုအပ်သည်

journal.window.entities.response.detail.source.slug.is.required = { $slot1 } လိုအပ်သည်

journal.window.entities.response.detail.status.must.be.open.or.resolved = { $slot1 } သည် { $slot2 } သို့မဟုတ် { $slot3 } ဖြစ်ရမည်

journal.window.entities.response.detail.suggestions.are.busy.try.again = အကြံပြုချက်များကို လုပ်ဆောင်နေသည်။ ထပ်စမ်းပါ

journal.window.entities.response.detail.target.is.required = target လိုအပ်သည်

journal.window.entities.response.detail.target.slug.is.required = { $slot1 } လိုအပ်သည်

journal.window.entities.response.detail.the.name.couldn.t.be.changed.so.nothing.changed = အမည် ပြောင်းမရသဖြင့် ဘာမှ မပြောင်းလဲပါ

journal.window.entities.response.detail.the.names.hidden.in.this.facet.can.t.be = ဤကဏ္ဍထဲ ဖျောက်ထားသည့် အမည်များကို ဖတ်မရသဖြင့် ဘာမှ မပြောင်းလဲပါ

journal.window.entities.response.detail.this.entity.is.hidden.so.its.names.can.t = ဤမှတ်သားထားသည့် အရာကို ဖျောက်ထားသဖြင့် ပြန်မပြမချင်း အမည်များကို ပြောင်းမရပါ

journal.window.entities.response.detail.this.entity.is.hidden.unhide.it.in.the.entities = ဤမှတ်သားထားသည့် အရာ ဖျောက်ထားသည်။ မှတ်သားထားသည့် အရာများ မြင်ကွင်းတွင် ဦးစွာ ပြန်ပြပါ။

journal.window.entities.response.detail.to.facet.is.required = { $slot1 } လိုအပ်သည်

journal.window.entities.response.detail.type.and.name.are.required = type နှင့် name လိုအပ်သည်

journal.window.entities.response.detail.type.is.required = type လိုအပ်သည်

journal.window.entities.response.detail.type.must.be.a.canonical.entity.type.or.other = type သည် စံသတ်မှတ်ထားသော အမျိုးအစား သို့မဟုတ် other ဖြစ်ရမည်

journal.window.entities.response.detail.version.id.is.required = { $slot1 } လိုအပ်သည်

journal.window.entities.response.entity.exists = မှတ်သားထားသည့် အရာ "{ $entity_name }" ရှိပြီးသားဖြစ်သည်

journal.window.entities.response.entity.merged.permanent = "{ $merged_id }" ကို "{ $survivor_id }" ထဲ ပေါင်းစည်းပြီးဖြစ်သည်။ ပေါင်းစည်းမှုကို ပြန်ရုပ်သိမ်းမရသဖြင့် ထိုအမည်ကို မှတ်သားထားသည့် အရာအသစ်အဖြစ် ထည့်မရပါ။ "{ $survivor_id }" ကို သုံးပါ။

journal.window.entities.response.entity.missing = မှတ်သားထားသည့် အရာ "{ $entity_id }" ကို ရှာမတွေ့ပါ

journal.window.entities.response.entity.type.invalid = မှတ်သားထားသည့် အရာအမျိုးအစား { $entity_type } မမှန်ပါ

journal.window.entities.response.entity.type.invalid.query = မှတ်သားထားသည့် အရာအမျိုးအစား မမှန်ပါ — { $entity_type }

journal.window.entities.response.entity.type.invalid.write = မှတ်သားထားသည့် အရာအမျိုးအစား "{ $entity_type }" မမှန်ပါ

journal.window.entities.response.facet.entity.missing = "{ $entity_name }" က ဤကဏ္ဍထဲတွင် မရှိပါ။ ထိုအမည်ကို ဤနေရာတွင် ဦးစွာထည့်ပြီးမှ မှတ်စုများ ထည့်ပါ။

journal.window.entities.response.ids.count.invalid = ID အရေအတွက် မမှန်ပါ — { $id_count }

journal.window.entities.response.merge.refusal.both.principal = နှစ်ခုလုံးကို သင်ဖြစ်ကြောင်း မှတ်ထားသဖြင့် ပေါင်းစည်းမရပါ။

journal.window.entities.response.merge.refusal.person.place = လူတစ်ဦးနှင့် နေရာတစ်ခုကို ပေါင်းစည်းမရပါ။

journal.window.entities.response.merge.refusal.person.type = လူတစ်ဦးကို လူမဟုတ်သည့်အရာထဲ ပေါင်းစည်းမရပါ။

journal.window.entities.response.merge.refusal.principal.type = သင့်ကို လူမဟုတ်သည့် အရာထဲ ပေါင်းစည်းမရပါ။

journal.window.entities.response.merge.refusal.same.entity = မူလနှင့် ပစ်မှတ်သည် မတူသော မှတ်သားထားသည့် အရာများ ဖြစ်ရမည်။

journal.window.entities.response.merge.refusal.source.hidden = ဖျောက်ထားသည့် အရာကို ပေါင်းစည်းမရပါ။ ယခင် ပြန်ပြပါ။

journal.window.entities.response.merge.refusal.source.missing = မူလမှတ်သားထားသည့် အရာကို ရှာမတွေ့ပါ —{ $slot1 }{ $id }

journal.window.entities.response.merge.refusal.target.hidden = ဖျောက်ထားသည့် အရာထဲ ပေါင်းစည်းမရပါ။ ယခင် ပြန်ပြပါ။

journal.window.entities.response.merge.refusal.target.missing = ပစ်မှတ်မှတ်သားထားသည့် အရာကို ရှာမတွေ့ပါ —{ $slot1 }{ $id }

journal.window.entities.response.merge.repair = ဤပေါင်းစည်းမှုကို ပြုပြင်ရန် စနစ်လည်ပတ်သူထံ ဆက်သွယ်ပါ။

journal.window.entities.response.operation.already.undone = လုပ်ဆောင်မှု { $operation_id } ကို ပြန်ရုပ်သိမ်းပြီးသားဖြစ်သည်

journal.window.entities.response.operation.id.invalid = လုပ်ဆောင်မှု ID မမှန်ပါ — { $operation_id }

journal.window.entities.response.operation.limit.invalid = ကန့်သတ်ချက် မမှန်ပါ — { $limit }

journal.window.entities.response.photo.entity.not.found = ထိုသူကို ရှာမတွေ့ပါ။

journal.window.entities.response.photo.face.action.changed = စာမျက်နှာဖွင့်ပြီးနောက် ဤအချက် ပြောင်းသွားသည်။ စာမျက်နှာကို အသစ်ပြန်တင်ပါ။

journal.window.entities.response.photo.face.not.found = ထိုဓာတ်ပုံကို ရယူမရတော့ပါ။

journal.window.entities.response.photo.faces.busy = မျက်နှာဆိုင်ရာ အချက်အလက်ကို စီမံလုပ်ဆောင်နေသည်။ ခဏနေမှ ထပ်စမ်းပါ။

journal.window.entities.response.photo.faces.disabled = ပရိုဖိုင်ပုံ မပြောင်းမီ ပုံ အကြံပြုချက်များကို ဖွင့်ပါ။

journal.window.entities.response.photo.faces.enabled = မျက်နှာဆိုင်ရာ အချက်အလက်ကို အပြီးမဖျက်မီ ပရိုဖိုင်ပုံ အကြံပြုချက်များကို ပိတ်ပါ။

journal.window.entities.response.photo.faces.read.failed = ထိုဓာတ်ပုံများကို ဖတ်မရပါ။ ထပ်စမ်းပါ။

journal.window.entities.response.photo.request.invalid = ထိုဓာတ်ပုံ တောင်းဆိုချက်ကို ဖတ်မရပါ။

journal.window.entities.response.principal.protected = ဤလုပ်ဆောင်မှု မသက်ရောက်အောင် ပင်မမှတ်သားထားသည့် အရာကို ကာကွယ်ထားသည် — { $entity_id }

journal.window.entities.response.query.integer.bounded = { $parameter_name } သည် 0 နှင့် { $maximum } ကြား ဖြစ်ရမည်

journal.window.entities.response.query.integer.required = { $parameter_name } သည် ကိန်းပြည့် ဖြစ်ရမည်

journal.window.entities.response.refused = မှတ်သားထားသည့် အရာအတွက် တောင်းဆိုချက်ကို ငြင်းပယ်ခဲ့သည်

journal.window.entities.response.summary.limit.bounded = ကန့်သတ်ချက်သည် 0 နှင့် { $maximum } ကြား ဖြစ်ရမည်

journal.window.entities.scope.showing.facet = { $facet_name } ကို ပြနေသည်

journal.window.entities.search.finding.names = "{ $query }" နှင့် ကိုက်ညီသော မှတ်သားထားသည့် အရာများ ရှာနေသည်…

journal.window.entities.search.finding.type = { $entity_type } အမျိုးအစားမှ မှတ်သားထားသည့် အရာများ ရှာနေသည်…

journal.window.entities.search.finding.type.and.names = "{ $query }" နှင့် ကိုက်ညီသော { $entity_type } အမျိုးအစားမှ မှတ်သားထားသည့် အရာများ ရှာနေသည်…

journal.window.entities.search.none.match = "{ $query }" နှင့် ကိုက်ညီသော မှတ်သားထားသည့် အရာ မရှိပါ။

journal.window.entities.search.placeholder.entity.count = { $total_quantity ->
    *[other] မှတ်သားထားသည့် အရာ { $total } ခုတွင် ရှာဖွေ
    }

journal.window.entities.section.heading.detach = ဤကဏ္ဍမှ ချန်ထား

journal.window.entities.section.heading.no.entities.yet = မှတ်သားထားသည့် အရာ မရှိသေးပါ

journal.window.entities.state.edit.loading = ဖွင့်နေသည်…

journal.window.entities.state.edit.unavailable = မရနိုင်ပါ

journal.window.entities.text.couldn.t.hide.them = ဖျောက်မရပါ။

journal.window.entities.text.hiding.stopped.partway.undo.puts.back = ဖျောက်နေစဉ် ရပ်သွားသည်။ ပြန်ရုပ်သိမ်းလျှင် ဖျောက်ခဲ့သမျှ ပြန်ပေါ်မည်။

journal.window.entities.text.loading = ဖွင့်နေသည်…

journal.window.entities.text.loading.entities = မှတ်သားထားသည့် အရာများ ဖွင့်နေသည်…

journal.window.entities.text.undo.stopped.before.putting.any.back = တစ်ခုမျှ ပြန်မပြမီ ပြန်ရုပ်သိမ်းမှု ရပ်သွားသည်။ ဖျောက်ထားသည့်စာရင်းတွင် ရှိနေသေးသည်။

journal.window.entities.tidy.duplicate.count = { $pairs_quantity ->
    *[other] ထပ်နေသည့်အရာ ဖြစ်နိုင်ခြေ { $pairs } တွဲ
    }

journal.window.entities.tidy.group.load.error = ဤအုပ်စုကို ဖွင့်မရပါ။

journal.window.entities.tidy.id.count = { $entities_quantity ->
    *[other] ID နှင့် တူနေသည် { $entities } ခု
    }

journal.window.entities.title.couldn.t.erase.those = အပြီးမဖျက်နိုင်ခဲ့ပါ

journal.window.entities.title.couldn.t.move.that.to.the = အမှိုက်ပုံးသို့ မရွှေ့နိုင်ခဲ့ပါ

journal.window.entities.title.couldn.t.move.those.to.the = ထိုအရာများကို အမှိုက်ပုံးသို့ ရွှေ့၍မရပါ

journal.window.entities.title.couldn.t.recover.those = ထိုအရာများကို ပြန်လည်ရယူ၍မရပါ

journal.window.entities.title.delete.this.entity = ဤမှတ်သားထားသည့် အရာကို ဖျက်မည်လား။

journal.window.entities.title.erase.this.entity.now = ဤမှတ်သားထားသည့် အရာကို ယခု အပြီးဖျက်မည်လား။

journal.window.entities.title.moved.to.the.trash = အမှိုက်ပုံးသို့ ရွှေ့ပြီး

journal.window.entities.title.your.journal.didn.t.answer = ဂျာနယ်က မတုံ့ပြန်ပါ

journal.window.entities.tooltip.add.to.facet = ကဏ္ဍထဲ ထည့်

journal.window.entities.tooltip.cannot.hide.yourself = ကိုယ်တိုင်ကို ဖျောက်မရပါ

journal.window.entities.tooltip.entity.is.hidden.and.detached.from = ဖျောက်ထားပြီး ဤကဏ္ဍမှ ချန်ထားသည်

journal.window.entities.tooltip.entity.type = အမျိုးအစား — { $entity_type }

journal.window.entities.tooltip.facet.name = ကဏ္ဍ — { $facet_name }

journal.window.entities.tooltip.has.voiceprint = အသံလက္ခဏာ ရှိသည်

journal.window.entities.tooltip.last.mentioned.full.day = နောက်ဆုံး ထည့်ပြောခဲ့ချိန် — { $day }

journal.window.entities.tooltip.last.mentioned.short.day = နောက်ဆုံး ထည့်ပြောခဲ့ချိန် — { $day }

journal.window.entities.tooltip.mention.days = { $mentions_quantity ->
       *[other] ပြီးခဲ့သည့် ရက် 30 အတွင်း တွေ့ရှိခဲ့သည့် ရက်အရေအတွက်: { $mentions }
    }

journal.window.entities.tooltip.this.entity.is.hidden = ဤမှတ်သားထားသည့် အရာကို ဖျောက်ထားသည်

journal.window.entities.tooltip.this.is.you = ဤသူသည် သင်ဖြစ်သည်

journal.window.entities.tooltip.this.is.your.entity.in.this = ဤကဏ္ဍထဲတွင် သင့်ကို ကိုယ်စားပြုသည့် မှတ်သားထားသည့် အရာ

journal.window.entities.tooltip.unhide.this.entity = ဤမှတ်သားထားသည့် အရာကို ပြန်ပြ

journal.window.entities.tooltip.view.in.facet = { $facet_name } ထဲတွင် ကြည့်ရန် နှိပ်ပါ

journal.window.entities.trust.history.change = { $previous_identity } → { $updated_identity }

journal.window.entities.trust.history.event = { $event_kind } · { $event_time } · { $entity_name }

journal.window.entities.trust.history.suggested.by = { $agent_name } က အကြံပြုခဲ့သည်

journal.window.entities.trust.identity.details = { $entity_name } · { $entity_type } · အခြားခေါ်အမည် — { $aliases }

journal.window.entities.trust.merge.action.named = "{ $target_name }" ထဲ ပေါင်းစည်း

journal.window.entities.trust.merge.cancel = သီးခြားစီ ထား

journal.window.entities.trust.merge.confirm = { $source_name } ကို { $target_name } ထဲ ပေါင်းစည်းမည်လား။ ပေါင်းစည်းမှုကို ပြန်ရုပ်သိမ်းမရပါ။

journal.window.entities.trust.merge.confirm.v2 = "{ $source_name }" ကို "{ $target_name }" ထဲ ပေါင်းစည်းမည်လား။ ပြန်ရုပ်သိမ်းမရပါ။ "{ $target_name }" က အမည်အဖြစ် ကျန်မည်။ မှတ်စုများ၊ ကဏ္ဍဆက်စပ်မှုများ၊ အသံနမူနာများနှင့် ဓာတ်ပုံများကို "{ $target_name }" အောက်တွင် ပေါင်းထားပြီး "{ $source_name }" ကို အခြားခေါ်အမည်အဖြစ် ဆက်ထားမည်။

journal.window.entities.trust.merge.preview.also.joins = မှတ်စုများ၊ ကဏ္ဍဆက်စပ်မှုများ၊ အသံနမူနာများနှင့် ဓာတ်ပုံများကို "{ $target_name }" အောက်တွင် ပေါင်းထားပြီး "{ $source_name }" ကို အခြားခေါ်အမည်အဖြစ် ဆက်ထားမည်။

journal.window.entities.trust.merge.preview.counts = { $voice_samples_quantity ->
    *[other] ထည့်မည့် အသံနမူနာ — { $voice_samples } · ပေါင်းစည်းပြီးနောက် နမူနာစုစုပေါင်း — { $voice_total_quantity ->
        *[other] { $voice_total }
        } · ပေါင်းစည်းမည့်အမည်အောက်မှ မှတ်စု — { $notes_quantity ->
        *[other] { $notes }
        } · ပြောင်းမည့် ပြောသူအညွှန်း — { $speaker_labels_quantity ->
        *[other] { $speaker_labels }
        } · ပြောင်းမည့် လုပ်ဆောင်ချက်မှတ်တမ်း — { $activities_quantity ->
        *[other] { $activities }
        }
    }

journal.window.entities.trust.merge.preview.item.activities = { $activities_quantity ->
    *[other] လုပ်ဆောင်ချက် { $activities } ခု အပ်ဒိတ်လုပ်မည်
    }

journal.window.entities.trust.merge.preview.item.aliases = { $aliases_quantity ->
    *[other] အခြားခေါ်အမည် { $aliases } ခု ထည့်မည်
    }

journal.window.entities.trust.merge.preview.item.emails = { $emails_quantity ->
       *[other] ထည့်မည့် အီးမေးလ် { $emails } ခု
    }

journal.window.entities.trust.merge.preview.item.notes = { $notes_quantity ->
       *[other] ရွှေ့မည့် မှတ်စု { $notes } ခု
    }

journal.window.entities.trust.merge.preview.item.speakers = { $speaker_labels_quantity ->
       *[other] အပ်ဒိတ်လုပ်မည့် ပြောသူအညွှန်း { $speaker_labels } ခု
    }

journal.window.entities.trust.merge.preview.item.voice = { $voice_samples_quantity ->
       *[other] ထည့်မည့် အသံနမူနာ { $voice_samples } ခု (ပေါင်းစည်းပြီးနောက် { $voice_total } ခု)
    }

journal.window.entities.trust.merge.preview.no.counts = အပ်ဒိတ်လုပ်ရန် မှတ်စု၊ အသံနမူနာ၊ ပြောသူအညွှန်း သို့မဟုတ် လုပ်ဆောင်ချက် မရှိပါ။

journal.window.entities.trust.merge.preview.photo.conflict = နှစ်ခုလုံးအတွက် ပရိုဖိုင်ပုံ ရွေးထားသဖြင့် "{ $target_name }" ၏ ပုံကို ဆက်ထားမည်။

journal.window.entities.trust.merge.preview.summary = { $aliases_quantity ->
    *[other] ထည့်မည့် အခြားခေါ်အမည် — { $aliases } · ထည့်မည့် အီးမေးလ်လိပ်စာ — { $emails_quantity ->
        *[other] { $emails }
        }
    }

journal.window.entities.trust.merge.swap.direction = အမည်အဖြစ် "{ $source_name }" ကို ပြောင်းထား

journal.window.entities.unhide.done = { $entity_name } ကို ပြန်ပြပြီး။

journal.window.entities.visible.text.attach.to = ဆက်စပ်မည့်နေရာ

journal.window.entities.visible.text.attach.to.facet = ကဏ္ဍနှင့် ဆက်စပ်

journal.window.entities.visible.text.attaching = ဆက်စပ်နေသည်…

journal.window.entities.visible.text.cancel = ပယ်ဖျက်

journal.window.entities.visible.text.clear.selection = ရွေးထားသည်များ ပယ်

journal.window.entities.visible.text.comma.separated.list.of.alternative.names = အသံကို စာသားပြောင်းရန် အခြားခေါ်အမည်များကို ကော်မာခြားပြီး ရေးပါ။

journal.window.entities.visible.text.connections = ဆက်နွယ်ချက်များ

journal.window.entities.visible.text.couldn.t.load.that.page.of = မှတ်သားထားသည့် အရာများ၏ ထိုစာမျက်နှာကို ဖွင့်မရပါ။

journal.window.entities.visible.text.description = ဖော်ပြချက်

journal.window.entities.visible.text.detach = ချန်ထား

journal.window.entities.visible.text.detached = ချန်ထားသည်

journal.window.entities.visible.text.detected.entities = ရှာတွေ့သော မှတ်သားထားသည့် အရာများ

journal.window.entities.visible.text.dots.are.the.facets.a.name = အစက်များက အမည်ပေါ်သည့် ကဏ္ဍများကို ပြသည်။

journal.window.entities.visible.text.each.pair.below.becomes.one.entity = အောက်ပါ တစ်တွဲစီ မှတ်သားထားသည့် အရာတစ်ခု ဖြစ်သွားမည်။ ပေါင်းစည်းမှုကို ပြန်ရုပ်သိမ်းမရပါ။

journal.window.entities.visible.text.edit.entity = မှတ်သားထားသည့် အရာကို ပြင်

journal.window.entities.visible.text.entities = မှတ်သားထားသည့် အရာများ

journal.window.entities.visible.text.facets = ကဏ္ဍများ

journal.window.entities.visible.text.failed.to.save.changes = ပြောင်းလဲမှုများ သိမ်းမရပါ

journal.window.entities.visible.text.found.by.ai.in.the.last = ပြီးခဲ့သည့် ရက် 30 အတွင်း AI က တွေ့ရှိခဲ့သည်။ ဂျာနယ်ထဲ ထည့်ရန် ကြယ်ပွင့်တပ်ပါ

journal.window.entities.visible.text.has.voiceprint = အသံလက္ခဏာ ရှိသည်

journal.window.entities.visible.text.hidden = ဖျောက်ထားသည်

journal.window.entities.visible.text.hide = ဖျောက်

journal.window.entities.visible.text.hiding = ဖျောက်နေသည်…

journal.window.entities.visible.text.how.does.this.entity.relate.to = (ဤမှတ်သားထားသည့် အရာက ဤကဏ္ဍနှင့် မည်သို့ ဆက်နွယ်သနည်း။)

journal.window.entities.visible.text.loading = ဖွင့်နေသည်…

journal.window.entities.visible.text.loading.entities = မှတ်သားထားသည့် အရာများ ဖွင့်နေသည်…

journal.window.entities.visible.text.loading.this.entity = ဤမှတ်သားထားသည့် အရာကို ဖွင့်နေသည်…

journal.window.entities.visible.text.more.about.hidden = ဖျောက်ထားသည့်အရာများအကြောင်း ပိုသိရန်

journal.window.entities.visible.text.name.is.required = အမည် လိုအပ်သည်

journal.window.entities.visible.text.names.shaped.like.codes.file.names = ကုဒ်၊ ဖိုင်အမည် သို့မဟုတ် တောင်းဆိုချက်နံပါတ်နှင့် တူသည့် အမည်များ။ မည်သည့်တစ်ခုတွင်မျှ မှတ်စု မရှိပါ။

journal.window.entities.visible.text.no.description.click.to.add = ဖော်ပြချက် မရှိပါ။ ထည့်ရန် နှိပ်ပါ…

journal.window.entities.visible.text.no.entities.match.your.search = ရှာဖွေချက်နှင့် ကိုက်ညီသော မှတ်သားထားသည့် အရာ မရှိပါ။

journal.window.entities.visible.text.no.entity.matches.that.name = ထိုအမည်နှင့် ကိုက်ညီသော မှတ်သားထားသည့် အရာ မရှိပါ။

journal.window.entities.visible.text.not.attached = ဆက်စပ်မထားပါ

journal.window.entities.visible.text.not.attached.to.any.facets.yet = မည်သည့် ကဏ္ဍနှင့်မျှ ဆက်စပ်မထားသေးပါ။

journal.window.entities.visible.text.not.now = ယခု မလုပ်သေးပါ

journal.window.entities.visible.text.nothing.here = ဤနေရာတွင် ဘာမှမရှိပါ။

journal.window.entities.visible.text.only.in.facets.you.muted = ရပ်နားထားသည့် ကဏ္ဍများထဲတွင်သာ ရှိသည်။

journal.window.entities.visible.text.pairs.that.might.be.the.same = လူ သို့မဟုတ် အရာတစ်ခုတည်း ဖြစ်နိုင်သည့် အတွဲများ။ ပေါင်းစည်းမှုကို ပြန်ရုပ်သိမ်းမရပါ။

journal.window.entities.visible.text.people.places.and.things.you.re = ဂရုစိုက် စီစဉ်ထားသည့် လူများ၊ နေရာများနှင့် အရာများ

journal.window.entities.visible.text.review.the.group = အုပ်စုကို ပြန်စစ်

journal.window.entities.visible.text.save = သိမ်း

journal.window.entities.visible.text.save.changes = ပြောင်းလဲမှုများ သိမ်း

journal.window.entities.visible.text.saved = သိမ်းပြီးပြီ။

journal.window.entities.visible.text.saving = သိမ်းနေသည်…

journal.window.entities.visible.text.select.a.facet.to.add.entities = ဂျာနယ်ထဲ မှတ်သားထားသည့် အရာများ ထည့်ရန် ကဏ္ဍ ရွေးပါ။

journal.window.entities.visible.text.still.working = လုပ်ဆောင်နေဆဲ…

journal.window.entities.visible.text.they.move.to.hidden.where.you = ဖျောက်ထားစာရင်းသို့ ရွှေ့ပြီး ပြန်ပြနိုင်သည်။ ချိတ်ဆက်အေးဂျင့်များ ရယူမရပါ။ သင့်ကိုယ်ပိုင် မှတ်သားထားသည့် အရာ ဤအုပ်စုတွင် မည်သည့်အခါမျှ မပါပါ။

journal.window.entities.visible.text.try.again = ထပ်စမ်းပါ

journal.window.entities.visible.text.undo = ပြန်ရုပ်သိမ်း

journal.window.entities.visible.text.unhide = ပြန်ပြ

journal.window.entities.visible.text.unhiding = ပြန်ပြနေသည်…

journal.window.entities.visible.text.unticked.ones.stay.as.they.are = မရွေးထားသည့်အရာများ ယခင်အတိုင်း ဆက်ရှိနေမည်။

journal.window.entities.visible.text.worth.a.look = ကြည့်သင့်သည်

journal.window.entities.visible.text.you = သင်

journal.window.entities.voice.heading.count = { $samples_quantity ->
    *[other] အသံနမူနာများ ({ $samples })
    }

journal.window.entities.voice.invalid.key = အသံနမူနာ ကီး မမှန်ပါ

journal.window.entities.voice.remove.body = { $name } ၏ သိမ်းထားသည့်အသံမှ ဤနမူနာကို အပြီးဖယ်ရှားမည်။ ယခင် ပြောသူအညွှန်းများ မပြောင်းပါ။ နောက်ပိုင်း အသံဖိုင်များထဲတွင် { $name } ကို တိုက်ဆိုင်စစ်ဆေးရန် ဤနမူနာကို မသုံးတော့ပါ။

journal.window.entities.voice.remove.body.unnamed = ဤနမူနာကို ဤလူ၏ သိမ်းထားသည့်အသံမှ အပြီးဖယ်ရှားမည်။ ယခင် ပြောသူအညွှန်းများ မပြောင်းပါ။ နောက်ပိုင်း အသံဖိုင်များထဲတွင် ဤလူကို တိုက်ဆိုင်စစ်ဆေးရန် ဤနမူနာကို မသုံးတော့ပါ။

journal.window.entities.voice.remove.last.body = { $name } ၏ နောက်ဆုံး အသံနမူနာကို အပြီးဖယ်ရှားမည်။ အသံကို အမည်ပြန်တပ်သည်အထိ { $name } ၏ အသံကို အလိုအလျောက် တိုက်ဆိုင်စစ်ဆေးမှု ရပ်သွားမည်။ ယခင် ပြောသူအညွှန်းများ မပြောင်းပါ။

journal.window.entities.voice.remove.last.body.unnamed = ဤလူ၏ နောက်ဆုံး အသံနမူနာကို အပြီးဖယ်ရှားမည်။ အသံကို အမည်ပြန်တပ်သည်အထိ ဤလူ၏ အသံကို အလိုအလျောက် တိုက်ဆိုင်စစ်ဆေးမှု ရပ်သွားမည်။ ယခင် ပြောသူအညွှန်းများ မပြောင်းပါ။

journal.window.entities.voice.remove.last.title = { $name } ၏ နောက်ဆုံး အသံနမူနာကို ဖယ်ရှားမည်လား။

journal.window.entities.voice.remove.last.title.unnamed = ဤလူ၏ နောက်ဆုံး အသံနမူနာကို ဖယ်ရှားမည်လား။

journal.window.entities.window.explanation.couldn.t.keep.it.separate.it = သီးခြားစီ ထားမရပါ။ စာရင်းတွင် ရှိနေသေးသည်။

journal.window.entities.window.explanation.couldn.t.keep.them.separate.they = သီးခြားစီ ထားမရပါ။ စာရင်းတွင် ရှိနေသေးသည်။

journal.window.entities.window.explanation.couldn.t.merge.it.it.s = ပေါင်းစည်းမရပါ။ စာရင်းတွင် ရှိနေသေးသည်။

journal.window.entities.window.explanation.couldn.t.merge.them.they.re = ပေါင်းစည်းမရပါ။ စာရင်းတွင် ရှိနေသေးသည်။

journal.window.entities.window.explanation.couldn.t.search.for.a.merge = ပေါင်းစည်းမည့် ပစ်မှတ်ကို ရှာဖွေမရပါ။

journal.window.entities.window.explanation.failed.to.load.observations = ဤမှတ်စုများကို ဖွင့်မရပါ

journal.window.entities.window.explanation.look.like.an.id = ID နှင့် တူနေသည်

journal.window.entities.window.explanation.this.entity.couldn.t.be.loaded = ဤမှတ်သားထားသည့် အရာကို ဖွင့်မရသဖြင့် ပြင်မရပါ။

journal.window.entities.window.state.text.couldn.t.attach.entity = မှတ်သားထားသည့် အရာကို ဆက်စပ်မရပါ

journal.window.entities.window.state.text.couldn.t.detach.entity = ဤမှတ်သားထားသည့် အရာကို ချန်ထားမရပါ

journal.window.entities.window.state.text.couldn.t.hide.entity = မှတ်သားထားသည့် အရာကို ဖျောက်မရပါ

journal.window.entities.window.state.text.couldn.t.re.attach.entity = ဤမှတ်သားထားသည့် အရာကို ပြန်ထည့်မရပါ

journal.window.entities.window.state.text.couldn.t.save.description = ဖော်ပြချက်ကို သိမ်းမရပါ

journal.window.entities.window.state.text.couldn.t.unhide.entity = မှတ်သားထားသည့် အရာကို ပြန်ပြမရပါ

journal.window.entities.window.state.text.failed.to.attach = ဆက်စပ်မရပါ

journal.window.entities.window.state.text.failed.to.attach.variant2 = ဆက်စပ်မရပါ

journal.window.entities.window.state.text.failed.to.detach = ဆက်စပ်မှု ဖြုတ်မရပါ

journal.window.entities.window.state.text.failed.to.re.attach = ပြန်ဆက်စပ်မရပါ

journal.window.entities.window.state.text.failed.to.save = သိမ်းမရပါ

journal.window.entities.window.state.text.finding.entities = မှတ်သားထားသည့် အရာများ ရှာနေသည်…

journal.window.entities.window.state.text.loading.this.entity = ဤမှတ်သားထားသည့် အရာကို ဖွင့်နေသည်…

journal.window.entities.window.state.text.next.page = ရှေ့စာမျက်နှာ

journal.window.entities.window.state.text.not.set = မသတ်မှတ်ထားပါ

journal.window.entities.window.state.text.previous.page = ယခင်စာမျက်နှာ

journal.window.entities.window.state.text.suggested.match = အကြံပြုထားသည့် ကိုက်ညီချက်

journal.window.entities.window.state.text.try.again = ထပ်စမ်းပါ။

journal.window.facets.activities.calendar.scheduled.title = ထိုအချိန်က သင့်ပြက္ခဒိန်ပေါ်တွင် ရှိခဲ့သည် — { $meeting_title }

journal.window.facets.activities.calendar.standalone.title = သင့်ပြက္ခဒိန်ပေါ်တွင် ရှိသည် — { $meeting_title }

journal.window.facets.activities.calendar.standalone.untitled = သင့်ပြက္ခဒိန်ပေါ်တွင်

journal.window.facets.activities.copy.action.correct = ဤအချက် မမှန်ပါ

journal.window.facets.activities.copy.action.edit = ပြင်

journal.window.facets.activities.copy.action.hide = ဖျောက်

journal.window.facets.activities.copy.action.separate = ခွဲထုတ်

journal.window.facets.activities.copy.action.separate.yes = ခွဲထုတ်

journal.window.facets.activities.copy.action.unhide = ပြန်ပြ

journal.window.facets.activities.copy.back = နောက်သို့

journal.window.facets.activities.copy.cancel = ပယ်ဖျက်

journal.window.facets.activities.copy.correct.title = ဤအချက် မမှန်ပါ

journal.window.facets.activities.copy.correct.what = တကယ် ဖြစ်ခဲ့သည့်အရာ

journal.window.facets.activities.copy.correct.who = မည်သူ ပြောခဲ့သနည်း

journal.window.facets.activities.copy.corrected.by.you = ကိုယ်တိုင် ပြင်ဆင်ထားသည်

journal.window.facets.activities.copy.cue.edited = ကိုယ်တိုင် တည်းဖြတ်ထားသည်

journal.window.facets.activities.copy.empty.facet.show.all = ကဏ္ဍအားလုံး ပြ

journal.window.facets.activities.copy.empty.today.heading = ယနေ့ ဘာမှမရှိသေးပါ

journal.window.facets.activities.copy.evidence.open = အမှတ်တရများတွင် ဖွင့် ›

journal.window.facets.activities.copy.heading.accounts = ဤအချက်ကို သိမ်းဆည်းထားသည့် ရင်းမြစ်

journal.window.facets.activities.copy.heading.description = ဖော်ပြချက်

journal.window.facets.activities.copy.heading.history = ယခင်မှတ်တမ်း

journal.window.facets.activities.copy.heading.summary = အနှစ်ချုပ်

journal.window.facets.activities.copy.hidden.outline = ဖျောက်ထားသည်

journal.window.facets.activities.copy.history.remove = ပြင်ဆင်ချက် ပြန်ရုပ်သိမ်း

journal.window.facets.activities.copy.history.removed = ဖယ်ရှားပြီး

journal.window.facets.activities.copy.history.you.hid = ကိုယ်တိုင် ဖျောက်ခဲ့သည်

journal.window.facets.activities.copy.history.you.unhid = ကိုယ်တိုင် ပြန်ပြခဲ့သည်

journal.window.facets.activities.copy.home.today.link = ယနေ့ လုပ်ဆောင်ချက်အားလုံး →

journal.window.facets.activities.copy.label.description = ဖော်ပြချက်

journal.window.facets.activities.copy.label.title = ခေါင်းစဉ်

journal.window.facets.activities.copy.lines.loading = ပြောခဲ့သည့် စာကြောင်းများ ရှာနေသည်…

journal.window.facets.activities.copy.lines.only = ဤစာကြောင်းများသာ

journal.window.facets.activities.copy.lines.others = ပြောခဲ့သည့် အခြားစာကြောင်းများ

journal.window.facets.activities.copy.load.error = လုပ်ဆောင်ချက်များကို ဖွင့်မရပါ

journal.window.facets.activities.copy.loading = လုပ်ဆောင်ချက်များ ဖွင့်နေသည်…

journal.window.facets.activities.copy.now = ယခု

journal.window.facets.activities.copy.people.loading = ဂျာနယ်ထဲမှ လူများကို ဖွင့်နေသည်…

journal.window.facets.activities.copy.person.search = လူတစ်ဦး ရှာ

journal.window.facets.activities.copy.reason.other = ဖျောက်ထားသည်

journal.window.facets.activities.copy.reason.owner = ကိုယ်တိုင် ဖျောက်ခဲ့သည်

journal.window.facets.activities.copy.save = သိမ်း

journal.window.facets.activities.copy.scope.all.option = ကဏ္ဍအားလုံး

journal.window.facets.activities.copy.sheet.close = ပိတ်

journal.window.facets.activities.copy.show.hidden = ဖျောက်ထားသည်များ ပြ

journal.window.facets.activities.copy.speaker.me = ကိုယ်တိုင်

journal.window.facets.activities.copy.speaker.person = လူတစ်ဦး

journal.window.facets.activities.copy.state.removed = ဖယ်ရှားပြီး

journal.window.facets.activities.copy.state.removed.by.you = ကိုယ်တိုင် ဖယ်ရှားခဲ့သည်

journal.window.facets.activities.copy.stop.showing.hidden = ဖျောက်ထားသည်များ မပြတော့ပါ

journal.window.facets.activities.copy.unhide = ပြန်ပြ

journal.window.facets.activities.copy.untimed.heading = အချိန် မပါ

journal.window.facets.activities.copy.updating = အပ်ဒိတ်လုပ်နေသည်…

journal.window.facets.activities.edit.scope.helper = ဤနေရာတွင် ရေးထားသည်များ ရေးထားသည့်အတိုင်း ဆက်ရှိမည်။ သိမ်းလိုက်လျှင် ဤရက်အတွက် နေ့စဉ်အနှစ်ချုပ်ကို အပ်ဒိတ်လုပ်မည်။ "ကိုယ်တိုင် ပြောပြထားသည့် အကြောင်း" သည် အခြားကဏ္ဍများရှိ အချိန်ထပ်နေသည့် လုပ်ဆောင်ချက်များတွင်လည်း သက်ရောက်ပြီး ၎င်းတို့၏ ရေးသားဖော်ပြချက်များကို ကိုက်ညီစေရန် အပ်ဒိတ်လုပ်မည်။

journal.window.facets.activities.edit.scope.helper.body = ဤနေရာတွင် ရေးထားသည်များ ရေးထားသည့်အတိုင်း ဆက်ရှိမည်။

journal.window.facets.activities.empty.facet.day = ဤရက်တွင် { $facet_name } ထဲ ဘာမှမရှိပါ

journal.window.facets.activities.evidence.duration.minutes = { $quantity ->
    *[other] { $count } မိနစ်
    }

journal.window.facets.activities.evidence.segments.mixed = { $quantity ->
    *[other] ရင်းမြစ် တစ်ခုထက်ပိုမှ အပိုင်း { $count } ပိုင်း၊ { $time_range }
    }

journal.window.facets.activities.evidence.segments.named = { $quantity ->
    *[other] { $stream_name } မှ အပိုင်း { $count } ပိုင်း၊ { $time_range }
    }

journal.window.facets.activities.evidence.segments.unknown = { $quantity ->
    *[other] မသိရသေးသည့် ရင်းမြစ်မှ အပိုင်း { $count } ပိုင်း၊ { $time_range }
    }

journal.window.facets.activities.evidence.show.all.count = { $quantity ->
    *[other] အပိုင်း { $count } ပိုင်းလုံး ပြ
    }

journal.window.facets.activities.experiences.open = အတွေ့အကြုံကို ဖွင့်

journal.window.facets.activities.experiences.part.of = { $experience_title } ၏ တစ်စိတ်တစ်ပိုင်း

journal.window.facets.activities.experiences.start = ဤလုပ်ဆောင်ချက်မှ အတွေ့အကြုံတစ်ခု စတင်

journal.window.facets.activities.hidden.footer.count = { $quantity ->
    *[other] ဤရက်တွင် { $count } ခု ဖျောက်ထားသည်
    }

journal.window.facets.activities.hidden.showing.count = { $quantity ->
    *[other] ဖျောက်ထားသည့် { $count } ခုကို ပြနေသည်
    }

journal.window.facets.activities.hide.group.confirm.action = { $count } ခုလုံး ဖျောက်

journal.window.facets.activities.hide.group.confirm.body.multiday = { $others_quantity ->
    *[other] ဤအချက်အလက်က { $days } ရက်အတွင်း အခြား { $others } ခုနှင့် ဆက်စပ်နေသည်။ ဖျောက်လိုက်လျှင် { $total } ခုလုံးကို မြင်ကွင်းများ၊ ရှာဖွေမှုနှင့် အေးဂျင့်တောင်းဆိုမှု အသစ်များတွင် မတွေ့ရတော့ပါ။ ကိုယ်လက်လေ့ကျင့်ခန်း အချက်အလက် မပြောင်းပါ။ "ဖျောက်ထားသည်များ ပြ" ကို အချိန်မရွေး ဖွင့်နိုင်သည်။
    }

journal.window.facets.activities.hide.group.confirm.body.sameday = { $others_quantity ->
    *[other] ဤအချက်အလက်က အခြား { $others } ခုနှင့် ဆက်စပ်နေသည်။ ဖျောက်လိုက်လျှင် { $total } ခုလုံးကို မြင်ကွင်းများ၊ ရှာဖွေမှုနှင့် အေးဂျင့်တောင်းဆိုမှု အသစ်များတွင် မတွေ့ရတော့ပါ။ ကိုယ်လက်လေ့ကျင့်ခန်း အချက်အလက် မပြောင်းပါ။ "ဖျောက်ထားသည်များ ပြ" ကို အချိန်မရွေး ဖွင့်နိုင်သည်။
    }

journal.window.facets.activities.hide.group.confirm.cancel = ဆက်ပြထား

journal.window.facets.activities.hide.group.confirm.title = ကိုယ်လက်လေ့ကျင့်ခန်းဆိုင်ရာ သိမ်းထားသည့် အချက်အလက် { $count } ခုလုံး ဖျောက်မည်လား။

journal.window.facets.activities.history.changed.fields = { $field_group ->
    *[title] ခေါင်းစဉ်ကို ပြောင်းခဲ့သည်
     [description] ဖော်ပြချက်ကို ပြောင်းခဲ့သည်
     [details] ကိုယ်တိုင် ရေးထားသည့် အကြောင်းကို ပြောင်းခဲ့သည်
     [title-description] ခေါင်းစဉ်နှင့် ဖော်ပြချက်ကို ပြောင်းခဲ့သည်
     [title-details] ခေါင်းစဉ်နှင့် ကိုယ်တိုင် ရေးထားသည့် အကြောင်းကို ပြောင်းခဲ့သည်
     [description-details] ဖော်ပြချက်နှင့် ကိုယ်တိုင် ရေးထားသည့် အကြောင်းကို ပြောင်းခဲ့သည်
     [title-description-details] ခေါင်းစဉ်၊ ဖော်ပြချက်နှင့် ကိုယ်တိုင် ရေးထားသည့် အကြောင်းကို ပြောင်းခဲ့သည်
    }

journal.window.facets.activities.history.changed.unclassified = ပြောင်းခဲ့သည်{ $slot1 }

journal.window.facets.activities.history.corrected.lines = { $quantity ->
    *[other] စာကြောင်း { $count } ကြောင်းကို မည်သူပြောခဲ့ကြောင်း ပြင်ခဲ့သည်
    }

journal.window.facets.activities.history.found.stream = { $stream_name } မှ အပိုင်းများထဲတွင် တွေ့ရှိခဲ့သည်

journal.window.facets.activities.history.remove.description = ဖယ်ရှား — { $recorded_change }

journal.window.facets.activities.history.suggested.agent = { $agent } က အကြံပြုခဲ့သည်

journal.window.facets.activities.history.undo.receipt = ပြင်ဆင်ချက်ကို ပြန်ရုပ်သိမ်းပြီး။ ဤရက်အတွက် နေ့စဉ်အနှစ်ချုပ်ကို အပ်ဒိတ်လုပ်နေသည်။

journal.window.facets.activities.history.undo.receipt.body = ပြင်ဆင်ချက်ကို ပြန်ရုပ်သိမ်းပြီး။

journal.window.facets.activities.history.undo.subline = အချိန်ထပ်နေသော လုပ်ဆောင်ချက်များကိုလည်း မူလအတိုင်း ပြန်ထားမည်။

journal.window.facets.activities.line.correction.help = အဖြေက အမှန်ခြစ်ထားသည့် စာကြောင်းများအတွက်သာ ဖြစ်သည်။ ပြောသူတို့၏ အသံအတွက် မသက်ရောက်ပါ။ အသံတစ်ခုကို ဂျာနယ်အား သင်ပေးရန် သို့မဟုတ် ဂျာနယ်သိထားသည့် အသံများကို စီစဉ်ရန် { $speakers_start }ပြောသူများ{ $speakers_end } သို့ သွားပါ။

journal.window.facets.activities.line.drawer.count = { $quantity ->
    *[other] စာကြောင်း { $count } ကြောင်း
    }

journal.window.facets.activities.line.play.time = { $time } က ပြောခဲ့သည့် စာကြောင်းကို ဖွင့်

journal.window.facets.activities.line.question.selected = { $quantity ->
    *[other] အမှန်ခြစ်ထားသည့် စာကြောင်း { $count } ကြောင်းကို မည်သူ ပြောခဲ့ပါသနည်း။
    }

journal.window.facets.activities.months.short.apr = ဧပြီ

journal.window.facets.activities.months.short.aug = ဩဂုတ်

journal.window.facets.activities.months.short.dec = ဒီဇင်ဘာ

journal.window.facets.activities.months.short.feb = ဖေဖော်ဝါရီ

journal.window.facets.activities.months.short.jan = ဇန်နဝါရီ

journal.window.facets.activities.months.short.jul = ဇူလိုင်

journal.window.facets.activities.months.short.jun = ဇွန်

journal.window.facets.activities.months.short.mar = မတ်

journal.window.facets.activities.months.short.may = မေ

journal.window.facets.activities.months.short.nov = နိုဝင်ဘာ

journal.window.facets.activities.months.short.oct = အောက်တိုဘာ

journal.window.facets.activities.months.short.sep = စက်တင်ဘာ

journal.window.facets.activities.people.recorded.more = { $quantity ->
    *[other] { $first_person }၊ { $second_person } နှင့် အခြား { $others } ဦးတို့နှင့်အတူ
    }

journal.window.facets.activities.people.recorded.one = { $person } နှင့်အတူ

journal.window.facets.activities.people.recorded.two = { $first_person } နှင့် { $second_person } တို့နှင့်အတူ

journal.window.facets.activities.response.detail.disallowed.fields = ပြင်ဆင်ချက်တွင် ခွင့်မပြုသည့် အကွက်များ ပါသည် — { $field_list }

journal.window.facets.activities.response.detail.previous.answer.unreadable = ဤပြင်ဆင်ချက်ဖြင့် အစားထိုးခဲ့သည့် အဖြေကို ဖတ်မရပါ — { $read_error }

journal.window.facets.activities.response.detail.segment.outside.activity = { $segment_path } သည် ဤလုပ်ဆောင်ချက်၏ အပိုင်းတစ်ပိုင်း မဟုတ်ပါ

journal.window.facets.activities.response.error.detail.activities.couldn.t.be.updated.right = လုပ်ဆောင်ချက်များကို အခြားလုပ်ဆောင်မှုက သုံးနေသဖြင့် ယခု အပ်ဒိတ်လုပ်မရပါ။ ခဏနေမှ ထပ်စမ်းပါ။

journal.window.facets.activities.response.error.detail.day.must.not.be.after.today = day သည် ယနေ့ထက် နောက်မကျရပါ

journal.window.facets.activities.response.error.detail.day.not.found = ရက်ကို ရှာမတွေ့ပါ

journal.window.facets.activities.response.error.detail.each.line.names.its.stream.segment = စာကြောင်းတိုင်းတွင် stream၊ segment၊ source နှင့် sentence_id ပါရမည်

journal.window.facets.activities.response.error.detail.facet.must.not.be.empty = facet ထဲတွင် တန်ဖိုးတစ်ခု ပါရမည်

journal.window.facets.activities.response.error.detail.invalid.month.format.expected.yyyymm = လပုံစံ မမှန်ပါ။ { $slot1 } ဖြစ်ရမည်

journal.window.facets.activities.response.error.detail.lines.must.be.a.list.of = lines သည် စာကြောင်းစာရင်း ဖြစ်ရမည်

journal.window.facets.activities.response.error.detail.only.a.record.in.a.group = အနည်းဆုံး နှစ်ခုပါသည့် အုပ်စုထဲမှ အချက်အလက်ကိုသာ ခွဲထုတ်နိုင်သည်

journal.window.facets.activities.response.error.detail.patch.must.be.a.non.empty = patch ကို အကွက်ပါသည့် object ပုံစံဖြင့် ပေးရမည်

journal.window.facets.activities.response.error.detail.patch.must.not.be.empty = patch ထဲတွင် အကွက်တစ်ခု အနည်းဆုံး ပါရမည်

journal.window.facets.activities.response.error.detail.playback.must.be.true.or.false = playback သည် true သို့မဟုတ် false ဖြစ်ရမည်

journal.window.facets.activities.response.error.detail.position.timestamp.and.actor.name.the = position၊ timestamp နှင့် actor က ဖယ်ရှားမည့် ပြင်ဆင်ချက်ကို သတ်မှတ်သည်

journal.window.facets.activities.response.error.detail.removing.an.edit.needs.the.owner = ပြင်ဆင်ချက်ကို ဖယ်ရှားရန် ပိုင်ရှင် လိုအပ်သည်

journal.window.facets.activities.response.error.detail.saying.who.said.a.line.needs = စာကြောင်းကို မည်သူ ပြောကြောင်း သတ်မှတ်ရန် ဂျာနယ်ပိုင်ရှင် လိုသည်

journal.window.facets.activities.response.error.detail.separating.a.group.needs.the.owner = အုပ်စုကို ခွဲထုတ်ရန် ပိုင်ရှင် လိုအပ်သည်

journal.window.facets.activities.response.error.detail.source.must.be.user = source သည် { $slot1 } ဖြစ်ရမည်

journal.window.facets.activities.response.error.detail.speaker.is.kind.owner.kind.person = speaker သည် { $slot1 }၊ { $slot2 } သို့မဟုတ် { $slot3 } ဖြစ်ရမည်

journal.window.facets.activities.response.error.detail.title.must.not.be.empty = title ထဲတွင် တန်ဖိုးတစ်ခု ပါရမည်

journal.window.facets.activities.response.error.message.activities.couldn.t.be.updated.right = လုပ်ဆောင်ချက်များကို အခြားလုပ်ဆောင်မှုက သုံးနေသဖြင့် ယခု အပ်ဒိတ်လုပ်မရပါ။ ခဏနေမှ ထပ်စမ်းပါ။

journal.window.facets.activities.response.error.message.only.you.can.remove.a.correction = သင်တစ်ဦးတည်းသာ ပြင်ထားသည့်အချက်ကို ဖယ်ရှားနိုင်သည်။

journal.window.facets.activities.response.error.message.only.you.can.say.who.said = ဤစာကြောင်းများကို မည်သူပြောခဲ့ကြောင်း သင်သာ သတ်မှတ်နိုင်သည်။

journal.window.facets.activities.response.error.message.only.you.can.separate.a.group = သင်တစ်ဦးတည်းသာ အုပ်စုကို ခွဲထုတ်နိုင်သည်။

journal.window.facets.activities.response.error.message.that.activity.couldn.t.be.created = ထိုလုပ်ဆောင်ချက် ရှိပြီးသားဖြစ်သဖြင့် ဖန်တီးမရပါ။

journal.window.facets.activities.response.error.message.that.activity.isn.t.in.the = ထိုလုပ်ဆောင်ချက် ကဏ္ဍထဲတွင် မရှိပါ။

journal.window.facets.activities.response.error.message.that.activity.setting.couldn.t.be = ထိုလုပ်ဆောင်ချက် ဆက်တင်ကို သုံးမရပါ။

journal.window.facets.activities.response.error.message.that.day.couldn.t.be.used = ထိုရက်ကို သုံး၍မရပါ။

journal.window.facets.activities.response.error.message.that.edit.couldn.t.be.removed = ထိုပြင်ဆင်ချက်ကို ဖယ်ရှားမရပါ။

journal.window.facets.activities.response.error.message.that.month.couldn.t.be.used = ရွေးထားသည့်လကို သုံး၍မရပါ။

journal.window.facets.activities.response.error.message.that.request.didn.t.finish = ထိုတောင်းဆိုချက် မပြီးပါ။

journal.window.facets.activities.response.error.message.this.isn.t.grouped.with.anything = ဤအချက်ကို မည်သည့်အရာနှင့်မျှ အုပ်စုဖွဲ့မထားပါ။

journal.window.facets.activities.response.error.message.this.record.is.being.moved.you = ဤအချက်အလက်ကို ရွှေ့နေသည်။ ရွှေ့ပြီးလျှင် ပြင်နိုင်သည်။

journal.window.facets.activities.response.error.message.who.said.those.lines.couldn.t = ထိုစာကြောင်းများကို မည်သူပြောခဲ့ကြောင်း သိမ်းမရပါ။

journal.window.facets.activities.scope.selected.facet = { $facet_name } ကို ပြနေသည်

journal.window.facets.activities.timeline.item.hidden = { $time_range }၊ { $facet_name }၊ ဖျောက်ထားသည် — { $activity_title }

journal.window.facets.activities.timeline.item.hidden.source = { $time_range }၊ { $facet_name }၊ { $stream_name }၊ ဖျောက်ထားသည် — { $activity_title }

journal.window.facets.activities.timeline.item.visible = { $time_range }၊ { $facet_name } — { $activity_title }

journal.window.facets.activities.timeline.item.visible.source = { $time_range }၊ { $facet_name }၊ { $stream_name } — { $activity_title }

journal.window.facets.activities.tip.body = လုပ်ဆောင်ချက်များသည် အသံဖိုင်များ၊ မျက်နှာပြင်များ၊ မှတ်စုများနှင့် ဓာတ်ပုံများမှ ထုတ်ယူသည့် သီးခြား အချိန်ပိုင်းများ ဖြစ်သည်။ တစ်ခုစီက ကဏ္ဍတစ်ခုတွင် ပါသည်။ ပိုကျယ်သည့် ဖြစ်ရပ်တစ်ခုနှင့် ဆက်စပ်သည့် လုပ်ဆောင်ချက်များကို ဂျာနယ်က အတွေ့အကြုံများအဖြစ်လည်း စုစည်းသည်။

journal.window.facets.activities.tip.dismiss = သိပါပြီ

journal.window.facets.activities.tip.heading = လုပ်ဆောင်ချက်များအကြောင်း

journal.window.facets.activities.tip.schematic.activity = လုပ်ဆောင်ချက်တစ်ခု

journal.window.facets.activities.tip.schematic.activity.sub = ကဏ္ဍတစ်ခုထဲတွင် အာရုံစိုက်ထားသည့် အချိန်ပိုင်း

journal.window.facets.activities.tip.schematic.experience = အတွေ့အကြုံ

journal.window.facets.activities.tip.schematic.experience.sub = ထင်ရှားသည့်အခါ ဤနေရာတွင် စုစည်းသည်

journal.window.facets.activities.tip.schematic.segments = အပိုင်းများ

journal.window.facets.activities.tip.schematic.segments.sub = အသံဖိုင်များ၊ မျက်နှာပြင်များ၊ ဓာတ်ပုံများ

journal.window.facets.activities.window.explanation.a.line.shows.the.wrong.person = စာကြောင်းတစ်ကြောင်းတွင် ပြောသူ မှားနေသည်

journal.window.facets.activities.window.explanation.activities.appear.here.a.little.while = လုပ်ဆောင်ချက်များ ပြီးဆုံးပြီး သိပ်မကြာမီ ဤနေရာတွင် ပေါ်လာမည်။ အကြောင်းအရာ ထပ်ဝင်လာလျှင် ထပ်တိုးနိုင်သည်။

journal.window.facets.activities.window.explanation.added.with.the.solstone.command = solstone ကွန်မန်းဖြင့် ထည့်ခဲ့သည်

journal.window.facets.activities.window.explanation.as.the.day.goes.on.activities = တစ်နေ့တာအတွင်း မျှဝေသည့် အကြောင်းအရာမှ လုပ်ဆောင်ချက်များ ဤနေရာတွင် ပေါ်လာမည်။

journal.window.facets.activities.window.explanation.can.t.be.read.right.now = ယခု ဖတ်မရပါ

journal.window.facets.activities.window.explanation.changed.with.the.solstone.command = solstone ကွန်မန်းဖြင့် ပြောင်းခဲ့သည်

journal.window.facets.activities.window.explanation.couldn.t.load.the.people.in = ဂျာနယ်ထဲမှ လူများကို ဖွင့်မရပါ။

journal.window.facets.activities.window.explanation.couldn.t.remove.that.try.again = ထိုအရာကို ဖယ်ရှားမရပါ။ ခဏနေမှ ထပ်စမ်းပါ။

journal.window.facets.activities.window.explanation.couldn.t.save.that.try.again = ထိုအရာကို သိမ်းမရပါ။ ခဏနေမှ ထပ်စမ်းပါ။

journal.window.facets.activities.window.explanation.couldn.t.save.your.changes.are = သိမ်းမရပါ။ ပြင်ဆင်ချက်များ ဤနေရာတွင် ရှိနေသေးသဖြင့် ထပ်စမ်းနိုင်သည်။

journal.window.facets.activities.window.explanation.found.in.segments.from.an.unknown = မသိရသေးသော ရင်းမြစ်မှ အပိုင်းများထဲတွင် တွေ့ရှိခဲ့သည်

journal.window.facets.activities.window.explanation.found.in.segments.from.more.than = ရင်းမြစ် တစ်ခုထက်ပိုမှ အပိုင်းများထဲတွင် တွေ့ရှိခဲ့သည်

journal.window.facets.activities.window.explanation.grew.as.more.of.it.came = အကြောင်းအရာ ထပ်ဝင်လာသဖြင့် တိုးလာသည်

journal.window.facets.activities.window.explanation.hidden.it.s.still.in.your = မြင်ကွင်းများ၊ ရှာဖွေမှုနှင့် အေးဂျင့် တောင်းဆိုချက်အသစ်များမှ ဖျောက်ထားသည်။ သင့်ဂျာနယ်ထဲတွင် ရှိနေဆဲ ဖြစ်သည်။

journal.window.facets.activities.window.explanation.hidden.with.the.solstone.command = solstone ကွန်မန်းဖြင့် ဖျောက်ခဲ့သည်

journal.window.facets.activities.window.explanation.it.won.t.join.this.group = ဤအုပ်စုထဲ ပြန်မပါဝင်တော့ပါ။ ဘာမှ မဖျက်ပါ။

journal.window.facets.activities.window.explanation.lines.your.journal.credits.to.you = ဂျာနယ်က သင်ပြောခဲ့သည်ဟု သတ်မှတ်ထားသည့် စာကြောင်းများ

journal.window.facets.activities.window.explanation.more.than.one.source = ရင်းမြစ် တစ်ခုထက်ပိုသည်

journal.window.facets.activities.window.explanation.no.activities.on.this.day = ဤရက်တွင် လုပ်ဆောင်ချက် မရှိပါ

journal.window.facets.activities.window.explanation.no.longer.in.your.journal = ဂျာနယ်ထဲတွင် မရှိတော့ပါ

journal.window.facets.activities.window.explanation.no.one.in.your.journal.matches = ထိုအချက်နှင့် ကိုက်ညီသူ ဂျာနယ်ထဲတွင် မရှိပါ။

journal.window.facets.activities.window.explanation.on.your.calendar.then = ထိုအချိန်က သင့်ပြက္ခဒိန်ပေါ်တွင် ရှိခဲ့သည်

journal.window.facets.activities.window.explanation.other.facets.have.activities.on.this = ဤရက်တွင် အခြားကဏ္ဍများထဲ လုပ်ဆောင်ချက်များ ရှိသည်။

journal.window.facets.activities.window.explanation.part.of.it.removed = တစ်စိတ်တစ်ပိုင်း ဖယ်ရှားပြီး

journal.window.facets.activities.window.explanation.pick.an.activity.to.see.what = မည်သည့်အရာကို အခြေခံထားကြောင်း ကြည့်ရန် လုပ်ဆောင်ချက်တစ်ခု ရွေးပါ။

journal.window.facets.activities.window.explanation.say.it.the.way.you.d = မိတ်ဆွေတစ်ဦးအား ပြောသကဲ့သို့ ပြောပါ — မည်သူ မည်သည်လုပ်ခဲ့သနည်း၊ မည်သည်ဆုံးဖြတ်ခဲ့သနည်း၊ မည်သည်တို့ ကျန်သေးသနည်း။

journal.window.facets.activities.window.explanation.seen.as.cancelled.or.declined = ပယ်ဖျက်ထားသည် သို့မဟုတ် ငြင်းထားသည်ဟု တွေ့သည်

journal.window.facets.activities.window.explanation.some.of.those.lines.aren.t = ထိုစာကြောင်းအချို့က ဤလုပ်ဆောင်ချက်ထဲတွင် မပါပါ။

journal.window.facets.activities.window.explanation.someone.i.don.t.know = မသိသူတစ်ဦး

journal.window.facets.activities.window.explanation.tell.your.journal.in.your.own = ကိုယ့်စကားနှင့် ဂျာနယ်ကို ပြောပြပါ

journal.window.facets.activities.window.explanation.that.changed.since.it.was.shown = ပြခဲ့ပြီးနောက် ထိုအချက် ပြောင်းသွားသည်။ ယခု အခြေအနေက ဤသို့ပါ။

journal.window.facets.activities.window.explanation.that.person.can.t.be.chosen = ထိုသူကို ရွေးမရပါ။ အခြားတစ်ဦး သို့မဟုတ် မသိသူတစ်ဦးကို ရွေးပါ။

journal.window.facets.activities.window.explanation.the.journal.adds.activities.as.it = မျှဝေထားသမျှကို စီမံလုပ်ဆောင်ရင်း ဂျာနယ်က လုပ်ဆောင်ချက်များ ထည့်သည်။

journal.window.facets.activities.window.explanation.these.lines.can.t.take.an = ဤစာကြောင်းများကို မည်သူပြောခဲ့ကြောင်း ဖြေဆို၍မရပါ။ ဖြစ်ခဲ့သည့်အကြောင်းကို ဂျာနယ်အား ပြောပြနိုင်သည်။

journal.window.facets.activities.window.explanation.these.lines.have.changed.since.they = ဤစာကြောင်းများ ပြခဲ့ပြီးနောက် ပြောင်းသွားသည်။ နောက်သို့ သွားပြီး ပြန်ဖွင့်ပါ။

journal.window.facets.activities.window.explanation.this.was.a.recording.or.video = အသံဖိုင် သို့မဟုတ် ဗီဒီယို ဖွင့်ထားခြင်း ဖြစ်သည်

journal.window.facets.activities.window.explanation.tick.the.lines.you.want.to = ပြင်လိုသည့် စာကြောင်းများကို ယခင် အမှန်ခြစ်ပါ။

journal.window.facets.activities.window.explanation.unhidden.with.the.solstone.command = solstone ကွန်မန်းဖြင့် ပြန်ပြခဲ့သည်

journal.window.facets.activities.window.explanation.unhide.the.day.on.the.body = ခန္ဓာကိုယ် စာမျက်နှာတွင် ထိုရက်ကို ပြန်ပြ

journal.window.facets.activities.window.explanation.what.it.s.based.on = အခြေခံထားသည့် အချက်များ

journal.window.facets.activities.window.explanation.who.said.the.lines.you.ticked = အမှန်ခြစ်ထားသည့် စာကြောင်းများကို မည်သူ ပြောခဲ့ပါသနည်း။

journal.window.facets.activities.window.explanation.yes.it.was.playing = ဟုတ်သည်၊ ဖွင့်ထားခဲ့သည်

journal.window.facets.activities.window.explanation.you.hid.this.day.s.body = ဤရက်၏ ခန္ဓာကိုယ် အချက်အလက်ကို ကိုယ်တိုင် ဖျောက်ခဲ့သည်

journal.window.facets.activities.window.explanation.you.said.this.was.a.recording = အသံဖိုင် သို့မဟုတ် ဗီဒီယို ဖွင့်ထားခဲ့ကြောင်း ပြောခဲ့သည်

journal.window.facets.activities.window.explanation.you.told.your.journal.what.happened = ဖြစ်ခဲ့သည့် အကြောင်းကို ဂျာနယ်အား ပြောခဲ့သည်

journal.window.facets.activities.window.explanation.your.account.of.it = ကိုယ်တိုင် ပြောပြထားသည့် အကြောင်း

journal.window.facets.activities.window.explanation.your.earlier.answers.about.who.spoke = ဤနေရာတွင် မည်သူပြောခဲ့ကြောင်း ယခင်ဖြေထားသည်ကို ဖတ်မရသဖြင့် ဤအဖြေကို မသိမ်းခဲ့ပါ။

journal.window.facets.activities.window.explanation.your.journal.doesn.t.know.which = ဂျာနယ်က မည်သူသည် သင်ဖြစ်ကြောင်း မသိသေးသောကြောင့် သင်ပြောသည့် စာကြောင်းများအဖြစ် မမှတ်သားနိုင်ပါ။

journal.window.facets.activities.window.explanation.your.journal.will.think.this.through = အခြားသူ မပါဝင်ဘဲ ကိုယ်တိုင် ကြည့်ခဲ့သည့် သို့မဟုတ် နားထောင်ခဲ့သည့် အကြောင်းအရာအဖြစ် ဂျာနယ်က ပြန်စဉ်းစားမည်။

journal.window.facets.awareness.response.detail.multiple.import.answers = { $slot1 } ထဲမှ တစ်ခုတည်းကို ပေးပါ။ ရရှိသည်မှာ { $answer_list } ဖြစ်သည်။

journal.window.facets.awareness.response.detail.unknown.section = "{ $section_name }" အမည်ရှိ သိရှိမှုကဏ္ဍ မရှိပါ

journal.window.facets.awareness.response.detail.unreadable.settings = { $settings_path } မှ ဆက်တင်ဖိုင်ကို ဖတ်မရပါ။ ဆက်တင်များ မပြောင်းပါ။ ဖိုင်ကို ပြုပြင်ပါ သို့မဟုတ် { $slot3 } ကို အရန်မိတ္တူမှ ပြန်ယူပြီး ထပ်စမ်းပါ။

journal.window.facets.awareness.response.error.detail.kind.is.required = kind လိုအပ်သည်

journal.window.facets.awareness.response.error.detail.no.request.body = တောင်းဆိုချက်၏ အဓိကစာသား မပါပါ

journal.window.facets.awareness.response.error.detail.request.body.must.be.a.json = တောင်းဆိုချက်ကို { $slot1 } object ပုံစံဖြင့် ပေးရမည်

journal.window.facets.awareness.response.error.message.a.required.field.is.missing = လိုအပ်သည့် အကွက်တစ်ခု မပါပါ။

journal.window.facets.awareness.response.error.message.one.of.those.values.couldn.t = ထိုတန်ဖိုးများထဲမှ တစ်ခုကို သုံး၍မရပါ။

journal.window.facets.awareness.response.error.message.that.json.request.couldn.t.be = ထို { $slot1 } တောင်းဆိုချက်ကို ဖတ်မရပါ။

journal.window.facets.awareness.response.error.message.that.part.of.your.journal.couldn = ဂျာနယ်၏ ထိုအပိုင်းကို ရှာမတွေ့ပါ။

journal.window.facets.awareness.response.error.message.that.request.didn.t.finish = ထိုတောင်းဆိုချက် မပြီးပါ။

journal.window.facets.awareness.response.error.message.that.request.had.no.data.in = ထိုတောင်းဆိုချက်တွင် ဒေတာ မပါပါ။

journal.window.facets.awareness.response.error.message.the.awareness.operation.is.busy = သိရှိမှုဆိုင်ရာ လုပ်ဆောင်မှု အလုပ်များနေသည်။

journal.window.facets.awareness.response.error.message.your.settings.couldn.t.be.read = ဆက်တင်များကို ဖတ်မရပါ။

journal.window.facets.awareness.response.imports.busy.detail = ထည့်သွင်းမှုများ လုပ်ဆောင်နေသည်။ ထပ်စမ်းပါ

journal.window.facets.awareness.response.one.import.answer = { $slot1 } ထဲမှ တစ်ခုတည်းကို ပေးပါ

journal.window.facets.curation.ambiguity.question = "{ $ambiguous_name }" နှင့် မည်သည့်အရာ ကိုက်ညီသနည်း။

journal.window.facets.curation.button.label.try.again = ထပ်စမ်းပါ

journal.window.facets.curation.disclosure.label.source.evidence = ရင်းမြစ်မှ အထောက်အထား

journal.window.facets.curation.disclosure.label.technical.details = နည်းပညာ အသေးစိတ်

journal.window.facets.curation.evidence.showing.partial = { $shown_quantity ->
    *[other] { $total_quantity ->
        *[other] { $total }
        } ခုအနက် { $shown } ခု ပြနေသည်
    }

journal.window.facets.curation.evidence.total.pieces = { $quantity ->
   *[other] အခိုက်အတန့် { $count } ခု
    }

journal.window.facets.curation.facet.additional.names = { $alias_list } ဟုလည်း တွေ့ရသည်။

journal.window.facets.curation.facet.create.question = "{ $facet_name }" ကဏ္ဍကို ဖန်တီးမည်လား။

journal.window.facets.curation.facet.create.scope = သင့်ဂျာနယ်၏ အစိတ်အပိုင်းတစ်ခုသည် လက်ရှိ ကဏ္ဍများနှင့် ကောင်းစွာ မကိုက်ညီပါ။ ကဏ္ဍအသစ်သည် ဗလာဖြင့် စတင်ပြီး နောင်ရက်များမှ အကြောင်းအရာများ ဝင်လာမည်။ ယခင် လုပ်ဆောင်ချက်များ မူလနေရာတွင် ဆက်ရှိမည်။ နောက်မှ ဆက်တင်များတွင်လည်း ဖန်တီးနိုင်သည်။

journal.window.facets.curation.facet.dismissed.receipt = "{ $facet_name }" ကို ပယ်လိုက်သည်။ နောက်ထပ် အကြံပြုတော့မည် မဟုတ်ပါ။

journal.window.facets.curation.list.items = { $preceding_items } နှင့် { $last_item }

journal.window.facets.curation.pair.combined.receipt = အသံတစ်သံအဖြစ် ပေါင်းစည်းပြီး။

journal.window.facets.curation.pair.confirm.action = အသံများ ပေါင်းစည်း

journal.window.facets.curation.pair.confirm.body = သူတို့၏ အသံနမူနာများကို အသံတစ်သံအဖြစ် အပြီးပေါင်းစည်းမည်။ အသံမှ ကူးထားသည့်စာများနှင့် လူများတွင် လောလောဆယ် ဘာမှ မပြောင်းပါ။

journal.window.facets.curation.pair.confirm.cancel = သီးခြားစီ ထား

journal.window.facets.curation.pair.confirm.title = ဤအသံနှစ်သံကို ပေါင်းစည်းမည်လား။

journal.window.facets.curation.pair.listen = နားထောင်

journal.window.facets.curation.placeholder.this.is.a.speaker.label.not = ဤအရာသည် ပြောသူအညွှန်း ဖြစ်သည်၊ အမည်မဟုတ်ပါ

journal.window.facets.curation.preview.activities.count = { $quantity ->
    *[other] ပြောင်းမည့် လုပ်ဆောင်ချက်မှတ်တမ်း — { $count }
    }

journal.window.facets.curation.preview.aliases = ထည့်မည့် အခြားခေါ်အမည် — { $aliases }

journal.window.facets.curation.preview.emails.count = { $quantity ->
    *[other] ထည့်မည့် အီးမေးလ်လိပ်စာ — { $count }
    }

journal.window.facets.curation.preview.facet.links = { $moved_quantity ->
    *[other] ကဏ္ဍဆက်စပ်မှုများ — { $moved } ခု ရွှေ့မည်၊ { $merged_quantity ->
        *[other] { $merged } ခု ပေါင်းစည်းမည်
        }
    }

journal.window.facets.curation.preview.notes.count = { $quantity ->
    *[other] ပေါင်းစည်းမည့်အမည်အောက်မှ မှတ်စု — { $count }
    }

journal.window.facets.curation.preview.observations.count = { $quantity ->
    *[other] ရွှေ့မည့် မှတ်စု — { $count }
    }

journal.window.facets.curation.preview.speaker.labels.count = { $quantity ->
    *[other] ပြောင်းမည့် ပြောသူအညွှန်း — { $count }
    }

journal.window.facets.curation.preview.speaker.segments = { $labels_quantity ->
    *[other] ပြောသူအညွှန်း အပ်ဒိတ်များ — အညွှန်း { $labels } ခု၊ { $corrections_quantity ->
        *[other] ပြင်ဆင်ချက် { $corrections } ခု
        }
    }

journal.window.facets.curation.preview.voice.samples = { $added_quantity ->
    *[other] ရွှေ့မည့် အသံနမူနာများ — { $added } ခု ထည့်မည်၊ { $total_quantity ->
        *[other] စုစုပေါင်း { $total } ခု
        }
    }

journal.window.facets.curation.response.batch.candidate.identity.missing = ရွေးစရာထဲတွင် facet၊ source_slug သို့မဟုတ် target_slug မပါပါ

journal.window.facets.curation.response.candidate.absent = ရွေးစရာကို ရှာမတွေ့ပါ

journal.window.facets.curation.response.candidate.accept.status = အခြေအနေ{ $slot1 }{ $status } ဖြစ်နေသည့် ရွေးစရာကို လက်ခံမရပါ

journal.window.facets.curation.response.candidate.dismiss.status = အခြေအနေ{ $slot1 }{ $status } ဖြစ်နေသည့် ရွေးစရာကို ပိတ်မရပါ

journal.window.facets.curation.response.candidate.kept.name.missing = "{ $name }" ကို "{ $kept }" ထဲ ပေါင်းစည်းပြီးဖြစ်ပြီး မူလအမည်ကို မသိမ်းထားပါ။ မှတ်သားထားသည့် အရာများ စာမျက်နှာတွင် "{ $kept }" ၏ အခြားခေါ်အမည်များထဲ "{ $name }" ကို ထည့်ပြီး ပြန်လက်ခံပါ။

journal.window.facets.curation.response.candidate.preview.status = အခြေအနေ{ $slot1 }{ $status } ဖြစ်နေသည့် ရွေးစရာကို အစမ်းကြည့်မရပါ

journal.window.facets.curation.response.copy.action.failed = မအောင်မြင်ပါ။ ထပ်စမ်းပါ။

journal.window.facets.curation.response.copy.ambiguity.body = "{ $slot1 }" နှင့် မည်သည့်အရာ ကိုက်ညီသနည်း။

journal.window.facets.curation.response.copy.ambiguity.choose.action = { $slot1 } ကို ရွေး

journal.window.facets.curation.response.copy.ambiguity.dismiss.action = ဤထဲတွင် မပါပါ

journal.window.facets.curation.response.copy.ambiguity.origin.label = တွေ့ရှိရာ

journal.window.facets.curation.response.copy.empty.state = ယခု ပြန်စစ်ရန် မရှိပါ။

journal.window.facets.curation.response.copy.entity.batch.confirm.dismiss.action = အားလုံးကို တစ်ခုစီ ခွဲထား

journal.window.facets.curation.response.copy.entity.batch.confirm.merge.action = အားလုံး ပေါင်းစည်း

journal.window.facets.curation.response.copy.entity.batch.dismiss.action = ရွေးထားသည်များကို သီးခြားစီ ထား

journal.window.facets.curation.response.copy.entity.batch.dismiss.lead = ဤအတွဲများကို သီးခြားစီ ထားမည်

journal.window.facets.curation.response.copy.entity.batch.dismiss.summary = { $slot2 } တွဲအနက် { $slot1 } တွဲကို သီးခြားစီ ထားပြီး။

journal.window.facets.curation.response.copy.entity.batch.failed.note = အောက်တွင် { $slot1 } ခု စစ်ဆေးရန် ကျန်သေးသည်။

journal.window.facets.curation.response.copy.entity.batch.merge.action = ရွေးထားသည်များကို ပေါင်းစည်း

journal.window.facets.curation.response.copy.entity.batch.merge.lead = ဤအတွဲများကို ပေါင်းစည်းမည်။ ပေါင်းစည်းမှုကို ပြန်ရုပ်သိမ်းမရပါ။

journal.window.facets.curation.response.copy.entity.batch.merge.summary = { $slot2 } တွဲအနက် { $slot1 } တွဲ ပေါင်းစည်းပြီး။

journal.window.facets.curation.response.copy.entity.body = "{ $slot1 }" နှင့် "{ $slot2 }" တို့သည် တစ်ခုတည်းနှင့် တူသည်။ ပေါင်းစည်းမည်လား။

journal.window.facets.curation.response.copy.entity.cancel.action = ပယ်ဖျက်

journal.window.facets.curation.response.copy.entity.confirm.action = ပေါင်းစည်းရန် အတည်ပြု

journal.window.facets.curation.response.copy.entity.dismiss.action = သီးခြားစီ ထား

journal.window.facets.curation.response.copy.entity.done.for.now.action = လောလောဆယ် ပြီးပြီ

journal.window.facets.curation.response.copy.entity.facets.label = ({ $slot1 } ထဲတွင်)

journal.window.facets.curation.response.copy.entity.group.lede = ဤ { $slot1 } တွဲက ဆင်တူသည်။ အမည်များ ရှင်းလင်းစေရန် ပေါင်းစည်းနိုင်သည်။

journal.window.facets.curation.response.copy.entity.merge.action = ပေါင်းစည်း

journal.window.facets.curation.response.copy.entity.preview.empty = ဤပေါင်းစည်းမှုအတွက် ဂျာနယ်ကို ပြောင်းစရာ မလိုပါ။

journal.window.facets.curation.response.copy.entity.preview.errors = အပိုင်းအချို့၏ အပ်ဒိတ်များကို စစ်ဆေးရန် လိုနိုင်သည်။

journal.window.facets.curation.response.copy.entity.preview.lead = မပေါင်းစည်းမီ ပြောင်းလဲမည့်အချက်များကို ကြည့်ပါ။ ပေါင်းစည်းမှုကို ပြန်ရုပ်သိမ်းမရပါ။

journal.window.facets.curation.response.copy.entity.progress.label = { $slot1 } ခု ပြန်စစ်ပြီး · { $slot2 } ခု ကျန်

journal.window.facets.curation.response.copy.entity.select.all.action = အားလုံး ရွေး

journal.window.facets.curation.response.copy.entity.show.rest.action = ကျန်သည်များ ပြ ({ $slot1 })

journal.window.facets.curation.response.copy.facet.body = ဂျာနယ် လုပ်ဆောင်ချက်များသည် ကဏ္ဍများနှင့် ကောင်းစွာ မကိုက်ညီပါ။ "{ $slot1 }" ကဏ္ဍ ဖန်တီးမည်လား။

journal.window.facets.curation.response.copy.facet.create.action = ကဏ္ဍ ဖန်တီး

journal.window.facets.curation.response.copy.facet.dismiss.action = ထပ်မအကြံပြုပါနှင့်

journal.window.facets.curation.response.copy.heading = အကြံပြုချက်များ

journal.window.facets.curation.response.copy.preview.activities = ပြောင်းမည့် လုပ်ဆောင်ချက်မှတ်တမ်း

journal.window.facets.curation.response.copy.preview.akas.label = ထည့်မည့် အခြားခေါ်အမည်

journal.window.facets.curation.response.copy.preview.emails.label = ထည့်မည့် အီးမေးလ်လိပ်စာ

journal.window.facets.curation.response.copy.preview.facets.label = ကဏ္ဍဆက်စပ်မှုများ

journal.window.facets.curation.response.copy.preview.labels = ပြောင်းမည့် ပြောသူအညွှန်း

journal.window.facets.curation.response.copy.preview.notes.source = ပေါင်းစည်းမည့်အမည်အောက်မှ မှတ်စု

journal.window.facets.curation.response.copy.preview.observations.label = ရွှေ့မည့် မှတ်စု

journal.window.facets.curation.response.copy.preview.partial = ကဏ္ဍဆက်စပ်မှုများနှင့် ဓာတ်ပုံများကိုလည်း ပေါင်းစည်းမည်။

journal.window.facets.curation.response.copy.preview.segments.label = ပြောသူအညွှန်း အပ်ဒိတ်များ

journal.window.facets.curation.response.copy.preview.voiceprints.label = ရွှေ့မည့် အသံနမူနာများ

journal.window.facets.curation.response.copy.repair.required = { $slot1 } { $slot2 }

journal.window.facets.curation.response.copy.review.restore.action = ပြန်စစ်ရန် ပြန်ထား

journal.window.facets.curation.response.copy.speaker.body = "{ $slot1 }" နှင့် "{ $slot2 }" တို့က ပြောသူတစ်ဦးတည်း ဖြစ်နိုင်သည်။ ပေါင်းစည်းမည်လား။

journal.window.facets.curation.response.copy.speaker.candidate.pair.body = သင့်ဂျာနယ်ထဲမှ အသံနှစ်ခု ဆင်တူနေသည်။ ပေါင်းစည်းမည်လား။

journal.window.facets.curation.response.copy.speaker.candidate.pair.dismiss.action = သီးခြားစီ ထား

journal.window.facets.curation.response.copy.speaker.candidate.pair.intervals.label = အချိန်ပိုင်းများ

journal.window.facets.curation.response.copy.speaker.candidate.pair.merge.action = အသံများ ပေါင်းစည်း

journal.window.facets.curation.response.copy.speaker.candidate.pair.similarity.label = ကိုဆိုင်း

journal.window.facets.curation.response.copy.speaker.candidate.pair.source.label = အသံ 1

journal.window.facets.curation.response.copy.speaker.candidate.pair.target.label = အသံ 2

journal.window.facets.curation.response.copy.speaker.dismiss.action = သီးခြားစီ ထား

journal.window.facets.curation.response.copy.speaker.merge.action = ပေါင်းစည်းမည့်ပုံ ပြန်စစ်

journal.window.facets.curation.response.detail.missing.field = { $field_name } မပါပါ

journal.window.facets.curation.response.detail.unknown.group = ရွေးချယ်စီစဉ်မှု အုပ်စုကို မသိပါ — { $group }

journal.window.facets.curation.response.detail.unreadable.settings = { $settings_path } မှ ဆက်တင်ဖိုင်ကို ဖတ်မရပါ။ ဆက်တင်များ မပြောင်းပါ။ ဖိုင်ကို ပြုပြင်ပါ သို့မဟုတ် { $slot3 } ကို အရန်မိတ္တူမှ ပြန်ယူပြီး ထပ်စမ်းပါ။

journal.window.facets.curation.response.entity.busy.detail = မှတ်သားထားသည့် အရာ ပေါင်းစည်းရွေးစရာများ အလုပ်များနေသည်။ ထပ်စမ်းပါ

journal.window.facets.curation.response.error.detail.key.does.not.match.anchor.a = ကီးသည် { $slot1 } နှင့် မကိုက်ညီပါ

journal.window.facets.curation.response.error.detail.key.does.not.match.source.id = ကီးသည် { $slot1 } နှင့် မကိုက်ညီပါ

journal.window.facets.curation.response.error.message.a.required.field.is.missing = လိုအပ်သည့် အကွက်တစ်ခု မပါပါ။

journal.window.facets.curation.response.error.message.one.of.those.values.couldn.t = ထိုတန်ဖိုးများထဲမှ တစ်ခုကို သုံး၍မရပါ။

journal.window.facets.curation.response.error.message.that.entity.operation.couldn.t.be = မှတ်သားထားသည့် အရာအတွက် ထိုလုပ်ဆောင်မှုကို အပြီးမလုပ်နိုင်ပါ။

journal.window.facets.curation.response.error.message.that.list.isn.t.one.curation = ထိုစာရင်းကို ရွေးချယ်စီစဉ်မှုတွင် စာမျက်နှာအလိုက် ပြမရပါ။

journal.window.facets.curation.response.error.message.the.entity.operation.is.busy = မှတ်သားထားသည့် အရာအတွက် လုပ်ဆောင်မှု အလုပ်များနေသည်။

journal.window.facets.curation.response.error.message.your.settings.couldn.t.be.read = ဆက်တင်များကို ဖတ်မရပါ။

journal.window.facets.curation.response.pair.already.confirmed = အတည်ပြုထားသည့် ရွေးစရာနှစ်ခုကို ပေါင်းစည်းမရပါ

journal.window.facets.curation.response.pair.already.merged = ထိုအတွဲကို ပေါင်းစည်းပြီးသား ဖြစ်သည်

journal.window.facets.curation.response.pair.anchor.absent = ရွေးစရာ၏ အခြေခံမှတ်ကို ရှာမတွေ့ပါ

journal.window.facets.curation.response.pair.below.threshold = ထိုအတွဲက ပြန်စစ်ရန် သတ်မှတ်ချက်အောက် ရောက်နေသည်

journal.window.facets.curation.response.pair.rejected = ငြင်းထားသည့် ရွေးစရာကို ပေါင်းစည်းမရပါ

journal.window.facets.curation.response.speaker.busy.detail = ပြောသူ အကြံပြုချက်များကို လုပ်ဆောင်နေသည်။ ထပ်စမ်းပါ

journal.window.facets.curation.speaker.merge.question = "{ $source_name }" နှင့် "{ $target_name }" တို့က ပြောသူတစ်ဦးတည်း ဖြစ်နိုင်သည်။ ပေါင်းစည်းမည်လား။

journal.window.facets.curation.status.text.restore.to.review = ပြန်စစ်ရန် ပြန်ထား

journal.window.facets.curation.suggestion.display.text.another.change.is.in.progress.try = အခြားပြောင်းလဲမှု လုပ်ဆောင်နေသည်။ ခဏနေမှ ထပ်စမ်းပါ။

journal.window.facets.curation.suggestion.display.text.automatic.review = အလိုအလျောက် ပြန်စစ်ခြင်း

journal.window.facets.curation.suggestion.display.text.couldn.t.apply.that.choice.refresh = ထိုရွေးချယ်မှုကို သတ်မှတ်မရပါ။ အကြံပြုချက်များကို အသစ်ပြန်တင်ပြီး ထပ်စမ်းပါ။

journal.window.facets.curation.suggestion.display.text.couldn.t.save.that.change.try = ထိုပြောင်းလဲမှုကို သိမ်းမရပါ။ ထပ်စမ်းပါ။

journal.window.facets.curation.suggestion.display.text.facet.suggestions = ကဏ္ဍ အကြံပြုချက်များ

journal.window.facets.curation.suggestion.display.text.names.to.clarify = ရှင်းလင်းရန် အမည်များ

journal.window.facets.curation.suggestion.display.text.possible.duplicate.voices = ထပ်နေနိုင်သည့် အသံများ

journal.window.facets.curation.suggestion.display.text.show.more = ထပ်ကြည့်

journal.window.facets.curation.suggestion.display.text.this.suggestion.or.one.of.its = ဤအကြံပြုချက် သို့မဟုတ် ၎င်းနှင့် ကိုက်ညီမှုတစ်ခု မရနိုင်တော့ပါ။ အကြံပြုချက်များကို အသစ်ပြန်တင်ပါ။

journal.window.facets.curation.suggestions.accept = လက်ခံ

journal.window.facets.curation.suggestions.account.attributed.agent = { $agent_name } ရေးထားသည့် သင်၏ ပြောပြချက်

journal.window.facets.curation.suggestions.basis.agent.journal.shows = သင့်ဂျာနယ်ထဲတွင် ဤအချက်ကို တွေ့ခဲ့သည်ဟု { $agent_name } က ဆိုသည်

journal.window.facets.curation.suggestions.basis.agent.my.own.work = ကိုယ်တိုင် သိရှိသည်ဟု { $agent_name } က ဆိုသည်

journal.window.facets.curation.suggestions.basis.agent.outside.source = သင့်ဂျာနယ် အပြင်ဘက်တွင် ဤအချက်ကို တွေ့ခဲ့သည်ဟု { $agent_name } က ဆိုသည်

journal.window.facets.curation.suggestions.basis.agent.owner.said = သင် ပြောခဲ့သည်ဟု { $agent_name } က ဆိုသည်

journal.window.facets.curation.suggestions.cancel = ပယ်ဖျက်

journal.window.facets.curation.suggestions.dismiss = ပိတ်

journal.window.facets.curation.suggestions.earlier.accepted = လက်ခံခဲ့သည်

journal.window.facets.curation.suggestions.earlier.agent = ယခင် အေးဂျင့်တစ်ခု

journal.window.facets.curation.suggestions.earlier.dismissed = ပိတ်ခဲ့သည်

journal.window.facets.curation.suggestions.earlier.in.duplicates = ထပ်နေသည့်အရာ ဖြစ်နိုင်ခြေများတွင်

journal.window.facets.curation.suggestions.earlier.not.accepted = လက်မခံထားပါ

journal.window.facets.curation.suggestions.earlier.stale = ပြောင်းပြီးသား

journal.window.facets.curation.suggestions.edit = ပြင်

journal.window.facets.curation.suggestions.edit.name.label = အမည်

journal.window.facets.curation.suggestions.filter.empty.agent = { $agent_name } ထံမှ စောင့်နေသည့်အရာ မရှိပါ။

journal.window.facets.curation.suggestions.filter.only.agent = { $agent_name } ထံမှသာ။

journal.window.facets.curation.suggestions.group = သင့်အေးဂျင့်များမှ

journal.window.facets.curation.suggestions.keep.name = သုံးမည့် အမည်

journal.window.facets.curation.suggestions.kind.name = အမည်တစ်ခု

journal.window.facets.curation.suggestions.kind.same.person = လူတစ်ဦးတည်း

journal.window.facets.curation.suggestions.kind.what.happened = တကယ် ဖြစ်ခဲ့သည့်အရာ

journal.window.facets.curation.suggestions.kind.who.said.it = မည်သူ ပြောခဲ့သနည်း

journal.window.facets.curation.suggestions.lines.assigned.named = { $quantity ->
    *[other] ဤစာကြောင်း { $count } ကြောင်းကို { $speaker } က ပြောခဲ့သည်
    }

journal.window.facets.curation.suggestions.lines.assigned.owner = { $quantity ->
    *[other] ဤစာကြောင်း { $count } ကြောင်းကို { $speaker_start }သင်{ $speaker_end } ပြောခဲ့သည်
    }

journal.window.facets.curation.suggestions.lines.assigned.unknown = { $quantity ->
    *[other] ဤစာကြောင်း { $count } ကြောင်းကို { $speaker_start }သင် မသိသူတစ်ဦး{ $speaker_end }က ပြောခဲ့သည်
    }

journal.window.facets.curation.suggestions.name.alias = { $former_name }၊ { $new_name } ဟုလည်း ခေါ်သည်

journal.window.facets.curation.suggestions.name.change = { $former_name } → { $new_name }

journal.window.facets.curation.suggestions.now = ဂျာနယ်တွင် ဖော်ပြထားသည်

journal.window.facets.curation.suggestions.now.people = ဂျာနယ်တွင် ရှိသည်

journal.window.facets.curation.suggestions.ok = အိုကေ

journal.window.facets.curation.suggestions.open = ဖွင့်

journal.window.facets.curation.suggestions.open.activity = လုပ်ဆောင်ချက်ကို ဖွင့်

journal.window.facets.curation.suggestions.open.duplicates = ထပ်နေသည့်အရာ ဖြစ်နိုင်ခြေများကို ဖွင့်

journal.window.facets.curation.suggestions.open.lines = စာကြောင်းများ ဖွင့်

journal.window.facets.curation.suggestions.open.person.name = { $person_name } ကို ဖွင့်

journal.window.facets.curation.suggestions.person.facet.membership = { $facet_list } ထဲတွင်

journal.window.facets.curation.suggestions.person.notes.count = { $quantity ->
    *[other] မှတ်စု { $count } ခု
    }

journal.window.facets.curation.suggestions.person.voice.samples.count = { $quantity ->
    *[other] အသံနမူနာ { $count } ခု
    }

journal.window.facets.curation.suggestions.receipt.accepted.alias = { $agent_name } ၏ အကြံပြုချက်ကို လက်ခံပြီး။ { $former_name } ကို ယခု { $new_name } ဟုလည်း ခေါ်သည်။

journal.window.facets.curation.suggestions.receipt.accepted.ask = { $agent_name } ၏ အကြံပြုချက်ကို လက်ခံပြီး။ သင့်ဂျာနယ်က ဤအကြောင်းကို ပြန်စဉ်းစားမည်။

journal.window.facets.curation.suggestions.receipt.accepted.ask.unconfirmed = { $agent_name } ၏ အကြံပြုချက်ကို လက်ခံပြီး သိမ်းထားသည်။ သို့သော် ထပ်စဉ်းစားမည်ဖြစ်ကြောင်း သင့်ဂျာနယ်က အတည်မပြုနိုင်ပါ။

journal.window.facets.curation.suggestions.receipt.accepted.merged.people = { $agent_name } ၏ အကြံပြုချက်ကို လက်ခံပြီး။ { $merged_name } နှင့် { $kept_name } တို့ကို ယခု { $kept_name } အမည်ဖြင့် တစ်ဦးတည်းအဖြစ် ပေါင်းထားသည်။

journal.window.facets.curation.suggestions.receipt.accepted.partial = ဤလုပ်ဆောင်ချက်အတွက် { $agent_name } ၏ အကြံပြုချက်ကို လက်ခံပြီး။ အခြားလုပ်ဆောင်ချက် အချို့ကို အပ်ဒိတ်လုပ်မရပါ။

journal.window.facets.curation.suggestions.receipt.accepted.rename = { $agent_name } ၏ အကြံပြုချက်ကို လက်ခံပြီး။ { $former_name } သည် ယခု { $new_name } ဖြစ်သည်။

journal.window.facets.curation.suggestions.receipt.accepted.simple = { $agent_name } ၏ အကြံပြုချက်ကို လက်ခံပြီး။

journal.window.facets.curation.suggestions.receipt.dismissed.agent = ပိတ်ပြီး။ { $agent_name } က ထပ်အကြံပြုလျှင် လက်မခံခဲ့ကြောင်း { $agent_name } ကို ပြောမည်။

journal.window.facets.curation.suggestions.receipt.undone.alias = ပြန်ရုပ်သိမ်းပြီး။ { $new_name } သည် { $former_name } ၏ အခြားခေါ်အမည် မဟုတ်တော့ပါ။

journal.window.facets.curation.suggestions.receipt.undone.rename = ပြန်ရုပ်သိမ်းပြီး။ { $new_name } ကို { $former_name } ဟု ပြန်ခေါ်သည်။

journal.window.facets.curation.suggestions.retry = ထပ်စမ်းပါ

journal.window.facets.curation.suggestions.same.person.merge.action = "{ $kept_name }" ထဲ ပေါင်းစည်း

journal.window.facets.curation.suggestions.show.all = အေးဂျင့်အားလုံး ပြ

journal.window.facets.curation.suggestions.show.more = ထပ်ကြည့်

journal.window.facets.curation.suggestions.stale.changed.after.agent = { $agent_name } အကြံပြုပြီးမှ ဤအချက် ပြောင်းသွားသဖြင့် လက်ခံစရာ မရှိပါ။ ယခု အခြေအနေသည် ဤသို့ဖြစ်သည် —

journal.window.facets.curation.suggestions.stale.chip = ပြောင်းပြီးသား

journal.window.facets.curation.suggestions.stale.pair.changed.after.agent = { $agent_name } အကြံပြုပြီးမှ { $first_name } သို့မဟုတ် { $second_name } ပြောင်းသွားသဖြင့် လက်ခံစရာ မရှိပါ။

journal.window.facets.curation.suggestions.stale.pair.journal.candidate = { $first_name } နှင့် { $second_name } တို့ တစ်ဦးတည်း ဟုတ်မဟုတ် သင့်ဂျာနယ်က မေးထားပြီးသား ဖြစ်သည်။ ထပ်နေသည့်အရာ ဖြစ်နိုင်ခြေများတွင် ဖြေနိုင်သည်။

journal.window.facets.curation.suggestions.stale.pair.journal.question = { $first_name } နှင့် { $second_name } တို့အကြောင်း သင့်ဂျာနယ်တွင် မေးခွန်း ရှိပြီးသားမို့ ဤနေရာတွင် လက်ခံစရာ မရှိပါ။

journal.window.facets.curation.suggestions.stale.pair.owner.answered = { $first_name } နှင့် { $second_name } တို့ကို သီးခြားစီ ထားပြီးသားမို့ လက်ခံစရာ မရှိပါ။

journal.window.facets.curation.suggestions.suggested = အကြံပြုထားသည်

journal.window.facets.curation.suggestions.then = လက်ခံလျှင်

journal.window.facets.curation.suggestions.then.account.days = သင့်ဂျာနယ်က သင် ပြောပြထားသည့်အတိုင်း ဤလုပ်ဆောင်ချက်အကြောင်းနှင့် { $affected_days } အကြောင်း ပြန်စဉ်းစားမည်။

journal.window.facets.curation.suggestions.then.activities.days = { $quantity ->
    *[other] သင့်ဂျာနယ်က ဤလုပ်ဆောင်ချက် { $count } ခုအကြောင်းနှင့် { $affected_days } အကြောင်း ပြန်စဉ်းစားမည်။
    }

journal.window.facets.curation.suggestions.then.alias.name = သင့်ဂျာနယ်က ဤလူကို { $new_name } ဟုလည်း ခေါ်မည်။ ယခင်ဗားရှင်းကို ဗားရှင်းမှတ်တမ်းတွင် ဆက်သိမ်းထားမည်။ ထိုနေရာမှ ပြန်ယူနိုင်သည်။

journal.window.facets.curation.suggestions.then.merge.people = သင့်ဂျာနယ်က { $kept_name } အမည်ဖြင့် လူတစ်ဦးကိုသာ ဆက်ထားမည်။ { $merged_name } ဟုလည်း ခေါ်ပြီး { $merged_name } နှင့် ဆက်စပ်သမျှကို ထိုလူထံ ရွှေ့မည်။ ပေါင်းစည်းမှုကို ပြန်ရုပ်သိမ်းမရပါ။

journal.window.facets.curation.suggestions.then.retain.previous.name = ယခုကစပြီး သင့်ဂျာနယ်က ဤလူကို { $new_name } ဟု ခေါ်မည်။ { $former_name } ကို ဗားရှင်းမှတ်တမ်းတွင် ဆက်သိမ်းထားမည်။ ထိုနေရာမှ ပြန်ယူနိုင်သည်။

journal.window.facets.curation.suggestions.undo = ပြန်ရုပ်သိမ်း

journal.window.facets.curation.suggestions.undone.plain = ပြန်ရုပ်သိမ်းပြီး။

journal.window.facets.curation.suggestions.updating = အပ်ဒိတ်လုပ်နေသည်…

journal.window.facets.curation.suggestions.why = အဘယ်ကြောင့်နည်း

journal.window.facets.curation.text.loading.suggestions = အကြံပြုချက်များ ဖွင့်နေသည်…

journal.window.facets.curation.visible.text.cluster = အစု —

journal.window.facets.curation.visible.text.could.not.load.suggestions = အကြံပြုချက်များကို ဖွင့်မရပါ။

journal.window.facets.curation.visible.text.day = ရက် —

journal.window.facets.curation.visible.text.loading.suggestions = အကြံပြုချက်များ ဖွင့်နေသည်…

journal.window.facets.curation.visible.text.segment = အပိုင်း —

journal.window.facets.curation.visible.text.source = ရင်းမြစ် —

journal.window.facets.curation.visible.text.stream = ဆက်တိုက်ဝင်လာသည့် ဒေတာ —

journal.window.facets.curation.window.explanation.a.close.spelling.match.was.chosen = စာလုံးပေါင်း အနီးစပ်ဆုံး ကိုက်ညီချက်ကို အလိုအလျောက် ရွေးထားသည်

journal.window.facets.curation.window.explanation.couldn.t.accept.that.so.nothing = ထိုအချက်ကို လက်ခံမရသဖြင့် ဘာမှ မပြောင်းလဲပါ။ ခဏနေမှ ထပ်စမ်းပါ။

journal.window.facets.curation.window.explanation.couldn.t.load.what.your.agents = အေးဂျင့်များ အကြံပြုထားသည်များကို ဖွင့်မရပါ။

journal.window.facets.curation.window.explanation.couldn.t.undo.that.because.you = ထိုအချက်ကို နောက်ပိုင်းတွင် ပြောင်းထားသဖြင့် ပြန်ရုပ်သိမ်းမရပါ။ ပြောင်းထားသည့်အတိုင်း ဆက်ရှိမည်။

journal.window.facets.curation.window.explanation.earlier.from.your.agents = သင့်အေးဂျင့်များမှ ယခင်အကြံပြုချက်

journal.window.facets.curation.window.explanation.merge.them.into.one.person = လူတစ်ဦးတည်းအဖြစ် ပေါင်းစည်း

journal.window.facets.curation.window.explanation.possible.duplicate.speaker.names = ထပ်နေနိုင်သည့် ပြောသူအမည်များ

journal.window.facets.curation.window.explanation.saved.for.some.activities = လုပ်ဆောင်ချက် အချို့အတွက် သိမ်းပြီး

journal.window.facets.curation.window.explanation.that.didn.t.go.through.try = မအောင်မြင်ပါ။ ထပ်စမ်းပါ။

journal.window.facets.curation.window.explanation.the.names.have.little.in.common = အမည်များတွင် တူညီသည့်အချက် အနည်းငယ်သာ ရှိသည်

journal.window.facets.curation.window.explanation.the.suggested.entity.is.no.longer = အကြံပြုထားသည့် မှတ်သားထားသည့် အရာ ဤနေရာတွင် မရှိတော့ပါ

journal.window.facets.curation.window.explanation.the.suggested.entity.is.not.a = ဤနေရာတွင် အကြံပြုထားသူ မည်သူ့ကိုမျှ လူအဖြစ် သိမ်းမထားပါ။ ၎င်းတို့အနက် တစ်ဦးဦးသည် လူဖြစ်ပါက မှတ်သားထားသည့် အရာများ မြင်ကွင်းတွင် အမျိုးအစားကို လူဟု သတ်မှတ်ပါ။

journal.window.facets.curation.window.explanation.this.can.t.be.accepted.right = ဤအချက်ကို ယခု လက်ခံမရပါ။

journal.window.facets.curation.window.explanation.this.was.a.recording.or.video = အသံဖိုင် သို့မဟုတ် ဗီဒီယို ဖွင့်ထားခြင်း ဖြစ်သည်

journal.window.facets.curation.window.explanation.undone.but.your.journal.couldn.t = ပြန်ရုပ်သိမ်းပြီး။ ထပ်စဉ်းစားမည်ဖြစ်ကြောင်း ဂျာနယ်က အတည်မပြုနိုင်ပါ။

journal.window.facets.curation.window.explanation.undone.your.journal.will.think.about = ပြန်ရုပ်သိမ်းပြီး။ ထိုပြောင်းလဲမှု မပါဘဲ ဂျာနယ်က ဤအကြောင်းကို ပြန်စဉ်းစားမည်။

journal.window.facets.curation.window.explanation.what.you.accept.is.kept.as = လက်ခံသည့် အကြောင်းအရာကို ကိုယ်တိုင် ပြောပြချက်အဖြစ် သိမ်းထားမည်။

journal.window.facets.curation.window.explanation.you.accepted.it.then.undid.it = လက်ခံပြီးမှ ပြန်ရုပ်သိမ်းခဲ့သည်

journal.window.facets.curation.window.explanation.you.kept.them.separate = သီးခြားစီ ထားခဲ့သည်

journal.window.facets.curation.window.explanation.your.account.of.it = ကိုယ်တိုင် ပြောပြထားသည့် အကြောင်း

journal.window.facets.curation.window.explanation.your.journal.didn.t.answer.so = ဂျာနယ်က မဖြေသဖြင့် ဤအချက် ပြီးနေပြီးသား ဖြစ်နိုင်သည်။ ထပ်စမ်းလျှင် နှစ်ကြိမ် လုပ်မည်မဟုတ်ပါ။

journal.window.facets.curation.window.explanation.your.journal.didn.t.answer.so.variant2 = ဂျာနယ်က မဖြေသဖြင့် ဤအချက် လက်ခံပြီးသား ဖြစ်နိုင်သည်။ ထပ်စမ်းလျှင် နှစ်ကြိမ် လက်ခံမည်မဟုတ်ပါ။

journal.window.facets.curation.window.explanation.your.journal.will.think.this.through = အခြားသူ မပါဝင်ဘဲ ကိုယ်တိုင် ကြည့်ခဲ့သည့် သို့မဟုတ် နားထောင်ခဲ့သည့် အကြောင်းအရာအဖြစ် ဂျာနယ်က ပြန်စဉ်းစားမည်။

journal.window.facets.experiences.action.add = ထည့်

journal.window.facets.experiences.action.back.to.list = စာရင်းသို့ ပြန်သွား

journal.window.facets.experiences.action.cancel = ပယ်ဖျက်

journal.window.facets.experiences.action.done = ပြီးပြီ

journal.window.facets.experiences.action.edit = ပြင်

journal.window.facets.experiences.action.edit.activities = လုပ်ဆောင်ချက်များ ထည့် သို့မဟုတ် ဖယ်ရှား

journal.window.facets.experiences.action.hide = ဖျောက်

journal.window.facets.experiences.action.load.more = ယခင် အတွေ့အကြုံများ ဖွင့်

journal.window.facets.experiences.action.new = အတွေ့အကြုံ အသစ်

journal.window.facets.experiences.action.open.in.activities = လုပ်ဆောင်ချက်များထဲ ဖွင့်

journal.window.facets.experiences.action.open.photo = ဓာတ်ပုံ ဖွင့်

journal.window.facets.experiences.action.open.transcripts = အမှတ်တရများတွင် ဖွင့်

journal.window.facets.experiences.action.remove = ဖယ်ရှား

journal.window.facets.experiences.action.save.changes = ပြောင်းလဲမှုများ သိမ်း

journal.window.facets.experiences.action.share = မျှဝေ

journal.window.facets.experiences.action.show.hidden = ဖျောက်ထားသည်များ ပြ

journal.window.facets.experiences.action.stop.showing.hidden = ဖျောက်ထားသည်များ မပြတော့ပါ

journal.window.facets.experiences.action.undo = ပြန်ရုပ်သိမ်း

journal.window.facets.experiences.action.unhide = ပြန်ပြ

journal.window.facets.experiences.activities.alike = ဤလုပ်ဆောင်ချက်အချို့သည် တူနေသဖြင့် ဤနေရာတွင် ဖယ်ရှား၍မရပါ။ ဘာရှိသည်ကို ကြည့်ရန် ထိုရက်ကို စစ်ပါ။

journal.window.facets.experiences.activities.cross.helper = အခြားကဏ္ဍများမှ အချိန်နီးသည့် လုပ်ဆောင်ချက်များကို ပြသည်။ ဤအတွေ့အကြုံက { $facet_name } ထဲတွင် ဆက်ရှိမည်။

journal.window.facets.experiences.activities.cross.toggle = အခြားကဏ္ဍများမှ လုပ်ဆောင်ချက်များ ထည့်

journal.window.facets.experiences.activities.heading = ဤအတွေ့အကြုံထဲမှ လုပ်ဆောင်ချက်များ

journal.window.facets.experiences.activities.included = ပါဝင်သည်

journal.window.facets.experiences.activities.nearby.cross = ကဏ္ဍများအနှံ့ အချိန်နီးသည့် လုပ်ဆောင်ချက်များ

journal.window.facets.experiences.activities.nearby.empty.cross = ကဏ္ဍများအနှံ့ အချိန်နီးသည့် အခြားလုပ်ဆောင်ချက် မရှိပါ။

journal.window.facets.experiences.activities.nearby.empty.facet = { $facet_name } ထဲတွင် အချိန်နီးသည့် အခြားလုပ်ဆောင်ချက် မရှိပါ။

journal.window.facets.experiences.activities.nearby.facet = { $facet_name } ထဲမှ အချိန်နီးသည့် လုပ်ဆောင်ချက်များ

journal.window.facets.experiences.activities.remove.note = လုပ်ဆောင်ချက်တစ်ခုကို ဖယ်ရှားလျှင် ဂျာနယ်က ၎င်းကို အလိုအလျောက် ပြန်မထည့်ပါ။

journal.window.facets.experiences.detail.not.found = ဤအတွေ့အကြုံကို သင့်ဂျာနယ်တွင် ရှာမတွေ့ပါ။ စာရင်းထဲမှ နောက်တစ်ခုကို ရွေးနိုင်သည်။

journal.window.facets.experiences.activities.update.error = လုပ်ဆောင်ချက်များကို အပ်ဒိတ်လုပ်မရပါ။ ဘာမှ မပြောင်းလဲပါ။

journal.window.facets.experiences.create.day = ရက်

journal.window.facets.experiences.create.error = ဤအတွေ့အကြုံကို ဖန်တီးမရပါ။ ဘာမှ မပြောင်းလဲပါ။

journal.window.facets.experiences.create.facet = ကဏ္ဍ

journal.window.facets.experiences.create.fold.summary = {
    $quantity ->
    *[other] { $source } မှ လုပ်ဆောင်ချက် { $count } ခု၊ { $start } မှ { $end } အထိ
}

journal.window.facets.experiences.create.heading = အတွေ့အကြုံ အသစ်

journal.window.facets.experiences.create.no.activities = ဤရက်တွင် လုပ်ဆောင်ချက် မတွေ့ပါ။

journal.window.facets.experiences.create.optional.placeholder = ဂျာနယ်က ရေးပေးစေလိုလျှင် ကွက်လပ်ထားပါ

journal.window.facets.experiences.create.pick.activities = စုစည်းမည့် လုပ်ဆောင်ချက်များ ရွေးပါ

journal.window.facets.experiences.create.submit = အတွေ့အကြုံ ဖန်တီး

journal.window.facets.experiences.create.summary.optional = အနှစ်ချုပ် (ထည့်လိုလျှင်)

journal.window.facets.experiences.create.title.optional = ခေါင်းစဉ် (ထည့်လိုလျှင်)

journal.window.facets.experiences.create.validation.pick = အတွေ့အကြုံတစ်ခု စတင်ရန် လုပ်ဆောင်ချက် အနည်းဆုံးတစ်ခု ရွေးပါ။

journal.window.facets.experiences.cue.edited = ကိုယ်တိုင် တည်းဖြတ်ထားသည်

journal.window.facets.experiences.cue.hidden = ဖျောက်ထားသည်

journal.window.facets.experiences.cue.shared.by = { $name } က မျှဝေသည်

journal.window.facets.experiences.day.show.all = ရက်အားလုံး ပြ

journal.window.facets.experiences.detail.placeholder = အခိုက်အတန့်များနှင့် အခြေခံထားသည့် လုပ်ဆောင်ချက်များကို ဖတ်ရန် အတွေ့အကြုံတစ်ခု ရွေးပါ။

journal.window.facets.experiences.edit.helper = သက်ဆိုင်ရာ လုပ်ဆောင်ချက်များက ဤအတွေ့အကြုံထဲတွင် ရှိနေသရွေ့ ပြင်ထားသည့် အကွက်များက ရေးထားသည့်အတိုင်း ဆက်ရှိမည်။

journal.window.facets.experiences.edit.save.error = ပြောင်းလဲမှုများကို သိမ်းမရပါ။ ဘာမှ မပြောင်းလဲပါ။

journal.window.facets.experiences.empty.all.body = တစ်နေ့တာ ပြီးဆုံးလျှင် ဂျာနယ်က ထင်ရှားသည့် ဖြစ်ရပ်များကို စုစည်းသည်။ လုပ်ဆောင်ချက်များကို အတွေ့အကြုံတစ်ခုအဖြစ် ကိုယ်တိုင်လည်း စုစည်းနိုင်သည်။

journal.window.facets.experiences.empty.all.heading = အတွေ့အကြုံ မရှိသေးပါ

journal.window.facets.experiences.empty.day.create = ဤရက်၏ လုပ်ဆောင်ချက်များမှ တစ်ခု ဖန်တီး

journal.window.facets.experiences.empty.day.heading = ဤရက်တွင် အတွေ့အကြုံ မရှိပါ

journal.window.facets.experiences.empty.day.none.body = ဤရက်အတွက် လုပ်ဆောင်ချက်များ ဝင်လာသောအခါ ထင်ရှားသည့် ဖြစ်ရပ်များ ဤနေရာတွင် ပေါ်လာမည်။

journal.window.facets.experiences.empty.day.none.heading = ဤရက်တွင် အတွေ့အကြုံ သို့မဟုတ် လုပ်ဆောင်ချက် မရှိပါ

journal.window.facets.experiences.empty.day.view.activities = လုပ်ဆောင်ချက်များ ကြည့်

journal.window.facets.experiences.empty.day.with.activities = { $quantity ->
    *[other] လုပ်ဆောင်ချက် { $count } ခုက လုပ်ဆောင်ချက်များ စာမျက်နှာတွင် ဆက်ရှိသည်။ ဂျာနယ်က ထင်ရှားသည့် ဖြစ်ရပ်များကိုသာ အတွေ့အကြုံအဖြစ် ပြောင်းပေးသည်။ ကိုယ်တိုင်လည်း စတင်နိုင်သည်။
    }

journal.window.facets.experiences.empty.facet.body = အခြားကဏ္ဍများထဲတွင် ကြည့်နိုင်သည့် အတွေ့အကြုံများ ရှိသည်။

journal.window.facets.experiences.empty.facet.heading = { $facet_name } ထဲတွင် အတွေ့အကြုံ မရှိပါ

journal.window.facets.experiences.empty.facet.show.all = ကဏ္ဍအားလုံး ပြ

journal.window.facets.experiences.error.access.removed.confirm.shared.memories.came.out.group = ထိုသူ၏ ဝင်ရောက်အသုံးပြုခွင့်ကို ဖယ်ရှားပြီး။ သူ မျှဝေထားသည့် အမှတ်တရများကို အုပ်စုမှ ဖယ်ရှားပြီးကြောင်း ဂျာနယ်က အတည်မပြုနိုင်ပါ။ အပြီးသတ်ရန် ဖယ်ရှားကို ထပ်ရွေးပါ။

journal.window.facets.experiences.error.account.cant.make.change.space = ဤအကောင့်က ဤမျှဝေရာနေရာတွင် ထိုပြောင်းလဲမှုကို မလုပ်နိုင်ပါ။

journal.window.facets.experiences.error.account.host.returned.different.photo = Atmosphere အကောင့်၏ လက်ခံစက်နှင့် ဓာတ်ပုံကို ဂျာနယ်က အတည်မပြုနိုင်ပါ။

journal.window.facets.experiences.error.account.member.space = ဤမျှဝေရာနေရာတွင် သင့်အကောင့်က အဖွဲ့ဝင် မဟုတ်ပါ။

journal.window.facets.experiences.error.another.sharing.change.still.progress = မျှဝေမှုဆိုင်ရာ အခြားပြောင်းလဲမှုတစ်ခု လုပ်ဆောင်နေဆဲ ဖြစ်သည်။

journal.window.facets.experiences.error.check.experience.being.updated = အတွေ့အကြုံကို အပ်ဒိတ်လုပ်နေခြင်း ရှိမရှိကို ဂျာနယ်က စစ်ဆေးမရပါ။

journal.window.facets.experiences.error.choose.between.one.people = လူ 1 ဦးမှ 100 ဦးအထိ ရွေးပါ။

journal.window.facets.experiences.error.choose.group.name.characters.or.fewer = စာလုံး 120 သို့မဟုတ် ထို့ထက်နည်းသည့် အုပ်စုအမည် ရွေးပါ။

journal.window.facets.experiences.error.choose.much.experience.share = အတွေ့အကြုံထဲမှ မည်မျှ မျှဝေမည်ကို ရွေးပါ။

journal.window.facets.experiences.error.choose.one.person.or.give.group.name = လူတစ်ဦး ရွေးပါ သို့မဟုတ် အုပ်စုကို အမည်ပေးပါ။

journal.window.facets.experiences.error.choose.someone.other.than.own.account = ကိုယ်ပိုင်အကောင့်မှလွဲ၍ အခြားသူတစ်ဦး ရွေးပါ။

journal.window.facets.experiences.error.choose.someone.remove = ဖယ်ရှားမည့်သူကို ရွေးပါ။

journal.window.facets.experiences.error.confirm.access.space = ဤမျှဝေရာနေရာကို မည်သူ ဝင်ရောက်အသုံးပြုနိုင်ကြောင်း ဂျာနယ်က အတည်မပြုနိုင်ပါ။

journal.window.facets.experiences.error.confirm.change.account.host = အကောင့်၏ လက်ခံစက်နှင့် ထိုပြောင်းလဲမှုကို ဂျာနယ်က အတည်မပြုနိုင်ပါ။

journal.window.facets.experiences.error.confirm.photo.reached.account.host = အကောင့်၏ လက်ခံစက်ထံ ဓာတ်ပုံ ရောက်ပြီးကြောင်း ဂျာနယ်က အတည်မပြုနိုင်ပါ။

journal.window.facets.experiences.error.confirm.shared.memories.were.removed.link.still.here = မျှဝေထားသည့် အမှတ်တရများကို ဖယ်ရှားပြီးကြောင်း ဂျာနယ်က အတည်မပြုနိုင်ပါ။ လင့်ခ်က ဤနေရာတွင် ရှိနေသေးသည်။

journal.window.facets.experiences.error.confirm.space.created.try.again.finish.linking = မျှဝေရာနေရာကို ဖန်တီးပြီး ဟုတ်မဟုတ် ဂျာနယ်က အတည်မပြုနိုင်ပါ။ ဆက်စပ်ခြင်း ပြီးစီးရန် ထပ်စမ်းပါ။

journal.window.facets.experiences.error.experience.changed.being.shared = မျှဝေနေစဉ် အတွေ့အကြုံ ပြောင်းသွားသည်။

journal.window.facets.experiences.error.experience.no.visible.activities.share = ဤအတွေ့အကြုံတွင် မျှဝေရန် ပြထားသည့် လုပ်ဆောင်ချက် မရှိပါ။

journal.window.facets.experiences.error.find.account = ထိုအကောင့်ကို ဂျာနယ်က ရှာမတွေ့ပါ။

journal.window.facets.experiences.error.find.experience = ထိုအတွေ့အကြုံကို ဂျာနယ်က ရှာမတွေ့ပါ။

journal.window.facets.experiences.error.find.group.member = ထိုအုပ်စုဝင်ကို ဂျာနယ်က ရှာမတွေ့ပါ။

journal.window.facets.experiences.error.find.link = ထိုလင့်ခ်ကို ဂျာနယ်က ရှာမတွေ့ပါ။

journal.window.facets.experiences.error.find.shared.memory = မျှဝေထားသည့် ထိုအမှတ်တရကို ဂျာနယ်က ရှာမတွေ့ပါ။

journal.window.facets.experiences.error.finish.request = တောင်းဆိုချက်ကို ဂျာနယ်က အပြီးမလုပ်နိုင်ပါ။

journal.window.facets.experiences.error.finish.signing.out = ဂျာနယ်က ထွက်ခြင်းကို အပြီးမလုပ်နိုင်ပါ။

journal.window.facets.experiences.error.forget.sign = ဝင်ရောက်ရန် မှတ်ပုံတင်ထားမှုကို ဂျာနယ်က မဖယ်ရှားနိုင်ပါ။

journal.window.facets.experiences.error.group.choose.space = ဤအဖွဲ့တွင် မျှဝေရာနေရာ တစ်ခုထက်ပို၍ စာရင်းပြထားသည်။ လိုချင်သည့် နေရာအတွက် လင့်ခ်ကို သုံးပါ။

journal.window.facets.experiences.error.group.no.listing = ဤအဖွဲ့တွင် မျှဝေရာနေရာကို စာရင်းမထည့်ရသေးပါ။

journal.window.facets.experiences.error.group.sign.in = ဤအဖွဲ့၏ အမှတ်တရများကို မည်သူ ဖတ်နိုင်ကြောင်း ဂျာနယ်က စစ်ဆေးနိုင်ရန် Atmosphere ထဲသို့ ထပ်မံ လက်မှတ်ထိုးဝင်ပါ။

journal.window.facets.experiences.error.invalid.experience.time = အတွေ့အကြုံ၏ အချိန် မမှန်ပါ။

journal.window.facets.experiences.error.invalid.experience.time.range = အတွေ့အကြုံ၏ အချိန်အပိုင်းအခြား မမှန်ပါ။

journal.window.facets.experiences.error.invite.name.shared.memory.space = ဤဖိတ်စာတွင် အမှတ်တရမျှဝေရာ နေရာတစ်ခုကို မဖော်ပြထားပါ။

journal.window.facets.experiences.error.invite.valid.space.address = ဤဖိတ်စာတွင် မှန်ကန်သည့် မျှဝေရာနေရာ လိပ်စာ မပါပါ။

journal.window.facets.experiences.error.item.experience.changed.open.share.sheet.again = ဤအတွေ့အကြုံထဲမှ အရာတစ်ခု ပြောင်းသွားသည်။ မျှဝေမီနူးကို ပြန်ဖွင့်ပါ။

journal.window.facets.experiences.error.link.sharing.access = ဤလင့်ခ်တွင် မျှဝေခွင့် မရှိပါ။

journal.window.facets.experiences.error.only.person.started.group.change.members = အုပ်စုကို စတင်ခဲ့သူကသာ အဖွဲ့ဝင်များကို ပြောင်းနိုင်သည်။

journal.window.facets.experiences.error.open.connection = ဂျာနယ်က ၎င်း၏ ချိတ်ဆက်မှုကို ဖွင့်မရပါ။

journal.window.facets.experiences.error.open.sharing.settings = မျှဝေမှု ဆက်တင်များကို ဂျာနယ်က ဖွင့်မရပါ။

journal.window.facets.experiences.error.open.sign.callback = လက်မှတ်ထိုးဝင်ခြင်းကို စတင်မရပါ။ ထပ်လက်မှတ်ထိုးဝင်ပါ။

journal.window.facets.experiences.error.page.shared.memories.no.longer.available = မျှဝေထားသည့် အမှတ်တရများ၏ ဤစာမျက်နှာကို ရယူမရတော့ပါ။

journal.window.facets.experiences.error.photo.available = ဤဓာတ်ပုံက ဂျာနယ်ထဲတွင် မရနိုင်ပါ။

journal.window.facets.experiences.error.prepare.photo.sharing = ဤဓာတ်ပုံကို မျှဝေရန် ဂျာနယ်က ပြင်ဆင်မရပါ။

journal.window.facets.experiences.error.read.experience = ထိုအတွေ့အကြုံကို ဂျာနယ်က ဖတ်မရပါ။

journal.window.facets.experiences.error.read.or.save.sharing.settings = မျှဝေမှု ဆက်တင်များကို ဂျာနယ်က ဖတ်မရ သို့မဟုတ် သိမ်းမရပါ။

journal.window.facets.experiences.error.read.received.memories = လက်ခံရရှိသည့် အမှတ်တရများကို ဂျာနယ်က ဖတ်မရပါ။

journal.window.facets.experiences.error.read.selected.photo = ရွေးထားသည့် ဓာတ်ပုံကို ဂျာနယ်က ဖတ်မရပါ။

journal.window.facets.experiences.error.read.share.date = မျှဝေခဲ့သည့် ရက်စွဲကို ဂျာနယ်က ဖတ်မရပါ။

journal.window.facets.experiences.error.read.share.settings = မျှဝေမှု ဆက်တင်များကို ဂျာနယ်က ဖတ်မရပါ။

journal.window.facets.experiences.error.read.sign = ဝင်ရောက်ရန် မှတ်ပုံတင်ထားမှုကို ဂျာနယ်က ဖတ်မရပါ။

journal.window.facets.experiences.error.received.photo.match.shared.memory = လက်ခံရရှိသည့် ဓာတ်ပုံတစ်ပုံက မျှဝေထားသည့် အမှတ်တရနှင့် မကိုက်ညီပါ။

journal.window.facets.experiences.error.remove.received.copy = လက်ခံရရှိသည့် မိတ္တူကို ဂျာနယ်က ဖယ်ရှားမရပါ။

journal.window.facets.experiences.error.renew.sign.account.host = အကောင့်၏ လက်ခံစက်နှင့် ဝင်ရောက်ရန် မှတ်ပုံတင်ထားမှုကို ဂျာနယ်က သက်တမ်းတိုးမရပါ။

journal.window.facets.experiences.error.save.received.memory = လက်ခံရရှိသည့် အမှတ်တရတစ်ခုကို ဂျာနယ်က သိမ်းမရပါ။

journal.window.facets.experiences.error.save.received.photo = လက်ခံရရှိသည့် ဓာတ်ပုံတစ်ပုံကို ဂျာနယ်က သိမ်းမရပါ။

journal.window.facets.experiences.error.sign.account.you.used.link = ဤလင့်ခ်အတွက် သုံးခဲ့သည့် အကောင့်သို့ လက်မှတ်ထိုးဝင်ပါ။

journal.window.facets.experiences.error.sign.atmosphere.account.make.change = ဤပြောင်းလဲမှုကို လုပ်ရန် Atmosphere အကောင့်သို့ လက်မှတ်ထိုးဝင်ပါ။

journal.window.facets.experiences.error.sign.atmosphere.account.you.used.link.so.finish.removing.shared.copy = မျှဝေထားသည့် မိတ္တူကို ဂျာနယ်က အပြီးဖယ်ရှားနိုင်ရန် ဤလင့်ခ်အတွက် သုံးခဲ့သည့် Atmosphere အကောင့်သို့ လက်မှတ်ထိုးဝင်ပါ။

journal.window.facets.experiences.error.space.exists.confirm.access = မျှဝေရာနေရာ ရှိနေပြီ။ မည်သူ ဝင်ရောက်အသုံးပြုခွင့် ရှိကြောင်း ဂျာနယ်က အတည်မပြုနိုင်ပါ။ ဆက်စပ်ခြင်း ပြီးစီးရန် ယခင်လူများကိုသာ ရွေးပြီး ထပ်စမ်းပါ။

journal.window.facets.experiences.error.space.exists.confirm.group.name = မျှဝေရာနေရာ ရှိနေပြီ။ အုပ်စုအမည်ကို ဂျာနယ်က အတည်မပြုနိုင်ပါ။ အုပ်စု စီစဉ်သတ်မှတ်မှု ပြီးစီးရန် ယခင်အမည်နှင့် လူများကိုသာ သုံးပြီး ထပ်စမ်းပါ။

journal.window.facets.experiences.error.space.host.different.access.settings = လက်ခံစက်ပေါ်ရှိ မျှဝေရာနေရာတွင် ဝင်ရောက်အသုံးပြုခွင့် ဆက်တင်များ ကွဲပြားနေသည်။

journal.window.facets.experiences.error.space.publish.access.settings = ဤမျှဝေရာနေရာက ၎င်း၏ ဝင်ရောက်အသုံးပြုခွင့် ဆက်တင်များကို မထုတ်ပြန်ပါ။

journal.window.facets.experiences.error.start.sign = လက်မှတ်ထိုးဝင်ခြင်းကို ဂျာနယ်က စတင်မရပါ။

journal.window.facets.experiences.error.start.sign.account.host = ထိုအကောင့်၏ လက်ခံစက်နှင့် လက်မှတ်ထိုးဝင်ခြင်းကို ဂျာနယ်က စတင်မရပါ။

journal.window.facets.experiences.error.verify.account = ထိုအကောင့်ကို ဂျာနယ်က အတည်မပြုနိုင်ပါ။

journal.window.facets.experiences.error.verify.member.space = ဤမျှဝေရာနေရာ၏ အဖွဲ့ဝင်တစ်ဦးကို ဂျာနယ်က အတည်မပြုနိုင်ပါ။

journal.window.facets.experiences.error.verify.person.started.space = ဤမျှဝေရာနေရာကို စတင်ခဲ့သူကို ဂျာနယ်က အတည်မပြုနိုင်ပါ။

journal.window.facets.experiences.error.verify.read.space = ဤမျှဝေရာနေရာကို မည်သူ ဖတ်နိုင်ကြောင်း ဂျာနယ်က အတည်မပြုနိုင်ပါ။

journal.window.facets.experiences.error.verify.senders.account.name = ပေးပို့သူ၏ အကောင့်အမည်ကို ဂျာနယ်က အတည်မပြုနိုင်ပါ။

journal.window.facets.experiences.error.verify.shared.memory = ဤအမှတ်တရကို မည်သူ မျှဝေခဲ့ကြောင်း ဂျာနယ်က အတည်မပြုနိုင်ပါ။

journal.window.facets.experiences.error.will.retry.confirm.shared.copy.removed = ဖယ်ရှားပြီးကြောင်း ဂျာနယ်က အတည်မပြုနိုင်ပါ။ ထပ်စမ်းမည်။

journal.window.facets.experiences.field.moments = အခိုက်အတန့်များ

journal.window.facets.experiences.field.summary = အနှစ်ချုပ်

journal.window.facets.experiences.field.time = အချိန်

journal.window.facets.experiences.field.time.end = အဆုံးအချိန်

journal.window.facets.experiences.field.title = ခေါင်းစဉ်

journal.window.facets.experiences.field.what.happened = ဖြစ်ခဲ့သည့်အရာ

journal.window.facets.experiences.group.add = Atmosphere သုံးစွဲသူလိပ်စာဖြင့် လူများ ထည့်

journal.window.facets.experiences.group.name = အုပ်စုအမည်

journal.window.facets.experiences.group.name.help = အုပ်စုဝင်တိုင်း ဤအမည်ကို မြင်နိုင်သည်။

journal.window.facets.experiences.group.roster.note = အုပ်စုဝင်တိုင်း အခြားအဖွဲ့ဝင်များကို သိနိုင်ပြီး ကိုယ်ပိုင်အတွေ့အကြုံများကို ဤနေရာတွင် မျှဝေနိုင်သည်။

journal.window.facets.experiences.group.submit = အုပ်စု စတင်

journal.window.facets.experiences.group.title = အုပ်စု စတင်

journal.window.facets.experiences.heading = အတွေ့အကြုံများ

journal.window.facets.experiences.heading.moments = အခိုက်အတန့်များ

journal.window.facets.experiences.hidden.footer.count = { $quantity ->
    *[other] { $count } ခု ဖျောက်ထားသည်
    }

journal.window.facets.experiences.hidden.showing.count = { $quantity ->
    *[other] ဖျောက်ထားသည့် { $count } ခုကို ပြနေသည်
    }

journal.window.facets.experiences.hide.error = ဤအတွေ့အကြုံကို ဖျောက်မရပါ။ ဘာမှ မပြောင်းလဲပါ။

journal.window.facets.experiences.hold.kept = ရေးထားသည့်အတိုင်း သိမ်းထားသည်

journal.window.facets.experiences.hold.release = ဂျာနယ်အား ပြန်ရေးခွင့် ပြု

journal.window.facets.experiences.hold.release.confirm.action.moment = သိမ်းထားသည့် အခိုက်အတန့်ကို ပြန်ရေး

journal.window.facets.experiences.hold.release.confirm.action.summary = သိမ်းထားသည့် အနှစ်ချုပ်ကို ပြန်ရေး

journal.window.facets.experiences.hold.release.confirm.action.title = သိမ်းထားသည့် ခေါင်းစဉ်ကို ပြန်ရေး

journal.window.facets.experiences.hold.release.confirm.body.moment = သိမ်းထားသည့် အခိုက်အတန့် ဖော်ပြချက်ကို သင့်ဂျာနယ်မှ အသစ်ရေးသည့် ဖော်ပြချက်ဖြင့် အစားထိုးမည်။ ပြန်ရေးမှုကို ပြန်ရုပ်သိမ်းမရပါ။

journal.window.facets.experiences.hold.release.confirm.body.summary = သိမ်းထားသည့် အနှစ်ချုပ်ကို သင့်ဂျာနယ်မှ အသစ်ရေးသည့် အနှစ်ချုပ်ဖြင့် အစားထိုးမည်။ ပြန်ရေးမှုကို ပြန်ရုပ်သိမ်းမရပါ။

journal.window.facets.experiences.hold.release.confirm.body.title = သိမ်းထားသည့် ခေါင်းစဉ်ကို သင့်ဂျာနယ်မှ အသစ်ရေးသည့် ခေါင်းစဉ်ဖြင့် အစားထိုးမည်။ ပြန်ရေးမှုကို ပြန်ရုပ်သိမ်းမရပါ။

journal.window.facets.experiences.hold.release.confirm.cancel = ရေးထားသည့်အတိုင်း ဆက်ထား

journal.window.facets.experiences.hold.release.confirm.title.moment = ဤအခိုက်အတန့်ကို သင့်ဂျာနယ်အား ပြန်ရေးခွင့် ပြုမည်လား။

journal.window.facets.experiences.hold.release.confirm.title.summary = ဤအနှစ်ချုပ်ကို သင့်ဂျာနယ်အား ပြန်ရေးခွင့် ပြုမည်လား။

journal.window.facets.experiences.hold.release.confirm.title.title = ဤခေါင်းစဉ်ကို သင့်ဂျာနယ်အား ပြန်ရေးခွင့် ပြုမည်လား။

journal.window.facets.experiences.hold.release.receipt.moment = အခိုက်အတန့်ကို အသစ်ရေးရန် တန်းစီထားသည်။ နောက်ကွယ်တွင် အပ်ဒိတ်လုပ်မည်။

journal.window.facets.experiences.hold.release.receipt.summary = အနှစ်ချုပ်ကို အသစ်ရေးရန် တန်းစီထားသည်။ နောက်ကွယ်တွင် အပ်ဒိတ်လုပ်မည်။

journal.window.facets.experiences.hold.release.receipt.title = ခေါင်းစဉ်ကို အသစ်ရေးရန် တန်းစီထားသည်။ နောက်ကွယ်တွင် အပ်ဒိတ်လုပ်မည်။

journal.window.facets.experiences.invite.back = { $title } ကို မျှဝေရာသို့ ပြန်သွား

journal.window.facets.experiences.invite.body = နှစ်ဦးကြား ပုံမှန် ဆက်သွယ်သည့်နည်းဖြင့် ပို့ပါ။ လင့်ခ်ကို ထိုသူ၏ ဂျာနယ် သို့မဟုတ် မျှဝေထားသည့် အမှတ်တရများကို ဖတ်နိုင်သော အက်ပ်တစ်ခုခုတွင် ဖွင့်နိုင်သည်။

journal.window.facets.experiences.invite.copy = လင့်ခ် ကူးယူ

journal.window.facets.experiences.invite.heading = ဤလင့်ခ်ကို { $name } ထံ ပို့

journal.window.facets.experiences.invite.more = ဖွင့်ရန် အခြားနည်းများ

journal.window.facets.experiences.invite.more.body = ဤလိပ်စာက မျှဝေရာနေရာ၏ ကိုယ်ပိုင်လိပ်စာ ဖြစ်သည်။ မျှဝေထားသည့် အမှတ်တရများကို ဖတ်နိုင်သော ဂျာနယ် သို့မဟုတ် အက်ပ်တိုင်း ဤနေရာမှ ဖွင့်နိုင်သည်။

journal.window.facets.experiences.invite.privacy = လင့်ခ်က solstone.app ပေါ်ရှိ စာမျက်နှာကို ဖွင့်သည်။ မျှဝေရာနေရာကို သတ်မှတ်ပေးသည့် အပိုင်းက လက်ခံသူ၏ ဘရောက်ဇာထဲတွင်သာ ရှိနေသဖြင့် sol pbc က မည်သည့်အခါမျှ မသိပါ။

journal.window.facets.experiences.join.action = ပါဝင်

journal.window.facets.experiences.join.body = { $name } မျှဝေသည့် အရာများကို "သင့်ထံ မျှဝေထားသည်များ" တွင် တွေ့မည်။ ပါဝင်လိုက်ရုံဖြင့် ကိုယ်ပိုင်အတွေ့အကြုံများကို မမျှဝေပါ။

journal.window.facets.experiences.join.body.someone = သူ မျှဝေသည့် အရာများကို "သင့်ထံ မျှဝေထားသည်များ" တွင် တွေ့မည်။ ပါဝင်လိုက်ရုံဖြင့် ကိုယ်ပိုင်အတွေ့အကြုံများကို မမျှဝေပါ။

journal.window.facets.experiences.join.done = ပါဝင်ပြီး။ { $name } မျှဝေသည့် အရာများကို "သင့်ထံ မျှဝေထားသည်များ" တွင် တွေ့မည်။

journal.window.facets.experiences.join.from = ဤဖိတ်စာက { $account } ထံမှ ဖြစ်သည်။

journal.window.facets.experiences.join.later = ယခု မလုပ်သေးပါ

journal.window.facets.experiences.join.open = "သင့်ထံ မျှဝေထားသည်များ" ကို ဖွင့်

journal.window.facets.experiences.join.paste.help = ပေးပို့ထားသည်ကို ကူးထည့်ပါ — { $invite_prefix } ဖြင့် စသည့် ဖိတ်စာလင့်ခ်၊ { $space_prefix } ဖြင့် စသည့် မျှဝေရာနေရာ လိပ်စာ၊ သို့မဟုတ် အဖွဲ့၏ သုံးစွဲသူလိပ်စာ သို့မဟုတ် DID ဖြစ်သည်။

journal.window.facets.experiences.join.paste.invalid = ဤအရာသည် ဖိတ်စာလင့်ခ်၊ မျှဝေရာနေရာ လိပ်စာ၊ သို့မဟုတ် အဖွဲ့၏ သုံးစွဲသူလိပ်စာ သို့မဟုတ် DID မဟုတ်ပါ။ ပေးပို့ထားသည်ကို စစ်ဆေးပါ။

journal.window.facets.experiences.join.paste.label = ဖိတ်စာလင့်ခ်၊ မျှဝေရာနေရာ လိပ်စာ သို့မဟုတ် အဖွဲ့၏ သုံးစွဲသူလိပ်စာ

journal.window.facets.experiences.join.paste.open = ဖိတ်စာကို ဖွင့်

journal.window.facets.experiences.join.shareback = မျှဝေလိုသည့်အချိန်တွင် ကိုယ်ပိုင်အတွေ့အကြုံများကို { $name } နှင့် ဤနေရာတွင် မျှဝေနိုင်သည်။

journal.window.facets.experiences.join.signin = ပါဝင်ရန် Atmosphere အကောင့်ဖြင့် ယခင် လက်မှတ်ထိုးဝင်ပါ။

journal.window.facets.experiences.join.title = { $name } က အတွေ့အကြုံများကို သင့်ထံ မျှဝေလိုသည်

journal.window.facets.experiences.join.title.someone = တစ်စုံတစ်ယောက်က အတွေ့အကြုံများကို သင့်ထံ မျှဝေလိုသည်

journal.window.facets.experiences.join.who = ဤမျှဝေရာနေရာတွင်

journal.window.facets.experiences.link.close.group = ဤအုပ်စုကို ပိတ်

journal.window.facets.experiences.link.close.group.body = မျှဝေထားသမျှကို အုပ်စုမှ ဖယ်ရှားမည်။ မည်သူမျှ အုပ်စုထဲ ထပ်ထည့်မရတော့ပါ။ လူတစ်ဦးစီ ရထားပြီးသော မိတ္တူများက သူတို့ထံတွင် ဆက်ရှိမည်။

journal.window.facets.experiences.link.handle = Atmosphere ပေါ်ရှိ ထိုသူ၏ သုံးစွဲသူလိပ်စာ

journal.window.facets.experiences.link.handle.help = ထိုသူထံ မေးပါ။ ဝဘ်လိပ်စာနှင့် တူသည်။

journal.window.facets.experiences.link.handle.placeholder = ဥပမာ rosaline.verona.example

journal.window.facets.experiences.link.leave.group = ဤအုပ်စုမှ ထွက်

journal.window.facets.experiences.link.leave.group.body = ကိုယ်ပိုင်အတွေ့အကြုံများကို အုပ်စုမှ ဖယ်ရှားမည်။ သူတို့၏ အတွေ့အကြုံများလည်း ထပ်မရတော့ပါ။ လူတစ်ဦးစီ ရထားပြီးသော မိတ္တူများက သူတို့ထံတွင် ဆက်ရှိမည်။

journal.window.facets.experiences.link.notfound = { $handle } ကို ရှာမတွေ့ပါ။ ထိုသူထံ စာလုံးပေါင်း စစ်ဆေးပါ။

journal.window.facets.experiences.link.shareback = ထိုသူတို့၏ အတွေ့အကြုံများကိုလည်း ဤနေရာတွင် မျှဝေခွင့်ပြု

journal.window.facets.experiences.link.shareback.help = ထိုသူ၏ ဂျာနယ် သို့မဟုတ် အက်ပ်က ဤမျှဝေရာနေရာတွင် ထည့်နိုင်သဖြင့် သူ မျှဝေသည်များကို မြင်နိုင်သည်။

journal.window.facets.experiences.link.shared.list = ဤနေရာတွင် မျှဝေထားသည့်အရာများ

journal.window.facets.experiences.link.shared.none = မရှိသေးပါ။

journal.window.facets.experiences.link.title = လူတစ်ဦးနှင့် ဆက်စပ်

journal.window.facets.experiences.link.unlink = { $name } နှင့် ဆက်စပ်မှု ဖြုတ်

journal.window.facets.experiences.link.unlink.body = { $name } နှင့် မျှဝေထားသမျှကို မျှဝေရာနေရာမှ ဖယ်ရှားမည်။ ထိုသူ ရထားပြီးသော မိတ္တူများက သူ့ထံတွင် ဆက်ရှိမည်။

journal.window.facets.experiences.load.error = အတွေ့အကြုံများကို ဖွင့်မရပါ။ ထပ်စမ်းရန် ပြန်ဖွင့်ပါ။

journal.window.facets.experiences.loading = အတွေ့အကြုံများ ဖွင့်နေသည်...

journal.window.facets.experiences.loading.more = ယခင် အတွေ့အကြုံများ ဖွင့်နေသည်...

journal.window.facets.experiences.media.photo.alt = ဤအခိုက်အတန့်မှ ဓာတ်ပုံ

journal.window.facets.experiences.member.add = လူတစ်ဦး ထည့်

journal.window.facets.experiences.member.add.help = ထည့်လိုက်သည့် လူက ဤနေရာတွင် မျှဝေထားပြီးသမျှကို မြင်နိုင်သည်။

journal.window.facets.experiences.member.can.see = ကြည့်နိုင်သည်

journal.window.facets.experiences.member.can.share = ကြည့်နိုင်ပြီး မျှဝေနိုင်သည်

journal.window.facets.experiences.member.heading = ဤမျှဝေရာနေရာတွင်

journal.window.facets.experiences.member.remove = ဖယ်ရှား

journal.window.facets.experiences.member.remove.body = ထိုသူက ဤအုပ်စုမှ အသစ်နှင့် အပ်ဒိတ်လုပ်ထားသည့် အတွေ့အကြုံများကို ထပ်မရတော့ပါ။ ရထားပြီးသော အရာများက သူ့ထံတွင် ဆက်ရှိမည်။

journal.window.facets.experiences.member.remove.title = { $group } မှ { $name } ကို ဖယ်ရှားမည်လား။

journal.window.facets.experiences.member.you = သင်

journal.window.facets.experiences.meta.moments.count = { $quantity ->
    *[other] အခိုက်အတန့် { $count } ခု
    }

journal.window.facets.experiences.meta.photos.count = { $quantity ->
    *[other] ဓာတ်ပုံ { $count } ပုံ
    }

journal.window.facets.experiences.meta.about = အကြောင်းအရာ — { $names }

journal.window.facets.experiences.meta.with = { $people } နှင့်အတူ

journal.window.facets.experiences.moment.add = အခိုက်အတန့် ထည့်

journal.window.facets.experiences.moment.from = { $activity } မှ

journal.window.facets.experiences.moment.move.down = အခိုက်အတန့်ကို အောက်သို့ ရွှေ့

journal.window.facets.experiences.moment.move.up = အခိုက်အတန့်ကို အပေါ်သို့ ရွှေ့

journal.window.facets.experiences.moment.photo.attach = တွဲထည့်

journal.window.facets.experiences.moment.photo.attached = တွဲထည့်ထားသည်

journal.window.facets.experiences.moment.photos.empty = ဤအတွေ့အကြုံ၏ လုပ်ဆောင်ချက်များတွင် ဓာတ်ပုံ တွဲမထည့်ထားပါ။

journal.window.facets.experiences.moment.photos.label = ဤအခိုက်အတန့်ထဲမှ ဓာတ်ပုံများ

journal.window.facets.experiences.moment.remove = အခိုက်အတန့် ဖယ်ရှား

journal.window.facets.experiences.people.account = သင့် Atmosphere အကောင့်

journal.window.facets.experiences.people.account.none = မျှဝေရန် Atmosphere အကောင့်ကို သုံးသည်။ ဤနေရာမှ လက်မှတ်ထိုးဝင်ပါ။ ဝင်ရောက်ရန် မှတ်ပုံတင်ထားမှုကို ဂျာနယ်က သိမ်းထားမည်။

journal.window.facets.experiences.people.account.renew = ဆက်မျှဝေနိုင်ရန် { $date } အမီ ထပ်လက်မှတ်ထိုးဝင်ပါ။

journal.window.facets.experiences.people.account.signed = { $handle } အဖြစ် လက်မှတ်ထိုးဝင်ထားသည်

journal.window.facets.experiences.people.account.signin = Atmosphere ဖြင့် လက်မှတ်ထိုးဝင်

journal.window.facets.experiences.people.account.signout = စနစ်မှ ထွက်

journal.window.facets.experiences.people.detail.placeholder = မျှဝေထားသည့်အရာများကို ကြည့်ရန် လူတစ်ဦး သို့မဟုတ် အုပ်စုတစ်ခု ရွေးပါ။

journal.window.facets.experiences.people.empty.detail = တစ်စုံတစ်ဦးနှင့် ဆက်စပ်ပြီးပါက သို့မဟုတ် အုပ်စုတစ်ခု စတင်ပြီးပါက ၎င်းတို့နှင့် သင်မျှဝေသည့်အရာများ ဤနေရာတွင် ပေါ်လာမည်။

journal.window.facets.experiences.people.empty.groups = အုပ်စု မရှိသေးပါ။

journal.window.facets.experiences.people.empty.people = မည်သူနှင့်မျှ မဆက်စပ်ရသေးပါ။

journal.window.facets.experiences.people.groups = အုပ်စုများ

journal.window.facets.experiences.people.join.invite = ဖိတ်စာဖြင့် ပါဝင်

journal.window.facets.experiences.people.link.person = လူတစ်ဦးနှင့် ဆက်စပ်

journal.window.facets.experiences.people.people = လူများ

journal.window.facets.experiences.people.row.invited = { $date } တွင် ဖိတ်ကြားခဲ့သည်

journal.window.facets.experiences.people.start.group = အုပ်စု စတင်

journal.window.facets.experiences.people.unbuilt = ဤဗားရှင်းတွင် လူများနှင့် အုပ်စုများ မပါသေးပါ။

journal.window.facets.experiences.preview.made.from = အခြေခံထားသည်များ

journal.window.facets.experiences.preview.parts = { $quantity ->
    *[other] အပိုင်း { $count } ပိုင်း
    }

journal.window.facets.experiences.preview.with = { $names } နှင့်အတူ

journal.window.facets.experiences.prov.parts.hide = { $quantity ->
    *[other] သက်ဆိုင်ရာ အပိုင်းများကို ဖျောက်
    }

journal.window.facets.experiences.prov.parts.show = { $quantity ->
    *[other] သက်ဆိုင်ရာ အပိုင်း { $count } ပိုင်း ပြ
    }

journal.window.facets.experiences.provenance.helper = အသေးစိတ်အားလုံးကို ကြည့်ရန် လုပ်ဆောင်ချက်တစ်ခု ဖွင့်ပါ၊ သို့မဟုတ် အသံမှ ကူးထားသည့်စာ၏ အပိုင်းဆီ တန်းသွားပါ။

journal.window.facets.experiences.provenance.summary = { $quantity ->
    *[other] လုပ်ဆောင်ချက် { $count } ခုကို အခြေခံထားသည်
    }

journal.window.facets.experiences.receipt.copied = လင့်ခ် ကူးယူပြီး။

journal.window.facets.experiences.receipt.linked = { $name } နှင့် ဆက်စပ်ပြီး။ မျှဝေသည့်အရာများကို ရှာတွေ့နိုင်ရန် ထိုသူထံ လင့်ခ် ပို့ပါ။

journal.window.facets.experiences.receipt.photos.omitted = { $count ->
    *[other] ရွေးထားသည့် ဓာတ်ပုံများထဲမှ { $count } ပုံ မပါဘဲ { $name } နှင့် မျှဝေပြီး။
    }

journal.window.facets.experiences.receipt.saved = သိမ်းပြီး။ { $name } က ဗားရှင်းအသစ်ကို ရမည်။

journal.window.facets.experiences.receipt.shared = { $name } နှင့် မျှဝေပြီး။ ဤအတွေ့အကြုံ ပြောင်းလျှင် ထိုသူ၏ မိတ္တူလည်း အပ်ဒိတ် ဖြစ်မည်။

journal.window.facets.experiences.receipt.unshared = { $name } နှင့် မျှဝေခြင်း ရပ်ပြီး။

journal.window.facets.experiences.received.empty.body = ဆက်စပ်ထားသူတစ်ဦးက အတွေ့အကြုံတစ်ခု မျှဝေသောအခါ မည်သူ မျှဝေကြောင်းနှင့်အတူ ဤနေရာတွင် ပေါ်လာမည်။

journal.window.facets.experiences.received.empty.heading = သင့်ထံ မျှဝေထားသည်များ မရှိသေးပါ

journal.window.facets.experiences.received.footer = { $name } က ဤအရာကို မျှဝေခဲ့သည်။ ထိုသူက ပြောင်းလဲလျှင် အပ်ဒိတ် ဖြစ်မည်။

journal.window.facets.experiences.received.from.group = { $group } ထဲတွင်

journal.window.facets.experiences.received.lost = { $name } ၏ မျှဝေရာနေရာတွင် အဖွဲ့ဝင် မဟုတ်တော့ပါ။ ရထားပြီးသော အရာများက ဤနေရာတွင် ဆက်ရှိသည်။

journal.window.facets.experiences.received.made.from.help = { $name } က ဤအရာများ ဖြစ်ခဲ့သည့် အချိန်ကိုသာ မျှဝေခဲ့သည်။ ၎င်းတို့၏ စာသားကို မမျှဝေခဲ့ပါ။

journal.window.facets.experiences.received.no.reshare = သင့်ထံ မျှဝေထားသည့် အတွေ့အကြုံများကို သင့်ဂျာနယ်မှ ထပ်မျှဝေမရပါ။

journal.window.facets.experiences.received.private = ကိုယ်ပိုင် အတွေ့အကြုံများထဲ မပါဝင်ပါ။

journal.window.facets.experiences.received.unbuilt = သင့်ထံ မျှဝေထားသည့် အတွေ့အကြုံများ ဤဗားရှင်းတွင် မပါသေးပါ။

journal.window.facets.experiences.review.activities = { $quantity ->
   *[other] လုပ်ဆောင်ချက် { $count } ခု
}

journal.window.facets.experiences.scope.activities = { $quantity ->
    *[other] လုပ်ဆောင်ချက် ခေါင်းစဉ် { $count } ခုနှင့် ၎င်းတို့၏ အချိန်များ
    }

journal.window.facets.experiences.scope.all = ကဏ္ဍအားလုံး

journal.window.facets.experiences.scope.facet = { $facet_name } ကို ပြနေသည်

journal.window.facets.experiences.scope.moments = { $quantity ->
    *[other] အခိုက်အတန့် { $count } ခု
    }

journal.window.facets.experiences.scope.people = { $quantity ->
    *[other] လူ { $count } ဦး
    }

journal.window.facets.experiences.scope.photos = { $quantity ->
    *[other] ဓာတ်ပုံ { $count } ပုံ
    }

journal.window.facets.experiences.scope.places = { $quantity ->
    *[other] နေရာ { $count } ခု
    }

journal.window.facets.experiences.shared.action.another = အခြားသူတစ်ဦးနှင့် မျှဝေ

journal.window.facets.experiences.shared.action.change = ပြောင်း

journal.window.facets.experiences.shared.action.review = ပြန်စစ်

journal.window.facets.experiences.shared.action.unshare = မျှဝေခြင်း ရပ်

journal.window.facets.experiences.shared.heading = မျှဝေထားသူများ

journal.window.facets.experiences.shared.left.out = { $quantity ->
    *[other] { $count } ခု ချန်ထားသည်
    }

journal.window.facets.experiences.shared.state.ok = နောက်ဆုံးအခြေအနေ ဖြစ်သည်

journal.window.facets.experiences.shared.state.review = ပြန်စစ်ရန် စောင့်နေသည်

journal.window.facets.experiences.shared.state.review.body = ဤအတွေ့အကြုံ၏ အစိတ်အပိုင်းတစ်ခု စောင့်နေသည်: { $parts }။ ပြန်စစ်မပြီးမချင်း ထိုအစိတ်အပိုင်းမှ မည်သည့်အရာမျှ { $name } ထံ မပို့ပါ။

journal.window.facets.experiences.shared.state.signin = ပြန်လည် လက်မှတ်ထိုးဝင်

journal.window.facets.experiences.shared.state.signin.body = မျှဝေမှု ပြီးစီးရန် ဤလင့်ခ်အတွက် အသုံးပြုခဲ့သည့် Atmosphere အကောင့်သို့ လက်မှတ်ထိုးဝင်ပါ။

journal.window.facets.experiences.shared.state.updating = အပ်ဒိတ်လုပ်နေသည်

journal.window.facets.experiences.shared.state.updating.body = ဂျာနယ်က ဤအတွေ့အကြုံ၏ အစိတ်အပိုင်းများကို ပြန်ရေးနေသည်။ ပြီးလျှင် { $name } က ဗားရှင်းအသစ်ကို ရမည်။

journal.window.facets.experiences.shared.state.waiting = ပို့ရန် စောင့်နေသည်

journal.window.facets.experiences.shared.state.waiting.body = ရွေးထားသည်များကို သိမ်းပြီး။ ဂျာနယ်က ထပ်စမ်းမည်။

journal.window.facets.experiences.shared.tier.full = အကျဉ်းမြင်ကွင်း၊ အခိုက်အတန့်များ၊ ဓာတ်ပုံများနှင့် လုပ်ဆောင်ချက်များ

journal.window.facets.experiences.shared.tier.moments = အကျဉ်းမြင်ကွင်း၊ အခိုက်အတန့်များနှင့် ဓာတ်ပုံများ

journal.window.facets.experiences.shared.tier.overview = အကျဉ်းမြင်ကွင်းသာ

journal.window.facets.experiences.sheet.act.goes = { $name } ထံ ပို့မည့်အရာ

journal.window.facets.experiences.sheet.act.goes.heading = ၎င်း၏ ခေါင်းစဉ် "{ $title }"

journal.window.facets.experiences.sheet.act.goes.parts = { $quantity ->
    *[other] သက်ဆိုင်ရာ အပိုင်း { $count } ပိုင်းစီ၏ အစနှင့် အဆုံးအချိန်
    }

journal.window.facets.experiences.sheet.act.goes.times = လုပ်ဆောင်ခဲ့ချိန် { $time }

journal.window.facets.experiences.sheet.act.hide = ပို့မည့်အရာများ ဖျောက်

journal.window.facets.experiences.sheet.act.show = ပို့မည့်အရာများ ပြ

journal.window.facets.experiences.sheet.act.stays = သင့်ဂျာနယ်ထဲတွင် ဆက်ရှိမည်

journal.window.facets.experiences.sheet.action.retry = ထပ်စမ်းပါ

journal.window.facets.experiences.sheet.custody = သင့်ဂျာနယ်မှ သင့် Atmosphere အကောင့်ထဲသို့ ရောက်ပြီး ဝင်ခွင့်ပေးထားသူများအတွက် မျှဝေရာနေရာတွင် ရှိမည်။ sol pbc က ဤအရာကို မည်သည့်အခါမျှ မမြင်ပါ။

journal.window.facets.experiences.sheet.custody.hosts = မျှဝေရာနေရာများတွင် အစမှအဆုံး ကုဒ်ဝှက်စနစ် မရှိပါ။ သင့် Atmosphere အကောင့်၏ လက်ခံစက်ကို လည်ပတ်သူနှင့် သင်မျှဝေထားသူများ၏ လက်ခံစက်များကို လည်ပတ်သူတို့က ထိုနေရာတွင် သိမ်းထားသည့်အရာကို သင့်ပို့စ်များကို ဖတ်နိုင်သလို ဖတ်နိုင်သည်။

journal.window.facets.experiences.sheet.custody.more = အလုပ်လုပ်ပုံ

journal.window.facets.experiences.sheet.custody.signed = သင့်အဖြစ် လက်မှတ်ထိုးဝင်ထားပြီး ဂျာနယ်က အချက်အလက်ကို ကိုယ်တိုင် ရေးသွင်းသည်။ ပေးပို့ရာလမ်းတွင် sol pbc ကို ဘာမှ မဖြတ်သန်းပါ။

journal.window.facets.experiences.sheet.custody.unshare = မျှဝေခြင်း ရပ်လျှင် သိမ်းထားသည့် အချက်အလက်ကို မျှဝေရာနေရာမှ ဖယ်ရှားမည်။ လက်ခံသူတို့၏ အက်ပ်များ နောက်တစ်ကြိမ် စစ်ဆေးသောအခါ ၎င်းတို့ထံမှ ထိုအချက်အလက်ကို ဖယ်ရှားမည်။ လူတစ်ဦး ရထားပြီးသော မိတ္တူက ထိုသူထံတွင် ဆက်ရှိနိုင်သည်။

journal.window.facets.experiences.sheet.edit.words = အခြားစကားလုံးများ သုံးလိုပါသလား။ { $edit_start }အတွေ့အကြုံကို ပြင်ပါ{ $edit_end }။ မျှဝေခံထားရသူတိုင်း ပြောင်းလဲမှုများကို ရမည်။

journal.window.facets.experiences.sheet.error.send = ပြောင်းလဲမှုက Atmosphere အကောင့်သို့ ရောက်မရောက် အတည်မပြုနိုင်ပါ။ ရွေးထားသည်များ ဤနေရာတွင် ရှိနေသေးသည်။ ထပ်စမ်းပါ။

journal.window.facets.experiences.sheet.group.activities = လုပ်ဆောင်ချက်များ

journal.window.facets.experiences.sheet.group.members = { $quantity ->
    *[other] လူ { $count } ဦး
    }

journal.window.facets.experiences.sheet.group.moments = အခိုက်အတန့်များ

journal.window.facets.experiences.sheet.group.about = အကြောင်းအရာ

journal.window.facets.experiences.sheet.group.people = လူများ

journal.window.facets.experiences.sheet.group.photos = ဓာတ်ပုံများ

journal.window.facets.experiences.sheet.group.places = နေရာများ

journal.window.facets.experiences.sheet.named = { $first } ၏ အမည်က { $where } ထဲတွင် ရှိနေသေးသည်။

journal.window.facets.experiences.sheet.named.fix.activity = လုပ်ဆောင်ချက်များတွင် အမည် မပါစေရန် ထိုလုပ်ဆောင်ချက်ကို ချန်ထားပါ။

journal.window.facets.experiences.sheet.named.fix.words = စကားလုံးများ ပြောင်းရန် အတွေ့အကြုံကို ပြင်ပါ။

journal.window.facets.experiences.sheet.pane.choose = ရွေး

journal.window.facets.experiences.sheet.pane.preview = အစမ်းကြည့်

journal.window.facets.experiences.sheet.photo.help = ဓာတ်ပုံများကို တည်နေရာနှင့် ကင်မရာ အသေးစိတ်များ မပါဘဲ ပို့သည်။

journal.window.facets.experiences.sheet.place.help = မြေပုံပေါ်ရှိ အမှတ်တစ်ခုအစား နေရာအမည်ကိုသာ ပို့သည်။

journal.window.facets.experiences.sheet.preview = { $name } မြင်ရမည့်အရာ

journal.window.facets.experiences.sheet.preview.help = ဤအရာများနှင့်အတူ အောက်ပါ မှတ်တမ်းထဲရှိ အမည်အပြည့်အစုံ၊ အချိန်အတိအကျနှင့် သင့်စံတော်ချိန်ဇုန်ကဲ့သို့ အသေးစိတ်အချက်အလက်များကို { $name } ထံ ပို့မည်။ မည်သို့ ပေါ်မည်ကို ထိုသူ၏ အက်ပ်က သတ်မှတ်သည်။

journal.window.facets.experiences.sheet.preview.none = လက်ခံသူတို့ မြင်ရမည့်အရာ

journal.window.facets.experiences.sheet.preview.record = သိမ်းထားသည့် အချက်အလက်ကို ကြည့်

journal.window.facets.experiences.sheet.review.heading = ပြန်စစ်ရန် စောင့်နေသည်

journal.window.facets.experiences.sheet.review.help = { $name } နှင့် မျှဝေမည့်အရာကို ရွေးပါ။ အမှန်မခြစ်ဘဲ ချန်ထားသည့်အရာများ မပါဝင်ပါ။

journal.window.facets.experiences.sheet.scope = { $name } ထံ ခေါင်းစဉ်၊ အနှစ်ချုပ်၊ ဖြစ်ပျက်ခဲ့ချိန်နှင့် { $parts } ကို ပို့မည်။

journal.window.facets.experiences.sheet.scope.left = { $quantity ->
    *[other] { $count } ခု ချန်ထားသည်။
    }

journal.window.facets.experiences.sheet.scope.only = { $name } ထံ ခေါင်းစဉ်၊ အနှစ်ချုပ်နှင့် ဖြစ်ပျက်ခဲ့ချိန်ကို ပို့မည်။

journal.window.facets.experiences.sheet.signin.action = Atmosphere ဖြင့် လက်မှတ်ထိုးဝင်

journal.window.facets.experiences.sheet.signin.body = အတွေ့အကြုံများ မျှဝေရန် Bluesky သို့မဟုတ် တွဲဖက်သုံးနိုင်သော Atmosphere အကောင့်ဖြင့် လက်မှတ်ထိုးဝင်ပါ။ ဂျာနယ်က တိုက်ရိုက် လက်မှတ်ထိုးဝင်ပြီး ဝင်ရောက်ရန် မှတ်ပုံတင်ထားမှုကို သိမ်းထားမည်။

journal.window.facets.experiences.sheet.signin.heading = မျှဝေရန် လက်မှတ်ထိုးဝင်

journal.window.facets.experiences.sheet.submit = { $name } နှင့် မျှဝေ

journal.window.facets.experiences.sheet.submit.none = မျှဝေ

journal.window.facets.experiences.sheet.submit.update = { $name } အတွက် သိမ်း

journal.window.facets.experiences.sheet.them = ထိုသူတို့

journal.window.facets.experiences.sheet.tier = မျှဝေမည့် ပမာဏ

journal.window.facets.experiences.sheet.tier.full = အကျဉ်းမြင်ကွင်း၊ အခိုက်အတန့်များ၊ ဓာတ်ပုံများနှင့် လုပ်ဆောင်ချက်များ

journal.window.facets.experiences.sheet.tier.full.help.times = ဖွဲ့စည်းထားသည့် လုပ်ဆောင်ချက်များ၏ ခေါင်းစဉ်၊ လုပ်ဆောင်ချက်နှင့် ၎င်း၏ အပိုင်းများ စတင်ချိန်နှင့် ဆုံးချိန်ကို ထပ်ထည့်မည်။ ၎င်းတို့၏ စာသားက ဂျာနယ်ထဲတွင် ဆက်ရှိမည်။

journal.window.facets.experiences.sheet.tier.moments = အကျဉ်းမြင်ကွင်း၊ အခိုက်အတန့်များနှင့် ဓာတ်ပုံများ

journal.window.facets.experiences.sheet.tier.moments.help = အခိုက်အတန့်တစ်ခုစီနှင့် ၎င်းအတွက် ရွေးထားသော ဓာတ်ပုံများကို ထပ်ထည့်မည်။

journal.window.facets.experiences.sheet.tier.overview = အကျဉ်းမြင်ကွင်းသာ

journal.window.facets.experiences.sheet.tier.overview.help = ခေါင်းစဉ်၊ အနှစ်ချုပ်၊ ဖြစ်ပျက်ခဲ့ချိန်နှင့် ဆက်ထည့်ထားသည့် လူများ၊ နေရာများ။

journal.window.facets.experiences.sheet.title = ဤအတွေ့အကြုံကို မျှဝေ

journal.window.facets.experiences.sheet.validation.pick = မည်သူနှင့် မျှဝေမည်ကို ဦးစွာ ရွေးပါ။

journal.window.facets.experiences.sheet.whats.in = ပါဝင်သည့် အရာများ

journal.window.facets.experiences.sheet.whats.in.help = ဤအတွေ့အကြုံကို အပ်ဒိတ်လုပ်လျှင်လည်း ချန်ထားသည့်အရာတိုင်း ဆက်ချန်ထားမည်။

journal.window.facets.experiences.sheet.with = မျှဝေမည့်သူ

journal.window.facets.experiences.sheet.with.already = မျှဝေထားပြီး

journal.window.facets.experiences.sheet.with.empty = မည်သူနှင့်မျှ မဆက်စပ်ရသေးပါ။ လူတစ်ဦးနှင့် ဆက်စပ်ပါ သို့မဟုတ် အုပ်စု စတင်ပါ။ ပြီးလျှင် သူတို့နှင့် ဤနေရာတွင် မျှဝေပါ။

journal.window.facets.experiences.sheet.with.link = လူတစ်ဦးနှင့် ဆက်စပ်

journal.window.facets.experiences.sheet.with.unbuilt = လူများ၊ အုပ်စုများနှင့် ဆက်စပ်ခြင်း ဤဗားရှင်းတွင် မပါသေးပါ။ ပို့မည့်အရာကို ရွေးပြီး အစမ်းကြည့်နိုင်သေးသည်။

journal.window.facets.experiences.signin.failed = လက်မှတ်ထိုးဝင်ခြင်း မပြီးပါ။ ထပ်စမ်းပါ သို့မဟုတ် သုံးစွဲသူလိပ်စာ သို့မဟုတ် လက်ခံစက်ကို စစ်ဆေးပါ။

journal.window.facets.experiences.signin.open = လက်မှတ်ထိုးဝင်ရန် စာမျက်နှာကို ပြန်ဖွင့်

journal.window.facets.experiences.signin.paste.body = ဘရောက်ဇာက အခြားကွန်ပျူတာပေါ်တွင် ရှိလျှင် လက်မှတ်ထိုးဝင်ပြီးနောက် ရောက်သွားသည့် လိပ်စာကို ကူးယူပါ။ ထိုစာမျက်နှာ ဖွင့်မရလျှင်လည်း လိပ်စာကို ကူးယူပြီး ဤနေရာတွင် ကူးထည့်ပါ။

journal.window.facets.experiences.signin.paste.label = ပြန်ပို့လိုက်သည့် လိပ်စာ

journal.window.facets.experiences.signin.paste.more = ဘရောက်ဇာက အခြားကွန်ပျူတာပေါ်တွင် ရှိပါသလား။

journal.window.facets.experiences.signin.paste.submit = လက်မှတ်ထိုးဝင်ခြင်း အပြီးသတ်

journal.window.facets.experiences.signin.waiting = ဖွင့်လာသည့် စာမျက်နှာတွင် လက်မှတ်ထိုးဝင်ခြင်းကို အပြီးသတ်ပါ။ ပြီးလျှင် ဤမျက်နှာပြင်က အလိုအလျောက် ဆက်သွားမည်။

journal.window.facets.experiences.signin.where.help = ဖြည့်လိုမှ ဖြည့်ပါ။ { $default_host } တွင် လက်မှတ်ထိုးဝင်ရန် ကွက်လပ်ထားပါ၊ သို့မဟုတ် သုံးစွဲသူလိပ်စာဖြစ်စေ၊ ကိုယ်ပိုင် ဆာဗာလိပ်စာဖြစ်စေ ထည့်ပါ။

journal.window.facets.experiences.signin.where.label = သင့်သုံးစွဲသူလိပ်စာ သို့မဟုတ် ဆာဗာ

journal.window.facets.experiences.social.error = Atmosphere အကောင့်ကို ချိတ်ဆက်မရပါ။ ခဏနေမှ ထပ်စမ်းပါ။

journal.window.facets.experiences.source.unknown = မသိရသေးသော ရင်းမြစ်

journal.window.facets.experiences.tab.people = လူများနှင့် အုပ်စုများ

journal.window.facets.experiences.tab.received = သင့်ထံ မျှဝေထားသည်များ

journal.window.facets.experiences.tab.yours = သင့်အတွေ့အကြုံများ

journal.window.facets.experiences.tip.body = အတွေ့အကြုံတစ်ခုက မှတ်သားဖွယ် စကားဝိုင်း၊ အပြင်သွားခဲ့မှု သို့မဟုတ် အလုပ်လုပ်ခဲ့သည့် အချိန်ပိုင်းမှ လုပ်ဆောင်ချက်တစ်ခု သို့မဟုတ် အများကို စုစည်းပေးသည်။ အခြားလုပ်ဆောင်ချက်များက လုပ်ဆောင်ချက်များ စာမျက်နှာတွင် ဆက်ရှိသည်။ ကိုယ်တိုင်လည်း ၎င်းတို့ကို အတွေ့အကြုံတစ်ခုအဖြစ် စုစည်းနိုင်သည်။

journal.window.facets.experiences.tip.dismiss = သိပါပြီ

journal.window.facets.experiences.tip.heading = အတွေ့အကြုံများအကြောင်း

journal.window.facets.experiences.tip.schematic.activities = လုပ်ဆောင်ချက်များ (ကဏ္ဍတစ်ခုထဲမှ သီးခြား အချိန်ပိုင်းများ)

journal.window.facets.experiences.tip.schematic.ex1 = ညနေ 5:40 · စားစရာ သွားဝယ်

journal.window.facets.experiences.tip.schematic.ex2 = ည 7:15 · ညစာစားရင်း စကားပြော

journal.window.facets.experiences.tip.schematic.ex3 = ည 7:20 · စားပွဲ ဓာတ်ပုံ

journal.window.facets.experiences.tip.schematic.exp.meta = အခိုက်အတန့် 2 ခု · ဓာတ်ပုံ 1 ပုံ

journal.window.facets.experiences.tip.schematic.exp.title = အိမ်နီးချင်းများနှင့် ညစာ

journal.window.facets.experiences.tip.schematic.experience = အတွေ့အကြုံ

journal.window.facets.experiences.unhide.error = ဤအတွေ့အကြုံကို ပြန်ပြမရပါ။ ဘာမှ မပြောင်းလဲပါ။

journal.window.facets.experiences.unshare.body = မျှဝေရာနေရာမှ ဖယ်ရှားမည်။ လက်ခံသူ၏ အက်ပ်က နောက်တစ်ကြိမ် စစ်ဆေးချိန်တွင် ၎င်းကို ဖယ်ရှားမည်။ ရထားပြီးသော မိတ္တူတစ်ခုက ထိုသူထံ ဆက်ရှိနိုင်သည်။

journal.window.facets.experiences.unshare.confirm = မျှဝေခြင်း ရပ်

journal.window.facets.experiences.unshare.keep = ဆက်မျှဝေ

journal.window.facets.experiences.unshare.title = { $name } နှင့် မျှဝေခြင်း ရပ်မည်လား။

journal.window.facets.experiences.updating.create = ရွေးထားသည့် လုပ်ဆောင်ချက်များမှ ပထမမူကြမ်း ရေးနေသည်။

journal.window.facets.experiences.updating.plain = ဤအတွေ့အကြုံကို ၎င်း၏ လုပ်ဆောင်ချက်များမှ အပ်ဒိတ်လုပ်နေသည်။

journal.window.facets.experiences.updating.with.holds = မပြင်ရသေးသည့် အစိတ်အပိုင်းများကို လုပ်ဆောင်ချက်များမှ အပ်ဒိတ်လုပ်နေသည်။ သက်ဆိုင်ရာ လုပ်ဆောင်ချက်များ ရှိနေသရွေ့ ပြင်ထားသည်များ ဆက်ရှိမည်။

journal.window.facets.experiences.where.activity = လုပ်ဆောင်ချက်တစ်ခု

journal.window.facets.experiences.where.moment = အခိုက်အတန့်တစ်ခု

journal.window.facets.experiences.where.summary = အနှစ်ချုပ်

journal.window.facets.experiences.where.title = ခေါင်းစဉ်

journal.window.location.day.area.unnamed = အနီးတွင် အမည်သိ မြို့ မရှိပါ ({ $area })

journal.window.location.day.checkin = check-in၊ { $location }။ ပို့စ်တင်ချိန် { $time }။

journal.window.location.day.empty = တည်နေရာ သိမ်းထားသော်လည်း တိုင်းတာချက်တစ်ခုကိုမျှ အမည်မဖော်ပြနိုင်ပါ။

journal.window.location.day.heading = { $date } ၏ တည်နေရာ

journal.window.location.day.instant = { $time } တွင်

journal.window.location.day.moment = { $date }၊ { $clock } တွင်

journal.window.location.day.nearby.list = { $leading } နှင့် { $last } အနီး

journal.window.location.day.place.context = { $specific }၊ { $broader }

journal.window.location.day.place.inside = { $inside } အတွင်းရှိ { $place } တွင်

journal.window.location.day.place.named = { $owner_name } တွင် (ကိုယ်တိုင် အမည်ပေးထားသည့် နေရာ)၊ { $location }

journal.window.location.day.readings.area = { $quantity ->
    *[other] { $area } မှ တိုင်းတာချက်များ၊ { $when } — { $device } မှ တိုင်းတာချက် { $count } ခု။
    }

journal.window.location.day.readings.area.approximate = { $quantity ->
    *[other] { $area } မှ တိုင်းတာချက်များ၊ { $when } — { $device } မှ ခန့်မှန်း တိုင်းတာချက် { $count } ခု။
    }

journal.window.location.day.readings.unlocated = { $quantity ->
    *[other] တိုင်းတာချက်များ၊ { $when } — { $device } မှ တိုင်းတာချက် { $count } ခု။
    }

journal.window.location.day.readings.unlocated.approximate = { $quantity ->
    *[other] တိုင်းတာချက်များ၊ { $when } — { $device } မှ ခန့်မှန်း တိုင်းတာချက် { $count } ခု။
    }

journal.window.location.day.stay = { $location } တွင် ခဏနေခဲ့ကြောင်း { $device } မှ တိုင်းတာချက် { $count } ခုဖြင့် ဂျာနယ်က တွက်ထုတ်ထားသည်။ ပထမ တိုင်းတာချက် { $first }၊ နောက်ဆုံး { $last }။

journal.window.location.day.visit = { $location } သို့ သွားရောက်ခဲ့ကြောင်း { $device } က ပေးပို့ထားသည်။ ရောက်ချိန် { $arrival }၊ ထွက်ချိန် { $departure }။

journal.window.map.accessible.name.edit.this.place = ဤနေရာကို ပြင်

journal.window.map.accessible.name.location.accuracy = တည်နေရာတိကျမှု

journal.window.map.accessible.name.map = မြေပုံ

journal.window.map.accessible.name.map.of.the.records.listed.here = ဤစာရင်းမှ အချက်အလက်များကို မြို့များ၊ နယ်နိမိတ်များနှင့်အတူ ပြသည့် မြေပုံ

journal.window.map.accessible.name.more.of.your.location = အခြား တည်နေရာများ

journal.window.map.accessible.name.other.weeks.and.this.month = အခြားအပတ်များနှင့် ဤလ

journal.window.map.accessible.name.the.day.in.order = ဤရက်၏ အချိန်အစဉ်

journal.window.map.accessible.name.the.stops.across.the.day.shown = ဤရက်အတွင်း နားခဲ့သည့် နေရာများကို အောက်ပါ စာရင်းတွင် ပြထားသည်

journal.window.map.accessible.name.visits.and.stays.across.the.day = ဤရက်အတွင်း သွားရောက်ခဲ့မှုများနှင့် ခဏနေခဲ့ရာများ

journal.window.map.accessible.name.zoom = ချဲ့/ချုံ့

journal.window.map.accessible.name.zoom.in = ချဲ့ကြည့်

journal.window.map.accessible.name.zoom.out = ချုံ့ကြည့်

journal.window.map.accuracy.download.button = { $size } ဒေါင်းလုဒ်လုပ်

journal.window.map.accuracy.download.explanation = အရွယ်အစား{ $slot1 }{ $size }။{ $slot2 }{ $slot3 } မှ လူတိုင်း တူညီသည့်ဖိုင်ကို ဒေါင်းလုဒ်လုပ်သဖြင့် မည်သည့်နေရာသို့ သွားခဲ့ကြောင်း ဖော်ပြခြင်း မရှိပါ။ အမည်များကို ကွန်ပျူတာပေါ်တွင် ရှာဖွေသည်။

journal.window.map.accuracy.download.progress = တည်နေရာတိကျမှု ဒေါင်းလုဒ်လုပ်နေသည် —{ $slot1 }{ $total }{ $slot2 }အနက်{ $slot3 }{ $received }။ ဒေါင်းလုဒ်လုပ်နေစဉ် ဂျာနယ်ကို ဆက်သုံးနိုင်သည်။

journal.window.map.accuracy.explanation.names = ဖုန်းမှ ပေးပို့သည့် သွားရောက်မှုကို အမှားအကွာအဝေးအတွင်း နေရာများဖြင့် အမည်ပေးမည် — "{ $slot1 } အနီး"။

journal.window.map.accuracy.explanation.outlines = ဖုန်းမှ ပေးပို့သည့် သွားရောက်မှုကို ရှိခဲ့သည့် အဆောက်အအုံ၊ ပန်းခြံ သို့မဟုတ် ဝင်းအမည်နှင့် အမှားအကွာအဝေးအတွင်း နေရာများဖြင့် အမည်ပေးမည် — "{ $slot1 } တွင်"၊ "{ $slot2 } အနီး"။

journal.window.map.accuracy.offered.names = တည်နေရာတိကျမှုကို သုံးလျှင် ဖုန်းမှ ပေးပို့သည့် သွားရောက်မှုကို ဖုန်းတည်နေရာ ခန့်မှန်းချက်၏ ဖြစ်နိုင်သည့် အမှားအကွာအဝေးအတွင်း နေရာများဖြင့် အမည်ပေးမည်။ ဥပမာ "{ $slot1 } အနီး"။

journal.window.map.accuracy.offered.outlines = တည်နေရာတိကျမှုကို သုံးလျှင် ဖုန်းမှ ပေးပို့သည့် သွားရောက်မှုကို ရှိခဲ့သည့် အဆောက်အအုံ၊ ပန်းခြံ သို့မဟုတ် ဝင်းအမည်နှင့် ဖုန်းတည်နေရာ ခန့်မှန်းချက်၏ ဖြစ်နိုင်သည့် အမှားအကွာအဝေးအတွင်း နေရာများဖြင့် အမည်ပေးမည် — "{ $slot1 } တွင်"၊ "{ $slot2 } အနီး"။

journal.window.map.accuracy.remove.effect = နေရာလွတ် { $storage } ပြန်ရမည်။ အမည်များကို အနီးအနားမြို့အမည်အဖြစ် ပြန်ပြမည်။

journal.window.map.accuracy.status.verification.unavailable = ထည့်သွင်းထားသော တည်နေရာတိကျမှု ဖိုင်အစုများကို အတည်မပြုနိုင်ပါ

journal.window.map.accuracy.storage.insufficient = နေရာလွတ် မလုံလောက်ပါ။ တည်နေရာတိကျမှုအတွက် နေရာလွတ် { $required_storage } နှင့် အပိုနေရာ အနည်းငယ် လိုသည်။

journal.window.map.accuracy.update.available = တည်နေရာတိကျမှု ဖွင့်ထားသည်။ updates.solstone.app မှ အသစ်တစ်ခုကို ဒေါင်းလုဒ်လုပ်နိုင်ပြီ။ အရွယ်အစား { $size } ဖြစ်သည်။

journal.window.map.area.label.at.place = { $name }{ $slot1 }တွင်

journal.window.map.area.label.inside = { $place }{ $slot1 }ထဲတွင်

journal.window.map.area.label.inside.qualified = { $place }{ $slot1 }ထဲတွင်{ $slot2 }{ $qualifier }

journal.window.map.area.label.near = { $place }{ $slot1 }အနီး{ $slot2 }{ $qualifier }

journal.window.map.area.label.near.place = { $name }{ $slot1 }အနီး

journal.window.map.area.label.qualified = { $region }{ $slot1 }{ $country }

journal.window.map.area.no.town = အနီးတွင် အမည်သိ မြို့မရှိသည့် နေရာ

journal.window.map.attribution.base = မြို့များကို { $geonames_start }GeoNames{ $geonames_end } ({ $licence_start }CC BY 4.0{ $licence_end }) မှ ရယူထားသည် · နယ်နိမိတ်များကို Natural Earth မှ ရယူထားသည်

journal.window.map.attribution.outlines = မြို့များကို { $geonames_start }GeoNames{ $geonames_end } ({ $licence_start }CC BY 4.0{ $licence_end }) မှ ရယူထားသည် · နယ်နိမိတ်များကို Natural Earth မှ ရယူထားသည် · နေရာများနှင့် အနားသတ်မျဉ်းများကို { $overture_start }Overture Maps{ $overture_end } မှ ရယူထားသည်

journal.window.map.attribution.places = မြို့များကို { $geonames_start }GeoNames{ $geonames_end } ({ $licence_start }CC BY 4.0{ $licence_end }) မှ ရယူထားသည် · နယ်နိမိတ်များကို Natural Earth မှ ရယူထားသည် · နေရာများကို { $overture_start }Overture Maps{ $overture_end } မှ ရယူထားသည်

journal.window.map.button.label.clear = ရှင်း

journal.window.map.button.label.download.again = ထပ်ဒေါင်းလုဒ်လုပ်

journal.window.map.button.label.fit = အံဝင်အောင် ပြ

journal.window.map.button.label.remove.location.accuracy = တည်နေရာတိကျမှု ဖယ်ရှား

journal.window.map.button.label.save = သိမ်း

journal.window.map.button.label.show.on.the.map = မြေပုံတွင် ပြ

journal.window.map.button.label.update = အပ်ဒိတ်လုပ်

journal.window.map.calendar.day.name = { $state ->
     [stops] { $date }၊ နားခဲ့သည့်နေရာ ရှိသည်
     [elsewhere] { $date }၊ အခြားနေရာများတွင် နားခဲ့သည် — { $places }
     [no-stops] { $date }၊ နားခဲ့သည့်နေရာ မရှိပါ
     [no-location] { $date }၊ တည်နေရာ သိမ်းထားခြင်း မရှိပါ
     [unreadable] { $date }၊ တည်နေရာ ဖတ်မရပါ
     [kept] { $date }၊ တည်နေရာ သိမ်းထားသည်
    *[unknown] { $date }၊ { $state_label }
    }

journal.window.map.calendar.day.name.selected = { $state ->
     [stops] { $date }၊ နားခဲ့သည့်နေရာ ရှိသည်၊ ရွေးထားသည့် ဒေသထဲတွင် နားခဲ့သည့်နေရာ ရှိသည်
     [elsewhere] { $date }၊ အခြားနေရာများတွင် နားခဲ့သည် — { $places }၊ ရွေးထားသည့် ဒေသထဲတွင် နားခဲ့သည့်နေရာ ရှိသည်
     [no-stops] { $date }၊ နားခဲ့သည့်နေရာ မရှိပါ၊ ရွေးထားသည့် ဒေသထဲတွင် နားခဲ့သည့်နေရာ ရှိသည်
     [no-location] { $date }၊ တည်နေရာ သိမ်းထားခြင်း မရှိပါ၊ ရွေးထားသည့် ဒေသထဲတွင် နားခဲ့သည့်နေရာ ရှိသည်
     [unreadable] { $date }၊ တည်နေရာ ဖတ်မရပါ၊ ရွေးထားသည့် ဒေသထဲတွင် နားခဲ့သည့်နေရာ ရှိသည်
     [kept] { $date }၊ တည်နေရာ သိမ်းထားသည်၊ ရွေးထားသည့် ဒေသထဲတွင် နားခဲ့သည့်နေရာ ရှိသည်
    *[unknown] { $date }၊ { $state_label }၊ ရွေးထားသည့် ဒေသထဲတွင် နားခဲ့သည့်နေရာ ရှိသည်
    }

journal.window.map.calendar.group.accessible.name = { $month }{ $slot1 }လ၏ ရက်များ။ ရက်တစ်ရက်မှ တစ်ရက်သို့ ရွှေ့ရန် မြားခလုတ်များ သုံးပါ။

journal.window.map.calendar.location.kept = တည်နေရာ သိမ်းထားသည်

journal.window.map.calendar.location.none = တည်နေရာ သိမ်းထားခြင်း မရှိပါ

journal.window.map.calendar.stops.elsewhere = အခြားနေရာများတွင် နားခဲ့သည်

journal.window.map.calendar.stops.here = ဤနေရာတွင် နားခဲ့သည်

journal.window.map.calendar.stops.none = နားခဲ့သည့်နေရာ မရှိပါ

journal.window.map.count.area = { $quantity ->
    *[other] ဒေသ { $count } ခု
    }

journal.window.map.count.day = { $quantity ->
   *[other] { $count } ရက်
}

journal.window.map.count.night = { $quantity ->
    *[other] { $count } ည
    }

journal.window.map.count.reading = { $quantity ->
   *[other] တိုင်းတာချက် { $count } ခု
}

journal.window.map.count.spot = { $quantity ->
   *[other] နေရာ { $count } ခု
}

journal.window.map.count.visit = { $quantity ->
    *[other] သွားရောက်မှု { $count } ကြိမ်
    }

journal.window.map.date.long = { $month }{ $slot1 }{ $day } ရက်၊{ $slot2 }{ $weekday }

journal.window.map.date.short = { $month }{ $slot1 }{ $day } ရက်

journal.window.map.date.short.weekday = { $date }{ $slot1 }{ $weekday }

journal.window.map.date.short.weekday.comma = { $date }၊{ $slot1 }{ $weekday }

journal.window.map.date.short.year = { $year }{ $slot2 }{ $month }{ $slot1 }{ $day } ရက်
journal.window.map.date.time = { $day }{ $slot1 }{ $clock }

journal.window.map.date.time.range = { $first }{ $slot1 }မှ{ $slot2 }{ $last } အထိ

journal.window.map.day.location.none = { $date } မှ တည်နေရာအချက်အလက်ကို သင့်ဂျာနယ်တွင် မတွေ့ပါ။ တည်နေရာကို ခဏရပ်ထားခြင်း၊ ပိတ်ထားခြင်း သို့မဟုတ် ဖုန်းက သင့်ဂျာနယ်ကို ချိတ်ဆက်မရခြင်း ဖြစ်နိုင်သည်။ မည်သည့်အကြောင်းကြောင့် ဖြစ်သည်ကို သင့်ဂျာနယ်က မသိနိုင်ပါ။

journal.window.map.device.android.phone = { $slot1 } ဖုန်း

journal.window.map.device.android.tablet = { $slot1 } တက်ဘလက်

journal.window.map.device.detail.tier.balanced = solstone အက်ပ်တွင် သတ်မှတ်ထားသည့် အသေးစိတ်အဆင့် — { $level_start }နေရာများ + သွားလာမှုများ{ $level_end }။

journal.window.map.device.detail.tier.full = solstone အက်ပ်တွင် သတ်မှတ်ထားသည့် အသေးစိတ်အဆင့် — { $level_start }အပြည့်အစုံ{ $level_end }။

journal.window.map.device.detail.tier.light = solstone အက်ပ်တွင် သတ်မှတ်ထားသည့် အသေးစိတ်အဆင့် — { $level_start }နေရာများသာ{ $level_end }။

journal.window.map.device.from = { $device }{ $slot1 }မှ

journal.window.map.device.from.android.phone = android ဖုန်းမှ

journal.window.map.device.from.android.phone.named = android ဖုန်း ({ $device_name }) မှ

journal.window.map.device.from.android.tablet = android တက်ဘလက်မှ

journal.window.map.device.from.android.tablet.named = android တက်ဘလက် ({ $device_name }) မှ

journal.window.map.device.from.checkin = { $quantity ->
       *[other] သင့် check-in မှ
    }

journal.window.map.device.from.ipad = ipad မှ

journal.window.map.device.from.ipad.named = ipad ({ $device_name }) မှ

journal.window.map.device.from.iphone = iphone မှ

journal.window.map.device.from.iphone.named = iphone ({ $device_name }) မှ

journal.window.map.device.from.phone = ဖုန်းမှ

journal.window.map.device.from.phone.named = ဖုန်း ({ $device_name }) မှ

journal.window.map.device.from.photo = { $quantity ->
       *[other] သင့်ဓာတ်ပုံမှ
    }

journal.window.map.device.from.tablet = တက်ဘလက်မှ

journal.window.map.device.from.tablet.named = တက်ဘလက် ({ $device_name }) မှ

journal.window.map.device.from.watch = လက်ပတ်နာရီမှ

journal.window.map.device.from.watch.named = လက်ပတ်နာရီ ({ $device_name }) မှ

journal.window.map.device.interrupted.android.phone = { $quantity ->
    *[other] ဤရက်တွင် တည်နေရာပေးပို့မှု { $count } ကြိမ် ကြားတွင် ရပ်သွားကြောင်း android ဖုန်းက အသိပေးခဲ့သည်။
    }

journal.window.map.device.interrupted.android.phone.twice = ဤရက်တွင် တည်နေရာပေးပို့မှု 2 ကြိမ် ကြားတွင် ရပ်သွားကြောင်း android ဖုန်းက အသိပေးခဲ့သည်။

journal.window.map.device.interrupted.android.tablet = { $quantity ->
    *[other] ဤရက်တွင် တည်နေရာပေးပို့မှု { $count } ကြိမ် ကြားတွင် ရပ်သွားကြောင်း android တက်ဘလက်က အသိပေးခဲ့သည်။
    }

journal.window.map.device.interrupted.android.tablet.twice = ဤရက်တွင် တည်နေရာပေးပို့မှု 2 ကြိမ် ကြားတွင် ရပ်သွားကြောင်း android တက်ဘလက်က အသိပေးခဲ့သည်။

journal.window.map.device.interrupted.ipad = { $quantity ->
    *[other] ဤရက်တွင် တည်နေရာပေးပို့မှု { $count } ကြိမ် ကြားတွင် ရပ်သွားကြောင်း ipad က အသိပေးခဲ့သည်။
    }

journal.window.map.device.interrupted.ipad.twice = ဤရက်တွင် တည်နေရာပေးပို့မှု 2 ကြိမ် ကြားတွင် ရပ်သွားကြောင်း ipad က အသိပေးခဲ့သည်။

journal.window.map.device.interrupted.iphone = { $quantity ->
    *[other] ဤရက်တွင် တည်နေရာပေးပို့မှု { $count } ကြိမ် ကြားတွင် ရပ်သွားကြောင်း iphone က အသိပေးခဲ့သည်။
    }

journal.window.map.device.interrupted.iphone.twice = ဤရက်တွင် တည်နေရာပေးပို့မှု 2 ကြိမ် ကြားတွင် ရပ်သွားကြောင်း iphone က အသိပေးခဲ့သည်။

journal.window.map.device.interrupted.phone = { $quantity ->
    *[other] ဤရက်တွင် တည်နေရာပေးပို့မှု { $count } ကြိမ် ကြားတွင် ရပ်သွားကြောင်း ဖုန်းက အသိပေးခဲ့သည်။
    }

journal.window.map.device.interrupted.phone.twice = ဤရက်တွင် တည်နေရာပေးပို့မှု 2 ကြိမ် ကြားတွင် ရပ်သွားကြောင်း ဖုန်းက အသိပေးခဲ့သည်။

journal.window.map.device.interrupted.tablet = { $quantity ->
    *[other] ဤရက်တွင် တည်နေရာပေးပို့မှု { $count } ကြိမ် ကြားတွင် ရပ်သွားကြောင်း တက်ဘလက်က အသိပေးခဲ့သည်။
    }

journal.window.map.device.interrupted.tablet.twice = ဤရက်တွင် တည်နေရာပေးပို့မှု 2 ကြိမ် ကြားတွင် ရပ်သွားကြောင်း တက်ဘလက်က အသိပေးခဲ့သည်။

journal.window.map.device.interrupted.unknown = { $quantity ->
    *[other] ဤရက်တွင် တည်နေရာပေးပို့မှု { $count } ကြိမ် ကြားတွင် ရပ်သွားကြောင်း { $device } က အသိပေးခဲ့သည်။
    }

journal.window.map.device.interrupted.unknown.twice = ဤရက်တွင် တည်နေရာပေးပို့မှု 2 ကြိမ် ကြားတွင် ရပ်သွားကြောင်း { $device } က အသိပေးခဲ့သည်။

journal.window.map.device.interrupted.watch = { $quantity ->
    *[other] ဤရက်တွင် တည်နေရာပေးပို့မှု { $count } ကြိမ် ကြားတွင် ရပ်သွားကြောင်း လက်ပတ်နာရီက အသိပေးခဲ့သည်။
    }

journal.window.map.device.interrupted.watch.twice = ဤရက်တွင် တည်နေရာပေးပို့မှု 2 ကြိမ် ကြားတွင် ရပ်သွားကြောင်း လက်ပတ်နာရီက အသိပေးခဲ့သည်။

journal.window.map.device.phone = ဖုန်း

journal.window.map.device.possessive = သင့်{ $slot1 }{ $device }

journal.window.map.device.possessive.named = သင့်{ $slot1 }{ $device }{ $slot2 }({ $name })

journal.window.map.device.precision.off = { $device } ပေါ်ရှိ solstone အတွက် တိကျသော တည်နေရာ ပိတ်ထားသည်။ ထို့ကြောင့် တိုင်းတာချက်များတွင် မြို့အမည်ကိုသာ ပြပြီး အဆောက်အအုံအမည် မပြပါ။

journal.window.map.device.precision.off.android.phone = android ဖုန်းပေါ်ရှိ solstone အတွက် တိကျသော တည်နေရာ ပိတ်ထားသည်။ ထို့ကြောင့် တိုင်းတာချက်များတွင် မြို့အမည်ကိုသာ ပြပြီး အဆောက်အအုံအမည် မပြပါ။

journal.window.map.device.precision.off.android.tablet = android တက်ဘလက်ပေါ်ရှိ solstone အတွက် တိကျသော တည်နေရာ ပိတ်ထားသည်။ ထို့ကြောင့် တိုင်းတာချက်များတွင် မြို့အမည်ကိုသာ ပြပြီး အဆောက်အအုံအမည် မပြပါ။

journal.window.map.device.precision.off.ipad = ipad ပေါ်ရှိ solstone အတွက် တိကျသော တည်နေရာ ပိတ်ထားသည်။ ထို့ကြောင့် တိုင်းတာချက်များတွင် မြို့အမည်ကိုသာ ပြပြီး အဆောက်အအုံအမည် မပြပါ။

journal.window.map.device.precision.off.iphone = iphone ပေါ်ရှိ solstone အတွက် တိကျသော တည်နေရာ ပိတ်ထားသည်။ ထို့ကြောင့် တိုင်းတာချက်များတွင် မြို့အမည်ကိုသာ ပြပြီး အဆောက်အအုံအမည် မပြပါ။

journal.window.map.device.precision.off.phone = ဖုန်းပေါ်ရှိ solstone အတွက် တိကျသော တည်နေရာ ပိတ်ထားသည်။ ထို့ကြောင့် တိုင်းတာချက်များတွင် မြို့အမည်ကိုသာ ပြပြီး အဆောက်အအုံအမည် မပြပါ။

journal.window.map.device.precision.off.tablet = တက်ဘလက်ပေါ်ရှိ solstone အတွက် တိကျသော တည်နေရာ ပိတ်ထားသည်။ ထို့ကြောင့် တိုင်းတာချက်များတွင် မြို့အမည်ကိုသာ ပြပြီး အဆောက်အအုံအမည် မပြပါ။

journal.window.map.device.precision.off.watch = လက်ပတ်နာရီပေါ်ရှိ solstone အတွက် တိကျသော တည်နေရာ ပိတ်ထားသည်။ ထို့ကြောင့် တိုင်းတာချက်များတွင် မြို့အမည်ကိုသာ ပြပြီး အဆောက်အအုံအမည် မပြပါ။

journal.window.map.device.stay.android.phone = android ဖုန်းမှ တိုင်းတာချက်များဖြင့် ဂျာနယ်က တွက်ထုတ်ထားသည့် ခဏနေခဲ့ရာ

journal.window.map.device.stay.android.phone.named = android ဖုန်း ({ $device_name }) မှ တိုင်းတာချက်များဖြင့် ဂျာနယ်က တွက်ထုတ်ထားသည့် ခဏနေခဲ့ရာ

journal.window.map.device.stay.android.tablet = android တက်ဘလက်မှ တိုင်းတာချက်များဖြင့် ဂျာနယ်က တွက်ထုတ်ထားသည့် ခဏနေခဲ့ရာ

journal.window.map.device.stay.android.tablet.named = android တက်ဘလက် ({ $device_name }) မှ တိုင်းတာချက်များဖြင့် ဂျာနယ်က တွက်ထုတ်ထားသည့် ခဏနေခဲ့ရာ

journal.window.map.device.stay.ipad = ipad မှ တိုင်းတာချက်များဖြင့် ဂျာနယ်က တွက်ထုတ်ထားသည့် ခဏနေခဲ့ရာ

journal.window.map.device.stay.ipad.named = ipad ({ $device_name }) မှ တိုင်းတာချက်များဖြင့် ဂျာနယ်က တွက်ထုတ်ထားသည့် ခဏနေခဲ့ရာ

journal.window.map.device.stay.iphone = iphone မှ တိုင်းတာချက်များဖြင့် ဂျာနယ်က တွက်ထုတ်ထားသည့် ခဏနေခဲ့ရာ

journal.window.map.device.stay.iphone.named = iphone ({ $device_name }) မှ တိုင်းတာချက်များဖြင့် ဂျာနယ်က တွက်ထုတ်ထားသည့် ခဏနေခဲ့ရာ

journal.window.map.device.stay.phone = ဖုန်းမှ တိုင်းတာချက်များဖြင့် ဂျာနယ်က တွက်ထုတ်ထားသည့် ခဏနေခဲ့ရာ

journal.window.map.device.stay.phone.named = ဖုန်း ({ $device_name }) မှ တိုင်းတာချက်များဖြင့် ဂျာနယ်က တွက်ထုတ်ထားသည့် ခဏနေခဲ့ရာ

journal.window.map.device.stay.tablet = တက်ဘလက်မှ တိုင်းတာချက်များဖြင့် ဂျာနယ်က တွက်ထုတ်ထားသည့် ခဏနေခဲ့ရာ

journal.window.map.device.stay.tablet.named = တက်ဘလက် ({ $device_name }) မှ တိုင်းတာချက်များဖြင့် ဂျာနယ်က တွက်ထုတ်ထားသည့် ခဏနေခဲ့ရာ

journal.window.map.device.stay.watch = လက်ပတ်နာရီမှ တိုင်းတာချက်များဖြင့် ဂျာနယ်က တွက်ထုတ်ထားသည့် ခဏနေခဲ့ရာ

journal.window.map.device.stay.watch.named = လက်ပတ်နာရီ ({ $device_name }) မှ တိုင်းတာချက်များဖြင့် ဂျာနယ်က တွက်ထုတ်ထားသည့် ခဏနေခဲ့ရာ

journal.window.map.device.tablet = တက်ဘလက်

journal.window.map.device.visit.android.phone = android ဖုန်းက ပေးပို့သည့် သွားရောက်မှု

journal.window.map.device.visit.android.phone.named = android ဖုန်း ({ $device_name }) က ပေးပို့သည့် သွားရောက်မှု

journal.window.map.device.visit.android.tablet = android တက်ဘလက်က ပေးပို့သည့် သွားရောက်မှု

journal.window.map.device.visit.android.tablet.named = android တက်ဘလက် ({ $device_name }) က ပေးပို့သည့် သွားရောက်မှု

journal.window.map.device.visit.ipad = ipad က ပေးပို့သည့် သွားရောက်မှု

journal.window.map.device.visit.ipad.named = ipad ({ $device_name }) က ပေးပို့သည့် သွားရောက်မှု

journal.window.map.device.visit.iphone = iphone က ပေးပို့သည့် သွားရောက်မှု

journal.window.map.device.visit.iphone.named = iphone ({ $device_name }) က ပေးပို့သည့် သွားရောက်မှု

journal.window.map.device.visit.phone = ဖုန်းက ပေးပို့သည့် သွားရောက်မှု

journal.window.map.device.visit.phone.named = ဖုန်း ({ $device_name }) က ပေးပို့သည့် သွားရောက်မှု

journal.window.map.device.visit.tablet = တက်ဘလက်က ပေးပို့သည့် သွားရောက်မှု

journal.window.map.device.visit.tablet.named = တက်ဘလက် ({ $device_name }) က ပေးပို့သည့် သွားရောက်မှု

journal.window.map.device.visit.watch = လက်ပတ်နာရီက ပေးပို့သည့် သွားရောက်မှု

journal.window.map.device.visit.watch.named = လက်ပတ်နာရီ ({ $device_name }) က ပေးပို့သည့် သွားရောက်မှု

journal.window.map.disclosure.label.how.places.are.worked.out = နေရာများကို မည်သို့ တွက်ထုတ်သနည်း

journal.window.map.disclosure.label.how.the.month.is.drawn = လအလိုက် မြေပုံကို မည်သို့ ရေးဆွဲသနည်း

journal.window.map.disclosure.label.how.this.is.drawn = ဤမြေပုံကို မည်သို့ ရေးဆွဲသနည်း

journal.window.map.disclosure.label.licences = လိုင်စင်များ

journal.window.map.disclosure.label.why.these.words = ဤစကားလုံးများကို မည်သည့်အကြောင်းကြောင့် သုံးသနည်း

journal.window.map.entry.area.town.away.reason = ဤဒေသကို အကောင်းဆုံး ကိုယ်စားပြုသည့်မြို့သည် { $distance } ကွာဝေးသော { $town } ဖြစ်သည်။

journal.window.map.entry.checkin.within.inside.place = check-in ၏ တည်နေရာသည် { $margin } အတွင်း ရှိပြီး ယင်းအပိုင်းအခြားတစ်ခုလုံးသည် { $place } အတွင်း၌ ရှိသည်။

journal.window.map.entry.checkin.within.near.place = { $place } သည် { $distance } အကွာတွင် ရှိပြီး check-in ၏ တည်နေရာသည် { $margin } အတွင်း ရှိသည်။

journal.window.map.entry.checkin.within.near.place.category = { $place } ({ $category }) သည် { $distance } အကွာတွင် ရှိပြီး check-in ၏ တည်နေရာသည် { $margin } အတွင်း ရှိသည်။

journal.window.map.entry.checkin.margin.too.wide = ဤ check-in ၏ နေရာသည် မြို့တစ်မြို့လုံး သို့မဟုတ် ဒေသတစ်ခုလုံး ဖြစ်နိုင်ပြီး အဆောက်အအုံတစ်ခု သို့မဟုတ် အနီးအနားရှိ နေရာများကို အမည်ဖော်ပြရန် ကျယ်လွန်းသည်။

journal.window.map.entry.checkin.within = check-in ၏ တည်နေရာသည် လွဲချော်နိုင်သည့် အပိုင်းအခြား အပါအဝင် { $area } အတွင်း၌ ရှိသည်။

journal.window.map.entry.lines.unreadable = { $quantity ->
    *[other] ဂျာနယ်က ဖတ်မရသည့် စာကြောင်း { $count } ကြောင်း
    }

journal.window.map.entry.margin.within = ထိုဧရိယာတစ်ခုလုံးသည် { $area } အတွင်းတွင် ရှိသည်။

journal.window.map.entry.open.arrival = { $departure } အထိ၊ ရောက်ချိန် မသိရပါ

journal.window.map.entry.open.departure = { $arrival } မှစ၍၊ ထွက်ခွာချိန် အချက်အလက် မရပါ

journal.window.map.entry.photo.within.inside.place = ဓာတ်ပုံ၏ တည်နေရာသည် { $margin } အတွင်း ရှိပြီး ယင်းအပိုင်းအခြားတစ်ခုလုံးသည် { $place } အတွင်း၌ ရှိသည်။

journal.window.map.entry.photo.within.near.place = { $place } သည် { $distance } အကွာတွင် ရှိပြီး ဓာတ်ပုံ၏ တည်နေရာသည် { $margin } အတွင်း ရှိသည်။

journal.window.map.entry.photo.within.near.place.category = { $place } ({ $category }) သည် { $distance } အကွာတွင် ရှိပြီး ဓာတ်ပုံ၏ တည်နေရာသည် { $margin } အတွင်း ရှိသည်။

journal.window.map.entry.photo.within.too.wide = ဓာတ်ပုံ၏ တည်နေရာသည် { $margin } အတွင်း ရှိပြီး အဆောက်အအုံတစ်ခု သို့မဟုတ် အနီးအနားရှိ နေရာများကို အမည်ဖော်ပြရန် အပိုင်းအခြား ကျယ်လွန်းသည်။

journal.window.map.entry.photo.within = ဓာတ်ပုံ၏ တည်နေရာသည် လွဲချော်နိုင်သည့် အပိုင်းအခြား အပါအဝင် { $area } အတွင်း၌ ရှိသည်။

journal.window.map.entry.precision.approximate = ခန့်မှန်း

journal.window.map.entry.readings.rough = { $quantity ->
   *[other] { $count } ခုသည် အကြမ်းဖျင်းသာ ဖြစ်ပြီး ဖြစ်နိုင်သည့် အမှားအကွာအဝေးမှာ { $distance } သို့မဟုတ် ထို့ထက်ပိုသည်
}

journal.window.map.entry.readings.within = ဤနေရာတွင်ရှိသည့် တိုင်းတာချက်တိုင်းသည် ဖြစ်နိုင်သည့် အမှားအကွာအဝေးအပါအဝင် { $area } အတွင်းတွင် ရှိသည်။

journal.window.map.entry.reported.visit = { $device }{ $slot1 }က ပေးပို့သည့်{ $slot2 }သွားရောက်မှု

journal.window.map.entry.stay.within.inside.place = ဤတိုင်းတာချက်အားလုံးသည် ဖြစ်နိုင်သည့် အမှားအကွာအဝေးများအပါအဝင် ဗဟိုချက်မှ { $margin } အတွင်းတွင် ရှိသည်။ ထိုဧရိယာတစ်ခုလုံးက { $place } ထဲတွင် ရှိသည်။

journal.window.map.entry.stay.within.near.place = { $place } သည် { $distance } ကွာဝေးသည်။ ဤတိုင်းတာချက်အားလုံးသည် ဖြစ်နိုင်သည့် အမှားအကွာအဝေးများအပါအဝင် ဗဟိုချက်မှ { $margin } အတွင်းတွင် ရှိသည်။

journal.window.map.entry.stay.within.near.place.category = { $place } ({ $category }) သည် { $distance } ကွာဝေးသည်။ ဤတိုင်းတာချက်အားလုံးသည် ဖြစ်နိုင်သည့် အမှားအကွာအဝေးများအပါအဝင် ဗဟိုချက်မှ { $margin } အတွင်းတွင် ရှိသည်။

journal.window.map.entry.stay.precise.within.reason = { $quantity ->
    *[other] ဤနေရာတွင် ခဏနေခဲ့မှုအတွက် တိကျသော တိုင်းတာချက် { $count } ခု ရှိသည်။ တိုင်းတာချက်တစ်ခုထက်ပိုလျှင် အနည်းဆုံး 5 မိနစ်ကြာ ပထမတိုင်းတာချက်မှ { $distance } အတွင်း ရှိခဲ့သော တိုင်းတာချက်များဖြင့် ဂျာနယ်က တွက်ချက်ထားပြီး ပထမနှင့် နောက်ဆုံး တိုင်းတာချက်တို့၏ အချိန်များကို ရောက်ချိန်နှင့် ထွက်ချိန်အဖြစ် သုံးသည်။
    }

journal.window.map.entry.stay.recorded.device = { $device } မှ တိုင်းတာချက်များဖြင့် ဂျာနယ်က တွက်ထုတ်ထားသည့် ခဏနေခဲ့ရာ

journal.window.map.entry.stay.within = ဤတိုင်းတာချက်အားလုံးသည် ဖြစ်နိုင်သည့် အမှားအကွာအဝေးများအပါအဝင် { $area } အတွင်းတွင် ရှိသည်။

journal.window.map.entry.time.arrival = { $time }{ $slot1 }တွင် ရောက်ခဲ့သည်

journal.window.map.entry.time.departure = { $time }{ $slot1 }တွင် ထွက်ခဲ့သည်

journal.window.map.entry.time.missing.arrival = ရောက်ချိန် မသိရပါ

journal.window.map.entry.time.missing.departure = ထွက်ခွာချိန် အချက်အလက် မရပါ

journal.window.map.entry.transcripts.segments = { $quantity ->
   *[other] အမှတ်တရများတွင် ဖွင့် — အပိုင်း { $count } ပိုင်း
}

journal.window.map.entry.visit.within.inside.place = စက်က { $margin } အတွင်းတွင် ရှိခဲ့သည်ဟု ခန့်မှန်းသည်။ ထိုဧရိယာတစ်ခုလုံးက { $place } ထဲတွင် ရှိသည်။

journal.window.map.entry.visit.within.near.place = { $place } သည် { $distance } ကွာဝေးသည်။ စက်က { $margin } အတွင်းတွင် ရှိခဲ့သည်ဟု ခန့်မှန်းသည်။

journal.window.map.entry.visit.within.near.place.category = { $place } ({ $category }) သည် { $distance } ကွာဝေးသည်။ စက်က { $margin } အတွင်းတွင် ရှိခဲ့သည်ဟု ခန့်မှန်းသည်။

journal.window.map.entry.visit.within.too.wide = စက်က { $margin } အတွင်းတွင် ရှိခဲ့သည်ဟု ခန့်မှန်းသည်။ အကွာအဝေး ကျယ်လွန်းသဖြင့် အဆောက်အအုံ သို့မဟုတ် အနီးအနားနေရာများကို အမည်မဖော်ပြနိုင်ပါ။

journal.window.map.entry.visit.within = စက်၏ တည်နေရာသည် ဖြစ်နိုင်သည့် အမှားအကွာအဝေးအပါအဝင် { $area } အတွင်းတွင် ရှိသည်။

journal.window.map.field.label.call.it = ခေါ်မည့်အမည်

journal.window.map.field.label.hide.this.place = ဤနေရာကို ဖျောက်

journal.window.map.field.label.name = အမည်

journal.window.map.heading.couldn.t.open.this.day.s = ဤရက်၏ တည်နေရာကို ဖွင့်မရပါ။

journal.window.map.heading.no.location.in.your.journal.yet = ဂျာနယ်ထဲတွင် တည်နေရာ မရှိသေးပါ

journal.window.map.heading.no.location.kept.for.this.day = ဤရက်အတွက် တည်နေရာ သိမ်းထားခြင်း မရှိပါ

journal.window.map.label.about.distance = { $distance } ခန့်

journal.window.map.leaflet.zoom.in = ချဲ့ကြည့်

journal.window.map.leaflet.zoom.out = ချုံ့ကြည့်

journal.window.map.link.label.next.month = နောက်လ

journal.window.map.link.label.open.in.transcripts = အမှတ်တရများတွင် ဖွင့်

journal.window.map.link.label.open.the.day = ထိုရက်ကို ဖွင့်

journal.window.map.link.label.place = နေရာ

journal.window.map.link.label.places = နေရာများ

journal.window.map.link.label.previous.month = ယခင်လ

journal.window.map.link.label.the.day = ထိုရက်

journal.window.map.link.label.the.week.after = နောက်အပတ်

journal.window.map.link.label.the.week.before = ယခင်အပတ်

journal.window.map.link.label.this.month = ဤလ

journal.window.map.link.label.this.week = ဤအပတ်

journal.window.map.month.area.around = { $name }{ $slot1 }ပတ်ဝန်းကျင်

journal.window.map.month.area.clipped = { $month } အတွင်း ကျရောက်သည့်အပိုင်းကိုသာ ထည့်တွက်သည်။

journal.window.map.month.area.days.in.month = { $quantity ->
    *[other] ဤလထဲတွင် { $count } ရက်
    }

journal.window.map.month.area.days.ratio = { $days_in_month } ရက်အနက် { $days_with_stops } ရက်

journal.window.map.month.area.days.show.all = { $quantity ->
    *[other] { $count } ရက်လုံး ပြ
    }

journal.window.map.month.area.distance.first = { $direction ->
    *[east] စာရင်းထဲမှ ပထမဒေသ၏ အရှေ့ဘက် { $distance }
     [north-east] စာရင်းထဲမှ ပထမဒေသ၏ အရှေ့မြောက်ဘက် { $distance }
     [north] စာရင်းထဲမှ ပထမဒေသ၏ မြောက်ဘက် { $distance }
     [north-west] စာရင်းထဲမှ ပထမဒေသ၏ အနောက်မြောက်ဘက် { $distance }
     [west] စာရင်းထဲမှ ပထမဒေသ၏ အနောက်ဘက် { $distance }
     [south-west] စာရင်းထဲမှ ပထမဒေသ၏ အနောက်တောင်ဘက် { $distance }
     [south] စာရင်းထဲမှ ပထမဒေသ၏ တောင်ဘက် { $distance }
     [south-east] စာရင်းထဲမှ ပထမဒေသ၏ အရှေ့တောင်ဘက် { $distance }
    }

journal.window.map.month.area.distance.month = { $direction ->
    *[east] သွားခဲ့သည့်ရက် အများဆုံးဒေသ၏ အရှေ့ဘက် { $distance }
     [north-east] သွားခဲ့သည့်ရက် အများဆုံးဒေသ၏ အရှေ့မြောက်ဘက် { $distance }
     [north] သွားခဲ့သည့်ရက် အများဆုံးဒေသ၏ မြောက်ဘက် { $distance }
     [north-west] သွားခဲ့သည့်ရက် အများဆုံးဒေသ၏ အနောက်မြောက်ဘက် { $distance }
     [west] သွားခဲ့သည့်ရက် အများဆုံးဒေသ၏ အနောက်ဘက် { $distance }
     [south-west] သွားခဲ့သည့်ရက် အများဆုံးဒေသ၏ အနောက်တောင်ဘက် { $distance }
     [south] သွားခဲ့သည့်ရက် အများဆုံးဒေသ၏ တောင်ဘက် { $distance }
     [south-east] သွားခဲ့သည့်ရက် အများဆုံးဒေသ၏ အရှေ့တောင်ဘက် { $distance }
    }

journal.window.map.month.area.distance.trip = { $direction ->
    *[east] ဤခရီးတွင် သွားခဲ့သည့်ရက် အများဆုံးဒေသ၏ အရှေ့ဘက် { $distance }
     [north-east] ဤခရီးတွင် သွားခဲ့သည့်ရက် အများဆုံးဒေသ၏ အရှေ့မြောက်ဘက် { $distance }
     [north] ဤခရီးတွင် သွားခဲ့သည့်ရက် အများဆုံးဒေသ၏ မြောက်ဘက် { $distance }
     [north-west] ဤခရီးတွင် သွားခဲ့သည့်ရက် အများဆုံးဒေသ၏ အနောက်မြောက်ဘက် { $distance }
     [west] ဤခရီးတွင် သွားခဲ့သည့်ရက် အများဆုံးဒေသ၏ အနောက်ဘက် { $distance }
     [south-west] ဤခရီးတွင် သွားခဲ့သည့်ရက် အများဆုံးဒေသ၏ အနောက်တောင်ဘက် { $distance }
     [south] ဤခရီးတွင် သွားခဲ့သည့်ရက် အများဆုံးဒေသ၏ တောင်ဘက် { $distance }
     [south-east] ဤခရီးတွင် သွားခဲ့သည့်ရက် အများဆုံးဒေသ၏ အရှေ့တောင်ဘက် { $distance }
    }

journal.window.map.month.area.live.days = { $quantity ->
    *[other] { $name }၊ ဤလထဲတွင် { $count } ရက်
    }

journal.window.map.month.area.open.stops = { $quantity ->
    *[other] သွားရောက်မှု { $count } ကြိမ်တွင် ရောက်ချိန် သို့မဟုတ် ထွက်ချိန် မရှိသဖြင့် ကုန်ဆုံးခဲ့သည့်အချိန်ကို နာရီနှင့် ည စုစုပေါင်းတွင် မထည့်တွက်ပါ။ ရက်များကိုမူ ထည့်တွက်သည်။
    }

journal.window.map.month.area.size = တစ်ဖက်မှ တစ်ဖက် { $size } ရှိသော ဒေသ

journal.window.map.month.areas.list.region = { $quantity ->
    *[other] ဒေသ { $count } ခု { $area }၊ ရက်အများဆုံးကို ဦးစွာပြထားသည်။
    }

journal.window.map.month.areas.list.region.home = { $quantity ->
    *[other] { $area } ပတ်ဝန်းကျင်မှ ဒေသ { $count } ခု၊ ရက်အများဆုံးကို ဦးစွာပြထားသည်။
    }

journal.window.map.month.areas.list.region.shared = { $quantity ->
    *[other] ဒေသ { $count } ခု { $area }၊ အားလုံး { $region } အတွင်းတွင် ရှိပြီး ရက်အများဆုံးကို ဦးစွာပြထားသည်။
    }

journal.window.map.month.areas.list.region.shared.home = { $quantity ->
    *[other] { $area } ပတ်ဝန်းကျင်မှ ဒေသ { $count } ခု၊ အားလုံး { $region } အတွင်းတွင် ရှိပြီး ရက်အများဆုံးကို ဦးစွာပြထားသည်။
    }

journal.window.map.month.areas.list.trip = { $quantity ->
    *[other] { $date } ခရီးမှ ဒေသ { $count } ခု၊ ရက်အများဆုံးကို ဦးစွာပြထားသည်။
    }

journal.window.map.month.areas.list.trip.shared = { $quantity ->
    *[other] { $date } ခရီးမှ ဒေသ { $count } ခု၊ အားလုံး { $region } အတွင်းတွင် ရှိပြီး ရက်အများဆုံးကို ဦးစွာပြထားသည်။
    }

journal.window.map.month.areas.live.zoom = { $quantity ->
    *[other] ဒေသ { $count } ခုကို ချဲ့ပြထားသည်
    }

journal.window.map.month.areas.outlined = { $quantity ->
    *[other] ဒေသ { $count } ခုကို အနားသတ်မျဉ်းဖြင့် ပြထားသည်
    }

journal.window.map.month.areas.outside.show.all = { $quantity ->
    *[other] ဒေသ { $count } ခု မြေပုံမြင်ကွင်းအပြင်တွင် ရှိသည် · အားလုံး ပြ
    }

journal.window.map.month.areas.show.all = { $quantity ->
    *[other] ဒေသ { $count } ခုလုံး ပြ
    }

journal.window.map.month.day.location.none = { $date }{ $slot1 }မှ တည်နေရာကို ဂျာနယ်တွင် မတွေ့ပါ။ တည်နေရာ ရပ်ထားခြင်း၊ ပိတ်ထားခြင်း သို့မဟုတ် ဖုန်း ချိတ်ဆက်မရခြင်း ဖြစ်နိုင်ပြီး ဂျာနယ်က မခွဲခြားနိုင်ပါ။

journal.window.map.month.day.stay.readings = { $quantity ->
    *[other] ဤနေရာတွင် ခဏနေခဲ့မှုအတွက် ဖုန်းမှ တိုင်းတာချက် { $count } ခု ရှိသည်။ တိုင်းတာချက်တစ်ခုထက်ပိုလျှင် ဂျာနယ်က ၎င်းတို့ဖြင့် တွက်ချက်ထားသည်။
    }

journal.window.map.month.days.show.fewer = ရက်အနည်းငယ်သာ ပြ

journal.window.map.month.explanation.midnight = { $month }{ $slot1 }အတွင်း အချိန်သာ{ $slot2 }တွက်သည်။ { $previous }{ $slot3 }{ $day } ရက်တွင်{ $slot4 }စသည့် သွားရောက်မှုကို{ $slot5 }သန်းခေါင်မှ တွက်သည်။

journal.window.map.month.heading = { $year }{ $slot1 }{ $month }

journal.window.map.month.live.areas.all = ဒေသအားလုံးကို ပြနေသည်

journal.window.map.month.live.choice.none = ဘာမှ မရွေးထားပါ

journal.window.map.month.live.fit = မြေပုံကို အံဝင်အောင် ပြထားသည်

journal.window.map.month.live.showing.choice = { $name }{ $slot1 }ကို ပြနေသည်

journal.window.map.month.live.showing.home = { $area } ပတ်ဝန်းကျင်ကို ပြနေသည်

journal.window.map.month.location.gaps = { $quantity ->
    *[other] { $count } ရက်အတွက် တည်နေရာ သိမ်းထားခြင်း မရှိပါ။
    }

journal.window.map.month.map.area.summary = { $shaded_quantity ->
    *[other] { $area } မြေပုံ၊ အရောင်ခြယ်ထားသည့် ဒေသ { $shaded_areas } ခု၊ တစ်ခုစီက တစ်ဖက်မှ တစ်ဖက် { $size } ရှိသည်။ ဤလ၏ဒေသများ စာရင်းထဲတွင်လည်း ထိုဒေသများ ပါသည်။
    }

journal.window.map.month.map.area.summary.home = { $shaded_quantity ->
    *[other] { $area } ပတ်ဝန်းကျင်၏ မြေပုံ၊ အရောင်ခြယ်ထားသည့် ဒေသ { $shaded_areas } ခု၊ တစ်ခုစီက တစ်ဖက်မှ တစ်ဖက် { $size } ရှိသည်။ ဤလ၏ဒေသများ စာရင်းထဲတွင်လည်း ထိုဒေသများ ပါသည်။
    }

journal.window.map.month.map.group.summary = { $shaded_quantity ->
    *[other] { $area_quantity ->
        *[other] { $area } မြေပုံ၊ အရောင်ခြယ်ထားသည့် ဒေသ { $shaded_areas } ခု၊ တစ်ခုစီက တစ်ဖက်မှ တစ်ဖက် { $size } ရှိသည်။ ဤလ၏ဒေသများ စာရင်းထဲမှ ဒေသ { $areas } ခု ပါဝင်သည်။
        }
    }

journal.window.map.month.map.group.summary.home = { $shaded_quantity ->
    *[other] { $area_quantity ->
        *[other] { $area } ပတ်ဝန်းကျင်၏ မြေပုံ၊ အရောင်ခြယ်ထားသည့် ဒေသ { $shaded_areas } ခု၊ တစ်ခုစီက တစ်ဖက်မှ တစ်ဖက် { $size } ရှိသည်။ ဤလ၏ဒေသများ စာရင်းထဲမှ ဒေသ { $areas } ခု ပါဝင်သည်။
        }
    }

journal.window.map.month.map.nothing.drawn = ဤနေရာတွင် ဘာမှ ရေးဆွဲမထားပါ

journal.window.map.month.readings.undrawn = { $quantity ->
    *[other] မြေပုံတွင် မပြထားသည့် တိုင်းတာချက် { $count } ခု ရှိသည်။
    }

journal.window.map.month.stops.calendar = { $stops_quantity ->
    *[other] { $days_in_month } ရက်အနက် { $days_with_stops } ရက်တွင် နားခဲ့သည့်နေရာ ရှိသည်
    }

journal.window.map.month.stops.glance = { $stops_quantity ->
    *[other] { $days_in_month } ရက်အနက် { $days_with_stops } ရက်တွင် နားခဲ့သည့်နေရာ ရှိသည်။
    }

journal.window.map.month.stops.glance.home.days = { $stops_quantity ->
    *[other] { $days_in_month } ရက်အနက် { $days_with_stops } ရက်တွင် နားခဲ့သည့်နေရာ ရှိသည်။ { $home_area } ပတ်ဝန်းကျင်တွင် { $home_days } ရက် ရှိသည်။
    }

journal.window.map.month.stops.glance.trips.far.days = { $trip_quantity ->
    *[other] { $days_in_month } ရက်အနက် { $days_with_stops } ရက်တွင် { $stops_quantity ->
        *[other] နားခဲ့သည့်နေရာ ရှိသည်
        }။ { $home_area } ပတ်ဝန်းကျင်တွင် { $home_days } ရက်နှင့် { $distance } ကျော် ဝေးသည့် ခရီး { $trips } ကြိမ် ရှိသည်။
    }

journal.window.map.month.stops.undrawn.hidden = { $quantity ->
    *[other] ဖျောက်ထားသည့် နေရာ { $count } ခု
    }

journal.window.map.month.stops.undrawn.over.margin = { $quantity ->
    *[other] ဖြစ်နိုင်သည့် အမှားအကွာအဝေး { $margin } ကျော်သည့် သို့မဟုတ် အကွာအဝေး အချက်အလက်မရသည့် နားခဲ့ရာ { $count } ခု
    }

journal.window.map.month.strip.faded.bar = ဖျော့သွားသည့် ဘားတွင် ရောက်ချိန် သို့မဟုတ် ထွက်ချိန် မရှိပါ။

journal.window.map.month.strip.visits.and.stays = အရောင်ဖြည့် ဘားများက ပေးပို့သည့် နားခဲ့ရာများ၊ ဘောင်မျဉ်း ဘားများက ဂျာနယ်က တွက်ထုတ်ထားသည့် ခဏနေခဲ့ရာများ ဖြစ်သည်။

journal.window.map.month.time.all.day = တစ်နေ့လုံး

journal.window.map.month.time.from = { $time }{ $slot1 }မှစ၍

journal.window.map.month.time.until = { $time }{ $slot1 }အထိ

journal.window.map.month.zoom.notice = ချဲ့ပြထားသည်။

journal.window.map.months.label.april = ဧပြီ

journal.window.map.months.label.august = ဩဂုတ်

journal.window.map.months.label.december = ဒီဇင်ဘာ

journal.window.map.months.label.february = ဖေဖော်ဝါရီ

journal.window.map.months.label.january = ဇန်နဝါရီ

journal.window.map.months.label.july = ဇူလိုင်

journal.window.map.months.label.june = ဇွန်

journal.window.map.months.label.march = မတ်

journal.window.map.months.label.may = မေ

journal.window.map.months.label.november = နိုဝင်ဘာ

journal.window.map.months.label.october = အောက်တိုဘာ

journal.window.map.months.label.september = စက်တင်ဘာ

journal.window.map.navigation.go.day = { $date } သို့ သွား

journal.window.map.navigation.go.month = { $year } { $month } သို့ သွား

journal.window.map.option.label.home = အိမ်

journal.window.map.option.label.nothing = ဘာမှမရှိ

journal.window.map.option.label.work = အလုပ်

journal.window.map.place.named.link = "{ $name }" ဟု အမည်ပေးထားသည့် နေရာ

journal.window.map.place.named.reason = ဤနေရာကို "{ $name }" ဟု အမည်ပေးခဲ့သည်။

journal.window.map.place.stays.show.more = နောက်ထပ် ပြ ({ $remaining } ခု ကျန်)

journal.window.map.place.visibility.hidden = · ဖျောက်ထားသည်

journal.window.map.response.accuracy.busy = တည်နေရာတိကျမှုကို ဒေါင်းလုဒ်လုပ်နေပြီး ဖြစ်သည်။

journal.window.map.response.accuracy.busy.detail = ဒေါင်းလုဒ်လုပ်နေသည်

journal.window.map.response.accuracy.download.failed = တည်နေရာတိကျမှုကို ဒေါင်းလုဒ်လုပ်မရပါ။

journal.window.map.response.accuracy.not.offered = ဤဂျာနယ်ဗားရှင်းတွင် တည်နေရာတိကျမှု ဒေါင်းလုဒ် မရှိပါ။

journal.window.map.response.accuracy.not.offered.detail = ရယူစရာ မရှိပါ

journal.window.map.response.accuracy.remove.failed = တည်နေရာတိကျမှုကို ဖယ်ရှားမရပါ။

journal.window.map.response.area.unavailable = ဂျာနယ်နှင့်အတူ ပါလာသော နေရာအမည်များကို ဖတ်မရပါ။

journal.window.map.response.day.invalid = ထိုရက်ကို သုံး၍မရပါ။

journal.window.map.response.day.invalid.detail = ရက်ကို ရှာမတွေ့ပါ

journal.window.map.response.edit.alias = { $slot1 } သည် { $slot2 }၊ { $slot3 } သို့မဟုတ် { $slot4 } ဖြစ်ရမည်

journal.window.map.response.edit.body = တောင်းဆိုချက်ကို { $slot1 } object ပုံစံဖြင့် ပေးရမည်

journal.window.map.response.edit.failed = ထိုပြောင်းလဲမှုကို သိမ်းမရပါ။

journal.window.map.response.edit.hidden = { $slot1 } သည် { $slot2 } သို့မဟုတ် { $slot3 } ဖြစ်ရမည်

journal.window.map.response.edit.invalid = ထိုပြောင်းလဲမှုကို သုံးမရပါ။

journal.window.map.response.edit.name = { $slot1 } သည် စာသား သို့မဟုတ် { $slot2 } ဖြစ်ရမည်

journal.window.map.response.month.invalid = ရွေးထားသည့်လကို သုံး၍မရပါ။

journal.window.map.response.month.invalid.detail = လသည် { $slot1 } ပုံစံ ဖြစ်ရမည်

journal.window.map.response.place.unknown = ထိုနေရာက ဂျာနယ်ထဲတွင် မရှိပါ။

journal.window.map.response.place.unknown.detail = နေရာကို ရှာမတွေ့ပါ

journal.window.map.section.heading.areas.this.month = ဤလ၏ ဒေသများ

journal.window.map.section.heading.day.by.day = ရက်အလိုက်

journal.window.map.section.heading.deleting.any.of.this = ဤအချက်များကို ဖျက်ခြင်း

journal.window.map.section.heading.edit.this.place = ဤနေရာကို ပြင်

journal.window.map.section.heading.location.accuracy = တည်နေရာတိကျမှု

journal.window.map.section.heading.the.day.in.order = ဤရက်၏ အချိန်အစဉ်

journal.window.map.section.heading.the.map = မြေပုံ

journal.window.map.section.heading.the.month.at.a.glance = ဤလ အကျဉ်း

journal.window.map.section.heading.visits.and.stays.here = ဤနေရာသို့ သွားရောက်ခဲ့မှုများနှင့် ခဏနေခဲ့မှုများ

journal.window.map.status.text.couldn.t.open.this.month.s = ဤလ၏ တည်နေရာကို ဖွင့်မရပါ။

journal.window.map.text.loading = ဖွင့်နေသည်…

journal.window.map.text.loading.this.day.s.location = ဤရက်၏ တည်နေရာကို ဖွင့်နေသည်…

journal.window.map.text.loading.your.journal.s.location = ဂျာနယ်၏ တည်နေရာအချက်အလက်ကို ဖွင့်နေသည်…

journal.window.map.time.since = { $start } မှစ၍

journal.window.map.time.until = { $end } အထိ

journal.window.map.visible.text.a.hidden.place.is.off.the = ဖျောက်ထားသည့် နေရာကို မြေပုံတွင် မပြပါ။ ရှာဖွေမှု၊ ချိတ်ဆက်ထားသော အေးဂျင့်များနှင့် လုပ်ဆောင်ချက်များအတွက် ဂျာနယ်က ရေးသည့် နေ့စဉ် တည်နေရာ ဖော်ပြချက်များတွင်လည်း ချန်ထားသည်။ နေ့စဉ်အနှစ်ချုပ် အသစ်များတွင်လည်း ချန်ထားသည်။

journal.window.map.visible.text.a.place.is.a.spot.your = ကွဲပြားသည့် ရက် 2 ရက်တွင် ဖုန်းက သွားရောက်ခဲ့သည် သို့မဟုတ် ခဏနေခဲ့သည်ဟု ပေးပို့ခဲ့ပြီး နေရာတစ်ခုတည်းဟု သတ်မှတ်နိုင်အောင် နီးလျှင် နေရာတစ်ခု ဖြစ်သည်။ ခန့်မှန်းတည်နေရာမှ နေရာတစ်ခု မဖန်တီးပါ။

journal.window.map.visible.text.a.place.lasts.as.long.as = နေရာတစ်ခုသည် ၎င်းဖြစ်ပေါ်လာသည့် အပိုင်း ရှိနေသရွေ့ ဆက်ရှိမည်။ အမှတ်တရများ မြင်ကွင်းတွင် ထိုအပိုင်းများကို ဖျက်ပါက ထိုနေရာနှင့် ၎င်း၏ အမည်ပါ ပျောက်သွားမည်။

journal.window.map.visible.text.a.place.starts.from.visits.within = မတူညီသော ရက် 2 ရက်နှင့်အထက်တွင် သွားရောက်မှုများ သို့မဟုတ် ခဏနေခဲ့မှုများသည် တစ်ခုနှင့်တစ်ခု { $near } အတွင်းရှိပြီး အခြားနေရာတိုင်းမှ { $apart } ထက် ပိုဝေးလျှင် နေရာတစ်ခု ဖြစ်လာသည်။ ထိုနေရာမှ { $near } အတွင်းရှိ နောက်ပိုင်း သွားရောက်မှုများ သို့မဟုတ် ခဏနေခဲ့မှုများသည် ထိုနေရာတွင် ပေါင်းဝင်သည်။ ဖြစ်နိုင်သည့် အမှားအကွာအဝေး { $near } ကျော်သော ခဏနေခဲ့မှု သို့မဟုတ် သွားရောက်မှုသည် နေရာတစ်ခုကို မည်သည့်အခါမျှ မဖန်တီးသလို ပေါင်းလည်းမဝင်ပါ။

journal.window.map.visible.text.a.place.you.hid.isn.t = ဖျောက်ထားသည့် နေရာကို မရေးဆွဲပါ။ ထိုနေရာသို့ သွားရောက်ခဲ့သည်များကို ရက်အလိုက် စာရင်းတွင် ဆက်ပြသည်။

journal.window.map.visible.text.a.stay.is.worked.out.within = တိကျသော တိုင်းတာချက်များ 5 မိနစ်ထက် မခြားဘဲ ပထမအမှတ်မှ { $distance } အတွင်း အနည်းဆုံး 5 မိနစ်ကြာ ရှိလျှင် ခဏနေခဲ့ရာကို တွက်ထုတ်သည်။ ခန့်မှန်း တိုင်းတာချက်များဖြင့် မတွက်ပါ။ ပထမနှင့် နောက်ဆုံး တိုင်းတာချက်က ရောက်ချိန်နှင့် ထွက်ချိန် ဖြစ်သည်။

journal.window.map.visible.text.a.stop.at.one.of.your.places = သင့်နေရာတစ်ခု၌ နားခဲ့ရာကို ထိုနေရာပေါ်တွင်သာ ရေးဆွဲသဖြင့် နေရာတစ်ခုကို ဒေသနှစ်ခုကြား မခွဲပါ။ ဖြစ်နိုင်သည့် အမှားအကွာအဝေးကို မသိရလျှင် သို့မဟုတ် { $margin } ကျော်လျှင် နားခဲ့ရာကို မရေးဆွဲပါ။ တစ်နေရာနှင့်တစ်နေရာကြား အချိန်ကိုလည်း မရေးဆွဲပါ။

journal.window.map.visible.text.also.in.this.area = ဤဒေသထဲတွင်လည်း ရှိသည်

journal.window.map.visible.text.checking.location.accuracy.before.using.it = တည်နေရာတိကျမှုကို မသုံးမီ စစ်ဆေးနေသည်။ ဂျာနယ်ကို ဆက်သုံးနိုင်သည်။

journal.window.map.visible.text.days.here = ဤနေရာတွင် ရှိခဲ့သည့်ရက်

journal.window.map.visible.text.days.with.a.stop = နားခဲ့သည့် ရက်များ

journal.window.map.visible.text.each.area.is.about.across = ဒေသတစ်ခုစီ အကျယ် { $distance } ခန့် ရှိသည်။ ထိုအတွင်း ပေးပို့သည့် နားခဲ့ရာများနှင့် ဂျာနယ်က တွက်ထုတ်ထားသည့် ခဏနေခဲ့ရာများ ပါသည်။

journal.window.map.visible.text.every.record.above.opens.in.transcripts = အထက်ပါ မှတ်တမ်းတိုင်းကို အမှတ်တရများ မြင်ကွင်းတွင် ဖွင့်နိုင်ပြီး အခြားအရာများကဲ့သို့ ၎င်း၏ အပိုင်းများကို ဖျက်နိုင်သည်။ ဖျက်လိုက်သည့် အပိုင်းသည် မြေပုံ မြင်ကွင်းနှင့် ရှာဖွေမှုမှ ဖယ်ရှားခံရသည်။

journal.window.map.visible.text.filled.bars.are.visits.your.phone = အရောင်ဖြည့် ဘားများက ပေးပို့သည့် နားခဲ့ရာ၊ ဘောင်မျဉ်း ဘားများက ဂျာနယ်က တွက်ထုတ်ထားသည့် ခဏနေခဲ့ရာ ဖြစ်သည်။ တိုင်းတာချက်ကြည့်ရန် ရက်ရွေးပါ။

journal.window.map.visible.text.for.readings.the.times.are.the = စာရင်းတစ်တန်းတွင် ပြထားသည့် အချိန်များက ပထမနှင့် နောက်ဆုံး တိုင်းတာချက်၏ အချိန်များ ဖြစ်သည်။ မည်သည့်နေရာတွင် မည်မျှကြာခဲ့သည်ကို မဖော်ပြပါ။

journal.window.map.visible.text.hidden = ဖျောက်ထားသည်

journal.window.map.visible.text.hours.are.shown.for.one.area = တစ်ကြိမ်တွင် ဒေသတစ်ခုအတွက်သာ နာရီများ ပြသည်။ အစနှင့်အဆုံးအချိန် နှစ်ခုလုံး သိမှ ပြသည်။ အစီရင်ခံချက် နှစ်ခုက တစ်နာရီတည်းကို ဒေသနှစ်ခုတွင် ပြနိုင်သဖြင့် ဒေသများကို စုပေါင်း မတွက်ပါ။

journal.window.map.visible.text.hours.with.both.ends.known = အစနှင့်အဆုံး အချိန်သိသည့် နာရီများ

journal.window.map.visible.text.location.accuracy.is.on = တည်နေရာတိကျမှု ဖွင့်ထားသည်။

journal.window.map.visible.text.location.accuracy.is.unavailable = တည်နေရာတိကျမှု မရနိုင်ပါ။

journal.window.map.visible.text.location.may.have.been.paused.or = တည်နေရာ ရပ်ထားခြင်း၊ ပိတ်ထားခြင်း သို့မဟုတ် ဖုန်း ဂျာနယ်သို့ မချိတ်နိုင်ခြင်း ဖြစ်နိုင်သည်။ မည်သည့်အကြောင်းကြောင့် ဖြစ်သည်ကို ဂျာနယ် မသိနိုင်ပါ။

journal.window.map.visible.text.location.was.kept.this.day.but = ဤရက်အတွက် တည်နေရာ သိမ်းထားသည်။ နားခဲ့သည့်နေရာ မရှိပါ။

journal.window.map.visible.text.named.features.only.streets.not.shown = အမည်ရှိ နေရာအင်္ဂါရပ်များကိုသာ ပြသည်။ လမ်းများကို မပြပါ။

journal.window.map.visible.text.nights = ညများ

journal.window.map.visible.text.no.location.kept.for.this.day = ဤရက်အတွက် တည်နေရာ သိမ်းထားခြင်း မရှိပါ။

journal.window.map.visible.text.no.location.kept.for.this.month = ဤလအတွက် တည်နေရာ သိမ်းထားခြင်း မရှိပါ။

journal.window.map.visible.text.no.places.yet = နေရာ မရှိသေးပါ။

journal.window.map.visible.text.no.stops.to.draw.this.month = ဤလတွင် မြေပုံပေါ် ပြစရာ နားခဲ့ရာ မရှိပါ။

journal.window.map.visible.text.not.drawn.here = ဤနေရာတွင် မရေးဆွဲထားပါ —

journal.window.map.visible.text.nothing.drawn.here = · ဤနေရာတွင် ဘာမှ ရေးဆွဲမထားပါ

journal.window.map.visible.text.on.the.map.a.run.of = မြေပုံတွင် ဆက်တိုက် တိကျသော တိုင်းတာချက်များကို အလယ်မှတ်၌ တစ်စက်တည်း ပြသဖြင့် လမ်းကြောင်းပုံ မပေါ်ပါ။ စာရင်းတွင် တိုင်းတာချက်တိုင်း ထည့်တွက်သည်။

journal.window.map.visible.text.saved = သိမ်းပြီး။

journal.window.map.visible.text.shades.run.from.day.lightest.through = အရောင် 5 ဆင့်က ဤနေရာတွင် နားခဲ့သည့် ရက်အရေအတွက်ကို ပြသည်။ အပိုင်းအခြားများသည် 1 ရက်၊ 2 မှ 3 ရက်၊ 4 မှ 7 ရက်၊ 8 မှ 14 ရက်နှင့် 15 ရက်နှင့်အထက် ဖြစ်သည်။

journal.window.map.visible.text.show.fewer = အနည်းငယ်သာ ပြ

journal.window.map.visible.text.stops = နားခဲ့ရာများ

journal.window.map.visible.text.stops.in.order = နားခဲ့ရာများ အချိန်အစဉ်အလိုက်

journal.window.map.visible.text.that.change.couldn.t.be.saved = ထိုပြောင်းလဲမှုကို သိမ်းမရပါ။

journal.window.map.visible.text.the.shade.counts.days.not.hours = အရောင်အနုအရင့်က နာရီမဟုတ်ဘဲ ရက်ကို ပြသည်။ ဒေသတစ်ခုတွင် ပေးပို့ချက် မည်မျှရှိရှိ တစ်ရက် တစ်ကြိမ်သာ တွက်သည်။ ရောက်/ထွက်ချိန် မသိသော သွားရောက်မှုလည်း ထည့်တွက်သည်။

journal.window.map.visible.text.the.stops.your.journal.holds.for = ဤလအတွက် ဂျာနယ်တွင် သိမ်းထားသည့် နားခဲ့ရာများ။ ဒေသတစ်ခုစီတွင် နားခဲ့သည့် ရက်အရေအတွက်အလိုက် အရောင်ခြယ်ထားသည်။

journal.window.map.visible.text.there.s.no.street.map.a = လမ်းပြမြေပုံ မပါပါ။ လမ်းပြမြေပုံကို မြေပုံဝန်ဆောင်မှုမှ တစ်ပိုင်းချင်း ရယူသည်။ လိုသည့်အပိုင်းကို တောင်းလိုက်လျှင် မည်သည့်နေရာတွင် ရှိခဲ့ကြောင်း ထိုဝန်ဆောင်မှု သိသွားသည်။

journal.window.map.visible.text.there.s.no.street.map.the = လမ်းပြမြေပုံ မပါပါ။ ဂျာနယ်နှင့်အတူ ပါလာသည့် သို့မဟုတ် ဒေါင်းလုဒ်လုပ်ထားသည့် အမည်များကို သုံးသည်။ မြေပုံဝန်ဆောင်မှုထံ ဘာမှ မတောင်းပါ။

journal.window.map.visible.text.to.remove.a.visit.or.stay = သွားရောက်မှု သို့မဟုတ် ခဏနေခဲ့ရာကို ဖယ်ရှားရန် ၎င်း၏ ရက်ကို ဖွင့်ပြီး အမှတ်တရများ မြင်ကွင်းတွင် ၎င်း၏ ထည့်သွင်းချက်များကို ဖျက်ပါ။ နေရာတစ်ခုသည် ထိုနေရာ၌ သွားရောက်မှု သို့မဟုတ် ခဏနေခဲ့ရာ ရှိနေသရွေ့ ဆက်ရှိမည်။

journal.window.map.visible.text.what.you.call.a.place.a = နေရာကို ပေးထားသည့် အမည်၊ အိမ် သို့မဟုတ် အလုပ်ကို ရှာဖွေမှုနှင့် ဂျာနယ်၏ စဉ်းစားမှုတွင် သုံးသည်။ ဂျာနယ်တစ်ခုလုံးရှိ အသံမှ ကူးထားသည့်စာများကို ကြည့်ခွင့်ရှိသည့် အေးဂျင့်ကလည်း ဖတ်နိုင်သည်။

journal.window.map.visible.text.where = မည်သည့်နေရာတွင်

journal.window.map.visible.text.where.starts.around.the.area.within = "မည်သည့်နေရာတွင်" သည် နားခဲ့ရက် အများဆုံး ဒေသကို ဗဟိုထားပြီး { $distance } အတွင်း နားခဲ့ရာတိုင်း ပါဝင်သည်။ ထို့ထက် ဝေးရာတွင် နားခဲ့သည့် ဆက်တိုက်ရက်များကို ရက်စွဲအမည်ဖြင့် ခရီးဟု သတ်မှတ်သည်။

journal.window.map.visible.text.with.location.accuracy.a.visit.can = တည်နေရာတိကျမှုဖြင့် အမှားအကွာအဝေးအတွင်း နေရာများ၏ "အနီး" ဟု သွားရောက်မှုကို ပြနိုင်သည်။ သိမ်းထားသည့် အချက်တိုင်းတွင် ဤသို့ဖော်ပြသည့် အကြောင်း ပါရှိသည်။

journal.window.map.visible.text.with.location.accuracy.a.visit.can.variant2 = တည်နေရာတိကျမှုဖြင့် ဖုန်း၏ အမှားဧရိယာတစ်ခုလုံး နေရာတစ်ခု၏ အနားသတ်မျဉ်းအတွင်း ကျလျှင် ထိုနေရာ "တွင်"၊ အမှားဧရိယာအတွင်းရှိ နေရာများအတွက် "အနီး" ဟု ပြနိုင်သည်။ "ထဲတွင်" သည် ဧရိယာတစ်ခုလုံး ရပ်ကွက် သို့မဟုတ် မြို့ကဲ့သို့ နယ်နိမိတ်ထဲ ရှိကြောင်း ဆိုလိုသည်။ အချက်အလက်တိုင်းတွင် ဤသို့ဖော်ပြသည့် အကြောင်း ပါရှိသည်။

journal.window.map.visible.text.without.it.a.visit.is.named = ဤလုပ်ဆောင်ချက် မရှိလျှင် သွားရောက်မှုကို အနီးအနား မြို့အမည်ဖြင့် ဖော်ပြသည်။

journal.window.map.visible.text.without.location.accuracy.each.reading.is = တည်နေရာတိကျမှု မရှိလျှင် တိုင်းတာချက်တိုင်းကို ဒေသ ကိုယ်စားပြု မြို့အမည်ဖြင့် ပြသည်။ ကိုယ်တိုင် ရှိခဲ့သည့် မြို့ အမြဲ မဟုတ်နိုင်သဖြင့် "အနီး" ဟု ဖော်ပြသည်။

journal.window.map.visible.text.you.can.name.a.place.hiding.within = နေရာကို အမည်ပေး၊ အိမ်/အလုပ် သတ်မှတ် သို့မဟုတ် ဖျောက်နိုင်သည်။ ဖျောက်လျှင် { $distance } အတွင်းကို မြေပုံတွင် မပြဘဲ နေ့စဉ် တည်နေရာ ဖော်ပြချက်များမှ ချန်ထားသည်။ ဤနေရာရှိ ထိုရက် စာရင်းတွင်မူ ဆက်ပြသည်။

journal.window.map.visible.text.your.journal.couldn.t.read.the = ဤရက်အတွက် သိမ်းထားသည့် တည်နေရာကို ဂျာနယ်က ဖတ်မရပါ။

journal.window.map.visible.text.your.journal.draws.this.from.the = ဖုန်းမှ ပေးပို့သည့် တိုင်းတာချက်များနှင့် ဂျာနယ်နှင့်အတူ ပါလာသည့် သို့မဟုတ် ဒေါင်းလုဒ်လုပ်ထားသည့် အမည်များကို သုံးပြီး ဂျာနယ်က ဤမြေပုံကို ရေးဆွဲသည်။ မြေပုံဝန်ဆောင်မှုထံ ဘာမှ မတောင်းပါ။

journal.window.map.visible.text.your.phone.often.reports.an.arrival = ဖုန်းက ရောက်ချိန်ကို ဦးစွာပို့ပြီး နောက်မှ သွားရောက်မှုတစ်ခုလုံး ပို့လေ့ရှိသည်။ နှစ်ခုစလုံးသည် သွားရောက်မှုတစ်ကြိမ်တည်း ဖြစ်သည်။

journal.window.map.week.heading = { $date }{ $slot1 }ပါဝင်သည့် အပတ်

journal.window.map.week.readings.without.stops = { $quantity ->
    *[other] တိုင်းတာချက် { $count } ခု၊ သွားရောက်ခဲ့ခြင်း သို့မဟုတ် ခဏနေခဲ့ခြင်း မရှိပါ
    }

journal.window.map.window.explanation.a.place.in.your.journal = ဂျာနယ်ထဲမှ နေရာတစ်ခု

journal.window.map.window.explanation.a.segment.your.journal.couldn.t = ဂျာနယ်က ဖတ်မရသည့် အပိုင်းတစ်ပိုင်း

journal.window.map.window.explanation.a.stay.your.journal.worked.out = ဂျာနယ်က တွက်ထုတ်ထားသည့် ခဏနေခဲ့ရာ

journal.window.map.window.explanation.a.visit.your.device.reported = သင့်စက်က တင်ပြထားသည့် သွားရောက်ခဲ့မှု

journal.window.map.window.explanation.a.visit.your.phone.reported = ဖုန်းက ပေးပို့သည့် သွားရောက်မှု

journal.window.map.window.explanation.approximate.location.each.reading.is.only = ခန့်မှန်းတည်နေရာ — တိုင်းတာချက်တစ်ခုစီတွင် ကီလိုမီတာ အနည်းငယ်အတွင်းသာ တိကျသည်။ မြို့အမည် ပေးနိုင်ပြီး အဆောက်အအုံအမည် မပေးနိုင်ပါ။

journal.window.map.window.explanation.approximate.location.miles = ခန့်မှန်းတည်နေရာ — တိုင်းတာချက်တစ်ခုစီတွင် မိုင် အနည်းငယ်အတွင်းသာ တိကျသည်။ မြို့အမည် ပေးနိုင်ပြီး အဆောက်အအုံအမည် မပေးနိုင်ပါ။

journal.window.map.window.explanation.choose.a.day.in.the.calendar = ပြက္ခဒိန်ထဲတွင် ရက်တစ်ရက် ရွေးပါ။

journal.window.map.window.explanation.choose.an.area.on.the.map = မြေပုံ သို့မဟုတ် စာရင်းမှ ဒေသတစ်ခု ရွေးပါ။ ပြက္ခဒိန်မှ ရက်တစ်ရက်ကိုလည်း ရွေးနိုင်သည်။

journal.window.map.window.explanation.each.bar.is.a.visit.your = ဘားတစ်ခုစီက ပေးပို့သည့် နားခဲ့ရာတစ်ခုကို ပြသည်။

journal.window.map.window.explanation.from.a.checkin = check-in မှ

journal.window.map.window.explanation.from.a.photo = ဓာတ်ပုံမှ
journal.window.map.window.explanation.hidden.from.the.map = မြေပုံမှ ဖျောက်ထားသည်

journal.window.map.window.explanation.in.the.chosen.area = ရွေးထားသည့် ဒေသထဲတွင်

journal.window.map.window.explanation.location.accuracy.couldn.t.be.downloaded = တည်နေရာတိကျမှုကို ဒေါင်းလုဒ်လုပ်မရပါ။ ခဏနေမှ ထပ်စမ်းပါ။

journal.window.map.window.explanation.location.accuracy.couldn.t.be.saved = တည်နေရာတိကျမှုကို ဂျာနယ်၏ ဖိုင်တွဲထဲ သိမ်းမရပါ။

journal.window.map.window.explanation.location.accuracy.failed.its.file.check = တည်နေရာတိကျမှု ဖိုင် စစ်ဆေးချက် မအောင်မြင်ပါ။ အသုံးမပြုမီ ထပ်ဒေါင်းလုဒ်လုပ်ပါ။

journal.window.map.window.explanation.location.comes.from.the.solstone.app = ဖုန်းရှိ solstone အက်ပ်တွင် ဖွင့်လိုက်သည့်အခါ တည်နေရာအချက်အလက် အက်ပ်မှ ဝင်လာသည်။ အက်ပ် လက်ခံရရှိသမျှ ဂျာနယ်ထဲ ဝင်ပြီး ဤနေရာတွင် ရက်အလိုက် ပေါ်လာသည်။

journal.window.map.window.explanation.location.couldn.t.be.read = တည်နေရာကို ဖတ်မရပါ

journal.window.map.window.explanation.map.fitted.to.these.areas = မြေပုံကို ဤဒေသများနှင့် အံဝင်အောင် ပြထားသည်

journal.window.map.window.explanation.margin.of.error.over.or = ဖြစ်နိုင်သည့် အမှားအကွာအဝေး { $margin } ကျော် သို့မဟုတ် မသိရပါ

journal.window.map.window.explanation.no.named.town.nearby = အနီးတွင် အမည်သိ မြို့ မရှိပါ

journal.window.map.window.explanation.open.it.in.transcripts.to.see = ကြည့်ရန် သို့မဟုတ် ဖျက်ရန် အမှတ်တရများ မြင်ကွင်းတွင် ဖွင့်ပါ

journal.window.map.window.explanation.the.area.with.the.most.days = ရက်အများဆုံး ဒေသ

journal.window.map.window.explanation.this.trip.s.busiest.area = ဤခရီးတွင် သွားခဲ့သည့်ရက် အများဆုံးဒေသ

journal.window.map.window.explanation.this.version.of.your.journal.has = ဤဂျာနယ်ဗားရှင်းတွင် တည်နေရာတိကျမှု ဒေါင်းလုဒ် မရှိပါ။

journal.window.map.window.explanation.tied.for.the.most.days = ရက်အများဆုံး နေရာများနှင့် အရေအတွက်တူသည်

journal.window.map.window.explanation.where.two.reports.cover.the.same = ပေးပို့ချက်နှစ်ခုတွင် အချိန်ထပ်နေလျှင် ထပ်နေသည့်အချိန်ကို တစ်ကြိမ်သာ ထည့်တွက်သည်။

journal.window.map.window.explanation.your.journal.couldn.t.read.part = ဤရက်၏ တည်နေရာ တစ်စိတ်တစ်ပိုင်းကို ဂျာနယ်က ဖတ်မရပါ။

journal.window.map.window.explanation.your.watch.gives.only.approximate.location = လက်ပတ်နာရီက ခန့်မှန်းတည်နေရာကိုသာ ပေးသဖြင့် ၎င်း၏ တိုင်းတာချက်များတွင် မြို့အမည်ကိုသာ ပြပြီး အဆောက်အအုံအမည် မပြပါ။

journal.window.entities.detail.tabs.label = အကြောင်းအရာ အပိုင်းများ

journal.window.entities.detail.tab.voice = အသံ

journal.window.entities.detail.tab.manage = စီမံခန့်ခွဲ

journal.window.entities.detail.hero.clue.badge = ကဏ္ဍ သဲလွန်စ

journal.window.entities.detail.hero.hidden.title = { $entity_name } ကို ဖျောက်ထားသည်

journal.window.entities.detail.hero.hidden.body = သိမ်းထားသည့် မှတ်စုများနှင့် ကဏ္ဍများရှိ အမည်တွေ့ရှိချက်များသည် ရှာဖွေမှုမှ ဖယ်ထားမည်ဖြစ်ပြီး ချိတ်ဆက်ထားသော အေးဂျင့်များ ရယူမရပါ။ ပြန်ပြပါက ပြန်ပေါ်လာမည်။

journal.window.entities.detail.hero.id.title = ဤအမည်သည် ID တစ်ခုနှင့် တူနေသည်

journal.window.entities.detail.hero.id.body = ဤနေရာတွင် မှတ်စုများ မရှိသေးပါ။ ထိုအမည်ကို ဖျောက်ထားပါ၊ သို့မဟုတ်

journal.window.entities.detail.hero.duplicate.title = ထပ်နေနိုင်သော အရာ: { $other_name }

journal.window.entities.detail.hero.duplicate.review = ပေါင်းစည်းမှု စစ်ဆေး

journal.window.entities.detail.loading.named = { $entity_name } ကို ဖွင့်နေသည်…

journal.window.entities.detail.moments.hidden.notice = { $entity_name } ကို ဖျောက်ထားစဉ် မှတ်စုများကို ဖျောက်ထားသည်။ ပြန်မြင်ရန် အပေါ်တွင် ပြန်ဖော်ပါ။

journal.window.entities.connections.direct.heading = တိုက်ရိုက်အထောက်အထား ({ $count })

journal.window.entities.connections.calendar.heading = သင့်ပြက္ခဒိန်မှသာ ({ $count })

journal.window.entities.connections.events.disclosure = { $events_quantity ->
   *[other] အတူပါဝင်ခဲ့သည့် အစီအစဉ်များမှသာ { $events } ခု
}

journal.window.entities.voice.subtitle = နမူနာတစ်ခုကို ဖွင့်သည့်အခါမှ အသံကို ဖွင့်ယူသည်။ { $name } မဟုတ်သော နမူနာများကို ဖယ်ရှားပါ။

journal.window.entities.voice.subtitle.unnamed = နမူနာတစ်ခုကို ဖွင့်သည့်အခါမှ အသံကို ဖွင့်ယူသည်။ ဤနေရာနှင့် မသက်ဆိုင်သော နမူနာများကို ဖယ်ရှားပါ။

journal.window.entities.voice.play = နမူနာ ဖွင့်

journal.window.entities.voice.stop = နမူနာ ရပ်

journal.window.entities.voice.playing = နမူနာ ဖွင့်နေသည်…

journal.window.entities.voice.recording.removed = အသံဖိုင်ကို သင့်မှတ်တမ်းမှ ဖယ်ရှားပြီးဖြစ်သည်

journal.window.entities.voice.audio.unavailable = အသံနမူနာ မရရှိနိုင်ပါ

journal.window.entities.voice.removed.done = အသံနမူနာကို ဖယ်ရှားပြီးပါပြီ။

journal.window.entities.curation.notes.edit.helper.multi = { $facets } ရှိ ဤမှတ်စုကို အပ်ဒိတ်လုပ်မည်။ နေ့စဉ် အပ်ဒိတ်များက ပြင်ဆင်ထားသည့် မှတ်စုကို ထပ်မရေးပါ။ ယခင်ရက်များကို ပြန်ဖတ်လျှင်လည်း ယခင်စကားလုံးများ ပြန်ပေါ်မလာပါ။

journal.window.entities.curation.notes.hide.toast.multi = { $facets } မှ မှတ်စုကို ဖျောက်ထားသည်။

journal.window.entities.curation.notes.keep.effect = ဤမှတ်စုကို { $keep_facet } တွင် ဆက်ထားပြီး { $other_facets } မှ ဖျောက်ထားမည်။

journal.window.entities.curation.notes.keep.heading = ဤမှတ်စုကို ကဏ္ဍတစ်ခုတည်းတွင် ဆက်ထား

journal.window.entities.curation.notes.keep.submit = { $keep_facet } တွင် ဆက်ထား

journal.window.entities.curation.notes.keep.toast = { $keep_facet } တွင် ဆက်ထားပြီး { $other_facets } မှ ဖျောက်ထားသည်။

journal.window.entities.curation.notes.menu.keep = ကဏ္ဍတစ်ခုတည်းတွင် ဆက်ထား…

journal.window.facets.activities.media.action.move = ရွှေ့…

journal.window.facets.activities.media.action.move.label.photo = ရွှေ့… အခြားလုပ်ဆောင်ချက်သို့ ရွှေ့မည့် ဓာတ်ပုံ၊ { $time }

journal.window.facets.activities.media.action.move.label.screenshot = ရွှေ့… အခြားလုပ်ဆောင်ချက်သို့ ရွှေ့မည့် မျက်နှာပြင်ပုံ၊ { $time }

journal.window.facets.activities.media.action.remove = ဖယ်ရှား

journal.window.facets.activities.media.action.remove.label.photo = ဖယ်ရှား — ဤလုပ်ဆောင်ချက်မှ ဖယ်ရှားမည့် ဓာတ်ပုံ၊ { $time }

journal.window.facets.activities.media.action.remove.label.screenshot = ဖယ်ရှား — ဤလုပ်ဆောင်ချက်မှ ဖယ်ရှားမည့် မျက်နှာပြင်ပုံ၊ { $time }

journal.window.facets.activities.media.action.restore = ပြန်ယူ

journal.window.facets.activities.media.action.restore.label.photo = ပြန်ယူ — ဤလုပ်ဆောင်ချက်သို့ ပြန်တွဲထည့်မည့် ဓာတ်ပုံ၊ { $time }

journal.window.facets.activities.media.action.restore.label.screenshot = ပြန်ယူ — ဤလုပ်ဆောင်ချက်သို့ ပြန်တွဲထည့်မည့် မျက်နှာပြင်ပုံ၊ { $time }

journal.window.facets.activities.media.action.undo = ပြန်ရုပ်သိမ်း

journal.window.facets.activities.media.heading = ပုံများ

journal.window.facets.activities.media.kind.photo = ဓာတ်ပုံ

journal.window.facets.activities.media.kind.screenshot = မျက်နှာပြင်ပုံ

journal.window.facets.activities.media.load.failed = ပုံကို ဖွင့်မရပါ

journal.window.facets.activities.media.move.cancel = ဤနေရာတွင် ဆက်ထား

journal.window.facets.activities.media.move.current = လက်ရှိ

journal.window.facets.activities.media.move.empty = ဤပုံကို ရွှေ့ရန် အချိန်နီးသည့် အခြားလုပ်ဆောင်ချက် မရှိပါ။

journal.window.facets.activities.media.move.error = ထိုပုံကို ရွှေ့မရပါ။ ထပ်စမ်းပါ။

journal.window.facets.activities.media.move.filter.empty = ထိုရှာဖွေမှုနှင့် ကိုက်ညီသည့် လုပ်ဆောင်ချက် မရှိပါ။

journal.window.facets.activities.media.move.filter.label = လုပ်ဆောင်ချက်များ စစ်ထုတ်

journal.window.facets.activities.media.move.filter.placeholder = ခေါင်းစဉ်၊ ကဏ္ဍ သို့မဟုတ် အချိန်ဖြင့် ရှာဖွေ

journal.window.facets.activities.media.move.group.nearby = အချိန်နီးသည့် လုပ်ဆောင်ချက်များ

journal.window.facets.activities.media.move.group.other = အခြားလုပ်ဆောင်ချက်များ

journal.window.facets.activities.media.move.heading.photo = ဓာတ်ပုံ ({ $time }) ကို အခြားလုပ်ဆောင်ချက်သို့ ရွှေ့

journal.window.facets.activities.media.move.heading.screenshot = မျက်နှာပြင်ပုံ ({ $time }) ကို အခြားလုပ်ဆောင်ချက်သို့ ရွှေ့

journal.window.facets.activities.media.move.receipt = "{ $activity_title }" သို့ ရွှေ့ပြီး။

journal.window.facets.activities.media.open.image = အရွယ်အစားအပြည့် ပြ

journal.window.facets.activities.media.open.label.photo = ဓာတ်ပုံ ဖွင့်၊ { $time }

journal.window.facets.activities.media.open.label.photo.described = ဓာတ်ပုံ ဖွင့်၊ { $time }: { $description }

journal.window.facets.activities.media.open.label.screenshot = မျက်နှာပြင်ပုံ ဖွင့်၊ { $time }

journal.window.facets.activities.media.open.label.screenshot.described = မျက်နှာပြင်ပုံ ဖွင့်၊ { $time }: { $description }

journal.window.facets.activities.media.relation.earlier = အစောပိုင်းမှ

journal.window.facets.activities.media.relation.justafter = လုပ်ဆောင်ချက်အပြီး မကြာမီ

journal.window.facets.activities.media.relation.justbefore = လုပ်ဆောင်ချက် မစမီ ခဏအလို

journal.window.facets.activities.media.relation.nearby = အချိန်နီး

journal.window.facets.activities.media.relation.ownerpinned = ကိုယ်တိုင် ထည့်ထားသည်

journal.window.facets.activities.media.remove.error = ထိုပုံကို ဖယ်ရှားမရပါ။ ထပ်စမ်းပါ။

journal.window.facets.activities.media.remove.receipt.photo = ဤလုပ်ဆောင်ချက်မှ ဖယ်ရှားပြီး။ ဓာတ်ပုံသည် သင့်ဂျာနယ်ထဲတွင် ဆက်ရှိမည်။

journal.window.facets.activities.media.remove.receipt.screenshot = ဤလုပ်ဆောင်ချက်မှ ဖယ်ရှားပြီး။ မျက်နှာပြင်ပုံသည် သင့်ဂျာနယ်ထဲတွင် ဆက်ရှိမည်။

journal.window.facets.activities.media.removed.moved.to = "{ $activity_title }" သို့ ရွှေ့ထားသည်

journal.window.facets.activities.media.removed.note = ဖယ်ရှားထားသည့် ပုံများသည် သင့်ဂျာနယ်ထဲတွင် ဆက်ရှိမည်ဖြစ်ပြီး သင် ပြန်မယူမချင်း ဤနေရာနှင့် ပြန်ဆက်စပ်မည် မဟုတ်ပါ။

journal.window.facets.activities.media.removed.summary = { $quantity ->
   *[other] { $count } ပုံ ဖယ်ရှားထားသည်
    }

journal.window.facets.activities.media.restore.error = ထိုပုံကို ပြန်ယူမရပါ။ ထပ်စမ်းပါ။

journal.window.facets.activities.media.restore.receipt = ဤလုပ်ဆောင်ချက်သို့ ပြန်ယူပြီး။

journal.window.facets.activities.media.show.all = { $quantity ->
   *[other] ပုံ { $count } ပုံလုံး ပြ
    }

journal.window.facets.activities.media.show.fewer = အနည်းငယ်သာ ပြ

journal.window.facets.activities.media.time.unknown = ရက်စွဲ မပါ

journal.window.facets.activities.media.viewer.label.photo = ဓာတ်ပုံ ကြည့်ရန်

journal.window.facets.activities.media.viewer.label.screenshot = မျက်နှာပြင်ပုံ ကြည့်ရန်

journal.window.entities.merge.keep.progress = { $total_quantity ->
       *[other] { $total } တွဲကို သီးခြားစီ ထားနေသည်…
    }
journal.window.entities.observation.none.with.entity.shared = { $entity_name } အကြောင်း မှတ်စုများ ဤနေရာတွင် မရှိသေးပါ။ အပေါ်ရှိ ဆက်နွယ်မှုများသည် အတူပါဝင်သည့် အစီအစဉ်များမှ လာသည်။
journal.window.facets.curation.ambiguity.resolved.partial = { $resolved_quantity ->
    *[other] ရွေးချယ်မှု { $resolved } ခုကို { $candidate_name } အဖြစ် သိမ်းပြီးပါပြီ။ { $remaining_quantity ->
        *[other] ဤအုပ်စုတွင် { $remaining } ခု ကျန်သေးသည်။
    }
}
journal.window.facets.curation.ambiguity.resolved.receipt = { $resolved_quantity ->
    *[other] ရွေးချယ်မှု { $resolved } ခုကို { $candidate_name } အဖြစ် သိမ်းပြီးပါပြီ။
}
journal.window.facets.curation.set.aside.subtitle = အလိုအလျောက် ကိုင်တွယ်ပြီး သို့မဟုတ် ဘေးဖယ်ထားသည်။ ဤအပိုင်းတွင် အဖြေစောင့်နေသည့် အရာ မရှိပါ။

journal.window.entities.connections.showing.count = {
    $shown_quantity ->
    *[other] {
        $total_quantity ->
        *[other] စုစုပေါင်း { $total } ခုအနက် { $shown } ခု ပြနေသည်
    }
}
journal.window.entities.list.select.page.count = {
    $total_quantity ->
    *[other] ဤစာမျက်နှာပေါ်ရှိ { $total } ခုကို ရွေး
}
journal.window.facets.experiences.people.signin.required = တစ်စုံတစ်ဦးကို ချိတ်ဆက်ရန် သို့မဟုတ် အဖွဲ့တစ်ခု စတင်ရန် အထက်တွင် Atmosphere ဖြင့် လက်မှတ်ထိုးဝင်ပါ။

journal.window.entities.linkedin.connected = { $day } တွင် LinkedIn ၌ ချိတ်ဆက်ခဲ့သည်

journal.window.entities.linkedin.failed = ပြောင်း၍မရပါ။ ထပ်စမ်းပါ။

journal.window.entities.linkedin.heading = သင့် LinkedIn ထည့်သွင်းမှုမှ

journal.window.entities.linkedin.listed.both = { $day } အရ LinkedIn တွင် { $company } ၌ { $title } ဟု ဖော်ပြထားသည်

journal.window.entities.linkedin.listed.one = { $day } အရ LinkedIn တွင် { $value } ဟု ဖော်ပြထားသည်

journal.window.entities.linkedin.not.them = ဤလူ မဟုတ်ပါ

journal.window.entities.linkedin.open = ချိတ်ဆက်ခဲ့သည့်နေ့ကို ဖွင့်

journal.window.entities.linkedin.removed = ဤအမည်ရှိ LinkedIn အဆက်အသွယ်သည် အခြားသူဖြစ်ကြောင်း သင် ပြောထားသည်။

journal.window.entities.linkedin.undo = ပြန်ရုပ်သိမ်း

journal.window.entities.detail.aliases.more = { $more_quantity ->
   *[other] နောက်ထပ် { $more } ခု
    }

journal.window.entities.detail.aliases.show.fewer = လျှော့ပြ

journal.window.entities.merge.suggestion.facets = { $facets } တွင်

journal.window.facets.activities.hide.failed = ဤအရာကို ဖျောက်မရပါ။ ပြနေဆဲ ဖြစ်သည်။ ထပ်စမ်းပါ။

journal.window.facets.activities.title.show.all = ခေါင်းစဉ် အပြည့်အစုံ ပြ

journal.window.facets.activities.title.show.less = လျှော့ပြ

journal.window.facets.activities.unhide.failed = ဤအရာကို ပြန်ပြမရပါ။ ဖျောက်ထားဆဲ ဖြစ်သည်။ ထပ်စမ်းပါ။

journal.window.facets.curation.pair.more = နောက်ထပ် အသံဖိုင်များနှင့် အသေးစိတ်

journal.window.facets.experiences.empty.day.today = ယနေ့မှ ထူးခြားသည့် ဖြစ်ရပ်များသည် ယနေ့ ပြီးဆုံးချိန်တွင် ပေါ်လာမည်။ သို့မဟုတ် ကိုယ်တိုင် တစ်ခု စတင်နိုင်သည်။

journal.window.facets.experiences.empty.day.today.heading = ယနေ့အတွက် အတွေ့အကြုံ မရှိသေးပါ

journal.window.map.disclosure.label.how.nights.are.counted = ညအရေအတွက် ရေတွက်ပုံ

journal.window.map.place.recorded.range = { $first } မှ { $last }

journal.window.map.place.recorded.range.today = { $first } မှ ယနေ့အထိ

journal.window.map.visible.text.a.night.counts = { $from } နှင့် { $to } ကြားတွင် လည်ပတ်မှု သို့မဟုတ် ခဏနေခဲ့မှု အနည်းဆုံး နှစ်နာရီ ကြာပါက တစ်ညအဖြစ် ရေတွက်သည်။

journal.window.map.visible.text.one.stop.one.row = နားခဲ့ရာ တစ်နေရာတွင် သင့်စက် တစ်လုံးထက်ပို၍ ရှိနေပါက အတန်းတစ်ခုတည်းအဖြစ် ပြသည်။ ထိုအချိန်တွင် ထိုနေရာ၌ ရယူခဲ့သည့် တိုင်းတာချက်များကိုလည်း ၎င်းနှင့်အတူ ရေတွက်သည်။

journal.window.entities.delete.erases.when = { $when ->
    [today] ပြန်လည်ရယူခြင်း မပြုပါက ယနေ့ အပြီးဖျက်မည်။
    [tomorrow] ပြန်လည်ရယူခြင်း မပြုပါက မနက်ဖြန် အပြီးဖျက်မည်။
   *[date] ပြန်လည်ရယူခြင်း မပြုပါက { $erase_day } တွင် အပြီးဖျက်မည်။
    }

journal.window.entities.delete.they.erase.when = { $when ->
    [today] ပြန်လည်ရယူခြင်း မပြုပါက ယင်းတို့ကို ယနေ့ အပြီးဖျက်မည်။
    [tomorrow] ပြန်လည်ရယူခြင်း မပြုပါက ယင်းတို့ကို မနက်ဖြန် အပြီးဖျက်မည်။
   *[date] ပြန်လည်ရယူခြင်း မပြုပါက ယင်းတို့ကို { $erase_day } တွင် အပြီးဖျက်မည်။
    }

journal.window.entities.faces.self.chosen.alt = သင့်ပရိုဖိုင်ပုံ

journal.window.entities.faces.self.confirmed.lede = သင့်ပရိုဖိုင်ပုံအဖြစ် ဤပုံကို ရွေးထားသည်။

journal.window.entities.faces.self.dismissed.lede = သင့်အတွက် ပရိုဖိုင်ပုံ မရွေးထားပါ။ သင် ဖြစ်နိုင်သည့် အခြားပရိုဖိုင်ပုံများ တွေ့လာလျှင် ဤနေရာတွင် ပေါ်လာနိုင်သည်။

journal.window.entities.faces.self.done.chosen = သင့်ပရိုဖိုင်ပုံကို သိမ်းပြီး။

journal.window.entities.faces.self.done.dismissed = သင့်အတွက် ပရိုဖိုင်ပုံ မသိမ်းထားပါ။

journal.window.entities.faces.self.done.rejected = အိုကေ၊ ဤပုံသည် သင် မဟုတ်ပါ။

journal.window.entities.faces.self.facet.hint = သင့်ပရိုဖိုင်ပုံ ရွေး

journal.window.entities.faces.self.meeting.alt = { $day } နေ့ အစည်းအဝေးမှ သင် ဖြစ်နိုင်သည့် ပရိုဖိုင်ပုံ

journal.window.entities.faces.self.not.them = မိမိ မဟုတ်

journal.window.entities.faces.self.photo.alt = { $day } နေ့ ဓာတ်ပုံမှ သင် ဖြစ်နိုင်သည့် ပရိုဖိုင်ပုံ

journal.window.entities.faces.self.possible.lede = သင့်အစည်းအဝေးများမှ ဤပရိုဖိုင်ပုံများသည် သင် ဖြစ်နိုင်သည်။ တစ်ပုံ မရွေးမချင်း မည်သည့်ပုံကိုမျှ မသုံးပါ။

journal.window.entities.faces.self.possible.lede.photos = သင့်အစည်းအဝေးများ သို့မဟုတ် ဓာတ်ပုံများမှ ဤပရိုဖိုင်ပုံများသည် သင် ဖြစ်နိုင်သည်။ တစ်ပုံ မရွေးမချင်း မည်သည့်ပုံကိုမျှ မသုံးပါ။

journal.window.entities.faces.self.possible.lede.photos.only = သင့်ဓာတ်ပုံများမှ ဤပရိုဖိုင်ပုံများသည် သင် ဖြစ်နိုင်သည်။ တစ်ပုံ မရွေးမချင်း မည်သည့်ပုံကိုမျှ မသုံးပါ။

journal.window.entities.faces.self.possible.title = သင့်ပရိုဖိုင်ပုံ ရွေး

journal.window.entities.faces.self.source.anchored = သင့်အမည်၏ ဘေးတွင်

journal.window.entities.faces.self.source.box = သင့်ဗီဒီယိုအကွက်ထဲတွင်

journal.window.entities.faces.self.suggested.title = ဤပုံထဲရှိသူသည် သင် ဖြစ်ပါသလား။

journal.window.facets.activities.place.device.then = { $device_name } ထိုအချိန်က ရှိခဲ့သည့်နေရာ: { $place }

journal.window.facets.experiences.hide.activities.link = { $quantity ->
    *[other] လုပ်ဆောင်ချက်များကို ကြည့်
    }

journal.window.facets.experiences.hide.activities.none = ဤအတွေ့အကြုံကို ဖျောက်ထားသည်။

journal.window.facets.experiences.hide.activities.shown = { $quantity ->
    *[other] ဤအတွေ့အကြုံကို ဖျောက်ထားသည်။ ၎င်းထဲရှိ လုပ်ဆောင်ချက် { $count } ခုသည် ရှာဖွေမှုနှင့် ချိတ်ဆက်ထားသည့် အေးဂျင့်များတွင် ပေါ်နေသေးသည်။ ယင်းတို့ကိုလည်း ဖျောက်နိုင်သည်။
    }

journal.window.facets.experiences.people.row.counts.both = { $sent_quantity ->
    *[other] မျှဝေထားသည် { $sent } ခု · { $got_quantity ->
        *[other] ထိုသူထံမှ { $got } ခု
    }
    }

journal.window.facets.experiences.people.row.counts.members = { $people_quantity ->
    *[other] လူ { $people } ဦး · { $sent_quantity ->
        *[other] မျှဝေထားသည် { $sent } ခု
    }
    }

journal.window.facets.experiences.story.none = ဤနေရာတွင် ဇာတ်ကြောင်း မရှိပါ။

journal.window.facets.experiences.story.waiting = သင့်ဂျာနယ်သည် ဤဇာတ်ကြောင်းကို မရေးရသေးပါ။

journal.window.map.month.choice.trip.dates = ခရီးစဉ် ({ $date }) တွင်

journal.window.map.month.live.zoomed.in = ချဲ့ထားသည်

journal.window.map.month.live.zoomed.out = ချုံ့ထားသည်

journal.window.map.time.since.day = { $start } မှ

journal.window.map.time.until.day = { $end } အထိ

journal.window.facets.curation.ambiguity.apply = သိမ်း

journal.window.facets.curation.ambiguity.no = မဟုတ်ပါ

journal.window.facets.curation.ambiguity.origins = ၎င်းတို့ ပေါ်လာခဲ့သည့် နေရာများ

journal.window.facets.curation.ambiguity.origins.one = ဤအမည် ပေါ်လာခဲ့သည့် နေရာများ

journal.window.facets.curation.ambiguity.same = "{ $ambiguous_name }" သည် { $candidate_name } နှင့် အတူတူပင်လား။

journal.window.facets.curation.ambiguity.same.person = "{ $ambiguous_name }" သည် { $candidate_name } နှင့် လူတစ်ဦးတည်းပင်လား။

journal.window.facets.curation.ambiguity.unticked = အချို့ကို အမှန်ခြစ်ပါက ကျန်အရာများ နောက်မှအတွက် ဤနေရာတွင် ကျန်မည်။

journal.window.facets.curation.ambiguity.which.names = ဤအရာများထဲမှ မည်သည့်အရာများသည် { $candidate_name } ဖြစ်သနည်း။

journal.window.facets.curation.ambiguity.which.ticked = အမှန်ခြစ်ထားသည့် အမည်များနှင့် မည်သည့်အရာ ကိုက်ညီသနည်း။

journal.window.facets.curation.ambiguity.yes = ဟုတ်ပါသည်

journal.window.facets.curation.review.lead = သင့်ဂျာနယ်၏ အခိုင်မာဆုံး အကြံပြုချက်များကို ဦးစွာ ပြထားသည်။ ကျန်အရာများ စောင့်နိုင်ပြီး မဖြေခဲ့လျှင်လည်း ဘာမှ မပျက်ပါ။

journal.window.facets.activities.media.fit = ဝင်းဒိုးအတွင်း အံဝင်အောင် ပြ
journal.window.facets.curation.answered.choice = ရွေးချယ်ခဲ့သည်: { $choice }
journal.window.facets.curation.answered.merged = { $name } ထဲသို့ ပေါင်းစည်းပြီး။
journal.window.map.count.photo = { $quantity ->
   *[other] ဓာတ်ပုံ { $count } ပုံ
}
journal.window.map.count.photo.over = { $quantity ->
   *[other] { $duration } ကာလအတွင်း ဓာတ်ပုံ { $count } ပုံ
}

journal.window.entities.connections.you.entries = { $entries_quantity ->
        *[other] ထည့်သွင်းချက် { $entries } ခု · နောက်ဆုံး { $day }
    }

journal.window.facets.curation.ambiguity.waiting = { $waiting_quantity ->
        *[other] ဤအမည်များသည် အနီးစပ်ဆုံး ကိုက်ညီမှုများ ဖြစ်သည်။ နောက်ထပ် { $waiting } ခု လာဦးမည်။
    }

journal.window.facets.experiences.edit.save.changed = ပြင်ဆင်နေစဉ် ဤအတွေ့အကြုံ ပြောင်းလဲသွားသဖြင့် ပြောင်းလဲမှုများကို သိမ်းမရပါ။ ရေးထားသည်များ ဤနေရာတွင် ရှိနေသေးသည်။ သိမ်းထားလိုသမျှကို ကူးယူပါ။ ထို့နောက် "ပယ်ဖျက်" ကို နှိပ်ပြီး ပြန်ပြင်ပါ။

journal.window.facets.experiences.review.headings = { $quantity ->
        *[other] လုပ်ဆောင်ချက် ခေါင်းစဉ် { $count } ခု
    }

journal.window.facets.experiences.review.summary = အနှစ်ချုပ်

journal.window.facets.experiences.review.title = ခေါင်းစဉ်

journal.window.facets.experiences.shared.state.review.sent = သင့်ဂျာနယ်၏ ယခင်ဗားရှင်းက ဤအရာအချို့ကို { $name } ထံ ပို့ထားပြီး ဖြစ်နိုင်သည်။

journal.window.facets.experiences.sheet.named.fix.photo = ဓာတ်ပုံ၏ ဖော်ပြချက်တွင် အမည် မပါစေရန် ထိုဓာတ်ပုံကို ချန်ထားပါ။

journal.window.facets.experiences.sheet.photo.text = ဓာတ်ပုံတစ်ပုံစီကို ဘေးရှိ ဖော်ပြချက်နှင့်အတူ ပို့မည်။ နောက်ပိုင်းတွင် ဂျာနယ်က ဖော်ပြချက်တစ်ခုကို ပြောင်းလဲပါက ဤနေရာတွင် ပြန်မသိမ်းမချင်း ဓာတ်ပုံကို ထိုဖော်ပြချက် မပါဘဲ ပို့မည်။

journal.window.facets.experiences.sheet.review.headings = သိမ်းသည့်အခါ လုပ်ဆောင်ချက်၏ ခေါင်းစဉ်ကို { $name } ထံ ပို့မည်။ ဦးစွာ ပြောင်းလိုပါက လုပ်ဆောင်ချက်၏ ခေါင်းစဉ်ကို ပြင်ပါ။ မပို့ဘဲ ချန်ထားလိုပါက ထိုလုပ်ဆောင်ချက်ကို ချန်ထားပါ။

journal.window.facets.experiences.sheet.review.words = သိမ်းသည့်အခါ ဤစကားလုံးများကို { $name } ထံ ပို့မည်။ ဦးစွာ ပြောင်းလိုပါက အတွေ့အကြုံကို ပြင်ပါ။

journal.window.facets.experiences.where.photo = ဓာတ်ပုံ၏ ဖော်ပြချက်

journal.window.entities.folder.filter = စစ်ထုတ်မှု: { $folder }

journal.window.entities.folder.filter.count = စစ်ထုတ်မှု: { $folder } ({ $count })

journal.window.facets.activities.journal.now = ဂျာနယ်တွင် ယခု ဖော်ပြထားသည်: { $text }

journal.window.facets.activities.left.words = ရိုက်ထည့်ခဲ့သည်များ

journal.window.facets.activities.linked.day = ထိုနေ့ကို ကြည့်

journal.window.facets.activities.linked.missing = ဤနေ့တွင် ဤလုပ်ဆောင်ချက်ကို ရှာမတွေ့ပါ။ ပြောင်းလဲသွားခြင်း ဖြစ်နိုင်သည်။

journal.window.facets.activities.linked.reason.facet = ၎င်းသည် ယခု ကြည့်နေသည့် ကဏ္ဍ မဟုတ်ဘဲ { $facet } ထဲတွင် ရှိသည်

journal.window.facets.activities.linked.reason.muted = ၎င်းသည် ရပ်နားထားသည့် { $facet } ကဏ္ဍထဲတွင် ရှိသည်

journal.window.facets.activities.look.empty = ဤလုပ်ဆောင်ချက်အကြောင်း နောက်ထပ် ရေးထားခြင်း မရှိပါ။

journal.window.facets.curation.gone = ဤအရာကို ဖြေပြီးဖြစ်သည် သို့မဟုတ် အကြံပြုထားခြင်း မရှိတော့ပါ။

journal.window.facets.curation.gone.typed = ဤနေရာတွင် ရိုက်ထည့်ခဲ့သည်များ: { $text }

journal.window.facets.curation.look.person = { $person_name } အကြောင်း

journal.window.facets.experiences.error.share.changed.review = ဤမျှဝေမှု ပြောင်းလဲသွားသည်။ ပြန်စစ်ရန် မျှဝေမီနူးကို ထပ်ဖွင့်ပါ။

journal.window.facets.experiences.error.share.updated.page = သင့်ဂျာနယ် အပ်ဒိတ်လုပ်ပြီးပါပြီ။ စာမျက်နှာကို ပြန်ဖွင့်ပြီး မျှဝေလိုသည်များကို ရွေးပါ။

journal.window.facets.experiences.shared.state.review.body.more = ဤအတွေ့အကြုံ၏ အစိတ်အပိုင်းတစ်ခု စောင့်နေသည်: { $parts }။ ပြန်စစ်မပြီးမချင်း ဤအစိတ်အပိုင်းမှ နောက်ထပ် မည်သည့်အရာမျှ { $name } ထံ မပို့ပါ။

journal.window.facets.experiences.shared.state.review.deleted = ဤအတွေ့အကြုံ၏ အချို့သည် ဖျက်လိုက်သည့် အရာတစ်ခုမှ လာနိုင်ခြေရှိသည်: { $parts }။ ဖျက်လိုက်သည့်အရာ မပါဘဲ အတွေ့အကြုံကို ဂျာနယ်က ပြန်ရေးပြီးသည်အထိ သို့မဟုတ် ဤအရာကို ပြန်စစ်ပြီးသည်အထိ ထိုအပိုင်းကို { $name } ရရှိမည့်အရာမှ ချန်ထားမည်။

journal.window.facets.experiences.shared.state.review.deleted.unsent = ဤအတွေ့အကြုံ၏ အချို့သည် ဖျက်လိုက်သည့် အရာတစ်ခုမှ လာနိုင်ခြေရှိသည်: { $parts }။ သင့်ဂျာနယ်က ပြန်ပို့နိုင်သည်အထိ { $name } ထံ ရှိသည့် မိတ္တူတွင် ထိုအရာ ပါဝင်နေနိုင်သေးသည်။

journal.window.facets.experiences.sheet.changed.meanwhile = တစ်စုံတစ်ဦးကို ဆက်စပ်နေစဉ် ဤအတွေ့အကြုံ ပြောင်းလဲသွားသည်။ အသစ် သို့မဟုတ် စကားလုံးပြောင်းထားသည်များကို အမှန်မခြစ်ဘဲ စတင်ထားသည်။ ခေါင်းစဉ်နှင့် အနှစ်ချုပ်သည် အမြဲ ပါသွားသဖြင့် ယင်းတို့ကို ပြန်ဖတ်ပါ။

journal.window.facets.experiences.sheet.deleted.heading = ဖျက်လိုက်သည့်အရာမှ ဖြစ်နိုင်သည်

journal.window.facets.experiences.sheet.deleted.title = သိမ်းလိုက်သည့်အခါ ခေါင်းစဉ်သည် { $name } ထံ အမြဲ ရောက်သွားသည်။ ဤခေါင်းစဉ်ကို ချန်ထားရန် အတွေ့အကြုံ၏ ခေါင်းစဉ်ကို ဦးစွာ ပြင်ပါ၊ သို့မဟုတ် မသိမ်းဘဲ ပိတ်ပါ။

journal.window.facets.experiences.sheet.deleted.why = ဤအတွေ့အကြုံ ဖန်တီးရာတွင် သုံးခဲ့သည့် အရာတစ်ခုကို ဖျက်ပြီး ဖြစ်သည်။

journal.window.facets.experiences.sheet.scope.deleted = ဤခေါင်းစဉ်သည် ဖျက်လိုက်သည့် အရာတစ်ခုမှ လာနိုင်ခြေရှိသည်။

journal.window.entities.field.label.label = အညွှန်း

journal.window.entities.folder.labels.common = အသုံးများသည့် အညွှန်းများ

journal.window.entities.folder.labels.show.all = { $count } ခုလုံး ပြ

journal.window.entities.folder.labels.show.fewer = လျှော့ပြ

journal.window.entities.response.label.too.long = အညွှန်းကို စာလုံး { $maximum } လုံး သို့မဟုတ် ထိုထက်နည်းအောင် ထားပါ။

journal.window.entities.visible.text.label.hint = ဤအရာသည် မည်သူ သို့မဟုတ် မည်သည့်အရာ ဖြစ်ကြောင်း ဖော်ပြသည့် စကားလုံး တစ်လုံး နှစ်လုံး (ဥပမာ မိတ်ဆွေ၊ ကြောင် သို့မဟုတ် ဘဏ်) ဖြစ်သည်။ အလွတ်ဖြစ်နေပါက သင်ရှင်းလင်းထားသည့် စကားလုံး ဖြစ်နေလျှင်ပင် သင့်ဂျာနယ်က ဖြည့်ထားနိုင်သည်။ သင်ရိုက်ထည့်ထားသည့် အညွှန်းကို သင့်ဂျာနယ်က မည်သည့်အခါမျှ မပြောင်းပါ။

journal.window.map.place.reload = ဤနေရာကို ပြန်ဖွင့်

journal.window.map.place.saved.unavailable = သိမ်းပြီး။ ဂျာနယ်က ဤနေရာကို ပြန်မဖွင့်နိုင်ပါ။

journal.window.map.response.places.unavailable = သင့်ဂျာနယ်က နေရာစာရင်းကို မဖတ်နိုင်သောကြောင့် မည်သည့်နေရာများကို ဖျောက်ထားသည်ကို မြေပုံက မသိနိုင်ပါ။

journal.window.entities.delete.rest.unanswered = ကျန်ရှိသည်များအတွက် သင့်ဂျာနယ်မှ အဖြေမရသဖြင့် အချို့သည်လည်း အမှိုက်ပုံးထဲတွင် ရှိနေနိုင်သည်။ စစ်ဆေးရန် ပြန်ဖွင့်ပါ။

journal.window.entities.delete.rest.unanswered.erase = ကျန်ရှိသည်များအတွက် သင့်ဂျာနယ်မှ အဖြေမရသဖြင့် အချို့သည်လည်း အပြီးဖျက်ပြီး ဖြစ်နေနိုင်သည်။ စစ်ဆေးရန် ပြန်ဖွင့်ပါ။

journal.window.entities.merge.preview.direction.same.name = { $target_name } အမည်ရှိ မှတ်သားထားသည့် အရာနှစ်ခုသည် တစ်ခုတည်း ဖြစ်သွားမည်

journal.window.entities.merge.preview.direction.same.name.linked = { $source_name } နှင့် { $target_name } တို့ တစ်ခုတည်း ဖြစ်သွားမည်။ ဒုတိယတစ်ခုက ယင်း၏ အသေးစိတ်များကို ဆက်ထားမည်။

journal.window.entities.response.candidate.facet.candidate.restore.accepted = ဤအကြံပြုချက်ကို လက်ခံပြီးဖြစ်သဖြင့် ပြန်ယူမရပါ။

journal.window.entities.response.candidate.facet.candidate.restore.failed = ဤအကြံပြုချက်ကို ပြန်ယူမရပါ။ ထပ်စမ်းပါ။

journal.window.entities.response.detail.your.own.entity.is.a.person = ဤအရာသည် သင်ဖြစ်ပြီး သင့်ကိုယ်ပိုင် မှတ်သားထားသည့် အရာသည် အမြဲ လူ ဖြစ်သည်။

journal.window.entities.response.merge.refusal.name.missing = { $name } ကို ရှာမတွေ့ပါ။ { $other } ကို ဆိုလိုပါက ID { $id } ကို သုံးပါ။

journal.window.entities.response.merge.refusal.no.type = ယင်းတို့အနက် တစ်ခုတွင် အမျိုးအစား မရှိသဖြင့် လူဟု ယူဆသည်။ ယင်း၏ အမျိုးအစားကို ဦးစွာ သတ်မှတ်ပါ။

journal.window.entities.response.name.shared = { $name } အမည်ရှိ မှတ်သားထားသည့် အရာ တစ်ခုထက်ပိုရှိသည်။ ဆိုလိုသည့်အရာကို ဖွင့်ပါ သို့မဟုတ် ယင်း၏ ID ကို သုံးပါ: { $ids }

journal.window.entities.trust.merge.action.same.name = တစ်ခုတည်းအဖြစ် ပေါင်းစည်း

journal.window.entities.trust.merge.confirm.same.name = "{ $target_name }" အမည်ရှိ မှတ်သားထားသည့် အရာနှစ်ခုကို တစ်ခုတည်းအဖြစ် ပေါင်းစည်းမည်လား။ ပြန်ရုပ်သိမ်းမရပါ။ ဖွင့်ထားသည့်အရာက ယင်း၏ အသေးစိတ်များကို ဆက်ထားမည်။ ယင်းတို့၏ အခြားခေါ်အမည်များ၊ အီးမေးလ်များ၊ မှတ်စုများ၊ ကဏ္ဍဆက်စပ်မှုများ၊ အသံနမူနာများနှင့် ဓာတ်ပုံများ ပေါင်းစည်းသွားမည်။

journal.window.entities.trust.merge.confirm.same.name.picked = "{ $target_name }" အမည်ရှိ မှတ်သားထားသည့် အရာနှစ်ခုကို တစ်ခုတည်းအဖြစ် ပေါင်းစည်းမည်လား။ ပြန်ရုပ်သိမ်းမရပါ။ ရွေးထားသည့်အရာက ယင်း၏ အသေးစိတ်များကို ဆက်ထားမည်။ ယင်းတို့၏ အခြားခေါ်အမည်များ၊ အီးမေးလ်များ၊ မှတ်စုများ၊ ကဏ္ဍဆက်စပ်မှုများ၊ အသံနမူနာများနှင့် ဓာတ်ပုံများ ပေါင်းစည်းသွားမည်။

journal.window.entities.trust.merge.preview.also.joins.same.name = ယင်းတို့၏ မှတ်စုများ၊ ကဏ္ဍဆက်စပ်မှုများ၊ အသံနမူနာများနှင့် ဓာတ်ပုံများ ပေါင်းစည်းသွားမည်။

journal.window.entities.trust.merge.preview.photo.conflict.same.name = နှစ်ခုလုံးတွင် ပရိုဖိုင်ပုံ ရွေးထားသဖြင့် ဖွင့်ထားသည့်အရာ၏ ပုံကို ဆက်ထားမည်။

journal.window.entities.trust.merge.preview.photo.conflict.same.name.picked = နှစ်ခုလုံးတွင် ပရိုဖိုင်ပုံ ရွေးထားသဖြင့် ရွေးထားသည့်အရာ၏ ပုံကို ဆက်ထားမည်။

journal.window.entities.trust.merge.swap.same.name = ယင်းအစား ဤအရာ၏ အသေးစိတ်များကို ဆက်ထား

journal.window.entities.trust.merge.swap.same.name.picked = ယင်းအစား ရွေးထားသည့်အရာ၏ အသေးစိတ်များကို ဆက်ထား

journal.window.facets.activities.unnamed.voices = { $count_quantity ->
   *[other] အမည်မတပ်ရသေးသည့် အသံ { $count } ခု
}

journal.window.map.search.unmatched = သင့်ဂျာနယ်သည် ထိုရှာဖွေမှုရလဒ်ကို မြေပုံပေါ်ရှိ နေရာတစ်ခုနှင့် ကိုက်ညီအောင် ရှာမရပါ။ တစ်နေ့တာလုံးကို ပြထားသည်။

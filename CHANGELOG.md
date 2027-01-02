# Changelog

All notable changes to solstone will be documented in this file.

Format adapted from [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

### Changed

- your agent spends less time gathering photos and notes for a range of dates.
- your agent now spends less time finding recent transcripts and counting how often each person spoke.
- while you're setting up a new journal, "getting started" is now at the top of the today view. status goes above it only when something needs your attention.
- if your journal's computer can't run a model for thinking, "getting started" now says what thinking does. before, it only said to choose another way.

### Fixed

- when your agent asked for activities over several days, the agents view could leave out the dates. it now shows the date range for new requests.
- if the link to your encrypted backup was refused, the backup view only said to link it again. on a computer with an old copy of your journal, that could cut off backup for the one you use. it now says to stop an old copy instead of linking it.
- in the memories view, entries from a computer could show only three stray marks under the time. they now show what was open, such as the app and the window's title, or that the computer was in use.
- on windows, while speech recognition downloaded, the buttons and choices in setup kept turning grey, and a press could be missed. they now stay usable.
- on linux, when the solstone app restarted or updated, a journal page open in your browser turned into one that said only "forbidden". with the newest solstone app, the page now stays as it is. press something, and it tells you to open your journal from the app again. once you have, the page works again.
- on windows, "continue in the solstone app" could be cut off at the bottom of the journal window right after setup. it's now above the download details. local thinking is now listed there only if you chose it.

## [2.0.130] - 2027-01-02

### Added

- on the tiles view, you can now bring back a tile you dismissed from "tiles to try". choose undo right away, or open "dismissed" at the end of the list later.

### Changed

- the backup view used to say that a replaced recovery key stops working right away. but someone who already opened or copied your backup with it can still read what they copied. if they can also get to where it's stored, they can read the rest of it and every newer backup, and may be able to delete it all. to read what you can do, open "replace your recovery key" in the backup view. a new key can restore only after your next backup has finished, and the view now says that too.
- in Arabic, searching for شركة now finds الشركة and شركتنا too. you can also type ٣٤ to find 34.
- on an agent's page, when you change what the agent can see, a bar now stays in view. it says how many changes aren't saved yet, with buttons to save or undo them.
- on the tiles view, "tiles to try" now says a tile can read your journal but can't change it, so you know before you add one.
- the agents view now opens with its title and a line about what an agent can read.
- if your saved week covers the same seven days as a calendar week in your journal, they're now one page, with links to the week before and the week after. links you already have still work.
- in an activity, a line from a speaker your journal has numbered but can't name now starts with words like "Speaker 1 said:". the activities you already have now say this too.
- on tablets and other wider screens, small links on the today view and in your week, such as "open experiences" and "open in activities", are easier to tap.

### Fixed

- encrypted backups operated by sol pbc used to include the credential your journal uses to reach that backup storage, and replacing your recovery key left it unchanged. someone who had already opened your backup could use it to read newer backups or delete the backup even after you replaced your recovery key. new backups leave that credential out (journal exports still keep it), your journal replaces an older credential on its own at the next backup, and replacing your recovery key now switches to a new credential automatically. after the credential is replaced, someone who already opened your backup may still get to where it's stored for up to three more days, or longer if they can sign in to the services portal as you. if someone may have opened your backup, open "replace your recovery key" in the backup view and follow the steps there, even if you've replaced your key before.
- if you saved thousands of likes from Bluesky, moving them to trash could take a long time. moving them, recovering them and erasing them from trash are now faster.
- if you hadn't chosen where the thinking happens, an older recording could stay without a transcript after an update. your journal now tries again when speech recognition is ready.
- if you tried to delete something in the memories view while your journal was busy, the view didn't say why it couldn't. it now says your journal is busy with another job.
- when a view in your journal took a long time to load, you could wait an hour for a new transcript. your journal can now start transcribing while the view loads.
- on windows, quitting could close the window while your journal kept running. if the journal app can't confirm that your journal stopped, the window now stays open and shows what went wrong.
- if you changed your storage credentials while replacing your recovery key, you could get stuck. you can now finish replacing the key and restore backups made during the change. if you've moved to other storage since, you can finish there too, and your journal asks before it gives up the earlier backup. the backup view tells you what that means before you choose.
- a folder could still count a photo as waiting after your journal left it out because no face matched. if you later choose to keep it, your journal asks for it again.
- in a facet, clicking a day in someone's "notes over time" did nothing. now you can click a day twice to see that day's notes, or click two days to see the notes from those days and the days between.
- in backup setup, the button that confirms your recovery key said "turn on backup" even before you'd chosen where backups go, when all it did was confirm the key. it now says "confirm key" until you've chosen.
- in the sources view, the list of what a device can add used to say computer sound on a mac or on linux comes with "screen". it now says computer sound is part of "audio".
- some small text in the memories, activities, items, tiles and year views now has more contrast, so it's easier to read. on the network view, the two choices for how your devices reach your journal now line up.
- today's summary sometimes started by talking about you by name, as if you were someone else. when your journal notices that, it now writes the summary again. if the second try does the same, neither is used, and today's summary stays as it was.
- searching for a place could fill a day's results with single location readings, minutes apart. each place now shows once a day with its other times beside it, and each time opens the map at that stop or reading when it can.
- in search, a day's summary was listed again for each time it was rewritten. it now shows once, as the version that best matches your search.
- on the activities view, the calendar counted events on days that haven't come yet. now the counts stop at today.
- in memories, "same time all week" counted an entry again in every hour it ran into. now it counts once, in the hour it starts, like the hours view does.
- in memories, the count on a group of photos could push the time past the edge of the picture. now the count has its own corner.
- on the more view, cards moved down as their counts loaded. now each count has its space from the start.
- uninstalling the journal program used to leave behind the speech and text recognition files it had downloaded outside your journal, often about 1 GB. they now go too when you uninstall it from windows settings. on [mac](https://github.com/solpbc/solstone-journal/blob/main/INSTALL.md#uninstall-on-mac) or [linux](https://github.com/solpbc/solstone-journal/blob/main/INSTALL.md#uninstall-on-linux), follow the uninstall steps before removing it, and they go too. your journal itself stays.

## [2.0.129] - 2027-01-01

### Added

- in the sources view, you can now select saved likes from a Bluesky account across days and move them to trash together. your likes on Bluesky stay as they are.
- transcription now works in Arabic on your journal's computer, on linux, windows, and macs with apple silicon. choose it as the spoken language in settings. when your first Arabic recording arrives, your journal downloads about 510 MB of speech files on a mac, or 1.0 GB on linux and windows. Arabic uses the same files as Korean, Vietnamese, English and eight other European languages, so your journal downloads them once for all of them. if you turned off automatic downloads, install Arabic under speech packs in settings. if your audio goes to confidential processing, nothing is downloaded, and recordings set to Arabic wait in your journal and aren't sent. settings says how to transcribe them on your journal's computer instead.
- in the terminal, `solstone journal experiences update` now takes `--expected-revision`, so it won't write over a change made since you last looked.

### Changed

- on linux, windows, and macs with apple silicon, your journal now transcribes English, German, Greek, Spanish, French, Italian, Dutch, Polish and Portuguese with a new speech model, Cohere Transcribe 2 Nano. in our tests it got fewer words wrong in every one of those languages than Parakeet, the model your journal used before. your journal downloads the new model once, about 510 MB on a mac, or 1.0 GB on linux and windows. until it's ready, Parakeet keeps transcribing if your journal already has it. if you turned off automatic downloads, Parakeet carries on until you install your language under speech packs in settings. if you remove one of these languages there, Parakeet transcribes it instead. nothing changes for audio that goes to confidential processing.
- the new model can't transcribe some languages that Parakeet can, such as Swedish and Czech. so your journal first looks for them in its recent transcripts, on your journal's computer. if it finds one in at least two recordings, it stays on Parakeet, which transcribes that language and the ones above. settings then says why, and you can choose another language there. if you speak a language only Parakeet covers and your journal didn't find it, choose it as the spoken language in settings.
- the spoken language in settings can now be any of the 25 European languages your journal transcribes. before, the list had six of them. if your computer is also set to a language that only Parakeet covers, a new journal starts with that one.
- weeks in your journal now start on the day your country uses. if your journal can't tell which country to use, weeks start on monday. you can change the country in settings. links to saved weeks still open the same dates.
- in search, a result about a person, project or other entity now puts the name on its own line, with what your journal says about them below it. a result for a name your journal found on one day now links to that person or thing too, if only one in your journal has that name.
- on the entities view, the number on each card now says what it counts, such as "7 notes".
- on the today view, the "updated at" line under your summary now shows only the time if the summary was updated today.
- new photo activities now say what's in the photo, such as "photographed a bowl of oranges". activities you already have keep their words.
- when you set up a new journal, the suggested marks skip a short list of words that can be awkward to say aloud. your existing journal mark stays the same.
- in the entities view, you can now delete more than 200 entities at once.
- when you choose who or what to merge with, each choice now says what it is, such as a person or a place.
- on macs with apple silicon, Korean and Vietnamese transcription now uses the same speech files as English and the other languages above, one download of about 510 MB. if you have the old files, your journal deletes them after this update and downloads the new ones. recordings in those languages wait until the new files are ready. if you turned off automatic downloads, install the language again under speech packs in settings.
- on linux and windows, the software that transcribes Korean and Vietnamese now uses less memory, and runs the new model for English and the other languages above too. if you already have Korean or Vietnamese, your journal downloads only a small update and keeps the speech files you have. recordings in those languages wait until the update is ready. if you turned off automatic downloads, install the language again under speech packs in settings.
- when recordings come in close together in a language that uses a speech pack, such as Korean or Vietnamese, your journal now starts transcribing the next one sooner. on computers with 8 GB of memory or less, this happens only on a mac, for Arabic, Korean, Vietnamese, English and eight other European languages.

### Fixed

- when a share included an activity that had no device name, it left out the start and end times of the activity's recordings, though the share sheet listed them. now they're included, in shares you've already made too. what the recordings say still stays in your journal.
- in the solstone apps, files dropped onto a locked journal could still go to imports. they're now ignored while dashboard lock covers the view.
- in the solstone apps, dropping files onto any journal view outside imports used to add or refuse them with no message. you now see when your files are waiting, sending, in your journal or waiting for review, and when one is refused.
- on the tiles view in the solstone apps, "add a tile" no longer says you can drop a .tile file, and dropping one while it's open now asks you to choose the file, instead of sending it to imports.
- on windows, an interrupted journal update could leave a large file on your computer. when you open the journal app or start another update, it now tries to remove the leftover file.
- in memories and search, Arabic transcript lines now read from right to left, so English names and numbers stay in place.
- when the status view takes a while to load, you'll see one warning. a slow reply no longer makes it look like your journal couldn't read the last integrity check.
- when you open a device from about in settings and go back, you return to that device in the list.
- with larger text, the time a device last added something now wraps inside its card in the network and sources views.
- in settings, the links to edit a facet's description and review its clues are easier to tap.
- on the memories view, switching between the transcript and audio tabs used to send you back to the start of a recording. now the recording pauses and keeps your place.
- on a phone, when you went back to the list on the memories view, the memory you just closed could slide out of view as previews loaded. now it stays in view until you scroll.
- when you open a place from search, the map now highlights the matching stop or readings when it can. if it can't tell which one you meant, it shows the day and tells you why. location results also leave out the repeated date unless it helps explain the match.
- in the stats view, when you pick a day below a bar chart, the chart now outlines that day's bar.
- when a saved week shows your agent a day with a memory, your journal no longer tells your agent the page is empty.
- an activity made from one photo or screenshot didn't show it. now it's at the top, and you can tap it to see it larger.
- on a phone, the entities view squeezed the names your journal found into narrow columns. now each has its description below it. in a facet's own list, "select" now sits beside the search box.
- after your first import, the today view could still lead with a paired device that hadn't added anything yet, and not mention the import. now it says "what you imported is in your journal", and "getting started" links to the import.
- a link to your devices could open the network view with the heading cut off at the top. now it doesn't.
- if you brought in a very long history from Bluesky, such as tens of thousands of likes, views could be slow to open or say "couldn't load this section". now they open faster.
- in history you brought in, such as old chats or notes, a person or tool could matter day after day and still never be saved to your entities. on days that also had your own recordings, names from that history often didn't count. now your journal saves the ones that matter. it stops adding a company or project that only came up in passing, and ones already saved stay. after this update your journal goes back through that history once, so you may see new names in the entities view.
- in the memories view, if a day had items from more than one of your Bluesky accounts, the sources list showed them all as one "Bluesky". now each account has its own line.
- on linux and windows, some recordings could end up without a transcript. your journal now keeps the words it recognized.
- on windows, if a status check takes too long after setup, the journal window now keeps trying on its own. you can also see when it's waiting for your browser to open your journal.
- if you discard an export after the app paused or couldn't save it, your journal now asks the app to remove its unfinished copy too. a copy you've already saved stays where you put it.
- when you merged one facet into another, experiences you'd shared from it stopped being shared. now they stay shared, and what you left out stays out. shares that ended in an earlier merge don't come back, so share those again.
- if you recovered an experience you'd shared, or part of one, while your journal couldn't read your shares, what came back could go to the other person before you'd looked at it. now it waits for your review.
- an older like or repost could show an account code in an experience, and send it when you shared one. now it doesn't.
- when your journal joined two activities into one, an experience that held one of them could lose it. now it holds the joined one, unless you'd taken part of it out. if the joined one is new to an experience you've shared, it waits for your review.
- if you'd hidden someone, your journal could still use their name when it wrote your daily summary, matched photos, found experiences or suggested facts about people. now it leaves them out of the people it tells the model about. what's already written, by you or your journal, can still have the name.
- the words around a glow could include a nickname of someone you'd hidden. now they don't.
- an agent that can read your summaries could be given a name someone no longer goes by. now the people listed on an activity have the name they go by today, and an agent can find the activity by either one. people you've hidden are left out of who took part and who was connected to whom.
- an agent could find an activity by the name of someone you'd hidden. now an agent's search leaves them out of the list of people who took part and skips their saved relationships. their name can still appear in what's written about it, such as the title or story.
- when you shared an experience with one person and then switched to someone else, the share could be refused over something you'd left out that the experience no longer has. now it goes, and what you left out stays out.
- after you hid an experience you'd shared, you could still choose to change or share it. now you can only stop sharing it.
- an experience that ran over several days was missing from the third day on. it now shows on each day it has an activity.
- when you started a new experience, an activity you'd picked from another facet could be left out. now everything you pick is in it.
- if an activity had no device name, taking it out of an experience said it had worked but left it in, and adding it could put it in twice. both now work.
- if your journal's answer got lost while you were saving an edit to an activity, the edit could open again as if it hadn't been saved. now it doesn't.
- an activity you'd added, unhidden or reworded could stay without its photos. now each of those changes makes your journal match photos again.
- an activity with no device name, from an experience you'd hidden or edited, could be put in a new one. now it isn't.
- a call with a friend who has your first name could be written up as time alone. now a friend your journal knows is counted.
- when your journal looked for experiences, someone whose name was only on your screen could be counted as being with you. now that alone doesn't count.
- after you renamed someone, your journal could still use the old name. connections and the people on your activities now show the new name, and so do new daily summaries.
- if you'd renamed someone more than once, connections from day entries, documents and messages could go missing. they come back the next time your journal refreshes them.
- a possible name in a transcript went away when you renamed the person. now it stays, under their new name, as long as the words in the transcript are still close to one of their names.
- if hiding several people at once stopped partway, undoing it could put someone back in a facet you'd taken them out of. now it doesn't. a facet merge that stopped partway also no longer keeps you from hiding anyone.
- if your journal couldn't read the voices you'd said aren't yours, the next change could lose them. now it stops first and keeps them.
- when you make a facet with the name of one you deleted, your journal now sorts that name's recordings into it, however you made it. before, only settings did.
- when you changed how someone is described in a facet, added them to it or took them out, search could keep the old version. it now changes in about a minute.
- in settings, adding a facet could say it failed when it had worked. now it doesn't, and a facet can't be saved with a blank title.
- when your journal looked at a recording again, someone it had got wrong the first time could stay on that day's list. now they go, unless another recording found them too or you wrote something about them.
- in older history, a name read as a person on some days and a project or tool on others could be saved as the wrong kind. now it's saved as what it was on the most days, and ones already saved stay as they are.
- in mail you bring in, one person writing from the same address under two names could be added twice. their mail now goes to the person you already have.
- if you brought in transactions from Lunch Money, a payment to yourself could keep your journal from noting anyone else you paid around then. it now notes them.
- when the only thing left on a day was waiting for you, your journal kept thinking about that day over and over. now it waits, and the status view says which step is waiting and why.
- when you asked your journal to think about a day, the rest of that day could end up behind other work. your request now lasts until the day's activities are done.
- if your journal couldn't read one transcript, search kept reading everything again. now it does that once.
- in the terminal, `solstone journal share` could put everyone's messages in a group chat under one person's name. now each message goes under whoever wrote it.
- checking a large import or looking up your journal's first day could delay status updates and keep you waiting when you tried to stop the journal. both checks now run in the background.
- on a large journal, a daily summary that needed another try could wait over an hour for the next check. your journal now looks again sooner when a retry is due.
- your journal wouldn't start if it couldn't open one day's folder, for example after that folder's permissions changed. now it starts anyway.
- if your journal couldn't find a day's recordings, for example because their drive wasn't connected, that day's activities could drop out of search and lose their connections to people, and they didn't come back even after the recordings were back. now they stay, and any already missing come back the next time that day's activities change.
- when your AI provider's usage limit was reached, the status view said the provider was unreachable. it now says the limit was reached.
- in the solstone app, the words around a glow could still include a name you'd hidden, as part of a phrase such as "Bob's birthday". now your journal leaves those out too. while it can't read what you've hidden, it sends no words.
- in the suggestions view, if your journal stopped while it was making a facet from a suggestion, trying again said the facet already existed. trying again now finishes it.
- suggestions from agents now show each entity's type in your language.
- after you edited an entity or changed its photo, the list could still show the old name or photo. it now changes right away.
- in a facet, if someone had more than 50 notes, choosing an older day said there were none. you now see that day's notes.
- in the entities view, notes about someone could be missing after you hid and unhid that person. they're now there right away.
- if you hid a note while you were changing it, your unsaved words were nowhere to be seen, but you were still asked about them when you left. you now see them and can discard them.
- if your journal was slow to respond while you were changing several entities at once, the entities view could show the same notice twice, or not say that some changes weren't saved. now it tells you once, and tells you if a change wasn't saved.
- when your journal replaced a note with a newer one, the note kept its old time. it now has the new time.
- you could merge a place into a person by hand. now your journal stops that and tells you why.
- when you brought in another journal's export, notes about someone could be added to a different person with almost the same name. those notes are now left out, and your journal asks in the suggestions view whether it's the same person. once you've answered, bring the export in again: if you said it's the same person, the notes go to the one already in your journal. if not, that person is added separately, with their notes. notes an earlier import already added to the wrong person stay where they are.
- when you brought in another journal's export, a person could be joined to a company, project or tool of the same name, or to someone you'd said was a different person. your journal now keeps them apart.
- in the suggestions view, you could be asked who spoke with no answer you could choose. those questions are now set aside under "automatic review", and each says why.
- after you moved someone to the trash, suggestions about them could stay for up to a day. they now go right away, and come back if you recover the person.
- after you merged two people, your journal could ask again who a name means, and an experience you'd shared could show fewer people until you reviewed it. now it keeps your answer, and the share keeps everyone in it.
- if you'd said a name means a place, that answer could be replaced when a person with that name came up. it now stays.
- after you said two entities are different, your journal could still suggest merging them somewhere else, such as in the suggestions view or from faces in a meeting. now your answer counts there too. your journal can still ask again about two voices if it keeps finding them alike.
- someone you'd hidden could still show in search and in their facet if you'd renamed their folder by hand, and someone else could be hidden with them. now the person you hid stays hidden, and only them.
- if you restored an earlier version of your own entity, your journal could forget it was you. now it doesn't, and your own entity is always a person.
- names in scripts such as Greek or Japanese could be mismatched when your journal matched faces from your meetings, so a photo could be hidden or a match missed. they're now matched properly.
- an entity with no type, or saved as an organization by an older version, could show as one thing in one view and something else in another. now the year view, your whole journal's entity list and merge suggestions agree.
- if you switched between Hindi and Telugu with automatic downloads on, the first recording could be left waiting. your journal now transcribes it right away.
- a recording in a language with its own speech files, such as Korean or Hindi, could be left without its words if your journal restarted while working on it. your journal now tries it again.
- when an agent looked for a place by name and left out its accents or tone marks, your journal could miss it. now "pho thin" finds "Phở Thìn".
- on the thinking view, Google, OpenAI or Anthropic could say "saved" when the key was only set as an environment variable on your journal's computer, which your journal doesn't use. now it shows only the keys you've saved.

## [2.0.128] - 2026-12-31

### Changed

- on the agents view, activity now has "show older" at the end of the list, so you can go past the newest 100 requests.
- on the agents view, a request for only your own words now says "what you said". two of the reasons a request couldn't finish are now in plainer words.
- when you delete something, the confirmation now says how many days the trash is set to keep it.
- on the today view, "getting started" now puts the most useful step first: turning on thinking, then adding your phone, then photos and email. connecting an agent joins the list once your journal has something to read, and the terminal command for it is on the agents view.
- on the today view, the line quoted under "your week" now says which day it's from.
- the daily briefing is now called the daily summary across your journal, including on the today view, in search, and in "your week", where links to a day's summary now say "open the daily summary".
- on the today view, yesterday's daily summary now sits above your experiences. for new daily summaries, your journal now asks the model for a plain summary of what happened during the day, without a separate "needs attention" section or numbered speaker labels. summaries your journal already saved stay on disk, and search no longer shows their retired sections.
- on the today view and the week view, your experiences now lead "your week". days without an experience still show a line from their daily summary when there is one, and days with an experience no longer show a daily summary line alongside it. when a week finishes with experiences and no daily summary lines, your journal still sends the "your week is ready" notification.
- in search, notes your journal keeps about a person or thing now show under their day, with a link to who or what they're about. your journal gets older notes ready soon after you update.
- you can now search for the label on a person or thing.

### Fixed

- in 2.0.126, your journal stopped bringing in new Outlook mail and wrongly said to check for free space, and you couldn't sign in with Microsoft. both work again. if you'd already signed in, your Outlook mail starts coming in by itself soon after you update, including what arrived in the meantime, with no need to sign in again.
- an agent you hadn't given your body data could be told your body data had a match, when it matched only part of a search that your other entries matched in full. now it isn't.
- when two facets had the same id, for example if you'd copied a facet's folder by hand, an agent that can read your whole journal could be given links that didn't open. now no agent sees either facet until one of them has its own id.
- on the status view, the line at the top now tells you about a device problem even while a model downloads. a quiet device no longer hides a failed backup or a problem with search. the details below no longer give a second answer about your devices.
- in lists, photo titles and text from your screen could show `&amp;` in place of an ampersand. a long first line from your screen could also appear twice.
- sources, notifications and the map now show dates in your journal's time zone, even when your browser is on a different day.
- in settings, a speech language you haven't installed could say setup failed. if you use confidential processing, settings now says so and still shows any download in progress.
- when you clear logs in settings, the preview and the cleanup now use your journal's time zone, just as the nightly cleanup does.
- if your journal refuses to list originals for removal and gives a reason, settings now shows you why.
- settings now counts the disk space you can use, just as the status view does. on linux and mac, your disk warning may appear a little sooner.
- when your journal was busy finding faces, a camera photo in a glow could be left without a description. your journal now tries again later.
- `solstone journal grab` now lists screenshots and can save a screenshot as frame 1.
- your journal now turns sideways photos and screenshots the right way up before describing them when the file says which way is up.
- when two devices were active at once, a link to an activity could lead nowhere or open the wrong memory. the link now uses the device the activity names.
- when an activity left out the device name, photos and summaries could be missing from an experience. they now appear when just one device matches.
- if you removed a speech language while it was in use, its files could stay on disk. your journal now checks for those files when it starts and frees the space when it can.
- on linux, old versions of the software that runs local models could pile up after updates. once the current version is ready, your journal now keeps it and the newest other version, and clears out older ones.
- on a mac, your journal now checks for room before downloading the speech model. if the disk fills up, it tells you what went wrong.
- when you import Apple Health data from the terminal, your journal now checks for room first.
- when you export your journal from the terminal, you now get a warning if the copy may not fit on the disk you chose. the export still runs.
- after you rename a device, `solstone journal doctor` now shows the same name as your journal.
- on some IPv6 networks, signing in could fail. you can now sign in on those networks.
- a proxy could keep your journal from reaching a model on the same computer. your journal now connects to it directly.
- on windows, checking for an update could get stuck on "checking". you can now try again if the server stops responding.
- a short pause could interrupt a long Plaud recording download. the download now continues after the pause.
- when Oura is busy or can't answer, your journal tries again on the next sync. before, your journal could ask you to reconnect instead.
- if your journal couldn't open the key store on your computer, signing in to Plaud again could set your saved sign-in aside. your journal now keeps it in place and asks you to try again.
- a password typed on the line under a "Password:" prompt in your terminal could show when you opened a terminal entry in memories, and in text a model read. now it's hidden in both.
- if you hid or left out the first or last activity in an experience you shared, the people you shared it with could still see when that activity started or ended. now a share's times leave out anything you hid or left out. a moment you share still shows its own time, even if you hid or left out the activity it's about. experiences you've already shared are corrected soon after this update. if a share says "sign in again", the correction waits until you do. a copy someone already has can stay with them.
- if you didn't give an agent your cycle and pregnancy details, it could still tell from a search whether a word was in them, and on which day, and it could miss days it was allowed to find. now a search for a word that's only in those details answers as if the word weren't there. it finds the days it missed once your journal has written them again, which it does after this update.
- if your journal couldn't read which body days you'd hidden, an agent you'd let see body data could still open them through a result it already had. it could also find or open a day you'd just hidden, until search caught up. now it can do neither, except for a night that ran past midnight: an agent with your cycle and pregnancy details can still find and open it until your journal writes the next day again.
- an agent that can read your summaries could be told the times of an activity you'd hidden or hadn't given it, through an experience that activity was part of, and its people and photos if you'd let it see those. now the people and photos come only from activities it may see, and the start and end from those and the experience's moments. the experience's title, summary, places and moments, with their times, can still show an activity you hid or didn't give it.
- after you deleted something an activity came from, such as a recording, an agent that can read your summaries could still be told the old title of an experience that activity was part of, until your journal wrote the experience again. the same went for its places and people, if you'd let the agent see those. now it isn't told any of them, except a title or places you wrote yourself. a search for a word from the old title or places can still find the experience until your journal writes it again.
- after you merge two people, a saved voice now shows the name you kept.
- in summaries of Granola meetings, your journal now recognizes "me" as you. it used to mistake Granola for a speaker.
- the activities view now counts unnamed voices separately from the people it names.
- in the terminal, use the voice code from `speakers presence` with `--lines-digest` when you name or dismiss a voice. this keeps a new scan from putting a name on the wrong voice.
- when you correct who spoke on the speakers view, your journal now updates the activity summary too. it waits a moment so you can correct several lines together.
- when you exported your journal, the file could include face samples kept beside your glows and some of your recordings. exports now leave those out. backups still keep them, and what your journal learned to recognize people by still goes with an export.
- the labels your journal writes for entities could draw on a name you'd hidden or taken out of a facet. they no longer do.
- a new story, or a note about someone, could link to a person you'd hidden or deleted. it no longer does.
- if you moved a day folder or the whole chronicle folder and left a symbolic link, the backup view and terminal now name the folder. backup still skips the contents of a linked day and stops if the whole chronicle folder is a link.
- when you set a backup destination in the terminal with backup still off and the check couldn't run, you saw only the error. the terminal now tells you whether your journal saved the destination.
- if you used a symbolic link to your journal folder, `solstone journal service install` could refuse it. you can now install and start the service through that link.
- your journal could still add names and notes to a muted facet during daily thinking. it now skips that facet and catches up on missed days when you unmute it.
- in the year view, the day it opened on now stays on screen when you make the window narrower.
- the command line could say your Home Assistant connection failed even after it was saved. it now shows the saved connection and any error from the first check.
- you can now bring in a file through a link to its folder.
- when you brought in Daylio or Day One entries, your journal couldn't read some older time zone names. it now recognizes those names.
- paragraphs in a Gemini answer could run together. your journal now keeps the paragraph breaks.
- long paragraphs in web pages, books and email files could break into short lines when you brought them in. your journal now keeps the paragraphs together.
- when you brought in a full journal archive, places you'd hidden, and names you'd hidden in a facet, could show up again. they now stay hidden, and your place names come with them.
- when you brought in an M4A file with two voices on separate audio tracks, one voice could be missing. your journal now keeps both tracks together, even when one starts later.
- on the agents view, an activity an agent read showed as a long id, with a link that didn't open it. it now names the facet, and for requests from now on it links to the activity.
- on the memories view, the preview for an hour could come from a recording with no speech in it when another source had something to show. it now uses the other source.
- on the memories view, a stretch with no recordings now says "nothing" before its times, or "nothing from this source" when you're looking at one source. it showed only the times.
- on the memories view, the time at the top of the list and the number you've selected now stay on one line.
- on the thinking view, the list of days thinking hasn't caught up with could include days with nothing left to do. it now leaves them out.
- on the status view, the card that says your journal is caught up no longer has the colored edge that means something is waiting.
- if your journal holds years of memories, the status view opens faster and `solstone call health summary` answers sooner. both show which checks are still running.
- in languages other than English, the getting-started steps on the today view could put words in English order, the speakers view showed audio source labels in English with English commas, and the map view joined place names with English commas. they now follow your journal's language.
- when you hide an activity, what was quoted from it now leaves "your week" too, and search and connected agents no longer find it there. that includes activities you hid before this update. unhide an activity and its quotes come back.
- when you hide a person or project, they no longer show up in anyone else's connections, or on the connections card in the today view. before, their name and how often they came up could still be there. mentions in other entries stay as they were. unhide them and their connections come back, some of them once search catches up.
- in connections, when you hid someone you'd saved, like Sam Rivera, entries with their full name could count toward a Sam you hadn't hidden. now they don't, in any facet the person you hid is in. connections already counted that way are corrected within about a day of updating.
- people whose names your journal spelled the same in plain letters, such as 山本 and 杉本, could be saved as one person, with each other's notes and days. they now stay separate. when your journal finds a name that could be someone you already have, like Jose and José, it asks you. people already combined aren't separated.
- hiding someone no longer hides other people whose names only look alike without their marks, such as Hùng and Hưng, or are spelled the same by your journal in plain letters, such as 山本 and 杉本. people like these come back to your lists, and to search within a day of the update. a name that could be either person's, like Hung, stays hidden until you add someone with that name. if your journal wrote someone you hid with other marks or characters, that spelling can show now, so hide it too.
- the entity review could add a second copy of someone you'd already saved when their name came up with a curly apostrophe, or with a space in a Korean name. it now finds the person you saved.
- adding a person or thing to a facet could attach someone else whose name is spelled almost the same, like Trần Thủy when you added Trần Thúy, or a person when you added a tool of the same name. your journal now adds a new one.
- when a person and a tool, project or company had the same name, notes, connections and last-mentioned days could go to the wrong one or to neither. your journal now tells them apart by type, unless both come up in one facet on the same day.
- putting someone or something back in a facet no longer changes whether it's saved as a person, tool, project, company or place.
- an activity an earlier version wrote about a Strava workout could go into a new experience without you adding it. now it stays out.
- when you delete a person or project, search and connected agents now stop finding their saved notes right away. before, those could still turn up for about half a minute. recover one and its notes are found again.
- after you merged two people, search could keep showing notes under the name you merged away for up to a day, and miss them under the one you kept. now those leave search right away, and the notes are found under the one you kept in about a minute.
- a person's saved notes could drop out of search for up to a day after you added that person to a facet, or after overnight processing. now they're back in about a minute.
- search could fail with an error because of one matching entry. now it shows your results.
- an agent you let read social media couldn't open the screenshots in your Bluesky posts. now it can.
- a folder with a name like `*drafts*` could show without its asterisks in memories. now its name shows as you wrote it.
- mail could land on the wrong day if the computer your journal runs on was set to a different time zone than yours. it now goes by the home time zone in settings. mail already in your journal stays where it is.
- on windows, camera pictures in a glow could be left without a description, and your journal couldn't recognize people in photos you import. now it describes those pictures, and recognizes people it knows in new photos. it also tries once more with any glow pictures it had given up on.
- photos with no location or time zone saved could land on the wrong day when none of the photos they came with had a location. they now go by the home time zone in settings. photos already in your journal stay where they are.
- if your own name has a hyphen, an apostrophe or certain marks, like Jean-Luc, O'Brien, प्रिया or น้ำฝน, an experience write-up could still guess your gender from it. new write-ups ask the model to follow the pronouns you chose.
- if your Claude account reaches its spending limit or runs out of credit, your journal now says the usage limit was reached. before, it said it couldn't read Claude's answer.
- if the connection to ChatGPT or your own endpoint drops partway through an answer, your journal now says the answer couldn't be read, not that it couldn't connect.
- saving your own endpoint again with its address typed a little differently, such as `Example.com` for `example.com`, no longer clears its key.
- on the thinking view, opening a run, or its day, just as the run finished could leave it missing until you looked again. that's fixed. some runs also didn't say which provider answered. new runs now name it.
- `solstone call thinking local status`, `keys show` and four more commands now stop and tell you when you type something they don't take, instead of ignoring it.
- on the thinking view, local thinking that's on and waiting to be confirmed now says "not ready" instead of "off", and when your journal can't check the GPU, the view no longer points you to the minimum requirements.
- on linux, `solstone journal think --dry-run` could wake the built-in model just to show you what would run. the model now stays asleep.
- when your journal looked at a recording again and found nobody in it, the names from the first time could stay and still come up in search. now the recording drops them the next time your journal looks at it.
- in a glow where you spoke Japanese, Chinese, Thai or another language written without spaces, your journal left out the quotes it picks from what you said. it now keeps them.
- when you said who a name meant and later renamed, merged, hid or deleted that person, your journal could fail to list who was in new activities with that name. it now follows the person to their new name, and leaves the name unlinked if they're gone.
- when you brought something into one facet, places in it could be added to another. they now stay in the facet you chose.
- if your journal couldn't save an activity the first time, that activity could go missing. it now tries again. an activity saved just before your journal stopped now gets its story too.
- a deleted moment, or one with only a location in it, could hold back the day's activities for up to two hours. it no longer does.
- when you were in another time zone, a photo or screenshot could be linked to the wrong activity. your journal now uses the time where you were. links it already made stay as they are.
- an experience could stay without a write-up when the model's first answer came back incomplete, and it could name someone who was only on an unrelated screen. your journal now asks again for what's missing, and leaves that person out.
- an activity's title and description could run into your journal's notes about what was on screen. they now stop before them.
- with a screen reader, the calendar gave only a number for each day and didn't say which one was selected. it now says the full date and which day is selected, and tells you the new date when you move to another day.
- with TalkBack on android, opening the calendar read the whole month aloud. it now reads the selected day.
- picking a month or a year in the calendar closed it. it now stays open on what you picked.
- on the memories view, with TalkBack on android, opening the list to choose a speaker read every name in it aloud. it no longer does: you hear each name as you move to it.
- on the memories view, the list to choose a speaker could say there were no people in your journal yet while it was still loading them. it now waits until the names have loaded.
- on the memories view, with the list to choose a speaker open, pressing escape could also close the recording you were looking at. now it closes only the list.
- in the terminal, `solstone call journal read briefing` looked for an older file name and checked today even when today had no summary yet. it now opens the daily summary file, and when you leave out `-d`, it opens the latest daily summary.
- in search, the marked words in a result could be ones your search didn't look for, and a word with an accent often wasn't marked. now the words your search matched are marked.
- in search, you now see a person at the top of the results when you type a Vietnamese name without its marks, or a Japanese or Korean name with a polite ending like さん or 님. a Japanese name with an ending like さん also finds entries that have only the name. an agent can now look someone up by name the same way.
- in search, choosing "writing only" or "reactions" could hide days that had more to show. those days now stay, and "more from this day" keeps your choice.
- in search, an experience now has a link that opens it.
- in search, a company's type now reads "organization", as it does elsewhere in your journal.
- a description of a person or thing could be cut off in search when its last paragraph started with bold words. now you see all of it.
- in search, after a blank line, the rest of an activity's description or details could run into its story, and a line in the story that began with "Topics:" could be missing. now each part is in its place.
- search left out a paragraph right before an empty table. now it finds it.
- after a facet was merged or renamed more than once, some of what you recorded in it could end up in no facet. your journal now puts it in the facet it belongs to, soon after you update.
- if your journal stopped while it was updating connections, guests from your calendar might not get linked to the right people. your journal now links them the next time it updates connections.
- a damaged date in a calendar event could stop search from updating. it no longer does.
- if the search index was gone and your journal was very large, your journal could go minutes without reporting its status, and couldn't stop cleanly, while it looked for everything to put back in search. now it keeps reporting its status, and stops when asked.
- on the memories view, one damaged part of an entry, such as its summary or topics, could hide the others. now you see the others, and the view names the file it couldn't read.
- in a recording of only your computer's sound, an agent now reads a line with no speaker as "someone else", so it isn't taken for you.
- when an agent reads a WhatsApp chat you brought in, it's now told the chat is from WhatsApp.
- when you asked an agent about a person, it could bring in a city's activities if the city also went by that name. now, when an agent asks about a person, the city is left out.
- the most recent day an agent gives for someone no longer comes from an activity where they were only on a screen or only spoken of.
- when an agent asked how many memories match, the ones shared with you weren't counted properly. now they're all in the total. when it asks for short results, the shared ones are short too.
- when an agent asks for a week of body data, the agents view now lists only the body entries the agent was shown.

## [2.0.126] - 2026-12-30

### Added

- your journal now comes in Vietnamese. on a device set to Vietnamese, you'll see it in the journal app on windows and mac, and in the `solstone` command in a mac or linux terminal set to Vietnamese. your journal is in Vietnamese too when you open it from either of those, or from an updated solstone app on windows, linux, iphone, ipad or android.
- transcription now works in Vietnamese on your journal's computer, on linux, windows, and macs with apple silicon. choose it as the spoken language in settings. your journal downloads about 1.0 GB of speech files when your first Vietnamese recording arrives, unless your audio goes to confidential processing. in that case recordings set to Vietnamese wait in your journal and aren't sent, and settings says how to transcribe them on your journal's computer instead.
- your journal now comes in Marathi. on a device set to Marathi, you'll see it in the journal app on windows and mac, and in the `solstone` command in a mac or linux terminal set to Marathi. your journal is in Marathi too when you open it from either of those, or from an updated solstone app on windows, linux, iphone, ipad or android. turning Marathi speech into text isn't ready yet, so in a journal set to Marathi, new audio recordings wait in your journal until it is, whatever language is spoken in them. if you mostly speak another language, choose it as the spoken language in settings.

### Changed

- when your journal is set to Vietnamese, tone marks now come through more accurately in text from screens you share and in scanned PDFs. by default, your journal downloads the Vietnamese screen and PDF text files, about 2.3 MB, in the background. without them, text from screens and scanned PDFs can lose tone marks. when only a tone mark changes on a screen, your journal can still miss it.
- in the settings view, "telling facets apart" now shows how many more clues your journal uses beyond the names you see.
- the ChatGPT, Claude and Gemini import guides now ask you to upload your file just once.
- search now finds Vietnamese words you type without their marks. type `do mai` and you'll find Đỗ Mai. if you do type the marks and nothing matches, search looks again without them, because text read from a screen can lose some.
- on the sources view, loading your folders is faster on large journals.
- on the experiences view, loading experiences is faster on large journals.
- if your journal is in a language other than English, more of its numbers and dates now follow that language, even when your browser is set to another one.
- on the status view, checking whether recordings are still waiting to be processed is faster on large journals.
- in search, entries from the same moment, such as its audio, topics and summary, now show as one result. the best match leads, and the result says what else matched there. messages, posts, purchases, documents and lines from longer recordings still show on their own.
- in search, the summary from the today view is now labelled "summary" instead of "pulse".
- on the today view, connections now show the last-mentioned day that each one's own page shows, newest first. the link under them says "all entities", because that's the list it opens.
- on the today view, "what this summary covers", under the summary, now says when a day holds more activities than its summary was written from, for summaries written after this update: "written from 16 of today's 25 activities, the longest and the latest."
- on the today view, "suggestions to review" no longer shows a total.
- in "your week", each day's link to its briefing now says "open the briefing".
- when your journal doesn't know who was speaking, an activity now says "Someone said" once for everything said in a row, instead of "An unidentified speaker said" before every quote. its title keeps only the first two quotes of a longer run. speakers your journal has numbered still read as before, and so do activities it already saved.
- some questions about a name in suggestions had nothing to choose, because the name they suggested had been deleted, hidden or taken out of the facet the question was about. your journal now moves those to automatic review by itself, overnight. you can still bring one back.
- when your retention settings marked everything on the originals view, it now says so at the top, with a link to those settings.
- when a security notice about one of your devices is resolved or withdrawn, its heading now names the device.
- when you ask an agent about the places you visited over a whole year, your journal returns results faster.
- on linux, the speakers view loads faster when you have years of recordings.
- on linux, the storage summary in settings loads faster when you have years of recordings.

### Fixed

- when you add a CSV, TSV or HTML file from a solstone app and your journal doesn't recognize it as an export, it's no longer refused. it waits in your journal for your review, and you can choose to bring it in as a document.
- your journal used to treat names like Hùng and Hưng as the same person. now you can confirm whether the two spellings belong to one person.
- if the today view or yesterday's summary can't load, the error message now tells you which part your journal couldn't show.
- in the entities view, the count beside a long label now stays on one line.
- in the terminal, `solstone journal maintenance` could print the same error twice on one line when checking old logs or reading or updating the schedule. it now prints the error once.
- in memories, when you compare the same time all week, you can open each day as soon as it loads. if one day doesn't load, you can try just that day again.
- memories could ask you to retry previews while it was still loading the day. it now waits for the day to load.
- in your week, each activity in a day's list now has more room to tap on a tablet.
- in the entities view on a wide screen, choosing a label near the end of a long list could leave the matching names off screen. the labels now scroll separately, so you can see your choice and the matches together.
- on a phone, the bottom bar could hide the message after you copied an ID in the network view. the message now appears above the bar and tells you whether you copied the device ID or the journal ID.
- in transcription settings, the spoken language could get cut off on a phone. when it follows your journal's language, the name now comes first. "which languages" is easier to tap, too.
- in search, when a match in text from your screen has a time, "open in memories" now takes you to that time in the recording.
- in search, if you choose "only transactions" and enter dates without any words, your journal now checks only those dates when counting matches.
- on the items view, your journal now looks for words only on the days you choose. if the list fails to load, you can still change the dates. "clear filter" clears both the dates and the words.
- when a day was waiting to retry automatically, the today view could show "a journal day needs a hand." while the status view counted it as needing a hand and flagged it to try again under set-aside work, even as it said no action was needed yet, and the stats view listed it under days that need a hand. now the today view no longer flags a day waiting to retry on its own as needing a hand, the status and stats views count it as still catching up, and `solstone journal doctor` lists it as pending instead of stuck. days that do need your help, like when your provider turns down your key, you're signed out of ChatGPT, confidential processing isn't active, or a processing step keeps failing, still show up and explain what to check.
- in Burmese, dates and counts in Google Takeout photo review, dates and times like "3 days ago" in the journal app on windows, and many dates and counts across journal views could show Myanmar digits instead of the 0-9 digits used in the surrounding text. they now use 0-9 digits.
- in languages other than English, connection counts on the today view and attachment sizes in email setup always used English number grouping and decimal marks. in the terminal, the same was true for large counts in Apple Health import previews, limit numbers in calendar import summaries, and byte counts in truncated transcript notices. they now follow your language.
- in the terminal, `solstone journal config show` could report a different journal folder than `solstone journal path`. it could also quietly fall back to another folder or print a garbled path when your config file couldn't be read as UTF-8, your home folder wasn't available, or the selected path wasn't valid UTF-8. both commands now agree on which journal folder is active and stop with an error in those cases. if you see that error, save `~/.config/solstone/config.toml` as UTF-8 or remove it, or set `HOME` (if your home folder wasn't found) or `SOLSTONE_JOURNAL` to a UTF-8 path.
- in the terminal, `solstone journal experiences list` could exit cleanly with an empty or partial list when it couldn't read your facets folder or one facet's experiences. now it stops with an error and prints no list, in both plain and `--json` output, so a read failure isn't mistaken for having no experiences.
- a Plaud sign-in could still connect your journal after you cancelled it. your journal now checks that the sign-in is still open before saving the connection. if the sources view gets no answer when you cancel, it keeps checking how that sign-in ended.
- if your journal couldn't confirm that Garmin or Granola disconnected, a late reply to an earlier check could clear the warning. the warning now stays until you hear back about the disconnect or take another action.
- in the terminal, `solstone journal importer --json` printed plain text instead of JSON when importing a text file, skipping a file, or listing backends with `--backends`. it now prints JSON for each of those, and the help for `--auto` no longer lists an extra argument the importer ignores.
- if you have settings open in two windows, changing how many days to keep operational logs in one no longer turns log removal back on after you switched it off in the other. switching it off also leaves the days you chose alone.
- when you clear a name you're looking up in a facet's clues, matches for that name no longer come back after the box is empty.
- in the export view, the checksum button could still say "copied" when a new archive was ready. it now waits until you copy that archive's checksum.
- if your journal couldn't read your list of places, the map could show a place you'd hidden. now it tells you why it can't open and lets you try again.
- a place named "constructor" could keep the whole month from opening on the map. the month now opens, and when it has stops, the suggestion to pin the map mentions places.
- in the more view in French, "weight" found the body view but "poids" didn't. now both work.
- on mac and linux, setting up your journal could replace a link you'd named `solstone` or `journal` in the `.claude/skills` and `.agents/skills` folders inside it. so could updating it on linux, switching to another journal in the journal app on mac, or running `solstone skills install --project` in a project's folder. `solstone skills uninstall --project` could remove one. now they leave your link alone and still update or remove solstone's own links. in the terminal, setup, `solstone skills`, and `solstone journal doctor` also print the path of your link so you can move it aside if you want solstone's instead. if a link of yours is missing or was replaced by an earlier run, add it again.
- files that come in together from a folder you chose, when they're too long for the local model to read whole, are now read from their beginning and end, plus the opening lines of some parts in between. short files beside them are read whole. long notes and long files attached to an email are read the same way. before, only the last part was read, so a summary could miss what a long file was about. a model with room for all of it still reads everything.
- when two to five documents came in together from a folder you chose, the summary could mention only the first. your journal now asks the model to name each document by title or subject.
- a write-up could guess your gender from your name, even if you chose pronouns in settings. for new experience write-ups and activity write-ups, your journal now asks the model to follow your choice. if you haven't chosen pronouns, it asks for neutral wording, such as "they" in English or respectful "-ారు" verb endings in Telugu. existing write-ups stay as they are.
- a summary could say you wrote a letter you brought into your journal, even when someone else signed it. for new summaries of imported documents, your journal now asks the model to credit the writer named in the document.
- summaries of imported plain-text notes and documents could treat them as transcripts. your journal now tells the model they're notes or documents. summaries your journal already saved stay as they are.
- descriptions of pictures with a lot in them, such as a photo of a page full of text, could stop in the middle of a sentence. they now have room to finish. descriptions your journal already saved stay as they are.
- in your journal's headings, some letters in Vietnamese names and words, like the "Đ" in "Đặng", could show in a different typeface from the rest of the word. now the whole word matches.
- in search, an activity result could show its field names and say its sentence twice. it now shows the sentence once, with the activity's time in the heading and a link that opens it.
- in search, times in place results always used a 24-hour clock. they now use the same clock as other times in your journal.
- in search, some older screen entries showed codes such as `\n` where line breaks and bullets belonged. entries with a few lines of quotes or bullets now read as ordinary text.
- on the today view, yesterday's activities came in no clear order. they're now newest first, with how many there were.
- an activity for something you liked or reposted on Bluesky could show account codes in place of a name. it now says "you liked a post" or "you reposted a post", with the author's handle if that account is connected to your journal too. activities already saved read this way in search and on the today, activities and suggestions views, without a handle.
- on the memories view, a terminal preview could show a line you were still typing. it now shows the finished line when the entry has one.
- in the journal app on windows, the solstone logo at the top of the setup window was hard to read at night in light mode. now it's easy to read at any hour.

## [2.0.125] - 2026-12-29

### Added

- the Bluesky and Atmosphere source now brings in your public WhiteWind articles alongside Standard.site articles. if your account is already connected with articles on, your journal picks them up on the next check.
- transcription now works in Mandarin, Hindi, Thai, Telugu, Burmese, Indonesian, Korean, and Japanese on your journal's computer, on linux, windows, and macs with apple silicon. choose yours as the spoken language in settings and your journal downloads what it needs. if your audio goes to confidential processing, recordings set to these languages wait in your journal and aren't sent. settings says how to transcribe them on your journal's computer instead.
- on the items view, you can now choose the first and last day to look at, with the same "from" and "through" dates search has. every tab and its count follow them.

### Changed

- an agent that can read your summaries but not your places can now find an experience by the name of a place it happened at. before, search left that experience out, even when the rest of the search matched. the agent still doesn't get the experience's list of places, though the experience's own text may mention one.
- when a chat covers part of a page or slide in a screen recording, your journal now asks the model to copy only the visible words from the page or slide and leave out the chat.
- in a screen recording, your journal can now read details from a second window even when another window covers part of it.
- search now reads vowel signs in Hindi and Telugu, so काम no longer brings up कुमार, and పాట no longer brings up పేట. a word is also found with its common endings: ఇల్లు finds ఇంట్లో. after you update, your journal works through older entries in the background. until it's done, some of them still match the old way.
- search now finds a large number when its digits are grouped the Indian way. type 1234567 and you'll also find 12,34,567.
- in search, when the same text comes up more than once in a day from the same source, it now shows once, with the other times beside it: "1:05 PM · also 1:20 PM and 1:45 PM". each time opens its own moment. one repeated line no longer fills a day's first five results. imported items aren't grouped this way.
- in search, "read matched entry" is now "read more", and it appears only when there's more to read than the result already shows. it and the link beside it take one line, even on a phone.
- in search, when "only transactions" is ticked and nothing matches, a button now searches everything for the same words and dates.
- on the memories view, the "copy stream id" button is now under "technical details", at the end of the entry.
- on the memories view on a phone, when you open a photo, the list of what else was around that time now starts closed, so the photo comes first. tap the list's heading to open it.
- on the memories view, files in a folder you chose now share one row when the same thing happens to them in the same place within a few minutes. delete 200 files from it and you'll see one row, which opens to list them all. files that came in with their contents still get a row each. search still finds a file by name, except in groups of more than 64 files, where it may find only the folder.

### Fixed

- in photos, when you change months, you can no longer select a photo from the previous month while the next one loads. before, that photo could end up in your selection for the new month.
- in the sources view, keyboard focus now stays on the same folder's link when the list refreshes. choosing "try again" no longer brings back the email prompt to unlock a keyring you'd already unlocked.
- a workout could be missing beside an activity because your journal counted only the first five minutes of a ten-minute recording. it now uses the recording's full length to match them.
- when your journal matches a photo to an activity, the model it asks is no longer told where the photo was taken if you've hidden that place on the map. the photo can still be matched by its time, your caption and what's in it. matches already made stay as they are.
- when you search your journal in another language, imported PDFs, images, calendar events, Evernote notes, Daylio notes, and body import summary lists now appear in your language just as they do when you open them, instead of falling back to English.
- in Japanese, Chinese, Burmese, and Thai, lists of tags, other names, and speakers in search now use your language's own separator. the same goes for detected objects on the memories view, and on the imports view, for attendees and tags in an import's content tab and facets in import previews.
- in the terminal, `solstone call thinking clear-local-endpoint` and `solstone call thinking confidential disable` ignored anything you typed after them, so adding `--dry-run` made the change instead of previewing it. now, if you add an option or a word they don't take, they stop with an error and change nothing. if you tried either one with `--dry-run`, check your setup on the thinking view.
- on mac and linux, setting up your journal could delete links you'd added to the `.claude/skills` and `.agents/skills` folders inside it. so could updating it on linux, or switching to another journal in the journal app on mac. in the terminal, `solstone skills install --project` could do the same in a project's folder. now they leave your links alone, unless one is named `solstone` or `journal`, which solstone replaces with its own. if a link of yours is missing, add it again.
- in the terminal, setting how long to keep one stream's originals with `solstone call journal retention config --stream` could undo a change made to another stream at the same moment. now it changes only the stream you name. if the journal that's running is older than the command, it stops with an error and changes nothing. restart your journal on the computer it runs on, then try again. if you see the same error, the version on that computer is older too, so update solstone there and restart your journal once more.
- in the terminal, `solstone journal experiences create` could lose track of an activity that has no stream, which you name as `default`. the experience said "couldn't find this activity on this day" in its place. now it shows the activity. adding it to an experience or taking it out now works in the terminal too. an experience made before this update stays as it is. to fix one, open it and choose "add or remove activities". if the activity is listed with the nearby ones, add it, then remove the one your journal couldn't find. if there's no "remove" beside it, remove it in the terminal. some activities, such as workouts and planned events, aren't listed with the nearby ones.
- if part of your location accuracy download went missing, choosing "download again" on the map could fail. you can now get the missing part back without restarting your journal.
- newly imported calendar events, Evernote notes, body import summaries, and new body days now use your language's own separator for lists when you read them in Japanese, Chinese, Burmese, or Thai. commas inside a name, tag, or facet stay intact. entries already saved in your journal stay as they are.
- in the experiences view, you can now choose a facet with the arrow keys and Enter. if the story you're reading falls outside that facet, the first match opens on a wide screen.
- when you open an experience from your week on a wide screen, its card now scrolls into view. moving the pointer over another card no longer gives it the same highlight.
- older experiences now name the source of an activity when all its recordings point to one source.
- in the activities view, when an activity's summary repeats its title word for word, you now see it once.
- in the year view on a touch screen, the date could disappear as soon as you tapped a day. it now stays up so you can tap "open" or tap the day again.
- on the map, "this month" now takes you to the month containing the day you picked, even when the week started in the previous month.
- the map no longer credits your phone for every filled bar in the week and month views. a photo can mark a stop too.
- in dark mode, matched words stand out in search results, and places you stopped on just one day are easier to see on the month map.
- when suggestions asks which name you meant, it now leaves out names it can confirm are missing from your journal.
- in speakers, "who is this?" now tells you when voice samples are loading. it explains how naming a voice helps your journal recognize it again. on a known voice, the sample link now takes you straight to that person's voice samples.
- the Google Takeout guide now covers Blogger as well as Keep. you can bring either or both into your journal.
- in settings on a phone, the tabs for a facet now wrap so you can read both "activities" and "activity log" in full.
- in the notifications view, a resolved or withdrawn security notice now says so in the heading. open it to see the original notice title.
- in the thinking view, the link back from a run now names the day it worked on, even if it ran the next morning. the list also says when your journal looked for experiences, checked for overlap or suggested facts about entities.
- on the items view, a notice could say some items couldn't be read when none were missing. it came up after a great many files in a folder changed at once. it no longer does, and when part of a day can't be read, the notice names the day, unless more than three days are affected.
- on a phone, a picture opened from the memories view used to be squeezed between the arrows, with the page behind it showing through. it now fills the width, on a solid dark background. the arrows are on its edges, and the close button is easier to hit.
- on an entity's page on a phone, the buttons in a note's menu could open under the bar at the bottom. the page now moves just enough to show them.
- on the year view, a long name in the list of threads now gets a second line before it's cut off.
- on the memories view on a phone, each hour and its count now stay on one line.
- on the memories view on a phone, a long word in an hour's box could split in the middle. hours now sit three across, so there's more room.
- in storage settings, a long stream name could run under the menu beside it. it now wraps, so you can read all of it.
- in Japanese, Korean and Telugu, the map's month view could say the areas in its list were all in "near England". it now names just the region, and each area's name in the list gets its "near" back.
- on your journal's views in Hindi, Telugu and Thai, a heading that takes more than one line now has more room between its lines. before, the marks under one line could touch the letters below.
- on the year view, the outline around today is no longer cut off at the right edge.
- in Japanese, Chinese, Burmese and Thai, some lists of facets and other names on the entities view were joined the English way. they now use your language's own separator.
- in the terminal, when media offload stopped because there wasn't enough free space, the sizes had a decimal point even in languages that use a decimal comma. they now use your language's decimal mark.
- when recordings from four or more days were in earlier or unknown backup storage, the backup view, the export view and the command line could read "from 12 days", and for up to three days the command line showed dates like 20261201. those notices now say how many different days are affected (for example, "from 12 different days"), and the command line formats those dates as 2026-12-01.
- on the memories view, files that were already in a folder when you chose it said "added", on the date they last changed. they now say "last changed". on days already in your journal, files you added later say "last changed" too. from now on that can still happen to an older file you copy or move in, and a file you changed in the day before you chose the folder can still say "added". search catches up on older days within about a day.
- when your journal updated its notes on an entity each night, it could replace a good note with an unrelated one about the same entity. now it keeps both when they share almost no wording. notes replaced before this update stay replaced.
- in a folder you added, your journal could describe somebody else's letter as one you wrote, or a call you weren't on as one you were. now it says who wrote the letter, if it's signed. if the call's transcript gives everyone's full name, your journal says who was talking. without those, it can still get this wrong. most .txt and .md files are still treated as your own notes, even signed ones. days already in your journal stay as they are.
- on windows, your browser could sometimes open a blank tab instead of your journal, and nothing told you. now, if the page hasn't opened after a minute, the journal app says so and gives you a button to try again.
- in the journal app on windows, when a setup heading took two lines in Hindi, Telugu or Thai, its letters could touch the line above or below. the lines now have more room.
- on the map's month view, a stop on the night the clocks change could go missing, or its area could show the wrong number of hours. now it's there, and the area's hours are right. on any day, if two of your devices were set to different time zones, the hours they shared could count twice, and now count once.
- in Hindi and Telugu, numbers from 100,000 up on the body view and in status notices on the today view now group as 12,34,567 instead of 1,234,567.
- in vision settings, changing how much a kind of screen matters no longer undoes your instruction for it, or the other way round. that could happen with settings open in two windows.
- in storage settings, changing the override for one stream no longer undoes another stream's. that could happen with settings open in two windows, or when you changed several quickly and the connection dropped. an override that was undone stays undone, so check yours if you've set any.
- when you recover a facet and something else from the trash together, such as a recording, and both would replace something already in your journal, "recover and replace?" now covers both. before, it only mentioned the facet.
- in speakers, "load more segments" now keeps working until every recording from that day is listed. before, it worked once, and then not again until you reopened the view.

## [2.0.124] - 2026-12-28

### Added

- you can now choose place as an entity's type, beside person, organization, project and tool. choose it for somewhere that came up in your journal, whether or not you were there.
- when your journal's language is set to Japanese, your journal's computer now downloads local screen and PDF text files in the background (about 21.2 MB from updates.solstone.app) so new Japanese screen text and scanned PDFs are searchable offline, while keeping Chinese and English text readable too. you can check status, view attribution and licenses, or remove the files in settings under profile.
- when your journal's language is set to Korean, your journal's computer now downloads local screen and PDF text files in the background (about 13.5 MB from updates.solstone.app) so new Korean screen text and scanned PDFs are searchable offline. Chinese and English lines on the same screen stay readable through the built-in files. you can check status, view attribution and licenses, or remove the files in settings under profile.
- an entity can now have a label: a word or two for who or what it is, like friend, cat or bank. after a day is finished, your journal may write labels for entities that don't have one. you can write or change a label when you edit an entity, and your journal never changes one you typed. on the entities view, search finds labels as well as names. with all facets showing, once three entities share a label you can choose it to see just those. when you share an experience, labels don't go with it.
- your journal can now save a place, such as a city you're reading about or a restaurant a friend mentions, as an entity after it comes up on two days within a week. these places aren't added to the map view.

### Changed

- the company type is now called organization, including on the entities and year views. it's for any organized group, such as a business, a school or a club. there's nothing for you to change.
- on the year view, under threads, two lists of places have new names: "places" is now "places on your map", and "named places" is now "places that came up".
- an entity's type, such as person or organization, now shows in your language in menus, in search, on the entities view and in the trash. before, it was always in English.
- on the entities view, each name you've hidden in a facet now shows what it came up as in the last 30 days, such as person or organization. if it came up as more than one type, it shows each.
- your journal can now keep a named pet or a character in a show among your people. it still misses many characters. activities are meant to list only real people as taking part, but a character from a show playing nearby can still turn up there.
- if you turn on detailed reading for games, your journal can now describe the scene and include the score and chat you see on screen. detailed reading for games stays off by default.
- people's names with Japanese or Korean polite honorifics (such as さん, 様, 님 and 씨) now match the same person automatically across notes, entities and speakers, while names with Japanese role titles (such as 部長) or Korean titles with 님 (such as 과장님) are suggested for your review instead of matched automatically.
- on the year view, under threads, an entity's row now counts days found under a name it's also known as. less common types with only a few names are now together at the end, under "other names".
- on the year view, the line above the calendar now says what the colors count: experiences, activities or location records.
- on the map view, places that share a name are now one row in the places list. it says how many spots it holds and opens to list each one, with when you were there and what's nearby.
- on the map view, distances are now in miles and feet when your browser's language is set for the US or the UK. otherwise they stay in kilometers and meters.
- on the map view, a stop near places with long names now has a shorter heading. its details still have every name in full.
- on the entities and activities views, the button that chooses a facet now says "all facets" until you pick one, as it does on the experiences view.
- the note about how far back connections go is now only with an entity's connections, not on the today view.
- experiences now list what they were about separately from who was there. you can leave names off that list when you share, as you already could with people.

### Fixed

- security fix: someone you shared an experience with could see a new or changed name before you reviewed it. your journal can't tell whether that happened on an older share. names listed with an experience now wait for your review, including on older shares. leaving a name off the list doesn't take it out of the rest of what you share. a copy someone already has can stay with them.
- security fix: if an activity came back while you had the share sheet open, it could go to someone you shared an experience with even though it wasn't listed. now it waits for you to review it. if you shared an experience before this update, choose "change" under "shared with" and check what's ticked. someone who already got a copy can keep it.
- security fix: if you shared an experience during a rewrite and saved again afterward from the same sheet, the new words could go before you saw them. now they wait for your review. your journal can't tell whether either happened to you.
- security fix: your journal could rewrite a shared experience using an activity you hid or the wrong activity when it couldn't find the right one. if the hidden activity disappeared during the rewrite, or your journal used the other activity, the new words could reach someone you shared with before you saw them. now they wait for your review. your journal can't tell if this happened to you. check the experience and choose "change" under "shared with" to see what they'll get if you save. someone who already got a copy can keep it.
- a note in a folder you chose could be missing from your journal the second time around if you used its old name again after a rename, or shortened a long document the same way twice. your journal now keeps the note in both cases.
- after you switch backup storage, the backup and export views now name or count the days with recordings your journal backed up to earlier storage, and say when your journal can't tell. restoring everything brings back what it can from the backup you use now and names or counts the days with recordings it skipped.
- when someone shares an experience with you, you now see where it happened, if they included it. before, their journal sent the place's name but yours didn't show it.
- your journal can now tell from the name that someone you paid is a person. it still treats a payee as an organization when the name is unclear.
- after you changed a person to another type, the suggestions view could still say their voice matched someone else's, and accepting that could give an error. it no longer shows that suggestion.
- when you choose an entity type, your journal now accepts only person, organization, project, tool or place. on the command line, they're `Person`, `Company` (for organization), `Project`, `Tool` and `Place`. older entities that have another type can still be edited.
- in the items view, the lines of some imported transcripts showed the wrong time. they now show when each line was said. if a text transcript had no title and just said "import", you'll see its first words instead.
- when you open an activity or experience from a past week, the way back now names that week. it used to say "return to today".
- on a phone, the hint about leaving the title of a new experience blank could get cut off. the hints for the title and summary now stay visible as you type.
- the speakers view could count the same line twice for one person. the sample count now matches that person's voice tab.
- the settings view now explains when leaving out other voices deletes the original audio and why storage can warn about empty files that the latest integrity check doesn't show.
- if your journal can't read one activity, an experience can still show the others from that day. before, it could miss them all, and adding or removing one could set the experience's time to midnight. a link from an experience could also open a different activity. now you can open the day if your journal can't find the right one.
- if two activities in an experience look the same, you can see their day instead of guessing which one to remove. if a preview can't open a memory, activity or experience, a screen reader now reads the explanation aloud.
- when writing new notes about you or other people, your journal no longer uses your phone's daily location summary. a place you visited could show up as your home or as somewhere another person had been. existing notes stay as they are.
- if another journal took over the same address, you could see the same PIN prompt. now, when the dashboard can tell the journal has changed, it says so before you enter a PIN. a screen reader can also read the mark's two words or the address at the PIN field.
- on the support view, "make a report" could do nothing if you pressed it right after opening the dashboard. now the report opens when it's ready. if it takes too long, you can try again. other views can also open sooner on a slow connection.
- on the speakers and entities views, names and details now grow when you choose larger text in your browser. on a phone, long names in the full list of entities wrap onto another line.
- on the sources view, the search hint now sits above the field so it can wrap. on a phone, it used to get cut off in some languages.
- in Burmese at large text sizes, the bottom bar could cut off part of the word for "today", and the line above "more" could cover part of the word. both labels now show in full.
- on the command line, some disk space and backup sizes now use your language's decimal separator.
- if setup loses its connection, you can open the technical details when you need them.
- when you turned on the private network, your journal could tell you it hadn't worked even though it was on.
- in the items view, a screenshot could show text in the list but show none when you opened it.
- if you choose local thinking during setup and have to wait after pressing continue, setup now tells you what it's checking.
- when your journal rewrote an experience and couldn't read one of its activities, moments from that activity could disappear. your journal now keeps those moments when it can rule out a deletion. this doesn't bring back moments already lost or change when your journal replaces an untouched experience.
- in Japanese, the places near a spot on the map and several other lists joined with "and" no longer have extra spaces or English commas in them. in Japanese and Simplified Chinese, the dates on charts in the stats view don't have an extra space either.
- on a small screen, when you return to the stats view after sorting by model, the column heading you used stays in view.
- if you leave the backup view while you're turning on backup with your own storage and come back before it finishes, you can now see that setup is still in progress without being asked to turn it on again.
- when you open sources from a device on the network view and return to that device, keyboard focus now goes back to the "open sources" link.
- on a small screen, tapping the middle of an experience card could do nothing while the introduction was showing. the card now opens when you tap there.
- the more view could say there was nothing to review when agents had suggestions for you. those suggestions now count there and in the menu.
- on a short screen, going back to the memories view could show a different message first. you now return to the same spot in the transcript.
- when you follow a link such as "open status" or "open backup" in a notification and come back, keyboard focus now stays on that link.
- when you come back to the year view, the calendar no longer jumps to january if its layout takes a moment to settle.
- on the memories view, an entry that held only one location reading could say "location" and nothing else. now it shows the place, unless you've hidden it.
- on the map view, a night in one spot could be split into dozens of rows when some of its readings were rough. a rough reading between two good ones at the same spot now counts with them, and the row says how many were rough.
- on the memories view by hours, an entry that ran a few minutes into the next hour also showed there, where it wasn't counted. it now shows only in the hour it started. one that runs five minutes or more into an hour still shows in both.
- opening an experience your journal couldn't find asked you to reload. it now says the experience couldn't be found, and you can pick another from the list.
- in an activity's details, each source is now one link, its time, which opens a quick look. "open in memories" is now in that look instead of beside each time. an unknown source used to be mentioned twice.

## [2.0.123] - 2026-12-27

### Added

- in the terminal, `solstone journal doctor` now checks free space on the drive where your journal lives, using the same low-space threshold as the status view, and warns when space runs low or can't be checked.
- your journal now comes in Japanese and Korean. on a device set to Japanese or Korean, you'll see it in the journal app on windows and mac, and in the `solstone` command in a mac or linux terminal set to Japanese or Korean. your journal is in Japanese or Korean too when you open it from the journal app, or from an updated solstone app on windows, linux, iphone, ipad or android.
- your journal now comes in Indonesian. on a device set to Indonesian, you'll see it in the journal app on windows and mac, and in the `solstone` command in a mac or linux terminal set to Indonesian. your journal is in Indonesian too when you open it from the journal app, or from an updated solstone app on windows, linux, iphone, ipad or android.

### Changed

- when you open a specific day on the memories view and a non-photo entry folder can't be read, any other readable entries from that day now stay visible instead of the whole day failing to load. the day shows a warning, technical details, and ways to try again or get help. a link that may point to an unreadable entry waits so you can try again instead of opening another entry or saying it isn't in your journal, and "select all" and deleting a stretch of time aren't available while the day is incomplete.
- search now finds Japanese words written without spaces and Korean words with attached particles.
- if your journal can't read part of a day's activities, deleting something from that day can now clear the summary and some moments of any experience from that day, shared or not. your journal can't tell whether they came from what you deleted, so some that didn't can go too. what you wrote yourself stays.
- on the experiences view, the list you review on a share is now headed "waiting for your review", not "new since you shared", since some of it was there before. after you delete something a shared experience was made from, the title, places and people that could have come from what you deleted are listed apart, with the reason.
- moving between the suggestions view and most other views no longer loads the whole page again. the same goes for "show every agent" when you're looking at one agent's suggestions. if the full list can't be read, the one you had stays.
- on the suggestions view, a recording listed under a suggestion, or a person a suggestion asks about, now opens on top of the list, as a quick look. before, a recording took you to another view. if the link to a person disappears while it has keyboard focus, focus moves to "close".
- while the dashboard stays open, you can leave the suggestions view and come back to the same card. what you opened, checked or typed is still there, including your place in the text you were editing. if a suggestion is no longer waiting, its card says so.
- on the entities view, when you leave and come back, the entity you had open is as you left it: its tab, how many of its notes were shown, and anything you'd typed and not saved. this lasts while the dashboard stays open. if what you were changing has changed since, what you typed is shown at the top of its page.
- on the entities view, going to another entity now asks first when you've typed something you haven't saved. before, it was lost without a word.
- on the entities view, a recording behind a connection now opens on top of the page, as a quick look. before, it took you to another view.
- on the speakers view, when you leave and come back, it's as you left it: the name you'd searched for, the recording you had open, where it stopped, and a name you'd picked for a line and not applied. this lasts while the dashboard stays open.
- on the speakers view, "open recording" on a voice's sample now opens on top of the page, at that line. "fix who said what" next to it opens the page where you correct each line, as "open recording" used to. the page for a single day now has a "back to speakers" link.
- on the speakers view, the "who is this?" sheet now has a close button, which leaves the voice on the list. the "not now" button now says "take this voice off the list", because that's what it did. after "not a person", the sheet now says the voice comes back if it turns up a lot more. it always could, but the sheet said you wouldn't be asked again.
- on the activities and experiences views, what you're editing is still there when you go to most other views and come back, with the same entry open and the list where you left it. if your journal wrote that entry again meanwhile, a title, description or summary you hadn't changed shows its new words. before, leaving lost what you'd typed.
- on the activities and experiences views, you're now asked before a step would lose something you typed, such as changing the day or opening another entry. before, changing the day or opening another experience lost it at once.
- while you edit an activity or an experience, what it was written from is now listed under the form. choose a time or an activity to look at it without leaving.
- on the activities view, the back button now goes from an activity straight to the list. before, it went through every activity you'd opened.
- on the search, items and memories views, the side rail or bottom bar now brings you back to what you had open, where you left it: the same search, item or entry. a recording waits where it stopped. this lasts while the dashboard stays open. before, each view started over.
- on the items view, choosing "show more" with the keyboard now puts you on the first new item. before, you stayed on the button, past everything it had added.
- on the sources and imports views, the side rail or the more view now brings you back to what you had open, where you left it: the same search, the same place in the list, and what you'd typed for an import. going back to the list from an import's steps does too. a file you've chosen but not imported yet isn't kept, so the dashboard asks before you leave it behind. this lasts while the dashboard stays open. before, each view started over.
- the year, map, body and notifications views now also come back where you left them: the map where you moved it, the notifications you'd loaded. a week does too, when you go back to it. this lasts while the dashboard stays open. choosing today in the side rail or bottom bar still opens the today view, not a week or the originals you left open.
- on the originals view, the recordings you selected are still selected when you come back from the today view or with your browser's back button, except any that changed since. this lasts while the dashboard stays open. "see this moment" now opens a card over the list with what was said or on screen, so you can check a recording without leaving the list.
- if your journal doesn't answer while you hide or unhide a day on the body view, you can now choose "check" to see what happened. before, you had to reload the page.
- on the notifications view, with only unread ones showing, the list now picks up at the next one when you go back from a notification you've just read. before, you lost your place.
- on the map view, when you choose "the day" on a past week or month, it now opens the day you last looked at, if it's in that week or month, or else its first day. before, it always opened your latest day with a location.
- on the tiles, export and backup views, the side rail or bottom bar now brings you back to where you left off. a tile whose details you had open, the address of one you were adding and the copy you'd chosen to export are still there. a file you've chosen for a tile isn't kept, and neither is what you've typed on the backup view and not saved, so the dashboard asks before you leave either behind. this lasts while the dashboard stays open. before, each view started over.
- on the more view, what you type to filter the views is still there when you come back from most views. before, it was cleared each time you left.
- on the settings view, when you leave and come back, you're in the section you left, at the same spot. anything you'd typed and not saved is still there, and so is a facet you had open, on the tab you'd picked. this lasts while the dashboard stays open. a PIN you were typing is never kept.
- on the settings view, if something you typed couldn't be saved after you'd left, your words are back in the field when you return, marked as not saved, and choosing the notice about it opens the section they're in. before, the field showed the old text.
- on the network view, when you leave and come back, the device you had open is still open, with any new name you'd started typing. this lasts while the dashboard stays open. going back from an open pairing window now closes only that window.
- on the agents view, when you leave and come back, the agent you had open and the tab you'd picked under "how your agents reach your journal" are as you left them. this lasts while the dashboard stays open. if that agent isn't connected anymore, the list says so.
- on the agents view, if you've changed what an agent may see and haven't saved it, you're now asked before you leave. before, the change was lost.
- on most views, if you close or reload the dashboard, or leave it with the back button, while something you typed isn't saved, your browser now asks first. before, it was lost without a word. some phones and apps don't ask.
- on a phone, you can now pin views from the more view. the bottom bar shows the two pinned first.
- on a phone or in a narrow window, the bottom bar now shows each name in full, even with large text. if they don't all fit, the ones left out come first on the more view. before, long names could be cut short.
- on the status, stats, thinking and support views, the side rail or bottom bar now brings you back to where you left off. status keeps its open sections and how you'd filtered its logs, stats keeps how its tables are sorted, and thinking keeps how you'd narrowed its list of runs. this lasts while the dashboard stays open. before, each view started over.
- on the thinking view, leaving now asks first when you've typed a key, a model or a server's details, or changed the processing schedule, and haven't saved it. before, it was lost without a word.
- "review this report" now keeps what you changed when you close it by pressing outside it, the escape key or the back button. it's there again when you open the report for the same problem, while the dashboard stays open. "cancel" still discards it. before, closing it any way lost it.
- when a backup attempt fails, copies only part of your journal, or backup stops because another copy of your journal took over, the backup and status views now link to the "when backup isn't working" guide beside "get help →". in those same cases, `solstone journal backup run` and `solstone journal backup status` in the terminal include the same guide link. failed weekly spot-checks and other backup problems don't show the guide link.
- the status and stats views now wait until 10 the next morning, after the overnight write-up, before counting a day as catching up. a day with recordings your journal still hasn't read after 12 hours counts, and so does one that needs a hand. on status, when just one day is behind and nothing is holding it up, its link now opens that day's runs on the thinking view.
- search and status now say search is behind only when a change has waited 10 minutes or more. status no longer lists the daily search check unless it's overdue.
- while a backup is running, the backup and status views now say so. the backup view also shows the media sizes from the last count, with when they were counted, while your journal counts again.
- on a phone, the entities view now has one filter button under the search, instead of nine buttons above it.
- on the stats view, the token chart now shows all its days at once at any width. "disk usage" is now "size of your days", because that's what it adds up, and the audio and screen hours chart shows no size for today until the day is over.
- when you start a report from the support view, the "review this report" box no longer lists the view you were on. for reports started elsewhere, its "route" line is now called "page".
- the export view now tells you up front what a copy without processed media leaves out.
- on the tiles view, a screen reader now says which tile each button adds or dismisses.

### Fixed

- security fix: if you left something out of a shared experience in one window, saving a change in another could send it again. your journal can't tell whether this happened to you. now, if the share has changed, you'll be asked to review it before saving. if you had the page open during the update, reload it before sharing. a copy someone already has can stay with them.
- security fix: if you deleted something a shared experience was made from, such as a recording, a photo or an email, the people you'd shared it with could still get the experience's title and places, and the names of people in it, until your journal wrote it again. on a day your journal couldn't fully read, they could also get the summary, moments and activity headings, even after that. now the summary, and the moments and headings made from what you deleted, come out of the share. so do the title, places and names, until your journal writes the experience again or you review the share. other moments can still mention what you deleted, so check those. what you wrote yourself stays. this update doesn't go over older deletes. for those, edit any words in the experience that came from one. then, even if it reads fine, choose "change" beside each person or group, untick what shouldn't go, and save. a copy someone already has can stay with them.
- security fix: if an email was deleted from your mailbox, recovering something you'd deleted earlier could bring the email's part back into an experience they were both in, and into its share. now the email's part stays out. for an email deleted before this update, check the experience right after you recover something it was made from. take out what came from the email, there and under "change" beside each person or group.
- security fix: if you deleted something, such as a recording, a photo or an email, its words and activities could stay in an experience that covers more than one day, so the people you'd shared it with could still get them. now they come out of it, and out of what you'd shared. what you wrote yourself stays, and other moments can still mention it. in your journal, the title, places and people stay until it writes the experience again. this update doesn't go over older deletes, so check experiences like that and take out what came from one, there and under "change" beside each person or group. a copy someone already has can stay with them.
- security fix: if an email was deleted from your mailbox while your journal was busy, words from it could stay in the activities and experiences made from it, so the people you'd shared one of those experiences with could still get them. when something was erased from the trash while your journal was busy, an earlier version of an activity or experience could keep words from it. now both wait and finish by themselves. if a damaged file is in the way, they still go ahead and those words stay. what earlier ones left stays too. if you've shared an experience made from an email you'd deleted, take out what came from the email, there and under "change" beside each person or group.
- security fix: if you hid an activity, an agent with the summaries permission for its facet could still get that activity's title, description and times, and which recordings it came from, through an experience it was part of. what that agent has asked for, on the agents view, may show whether it did. now the agent gets the experience without the activity. the experience's own words, people, places and photos stay as they were, and can still show what you hid. if they do, edit its words and photos, or hide the experience.
- security fix: if you shared an experience while one of its activities was hidden, or your journal couldn't read it, the share screen didn't list that activity. if your share includes activities, that activity's heading and times could go to the people you shared with, without your review, once you unhid it or your journal could read it again. now it waits until you've looked at it, and so does anything your journal writes into the experience meanwhile. your own edits still go right away. this update doesn't take back an activity that already went. to take one out, choose "change" beside the person or group, untick it, then save. a copy someone already has can stay with them.
- security fix: if you switched to another journal, or the connection dropped and another one answered at the same address, a page you still had open could send it what you searched for, changed or typed in the first one. your journal can't tell whether this happened to you. now, once the connection drops, the page doesn't search or save anything until it knows the same journal is answering. anything it sends before it notices another journal can still reach that one. the page can't tell two journals apart if neither has a mark. this update doesn't remove anything that went to another journal before.
- security fix: if another journal had taken over the address you were using and the page hadn't noticed, the PIN you entered to unlock the dashboard went to that journal. if either journal had no mark, a locked page could also open, by itself or with the other journal's PIN, and show what you'd had open. your journal can't tell whether this happened to you. now, each time you enter your PIN to unlock, the page first checks that your lock screen belongs to the journal that's answering. if it doesn't, or if the page can't tell, your PIN isn't sent. when it can't tell, it stays locked and says so. your PIN can still reach another journal if your lock screen already belongs to that journal, if that one takes over right after the check, or if the connection drops and your browser sends the PIN again.
- security fix: if you switched journals and then reloaded a page from the one you'd left, or used the back button to return to one, the other journal could be searched for what you'd searched for in the old one. your journal can't tell whether this happened to you. now the page waits until it knows which journal is answering, and opens the today view if it's another one. the page's address, which can have your search in it, still goes to the other journal. the search can still run there if that journal doesn't have this update, or if the tab doesn't know which journal it was in. the tab doesn't know, for example, if the journal you'd left had no mark, or on the first page you load in the tab after this update.
- security fix: if you left something out while sharing an experience, then went to add a person, it was ticked again when you came back, so it could go with the share unless you noticed. now it stays left out, and so does any person, place, moment, photo or activity your journal added or reworded meanwhile. the title and summary always go, so read those again. if you shared that way before this update, choose "change" beside the person and check what's ticked.
- when you scroll in "share this experience" or "connect an agent", the page behind it now stays in place.
- closing the file chooser without picking a file in the import view no longer shows an error.
- on linux, if you installed the journal in your home folder and the solstone app as a system package, checking automatic updates in the terminal now tells you to run `solstone update` to update both.
- on the body view, calendar day labels listing Garmin alongside other sources now join them in your language. before, they used English "and" in every language.
- in the terminal, `solstone update --help` now shows its usage line again, and the error for conflicting flags like `--check` and `--hold` no longer suggests `--rollback`.
- before you confirm `solstone journal setup --clean-uninstall`, the preview now lists every setup item the command plans to remove or keep and why kept items stay in place. that covers automatic update timers and the cached rclone tool on linux; scheduled tasks, startup entries, and journal app settings and window data on windows; and agent skills, install records, and backups of older command launchers on every platform. it also says when nothing will be removed, notes that cleanup stops if a step fails, and stops showing mac items on linux and windows. before, the preview left out several items the command removes.
- before removing the `solstone` launcher during `solstone journal setup --clean-uninstall`, the command now rechecks it on disk, so a launcher replaced with another file or symbolic link while the prompt was open stays untouched. before, a replaced `solstone` launcher could still be deleted.
- a picture from a glow could be left without a description when a laptop, phone or other screen was in view. now your journal describes those pictures, and tries once more with any it had given up on.
- when a thinking run finishes, `solstone journal top` now shows the result without placeholder `(0s)` times or raw error details and refreshes thinking status right away. before, finished thinking runs could show up as `malformed events` and leave the think panel stuck on `(waiting for status)`. the footer also no longer shows the retired `r: Restart` shortcut.
- `solstone journal config journal PATH --force --dry-run` now only shows what would change. before, it switched your journal to PATH. so did the same dry run without `--force`, if neither folder had been set up as a journal.
- when your agent searches one facet, it now finds recordings filed under that facet and another one if you've given it access to both.
- "erase face data" left behind what your journal had saved about faces in your glows: your own face, if you'd used the front camera, and who else it had recognized. it could even say there was no face data to erase, and when you turned profile pic suggestions back on, your journal knew your face from it. now that's erased too, including any copies in the trash, and your glows themselves stay. to clear what was left, erase it once more after this update.
- in settings, if a change to your profile or a facet was saved but might be missing from the activity log, you now see that your change was saved and what went wrong.
- on the settings view, what you type in a field that saves by itself is now saved if you reload, close the tab or go elsewhere while you're still in the field. before, it was lost unless you'd left the field first. the time zone keeps its own save button.
- with the keyboard, "skip to workspace" now takes you straight to the content on every view. before, on the entities view it said an entity couldn't be loaded.
- when you unlock the dashboard, the sun and the background behind it now look right at once. before, they could stay as they were when the dashboard locked, for up to a minute.
- with your dashboard PIN on, entering it no longer closes an activity you had open underneath. before, on a phone or in a narrow window, it could close, and a correction you'd started under "that's not right" was lost.
- with your dashboard PIN on, "lock" in the side rail and bottom bar now has an icon and lines up with the other names. on a narrow phone, it no longer cuts "memories" short.
- on a phone or in a narrow window, moving through a view with the tab key now keeps what you're on above the bottom bar. before, the bar could hide it.
- on a phone or in a narrow window, when something you open from an activity is slow or doesn't open, the activity now says so, and you can cancel or try again there. before, the message was hidden behind it.
- on the activities and experiences views, once you start an edit, a link you'd just chosen no longer opens its page. before, a slow page could open while you were typing.
- the `search` tool for connected agents now states that browsing without keywords requires a date or a filter.
- on the experiences view, when you edit an experience beside the list in a short window or with large text, you can now scroll to what you're typing and to the save button. before, both could be out of reach.
- notices now show at the bottom of your dashboard, the newest two at most. when you close one, an older one comes back. before, they showed at the top and could cover buttons, and scrolling didn't help.
- on the suggestions view, an entry listed under a suggestion now opens the recording it came from. before, when you had recordings from two devices at the same time, it could open the other one.
- on the suggestions view, if you leave while your answer about several names is still being saved, a notice now says a change wasn't saved.
- a link in the dashboard to an activity the list leaves out, such as one you hid, now opens it and says why. before, nothing opened.
- on a phone, save and cancel now stay in sight while you edit an experience. before, the bottom bar covered them until you scrolled to the end.
- on the memories view in a short window, such as on a phone held sideways, swiping past the end of the list or the hours now scrolls the page down to the "same time all week" button. before, you had to swipe somewhere else on the page to reach it.
- on the memories view in Firefox, moving through the hours beside the list with the keyboard now always keeps the hour you're on fully in view. before, it could be partly cut off.
- on the memories view, going back from an entry with your browser's back button now leaves the list where it was and puts you back on that entry's row. before, the list could move, and you lost your place.
- on the memories view, the entry you reach in the list with the keyboard now stays fully in view while the previews load. before, it could be partly cut off or slip out of view.
- on the memories view with large text, the small pictures above the list are now wider, so a time like "10:00 AM" fits. before, it could be cut to "10:00".
- on the items view, a link to an item now opens it however far down the list it is. if the item is gone, the view says so. before, if it wasn't one of the newest, another item could open in its place.
- on the items view, opening a screenshot from a device where your journal has only the text on screen (with no saved image) now shows that text under "text in this screenshot". before, it could open saying "no description saved for this image yet."
- on the items view, documents and notes further down in a large batch from a folder, Obsidian or an import now open normally, with very long items still trimmed to the first part. before, opening one could say "that item isn't in your journal anymore."
- if you left the imports view while a file was still being added, the message that appeared was empty. now it says the upload was interrupted, and to check your import history before you try again.
- on the imports view, if you tried to choose a file for Apple Health or Strava as soon as its instructions opened, nothing happened. now you can choose one right away.
- on the imports view, files you drop while earlier ones are still uploading now wait their turn, and each file keeps its own result or error row. before, a second drop could leave out files still waiting from the first one or hide an error on the file uploading, and files dropped when the source list couldn't load disappeared without a word.
- on the memories view, more of an entry's tabs, such as activity and topics, are now in your language. before, they were in English.
- on the items view, if the list can't be loaded when you open the view, your filter words now stay on the page, so you can change or clear them. "show details" says what went wrong, when that's known. before, only "try again" was left.
- on the memories view on a phone, the button with the entry count now shows "all sources" in full. before, it could be cut short.
- on the items view on a phone, the hint for the filter field now stands above it, where all of it shows. before, it was cut short in some languages.
- when you close an item, an entry, an activity or an experience, or open another in its place, a link you'd just chosen there no longer opens its page afterwards. before, if the page was slow, it still opened after you'd moved on.
- "review this report" now opens at once. before, it waited until your journal had said which version it runs, and could open over a view you'd moved on to.
- in some languages, at the largest text sizes, a long weekday name no longer pushes the "next day" arrow past the edge of the page.
- on linux, when `solstone journal check` finds a GPU your account can't open, it now tells you to restart the computer after adding yourself to the render group. before, it said to log out and back in, which could leave a running journal without access to the GPU.
- a press in the side rail or bottom bar while the dashboard is still loading now opens the view you picked. before, the press could be lost.
- on an iphone, editing an activity or an experience no longer zooms the page in. before, part of the form and the save button could end up off the screen.
- on the search view on an iphone, the two dates no longer run into each other.
- on an iphone, VoiceOver now usually tells you when a view is slow to open or can't be opened.
- on the status view, a damaged transcript, a missing original file or an incoming file set aside now stays listed until it's dealt with. before, if your journal had more than 90 days in it, a problem from an older day could leave the list after the next check with nothing fixed, and the view could say your journal's records look intact.
- on the status view, when your journal couldn't tell whether recent days are caught up, the top line now says so instead of "everything's working". before, if the last check ran recently but couldn't finish, the top line could still show "everything's working".
- if your journal can't save its record of a task it's about to start, such as when the disk is full, tasks already running now carry on, and new ones start once it can save again. before, it could stop a running task that had nothing wrong with it, or keep others of its kind waiting until you restarted your journal.
- on the settings view, "load older" on a facet's activity log now goes back one day at a time. before, it skipped every other day.
- if your journal stopped partway through a history entry, the next API key change on the thinking view could go missing from the history. it now gets its own entry.
- on the settings view, one damaged row in a facet's activity log no longer hides the rest of that day. if a day can't be read at all, the log now says so, shows the error and a way to get help, and still loads the days before it. before, it could say nothing had been logged.
- in the journal app on windows, if a restore from a backup set files aside or couldn't bring some back, the app could say "the journal's setup state could not be read", even though the restore had finished. now setup finishes, and "open your journal" takes you to the backup view first, which tells you about them.
- `solstone journal setup --skip-models` could still set up the model for local thinking. now it leaves that alone, as `--skip-brain` does.
- when you set up your journal in the browser, if you chose local thinking and pressed continue while your journal was still checking its computer, it could save another choice, such as "decide later", without saying so. now it waits for the check, then saves what you chose. if its computer can't run local thinking, you can choose something else.
- on linux, if an update was cut off partway, for example because the power went out, running the install command again could say it was done when it wasn't. now running it again finishes the update.
- on the memories view, when you choose one entry in the list and delete it, the question now says when a location goes with it. before, it said so only if you'd opened the entry or chosen several.
- on the memories view, when you go from one screen recording to the next in the large picture, the picture now matches the time written above it. before, it could show another moment of that recording.
- on the memories view, a picture on an entry's screen tab still opens after you've looked at another tab, such as audio. before, pressing it did nothing.
- on the memories view, a search result now opens at the message it found. before, a message further down a long conversation stayed hidden until you chose to show the rest. opening a file attached to one of those messages from the items view now shows that message too.
- on the backup view, after changing your backup destination to storage your journal can already open, the message no longer says a backup is already stored there. it now says saving doesn't check whether a full copy is there, and reminds you to keep any other copy you have.
- on the network view, the pairing steps for this computer now include choosing "i already have a journal" or "connect" if you see either in the solstone app, and say to choose "connect to your journal" if the app finds your journal on this computer.
- on the entities view, "keep out" and "add back" on someone's page in a facet are now always for the person shown. before, if the next page you opened was slow, didn't load, or was for someone not in that facet, the button was still for the last person, and "add back" acted at once.
- on the entities view, "hide from your journal" and "delete to trash" no longer go missing after you've opened someone's page in a facet.
- on the entities view, "merge into" on someone's page now only merges the two in the preview you see. before, if you chose another name while a preview was open, it could still merge the one you'd chosen first, and a merge can't be undone.
- when you merge two people and someone else goes by the same name, or once did, activities with that other person now keep that person's name. before, the merge put the new name on the other person's activities too. an activity that doesn't show which of them was there keeps the old name. activities a merge already changed stay as they are.
- once you've said who a name is in a facet, new activities there now link it to whoever you merged that person into. before, the name could be linked to no one. if you've hidden that person, new activities there no longer link the name to someone else who has it.
- when you merge one facet into another with `solstone journal facet merge`, names found on the same day are now all kept when only their accents differ, like Muñoz and Munoz. before, one of them could be dropped. names dropped by past merges don't come back.
- after you merge one facet into another, the experiences that came with it now show their activities again, and you can share them. before, their activities showed without titles or times, and deleting any recording from that day could delete the whole experience. experiences still there from earlier merges are repaired too.
- on linux, `solstone journal doctor` no longer reports your running journal as another writer when the computer's clock jumps.
- `solstone journal facet doctor --retire` no longer retires a facet into another one while the facet you're retiring is still in the trash, or when the trash can't be read. before, doing that stopped you from recovering the facet from the trash.
- on the memories view, when your browser can't play a screen recording's video format, the thumbnail and viewer now say so instead of showing a blank box, and update when you switch between light and dark mode.
- on a phone or with large text, the buttons at the bottom of the delete dialog for entries on the memories view, imports on the imports view, and facets on the settings view now wrap to stay inside the dialog instead of getting cut off, and stay clear of the bottom bar.
- `solstone journal facet doctor --fix` now repairs a damaged record of past facet names all at once, leaving its last good copy untouched and stopping without changing the record if that copy can't be read. before, a repair that stopped partway could overwrite the last good copy with a partial list.
- in the terminal, when `solstone journal install-provider` was waiting for an install already running and another install for different files replaced it, or the install status no longer identified it, the command printed the current status and exited with an error. it now explains why and says the first install's result is unknown.
- when you keep two people separate and later merge one into someone else, your journal now keeps that choice between the person you merged into and the other. `solstone call speakers resolve-names --commit --yes` leaves them apart, and an agent's suggestion for them is no longer waiting and says you kept them separate. before, merging one meant your journal could suggest them again, or that command could merge them. some suggestions can still appear for them.
- on the today view, yesterday's activities now update when you come back to the page, reconnect, or when that day changes, while keeping an expanded list open. before, yesterday's list could stay stale until you reloaded or the day turned over.
- on the today view, copying a starter question for a connected agent now switches to "copied" only after copying succeeds. before, it could say "copied" even when the browser blocked clipboard access.
- on the today view, choosing "show all →" on today's or yesterday's activities now moves keyboard focus to the first activity in the list instead of jumping to the day tab or losing focus, so pressing an arrow key scrolls the list instead of switching days.
- on the entities view, under "possible duplicates", when a slow merge comes back with an error, the view now checks whether your journal merged the pair and says if it didn't, keeping it ticked so you can try again. before, a late error could show the pair as merged and untick it even when nothing was merged.
- on the entities view, under "look like an ID", switching to another list from page 2 or later and coming back now shows the first page's rows to match the page range, and a slow page load or list refresh no longer overwrites the rows you've moved on to. before, coming back from a later page could show its rows under a page 1 range, and an older load could overwrite newer rows.
- on the memories view, when you open a workout or a night's sleep with the keyboard, you're now on "close" right away, and if you move elsewhere while the details load, you stay there. before, you often stayed on the row you'd opened, or were taken to "close" after you'd moved on. if you move on to something the details cover, they now close, so you can see where you are.
- if you've set your device to reduce motion, the list on the memories view now keeps your place when you make the window narrower. before, in some browsers, it could jump.

## [2.0.122] - 2026-12-26

### Changed

- on the entities view, a note in two facets now counts once in the list, just as it does when you open the name. before, the count could drop when you opened it.
- on the stats view, the charts now explain what they count, including how overlapping audio and screen time add up. the settings view makes it clearer that muting a facet keeps your past moments and notes.
- on linux, a new journal now keeps running after you log out, and starts when the computer does. before, it stopped when you logged out, and after a restart it stayed off until you logged in. a journal you already have doesn't change: `solstone journal service status` says if yours stops when you log out, and how to keep it running. if your home folder is encrypted and opens when you log in, your journal still stops when you log out, and that command doesn't say so.
- on the suggestions view, a suggestion you answer now stays where it is until you open the view again, and says what you chose. before, the next one moved up under your finger, so a second tap could answer it by mistake.
- on the search view, a result from an entry on the memories view now opens that entry, with "open in memories", and says what time it's from when your journal knows it. before, many said only the day and had no link.
- on the search view, a result now shows the part of the entry your words are in. before, a long one showed only its beginning, so your words could be missing. when your journal wrote exactly the same thing twice about one entry, it's now shown once.
- on the map view, a photo taken during a visit is now counted in that visit, on the day, the week and the place's own page. the other photos you took at one spot in a day share one row. before, each photo was listed as a visit of its own.
- on the map view, each visit on a place's page now says when you arrived and how long you stayed, such as "2 hr 5 min", instead of when you left.
- the items view now opens on the kind of item that's newest, such as photos or transcripts. before, it opened on documents whenever you had any.
- on the sources view, tap photos, screenshots or audio under a device to open that list on the items view, with what came from your other devices too. devices that haven't added anything are now a list of names.
- on the items view, a screenshot from one of your devices is now named by its description, and the whole description shows when you open it. until your journal has described it, it goes by its time. before, it was named by the first words on the screen. you can still search for those words.
- on the sources view, under photos, the question before you move photos to trash is shorter, and the rest is under "what else changes".
- on the sources view, under photos, times now read like the rest of the dashboard, such as "7:24 PM". on the items view, photos and screenshots with a title now show their time too.
- on the speakers view, naming a line of a recording now opens a small search. the people already named in that recording come first, and a few letters find anyone else. before, it was one long menu of everyone in your journal.
- on the suggestions view, each question under "names to clarify" now asks about up to ten names, the closest matches first, with the answers right under them. "none of these" answers only for the names in that question. before, one question could list dozens.
- on the entities view, a person's voice samples now come newest first, with the day, the time and the device if your journal knows it. a line your journal had saved twice is listed once, and removing it removes both.
- on the entities view, the "with you" line in a person's connections now gives a count of entries and the latest day. before, it said "moments together", even when an entry only said you work together.
- on the entities view, hiding, deleting or moving someone no longer calls them "it", and keeping an entity out of a facet is called "keep out". before, some places said "detach".

### Fixed

- security fix: if you left anything out of a shared experience and your journal then wrote that experience again, a moment you'd left out could still go to the people you shared with, or the new words could give away what you'd left out. that could happen after you added or removed an activity, deleted a recording, recovered one from the trash, or let your journal rewrite your words. now, when you've left anything out, what your journal writes into the experience waits until you've looked at it. to look, open the experience on the experiences view and choose "review" beside the person or group, then save.
- what you left out before this update stays out too. if you left something out and your journal may already have sent something you hadn't seen, your journal takes the moments, title and summary it wrote, and the people and places, out of what you shared soon after this update, and asks you to review them. if a share says "sign in again", it waits until you do. a copy someone already has can stay with them.
- security fix: if you left anything out of a shared experience and your share includes its activities, a new heading your journal put on one of them went to the people you shared with without your review, and it could name someone you'd left out. that could happen after you changed the activity's description, or when a later recording made the activity longer or joined it with another. now the activity goes with only its times until you've looked at the new heading. if you shared it before this update, the headings of all its activities are taken out soon after you update, until you've looked. if a share says "sign in again", it waits until you do. a copy someone already has can stay with them.
- security fix: if you shared an experience with nothing left out, and hid one of its activities before or after, what your journal wrote into that experience later could still tell people what you'd hidden. now anything your journal writes into it while an activity is hidden waits for your review. a new heading on another activity waits too. your own edits still go right away. this update doesn't take back what already went. if some of it should come out, edit the experience. a copy someone already has can stay with them.
- security fix: on the imports view, if another journal took over the address you were using, files you added after that could go into that journal, and so could the rest of several you were already adding. now nothing more is sent, and once your own journal is back, you can add them again. a journal with this update also turns away a file meant for a journal with a different mark, and keeps none of it. a file already on its way can still reach a journal without this update. this update doesn't remove a file that went to another journal before.
- security fix: if you switched to another journal, or another one took over the address you were using, a page you still had open could go on showing the first one, and send the other what you searched for, changed or typed there. now the page opens the today view in the other journal once it notices, if both journals have a mark. what you do on the page before that can still go to the other journal, and so can a search you reload or go back to. this update doesn't remove anything that went to another journal before.
- security fix: when you shared an experience, each photo's description went with it without being shown beside the photo, even when it named someone you'd left out. when your journal rewrote a description later, that went out too. now the share screen shows each description, and tells you when someone or somewhere you left out is named in one. a description goes only if you were shown it.
- if you've already shared an experience with photos, your journal takes their descriptions out of what you shared soon after this update. if a share says "sign in again", it waits until you do. a copy someone already has can stay with them. to send the descriptions again, choose "change" beside each person or group, then save.
- on the entities view, a note you add from a person's page is now always saved to that person, and so is one you add for them in the terminal. before, if someone else in the same facet had the same name, it could be saved to them instead. if two people in one of your facets share a name, check that their notes are where you meant them to be.
- on the entities view, you can now add someone to a facet from their page when someone else in your journal has the same name. before, your journal could refuse, or add the other person instead.
- on the thinking view, the headings under "show the numbers" no longer switch to English when you change the time range.
- on the import view, the instructions, search box and categories now follow your browser's text size. when the columns in import history get too narrow, each import's details stack instead of splitting words across lines.
- when you've shared an experience, a photo your journal adds to it now waits for your review, even if you left nothing out. so does anything your journal was still writing when you shared it. what comes back when you recover a recording from the trash waits too, unless the experience is just as you last shared it. then it goes back by itself.
- when part of a shared experience was waiting for your review and you deleted a recording the experience drew on, what you shared kept its old start and end times, which could show when that recording was made. now the times change right away. if this already happened, they change once you've reviewed what's waiting.
- if you connected your mail with the IMAP option, your journal could remove its copy of an email you still had. this happened on some mail servers, such as Stalwart, when you moved an email to your junk or drafts folder. it could also happen to an email you hadn't moved, after a new message joined its conversation to another. now your journal keeps its copy when your server can't show the email is gone. this doesn't bring back a copy your journal already removed.
- on Stalwart, an email you moved to your mail's trash could stay in your journal for an hour or more. now it leaves on the next sync. thanks @dvanduzer for the retest (#439).
- if you connected your mail with the IMAP option and moved or deleted certain emails, every email sync after that could fail. now sync carries on.
- on the share screen, "see the record itself" now shows what goes, including your time zone and when you shared it. before, it left those out. the screen also no longer says a person's Atmosphere handle goes with their name. the handle never went.
- on the map view, some photos showed a different time than in the memories view. the map now uses the time zone saved with the photo when the device leaves it out. week headings and day links for other years now show the year. on a phone, the time difference from UTC stays together on one line.
- when you hide a person or project, search now leaves out their saved notes and detections right away. before, you or a connected agent could still find them while search caught up. an agent could also open an earlier result. mentions in other entries stay as they were.
- when you hide an experience, it now leaves search and the count of results right away. the activities in it stay in search.
- on the search view, an experience now shows its time beside the facet. before, two dates and times ran into the story.
- on a mac or linux computer, your journal could stop thinking, and stop its other background work, until you restarted it. this could happen when one of its tasks ended but left something running. now everything else carries on, and only that kind of task waits until what was left has ended.
- if your journal has a briefing it wrote long ago, it could write that briefing again and replace it when it had something else to finish for the same day. now a past briefing stays as it is, unless you change something from that day or ask for it again.
- if your journal updated its list of possible duplicates while it was reviewing the people and projects in a day, it could put the review off until the next day. then it waited for you to choose "try again" on the status view. now it does the review the next day by itself. if one is already waiting, your journal does it after you update.
- in the solstone app, the words around a glow could still include a place you'd hidden on the map view, or a person you'd hidden or blocked. now your journal leaves them out the next time the app gets its words.
- on linux, if your journal starts before you log in at the computer itself, it now finds your amd or intel GPU once you do. until then, on some systems such as Ubuntu, a local model waits and transcription runs on your CPU. before, both stayed that way until your journal restarted.
- if a recording was deleted while you were editing an experience that drew on it, saving could put its words back. saving could also replace a newer edit you'd made in another window. now your journal doesn't save over words that changed while you were editing. it tells you, and what you wrote stays in the form so you can copy it.
- if you hid an activity and then deleted a different recording from the same day, an experience made from the hidden activity could go too. now it stays.
- if you set an experience's places in the terminal, your journal replaced them the next time it wrote that experience again. now they stay, and if you cleared them, they stay cleared. places it already replaced don't come back by themselves.
- on the experiences view, a photo your journal couldn't describe no longer shows the reason as its description, and words read off a photo no longer start with a "visible text" label.
- on the entities view, the list no longer shows a dot for a facet you muted.
- if your journal has years of photos from your iphone or ipad, the photo count on the sources view can now appear sooner.
- when your briefing says what it left out, that line is now in the same language as the rest of it. before, it was always in English.
- when you chose what an agent may read, "social media" was described as public posts from Bluesky and Atmosphere. it also covers posts and other activity you bring in from Facebook, since 2.0.119, and from LinkedIn, since 2.0.120, including posts that weren't public. now the description says so, and says it covers any social media you add later. what your agents can read hasn't changed. if you turned on social media for an agent and don't want it to read those, turn it off for that agent on the agents view. summaries and entities that draw on them follow their own permissions.
- on a tablet held sideways, the last views in the side rail could be cut off with nothing to show there were more. the bottom of the rail is now shaded while there's more below, and on some tablets the rows are closer together.
- on the items view, a transcript's preview no longer repeats its title. it goes on from where the title stops.
- on the map view, a place you've been to in more than one year now says the year at both ends, such as "April 2024 to December 2026".
- on the entities view, you can open either name in a pair of possible duplicates before you decide whether to merge them. go back to the list and the pairs you checked stay checked. when you sort the list by name, the old order no longer reappears while you wait.
- with confidential processing, when the service answers that it's too busy to transcribe a recording, your journal now keeps trying, at least five minutes apart. before, it gave up on the recording after three busy answers. other failures still count toward that limit. while a recording waits, your journal doesn't finish thinking about the day it's from. a recording it already gave up on gets one try each time you choose "try again" on the status view.
- if a page times out, choose "show details" to see how long it waited and whether the answer ever started.
- on a phone, the search box and sort menu for known voices now sit together. on the activities and experiences views, you can see a full photo without leaving the dashboard.
- an experience can draw on several recordings. if you deleted or erased one of them and then recovered another from the trash, the experience could show words from the first one again, in its title, summary or moments. now what came only from that recording stays out.
- when you look for a view, a source, or a person or other entity by name, you can now leave out the accents: "jose" finds "José", and "coeur" finds "cœur".
- under trash on the settings view, the removal history now names the view where something was deleted, such as "deleted in the body view". before, it said "deleted in body".
- on the backup view, if files didn't come back when your journal was restored and it can't tell why, your journal now says to keep your backup's storage until someone has helped you look for them. before, the message could read as if asking for help was enough.
- the link to quiet notifications in settings now tells you when nothing was held back. switching to unread clears a read notification from the right pane. support no longer points you to a "report this" button beside every error.
- when you restore your journal from a backup, it can set aside a file it can't match to a recording. if you then erased the recording that file came from and chose to remove it from your backups too, a copy stayed in them, and your journal said it was part of something you'd kept. from now on that copy is removed as well. if your journal can't tell that a copy came from that recording, that copy stays, and the removal history says some backups still hold it. one left by an earlier erase may still be there.
- if you used media offload and erased one original with "also remove it from your backups", your journal could remove the backup copy of a different file that had the same name in that recording, even if it was the only copy left. now it removes a copy only when it can tell that it's the file you erased. when it can't tell, that copy stays, and the removal history says some backups still hold it.
- after you erased one of several originals that media offload had copied together, and removed it from your backups too, your journal couldn't check the copies of the others, so approving them on the originals view failed. now it works.
- if your journal couldn't read something in your trash, erasing the recording it came from and removing that recording from your backups also took the backup's copy of what was in the trash. now that copy stays, and the removal history says some backups still hold it.
- if you used media offload and moved an original to the trash while it was waiting for your answer on the originals view, restoring your media brought it back from your backup, even after you'd erased it. you couldn't turn off and delete your backup until it was back. now one you moved to the trash or erased stays gone, unless its copy was made before this version, or your journal has since been restored from a backup or moved to another computer. originals you approved for offload still come back when you restore.
- if something you'd offloaded was no longer in your backup, your journal told you to restore everything before you could turn off and delete your backup, and that could never finish. now a journal on a computer checks your backup first, and what it can tell is gone doesn't stop you. anything that's only in an earlier backup destination still does.
- if two Daylio imports had notes from the same few minutes, and you deleted both and then erased one, recovering the other could get stuck partway. now its notes come back. if a recovery is already stuck, it finishes on its own after you update.
- recovering a stretch of time with several Daylio notes in it could get stuck before any of the notes came back. now they all come back. if a recovery is already stuck, it finishes on its own after you update.
- if a Daylio import stopped partway and you then recovered a stretch of time with Daylio notes in it, each could wait for the other, and neither finished. now, the next time you import from Daylio, the stopped import finishes first and then the recovery does. if you were adding a new file, add it again after that.
- your journal keeps Daylio notes from the same few minutes together as one entry, even from different imports. if its record of one of those notes was damaged, deleting or recovering another import could remove that note's words from the entry. now recovering keeps every word, and deleting stops before anything moves. when your journal can tell which entry it is, it tells you the entry's day and time. you can delete that entry, and its words go to the trash with it.
- if you deleted a Daylio import right after bringing it in and then imported it again, every Daylio import, delete and recovery after that could fail. now they go through, and if your journal was already stuck this way, your next Daylio import clears it. other files imported again this way could come in with something missing, and your journal didn't say so. now that's fixed.
- on the activities view, opening an activity from the keyboard now takes you into it, and escape takes you back to the one you came from. before, tab started again at the first activity of the day.
- on the memories view, a terminal entry's preview now shows the first line that's new in that entry. before, many of them showed the same line, such as a row of tabs.
- on the memories view, wide terminal output now keeps its lines whole and scrolls sideways, so its columns stay lined up. "list", "previews" and "hours" also stay where they are when you switch between them.
- on the experiences view, an experience could show an end time that was too early when something shorter, such as a photo, started partway through it. now it ends when everything in it has ended. one your journal already made may still show the earlier time.
- on the experiences view, the link from a moment to its activity now fits on one line, starting with the time, and opens at the activity's title.
- on the stats view, the facets chart now uses your facets' own colors, and a large disk usage number stays inside its card.
- in "your week", "activities on this day" now has an arrow to show that it opens.
- if your journal stopped partway through recovering or erasing a stretch of time, only part of it could come back or be erased. now it finishes the whole stretch, and an erase keeps your "also remove it from your backups" choice. if this already happened to you, what it didn't get to stayed in the trash. if it's still there, recover or erase it before the date beside it.
- when you recovered several things from the trash at once and two of them had the same place in your journal, like two facets with the same name, the second replaced the first, and the first was gone for good. now the first comes back and the other stays in the trash. you can still recover that one on its own, in place of the first.
- if something new had taken the place of a thing in the trash since you opened the list, recovering that thing replaced it without asking. now your journal asks first.
- if something moved to the trash while your journal was asking you to confirm "empty trash", it was erased too, even though it wasn't on your list. now only what was on the list is erased.
- if you deleted something that came in from an app or device, something new came in for the same few minutes, and you then recovered the deleted one, your journal could refuse anything more from that app or device. now new things keep coming in. if this already happened to you, this update doesn't repair it.
- if you deleted several recordings one experience drew on and then recovered them, the experience could end up with only part of its activities. now, when you recover them, every activity comes back, and your own changes stay. if an experience is already missing some, you can add them on the experiences view.
- an experience with no title showed a blank name in "your week" and in an activity's details on the activities view. now both show the name of its facet.
- when you erase a segment, an import or a stretch of time, the memories, imports and settings views now check the trash for its originals, and tell you what's erased with it and what stays. before, the imports view didn't mention originals in the trash, and the other two could say damaged originals were erased when they stayed in the trash until their erase date. if you tick "also remove it from your backups", you're now told when that includes copies of the damaged originals from before they went to the trash. before, erasing a stretch could say a segment already in the trash would stay there, when it was erased along with its import.
- on the speakers view, if your journal looked for unnamed voices again just as you named or dismissed one, your choice could go to a different voice. now your journal first checks that it's still the voice you were shown. if it isn't, nothing changes and you're told.
- on the speakers view, undoing a name could say it had restored only part of a voice when all of it was back. that's fixed.
- on the status view, you couldn't move a damaged PDF or office document to the trash. now you can, and you can recover it from there until its erase date. an empty CSV, TSV or HTML file is no longer listed as damaged just for being empty, because an export can be empty.
- on the status view, if you'd replaced a damaged original with a good copy, "move original file to the trash" could still move the good copy until your journal's next check. now your journal checks the file again when you press the button, and moves it only if it's damaged.
- in Burmese, a heading that takes more than one line now has clear space between its lines. before, the marks under one line could run into the marks above the next.
- on a phone, in Burmese, the marks above and below the letters in the bar at the bottom are no longer cut off.
- on a tablet or in a narrow window, an activity you open on the activities view now has a close button, the list behind it is dimmed, and a tap outside closes it. before, only the back button or the escape key did, and with nothing open, a strip of the empty panel covered the last row.
- in dark mode, marks that were drawn nearly black now show: a dark facet's bars on the stats view, its dot on the entities view and in "your week", and the voice quality dots on the speakers view. before, those dots read backwards, with the filled ones darker than the empty ones.
- in dark mode, the map view's zoom buttons are no longer bright white, and the share screen no longer has a pale glow around it. hints inside empty fields are easier to read.
- in dark mode, the folder you chose on the entities view now stands out, and an item in the side rail changes shade as you press it.
- on the memories view, dragging from the side rail or the edge of the screen could slide an open entry away and leave the page blank. now it stays put.
- on the items view, opening a recording in the memories view now shows what was said. before, it could open on a description of your screen.
- until its story is written, an experience can have a title taken from one of its activities. that title now ends at a sentence or a comma where it can. before, it stopped after eight words, sometimes in the middle of a name.
- on the map view, a day's photos are now on one card with the total. before, photos from two libraries made two cards.
- when you edit an activity, the note above the form now says which of your changes carry over to overlapping activities in other facets. before, it read as if all of them did.
- on the today view, today's activities now stay up to date with the summary above them when you leave the page open. before, the summary could be about your afternoon while the list still stopped at your morning.
- on the today view, a page left open past midnight now starts over, as if you'd just opened it. before, last night's activities could stay there under the new day's date.
- when you go back to the today view, it now shows the day you'd chosen, today or yesterday. before, it started over.
- the today view now opens on today as soon as today has a summary. before, it could open on yesterday until your journal had audio or an activity from today.
- when you come back to a today view you left open, it now says "checking…" until your journal answers. before, it could warn you for a moment that something was unavailable when nothing was wrong.
- when the today view can't reach your journal, it now says so in one line, with the last time it could. before, that one problem showed as three separate warnings.
- on the today view, when nothing from today is written up yet, one line now says so. before, it could say so twice, and could say you needed audio when you didn't.
- on the today view, the times, icons and words in a list of activities now line up.
- on the notifications view, the link in a weekly notification now says where it goes: "open the week page". before, it said "open in today".
- some pictures and videos from your Bluesky posts never came in. now they do, and the ones still waiting come in over the next checks. if one hasn't come in for a day, the sources view now says so under Bluesky, and your journal keeps trying.
- on the memories view, a photo from your photo library now opens on the photo. before, it opened on a "screen" tab with an "analyze now" button, as if the photo still had to be read.
- on the sources view, photos and photo folders now say that your journal keeps a small copy of each photo, so if you delete the original, only the small copy is left. a folder where you chose to keep originals doesn't say so.
- experiences your journal had made could disappear from a day, for one facet, if a file it uses to look for them was damaged. now they stay. if this already happened to you, this update doesn't bring them back.
- in the terminal, `solstone journal experiences recompose` could save an incomplete answer from the model, and the experience could lose its moments, its places or both. `solstone journal experiences detect --compose` could leave a new one without a summary. now an incomplete answer isn't saved. if this already happened to one, use `recompose` on it to have it written again.
- on the items view, words read in a photo from your photo library or a photo folder now have their own heading, "text in the photo". before, they ran on from the description behind a "visible text" label.
- on the items view, a long file name no longer runs past the edge.
- in the terminal, `solstone journal doctor` could say your journal can't read a day when notes or other files from a synced folder came in a few minutes apart. nothing was missing from your journal. that day no longer shows as a problem.
- on the speakers view, when you name a voice, each sample now plays the words that voice said, with those words beside it. before, it played from the start of the recording, often long before the voice came in.
- on the speakers view, a recording with names on its lines now lists those people and how many lines each has. before, it could say "no speakers found".
- on the entities view, "open recording" beside a voice sample now opens the recording at that line, ready to play from it. before, it opened at the top.
- on the entities view, going back or reloading now returns you to the tab of a person's page you were on, and in voice samples to the row you left. before, it opened their notes.
- on the entities view, "last spoke or met" now counts recordings of a person's voice too, however long ago. before, it could miss a later day, and it showed nothing after 90 days.
- in the terminal, `solstone journal describe` and `solstone journal depict` now check that the file you name is the right kind before they change anything. before, giving them another file from a recording, such as its transcript or its sound, could replace that recording's transcript or the log your journal keeps for it. if this already happened to you, this update doesn't repair it.
- in the terminal, if you moved a recording with `solstone journal segment move`, new recordings from the same device could stop coming in. now they keep coming. if yours stopped this way, move that recording back to where it was.
- in the terminal, `solstone journal segment move` no longer moves a recording with originals you offloaded to your backup, because the move cut the recording off from them. the command tells you how to bring them back first. if you already moved one, get help at support.solstone.app, and leave your backup as it is until then: don't turn it off or change its destination.
- in the terminal, `solstone journal segment move` no longer moves a glow to a new place, because a glow you moved stopped showing as one. if you moved one, move it back to where it was.
- when your journal finished recognizing the text in a screenshot, search could lose the folder activity from the same few minutes. now it finds both. if this already happened to you, this update doesn't repair it.
- on a mac, if you type with an input method, such as pinyin for Chinese, pressing enter while a word is still being typed no longer saves or sends the field. before, a name or a rule you were changing on the settings view could be saved half-typed. pressing escape to drop a word no longer closes the field either.
- on the backup view, on the share screen and in setup, headings and buttons now keep the capital letters your language needs, such as German nouns. a person's name in a heading keeps its capitals too.
- in the journal app on windows, you can now see all of the setup page with your journal's mark. before, the top of the page was cut off at the size the window opens at, and scrolling couldn't reach it.
- in the journal app on windows, in a narrow window, "continue" now stays on the right while downloads run. before, it moved to the left.
- in the journal app on windows, sizes now use your language's decimal mark, such as 2,0 GB in German.
- in the journal app on windows, with your PC's text size at its largest, you can now reach every button in setup. before, when downloads failed, the last button could be out of reach.
- in the terminal, `solstone journal grab` now finds older screen recordings, from before your journal kept a folder for each source. they're listed under `_default`. before, it left them out. and it no longer says a folder isn't there when it can't open it.
- on your computer, the check your journal makes every five minutes no longer wakes the built-in model, or keeps it from going to sleep, when it finds nothing to do.
- you can now give a facet a name in any script, such as 仕事, 직장 or 工作, when you add it or when you accept one your journal suggests. before, your journal said names like these didn't start with a letter.
- when you add an activity to a facet, it's now saved whatever script its name is in. before, once a facet had one activity named only in a script such as Chinese, Korean or Thai, the next one named that way wasn't saved, and nothing said so. if one is missing, add it again.
- short names in Chinese, Japanese and other writing without spaces, such as 王小明 or 佐々木, are now kept when your journal notes who and what came up. before, a name of three characters was left out unless it stood on its own.
- quotes in Chinese, Japanese, Thai and Burmese now show under "topics" on the memories view and, when you said them, under "said by you" in "your week". before, most were left out. "said by you" now also keeps quotes in languages that mark them with « » or „ “. this applies to what your journal writes from now on.
- in the terminal, `solstone journal sense --reprocess` with `audio` or `screen` now keeps a transcript or description when its original is gone. before, it deleted them, and your journal couldn't make them again. add `--unfinished` to finish only what has no words or description yet.
- on the memories view, when a recording held two sound files, such as your microphone and your computer's sound, and your journal had finished only one, it said the audio was done and wouldn't let you start the other. now the recording says it's pending until both are done, and the audio tab has "analyze now" above the words you already have. a recording with two screen videos works the same way.
- on the memories view, "analyze now" and "try again" for a recording's audio or screen now do only the part that has no result yet, and keep the rest.
- on the memories view, sound you're playing no longer stops when your journal finishes with that recording.
- on the memories view, when a recording has more than one sound file, or more than one screen file, and your journal can't finish one of them, it now says so above the words or screens it does have. before, the recording showed them as if nothing was missing.
- in the dashboard and in `solstone journal check`, more counts, sizes and other figures are now written the way your language writes them, such as 6.412 steps and 3,4 GB in German. before, they were written as in English.
- on the speakers view, "last in your journal" now shows the day and time, in your language. before, it read "405d ago" in every language.
- on the items view, a file's type, such as text or audio, is now in your language. before, it was in English.
- on the search view, a result that's an entity or an experience now says so in your language. before, it said so in English.
- in the dashboard, more of the words for where something came from, such as "your phone · screen" or "Evernote · imported", are now in your language. before, they were in English.
- on the today view, the line about your journal's last update now counts in days once it's two days old. before, it could say "8,617 hours ago".
- on the status view, when no integrity check has run yet, it no longer shows a date from 1970.
- on the experiences view on a phone, the button that makes an experience from a day's activities now fits its card in every language. before, in German it ran off the screen.

## [2.0.121] - 2026-12-25

### Added

- on the memories view, you can now delete entries. open one to delete it, or choose "select" under the list to delete several at once. to delete a stretch of time, press the time above the list and choose "delete a stretch of time". when you delete, "move to trash" keeps what you deleted recoverable until it's erased, and "erase now" doesn't.

### Changed

- agents you connect are now told that a tile they suggest is saved in your journal. before, they weren't told, and an agent you'd asked not to save anything there could suggest a tile and tell you it hadn't written to your journal.
- the memories view now takes the place of the transcripts view. links to a day or an entry on the transcripts view now open it on the memories view. if transcripts was pinned to your side rail, memories is pinned where it was. if you had unpinned transcripts, memories is added to your pins unless it was already there, and you can unpin it.
- the switch between "everything", "transcripts" and "messages" isn't on the memories view, and neither is the one between "writing only" and "reactions" for Bluesky. choose a source at the top of the memories view to see only what came from it.
- on the memories view, a day you pick from the calendar now opens on its hours, so you see the whole day first. today opens on the current hour, and a line marks the time now.
- if there's nothing in your journal yet, the memories view now says so, and links to the sources view if no device is paired.
- on the items view, closing a photo, a screenshot or a file now returns you to it in the list, with everything you'd loaded still there, and so does going back. before, closing could leave you at the top, and going back left the view.
- on the items view, a photo or screenshot now shows up to two lines of its title, and says where it's from only when the list mixes sources. the text found in a screenshot is in a section you can open, called "text in this screenshot".
- on the tiles view, the message after you press a button now shows at the bottom of the window, wherever you've scrolled. before, it appeared above your tiles and pushed them down.
- on the suggestions view, a name with one possible match is now a yes or no question.
- on the suggestions view, each group of your journal's own suggestions now shows its 20 strongest first, with "show more" for the rest. the total at the top of the view is gone. nothing breaks if you never answer them.
- on the suggestions view, a suggested facet now leaves the list after 60 days with nothing new behind it, and can return if it comes up again. each moment behind it now shows the title of its activity, when there is one.
- on the imports view on a phone, each app or export is now one row, and a line at the top shows how many imports you have and takes you to them.
- on the imports view, opening an import now starts with its file and how much came in. the rest is under "details".
- on the status view, facet folders that aren't in your settings are now behind one line you can open. if a folder is named like a facet you use, apart from capitals, spaces or punctuation, you can move its activities there.
- on the settings view, the facets you use now come before the muted ones, and "add a facet" is at the top of the list. on a phone, each facet's description takes two lines at most.
- on the settings view, "log retention" is now called "erase older logs automatically". the switch does the same as before.
- the filter on the more view now finds views by more everyday words, such as "wifi", "password" and "language".
- on the entities view, the arrows that turn the page are now under the list as well as above it.
- on the entities view, the two cards above the list, about names that look like an ID and possible duplicates, are gone. they appeared a few seconds late and pushed the list down. both are still in the links, as "look like an ID" and "possible duplicates".
- on the search view, only the whole words you searched for are now highlighted. before, searching for "art" also highlighted part of "start". if your word has four or more letters and an entry has only longer words that begin with it, their beginnings are highlighted.
- on the today view, "how this was written" now shows the words your journal wrote. before, it could say nothing was saved when your journal had kept them. the run log and the instructions are under "technical details".
- on the map view, each stop in a day now shows the place, its times and, when both ends are known, how long you were there. if more than one device reported that day, it says which ones were there. the rest is under "details".
- a week now starts on sunday everywhere, including the "requests this week" count on the agents view and searches for "this week" or "last week".
- a stretch of time is now written the same way on the memories, activities, experiences, speakers and map views and in "your week", like "7:06–7:11 AM".
- in "your week", pressing a day in the row at the top now takes you down to that day on the page, if it has activities or experiences listed further down.
- on the experiences view on a phone, opening an experience or starting a new one now shows only "back to list" above it.
- on the memories view, opening an entry that only holds a location now shows the name of the place.

### Fixed

- security fix: if a line in your body data was damaged, an agent with the body permission could get everything on that line, including things you hadn't let it see: a workout's exact coordinates, cycle and pregnancy details, or part of a night or workout from a day you'd hidden. your journal can't tell whether that happened. now agents don't get damaged lines at all. the lines stay in your journal.
- security fix: two facets in your journal could have the same id, for example if you'd copied a facet's folder by hand. an agent you'd let see only one of them could then also get things from the other, such as its people and activities. that agent's activity on the agents view may show whether it did. now it gets nothing from either until their ids are different.
- on the originals view, if you selected several items and the same original was in more than one of them, the message before you delete counted it more than once. it could say the original would move to the trash, where you could recover it, when it would be deleted without going there, leaving only the copy in your backup. now it counts each original once, and says how many move to the trash and how many are deleted.
- your journal could ask your iphone or ipad for a photo it already had. that's fixed.
- on windows, speaker names could be missing from a transcript when a recording had more than one audio source. that's fixed.
- some links to Obsidian notes opened in the memories view without showing the text. now you can read the note there.
- if you'd picked a speech engine on the settings view and used confidential processing, the thinking view said your audio was transcribed on the service. it was transcribed on your journal's computer. now both views show where your audio is transcribed, and you can change it on either one. where it's transcribed stays the same unless you change it.
- when you erased an import, an entity, or something on the transcripts view, the "also remove it from your backups" box could go back to your usual setting while the details were still loading. what you erased could then stay in your backups when you wanted it removed, or be removed when you wanted it kept. now the box stays as you set it.
- when you set up a journal from a backup and chose an older one, pressing "show older backups" changed your choice back to the latest. if you didn't notice, the latest backup was restored instead of the one you chose. now your choice stays.
- if you'd set a PIN, a voice sample on the speakers or entities view kept playing after the PIN screen came up, and one still loading could start behind it. now the sample stops, and nothing plays again until you press play.
- when you connect an agent again, "current access" now says when audio clips, screenshots, profile pics, or cycle and pregnancy details are on. before, it left them out. it also shows only what the agent has now. before, it could show choices you hadn't saved yet, or "everyday" access for an agent that had none.
- if you let an agent see entities before profile pics had their own setting, connecting it again without changing anything turned its profile pics off. now they stay on unless you turn them off. if that already happened, turn them back on for that agent on the agents view.
- if agents reach your journal through your own domain, a slow answer to your journal's DNS check could close your journal's address for a few seconds and drop their connections, as often as once a minute. now the address stays open while your journal waits for the answer.
- in the steps for solstone.me or your own domain, the agents view said the certificate's key never leaves your journal's computer. that isn't true if you use encrypted backup or export your journal, because both include the key. the view no longer says it.
- you couldn't delete one segment from a Day One import unless it was the only one. now you can delete, recover or erase it on its own.
- some characters were missing from imported Evernote notes, such as `&`, `<`, `>`, and some apostrophes, accented letters and spaces, so words could run together. imports now keep them. to correct the text of notes already in your journal, export the notebook from Evernote again and import the new file. notes you deleted or erased come back with it. your journal adds the corrected words to each note as an edit. if only the title is wrong, it isn't corrected.
- when you imported a second export of your ChatGPT, Claude or Gemini chats, it could replace messages the first one had brought in from the same few minutes. now your journal keeps the messages from both. if the two exports have different words for the same message, you'll see both. to get back messages that were replaced, delete the earlier import, then import its file again. anything else you'd deleted from it comes back too.
- after you deleted part of a calendar, chat, Evernote or Apple Notes import, adding the same file again to bring it back could stop with a message that the import had already started. now it imports, and only the events, chats or notes you deleted come back. adding the same Strava export again works too.
- when a recording in an Apple Journal export couldn't be read, the import still counted it as brought in, and later exports skipped it. now the import says how many attachments couldn't be read, and your next export tries them again. to try recordings an earlier version missed, delete that import, then import its file again. anything else you'd deleted from it comes back too.
- when you recovered a whole Daylio import from the trash, your journal said the trash couldn't be changed, even though the notes were back. after that, you couldn't import from Daylio. now the recovery finishes. if one is already stuck, it finishes on its own after you update.
- when part of a recording from Apple Journal, Day One or Plaud couldn't be read, your journal kept the rest without saying which part was missing. from now on, the import says which part, what went wrong, and where to look for the original.
- if you deleted something a Day One or Apple Journal import brought in, and another import from the same app was running, that import could put it back. now it isn't moved to the trash, and your journal asks you to try again when the import is done.
- when you merged another journal into yours and both had something at the same time, deleting an import that came with the other journal could delete yours instead of its own. this is fixed for journals you merge from now on, except for audio archives, Daylio and some of the oldest imports: deleting one of those can still leave behind what it brought in, or delete yours.
- when you merged another journal into yours, the time zone for its Garmin records was left behind, so those records could be missing from your days. this is fixed for journals you merge from now on.
- if a merge of another journal stopped partway, for example because your journal's computer shut down, merging the same export again brought in the rest but didn't finish the days it had already reached. your journal could skip its daily thinking for them, and the calendar on the memories view could leave out what the merge brought. for merges that stop from now on, merging again finishes those days, and removes any half-copied recording the stopped merge left.
- importing a document could run forever when your journal couldn't save a file. now it stops and says so.
- when a note in Obsidian or a synced folder was removed and written again within moments, your journal could mark it as removed and miss the new text. now it keeps the change.
- if you changed an experience after deleting a recording it drew on, recovering that recording put the old version back over your changes. now the title, summary and moments you changed stay, and so do activities and moments you added.
- if a Garmin sync failed partway through bringing in your earlier history, the days it had read could be left out for good. now they're kept, and the next sync goes on from there. to fill days an earlier version left out, open a terminal on your journal's computer and run `solstone journal importer --sync garmin --save --date-from 2026-01-01` with your own date. it reads every day from that date to today, and any Garmin data you'd deleted from those days comes back too.
- after you deleted a Daylio import, importing its file again could fail, and so could every Daylio import after it. now it comes back. a Daylio import that stopped just before it finished no longer holds up the next one either.
- when two Daylio imports had notes from the same few minutes, the items view could list all of them under one import and none under the other. now each note is under the import that first brought it in, even if a later import changed it. if your journal can't tell which import a note came from, the note just says Daylio.
- an import of photos you chose from Google Takeout had a "browse by kind" link that opened an empty list. now the link isn't there. it's still on your other Takeout imports.
- each time Plaud didn't have a recording ready, your journal kept an empty import for it, and after enough tries that recording couldn't come in at all. a recording you'd already imported yourself could be downloaded again on every sync. now neither happens.
- importing the same text file again for the same time could leave a second copy, and deleting the import removed only one of them. now importing it again doesn't add a copy, unless a version before 2.0.85 brought it in.
- when you imported a recording again in the terminal with `--force`, or tried one again after part of it couldn't be read, deleting that import moved only the newest copy to the trash. when you import one again from now on, deleting the import moves every copy it made. if you'd already imported one again, deleting that import still leaves the earlier copy. to remove it too, delete it on the memories view.
- in French, Italian and Spanish, some lines about the trash said voice data you'd cleared had been erased, when you could still recover it. they now say it was removed.
- if you added two rules quickly on the settings view, under "what to leave out of screen descriptions", one of them could go missing. in 2.0.120, the second could run into the first in the box and stay unsaved, or be saved with it as one rule. your journal may not have left out what you meant it to. now each rule is saved by itself. if you've ever added rules one right after another, check your list for any that are missing or ran together.
- on the settings view, under "what to leave out of screen descriptions", saving a rule could remove another one you'd just added, or undo a change you'd just made to one. this could happen if the connection to your journal was slow or dropped while the first change was being saved, or if you'd made it on another device while the view was open here. now saving a rule leaves the others alone. check that your list has every rule you added, in the words you meant.
- a rule for screen descriptions that couldn't be saved could disappear, and the message didn't say which one it was. now it stays under the list until you leave the settings view, with the reason and a "try again" button.
- rules for screen descriptions can now be up to 200 characters in every language. before, rules in languages such as Chinese, Hindi or Thai were refused at about a third of that.
- when you changed a rule for screen descriptions, your journal's settings change logs kept the words of every rule, and you could find them there by searching your journal. now the logs keep only how many rules there are. you can still find the words in entries from before, until they're erased with your older logs. to do that sooner, use "erase older logs" on the settings view.
- on the settings view, pronouns that aren't in the list were cleared if you went into the pronouns field and out again. now they stay unless you change them.
- on the settings view, if you changed the instruction for a kind of screen on another device while the view was open here, going into its box and out again could put the old one back. now that saves nothing unless you change it.
- when Oura said your membership wasn't active, or that you had to sign in again, the sources view could go back to "connected" after a sync that couldn't reach Oura. now it says "needs attention" until Oura lets your journal back in.
- if you moved a Granola meeting to the trash in your journal, changed it in Granola and later recovered it, your journal could stop picking up changes to that meeting. now it catches up at the next check.
- in rare cases, hiding, merging or deleting a person on the entities view could act on someone else instead, or not go through. now it acts on the person you chose, and if your journal can't be sure who that is, nothing changes.
- a recording you deleted could come back as a moment behind a connection on the entities view, if your journal was still working on it when you deleted it. now it stays out.
- if your journal couldn't tell which facet a screen belonged to, because a facet's settings couldn't be read or two facets had the same id, search could miss what was new or changed. now search keeps up. those screens still stay out of connected agents' reach until the facet is fixed.
- on windows, after you left something out of your week, that week's page could still come up in search with it. now the page leaves search, as it does on mac and linux, and comes back if you undo. for a week you changed before this update, undo and leave it out again.
- some dates didn't fit their sentence, such as "you paused backup on today" or "your Garmin Personal API key expires on tomorrow". those lines now give the date.
- on the memories view, a photo from today that you have open no longer closes each time something new comes into your journal. what's new appears when you close the photo.
- in rare cases, something you'd edited or deleted could still come up in search by its old words. this could happen if you'd imported a calendar again after one of its events was cancelled. now the old words leave search when you edit or delete something. to clear old words from before this update, run `solstone journal indexer --reset --rescan-full`. it builds search again from your journal.
- when a connected agent looked back over a long stretch of a large journal, asking for one result per day with no search words, the search could stop before it reached the older months, and the same day could come back twice. now it reaches the oldest day, with each day once.
- if a file in your journal changed but kept its old date and time, the status view could say search was up to date when search still had the old version. now it checks the file's size too, and says search is catching up if that's different.
- media offload could stop when many originals were already waiting for your answer on the originals view. this happened most often on a mac, and trying again didn't help until you had answered some. now it carries on while they wait.
- on the agents view, when an agent looks for a person or topic by name, its activity now shows the name it asked for. before, the name was left out.
- when an agent that can see your places searched for one you'd been to very recently, it could get the place and still be told nothing matched, and the agents view said the same. now, when it gets a place, neither says nothing matched.
- on windows, when S3 storage refuses your storage key, your journal now says the destination rejected the credentials. before, it said the destination took too long to respond.
- on windows, if a check of your backup finds damage and then runs out of time, your journal now tells you about the damage, not only that the check couldn't finish.
- on the backup view, if restoring offloaded recordings stopped partway, for example because the disk was full, your journal could keep saying it was restoring. it then refused to delete, restore or offload anything until you restarted it. now it says what stopped the restore and what to do next, and you can usually go on without a restart.
- your journal could refuse to restore or offload recordings just because it was updating one of its own files at that moment. now it tries again before it refuses.
- if your journal was cut off while restoring or deleting a recording, for example because the power went out, you could no longer turn off and delete your backup until another restore, delete or offload had run. now, on a computer, your journal first clears what was left behind.
- on the settings view, "list originals to review" now goes by the date in your home time zone. before, it went by the date on your journal's computer, so when that computer wasn't set to your home time zone, the list could include an original a day early or leave out one that was due.
- on the originals view, if you chose "keep for now" for an original you had just deleted in another window, your journal said it stays and that nothing was deleted. now it says the original isn't on the list anymore.
- a screenshot could be titled with bits of the phone's status bar or a button, such as "ll". it's now titled with the first full phrase on the screen, or "screenshot" when there isn't one.
- on the imports view, finished imports from older versions no longer show a warning that something might be wrong with them.
- on the imports view, you can now delete an import that never started. before, there was no way to remove it.
- if one facet's name began with another's, such as work and work-home, the status and stats views could keep saying a day was still catching up after your journal had finished it. now both views count that day as finished.
- on the imports view, an import waiting for your review now keeps saying it's ready to review. before, it could change to "stalled" after ten minutes, and then look as if it were running.
- on the imports view, the number of imports waiting for your review now counts all of them, and the list at the top links to them. before, an older import could be missing from both.
- on the imports view, the "stalled" mark on an import with no news for ten minutes, and the button to check on it, no longer disappear at once.
- in French, German and Spanish, some sentences in your journal that ended in a short date or a time showed two periods at the end. now they show one.
- in search, a result from a saved Claude Code or Codex session now opens at the message that matched. before, it showed the matched text on the search page, with no link to the session.
- in search, when you filter Bluesky results, the "showing the top…" line under a day now counts only the results you see.
- in languages other than English, when some of the input for a daily briefing didn't fit, search now shows its headings and the note saying so in your language. before, they stayed in English.
- `solstone call journal agents` and `solstone call journal read` now find what was written about a segment when you name it with `--segment`. before, they said there was nothing for most segments. if more than one segment matches, they list the folders. choose one with `--stream`, or read a file in one with `solstone call journal read --path`.
- in 2.0.120, if your journal got thousands of photos from your iphone or ipad before you updated it to 2.0.104, the sources view could say "couldn't load status" for your photos. your journal could also keep its computer busy, and new photos could be slow to arrive. this is fixed.
- on the status view, a single day your journal couldn't read could replace the line that says how everything is. now that day is named under it. that could happen when work was set aside for a recording that's no longer in your journal. that work is now dropped.
- some lines said "this device" or "this computer" when they meant the computer your journal is on, which was wrong if you read them on your phone. now they say "your journal's computer".
- on a phone, the message that a view is opening covered the bar at the bottom. now it shows above it.
- on a phone, "apply" and "no icon (dot only)" could be out of sight below the icons when you picked a facet's icon. now they stay at the bottom of the window.
- on the items view, filtering a large journal by words could take many seconds for each word you tried. now it's much faster after the first word you try. the list also dims as soon as you type, so you can tell it doesn't match your new words yet.
- on the imports view, a long file name could push the other columns off the side of the table. now it wraps, and every column fits.
- in a large journal, the list on the entities view could take so long to open that it timed out. it now opens faster. entries with the same name also stay in the same order when you turn the page, so you don't see one twice and miss another.
- on the entities view, the year could be cut off when something was last mentioned in an earlier year. now it fits.
- on the year view of a large journal, the "threads" list could take up to half a minute to show, and sometimes didn't. now the page keeps waiting for it instead of giving up. when you come back later the same day, it usually shows at once, and updates in the background when something has changed.
- on the map view, town names on a day's map could print over each other. now the towns nearest to where you were keep their names, and the rest are dots until you zoom in.
- on the activities view, the total next to "all facets" could be lower than the number of activities shown. now it counts them all.
- on the network view, a device's page could keep an old time at the top, such as "last added 6 minutes ago", while its card in the list moved on. now both show the same time. a card that says "security update needed" keeps its time current too. and a warning that arrived while you were renaming a device could stay off its page after you cancelled. now it shows once you cancel.
- on the originals view, if you pressed "delete selected" and then changed which items were selected, confirming still deleted the ones you'd selected before. now the message asking you to confirm closes when your selection changes, and pressing "delete selected" again asks about what's selected now.
- once media offload had asked you about its first recordings, your journal stopped adding originals marked by your retention settings to the originals view, and "list originals to review" on the settings view failed. if you then changed those settings to keep everything, the ones already listed stayed there. now both work again, and if you choose to keep everything, the next daily check takes the marked ones off.
- if a deletion stopped partway and you chose "finish them", your journal could finish it but keep saying it didn't finish. for a whole recording, it could also leave the deletion out of the removal history and still show the recording in search. this could happen once you'd used media offload. now "finish them" clears the line, adds the deletion to the history and takes the recording out of search, but a deletion that's already missing from the history isn't added.
- on the export view, if the connection to your journal was lost while a copy was saving, the page said the transfer would resume by itself. it didn't. now it tells you to choose "resume transfer" when the connection is back.

## [2.0.120] - 2026-12-24

2.0.120 isn't available on windows. on windows, your journal stays on 2.0.119 and gets these changes, including the windows ones below, in a later version.

### Added

- your journal now comes in Brazilian Portuguese. on a device set to Portuguese, you'll see it in the journal app on windows and mac, and in the `solstone` command in a mac or linux terminal set to Portuguese. your journal is in Portuguese too when you open it from either of those, or from the solstone app on android. under settings, you can choose português (Brasil) for your journal, and Português as your spoken language.
- you can now bring your Messenger chats into your journal from a Facebook export. on the imports view, choose Facebook, upload the ZIP, and choose how far back to go. your journal keeps who wrote what and the links sent with messages, and chats you never wrote in are left out. if you imported your posts before, importing that ZIP again doesn't add them twice. end-to-end encrypted messages, which are in a separate download from Messenger, don't come in. small copies of the pictures in your chats come in only if you choose them. videos and voice messages don't come in.
- you can now bring a LinkedIn export into your journal. on the imports view, choose LinkedIn and upload the ZIP you downloaded. your posts, comments, articles, recommendations and events go on the days they happened, and each connection goes on the day you connected. your profile, and any article the export doesn't date, go on the day of the export. on the page of someone in your journal with the same full name as a connection, you can see when you connected and, if your export includes it, where LinkedIn listed them working. if it's someone else with the same name, choose "not them". you review what was found before anything is added, and a later export adds only what's new. reactions, poll votes, follows, endorsements, finished courses, and jobs you applied for or saved are off unless you turn them on. messages come in from the chats you wrote in, each chat with who said what. the notes you sent with connection invitations come in too. you choose how far back the messages go. pictures, videos and files sent in messages don't come in. your journal deletes its copy of the ZIP once the import finishes. the one you downloaded can still have your messages in it, so delete it when you're done.
- when Facebook gives you your export as several ZIPs, you can now bring in small copies of the pictures from the ones that have only pictures and videos. on the imports view, start with the ZIP that has your posts or chats. if some pictures you chose may be in another ZIP, choose "add another ZIP" on the review, add the ZIPs with only pictures and videos one at a time, then start the import. posts you already brought in don't get pictures this way. before, a ZIP with only pictures was refused. videos still don't come in.
- if your journal has a leftover folder of activities it couldn't file, the status view now lists those activities and lets you move the ones you choose to a facet.
- when you bring a Facebook export into your journal, pictures that are only in your albums now come in too, as small copies. each one goes on the day it was added to Facebook, which can be later than the day it was taken. if you've already imported an export, importing its ZIP again, or a newer export, adds the album pictures without repeating anything you already have.

### Changed

- if you connected your mail with the IMAP option (not Gmail or Outlook), messages saved before this update now stay in your journal even if you delete them from your mailbox, and your journal can't fetch or retry their attachments.
- on the settings view, "redaction rules" are now called "what to leave out of screen descriptions", and say first that they don't remove text read from your screens, which can still hold passwords and other secrets. your rules work as before.
- when the connection to your journal drops, you can now keep reading the view you have open, unless you've set a PIN. before, a "reconnecting to your journal" box covered it within seconds, even if you were only reading. now the box comes up only when you press something that needs your journal, and you can cancel it.
- opening another view or another day now usually leaves the one you're on in place until the next one is ready, so if that one can't be opened you can try again from where you are.
- if a change you made didn't reach your journal, the view now says so. if your journal can't confirm a change went through, the view says that too. if making the change again could do it twice, it asks you first. before, a change could be called failed when it had already been made.
- on the entities view, once a glow with the front camera has taught your journal your face, you can pick your own profile pic from photos matched after that even without video meetings. profile pic prompts on your own page now address you directly instead of using your name.
- on the today view, "how this was written" now opens the run that wrote the paragraph, starting with what it read. older paragraphs still open the list of runs.
- on the thinking view, opening a run now shows just that run, with a link to all runs for that day.
- in "your week", the line under the dots now appears only when days are missing, and says which.
- on the tiles view in a browser, there's no longer an "open" button that couldn't open anything. the view says tiles open in the solstone app.
- on the map view, each place now shows its days, nights and months on one line, and one note explains how nights are counted.
- on the year view, the "threads" list now puts what appears on the most days first and folds away what appears on only one day.
- on the stats view, what's still waiting to be written up is now one line under "processing details" instead of a separate card.
- on the speakers view, each segment now takes two lines and uses the same clock as the rest of your journal. voice quality is one sentence, with the rest under "details".
- on the speakers view, voices without a name are now called "unnamed voices", and the calendar is labeled "segments to review".
- on the agents view, an agent's page no longer repeats in a paragraph what its checkboxes already say. refused and failed requests now stand out in the activity counts.
- on the settings view, each kind of screen under "vision" is now one line with a menu for how much it matters. select its name to see or change its instruction.
- on the settings view, the computer your journal lives on is now called "your journal's computer", so it's clear from any device.
- on the memories and transcripts views, times now use the same clock as the rest of your journal, 12 or 24 hours. a photo entry opens on its photos, and a terminal entry opens on what was in the terminal, with the rest under "technical details".
- on the memories view, picking a source now takes you to its nearest entry. each entry now counts once, in the hour it starts, and you can see place names without opening the hour.
- on the status view, the top line now waits for every check before it says "everything's working", the same words the today view uses.
- on the status view, the set-aside list now starts with what you can try again, and most technical detail is in one section you can open at the foot of the view.
- on the status view, folders your journal made when it couldn't file an activity are now listed as leftover folders, not as facets missing from your settings.
- on the experiences view, hiding an experience now tells you when its activities still show in search and to connected agents, with a link to them. an experience with no story now says so.
- on the network view, a device's card now lists each kind of thing it sent lately, with its own time, not only what was in its last upload.
- on the backup view, one line now says when your last backup finished and when the next one is due.
- on the export view, the size from the last count now stays, with its date, while your journal counts again.
- in Spanish, French, German and Italian, wording across your journal's views and in the terminal is corrected and reads more naturally. a few lines in Telugu, Burmese, Hindi and Simplified Chinese are corrected too.
- `solstone journal mcp permission show` now says whether a connection is paused or active, including one paused because it went unused for 30 days. before, it printed "evaluation: hold" or "evaluation: enforce".
- in the terminal, `solstone call profile` now uses the label `gone_quiet_days` for how many days you've been out of touch with someone. before, it was `gone_quiet_since`, which reads like a date. `--json` still says `gone_quiet_since`.

### Fixed

- this is a security fix. if you switched providers while a request was waiting for confidential processing, your journal could send that request to the new provider. your journal can't tell whether that happened. it now stops the request if the provider changes while it waits.
- this is a security fix. if you changed the address for your own model, the new service could receive the key you saved for the previous one. your journal can't tell whether that happened. your journal now clears the old key when you change the address.
- when you erased something and chose to remove it from your backups too, your journal could say it was gone, or that all that was left was a piece matching something you'd kept, while a whole copy stayed in your backup. this could happen to something a merge brought in, to an original you brought back from media offload and later deleted, or if media offload had been interrupted. now your journal finds those copies and removes them. if it has to leave one, it says so and why. something you erased before this update may still be in your backups, and your journal can't go back and check.
- when you turned off and deleted a backup in your own storage, your journal could say it was deleted while some or all of it was still there. this could happen if you turned it off during the first backup, if a scheduled backup came due while it was still deleting, or if you tried again after an earlier attempt was cut short. now it says deleted only once it has finished deleting. if you turned off and deleted a backup in your own storage before this update, some of it may still be there. to remove it, turn backup on again with the same storage, and if you're asked, use the backup that's there. then turn it off and delete it. if your recovery key can't open it, delete what's left of that backup yourself.
- if you used media offload before this update and some recordings may be only in your backup, don't turn off and delete that backup. if your journal has already lost its record of what offload moved and can't look through the backup, it may delete the backup without asking. if you had turned media offload off and your journal then lost its record of what offload had moved to your backup, turning off and deleting that backup could delete the only copy of those recordings. now your journal remembers that offload moved recordings there, and asks you before it deletes any that may be only there.
- turning off and deleting your backup could delete the only copy of a recording. this could happen if your journal had lost part of its record of what media offload copied there, if a recording had been replaced by a different version, or if one you'd brought back was gone again. now your journal looks through the backup first. if it finds recordings that may be only there, it says how many, and deletes nothing until you confirm.
- if you brought recordings back while your journal was making a backup, restoring that backup could leave some of them out without telling you. now the backup view shows them as kept only in your backup, so you can bring them back.
- during setup, if you were restoring from encrypted backup, operated by sol pbc, and chose "start a new journal instead" right after you approved the restore, your newest backup could be restored anyway. now nothing is restored unless you choose a backup.
- on windows, a backup made while you were restoring older originals couldn't include the ones that were already back. now it does.
- after you turned off confidential processing or switched to local thinking, the thinking and status views could go on showing the service you had just left, with the result of its last check. now they show what's chosen, or that nothing is, and a check of an earlier choice no longer shows. on the thinking view, a model on your own server now shows its full name.
- if you use confidential processing, `solstone journal brain status` in the terminal could give the time of an older check of thinking after a newer one had passed. it now gives the latest, and says "readiness checked", because that check doesn't always ask the model for an answer.
- in the terminal, `solstone call thinking providers show --human` called Google, OpenAI and Anthropic "ready" as soon as your journal had a key for them. it now says "key set".
- on the thinking view, after you pressed "try starting local again", the view could stop checking and keep showing the old failure while the built-in model was starting. now it follows the new try until the model is ready or has failed again. it also no longer shows a "cancel" or "try starting local again" button that can't do anything. if you cancel setup for the built-in model just as it finishes, it now shows that the model is installed. before, it offered to install it again.
- when you chose which emails to bring in, the estimate could show no attachments if your journal couldn't read the list of messages. it now asks you to try again.
- when you changed which kinds of email to bring in, the estimate could miss older messages. after you moved a sync's messages to the trash, the confirmation could show more messages than had actually moved.
- your journal could skip a photo after you marked it as a favorite or after one of your devices lost access to your photos. it could also get stuck importing a photo from Google Takeout that you'd already added from a folder.
- moving a message to another folder could remove it from your journal. when only a folder's name says it's your mail account's trash, your journal now checks twice, at least 55 minutes apart, before removing the message.
- if your mail server said one message was temporarily unavailable, that message could hold up the rest of the mailbox check. after several tries, your journal now checks the rest and comes back to that message later. this is for mail connected with the IMAP option, not Gmail or Outlook.
- switching mailboxes during a check could mix up which messages belonged to each mailbox.
- when you switched email accounts, your journal could use the new sign-in with the old mail server or sign you out of the working account if setup failed. your journal now checks the mailbox before saving the sign-in and checks that the sign-in matches the server before using it.
- changing your email address or provider during setup could leave the old password or mail server in the form. the form now clears both and ignores late server suggestions for the previous address.
- your journal could tell you it had canceled sign-in while it was still connecting your mailbox. if it's too late to cancel, your journal now waits for the result.
- after you renewed confidential processing, the thinking view could go on saying your access had ended, with a link to the services portal. now it checks again when you come back to it, and that message usually goes without a reload.
- on linux and mac, if your journal briefly couldn't take a new connection, `solstone` commands on that computer could fail until your journal restarted. now your journal keeps trying, and commands work again on their own.
- after your journal is updated to a new version, opening another view could reload the page and lose what you'd typed. now you're usually asked first.
- when a device retried part of a photo scan, your journal could count the same photos twice in the scan progress.
- if you imported two different photos taken in the same second, erasing the first import could undo your choice of activity for the second photo. a damaged photo record could also keep you from erasing a recording.
- if you changed mail servers and kept the same email address, your journal could erase mail you'd saved from the old server. it now keeps that mail when it syncs with the new server.
- if you copy mail to a new provider and keep the same address, your journal now skips second copies of messages it first saved after this update when their message IDs match. deleting a copy at the new provider leaves the original in your journal.
- if a sync stopped partway through, your journal could show a message twice or leave you without a way to move that sync's messages to the trash.
- if a message moved during a download, your journal could save only part of an attachment. a temporary error from your mail server could also cause your journal to skip a message.
- if you removed a message from your mailbox, a file attached to it could stay in your journal. choosing retry for a picture attached to an email sometimes did nothing. both are fixed, except for mail saved through the IMAP option before this update.
- your journal could miss part of an Outlook reply. a message you'd already moved to Deleted Items could still end up in your journal.
- when Outlook asked your journal to slow down, your journal could keep asking for minutes before giving up. now it stops sooner, and what's left still comes in at the next check.
- if a facet merge stops partway through, the facet you were merging into now stays in your journal.
- a photo you uploaded could disappear from your journal if you also had it in a folder you stopped syncing. your journal could also skip a photo after getting a damaged copy from a folder.
- after an interruption, your journal could skip photos from a folder or use an old date to decide which photos to bring in from Apple Photos.
- on your computer, the built-in model could stop waking up after several idle breaks. it now wakes when work is waiting. when the model stops for battery or schedule settings, it finishes the work it started first. plugging back in during that work no longer leaves thinking paused.
- if setup for the built-in model or speech recognition stops unexpectedly and you already tried again, you no longer have to wait for the first attempt to time out. you can retry even if setup stopped while saving its progress or checking the model files. on a mac, you can also run setup again if a model file is missing or incomplete.
- on linux and windows, speech recognition can start again when enough memory is free.
- on a mac, your journal couldn't start if the program it uses for object detection was no longer marked as runnable. your journal now checks that program's files and marks it runnable again. on linux, `solstone journal install-models` does the same.
- on linux, `solstone journal install-models` could say the speech model was ready when the file was damaged or an earlier setup hadn't finished. now it checks the file itself and repairs what's wrong. with `--check`, it tells you and changes nothing.
- in the terminal, `solstone journal install-provider` sets up the built-in model or, on linux, speech recognition. if it was waiting for a setup already running, and another setup of the same kind for different files took its place, it could report success without seeing the first one finish. now it exits with an error code.
- on the thinking view, when you saved your own endpoint, you got no warning if your model's test answer had extra fields your journal didn't ask for. now you're told your model didn't answer in the structured form processing asks for, and you stay on the page to read it. your endpoint is saved either way.
- after you switch to confidential processing, your journal can now run its automatic check even if the last check was for a different provider.
- when you turn on confidential processing in a terminal, the approval link now appears before the command waits for you. the time limit on the wait now works for both setup and a fresh check.
- when you imported an audio recording, your journal could summarize it in English even if it was set to write in another language. those summaries now follow that setting more reliably.
- on the entities view, a facet with no entities in it yet now shows the names your journal found there lately, so you can star the ones you want. before, it said there was nothing there. you can also add a name yourself there.
- on the memories view, the side rail no longer covers part of the date picker.
- on the memories view, previews of text from your screen now leave out formatting marks, drawn borders and terminal-font icons.
- on the body view, the note that Apple Health, Oura and Garmin need a journal on a computer no longer shows when yours is on one.
- search now finds words in Chinese, Thai and Burmese text written without spaces between words.
- in a large journal, after you removed a lot, search could take hours to catch up, and daily thinking could take about an hour longer. now search catches up much sooner.
- once you've left, a stay over several nights now shows on every day it covers, in search and beside your activities. connected agents that can see your places see it too. before, the first day had you arriving and never leaving, and the days between had nothing.
- when a stay began or ended on another day, your connected agents now see which day. before, they saw only the time.
- on a tile that lists your places, once you've left, a visit that runs past midnight now counts as one visit, not one for each day.
- on the settings view, if your journal can't check which programs have reached it without a browser, the question you're asked before closing local access now says so. before, it said none had.
- in languages other than English, the headings and statuses in the list of runs on the thinking view are now in your language, and so is the card you see after confirming a voice your journal found.
- when your journal couldn't open one of a day's folders, the map view could show that day as having no location. your journal could also forget the name you'd given a place, or that you'd hidden it, for example when the drive your recordings are on wasn't connected. now the map view says when it couldn't read part of a day, and your journal keeps those names and hidden places. any it already forgot need naming or hiding again.
- when you deleted a stretch of time and your journal couldn't open one of the folders in it, some of it could stay in your journal without you being told. in that case your journal now deletes nothing, and the transcripts view says it couldn't check what's there.
- if your journal couldn't open one of a day's folders, that day could look partly or wholly empty, as if there were nothing there. now the items view says the list may be incomplete, `solstone call transcripts read` says at the end of its text that some of it couldn't be read (for long text, add `--max 0` to see the end), and an agent that can read your whole journal is told the same. `solstone journal reprocess` stops and says why, and `solstone journal segment` says why too.
- when your journal couldn't open a day's folder of photos or screenshots, it could remove links it had made between pictures and your activities around that day. now it keeps those links and tries again later. pictures you moved or restored yourself weren't affected. links it already removed may not come back.
- after you merged another journal's export into yours, your journal kept a second copy of everything the merge brought in. if you erased any of it, the second copy stayed. now each merge removes its second copies when it ends, and the ones left by earlier merges are deleted after you update. the ZIP you upload is also deleted from your journal once its merge finishes, unless the merge had to leave part of it out. after you update, ZIPs from merges that had already finished move to the trash. only the ZIP moves, not what you merged. you can recover them there until they're erased, 7 days later unless you've changed that. a ZIP stays where it is if its merge was before 2.0.26, left something out or didn't finish, and it can still hold something you erased.
- on the backup view, after you turned off and deleted a backup in your own storage, you couldn't turn it on again with the same storage. now you can. if a backup of your journal is still in there, you're asked before it's used. in the terminal, `solstone journal backup enable` works there again too, and if a backup is still in there it stops and tells you how to use it.
- on the backup view, saving your own storage as the destination could keep every view in your journal from loading until your journal finished checking it, up to 15 minutes if the bucket name was mistyped. now the other views keep loading, the check gives up much sooner, and a destination that fails the check isn't saved.
- if another copy of your journal had taken over encrypted backup and you turned it off on this one, your journal said the backup was deleted, and removal history listed it. it wasn't deleted. now it says the other copy took it over, and removal history no longer lists it. an entry from before this update stays.
- on the backup view, if your journal couldn't reach your backup's storage while turning your backup off and deleting it, you couldn't try again or delete anything else until your journal restarted. now you can try again right away.
- turning off and deleting a backup in your own storage could fail every time if your storage held a great many backups, or if an interrupted backup had left it locked. now it finishes.
- in the terminal, when `solstone journal backup offload run` couldn't use the backup service sol pbc runs, it could stop with a code like `broker_unreachable`. now it says what went wrong.
- if you've had a backup since 2.0.41 or earlier, turning it off and deleting it could be refused because your journal had no record of what media offload had moved, even if you never used offload. now your journal looks in the backup first, and if it can see that offload moved nothing there, it turns the backup off and deletes it.
- on the backup view, "last offload" now shows when offload last ran and, if it couldn't finish, why. before, it had stopped updating. "last restore" now also updates when you bring recordings back from your backup.
- in the terminal, changing where your backup is stored now tells you, even with media offload off, how many days of recordings are only in the old backup.
- if you teach your journal a voice from a line and later say someone else said it, that line no longer counts toward the first person's voice, and the voice sample saved from it is removed. before, the line still counted and the sample stayed. lines you corrected before this update may still count until you correct them again. if the line had gone into your own saved voice, that voice doesn't change until you update it.
- `solstone call speakers repair --commit` now runs even if past recordings still name someone you deleted.
- after your journal's computer restarted or you moved your journal, the originals view could say "the list couldn't be loaded", so you couldn't decide on anything there. this happened when media offload had asked you about recordings before then. now the view lists everything you can decide on, and leaves out only what offload asked that can't be answered any more. leaving it out removes nothing.
- if your journal was cut off while it was adding to its record of what media offload had copied to your backup, for example because the disk filled up or the power went out, it could refuse from then on to bring recordings back, offload any more, or turn off and delete your backup. now it sets the half-written entry aside by itself and carries on. a journal that's already stuck is fixed the same way. your journal can't know what that entry said, so when you turn off and delete your backup, it looks through the backup first. if there's something there that it doesn't know about, it asks you before it deletes anything.
- the weekly backup check reads one part of your backup at a time. if it found damage in one part, the next week's check of another part could clear the warning, and media offload could start again. now, for damage found from this update on, the warning stays, and offload stays stopped, until a check of that part passes.
- if your backup was damaged, your journal's daily cleanup could keep deleting older backups past what your settings keep, day after day, without freeing any space. from this update on, cleanup stops once damage is found, so your backup can grow until the damage is dealt with. your journal keeps making new backups.
- on the today view, your journal now says when encrypted backup has been failing for two days or more. before, it said nothing about most kinds of failure. it also used to say backup needs attention the first time the weekly check couldn't finish. now it says so only when no check has passed for 14 days.
- on the export view, your journal could treat a damaged backup as fine, and call your backup unreachable after one failed try. now it says when it can't confirm that offloaded recordings can be restored, and one temporary failure is no longer enough to call your backup unreachable.
- after you moved your backup to new storage, a problem the weekly check found in the old storage kept showing. now a problem found from this update on stops showing once you move, unless you've used media offload, because the old storage may hold the only copy of what was offloaded. in that case, or if a problem is already showing, it clears once a check of the new storage passes. if you've used media offload, don't delete the old storage.
- in the terminal, `solstone journal doctor` now says when the weekly backup check failed, and when another copy of your journal took over encrypted backup. before, it said "ok" or "backup off".
- when a backup or the weekly check fails, the backup and status views now say what you can do about it. "technical details" shows the backup tool's own error, with your keys removed, and "get help →" lets you review a report before you send it. before, you saw only a short reason or a code. in the terminal, `solstone journal backup run` and `solstone journal backup status` show the error, what to do and where to get help.
- if your journal stopped suddenly at just the wrong moment while restoring older originals from your backup, it refused to delete, restore or offload anything from then on. now it clears what was left behind and does what you asked. a journal that's already stuck is fixed the same way.
- in the terminal, if `solstone journal backup offload restore` was cut off, running it again could be refused, however often you tried. now running it again clears what was left behind and brings back the rest of your recordings.
- if a restore was cut off and your journal's computer then restarted, your journal could fail to read its record of that restore. during setup it said so, and the restore couldn't go on, and starting a new journal instead could remove what had been copied and still not work. when you were bringing offloaded recordings back, it could refuse to delete, restore or offload anything from then on. now it can read the record after a restart, and a journal that's already stuck gets going again: a restore during setup can finish, and you can delete, restore and offload. if your journal can't read that record for another reason, setup says so and shows why, and no longer offers "start a new journal instead", which couldn't work there.
- if a restore from your own storage, run in the terminal, was cut off, running it again said the backup destination couldn't be reached. now it carries on from the same backup and finishes.
- when a restore during setup fails, "technical details" now shows what the backup tool said, with your keys removed, and "get help →" is beside it. before, you saw one short sentence. if the services portal is what failed, your journal now says so. the backup view does too, instead of telling you to check your recovery key or destination. if your journal was restored and only its backup settings couldn't be confirmed, setup now says that instead of saying the restore stopped. in the terminal, `solstone journal backup restore`, `solstone journal recovery status` and `solstone journal recovery retry` also show the error and where to get help.
- if your backup is in your own storage and restoring it during setup was cut off, entering your recovery key to continue ended with "the restore didn't complete". now setup asks for your storage credentials too, and the restore goes on from there. in the terminal, `solstone journal recovery retry` now says how to give them.
- on the backup view, when setting up or changing your storage fails, your journal now says whether the storage refused your credentials or refused access, or your recovery key didn't open the backup. "technical details" shows the backup tool's own error, with your keys removed, and "get help →" is beside it. before, a mistyped storage key could read as a destination that couldn't be reached. on windows, a mistyped key for S3 storage still reads as the destination taking too long.
- in the terminal, `solstone journal backup enable` and `solstone journal backup prune` now show the backup tool's error and where to get help, and `solstone journal backup destination set` shows the error.
- when replacing your recovery key fails, your journal now says why, and whether to keep the key you saved or save the new one too. before, the backup view could tell you to check your recovery key when that wasn't the problem.
- on the backup view, when a change you make there fails, your journal now shows the error and "get help →", and "last cleanup" says when a cleanup didn't finish and why.
- in the terminal, `solstone journal backup run` blamed encrypted backup, operated by sol pbc, when it couldn't read your journal's own settings, even if your backup is in your own storage. now it says the settings are the problem.
- in the terminal, `solstone journal backup off` now says when backup is already off. before, it could say your backup's settings were incomplete.
- when turning off and deleting your backup stops, the backup view and the terminal now say whether to try again, restart or get help, and show what stopped it. before, the terminal told you to "keep recovery files and review the recorded effects".
- when media offload fails, "last offload" on the backup view now shows the error, says that it won't remove an original until its copy in your backup has been checked, and has "get help →". `solstone journal backup offload run` shows the error too.
- when something you erased can't be removed from your backups, the trash on the settings view now shows why under "technical details", with "get help →" beside it. it no longer says your backup can't be reached when the backup answered and refused.
- on the export view, when preparing a copy fails, "technical details" now shows the error. if another copy is already being prepared, it says so instead of calling that a failure. in the terminal, `solstone journal archive export` says what to do next when it fails.
- the export view no longer counts recordings you erased among those that are only in your backup. it still counts erased ones that journal 2.0.41 or earlier offloaded.
- on the backup view on linux, the free space shown could be more than your journal can use. now it matches the terminal.
- on the status view, a backup that hasn't had its weekly check yet now says "not yet" instead of "isn't known".
- on the backup view, when restoring media from your backup stops, your journal now says what stopped it and what to do next, and "technical details" shows the backup tool's own error. the terminal says the same.
- after your journal is restored from a backup, the backup view and the terminal tell you about files it set aside because it couldn't match them to a recording, and about missing files if it can't tell whether you removed them. the trash and `solstone journal doctor` point to the ones it set aside.
- if your journal made a backup while it was offloading recordings or bringing them back, or after either was cut off, restoring that backup during setup could stop at "the restore hasn't finished", however often you tried again. now the restore finishes. after you update, a restore that's already stuck there finishes when you try again. if the backup holds a file your journal can't match to a recording, your journal sets it aside.
- if another computer stopped suddenly while it was checking or cleaning up your backup, restoring from that backup said the destination was busy, however often you tried again. now you can restore 30 minutes after it stopped. and if another computer was still backing up during a restore, your journal was copied but the restore ended with an error. now it waits up to 30 minutes for that backup to finish.
- on the backup view, turning on encrypted backup, operated by sol pbc, could keep going for a long time if the backup's storage stopped answering. now it stops and says the destination took too long to respond.
- if your connection dropped while your journal was checking a backup, it could say the backup may be damaged. during a restore onto a new computer, it told you to start a new journal instead. now it says the backup may be damaged only when the check finds damage. if a restore's check can't tell, it says so, and you can try again. a warning from before this update clears the next time a check passes.
- in the terminal, when `solstone journal backup offload restore` couldn't open your backup, it said the destination couldn't be reached even when that wasn't why. now it tells you when the backup is locked, when there's no backup there, or when opening it took too long.
- media offload no longer stops when a check of your backup can't tell whether it's intact. for up to 14 days after the last check that passed, it keeps listing older originals for you to approve on the originals view.
- in French, on the backup view, the text about media offload now says nothing is removed from your journal's computer until you approve it. before, it said nothing left that computer until you agreed, but your encrypted backup already holds a copy by then.
- in French, on the settings view, the line about face details now says they're never sent to agents you connect, and that only a profile pic is. before, it read as if a profile pic was all those agents could ever receive.
- in Spanish, on the settings view, the text about faces now says your journal looks for them in your meeting recordings and in your photos. before, it read as only recordings and photos of your meetings.
- in French and Italian, the text you see before you connect Outlook now says your journal asks only for permission to read your mail. before, it read as asking Microsoft to read it.
- in Spanish, after you delete a backup from your own B2 bucket, the result now says copies stay there until you add a rule that removes them or delete them yourself. before, it didn't say you'd need to add the rule.
- on the stats view, a recording that runs past midnight now counts for the time it ran, not almost 24 hours. days already counted are corrected in the background, which can take about a day.
- on the stats view, the activity heatmap now counts time once when activities or devices overlap. the time shown for each facet on the today view does the same.
- on the stats view, all 30 days of token activity now fit on a wide screen. where they don't fit, the dates follow as you scroll.
- on the map view, a stay over several nights now shows on every day it covers, with the same arrival, departure and place, and counts as one stay.
- when you reload the map view's month, week or places, or open one from a bookmark, its heading and tabs now show right away, so you can move on while the rest loads. the same goes for "threads" on the year view.
- on the "more" view, a pin that couldn't be saved now says so on its own card.
- on the activities view, on a phone or tablet, or in a narrow window, the edit form and the steps after "that's not right" now scroll to the end and have side margins. before, when you were fixing who said something, some of the people to choose from and the "back" button could be cut off.
- on the speakers view, a segment that runs past midnight now shows its real end and length, and its later lines play from the right place. voice samples from after midnight do too.
- when a connected agent lists your activities or reads your week, an activity that runs past midnight now has the right end time. before, it ended at 23:59:59.
- in Italian, when your journal's sync folder has too many items to check, the terminal now tells you to move out items that don't belong there until 256 or fewer remain. before, it told you to keep moving them for as long as 256 or fewer remained.
- when you merge a journal archive, the results now say which entities were held back and not added. before, they said "staged".
- on the entities view, pointing at the number beside a name now says how many of the last 30 days it was detected on. before, it read like a count of mentions.
- the card that offers to open or pin the body view now calls it "body view", so it doesn't sound like it means your own body.
- on the status view, "trash erase" is now "erasing expired trash", because it only erases what has waited its full time in the trash.
- in Spanish and Italian, some links to the status view are now clearer about where they go.
- in languages other than English, more of your journal's own labels and text are now translated: where you were during an activity, what an agent asked for, the details under an error, and what a screen reader says after you pick a range of days in the calendar.
- in languages other than English, a date in the middle of a sentence now reads right, such as the day something in the trash will be erased. weekdays and months keep their capitals in German, and in Italian the word before "8 marzo" or "11 marzo" is shortened, as in "dall'8 marzo".
- in the trash, what will be erased today or tomorrow now stands out in every language, not only in English.
- on the export view, a copy you prepared on an earlier day now shows the day, not only the time.
- on the sources view, Bluesky counts of one now read right, such as "1 item". on the experiences view, a group of one now says "1 person".
- on the thinking view, the line about switching away from your own endpoint no longer says "your" twice.
- in the terminal, `solstone journal indexer status` and `solstone journal doctor` now show dates and times instead of long numbers.
- in the terminal, bringing in a folder of recordings now says in words why any were left out, and says nothing when none were.
- with confidential processing, a connection that kept stalling while it was being set up could hold up your journal's thinking and speech transcription for a long time. now your journal stops waiting for it after about two minutes and goes on with other work. speech it couldn't transcribe is tried again later.
- with confidential processing, if the service took too long to answer your journal's check, your journal said the service didn't pass verification. now it says it couldn't reach the service to verify it. either way, nothing is sent.
- with confidential processing, the thinking view could still say the service was ready even when your journal's last check of it was out of date. now it says your journal needs to re-check the service. and when your journal couldn't verify the service for a new reason, it could keep showing the old one, and now shows the latest. either way, your journal verifies the service before it sends anything.
- on some linux computers, Fedora included, installing or updating your journal could stop with "journal version mismatch" if `LC_ALL` in your terminal named a language the computer doesn't have installed. now it finishes.
- if you paused imports and older history, photos you took today could wait with the older ones when your journal's computer wasn't set to your home time zone. your journal now goes by your home time zone to tell which photos are older. photos from earlier days stay paused.
- if one offloaded recording couldn't be read from your backup, restoring your older originals stopped there, and everything after it stayed in your backup, however often you tried. now, when you restore again, your journal goes on with the rest. it says that some couldn't be read and what to do, and on the backup view, "technical details" names them and shows the backup tool's own error.
- if you brought many recordings back from your backup at once, or chose to delete many originals at once on the originals view, it could stop before it was done, most often on a mac. after a restore that stopped like that, or a deletion where an original was already gone, your journal could refuse backups and deletions until you restarted it. now it goes through the recordings one at a time, and a deletion that stopped usually no longer holds up anything else.
- if a restore brought some older originals back and then couldn't read one that journal 2.0.41 or earlier had offloaded, your journal couldn't delete, restore or offload anything until it restarted. now it can.
- if your journal started before the linux keyring on its computer was unlocked, the thinking view could say that your ChatGPT sign-in couldn't be read, and tell you to start over. now it says that your journal can't open the sign-in right now, and starting over changes nothing while it can't.
- if you signed in or out of ChatGPT and your journal couldn't confirm its log entry, it could say that the sign-in or sign-out had failed. now it says that your change was saved, and that it couldn't confirm the log entry.
- on linux, after a restart, your journal could say that a saved sign-in had only your operating system's protection when it was sealed with a key built into the computer. now it says which one it is.

## [2.0.119] - 2026-12-23

### Added

- you can now bring a Facebook export into your journal. on the imports view, choose Facebook and upload the ZIP you downloaded in JSON format. your posts, comments, group posts, stories and check-ins go on the days you made them, and the events you joined or hosted go on the days they happened. you review what was found before anything is added, and a later export adds only what's new. reactions, new friends and groups you joined are off unless you turn them on. small copies of the pictures on your posts come in too, unless you leave them out. a post where you tagged a place shows on the map as a check-in. this import doesn't bring in videos or Messenger chats. your journal deletes its copy of the ZIP once the import finishes. the one you downloaded can hold a saved Facebook sign-in, so delete it when you're done.
- you can now bring your notes from Mem into your journal. on the imports view, choose Mem and upload the ZIP from Mem's "My Computer" export. each note goes on the day you created it, with its collection names and any meeting transcript it links to, and its pictures go on the same day. you review what was found before anything is added, and a later export adds only what's new. recordings, PDFs and other files don't come in yet, and the review counts what's left out. to keep your recordings, make a second export with audio recordings selected, and keep that ZIP. your journal deletes its copy of the ZIP once the import finishes, so keep the one you downloaded. you can't export again after Mem closes on january 15, 2027.

### Changed

- on the thinking view, the ChatGPT sign-in now says that on a personal ChatGPT plan, OpenAI may use what your journal sends to train its AI, and links ChatGPT's data controls.
- on larger journals, opening the today view, checking paired devices on the network view, and updating navigation badges now finish faster.
- on the map view, browsing a week or month is now faster on larger journals.
- on the thinking view, opening setup or runs no longer slows down other open views.
- on the experiences view, loading your experiences now finishes faster on larger journals and no longer slows down other open views.
- your journal now recognizes home screens, app launchers, empty desktops and your device's own settings on your screens as "system". before, it had to call them something else, like media or browsing. they start as "low priority", so few of those screen frames are read in detail. to change that, raise or lower "system" under settings → vision. what's already in your journal stays as it is.
- on the settings view, a facet can now be any of 12 clearly different colors, including blue, teal, purple and rose. your facets keep the colors they have.
- on the agents view, each request now says what the agent asked for. opening one lists what your journal released, with the day, time and kind where it has them. the raw record is under technical details.
- on the agents view, if you finish in the services portal within an hour of turning solstone.me on, your journal now picks it up within seconds. before, it could take five minutes.
- on the transcripts view, activity from your computer now reads as one line with the app and window title, and the folder for a terminal. the rest is under technical details.
- on the speakers view, a segment with lines to review now opens with those lines showing. on a day's page, unnamed voices show eight at a time, starting with the ones heard on the most days, with a small play button beside each quote.
- in the terminal, `solstone call speakers tag-owner` now does the same as "that's me" on the speakers view. once enough tags pass the quality check, it saves your voice, starts relabeling your past conversations and tells you so. you no longer need to run `build-from-tags` yourself.
- you can now keep using your journal while `solstone call speakers repair --commit` runs. before, naming someone or saying who spoke could hang or fail until it finished. once it's running, it leaves anything it can't repair as it was, repairs the rest, and tells you how many it left and why. it won't start if your journal can't tell which person is you or can't read your saved voice.
- every view now counts sizes the same way, so the same recordings show the same size. most look a little bigger than before; nothing was added. storage also shows how big your journal is, not counting the trash, which is about what a full export takes.
- on the thinking view, days that thinking hasn't caught up with are now grouped by year, with a line that says why they're listed.
- on the year view, a day's color now shows how it compares with the rest of your year, so quiet and busy days look different even when one day has far more than the others.
- on the today view, "ready to shape" now only lists things you can open.
- on the activities view, a long title stops at three lines when there's a summary under it. tap "show full title" to read the rest.
- on the today view, the summary now covers your day so far, starting with the most recent thing you did. before, it was written only from what your journal had just processed.
- on the map view, a day now opens on its map, then lists your visits and stays, with the readings between them folded into a line you can open.
- on the map view, a stop that more than one of your devices reported is now one row, under the most precise place name. the week stops at now, with no days ahead.
- in search, typing a person's or project's exact name, or another name they go by, now puts a link to their page above the results.
- in search, a result from your journal's people and projects now shows what it says about them, without file paths.
- on the entities view, each possible duplicate of a person or project now has one row, with the reasons in plain words and a "review merge" button. a long list of other names takes two lines, with the rest one press away.
- on the items view, a screenshot is now named by the first real line on it instead of the clock and battery at its top, and a note kept as a file is named by its own heading or first line. the list shows one date for each.
- on the items view on a phone, the list now starts near the top, and the source and text filters wait behind one button.
- on the transcripts view, the day is now named once, and deleting a stretch of time comes after the day instead of above it. the hours in view now have a plain outline, in a color no source uses.
- on the thinking view, "runs" now uses the same day control as the other views.
- on the network view, each choice is now one short sentence, with the detail under "how this is protected".
- on the originals view, you can now delete or keep all the originals listed from one month and device with one answer. before you confirm, it says how many move to the trash, how many are deleted without going there, and their size. each recording now also shows a few words from it, when there are any, with a link to it in transcripts.
- on the suggestions view, two voices that sound alike now come with what each one said, with the voices heard most listed first. the explanation for suggested facets now appears once, above them, and if an answer can't be saved, the reason shows right under the buttons.
- the wording in Telugu and Simplified Chinese now reads more clearly on your journal's views and in the terminal, and, for Telugu, in the journal apps on windows and mac too.

### Fixed

- on the thinking view, the text under your own Google, OpenAI or Anthropic key said your questions were stored only briefly and never used for training. the view couldn't promise that: with a free Google key outside the EEA, Switzerland and the UK, Google may use what your journal sends to improve its products and train its AI, and people may read it. the view now makes neither promise for any of the three and warns you about free Google keys, which Google's terms say not to use for personal, confidential or sensitive information. the view's OpenAI terms link now opens the terms for API use.
- in German, French, Italian, Thai, Burmese and Simplified Chinese, times on the activities, body, stats, items and imports views and in calendar entries now use a 24-hour clock. on the activities, items and entities views and in `solstone journal talent logs`, dates now put the day and month in the order your language uses.
- in languages other than English, calendar entries from an imported calendar file now say in your language how the event repeats, except for rules like "the first monday of each month", which are still in English. this applies to files you import from now on.
- on the imports view, when you preview an import that has nothing new in it, the preview now says so, and "start import" looks unavailable. before, the button still looked ready but did nothing.
- a picture attached to an email could wait an hour to be read if the local model was still starting when it arrived. your journal now tries again after a minute.
- some terminal messages in German, Italian, Telugu, Latin American Spanish, French and Hindi now make clear when they mean the journal's owner. in German, Italian and Telugu, merge messages that could read as if an AI agent could approve the merge on your behalf now say the owner gives the approval.
- on the notifications view, a notification your journal raised now reads as done once the problem behind it is gone. it leaves the unread count, says nothing is left to do and gives the day it was settled. before, a finished security update still counted as unread and still asked for the update.
- on the today and activities views, a very long word or file name no longer runs past its column.
- on a place's page, a stay past midnight now shows both its dates.
- on the entities view, the connections tab, its summary and its list now give the same count, and a few spots that called notes "moments" or "observations" now say notes.
- on the items view, an opened transcript now shows when each line was said, where your journal knows it, on your own clock.
- the one-time language notice on the today view now says that opening the view with `solstone journal open` uses your computer's language on linux only.
- on windows, starting, stopping or restarting your journal twice at the same time could still show an "access is denied" error. that's fixed.
- on the status view, checking remaining work now finishes faster on larger journals.
- on the map view, the month now counts photos that have a location. before, they showed on the day and week but not the month.
- on the speakers view, "teach my voice" works again. since 2.0.102, the lines you marked there with "that's me" were named but didn't count toward your saved voice, and those earlier marks still don't count.
- on the speakers view, undoing a name you gave a recurring voice now also removes the voice samples your journal saved to that person from other recordings when you named it. this doesn't clear samples left by names you already undid.
- on the status view, the line at the top no longer says work is on hold for a safety check when none is running. it now counts set-aside items only when they can be tried again.
- on the status view, when your journal is caught up, it now says so once, with how far back and any days that couldn't be checked. set-aside items are listed by day, steps that failed on the same day share one "try again", and "open in transcripts" goes to the first file that couldn't be read. going back returns you to the same place in the list.
- on the status view, facets missing from your settings now share one explanation, and each shows how many files it holds and its newest date. what happened after "add to settings" or "move to the trash" now shows on that facet's row.
- on the status view, devices quiet for less than two hours are now listed as recently quiet instead of needing attention, and your journal's version shows even when its update status is unknown.
- on the transcripts view, images that couldn't be read are now marked in the day strip, as audio already was.
- when the body view is empty, it now lists each way to bring in workouts and other body data on its own line, so a tap no longer opens the wrong one.
- on the speakers view, naming a voice as someone new now works when there are already other people in your journal. before, it stopped partway: the new person was added, but the voice stayed unnamed. if that happened to you, choose "who is this?" on that voice again, enter the same name, and choose the person you added. if you tried more than one name, the others may have added people too, and you can delete those on the entities view.
- `solstone call speakers resolve-names --commit` could merge two people after you chose to keep them separate. it now skips them and lists the pairs it skipped. people it already merged stay merged.
- naming a second voice with `solstone call speakers identify` no longer needs `--request-id`. before, every naming after the first was refused without one. if a naming doesn't finish in time, it now shows the request ID to try again with. to name a voice from a computer with an older version of solstone, update solstone there first.
- in settings → storage, the number of segments no longer includes ones you deleted.
- `solstone call speakers bootstrap` and `solstone call speakers seed-from-imports` now say when you need to set up your voice first. before, they showed a table of `None`.
- in the terminal, `solstone call speakers correct` now prints the person you corrected the line to. since 2.0.102, it printed `unassigned -> None` and `Voiceprint removal: None`.
- in the terminal, when `solstone call speakers build-from-tags` can't save your voice, it now says why. before, it printed `Reason: None`.
- the transcripts and speakers views could show your name on a line with no saved voice to back it up. if your saved voice is missing or can't be read, lines matched to it now show without a name. lines matched to a person you later merged into yourself do too, even with a saved voice, unless you named those lines yourself. on the speakers view, you can name the lines that now have no name, or teach your voice from recent lines.
- on the speakers view, lines you marked as yours can now teach your voice, even when they came from two devices in the same minute. before, they were all counted, but some were left out when your voice was learned. a marked line whose voice data is gone is no longer counted, so the number of statements you've taught may change a little.
- on the today view, losing the connection to your journal for a few seconds no longer shows "service status is unavailable" warnings that clear moments later, or replaces yesterday's write-up with an error. a problem that lasts still shows.
- once you've scrolled down the today view, the passage you're reading usually stays put when something above it changes. before, it could jump. it can still move if the passage itself is rewritten.
- merging two people now keeps all their voice samples when two of your devices added to your journal over the same minutes. before, the merge could drop some of those samples. samples dropped by past merges don't come back.
- on the settings view, storage no longer counts what you did in a terminal as missing its original. it's saved as text, so there never was one.
- on the memories view, previews now start with the words that were on your screen instead of the same notice every time, and each entry keeps the time it started.
- a post you liked or reposted now says so in words. before, it showed account codes.
- on the today view, the number of activities now covers the whole day. before, it only covered the last four hours.
- the next-day arrow and the calendar no longer open days that haven't happened yet.
- on the activities view, if hiding an activity doesn't work and your journal gives no reason, the view now says it's still showing and to try again. "request failed" is now a plain sentence in most views too.
- on the experiences view, starting one from an activity now opens on the form, with that activity in view.
- when you import a calendar, an event on the first monday of each month now says "Monthly on the first Monday", and the same goes for the second, third, fourth, fifth or last week, on any day. before, it said only "Monthly on Mon", though its dates were right. events you've already imported keep the old wording.
- in languages other than English, when you connect email, the page you see after signing in is now in your language.
- in most languages other than English, the date at the top of a view, and the dates and times on the sources view, are now written the way that language writes them.
- Day One entries without a title were all named after the export's file, such as "Journal.json". new imports no longer use that name, and on the items view each entry now goes by its opening words, including the ones you've already imported. elsewhere, such as in search or on the transcripts view, entries you imported before this update can still show "Journal.json".
- when you open a synced folder's activity on the transcripts or memories view, each change now shows the time it happened. before, it showed a long timestamp that ran under the "added" or "edited" label.
- when `solstone journal service` or `solstone journal config journal` leaves alone a service your journal didn't set up, the message now names the command you ran. on a mac, when it gives you a step to run yourself, that step now works there.
- on the export view, preparing a copy of your journal could fail if your journal was thinking at the same time. now it finishes. it still stops if a file is deleted while the copy is being made.

## [2.0.118] - 2026-12-22

### Changed

- the center of the sun in the solstone icon is now see-through instead of cream, in your journal's browser tab and in agents that show the icon.

### Fixed

- on windows, starting your journal twice at the same time could show an "access is denied" error even when your journal started. that's fixed.
- the one-time language notice on the today view no longer says the journal is in that language. it now explains that buttons and menus don't change with your journal's language setting, and follow your computer's language when you open the view from the journal app, or, on linux, with `solstone journal open`.
- on some mail servers, such as Stalwart, your journal could count a whole mailbox as one message and show one email's subject with another's body. your journal now counts those messages separately. if you turned on email sync, your journal scans the mailbox again on the next sync and brings in the sent mail that matches your choices. this doesn't repair entries already in your journal. thanks @dvanduzer for the report (#439).
- on the today view, your journal no longer shows "all quiet for now" while a paired device right below it is actively adding to your journal. paired device buttons are easier to tap, devices that haven't added anything yet say "nothing added yet", and "show all →" is underlined.
- on the network view and each device's view, device detail cards now have space between them, the active status badge shows its dot, paired and last-added dates use lowercase, the status dot stays beside its connection status line, card arrows stay aligned on the right, and links are underlined. on the sources view, "manage devices" sits beside the devices heading, device sources show as plain rows matching the network view, and expandable sections use an arrow instead of a plus sign.
- on phones, the items view wraps its kind tabs instead of cutting off counts and opens on the full list instead of clipping cards above an open reader. on the imports view, the importer search and filters sit inside a card with soft scroll edges, guide steps use plain labels instead of rounded badges, the "options" heading replaces "configure and start", and unfinished imports on phones say "added" instead of "imported at".
- on weekly reflections, links and menu buttons are easier to tap, and opening one from the notifications view no longer repeats the "today" link. on the notifications view, dates, status, and read state are separated by dots. on the more view, the empty gap above the filter is gone. the map view opens titled "map" instead of "today", its four view links stay on one row on phones, and day, week, and place times use the same clock format as the rest of your journal.
- on the suggestions view, voice duplicate cards have more room on phones so times stay together, labels read "voice 1" and "voice 2", and name prompts ask "which one matches". on the search view, the transactions checkbox reads "only transactions" and the helper line matches the "date range" label.

## [2.0.117] - 2026-12-21

### Added

- glows from an apple watch or wear os watch can now go into your journal through your phone, including spoken words and tapped notes. they show as glows from your watch on the transcripts, memories, and search views, and your journal uses them in summaries alongside your other glows. this needs the matching update to the solstone app.
- when your journal's language is set to Hindi, Telugu, Thai, or Burmese, your journal's computer now downloads local screen and PDF text files in the background (about 7.9 MB each for Hindi, Telugu, or Thai and about 2.3 MB for Burmese, from updates.solstone.app) so new screen text and scanned PDFs in that language are searchable offline. you can check status, view attribution and licenses, or remove the files in settings under profile. other languages stay on the built-in files with no extra download.

### Changed

- each paired device now has its own view under the network view, reached from paired devices on the today, sources, status, and settings views, or from security and access notices in notifications. it shows what the device is adding, any needed security update, alert status, technical details, and rename, forget, or unpair controls.
- the network view now lists your paired devices in two columns on wider screens, matching the sources view, with connection settings below them. connection settings move above the devices automatically when your journal is offline or no device is paired yet.
- paired devices that share a name now show the same short ID beside their name on the today, sources, network, status, and settings views and in security update notifications. security update warnings now also show on the affected device card on the sources and network views.

### Fixed

- on the today view, the getting started card now completes its say-a-sentence step with words you spoke into a glow. before, if your first speech came from a glow, the card said "nothing with sound has reached your journal yet."
- on the transcripts view, a Lunch Money transaction now moves right away when a later sync adds or removes its time of day, instead of sometimes staying where it was until something else changed that day.
- on the search and transcripts views, entries imported from old blogs, Day One, Daylio, Apple Journal, Apple Notes, and Google Keep now show their source labels instead of failing to load.
- on the imports view, the "keep a copy" checkbox on the import review screen now sits inline beside its label, and the Apple Journal import guide and skipped-photo note now say that importing the folder through the solstone app on iphone, ipad, or mac includes HEIC photos.
- on the sources view and its setup screens, email, photos, folder photos and Lunch Money no longer link away to status before you confirm your choices, and email, photos and folder photos no longer show older-history pause notes when no older history is selected. Home Assistant, Lunch Money and Plaud setups stay in progress for ten minutes if you leave before finishing, and reloading Oura setup no longer makes you wait five minutes to try again.
- on windows, the journal app now shows clearer messages instead of raw error codes or "unknown" status, explains why changing journals is locked when setup status can't be read, and reports errors from opening your folder, checking local network status, starting pairing, and using update actions or settings.
- on the network view, the unused connection toggle is gone, and arrow keys switch between connection modes.
- on a device's view, "forget" offers "unpair" if the journal refuses to forget it, unpairing shows the journal's own error message if it fails, and changing a device name back hides "cancel edit".
- in settings, vision now sits under the AI group instead of its own devices group.
- Bluesky setup now stays in progress in the sources view if you leave before confirming, no longer links away to status from the confirmation step, and keeps expandable sections open while counts load.
- your journal's summaries are less likely to present an old command or message still showing on your screen, like an earlier exchange with an agent in a window you left open, as something new.
- a command you type again, like a second `git pull`, now reads as new in your journal's summaries and activity stories even while the first one is still on screen.
- when Google rejects a Gemini API key because of a key restriction (such as an IP, app, or API restriction), your journal now stops sending requests with that key and reports that Google didn't accept it until you replace the key or check it again. before, your journal treated the rejection as an unusable reply and kept retrying.
- some messages still appeared in English. the notes on reconnecting your mailbox and removing a visit on the map now show in your language.
- on the memories view, previews no longer stop loading as new entries arrive, and sources with more than one kind of entry now show a multi-kind icon and list every kind in the source filter. side-panel hour cells load previews instead of placeholder text. in the reader, screen entries stop repeating timestamps, and the header counts "items" instead of "entries". in "same time all week", entry counts show "entry" or "entries" instead of bare numbers and matching snippets across sources aren't repeated.
- on the entities view, "look like an ID" lets you hide another batch right after hiding one, instead of waiting until the undo bar is gone. "possible duplicates" now selects only the current page at a time, and an entity's connections tab shows the full total and loads more connections on demand.
- on the experiences view, "new experience" filters the activity picker to the chosen facet, with an option to include other facets. on "people and groups", before you sign in with Atmosphere, "link someone" and "start a group" are disabled and a note says why.
- on the sources view, Lunch Money setup now links to the developers page in Lunch Money, submits when you press Enter, adds a show/hide toggle for the API token, and replaces earlier errors on retry. the photos source opens faster on large libraries and hides the selection bar until you pick a photo.
- Lunch Money setup on the sources view now checks your chosen accounts while showing live progress, lets you cancel an estimate without losing your account selection, labels inactive accounts and removes repeated bank names in the account list, and shows day and transaction counts before you start. once connected, your journal brings in your history in the background and, if that is interrupted, picks up where it left off on the next check.
- on the year view, scrolling the days grid right on narrow screens reveals a button to return to earlier months, and threads open faster and no longer repeat the category name beside its count. on the stats view, single-model and single-provider token summaries skip repeating the same totals across separate sections, and the 30-day token chart shows the start date, end date and peak daily total.
- matching photos and screenshots to activities is now less likely to stop when the model runs out of room, and days that hit the retry limit before this update try again on their own.

## [2.0.116] - 2026-12-20

### Added

- you can connect Lunch Money on the sources view and choose which accounts to bring into your journal. read summaries on the transcripts view and open transaction details for amounts. agents need separate permission for "transactions" and "raw transaction rows".
- open "memories" from "more" to browse your day by hour. you can see photos, read snippets of conversations and filter by source. "transcripts" is still where you left it.

### Fixed

- on computers without protected storage, or when a linux keyring is locked the first time you sign in, your journal now saves Microsoft and other mail sign-ins in an unencrypted file on that computer so they work after a restart. on linux, if a locked keyring pauses email sync, your journal tells you to unlock it.
- on the thinking view, the run you have open is now marked in the list, even when several runs started at the same time. a run with an error no longer looks like it left no log. if the model ran out of room for its answer, you can see why and open the technical details. the key check shows when your key worked, if the date is known.
- on the backup view, the latest attempt and the last successful backup share one card when they refer to the same save.
- on the speakers view, a shadow shows where you can scroll for more dates. the segments list fills its panel on larger screens.
- on the activities view, times stay on one line in the stacked list on wide screens.
- on the transcripts view, photo entries opened from the map view now display as "photos" instead of "source unknown". on phones, the day and detail timelines stack instead of squeezing columns into slivers, and the "now" label sits above its line.
- on the map view, the "areas outside the map" button now sits above the monthly map instead of covering the scale bar, town labels that would overlap are left off the monthly map, and "show on the map" keeps a nearby town in view instead of zooming into a blank box. the day view header now matches the other map tabs, and week rows no longer wrap stray dots at line edges. the place edit form has plain text instead of bold in its fields and a larger tap area for "hide this place", and it shows a more visible error when a save fails.
- on the status view, the thinking count no longer sits as a blank box while waiting for its first update, "today is still catching up" scrolls to the "work in your journal" card when today has no held items, and set-aside work shows readable dates and times alongside a total and, when only some can be tried again, how many. when paired devices share a name, the network view and status details now show a short id beside each one, and the update and notification links in status details are easier to tap.
- on the imports view, category filters stay on one row, the Apple Health badge now reads "export ZIP · best on computer" to match its upload steps, and the Day One guide points directly to the upload box below it. on phones, import history cards without a filename now use the source name as their heading and hide blank rows, and category filters hide during search.
- on the tiles view, an error while adding or dismissing a suggested tile now shows directly on that card instead of only at the top of the page. in settings, the bio field in profile now grows as you type so longer lines aren't cut off, and on phones the facets section keeps the section picker visible.
- the originals view now includes a heading, a link back to today, the total count of waiting items, and sizes shown in MB. the items view loads fewer items at a time on phones, and search, suggestions and originals sit inside framed cards with matching headings.
- the text of a new activity can now show whether a name came from a photo or the camera in a glow. older activities keep their wording.
- the notes on agents that can reach your journal, the journal computer label, a step for connecting Claude, the moments together line on a person's page, the intro on the tiles view, and the description above the year chart were in English. they show in your language.
- if local access is closed on a port you set, `solstone journal init` now explains how to try again without setting that port.
- on windows, if an update stops while your journal is unpacking it, you no longer have to check twice to download it again.
- if your journal times out waiting to add a note about someone, it no longer tells you the change may have started when it never got to write the note.
- if your journal was interrupted while saving notes about someone, it can now finish saving them on its own when it can tell which notes still need a change. it leaves your edits alone.
- on the backup view, when your journal can tell that your backup holds the only copy of older originals, turning off and deleting your backup no longer offers a "delete backup anyway" step that the journal immediately refuses; instead, it explains why your backup isn't deleted yet and guides you to restore those originals first. recordings you already deleted no longer count as older originals held only in your backup.
- scrolling through several new lines of Chinese text on a computer screen is no longer skipped as an unchanged screen frame when the rest of the screen stays still.
- when your journal's language is set to Hindi, Telugu, or Thai, shorter replies from the model, including pulse, screen frame and photo descriptions, entity descriptions, and topics on imported transcripts, now have more room to finish instead of getting cut off partway through.

## [2.0.115] - 2026-12-19

### Added

- the last reply of a Claude Code or Codex session on your computer now goes into your journal with the time it was written. this needs the matching update to the solstone app.
- names you say in a glow with one voice clip can now show as possible names, as they already do in your other recordings. a name you've given someone, said at the start of a sentence, like "Liz, can you…", can now show as a possible name too. it starts with glows and recordings your journal thinks about after you update.
- tiles you open can now read the words you typed or spoke in glows. they get the text and date only.
- in the tiles view, you can add a tile to see speakers in this month's transcripts, your sleep and steps, places you visited in the last seven days or photos from one facet.

### Changed

- disconnecting your mailbox now also removes your journal's header index for it and your saved choice of what comes in. messages already in your journal stay. if you reconnect, your journal scans the mailbox again and you choose what comes in. nothing already in your journal comes in twice. a mailbox you disconnected before this update has its index removed when your journal next starts.
- agents you've allowed to read messages can now search your imported AI chats and your Claude Code and Codex sessions, not just open them. before, a word you typed to an AI only turned up in an agent's search if a summary happened to repeat it. a journal you already have catches up on its own shortly after it updates. thanks @dvanduzer for the report (#437).
- tiles is now a standard agent permission covering reading your tiles and suggesting new tiles or updates, and suggestions still wait for your review in the tiles view. it is included in the everyday and everything presets, unchecked in custom on the connect page, and off for new keys until you turn it on in the agents view. from the command line, `solstone journal mcp permission set` replaces existing permissions, and `--category` without `--tiles` turns tiles off. new connections with no permission chosen no longer get tile access, and the separate tile-suggestions switch in the agents view has moved into each connection's permissions. existing connections keep their current tile access when you update.

### Fixed

- the tiles view now refreshes its list when you return to it after switching away, so a tile you removed elsewhere disappears without reloading the dashboard.
- in the agents view, the Claude setup note for solstone.me now points directly to solstone in Claude's connector directory, keeping the custom-connector fallback if you don't see it there.
- on windows, your journal now tries a little longer to restart if it stops unexpectedly. sometimes it gave up just before it could start again.
- the history count and the note on programs that reach your journal, the Apple Health step for export.zip, and the tile size limit were in English. they show in your language.
- on linux, adding a new source could fail if you kept your journal on certain drives. your journal now has another way to save the new source without replacing an existing one.
- on windows, opening the journal app for a journal set up from the command line, or switching to an unfinished journal, now loads a first journal mark automatically. before, it showed "your journal mark could not be loaded. try again." until you clicked "try another".
- in glows, people your camera saw but nobody named, like "unknown person 1", no longer show up among the people in your activity. someone named only in what the camera saw is listed as on screen rather than mentioned.
- a glow where you spoke alone now helps your journal learn your voice even when a word under a second, like a closing "bye", sounds like another voice. a glow where someone else talks still doesn't.
- when speech recognition writes "sole pbc", your journal now reads it as sol pbc, as it already did for "soul pbc".
- when your agent searched by person with no search words and that person's newest activity wasn't recent, it could get pages with nothing on them and a note telling it to report that it found nothing. the search now looks much further back, and a page with nothing on it but more left to check tells your agent to keep going. thanks @dvanduzer for the report (#438).
- on tablets, the lifetime summary cards on the stats view now wrap to fit instead of pushing the page wider than the screen and clipping the fifth card. card numbers stay on one line and line up across one- and two-line headings.
- in settings, opening trash directly now loads removal history instead of staying on "loading…" until storage was opened first.
- on the items view, photo and screenshot titles no longer show stray backslashes before punctuation, and failed captions fall back to the default time label or filename instead of an internal error. recording transcript titles without a topic trim at word boundaries with an ellipsis, and notes and documents link with "open this day" instead of "open in transcripts".
- on the entities view, the detach and move dialogs now cover the full screen above the left rail. on an entity's detail view, when there are no direct moments and every connection listed is from shared events, the moments section now says that.
- across the rest of the dashboard, stacked experience details no longer cut off on tablets, and the transcripts view places its reading pane across the full width below the timeline rails.
- pop-up notification buttons now wrap instead of getting squeezed. on tablets, the agents view puts addresses on their own row. on the notifications, year and agents views, screen readers no longer announce the page's main area twice.

## [2.0.114] - 2026-12-18

this update brings everything listed under 2.0.113. if you're updating from 2.0.111, it brings everything listed under 2.0.112 too.

### Fixed

- in 2.0.113, some journals stopped letting any paired device connect. this could happen if one of your devices was paired in june 2026 or earlier, if your journal was first set up on linux before 2.0.66, or if it's kept on a drive that doesn't store file permissions, as some external and network drives don't. your devices can connect again without being paired again, though on some of those drives they still can't.

## [2.0.113] - 2026-12-18

we've stopped offering 2.0.113 as an update, because it can stop every paired device from connecting to your journal. the fix will be in 2.0.114. on linux, apt and rpm still install 2.0.113 until then.

on windows computers with arm processors, 2.0.113 is the first update since 2.0.111, so it also brings everything listed under 2.0.112.

### Added

- you can now connect a personal Outlook.com, Hotmail, Live, or MSN mailbox on the sources view by signing in with Microsoft in your browser or with a short code on another device. your journal asks Microsoft only to read your mail and never sends, changes, or deletes anything in Outlook. your journal connects straight to Microsoft, with sol pbc out of the sign-in and sync. it scans headers first and lets you choose what comes in before anything syncs; if you already have a mailbox connected, you can switch to Outlook while keeping messages already in your journal.
- you can now pair a device that has the latest solstone app from the network view, confirming your journal's mark before pairing finishes.

### Changed

- when a connected agent can read your whole journal and entities, it can now match people and other entities by their exact saved aliases when looking up an entity in search (without changing the search words), filtering a search by person, filtering activities, or filtering by speaker. connections limited to chosen facets keep aliases excluded.
- connected agents with entities permission can filter the entities list by a partial name, or by a partial alias with whole-journal access.

### Fixed

- when you use both cameras in a glow, your journal now asks the model for a separate description of each view.
- in a large journal, connected-agent searches with recording links or a person filter could be slow, and searching with a person filter could miss a matching activity behind many matches outside activities. both kinds of searches now run faster, and person-filtered searches check activities directly so those matches don't hide them.
- when several recordings arrive together, they take turns using local speech recognition on linux and windows. if the speech model is still starting, your journal tries again after a few seconds.
- pulse can now use quotes from later in a glow. if it takes a while to tell which part of your journal a glow belongs in, the activity includes the beginning too.
- in the journal app on windows, the location pane now explains when setup is blocking a change of journals. if setup hasn't started in the solstone app, you can skip that step and start a new journal or switch to another one.
- in the journal app on windows, you can now select and copy the error message with Ctrl+C when starting a new journal, switching journals, loading your devices, removing a device, or changing local network access fails.
- when you open a location in the map view from the transcripts view, the map view scrolls to the matching record and highlights it. if more than one record matches or none does, you see the whole day. visits and device summaries that cross midnight show both dates.
- when you open a location from the map view, the timeline in the transcripts view now shows the hour you picked, even if the rest of the day takes longer to load.
- in the speakers view, the calendar now has room to load above your voice controls. scroll inside the calendar to see earlier years.
- in the transcripts view, the time beside "latest from" now uses the same 24-hour clock as the timeline.
- on windows, switching to an unfinished journal now enables the "go back" link once its setup view loads, instead of leaving it disabled until you quit and reopen the journal app. starting a new journal when the journal app already lists another journal now offers to go back to the journal you just left. re-running setup on a journal that is already running no longer stalls and fails with "doctor reported no progress for 90s".
- on the stats view, on narrow phones, bar charts fit inside the screen instead of clipping the rightmost day label or pushing bottom-bar labels out of view. the token day switcher is centered, card headings match in size, progress bars leave a small unfilled gap while items remain, and "checked just now" stays on one line.
- on the status view, pending-media checks show the last reading while refreshing in the background. work progress distinguishes a finished check with unreadable items from an incomplete pass, notes that its remaining-history count excludes set-aside items and imports, uses one date format, and removes repeated error lines from inspection details. the "your devices" card now lists failing and recently quiet devices ahead of long-offline ones with matching status badges, card buttons and links align cleanly on phones, and the local-programs note says "your journal's computer".
- on the import view, choosing an app or export further down the page scrolls back to the opened guide instead of landing in import history, and the Apple Health guide tells you to send export.zip to the device you're uploading from. catalog search shows one easier-to-tap clear button, the quick-import context field is taller, and narrow-phone history cards give source labels full width, underline date links, and keep status text easy to read without highlights that stay stuck after tapping.
- on the suggestions view, resolving checked names in a grouped card shows a confirmation message (and names how many remain when resolving part of a group). when a card has checkboxes, the choose button stays disabled until one is checked. automatic review notes that its count is separate from the headline count.
- on the activities view, the next-day arrow stops at your latest day with an activity or scheduled event. timeline, picture, calendar, evidence, and history times use 12-hour format (collapsing equal start and end times), source labels are easier to read, and borders no longer stay stuck after tapping or scrolling. on phones, the intro card stacks its dismiss button below the text, and the detail sheet dims the background behind it.
- across the rest of the dashboard, Oura setup groups its fields with a primary sign-in button and copy buttons for both redirect URIs, and tile cards keep their three action buttons on one row on narrow phones. the today status card tightens its header links on narrow phones and adds short-ID tags when two devices share a name, search keeps date range collapsed until dates are chosen (and places it above the search button on narrow phones), and the "review this report" dialog stacks its labels and full-width action buttons with room above the bottom bar on narrow phones.
- on windows computers with arm processors (arm64), the items view and its count no longer miss a recording added to a past day your journal had already counted.
- on windows, if the journal you switch to can't start, the journal app now tries to switch back and tells you if it can't. if it detects a change to the folder settings during the switch, it asks you to check which folder you want. if you can't save files in a folder, the journal app checks that before stopping your journal.
- in 2.0.111 and 2.0.112, when your journal saved or refreshed a suggested facet description, it could repeat daily processing for recent days (including up to the past seven finished days and yesterday's daily briefing before noon today). future suggestion updates no longer repeat those runs, while editing or choosing a facet's description in settings still updates those days. if your journal already saved a suggestion before updating, it may repeat those recent days once.

## [2.0.112] - 2026-12-17

2.0.112 isn't available on windows computers with arm processors (arm64). on those, your journal stays on 2.0.111.

### Added

- running `solstone mcp` (or `solstone mcp --json`) checks whether your journal's local MCP connection and pairing window are ready and prints the commands to connect Claude Code, Codex, Gemini CLI, or Grok Build.

### Changed

- the `solstone` coding-agent skill now guides local agents like Claude Code, Codex, and Gemini CLI to connect to your journal over MCP with your approval in the agents view instead of calling CLI tools directly. it also installs into the shared agent skills folder and works on windows x64 (64-bit intel or amd) as well as mac and linux. it is added the next time your journal starts after you set up a supported coding agent, even if you removed it earlier. after that, it stays removed if you uninstall or delete it.
- `solstone --help` and `solstone journal --help` now describe the main commands, and CLI connection errors point straight to `solstone mcp` for connecting coding agents.
- when you open a camera during a glow, your journal now picks pictures that show changes in the scene. it brings them together with what you said or typed.
- on updated iphone, ipad, and android apps, tapping a notification from your journal now opens that exact notification, and reading one closes its matching alert on those paired devices when the app is open and connected.
- lines in `solstone journal health logs` now show the time to the millisecond with its time zone offset. when a paired device's connection ends abnormally or your journal stops answering it for a while, the log says how long it lasted. when your journal uses the relay, the log also records when its link to the relay connects, drops, or reports an error.
- on the sources view, you can now turn off the photos source while a scan of your Photos library is running or paused.
- since 2.0.111, on a wide window, activity blocks on the day's timeline in the activities view no longer show their time range. calendar events still do.
- if you already connected a Google mailbox with Google sign-in, disconnecting it or replacing it removes the saved sign-in from your journal, whether or not Google answers. since 2.0.111, your journal also asks Google to remove access to your mail when it can.

### Fixed

- in a large journal, your agent could wait several minutes for a search by person with no search words to finish.
- under email on the sources view, starting a sync or choosing messages to bring in now updates your message counts and clears the checking notice on its own when the sync finishes, without reloading.
- on the status view, exporting service logs now puts each heading and log line on its own line instead of joining them into one unbroken line, and leaves out lines under a service you have collapsed.
- on the thinking view, new runs using confidential processing now show confidential processing instead of local, and earlier runs keep the label they were saved with. the model column shows Qwen 3.5 4B instead of the raw "Qwen/Qwen3.5-4B" id. run groups no longer repeat the exact id when it matches the heading, setup views start at the top when opened, and the last-checked time reflects the most recent passing check.
- on the agents view, the activity date fields wrap instead of clipping on tablets, the browser back button returns from an agent's details or activity log to the agents list, and permission summaries say "transcripts (with audio)" and "screen text (with screenshots)" instead of "include audio" or "include screenshots".
- on the entities view, the selection bar in "possible duplicates" and "look like an ID" stays pinned while scrolling. "look like an ID" adds select all and clear selection controls, and keeping duplicate pairs separate shows saving progress.
- on the transcripts view, source headers and detail tabs fit without clipping on tablets. in search, opening a matched entry formats headings and lists instead of showing raw markdown. on the year view, switching to threads keeps the year header and view switcher visible while loading.
- on the backup view, panels sit inside a framed card with visible expand arrows and aligned fields. in settings, the about section shows readable app names and the sidebar menu fits at tablet height. an empty notifications view uses the full width with "no notifications yet" and "go to today".
- wording in backup, storage settings, agents, and confidential processing setup now says "your journal's computer" so it stays accurate when viewed from another device. buttons, links, tabs, and checkboxes across thinking, transcripts, entities, backup, settings, and sources are easier to tap on tablets and phones.
- on windows, the items view and its count could miss a recording added to a past day your journal had already counted (fixed on windows x64 only).

## [2.0.111] - 2026-12-16

- your journal can now include the prompts you typed in Claude Code and Codex and the replies you were answering. an agent can read these chats only when you have turned on its messages permission, the same permission that covers your written chats imported from ChatGPT, Claude and Gemini.
- your journal can suggest a description from recent activities in a facet. in settings, you can keep that wording or write your own. your journal keeps the words you choose.

- in the speakers view, unnamed voices you hear on more days come first. you can also see which saved voices your journal doesn't use for matching.
- on a wide window, busy days in the activities view now show each title in its own row, and following a link to an activity scrolls your day to it.
- in the experiences view, the story you pick stays beside the list as you scroll. when you return from an activity, you can see which story you came from.
- follow a link to a recording and the speakers view scrolls to it in the list.
- the suggestions view now loads faster when you have many pairs of possible duplicate voices to review.
- the notifications view no longer asks you to select a notification when you have none.
- your journal could miss people and projects in longer glows. it also spent extra time trying to describe the same front camera pictures over and over.

### Changed

- when you connect email on the sources view, your journal now says what it does with the mail you bring in: search, plus organizing and summaries with the model you chose, when an agent can read it, and how optional services treat it.
- when the connection to your journal drops, the journal dashboard now dims behind a centered reconnecting dialog instead of showing a corner notice over the page. it keeps trying automatically with live attempt status and a "try now" button, and clears as soon as your journal is back.
- in the nine languages the dashboard follows (when it opens from an updated app or `solstone` command that passes your language), the notifications view and Home Assistant in sources now show in your language instead of english, along with parts of the settings, backup, status, entities and map views.

### Fixed

- in a large journal, your agent could take several minutes to count activities involving someone or miss them altogether.
- your journal could miss words you spoke in a glow and break the audio into tiny clips.
- when you import older records, your journal is less likely to list you as someone else or to add a person twice because of a middle name. your journal now suggests more possible duplicates for review within the same facet.
- your journal is less likely to add pets or other animals to your people, even when they have human names.
- your journal no longer adds placeholder names like speaker 1 to your people, and a placeholder you delete stays gone.
- if the power went out while your journal was processing a day, it could keep skipping that day after you restarted. your journal can now pick it up again.
- in a large journal, the speakers view, its calendar grid, and the speakers summary on the more view now load faster instead of timing out.
- in a large journal, loading the items count on the more view and opening the items view now finish faster instead of timing out, and the counts match.
- on the entities view, your own person card no longer offers a hide option. unhiding from the hidden banner now shows errors right in the banner and confirms when it succeeds.
- on the entities view, the hidden folder no longer shows unrelated tidy-up cards. on phones, entity rows and facet picker rows are easier to tap, and detail tabs wrap without clipping. the facet picker marks the current facet with a checkmark.
- on the items view, device screenshot cards now skip the "text recognized from your screens" line when picking titles and previews, and quick-imported audio recordings appear under transcripts instead of notes.
- on the stats view, the audio processing bar no longer rounds up to 100% while items are still pending. the token-activity next-day arrow disables on today, storage sizes use GB, MB, and KB consistently with settings and backup, and tapping refresh shows "checked just now" when stats are already up to date.
- on the settings view, phones now show a settings heading and full-width labeled section picker at the top, and the guide's link to held-back errors in status is titled "quiet notifications" so it stays distinct from the notifications tab.
- on the today view, devices with turned-away uploads and active devices now sort ahead of older quiet devices, "what this summary covers" is easier to tap and reads more plainly, and names in activity lines no longer show backtick marks.
- on the transcripts view on phones, the hour labels at the bottom of the day timeline stay clear of "midnight" without overlapping.
- on the tiles and network views, tile sizes use KB and MB, technical details tuck into an expandable section, and network device details display readable app names.

## [2.0.110] - 2026-12-15

- confirmation dialogs on the entities and imports views (such as merging an entity) now open visibly instead of staying hidden and leaving the page unresponsive.
- on the year view, tapping a day now separates the date label from "open →", wraps inside its pill without spilling onto the grid, and stays inside the screen near the right edge.
- on tablets, the backup view no longer leaves a wide empty gap beside the navigation rail, and backup storage sizes now use GB and MB consistently with settings and thinking.
- on the imports view on tablets, import history now stacks into readable cards instead of hiding columns off-screen behind tall blank rows, the search placeholder fits without clipping, and back links are easier to tap.
- on the thinking view, processing details now show plain processing and model labels instead of internal names, confidential processing setup no longer repeats headings, setup screens no longer leave the main intro above the back link, short button pairs stay side by side on tablets, and the back link is easier to tap.
- on the status view, devices that haven't added recently now sit under a "not adding recently" heading with a secondary label when two pairings share a name, wrapped "manage in network →" links stay right-aligned, and the backlog check scans days in parallel and reuses recent results so status loads faster on larger journals.
- on the more view, the transcripts card now waits until indexing finishes before showing its "since" date instead of jumping across partial dates while warming up.
- on the agents view, setup notes no longer mention keeping the journal open on a phone, connection cards stack cleanly on tablets, status labels are easier to read, the activity filter button aligns with its controls, the suggested tiles card drops its stray bottom divider, and the back link sits above the heading.
- on the entities view, a failed merge preview now explains that nothing was changed, post-merge confirmations sit cleanly above the list, selection buttons omit "0" when nothing is selected, detail note counts match the moments tab, "also known as:" uses lowercase, and the facet clue badge is clearer and easier to read.
- on the entities view, category pills wrap instead of clipping off-screen on tablets, possible duplicates includes a clear back link to all entities, "merge and aliases" replaces "identity trust", "review merge" scrolls straight to the merge preview with zero-count lines omitted, and controls are easier to tap on tablets.
- in journal integrity, unlisted facet cards explain in plain language what adding or moving one to the trash does, media error notices and dialogs avoid internal "segment" wording, and adjacent links have clear spacing.

### Added

- connect Home Assistant in sources to see arrivals, doorbell rings and other changes at home alongside the rest of your day. agents can read these moments only when you turn on home for that connection.
- your journal now keeps a history of its notifications in a new notifications view, opened from today, the status pane, or more. it holds weekly reflections, notices about devices and agents that can reach your journal, and warnings. you can mark notifications read or remove them, and reading one there closes its alert in browsers where you turned alerts on.
- in settings, a new notifications section lets you turn on alerts in this browser, send yourself a test alert, and pause alerts for one paired device without unpairing it.

### Changed

- first-run setup across the journal apps, browser setup, and `solstone journal init` now prefills your name from your computer so you can confirm or edit it, and asks for your name when none is available.
- on linux, the install script now speaks the language of the solstone install page you copied the command from, and stays in english when it cannot show that language.
- in the nine languages the dashboard follows (when it opens from an updated app or `solstone` command that passes your language), glow, ChatGPT plugin setup, import statuses, and parts of the map, speakers and suggestions views now show in your language instead of english, and the telugu import and export wording is corrected.
- settings now won't save a generic name like "owner" or "user", or a name with line breaks or tabs in it.

### Fixed

- checking whether your journal is running now responds right away instead of waiting up to five seconds for the next status update, preventing occasional timeouts.
- changing your name, aliases, or email addresses in settings now updates your own person card in the journal instead of keeping the old name.
- when your name isn't set in your journal, stories, daily briefings, and experience summaries no longer show placeholder labels like "Owner" or raw "$name" text.
- in the journal window of the solstone app for linux, screen frames on the transcripts view could appear as a dark rectangle with only object boxes drawn over it, and their thumbnails could appear blank. screen frames and thumbnails now appear normally.
- on linux computers with newer nvidia drivers and a supported RTX 30, 40, or 50 series GPU, local built-in thinking could fall back to Vulkan instead of using CUDA. your journal now detects CUDA on those drivers and uses it.
- when you asked your journal to process a day again, the request could stay queued for good if all that was left on the day was a recording it can't read. the request now finishes once nothing left on that day can be retried. if that recording changes, the journal still tries it again.
- in a large journal, the daily speaker suggestions check could time out before finishing. it now checks matching voices and saves updates in one pass.
- background thinking could stop with an error on a recording when two checks ran on it at the same time and one had nothing new to add. it now finishes cleanly instead of setting that check aside.
- failed imports now explain which step stopped and what to check next, instead of showing labels like execution or publication.
- on tablets, the activities view now uses a single-column timeline with a bottom detail sheet so overlapping blocks stay readable, and the import view switches to a two-column card grid so badges don't wrap onto three lines.
- on the today view, expanding the list of devices awaiting their first upload now stays open across live refreshes, and today and yesterday share the same time casing and activity header layout.
- on the thinking view, pending backlog days in runs now collapse behind a summary instead of pushing runs off the screen. when confidential processing is active, the local and your own model cards no longer show as using a custom endpoint. thoughts per hour now mentions tapping bars and lays out its four summary cards in a balanced two-by-two grid on tablets.
- on the agents view, recent activity now shows plain counts with a single note when only part of the history was checked instead of "at least 0", maps tool names into plain labels, and keeps date filters paired.
- on touch tablets, buttons and links across the status, agents, backup, and today views are easier to tap, and links beside removal actions in the integrity section are underlined and spaced apart.
- on the status view, paired devices that have been quiet for under two hours are shown as quiet instead of offline and no longer trigger the top warning banner. service and active-run names replace internal labels, services take the full row width in system vitals, the integrity badge stays hidden while loading, and large counts use commas.
- on the backup view, the heading no longer sits on a stray white strip, the export link is underlined, media-offload limits include short descriptions, and unavailable offload estimates stay hidden while media offload is off.
- on the sources view, active devices now sort first with unused devices tucked into a collapsible section, duplicate device names are distinguished on device cards, unconnected syncs appear once instead of repeating in two sections, and the search placeholder fits cleanly on tablets.
- dialogs opened from the tiles and agents views now dim the left navigation rail along with the rest of the window.
- on the tiles view, the browser notice no longer mentions checking for updates, unpinning says "unpinned" instead of "removed", and file and address prompts use plain wording.
- on the body view, the empty state now points directly to Oura and Garmin in the sources view when running on a computer, instead of a command-line guide.
- on the speakers view, the known voices sort menu aligns cleanly inside the card margin, voice details stay hidden until measured, and empty voice-quality groups read more clearly.
- when an image or document import ran into trouble while saving to your journal, or when an import's outcome couldn't be confirmed, the imports view could show it as failed while processing the file. it now keeps failed, unconfirmed, and unavailable statuses separate as the import finishes and when you check it later, and reports when saving was the step that failed.
- on the sources view, Plaud, Granola, Bluesky, Garmin, email, and folder photos no longer show red attention alerts for temporary network hiccups, rate limits, or offline external drives. real sign-in, membership, and storage problems for Oura and the other sources show up with what to do next. Bluesky rate limits show the clock time your journal will try again, and the "in progress" strip no longer shows a warning highlight when only uploads are running.
- on the sources view, paired device cards now show when items aren't reaching your journal and link to the network view. folders needing attention appear in "waiting on you" and the sources badge. when a manual check in Granola, Garmin, or Bluesky can't start, the error shows inline instead of stopping silently.
- on phones and tablets, short cards in the activities view now wrap inside their borders instead of widening the page, hiding the bottom bar, and clipping detail sheets.
- the suggestions view now loads faster, stops suggesting facets that already exist, and shows a short confirmation with undo after dismissing a facet suggestion.
- in the suggestions view, grouped name questions now show readable day links instead of internal source codes, and batch checkboxes are larger for touch and hidden when a card has only one question. facet evidence links stand out clearly, evidence and duplicate-voice times match the journal's time format, wrapped group counts stay aligned, and voice clips load on tap instead of loading every audio player at once.
- in the items view, library photos now show readable titles and clean descriptions without raw `library_photo` headings or repeated metadata, and link to "open this day" instead of "open in transcripts". notes, documents, and transcripts now include a close button on narrow screens.
- in the items view, summary counts load faster, and photo and screenshot galleries show fewer items per page without reloading when you pick one. raw "generic" import labels now read as "imported files" with readable dates (and clock times when multiple imports share a day), the tab bar fades on the left edge when scrolled, items no longer repeat their title in the preview or header, and item and import times match the journal's time format.
- on phones, pin controls on the more view and pin prompts are now hidden where there is no side rail. on the more view, status summaries load a few at a time and reuse recent results instead of fetching everything at once, and the body card notes connected sources as well as imports.
- on the stats view, the facets and activities intro line no longer touches the facets card border, and the heading uses the standard text color. routine daily catch-up no longer turns the all-time pending count red, the catching-up day row is easier to tap, the selected day heading in token activity matches the date picker format, and the activities chart groups smaller categories into "other" so colors stay distinct.
- on the network view, devices inside each group now sort newest-first, and devices that added material within two hours stay in "added recently" instead of "quiet for a while". neutral status badges stand out clearly against device cards, device details have readable spacing without cramped labels, the page has a main heading, and the two icons in your journal's mark have room between them.
- dialogs on phones now keep clean side margins, and the network pairing dialog dims the bottom navigation bar along with the rest of the screen and pairs its error message with a matching "try again" button. on the today view, the integrity warning formats large counts with commas and is easier to tap. on the search view, submitting an empty search focuses the search box with a plain inline hint instead of a browser popup.
- on the year view, the threads tab now pages long lists with "show more", combines repeated place and name rows, and formats large counts with commas. on the days grid, the year number now has breathing room beside January.
- on the transcripts view, overlapping screen, browser, and photo blocks now appear side by side on the day timeline so every block can be clicked. following "open in transcripts" for a location-only entry from the map view now centers the detail timeline on that time of day and links back to the map. the timeline key now explains failed blocks and makes the pages color easier to spot, column headers wrap so device and source labels stay readable, and the day header now sits on a readable panel at night.
- on the experiences view, the share sheet now dims the left navigation rail and fits its content instead of stretching full height. empty sharing tabs stay compact with clearer sign-in guidance. "show hidden" is reachable from the top bar whenever hidden experiences exist, without repeating unhide buttons at the same time. save and cancel buttons stay visible while you scroll edit and new-experience forms, long photo captions trim cleanly, primary buttons stay readable on hover, and new experiences default to the active facet.
- on the map view, zoom controls and the scale bar on the day map stay clear of town labels. the day view, its "why these words" notes, month details, and place views credit photos instead of calling them phone visits and refer to your device rather than assuming a phone, and the week view labels visits by device when more than one device reported. place visit lists now load in pages instead of hundreds of rows at once, and open visit times use plain wording instead of ellipses. all map views now share one consistent tab bar and readable headers at night, and small scale, legend, and weekday labels on the month view are easier to read.
- on the today and week views, the connections card gives names room so badges no longer overlap them, and badges are larger and easier to read. links beside text stay underlined, and the week view has desktop card margins and a link back to today.
- on the settings view, storage, "leave out other voices", and trash no longer scan until you open those sections. vision category instructions edit in a multiline box and only save when changed, and network errors show plain wording instead of raw browser messages. transcription, profile, storage, and vision settings use plainer wording and consistent GB units, the facet detail view's back link and delete button stand out clearly, and switching sections resets scroll to the top.
- on the sources view, desktop layouts now center within a readable width instead of stretching edge to edge. large counts in the export, experiences, and more views now format with commas.
- when a paired device cancels a request or drops its connection while your journal is still sending it a large reply, your journal now stops that reply right away instead of holding it for up to a minute.
- on a computer paired with your journal, `solstone link serve` now answers header-only (HEAD) requests without a body or an invented content length of 0, and keeps the date of the replies it passes along.
- your journal no longer replaces its delivery record (the one file for when each paired device was last seen and what it delivered) when that file is a link. it leaves the link alone, and forgetting a device is refused until you replace the link with the real file or remove the link.

## [2.0.109] - 2026-12-13

### Added

- with the solstone app on linux, you can open a glow, a space to speak or type into your journal, and find it on the day you made it. your journal also uses your glows in summaries and entities, and agents can read those without being allowed to read the glows themselves, which is a separate permission that starts off.
- you can now upload a .tile file in the tiles view or ask a connected agent to make a tile for you. by default, each connected agent can read the files in any tile and suggest tiles and updates. you choose which suggestions to add. you can turn off tile suggestions for each connection in the agents view.

### Fixed

- after replacing your recovery key, make a new backup before you restore. your journal now needs a backup that contains your current key, even when you choose to restore older memories.
- when you connected ChatGPT to your journal through your own domain, you could get a 403 error before you could enter your pairing code.
- on windows, setup could ask you to try again even after your journal had started. if windows is slow to respond, setup now checks again automatically.
- when you connect an agent, your journal now provides solstone's icon, name, short description, and solstone.app link so apps like Claude can show them instead of a placeholder.
- your journal now keeps its recovery key when you turn off backups or another copy of your journal takes over backups.
- when reporting an error from the journal dashboard without specific error details, the report now uses "dashboard error" instead of an internal name.
- on the agents page, the ChatGPT plugin setup steps in "connect an agent" now match ChatGPT's setup screens on chatgpt.com: choosing "Set up solstone", entering a required name and description, and pasting your solstone.me address into the server URL's address field instead of a "journal URL".
- on the year view, switching to threads now reads only the selected year, and an error keeps the year and view controls visible so you can switch back to days.
- on the today view, the integrity check status now sits below the attention list with an info marker instead of an alert ring, so the attention count matches the rows beneath it, and review counts in "ready to shape" use commas in large numbers.
- on the map view, place date ranges that cross years now include the year. photo-based visits on place pages and in the month view are labeled "from a photo" with a single clock time. the day view says "from your photos" when more than one photo appears. top navigation marks day, month, and places when you're on them, and "why these words" shows an arrow so it's clear you can open it.
- on the import view, past import detail pages now sit in a centered, readable-width column and label created files with their day. when an import has a long internal device ID, import history shows where it came from instead. quick import drops step numbers from the file-drop and paste boxes. import guides link back to imports.
- on the export view, the full-copy option now says "counted so far" while it is still working out the size instead of showing a partial figure as "about".
- in settings, every item in trash now has a direct recover button alongside bulk selection.
- on the experiences view, the desktop layout now centers inside a readable width, and opening a page no longer draws an outline around the whole page or its heading.

## [2.0.108] - 2026-12-12

### Added

- you can now connect Bluesky and Atmosphere accounts in sources to bring public posts, replies, quotes, reposts, likes and Standard.site articles into your journal. signing in verifies you control the account without asking to post or change anything on it, and your journal reads directly from your account's host. before anything is saved, you choose which kinds and how much history to bring in. you can connect multiple accounts, pause or change each one later, or disconnect while keeping everything already in your journal.

### Changed

- connected agents are now nudged to read your photos, imported screenshots, and profile pics in batches instead of one image at a time, to help cut repeated per-image approval prompts when building photo-heavy pages.

### Fixed

- a malformed time zone in a Telegram export could interrupt an import. your journal now keeps the message without guessing when it was sent.
- in a large journal, your agent could wait a long time to find places or calendar events for just a few days.
- on thinking, leaving a provider's key settings now closes the "clear key" confirmation so you can't accidentally clear another provider's key.
- on thinking, the prompt to choose a Gemini model now appears only in Gemini settings. if you clear a provider's key while confidential processing is on, turning it off no longer switches you back to that provider.
- in suggestions, older recordings that have no audio file no longer show empty audio players. multi-name groups under "names to clarify" now start unchecked so you choose only the names that match one entry, and automatic review times use the journal's date style.
- switching between documents, notes, transcripts, photos, and screenshots on the items page no longer re-scans your whole journal on every click. switching tabs keeps the tab bar visible instead of blanking the page, and tapping an item on a phone scrolls straight to where you read it.
- on a phone, overlapping activities now stack at full width so titles and times stay readable and easy to tap, and the detail sheet keeps its actions below the scrollable text instead of cutting across lines. hiding an activity no longer leaves its notice up after you unhide.
- the today page now tucks devices awaiting their first upload into a collapsible summary, and network now labels upload failures "uploads turned away" to match today and status.
- tapping a known voice on speakers now opens the day that voice last appears in your journal instead of always landing on today. the filtered day view adds a "show all speakers" button to clear the filter, and the empty detail panel is now hidden when a day has no segments.
- on network, status labels no longer show a duplicate icon.
- on stats, the selected day in the 30-day token chart no longer draws a clipped vertical line, backlog action buttons are easier to tap, and repeated units are removed from the summary cards.
- on entities, "review merge" has a visible button border, detail tabs scroll in one row on a phone, and list filters, page controls, and date links are easier to tap.
- on a phone, the bar marking your current tab on the bottom dock now sits above the tab icon. day headings in search and the filter box on the more page are easier to tap.
- search results could be out of date after you removed a person from a large journal.
- search could keep showing files from a folder after you replaced that folder with a file.
- on thinking, your own model's key check could still say your key worked after a provider hit its usage limit. it now says the provider is out of quota, and clicking "check again" also checks your chosen model and updates thinking status.
- the private network screens now show in your language, like the rest of the dashboard, instead of staying in English.

## [2.0.107] - 2026-12-11

### Added

- the network page now offers private network, which lets your devices reach your journal from anywhere through a relay sol pbc runs, with no sign-in. if you haven't turned it on, it stays off until you do, and you can turn it off there.

### Changed

- agents now receive shorter instructions from your journal when they connect, cutting what those instructions add to an agent's requests by roughly two-thirds without changing what your journal's tools can read or do.
- when a connected agent lists your activities, each page now says how many activities and how many days it returned, whether more are available, and when the page is cut short.
- in the whole-journal view on entities, each person or thing's page now leads with a profile header and tabs for moments, connections, facets, and manage, plus voice for people, putting notes first while loading other tabs when you open them. opening a whole-journal link to someone or something goes straight to their page without loading the full list first.
- saved voice samples now play with their spoken line on both a person's voice tab in entities and each known voice card on speakers, where you can listen and remove a mismatched sample inline.
- the tool list a connected agent receives from your journal is trimmed again, cutting what it adds to an agent's requests by about a fifth without changing what your journal's tools can read or do.

### Fixed

- export now shows live sizing progress while measuring your journal, and you can start preparing an export without waiting for the size estimate to finish.
- sources shows paired devices and other syncs right away while photos finishes loading.
- storage and media offload measure faster. media offload shows when it's loading, and storage retries cleanly if a measurement fails.
- the today badge in the sidebar now counts overnight processing issues on every page instead of changing as you move between pages. status notices on the today page are set apart from attention items, and paired devices on the today page show their current name, matching status, sources, and network.
- on the status page, extra integrity maintenance items tuck behind a control, unlisted facet folder cards show their folder path, and set-aside items that can't be tried again group by day and reason instead of listing every recording.
- the route options on the agents page now appear as tabs instead of radio buttons. settings buttons and sidebar tabs are easier to tap, and vision guidance, redaction rules, and activity descriptions or instructions in settings now open for editing on a single tap or click instead of requiring a double-click.
- backup hides its "set up backup" button while encrypted backup operated by sol pbc is working, and backup and status now use the journal's date style for dates and times.
- connections on the today page and entities page no longer get crowded out by everyday words or short names matched inside contractions. your journal no longer counts transcript word matches as connections and clears older ones when it catches up. messages sent as "Me" now point to you instead of a separate person, self-references like "Me" or "I" are no longer added as people, and other pronouns or relationship words without a name are less likely to be added.
- your journal no longer keeps skipping a photo after you unhide it, restore it from Recently Deleted in your Photos library, or put it back in a folder you've added. once your device reports the photo again, or includes it in a full rescan, it can go into your journal.
- your journal no longer loses part of its list of the photos on your iphone, ipad or mac if it stops while saving a change. photos still on your device are no longer skipped when the device sends a change again after a dropped connection.
- the items page opens faster, and so do its tabs, on journals with a long history. to show one page it read every transcript in your journal in full, and which facet each recording belonged to; it now reads those only for the items on the page. searching still reads everything. on one journal with about 97,000 items, once the page is open, switching tabs went from about 6.5 seconds to about 4.
- opening the today page does about half the work it did. the daily briefing worked out everything the today page shows just to keep its own part; it now reads only what the briefing shows.
- with the location accuracy download installed, the map's list of places and the places on the year page load in about half the time or less. looking up each place's name read the same parts of the download over and over; places near each other are now looked up together. on one journal with about 400 places, the list went from about 7 seconds to about 3.
- your journal does less reading in the background while it checks which days still need thinking. on every pass over your days it reread its own settings once for every recording, to work out today's date, and reread each source's details once per recording rather than once per day.
- the stats page's day picker opens faster once you've opened it, on journals with a long history of thinking. it reread every day's usage log each time to find the days that had any; a past day's total is now kept while your journal runs, until its log changes.
- the search page no longer keeps your journal busy while the index rebuilds. it checked the index's progress every few seconds by rereading a month of indexing records each time, which took up to several seconds per check on a large journal; it now reuses the status page's latest check, refreshed about once a minute.
- opening a place on the map, or saving an edit to one, is faster: it no longer works out every place in your journal first. on one journal with about 400 places, each place took about 6 seconds to open.
- the suggestions page, and its count on the more page, load much faster on journals with many suggestions that two speakers are the same person. your journal checked whether each recording was in the trash once for every suggestion that used it, and worked out the whole list just to count it. on one journal with about 8,000 of them, the suggestions page went from about 20 seconds to about 3, and the count on the more page, which could be missing there, now shows in under a second.
- in the nine languages the dashboard follows (when it opens from an updated app or `solstone` command that passes your language), more of it now shows in your language instead of English, including photos in sources, the agents app, activities in facets, and parts of entities and transcripts.
- on linux, `solstone journal setup` now refreshes an older `solstone` launcher without `--force`.
- after your journal restarts, or your connection drops and comes back, the status pane and the today badge now refresh right away instead of waiting up to a minute.

## [2.0.106] - 2026-12-10

### Added

- you can now give Thunderbolt on the web (app.thunderbolt.io) access to your journal over solstone.me, including directly from your browser.

### Changed

- connected agents now receive shorter descriptions for your journal's tools, cutting what those descriptions add to an agent's requests by roughly half without changing what those tools can read or do.
- when you correct who spoke in a recording, who you spoke with on the today page and the entities page now updates once your journal next catches up in the background, rather than on the next page load.
- the year view shows its days sooner. places and names now load when you open threads, and while the year loads the page says so instead of staying blank.
- the day pages, entities and the agents app now say a day the same way: today, yesterday, a weekday within the last week, then a date. request times in the agents app read the same way.
- an entity opened from a link loads sooner, because it no longer waits for the whole list first.

### Fixed

- opening photos in sources, or syncing your Photos library from an iphone, ipad or mac, could keep your journal busy for minutes on journals that received many photos from older versions of the solstone app: your journal re-read its list of every photo it had received, once for each older photo. it now reads that list once. on one journal holding about 27,000 received photos, opening photos in sources went from about 100 seconds to about 2 seconds.
- the today page and its daily briefing load several times faster on journals with a long history: on one journal with two years of recordings, the today page went from 6 to 15 seconds down to about 2 or 3.
- on linux, running `solstone` against a private `solstone link serve` endpoint with `SOLSTONE_JOURNAL_SOCKET` (or against an explicit `SOLSTONE_CONVEY_PORT`) no longer fails with `"couldn't reach the selected journal."` when `SOLSTONE_JOURNAL` isn't set. previously, the `solstone` launcher installed in `~/.local/bin/solstone` always set your default journal folder even when a socket or port was given. if it still fails after you update, run `solstone journal setup --force` to refresh that launcher.
- when an agent tried to connect before you made a pairing code, some agents showed a JSON parse error instead of the message asking you to make a code first. your journal now returns those connection errors in the standard format agents expect, so they can show that message.
- linking photos and screenshots to activities no longer stops on days that also have a facet folder that isn't listed in settings, and days that had already stopped retrying try again automatically after you update.
- while catching up on imported history, your journal could add a duplicate person when someone already in another facet appeared under an alias or email address, when two people shared an alias, or when one of your own aliases or email addresses from profile settings appeared. your journal now links the person it already holds when the match is clear, leaves ambiguous names and same-name entries of a different kind (like a person and a company) alone, and keeps your own aliases and email addresses from being added as separate people.
- when your journal is briefly busy with people, things, or trash, finding who and what came up in a segment no longer stops on the first overlap or gets set aside for manual retry. your journal now checks first before asking a model and tries again on its own once the other work clears, while still setting it aside on the status page if it stays blocked for more than two hours.
- deleting several people or things at once is faster on journals with many facet links. before, your journal read every facet link four times for each person or thing in a bulk delete; it now reads them once when starting the delete and once as each one moves to trash. if a facet link can't be read during the move, the entities page now keeps that person or thing marked as not moved instead of saying it's no longer listed, and `solstone call entities delete` reports the unreadable link.
- the today page, the status page and `solstone journal doctor` no longer keep reporting that your journal couldn't accept uploads from a source on a paired device after you turn that source off. if you turn the source back on without a successful upload, or if a newer upload is turned away, the warning appears again.
- your journal no longer leaves a retry note or extra lock files in `health/work-retry/` each time it looks for a document to read or finishes routine background work. nothing ever acted on those old notes or listed them, and daily housekeeping now clears the old notes and lock files that built up there. thanks @dvanduzer for the report (#436).
- if the year can't load, the page now offers "report this", with the details behind the error.
- on the map, a time from a device whose clock is set to another time zone now shows that clock's offset, so a time that seems to jump back says why.
- thinking setup now marks the active option with the dot its intro describes. it no longer repeats the endpoint notice or tells you to change your model in setup while you're already there.
- hiding an entity now shows a notice with an unhide button, and the counts of names that look like an ID and possible duplicates update right away.
- while an entity loads, you can merge it once it's ready, and buttons you can't use yet look unavailable.
- voice sample links on speakers and entities now use the journal's link color.
- import no longer stretches across very wide windows.
- the report dialog says there are no recent errors instead of showing an empty box.

## [2.0.105] - 2026-12-09

### Added

- with an updated solstone app on linux, windows or mac, you can now choose which photos come in from a folder you've added. the dated photos your journal keeps appear on the days they were taken, as small previews by default. in sources, you can choose how far back to go and whether to keep original photo files from now on.

### Changed

- connecting an agent in the browser now verifies your pairing code first, then lets you choose everyday access, everything, or custom access on step two. everyday and everything show what's included and what's left out in the same list (shared memories stays opt-in under custom); in custom mode, uncheck "all facets of your journal" to limit the agent to specific facets instead of your whole journal, and extra options appear only when their kind is checked. new agent connections default to everyday kinds (summaries, entities with profile pics, transcripts, calendar, notes, and documents), no longer including screen text and body by default (they're opt-in now), without changing existing connections. editing an agent's permissions in agents now uses the same whole-journal checkbox, quick presets, and grouped kinds.
- on a paired device, turning on agents on your network now requires local network access to already be open on the computer running your journal. when your journal is closed to devices on your network, the agents page tells you to open local network access there first, while turning agents on your network off and changing agents on the same device as your journal still work from any paired device.
- on the transcripts page, four or more photos or screenshots from the same minute or close together now group into a single block under "detail" showing how many are there instead of squeezing into thin strips. click or tap the block to open the first one, then step through the group with previous and next above the view; in select mode, clicking or tapping the block selects or clears the whole group at once.
- the today page no longer shows a small status icon beside its status link, since its top card already shows how your journal is doing. the badge on today now reflects journal and source issues and unconfirmed journal status, rather than live-update disconnects on their own or unread quiet notifications on status.
- when viewing a person or thing across all facets on the entities page, identical notes held in more than one facet now fold into a single row showing each facet and day. choosing a single facet still shows every note in that facet as stored. in the all-facets view, editing updates every copy, "hide note" hides it from every facet with undo, and "keep in one facet…" keeps it in the facet you choose and hides it from the others with undo.

### Fixed

- security fix: `solstone link serve` now checks which account is asking before it answers. before, any account on the computer could use its port to reach your journal with your full access. `solstone link open` opens your journal in your browser with a link that works once, and `solstone link status` shows who can use the link and its private endpoint. `solstone` commands that reached it with `SOLSTONE_CONVEY_PORT` now need `SOLSTONE_JOURNAL_SOCKET` set to the private endpoint `solstone link status` shows, with `SOLSTONE_CONVEY_PORT` unset. a script or another account's program that calls the port directly keeps working if you start the link with `solstone link serve --open`, which lets any account on the computer use the port again.
- your journal no longer leaves a retry note in `health/work-retry/` each time it looks for a document to read, including when there was nothing to read and when a document import finished fine. nothing ever acted on these notes or listed them, and the ones already there stay. thanks @dvanduzer for the report (#436).
- with the solstone app on a mac, your journal was misreading the names of the app's screen and audio files. a screen that hadn't changed was described again from scratch every few minutes, and with more than one display, a change on one of them could go unnoticed. transcript lines and screen labels also showed a stray number like `143022`. your journal now reads those names correctly.
- the status page's check for damaged transcripts skipped most screen transcripts from computers, every audio transcript from the solstone app on a mac, and any named for a microphone or system audio. it now reads them, offers to repair them, and tells you if a recording they name is missing. repairing a browser or audio archive transcript also no longer leaves its set-aside lines to be reported as damaged again.
- when a model kept writing the same line about one screen until it ran out of room, your journal set that screen aside and tried it again, and the model looped the same way each time. your journal now keeps what the model wrote about that screen, with the repeated line written once, the line it was cut off on left out and a note that the text was cut short. screens already set aside for this get one more try. the status page also kept set-aside work off its list each time your journal started checking your days again, until the check reached the day it belongs to; it now stays listed. and the notes your journal keeps in `health/incomplete-answers/` when a model doesn't finish an answer now also include text answers that run out of room. thanks @dvanduzer for the report (#435).
- deleting an import no longer takes so long on a journal that holds thousands of people. while removing the import's voices, your journal read every person again for each person it checked, even when the import held no voices. it now reads each person once. the speakers page also loads faster on a journal with many people.
- the trash page in settings and search are faster on a journal that holds thousands of people. the trash page was slow to open when it held many people or things, and search took longer to catch up after many recordings came in, because your journal read every person again for each item. working out who spoke in a recording, deleting many people or things at once and matching faces in photos are faster too.
- a recording that arrives with a note from another app saying no transcript was made is now transcribed. before, your journal took that note for a finished transcript, so the recording, and the thinking for its day, stayed waiting. "leave out other voices" still applies to these recordings, if you've turned it on.
- the status page now loads faster on large journals. after it first loads, it shows its most recent check of your search index while it runs a new one, instead of waiting for it.
- thinking on imported days now starts sooner: your journal turns to them right after your most recent week and any days you've asked about, instead of first going through every older day.
- the status page and `solstone journal doctor` no longer show a day as stuck because of earlier failed retries once all of that day's write-ups are done. if what's left on a day is something only you can settle, the status page no longer says "waiting to retry automatically".
- very short recordings (under a second, or ending right on speech) are no longer skipped as having no speech when they contain real spoken words. new transcripts now store accented and combined characters in one consistent form, and on linux and windows, long recordings with local speech-to-text no longer repeat or drop words or split them where parts join.
- if something else already has your journal's address when it opens to devices on your network, it keeps its previous setting and restores access on the computer running your journal when it can, and lets you try again without restarting.
- filtering notes by facet on the entities page previously counted only the notes already loaded and didn't load older ones when a facet was chosen. the facet filters now show full per-facet counts, and "show more" loads older notes within the facet you chose.

## [2.0.104] - 2026-12-08

### Added

- once thinking is set up, your journal now automatically links nearby or matching screenshots from your devices, photos from your Photos library, and imported photos and screenshots to your activities to help you recall what happened. it does not copy image files or merge activities. open any linked picture in the activity panel to view it, staying in the page when dashboard lock is on. you can remove a link with undo and restore while keeping the picture in your journal, or move it to another activity on that day or an adjacent day near midnight, and your changes hold through later thinking. connected agents see a linked picture only when their permissions cover that kind (photos, or screen text with include screenshots) and the picture's own facets.
- the journal dashboard (when opened from an updated app or `solstone` command that passes your language), the `solstone` command-line tool (from your terminal language or `SOLSTONE_LOCALE`), and the journal app on windows now follow your language across nine additional languages: Latin American Spanish, German, Italian, French, Thai, Hindi, Telugu, Burmese, and Simplified Chinese. opening the dashboard directly in a browser, or from the solstone app on mac, stays in English for now. under settings › profile ("your journal's language"), you can also choose English or any of those languages except Burmese so your journal writes summaries and write-ups in that language; Burmese summaries and write-ups stay in English for now.

### Changed

- sources now always shows the photos row and opens its page on every journal, even before an iphone or ipad is paired, or when photo sync is turned off in your journal config. until an updated solstone app on a paired iphone or ipad connects, the row and page no longer assume you have one paired.

### Fixed

- security fix: updated the library your journal uses to read JSON data. the update fixes a way specially crafted data, such as a file you import or a reply from an online service your journal uses, could crash your journal.
- security fix: photos from your Photos library that were still awaiting your journal's decision, or that it left out, could appear in experiences, including experiences you share. they now stay hidden.
- security fix: on linux, updating your journal from an archive you downloaded yourself now checks the archive's signature with your installed journal's own update checker and remembers the newest release it accepted, so a swapped or older archive can't replace your journal.
- when your journal is stopped, local `solstone` commands now tell you to start it with `solstone journal up` again instead of asking you to set `SOLSTONE_CONVEY_PORT`. if a different journal is running or `SOLSTONE_JOURNAL` points to another folder that can't be verified, local commands still stop without sending the request.
- `solstone` imports of large files no longer stop after three minutes while the transfer is still moving.
- photos from your Photos library whose descriptions couldn't finish, including photos brought in before this update, now show that they couldn't be described after six automatic retries instead of leaving the description blank. retries for a photo also stop right away when the model returns an incomplete reply that can't be retried. thumbnails on the photos page in sources now load.
- a photo from your Photos library that your journal already kept is no longer brought in a second time when only its saved decision is missing.
- when thinking keeps failing, your journal gives each day you asked it to process a turn before it retries a day that failed. the status page and journal doctor show when your journal is waiting to try again.
- running `solstone journal experiences detect` again on a day your journal had already grouped no longer reports 0 experiences. it now counts the experiences it found already in place and says how many, and with `--json` it lists them.
- your journal now clears old run logs even when a single folder holds tens of thousands of files.
- your journal no longer retries a past recording over and over when there is nothing left in it to process. each retry left two log files in that day's `health` folder, so one day could gather tens of thousands of them.
- your journal can now bring in photos from your Photos library, once you choose how far back, on a paired iphone or ipad running ios 26 or ipados 26. when another paired device running ios 27 or ipados 27 is already active, your journal keeps picking photos from that device instead of switching or stopping.
- thinking about a busy calendar on your screen, or a stretch with many people and things in it, could run out of room before it finished, the same way on every try, and stay set aside. your journal now keeps a calendar's first 16 events and a stretch's first 16 names, whichever model you use. with local thinking, or on your own endpoint if it keeps to the list limits the journal sends, that lets it finish. work set aside this way gets one more try with this version.
- photo descriptions under an experience's moments no longer show stray backslashes, such as `edge\. No faces\.`, and now read as written.

## [2.0.103] - 2026-12-07

### Added

- in the journal app on windows, you can now start a new journal from the location pane, restore from a backup during setup (opening the restore page in your browser before your mark is locked), go back to a journal you left while setup is open, and switch back to other journals on this PC. starting a new journal refuses overlapping folders. starting and switching both stop the current journal, leave its folder untouched and keep your startup and port settings.
- settings › transcription now says which languages transcription works in, with the full list under "which languages", and invites you to tell us how it works for yours.

### Changed

- if you use the arm64 build of the journal app on windows at 2.0.102 or older, it can't install this update itself, so download the windows arm64 setup for 2.0.103 and run it once over your current install: your journal, settings and choices stay, and later updates arrive in the app.
- on windows, manual checks and daily automatic updates now also check a post-quantum signature (ML-DSA-65) alongside minisign before using what they download, and updates now move forward only.
- email attachments you choose now save to your journal during email sync, and your journal reads them afterward in the background without holding up sync. when keeping original files is off, your journal removes each saved copy once it finishes reading that file or finds it can't be read. files waiting on a local reader or a thinking model stay in your journal with a waiting status, including PDFs on devices where your journal can't read PDFs yet. the email page in sources no longer shows separate thought estimates or totals for attached files, and saving your email choice, or choosing a single file to bring in, no longer waits or fails while a sync is running.
- on a paired device, the network page now shows read-only local network status on windows or when your journal is closed to your network, and starting pairing from a paired device while it is closed tells you to open it on the computer running your journal.

### Fixed

- security fix: on linux and windows, local speech-to-text now runs through a bundled helper with no local network port, using an owner-only Unix socket on linux and an owner-only authenticated named pipe on windows. before, on linux, local speech-to-text listened on a local port without a key, so another account on the same computer could send audio to transcribe, read back those replies, and check its status; a web page open in your browser could also send audio requests to that port, and in some browsers read back those replies and check its status. your journal keeps no record of who called local speech-to-text, so it can't tell whether this happened. on linux, the speech helper now ships with your journal, so setup downloads only the speech model.
- saving your storage settings could copy your journal-wide number of days onto a per-stream override that had none, which listed that stream's originals for removal after those days. saving now leaves your per-stream overrides as you set them, and a number already copied stays until you change it.
- moving a recording or import to trash in a large journal could stop with "your journal couldn't be checked, so this delete stopped" when the journal check hit its entry or folder limit, without logging the reason. moving items to trash now works on much larger journals and finishes faster, and your journal logs the reason when that check stops a delete.
- on linux, when an update check receives a newer security update notice without restarting your journal, your journal no longer says it couldn't check for security updates. before, it said so until the next daily check.
- `solstone journal reprocess`, and the status page's prioritize day and redo write-ups buttons, now stop and say so when your journal has no thinking model it can use. before, they said the request was saved or submitted, and then nothing ran.
- when you copy your journal folder on windows, shorter names for new maintenance logs reduce the chance that a path is too long for your copy tool.
- local CLI requests stop if the journal that answers differs from the one selected with `SOLSTONE_JOURNAL`. if your journal uses only a TCP port, set `SOLSTONE_CONVEY_PORT` to that port.
- on linux, `solstone journal config journal` now refuses target folders that sit inside or enclose your current journal folder before stopping background support or changing files.
- your journal's background thinking no longer pauses when some saved screen images from an older day can't be read. your journal marks those images as unreadable and keeps going.
- a day your journal regroups and finds no experiences in no longer shows as unfinished, and your journal no longer retries it on every pass.
- during first-run restore from an encrypted backup operated by sol pbc, if the backup list can't be read, the backup you chose isn't in it anymore, or more than one copy matches it, you now stay on the backup list with a specific message. before, the list went away and setup said the restore stopped partway. other refusals while checking your choice or fetching its backup access, before the restore runs, also no longer say it stopped partway.
- `solstone journal backup restore --hosted` now shows the reason a restore was refused or failed in plain terminal output, instead of printing only a generic failure line.
- on windows, hidden recovery-key prompts in the terminal now reject keys over the size limit instead of silently dropping extra characters, cancel with Ctrl+C or Ctrl+D even when Caps Lock or Shift is on, and ignore other Ctrl key combinations instead of typing them into the key, while keeping AltGr characters.

## [2.0.102] - 2026-12-06

### Added

- you can now set up a journal, lock its mark, and manage paused recovery without a browser (`solstone journal init`, `solstone journal recovery`). during setup or paused recovery of an encrypted backup operated by sol pbc, `solstone journal backup restore --hosted` prints a link and QR code to approve in the services portal. recovery retry and `restore --hosted` read your recovery key from a hidden prompt, standard input, or file. `solstone journal status` and `solstone call link pair` now show your journal's mark (colors and two words), and pairing prints the link, mark, and a terminal QR code right away before waiting.
- you can now connect your Oura account from sources on a phone or computer paired with your journal. if you already connected Oura from the terminal, your connection keeps working.
- when a thinking model doesn't finish an answer, your journal now keeps the start and end of what it wrote in `health/incomplete-answers/`, so you can see where it got stuck, such as a model on your own endpoint repeating itself until it runs out of room. these files hold what the model wrote about your day. they stay on your computer, backups leave them out, and log cleanup removes them after about a week, unless you've turned log retention off. deleting or erasing the segment they came from doesn't remove them sooner. thanks @dvanduzer for the report (#430).
- the old blogs importer now reads a WordPress `.zip` export directly, including one split into several XML files, and keeps linked attachments tied to their posts across those files.
- imports now opens with an area to drop files at the top, alongside importers you can search or filter by category. in a browser, drop a file and your journal picks its importer, which you can switch before starting. exports like Day One and Google Takeout go to review before importing. drop a calendar `.ics` file there and imports also points out that you can bring calendar events in continuously from the solstone app on iphone, ipad, or android.
- sources now includes an "add to your journal" section at the bottom where you can search journal syncs, one-time importers, and device sources in one place, or jump straight to dropping a file on imports.

### Changed

- on linux, manual checks, `solstone update`, daily automatic updates and security advisory checks now also check a post-quantum signature (ML-DSA-65) alongside minisign before using what they download. updates now move forward only: `--rollback`, and `--version` for any release other than the latest one, are refused.
- the home page in your journal's dashboard is now called today, keeping home for the solstone app. existing `/app/home/` bookmarks and links keep working, and `/app/today/` takes you there too.
- when a voice is only a possible match, your journal can suggest a name on the transcript. you can leave the suggestion as it is, confirm it or choose someone else.
- your Granola, Plaud and Garmin syncs now have their own pages under sources, beside email, instead of a sync section in settings. the old sync link in settings now takes you to sources. sources now pins anything waiting on you at the top: syncs that need attention, imports waiting for review and uploads in progress. paired devices now appear as cards that show only the sources each device has shared.
- when you import a Day One export, its PDFs, audio recordings and videos now take their title from the entry they belong to, the way photos do, instead of the string of letters and numbers the export names them with. when an entry has more than one PDF, recording or video with the same title, your journal numbers them. attachments already in your journal keep their existing titles.
- experiences your journal writes now leave out more kinds of codes and numbers, such as wifi, keypad and restroom codes, PINs, and confirmation, ticket or invoice numbers.
- a new LAN certificate for agents on your wifi or VPN now uses P-384. if you already trust your journal's LAN certificate, it stays as it is and keeps working.

### Fixed

- security fix: on mac, local thinking now starts with a new key every time, and only your own mac account can get it from your journal, matching linux and windows. before, another account on the same mac could send work to local thinking, read replies to that work, trigger or delay its routine restarts, and read basic status details like memory use. a web page open in your browser could also send work and trigger or delay those restarts, and in some browsers read replies to that work and those status details. your journal keeps no record of who called local thinking, so it can't tell whether this happened.
- security fix: your journal previously accepted a weaker key exchange from a paired device. paired devices now need hybrid key exchange (X25519MLKEM768) or P-384 to connect to your journal. an older app that supports neither may show a connection error.
- security fix: when connecting to solstone.me or renewing that connection, your journal now signs a fingerprint of its connection key into the request. previously that key sat outside the signature, so someone who intercepted a live connection request within its four-minute window could swap in their own key, knock your journal off the solstone.me relay, and receive incoming connection attempts to your address for ten minutes per accepted request. with your address's certificate lock in place (required on solstone.me since september 27, 2026, when only sol pbc's test journal had an address), they still couldn't get or serve a trusted certificate without your journal's certificate keys. nothing in your journal or the services portal logs whether a connection request was ever altered. once sol pbc turns on this requirement in the services portal (planned for about two weeks after this release), earlier journal versions will ask you to update before solstone.me reconnects.
- backups now include your connected agents, their permissions, and agent correction suggestions and settings. they also include the certificates and keys for your solstone.me address (and its connection key), local network, and own domain (and its saved server identity). previously, backups and restores left all of this out, so older backups don't include it; your next backup after updating will. restoring a backup onto mac or linux sets these agent and certificate files and folders to owner-only permissions, including backups made on windows. temporary and live-status files for these connections, along with any pending request to bring your solstone.me address back, are left out of backups and journal exports. third-party sign-ins (such as ChatGPT or Plaud) still stay out of backups, so you'll sign in again when restoring a backup to another computer or a new folder.
- `solstone journal experiences detect` and `solstone journal experiences recompose` now record token usage under each step's own name, as your journal's own runs do, instead of all under `experiences`.
- in browser first-run setup on a computer whose memory or GPU readiness could not be checked, the screen could say to choose thinking later while continuing saved local thinking (on mac and linux) or your own model (on windows). setup now defaults to choosing later on mac and linux (matching the journal app on mac, while keeping local thinking selectable under "change") and shows your own model on windows to match the journal app on windows and what continuing saves.
- hourly backups now finish faster and use less of your computer on journals that cover many days, such as after an import that reaches back many years.
- moving a device recording or an import to trash could leave words and stories behind for activities that don't name their source. for items moved to trash after updating, your journal now removes or narrows those activities and clears their stories; recovering an item brings the activities back so stories can be written again, and erasing it drops earlier pre-edit words, leaving your edits in place. any activity still naming a trashed item stays out of search, connections, and daily briefings when those are created, refreshed, or rebuilt.
- moving a device recording or an import to trash could also leave its words in an experience, when an activity in that experience still had other segments. your journal now clears that experience's summary and the moments drawn from the activity so they can be written again from what's left, keeping anything you edited yourself. recovering the item brings the experience back as it was, and erasing it drops the experience's earlier wording. this applies to items moved to trash after updating.

## [2.0.100] - 2026-12-04

### Added

- you can bring the moods, activities and notes from your Daylio CSV into your journal at the times you recorded them. before you start, you can choose a date range and see how many days in your journal will change and about how many thoughts the import will take.
- you can bring a Day One JSON export into your journal. choose a date range to see how many days the import will change and about how many thoughts it will take.
- you can bring old posts from WordPress, Blogger, Tumblr, LiveJournal and Dreamwidth into your journal on their original blog dates. if your export includes comments, you can choose whether to bring them along. before you import, you can see how many days in your journal will change and about how many thoughts the import will take. each blog name on the import card opens a guide to getting your export.
- you can bring your Google Keep notes and checklists, with their attachments, into your journal from a Google Takeout ZIP. before you import, you can see how many days in your journal will change and about how many thoughts the import will take.
- if thinking runs on your own endpoint, you can now set the sampling the journal sends it under `providers.local.sampling` in your journal's config: `top_p`, `top_k`, `min_p`, `presence_penalty` and `presence_context_size`. nothing changes until you set it, and the bundled model and confidential processing keep their own sampling. the provider docs list the values the bundled Qwen model uses, and the extra setting MLX servers may need.

### Changed

- photos you import from Apple Journal exports now take their title from the entry they belong to instead of a temporary file name (photos from the new Day One import work the same way). when an entry has no title, your journal uses its opening line, or the source and date for an entry with no written text. when an entry has more than one photo, your journal numbers them. photos already in your journal keep their existing titles.
- turning off and deleting your encrypted backup on the backup page now uses "delete" instead of "erase", and asks you to type `delete` to confirm. permanently erasing items from your journal's trash still uses "erase".
- when a device or service supports it, your journal adds protection against future quantum computers when setting up an encrypted connection. older devices can still connect.
- on the status page, the link beside days that need a hand or are still catching up now opens the work that's waiting, instead of that day in transcripts. a day whose processing keeps failing names the step that failed and links to that run in the thinking app. a day waiting for permission to process older work offers "prioritize day" and "allow older work" side by side, and work that retrying can't help is listed last. thanks @dvanduzer for the report (#434).
- under imports and older history on the status page, your journal now says what that work is waiting for, such as a retry, a day's write-up or off-hours, and links to thinking or your email source when you need to act.
- "couldn't finish processing" on the status page now opens that day's runs in the thinking app.
- when two or more set-aside items can be tried again, the status page offers to try them all again, after you confirm.

### Fixed

- when a connected agent searched for transcripts, older topics made from photos, notes or screen text could appear in the results and counts if the agent could see every kind. those older topics now appear only in searches without a kind filter, and search summaries report multi-kind and older unlabeled topics separately instead of folding them under a single kind or counting them as transcripts.
- a person's saved voice no longer counts samples from lines your journal now names for someone else, you included. lines your journal hasn't named still count.
- on the speakers page, the notice after you correct, confirm or assign a line no longer disappears when the list of recordings refreshes.
- correcting a line in your own voice no longer says "nothing else would change" when nothing was checked. the number of other lines a correction would change no longer includes lines you named yourself, which it leaves as they are.
- while your journal works through a single day's repair or catch-up, it no longer picks up new recordings arriving at the same time and processes them a second time.
- a photo from an Apple Journal, Apple Notes or Evernote export, or a PDF from an Evernote export, could show up in your journal under a temporary file name like `.tmpc0DNYw`. photos you import from Apple Notes exports, and photos and PDFs from Evernote exports, now keep the file name they had in the export.
- an experience your journal found just after midnight could be marked as continuing the previous evening's experience without joining it. it now joins the evening before only when it includes that evening's activities, and otherwise stays its own experience on its own day.
- when `solstone journal experiences detect` stops on a thinking error, the error now says whether it stopped on one facet, and which one, or on the step that compares facets.
- when your journal regroups a day and finds no experiences, it now removes the experiences it made there earlier that you haven't edited, hidden or shared, as it already did when it found some. a day your journal already regrouped and left with one long experience keeps that experience until you run `solstone journal experiences detect --day YYYYMMDD` for that day.
- home's needs-a-hand notice no longer shows an internal code.
- in a browser, the dashboard lock card now shows your journal's mark instead of two images that didn't load, and settings → dashboard lock now says "PIN is on." to match "PIN is off."
- catching up on an older day with hundreds of photos from your Photos library no longer holds up thinking on newer recordings or stops before finishing the day.

## [2.0.99] - 2026-12-03

### Added

- you can now share experiences from your journal with a person or a group over Atmosphere, or join a shared space with an invite link or group handle. before sharing, choose the overview only, add moments and photos, or add the headings and times of the activities it came from, leave out specific people, places, moments, photos, or activities, and preview what goes out. edits you make stay in sync, while new activities your journal adds and any words it rewrites on its own wait for your review before going out. experiences others share with you stay separate from your own memories and can't be shared on, and connected agents can read them only when you turn on the shared memories permission. you can unshare an experience, unlink a person, leave a group, or close a group you started anytime. shared records go straight between your journal and the Atmosphere hosts involved, never through sol pbc.
- your agent can count spoken lines by person over a date range, see who appeared together, and link to a recent activity for each person. it can name speakers when you share both transcripts and entities with it.
- your journal now has an items view under more (and pinnable to the side rail) for browsing documents, notes, transcripts, photos and screenshots across your journal. you can filter by title, file or preview, read documents with section outlines, play recordings that kept audio, browse photos and screenshots in a gallery, and open any item in transcripts. you can also open items narrowed to a single folder from sources, or to a completed document, note, transcript, photo or audio file import from import.
- you can set a PIN in settings → dashboard lock. in a browser, enter it to open the dashboard. it locks again after five minutes away by default. what you share still goes into your journal, and paired devices and connected agents keep working.
- your journal can now import Apple Journal exports (an `AppleJournalEntries.zip` archive or an unzipped `AppleJournalEntries` folder). each entry lands on its local date with its title, prompts, text, moods, places, workout cards, photos and voice recordings. voice recordings are transcribed in the background, and importing again skips what is already in your journal and adds what changed or is new. HEIC photos are left out, and your journal says how many.

### Changed

- your agent can ask for the topics, description and entity names on your activities. when it browses notes, it can see which ones an agent saved. when you share summaries with it, notes, photos, documents and transcript segments can also show which facets they belong to.
- your agent can read a year of activities in fewer calls by asking for just the details it needs, including local times, people, places and links. its results now say how many activities have a start time, including moments like photos that have no duration.

### Fixed

- editing speakers on a large journal no longer stalls other pages in your journal while speaker changes finish.
- stopping your journal now finishes within a few seconds even if a page is still finishing work in the background, instead of leaving it running until forced to quit.
- when your journal groups activities into experiences, it now skips participant entries linked to people you've hidden or deleted.
- on the speakers page you can now correct a line your journal gave to you when someone else was speaking. the page used to refuse with "that voice couldn't be saved because it sounds too much like yours". the name you set now stays, and because the line sounds close to your voice, it isn't used to learn the other person's voice.
- running `solstone journal transcribe` on a recording from outside your journal while your journal is running once again tells you that your journal transcribes recordings itself and to bring the recording in with import instead.
- your journal no longer marks a thinking run as failed, saying it "exited with code 0 before it finished", when the run had finished and its last output was still being saved.

## [2.0.98] - 2026-12-02

### Added

- after you share a Markdown export from Apple Notes with an updated solstone app on iphone or ipad, your import history now shows the note and its drawings together.
- the thinking page now shows a banner when local speech transcription on linux or windows is waiting for free memory, with how much memory is free and links to confidential processing or to moving your journal to a spare computer.
- your journal now takes Apple Notes imports from an updated solstone app for mac. each note lands on the day it was last changed, with its folder and inline images, and unchanged notes from earlier imports are skipped.

### Changed

- Cloudflare's older certificates for every solstone.me address expired by November 30, 2026, so any certificate for a solstone.me address now would be a new one, which would normally show in public certificate logs. the agents page no longer mentions them.
- when a connected agent reads notes about a person or project, it now receives up to 100 notes per page, newest first by default, and can ask for oldest first or page through more notes.
- when a connected agent searches your journal, each page now says how many results and how many days it returned, whether more results are available, and when the page is cut short.
- when a connected agent lists activities, reads a week, or lists people and projects with summaries, it now finds the people, projects, books and other entities on older activities too, across every facet it may see.
- the location accuracy download now has place data from November 2026. if you already have it, the map app offers the newer download.

### Fixed

- your journal could put the wrong names on recordings whose voice data came from an earlier speaker model. it no longer names anyone on those recordings, and its daily catch-up removes the names it set there on its own while keeping the names you set by hand. names you set on those recordings also no longer shape how your journal recognizes anyone, so lines you marked as you there no longer count toward saving your voice.
- the banner on the thinking page now explains when the GPU didn't have enough available memory to start the local model, instead of saying recent thinking runs didn't finish.
- Oura syncs no longer get stuck on future runs after a sync where Oura can't bring in any data.
- email sync now reports an error on your mail server's side as an incomplete sync rather than saying the server couldn't be reached.
- finding profile pics from past meetings no longer retries the same recordings when the meeting frames it needs are missing from the video.
- on the entities page, possible duplicates now asks about two names once, even when they were suggested both ways, and keeping them separate answers both. your journal no longer suggests the same pair again in another facet, makes far fewer suggestions whose own reason says the two are different, and no longer gives a person or thing an alternative name that something else in your journal already goes by, which had made the two look like duplicates.
- on the transcripts page, the color key now sits on its own background, so it stays readable against the sky behind it.
- on the activities page, the button bar under an activity's details no longer lets text show through or beneath it.
- turning on solstone.me recovers much faster if the first certificate check fails right after your address is set up. once the certificate is ready, the agents page updates within a few seconds, and the certificate step now notes it takes less than a minute.
- if a first restore from a backup was interrupted, your journal now starts with setup offering to retry or stop that restore, instead of failing to start.

## [2.0.97] - 2026-12-01

### Added

- local setup on the thinking page now lets you schedule processing for off-hours (a daily time window, or on mac and linux when the display sleeps), unload the local model to free its memory while idle or outside off-hours, and pause processing while on battery.
- the thinking page now shows a banner when several recent local thinking runs didn't finish, with direct paths to off-hours scheduling, off-machine options, or running your journal on a spare computer.
- the thinking page now includes a step-by-step guide for moving your journal to a spare computer.

### Changed

- the sign-ins your journal keeps for mail, Plaud, ChatGPT and Oura are now sealed with a key held by your computer's own key store. backups leave them out, now including Oura's, which used to sit in your journal's settings. a journal moved or restored to another computer asks you to sign in again; mail and everything else already in your journal stays. on a computer with no key store your journal can use, a mail sign-in is kept only while your journal is running, so you sign in again after a restart; an app password keeps working, and Plaud, ChatGPT and Oura sign-ins are kept as plain files.
- first-run setup now accounts for how comfortably your computer fits a local model: on computers with tight memory or without a supported GPU, setup preselects your own model (including ChatGPT plan), explains the measured memory or GPU facts plainly, and keeps every available option in view.
- the thinking page now shows what each option uses on your journal's computer and where thinking runs, puts the "Continue with ChatGPT" button on the "your own model" card, and adds a note above the ChatGPT model picker about choosing a smaller, faster model.
- when a connected agent reads just your daily body data (without memories and quotes) across a date range, it can now receive up to a full year in one response when the data fits within the response size limit, instead of reading 100 days at a time.
- connected agents reading people and projects can now ask for brief summaries across the list, skip profile pics when reading text only, page past 50 notes in oldest-first or newest-first order, and combine notes across the facets they already have permission for.
- when a connected agent may see your whole journal, including transcripts, summaries and places, it can now read a compact per-place visit breakdown across up to a full year in one response when it fits within the response size limit, leaving out memories, quotes and per-day coordinates.
- `solstone journal importer`'s help now says what `--force` does to a recording you already imported: the earlier segments stay, so the recording is kept twice.
- before actions that erase, disconnect, merge, or rewrite across the journal dashboard, pages now explain what stays safe, what changes, and whether the action can be undone.
- your journal now says segments where it said recordings for things that aren't audio or video, in the dashboard and the command line. the command line and the journal apps on mac and windows now say status where they said health.

### Fixed

- when your journal regroups a day, it no longer removes an experience whose words you edited when it overlaps a larger one. an edited experience now grows only when the new grouping holds everything already in it; anything less leaves it as it is.
- on a journal with many recordings, the speakers page now loads your voice status faster.
- recordings added before mid-January 2026 now count when your journal matches voices and updates past conversations after you save or remove your voice. before, they were listed as recordings that couldn't be updated and kept their old labels.
- on recordings added before mid-January 2026, transcript lines no longer all say "voice sample unavailable".
- `solstone journal archive export` no longer stops partway with "journal source changed" while your journal is running. like the export page, it now makes its copy while your journal keeps working.
- when an agent asks for counts across a day or a date range and that range holds a kind it doesn't have permission for, such as notes or body data, the counts now name what they left out and say you can turn those kinds on in the agents app, so a range the agent can't read no longer looks empty to it. thanks @dvanduzer for the report (#412).
- activities and notes about people and projects from older facets could stay hidden from connected agents; your journal now repairs this automatically in the background.
- when a direct pairing link lists several addresses, `solstone link join` now starts trying the next address much sooner if an earlier one doesn't answer, and gives up much sooner if none of them answer.
- on linux and windows, when there isn't enough free memory to transcribe part of a recording you import, the importer now says that part is still processing instead of saying it failed. your journal transcribes it once memory frees up.
- a recording you import with `--facet` now keeps that facet on segments your journal transcribes later, such as after waiting for memory.
- replacing your recovery key on encrypted backup operated by sol pbc now returns to backup management instead of asking to set up a destination again.
- choosing "let your journal rewrite" on a saved field in experiences now keeps unsaved edits in other fields.
- a conversation story that was mostly a show you didn't speak in is now more often told as you watching or listening to it.
- when two email syncs in a row stop before finishing, sources and the email page now say so, and your journal keeps trying on its own. the next sync that finishes clears the notice.
- a finished import now says "import saved". before, it said "recordings saved", even for documents and images.

## [2.0.96] - 2026-11-30

### Added

- when you create an experience, the picker now folds a long run of activities from one source, like a night of terminal sessions, into one line you can open.
- connected agents with summaries permission can now group activities by local start hour (0 to 23 in your journal's time zone, with untimed activities kept separate rather than placed at hour 0) alongside month, day, facet, activity or person.
- connected agents can now ask for a search summary (match total, active days, monthly counts and counts by kind) without stepping through individual results, or ask for shorter search results without previews and descriptions.
- connected agents can now search for the best match on each day, so the quieter days a topic comes up on aren't crowded out by a few busy ones.
- when a connected agent can read your weekly view and body data, it can now read just that data across a date range, day by day, without the memories and quotes of each day alongside it.
- when a connected agent can read your weekly view and photos, the first page of a week or date-range read now includes a chronological photos list across the requested range alongside the per-day photo summaries.
- under IMAP in sources, enter your email address and choose find settings to detect server settings and show provider setup guidance across consumer, custom-domain, and self-hosted mail providers without querying a third-party directory. you can now sign in directly in your browser with Fastmail, Soverin, and self-hosted servers that offer it (such as Stalwart), with no mail or sign-in tokens passing through sol pbc. for Proton Mail, setup prefills local Proton Mail Bridge settings; it also tells you up front when a recognized forwarding service or provider can't connect over IMAP.

### Changed

- when you permanently delete an email in your mailbox without leaving it in your mail's trash, your journal now waits about an hour for a later sync to confirm it is gone, so on hourly syncs it leaves one sync later than before. an email in your mail's trash still leaves on the next sync. if you empty a folder or delete it along with its mail instead of moving the mail elsewhere, that email leaves after the folder has stayed empty or gone for a day across at least three syncs.
- connected agents now receive updated search instructions for matching alternate words with `OR` in one search and for reading calendar events as of an earlier date.
- connected agents now receive updated instructions for loading your photos, imported screenshots and profile pics in interactive pages they build (not only recaps, books or decks), checking daily places when mapping travel dates or where time was spent, and using activity hour grouping, search summaries and shorter search results, first-page chronological photo lists, and separate unresolved conversation counts.
- in transcript summaries for connected agents, imported conversations that could be either spoken or written (which already require both transcripts and messages permissions) are now counted separately as unresolved with word counts instead of being folded into spoken transcripts.

### Fixed

- your journal no longer removes email that is still in your mailbox when your mail server briefly answers that a folder is empty while one of that folder's emails is in your mail's trash. only the trashed email leaves your journal. on Gmail, this could have removed the rest of your synced email.
- an experience is now less likely to put someone from one conversation into another. everyone who took part stays on the experience, even when its summary doesn't mention them.
- if your journal grouped a day before this update and it still shows one experience that runs more than 12 hours or gathers more than 15 activities, your journal now groups that day's experiences once more. when it regroups a day, it replaces the experiences it made there that you haven't edited or hidden, rather than adding to them.
- entity detection failures now appear on status and in `solstone journal doctor` as set-aside work you can retry. skipped runs no longer hide earlier errors from today.
- when your journal updates entities across older history, it now reports unreadable files and failures on status and in `solstone journal doctor`, and picks up changes to entities it detected earlier.
- a note you move to another facet no longer shows under the first facet's hidden notes with a restore option. restoring it there used to leave the note in both facets.
- the line an import prints before it starts now counts segments, such as "1 segment across 1 day", instead of calling every import a recording.
- on a mac, your journal's dashboard and connections to your paired devices no longer drop and restart during a large import, such as one from your phone.
- when a recording picks up a television or radio playing nearby, your journal is now less likely to write the show's dialogue up as a conversation you had.
- when a connected agent searched for alternate words joined with `OR`, the places list beside the results could include any place whose name contained "or", such as Work and Airport. `OR` now only joins the words.
- when an agent requests a transcript summary, the activity trail in agents now records that it asked for a summary instead of a default page limit.
- connected agents that have permission for summaries and screen text can now read the screen and terminal text behind desktop and terminal activities straight through activity sources, instead of getting an empty result. connected agents with summaries plus notes, documents, photos or screen text can now read activity sources for those kinds directly without also needing transcripts, messages or body data.
- your journal now rests between automatic checks while it finds experiences, instead of starting a new check for each one it finds. it skips writing up experiences whose activities are gone.

## [2.0.95] - 2026-11-29

### Added

- sources now lets you choose either Gmail or an IMAP email account that supports a password or app password (such as Fastmail, iCloud Mail, Yahoo, AOL or a self-hosted server), one email account at a time. your journal connects straight to your mail server over read-only IMAP with sol pbc out of the sign-in and sync. it scans headers across your folders first without reading message bodies (skipping drafts, trash and junk), then lets you choose a date range, message types and attachment setting before anything syncs. for local bridges such as Proton Bridge running on the same computer as your journal, you can confirm the local certificate fingerprint once during setup.
- each activity in an experience can now show what each of its segments says, and each moment links to the activity it came from.
- you can now see and curate up to 20 clue names your journal reads for each active facet in settings under facets (via "telling facets apart" and each facet's "clues" tab). add names directly, move misplaced names and their notes to another facet while keeping them out of the old one, or keep names out of a facet with a live preview of how your clues change across facets. entity pages now also let you add, move, or keep an entity out of facets; add, edit, move, or hide individual notes; and compare hiding from your journal against deleting to trash side by side. thanks @dvanduzer for the report (#429).
- connected agents with entities permission can now ask for people and projects up to a given day, leaving out dated notes and last-seen dates from after that day and limiting the list to facets with dated notes, a last-seen date, or (with summaries permission) readable activities on or before that day.
- connected agents with calendar permission now get journal links on calendar results that open the event's day, or the day a calendar change was recorded, in your journal, even on quiet days with no activities yet; journal day links now also open future days that have a scheduled event. agents can also narrow calendar searches to the latest version or recorded calendar changes, and limit current calendar results to those recorded on or before a given day.
- connected agents with summaries permission now receive the earliest day, latest day and distinct day count for each group in grouped activity summaries.

### Changed

- when you move a synced email to trash or permanently delete it in your connected Gmail or IMAP mailbox, your journal removes that email on the next sync, along with its attachments and the activities, detected entities and search results built from it, without placing it in your journal's trash. if you restore a sent email in your mailbox later, the next sync brings it back normally. moving mail to another folder or to spam, or any sync that cannot reach your mailbox or confirm a deletion (when a folder limit cuts the check short, or when trash or spam cannot be checked), leaves what is already in your journal untouched.
- daily experiences can now draw on places from your devices when naming where an episode took place, while honoring places you have hidden and leaving out coordinates.
- single-topic activities are less likely to split across multiple facets, and photos you bring in or import are less likely to be treated as idle and left out of your activities.
- connected agents now receive updated instructions for saving and recalling their own notes when you ask them to remember something, so those notes stay focused on you and how to work with you rather than ongoing lists or journal entries.
- when a connected agent lists people and projects without filtering to a single facet, the default facet for a shared person or project is now the one with the most to show: a profile pic first, then the most notes, the most recent note or last-seen date, and a description, rather than whichever facet came first.
- connected agents now receive guidance for answering as of an earlier date: keeping what they search, the people and projects they read and the calendar results they use to that day or earlier, and checking undated notes and descriptions against records from then.
- daily experiences now separate distinct parts of a busy day more cleanly, leave out routine solo computer work and background TV, videos, music or podcasts more often, and keep unrelated screen text out of a conversation's summary.
- connected agents now receive updated instructions for when each person first and last appears across a week or date range, and for checking both person notes and past-year calendar entries for birthdays and recurring dates.
- when an agent lists a day of transcripts and that day holds a kind it doesn't have permission for, such as notes, the list now names that kind and says you can turn it on in the agents app, so a day with notes no longer looks empty to the agent. thanks @dvanduzer for the report (#412).

### Fixed

- after you import a Word, EPUB, OpenDocument or other document, the import summary now counts documents instead of calling every file a PDF. a PDF you import now has a transcript that counts scanned pages your journal turned into text on your own computer apart from pages that already had text.
- when a note leaves a folder you chose as a source, your journal now marks it "no longer in the folder" instead of "no longer in the vault."
- notes a connected agent saves within the same second now list newest first by when they were saved, including a note's earlier versions.
- people on a meeting's calendar invite or call participant list who speak or are named as speakers now stay listed as attendees instead of mentioned.
- daily experiences now leave out activities you marked as a recording or video playing, while keeping your photos linked to their moments.
- terminal activity titles and summaries now leave out internal source names and tmux session names not listed in `output_sessions`, activity stories leave out facet descriptions, and listed sessions are less likely to be mistaken for apps. unchanged terminal panes from the previous segment are no longer retold as new work, and single-topic terminal work is less likely to split into duplicate activities across overlapping facets. thanks @dvanduzer for the report (#430).
- when your journal catches up on older days, stats can refresh in the background without holding up the next day.
- hiding an activity now takes it out of the counts on the stats page the next time your stats refresh.
- voice clips on the speakers, transcripts and activities pages now play in Chrome and other browsers when a recording from the solstone app for mac keeps your microphone and the computer's audio apart. before, Chrome played only the computer's audio, so your voice was often silent.
- if your voice was saved before late may, "teach my voice again" on the speakers page now updates it when what you teach matches it. before, it always said what you taught didn't match your saved voice, so the only way to update it was to remove it and start over.
- if your saved voice once came from someone else, people whose saved voices had your speech added to them in that time no longer get named on your lines. this applies to new recordings, and to past ones the next time your journal re-labels them, such as when you reprocess a day. before, they could keep claiming your lines even after you taught your voice again.
- on busy days with many activities, your journal now finishes writing experience summaries instead of stopping early on long stretches, avoids overlapping duplicate experiences in the same facet, and keeps summaries in third person with cleaner links back to their source recordings and photos.

## [2.0.94] - 2026-11-28

### Added

- for files attached to your email, you can now keep names only, bring in files on mail you sent, or bring in files on both sides, including the files on each message you answered. open a file from its message to read text or see an image preview. these choices work for email already in your journal.
- folders you choose on your devices can now go into your journal, once the solstone app on a paired device is updated to offer them. you choose each folder in that app. every change in a chosen folder goes into your journal as folder activity without using thoughts, and the kinds of files you choose (notes, documents, transcripts, screenshots and photos) can bring in their contents too. folder activity shows on the transcripts page with inline cards for those files. deleting a folder segment never changes the folder on your device, and the file versions it held stay out of your journal even if they turn up again in another folder; a changed version can still come in. your journal keeps what it already has if you delete a file or stop syncing the folder.
- your journal can now read Word, Excel and PowerPoint files (including older .doc, .xls and .ppt files), EPUB books, OpenDocument files and RTF documents on its own, without using thoughts to read them. you can bring them in from the import page or as email attachments, and from folders once your solstone app offers them.
- connected agents can now give a saved note a name they reuse, so newer versions replace earlier ones in their own recall while keeping the full history in your journal; agents can still look up one note by that name or ask for earlier versions.
- connected agents with transcripts permission can now scan or list spoken transcripts across a day or date range, filtered by speaker (with optional surrounding lines), facet or source. they can also search transcripts by speaker, or return every matching line in a recording instead of only the closest match.
- connected agents that support MCP resources can now read allowed photos, screenshots, profile pics and audio clips directly from your journal under the same permissions, pause controls and activity trail (listed as `read_resource`).

### Changed

- daily maintenance now runs at a set time, 2 a.m. in your journal's time zone, instead of a time your journal picked from when you were usually active. you can change it in settings → storage, and a new time takes effect right away. if your journal is asleep at that time, it catches up when it wakes.
- scanned and image-only PDF pages are now read locally on your computer without using thoughts across manual imports, synced folders, and email attachments. for those pages, only manual imports fall back to your model, and only when local reading finds no text (such as a diagram or photo) or can't run.
- connected agents now receive updated instructions: check places alongside transcripts when asked whether a visit happened, check their saved notes first without a query or date filter, write updated notes in full with their journal links, and say plainly when a keyword search is not exhaustive.

### Fixed

- security fix: updated the library your journal uses to read audio and video files. the update fixes ways a specially crafted audio or video file could crash your journal or make it read or write outside the memory it set aside for that file.
- when a connected agent without body permission searches a large journal for a common word, your journal no longer pauses for several seconds before returning results.
- exporting your journal no longer stops when the journal folder contains symbolic links. old helper links created by earlier versions of solstone are left out automatically, any other symbolic links are skipped without being followed, and `solstone journal archive export` notes which ones were skipped.
- dashboard badges now update faster in large journals. if search needs attention, the home badge updates when the check finishes.
- Gmail sync now finds mail you sent from your Gmail address or aliases already seen in your sent mail even when Gmail does not mark it as sent, and reconnects automatically if the connection drops mid-run. if a scan or sync stops mid-way, opening email in sources shows the stopped scan as paused to resume and an interrupted sync no longer stays stuck. hourly checks with no new mail also finish faster.
- your journal's thinking now includes email subjects, copied recipients, attachment names, forwarded messages and the message you replied to. short replies and forwards carry their context instead of being skipped as too brief.
- synced email history now shows under imports and older history on the status page, and pauses when you pause older history. email history arriving on older finished days no longer reruns their daily work.
- older email now processes faster in journals with many people, companies and other entities, and alternate addresses you send from in Gmail no longer become people.
- when a connected agent saves a note, your journal now adds it to search right away so the agent can recall it immediately; if search is busy, it still updates in the background.
- when a connected agent saves or recalls a note, the activity trail in agents now records the agent's identity the same way other agent requests do.
- when you edit an experience, your journal can update its story even if it has already finished thinking about that day. previously the story could stay unchanged after an edit.
- when connected agents search updated transcripts, results now show the current timestamps and speaker names instead of dropping matches, while still keeping outdated text from edited or deleted lines out of results. a full search rescan also refreshes updated transcripts even when the file's modification time hasn't changed.
- on a large journal, catching up on older days now takes less background work: your journal reads its whole history once when it finishes those days, instead of again for each day.
- your journal no longer creates an empty hidden export folder next to your journal folder each time it starts. it makes one only while preparing an export copy and removes it once it's empty.

## [2.0.93] - 2026-11-27

### Added

- exporting your journal now has its own page at `/app/export/` (reached from settings → guide, backup, settings → storage, import, or more, and pinnable to the side rail). your journal works out how big each copy will be in the background, lets you choose a full copy or a smaller copy without processed audio and video (using the same processing checks as media offload so transcripts, summaries, photos, kept imports and unprocessed recordings always stay in), shows any older days living only in your backup, checks free space on your journal's drive up front, and prepares a resumable copy in the background with a SHA-256 checksum. unused copies are removed automatically after 24 hours of inactivity, or you can discard one anytime. `solstone journal archive export` adds `--without-processed-media` and prints a note when older days live only in your backup.

### Changed

- connected agents can now ask your journal for counts of what they may see across a date range in a single request (such as transcripts, notes, photos and calendar events), broken down by kind and source with monthly counts by kind.
- when a connected agent can read your weekly view and body summaries, it can now get monthly and full-range movement, sleep and heart-reading totals alongside daily summaries. the places list your agent receives now adds a combined count of visits and stays and the sum of their known durations for each place.
- when a connected agent lists activities, filtering by person or activity type now runs directly on your activity list instead of falling back to search, keeping durations, facets and participant details intact, and person or entity filters can now be narrowed by how they took part (such as attended, heard, corresponded or mentioned). connected agents can also ask your journal to group matching activities by month, day, facet, activity type or person for exact counts and summed durations in a single call, or ask for shorter activity entries (without people, place or calendar details) when scanning many activities. filtering by kind of material or place stays in search and transcript lists rather than the activity list.
- when an agent may see only facets you choose, the activity list now marks each activity that has no source the agent may read, so the agent knows which activities it can't read before asking for their sources. thanks @dvanduzer for the report (#415).
- connected agents also receive updated instructions for date-range counts in one request, monthly and full-range body totals, places visit and duration totals, building interactive HTML pages when a visual recap or deck includes your photos or profile pics, filtering activities by person, role or activity type, grouping activities for counts and totals, requesting shorter activity entries, and reading underlying sources before quoting.
- exporting a journal now skips recompressing larger PNG images that are already compressed, so exports with many screenshots finish faster without changing what is included.
- when older notes, messages, documents, screenshots or photos from past days land in your journal, your journal now adds activities for the ones those days were missing and leaves the activities already there as they are. days that come in through a synced source after you connect it, like screenshots from your phone or email you sent, are no longer treated as older history: they now count when your journal works out whether it's past its first night, and each gets a daily briefing if one is missing from the past week. in older email, people now come from who a message was from and to, and on days that hold only imported or synced material, newsletters and shared mailboxes like support@ no longer become people.
- in a browser, choosing a large file again after its transfer stopped now starts a fresh import instead of picking up where the earlier transfer left off, so a different file that only looks like the earlier one can't be joined to it. a transfer still open in its original tab carries on there.

### Fixed

- sources that used to show "your device" can now show the names you gave them in lists and summaries instead of collapsing into numbered device labels (connected agents still group Obsidian notes under Obsidian).
- background face-matching maintenance no longer reports a failed scheduled run when it waits for other journal work or skips a single unreadable recording, and running a maintenance task manually now clears an earlier failure once it finishes cleanly.
- when the daily maintenance time changes, your journal no longer runs every daily task at once; the new time takes effect at the next scheduled window.
- media offload and offloaded-media restores that stop because of another active backup or restore operation or unfinished backup work now report that cause instead of saying your journal could not be confirmed.
- when you type requests to an agent in a tmux session you've listed in `output_sessions` while you stay attached to it, your journal now keeps those requests as yours and usually describes the work that follows as the agent's, once your solstone app for mac or linux is updated too. before, such a session read as your own. thanks @dvanduzer for the retest (#424).
- your connected agent can get the first results faster when it searches a large journal for a common word. your agent can also look up a week faster when your journal has a lot of people in it.
- deleting a memory an agent saved now also drops it from detected entities, as deleting a segment does, so a name found only in that memory leaves search. recovering the memory from the trash puts those names back. summaries made from it elsewhere in your journal still stay where they are.
- on windows, when you open your journal in a browser from journal setup, files that used to stop with a size error now import.
- on windows, exporting a journal with large files, many files or long file paths no longer fails, and `solstone journal archive export` writes the archive in one pass instead of copying it through a second temporary file.
- the import review count on the side rail is easier to read, and the pin offer's buttons and the close and dismiss buttons are now full touch size on touch laptops and wider tablets.

## [2.0.92] - 2026-11-26

### Added

- on mac, linux and windows, your journal now checks new photos you keep for people it recognizes from meetings, so clear matches can appear as profile pic suggestions on a person's page alongside frames from meetings. you can review, choose or dismiss them anytime, or turn profile pic suggestions off under settings → vision.
- you can now connect a Gmail account from sources with a Google app password so email you wrote comes into your journal alongside the message each reply answered and text you forwarded. your journal connects straight to Google over read-only IMAP with sol pbc out of the sign-in and sync, scans headers first without reading message bodies, and lets you choose a date range and message types beside a segment, day and thought estimate before anything syncs. chosen email appears under messages in transcripts and search (with attachment names only, never raw messages, HTML or attachment files), you can widen your choice or move a past sync to trash later, and connected agents with messages permission can read email you chose to keep.
- connected agents with transcripts permission now have a separate include audio option, off for every agent, including ones you've already connected. when turned on, an agent can ask for audio clips of up to 60 seconds from a transcript segment, if your journal still has the recording.
- when you import large files in a browser, the browser now sends them to your journal in pieces, with live progress on the import page as they arrive. if a browser transfer stops, choosing the same file again in that browser picks up where it left off, and you can cancel an unfinished transfer from the import page. the journal is also ready to receive large files in pieces from updated solstone apps.
- your journal now runs a daily local integrity check and shows its results under status → journal integrity, naming how many days were checked and what the check covers. you can run a check anytime or verify kept original files against their saved checksums on disk. when issues turn up, you can set aside damaged transcript lines, record unexplained missing originals, move empty or changed segment originals and set-aside incoming files to the trash, add facet folders not listed in settings or move them to the trash, and queue search updates or rebuilds. urgent integrity issues and incomplete checks also show on home and on home's side-rail badge.
- imported photos that include camera GPS coordinates now add point locations to places and the map in your journal, and connected agents allowed to see places can read them in weekly and date-range summaries without treating a single photo as a multi-hour stay.
- status now shows imports and older history as their own progress bar under work in your journal, apart from anything that needs your attention, with a pause button that stops only that older work while recent days keep going.
- a person's page in entities now shows the last day you spoke or met in recent months and the last day a message or email passed between you, beside the day they were last mentioned.
- your journal now groups notable episodes from each facet's daily activities into experiences, with summaries, places, people, and chronological moments. with `solstone journal experiences`, you can view, create, edit, or hide experiences, add or remove activities (including across facets), and preview an experience at three detail levels (overview, moments, or full). titles, summaries, and moments you edit stay intact as long as their activities remain in the experience. moving recordings to the trash updates or removes affected experiences, and merging entities updates the linked people on experiences.
- connected agents with summaries permission can now read experiences you haven't hidden, in their permitted facets, when searching and fetching an entry. agents that also have transcripts permission across your whole journal can read them in weekly and date-range summaries. across both, people, places, and photos or screenshots follow each connection's permissions.
- experiences now have their own page in your journal's web app (pinnable to the side rail, with a one-time pin offer once your journal has an experience), showing episodes newest first with moments, attached photos, and links back to the underlying activities and transcripts. you can create an experience from any day's activities, edit titles, summaries, moments, and moment photos inline while keeping your edits as you wrote them, add or remove activities (including across facets when you opt in), and hide or unhide experiences anytime. activities now link to any experience they belong to. home puts today first in the day switch and shows experiences and activities on yesterday. week lists each day's experiences with expandable activities, and year adds an experiences layer. connected agents receive updated instructions for reading experiences alongside activities.

### Changed

- backup and status show whether the last recorded copy used your current destination and credentials for saving backups.
- search now indexes spoken transcript lines from your recordings and imported audio, so you and your connected agents (when allowed to read transcripts) can find specific words and lines directly; connected agents also get each line's time and speaker when known. existing journals add these lines to their search index automatically in the background.
- when a connected agent searches your journal with keywords, search now orders results by how closely they match instead of newest first, so older matches with several of the searched words aren't buried under newer single-word matches. it also keeps each recording, note, photo, document or stretch of screen text to its closest match so one moment doesn't crowd out other results. browsing without a query still shows newest entries first.
- connected agents also receive updated search instructions for searching spoken transcript lines directly, closest-match ordering, and narrowing searches that match only some of the keywords.
- settings → storage now counts segments with originals, originals deleted through your journal, and originals missing with no deletion record separately instead of counting unexplained missing or 0-byte files as deleted.
- transcripts now show a banner when a transcript file has damaged lines so you can set those lines aside while reading the intact lines. recordings that are empty, couldn't be read, or couldn't be transcribed now show specific status labels instead of pending, and missing originals are distinguished from deleted, trashed or unkept ones.
- search now tells you upfront when the search index hasn't been built yet or is catching up instead of looping a retry button.
- when older notes, messages, documents, screenshots or photos from past days land in your journal, your journal now fills in suggestions and entity notes across those dates without running daily briefings on old days or treating a new journal as past its first night.
- opening an older week in home now shows its activities and workouts instead of a missing page when no weekly reflection was written. calendar-only days also appear in the activities date picker, and non-declined calendar events that don't overlap an activity show on the unfiltered activities page.
- when connected agents read activities or a week, people you corresponded with in messages or email are now listed separately from people who spoke or were present, and correspondence no longer counts as having spoken or met in `solstone call profile` (with `last_corresponded` included in `--json`).
- possible duplicates in entities now say why two entries might be the same (same email address, shared alias or similar name), and the merge preview says when the merged name stays as another name.
- home now shows a status card with each paired device's recent activity and any imports waiting for confirmation, plus a separate "ready to shape" card for suggestions, possible duplicates, originals and voice setup.
- each stretch's screen description now more often puts an article, documentation page or PDF you're reading in a browser in the reading category, and keeps search results, front pages, shopping and listings in browsing.

### Fixed

- security fix: your journal now loads its bundled helpers and data files only from its own installation folder and no longer checks folders from the machine where it was built. before, on apple silicon macs, local speech-to-text checked build-machine folders, including the mac's shared temporary folder, before your journal's own copy, and local thinking could fall back there if its installed helper was missing. another account on the same mac could place a program in that temporary folder and have your journal run it as your account, giving it access to your journal and anything else your mac account can reach. on mac, linux and windows, your journal also checked build-machine folders before its own installed copy for map place names and local speech, speaker and face files; a file placed there couldn't run code because those files are checked before use, though it could keep those features from working. your journal keeps no record of which helper it ran, so it can't tell whether this was ever used. please install this update.
- when the waiting-media check fails, status now says it couldn't check instead of hiding the waiting-media line. status also replaces the failed-import retry button with an open import link and hides the try again button on recordings that can't be read as usable media.
- when your journal writes activity summaries from tmux sessions, it masks passwords, tokens and API keys it recognizes in the terminal text it uses and the summaries it saves as `[REDACTED]`, and leaves out hidden terminal text.
- if moving one of an activity's segments to the trash left the activity unchanged, your journal now updates or removes it. search also leaves out activity results that still reference a trashed segment, and speaker corrections work on transcript lines your journal previously couldn't find.
- in one-on-one calls, a person whose voice you've taught your journal now shows by name instead of as a numbered speaker when their voice matches clearly.
- merging two entities updates their linked names on past activities, and moving a person to the trash hides their linked name from the people lists on activities and in weekly summaries your connected agents request until you restore them.
- when your journal builds the people list for a media, video or music activity, it leaves people from the program out as attendees.
- work stories and activity titles are less likely to refer to you by name or in the third person, and passive TV, music and general broadcasts are less likely to appear in work facets.
- when writing activity stories, your journal now filters out browser page text marked as coming from a background tab or an unfocused window, and meeting stories focus more on the call when there's a transcript or meeting screen text.
- a longer activity can replace shorter entries your journal made for parts of it, and a short stretch of work or conversation after you switch away from video, media, music or gaming can get its own activity and story.
- when one source on a paired device has an upload turned away while another source on that device keeps adding to your journal, the problem now stays visible on home, network, status and `solstone journal doctor` until that source succeeds. paired devices that stay connected while idle also stay shown as connected instead of turning to not reporting or offline.
- on home, pairing only the `solstone` command no longer lists it as awaiting its first upload, and a newly paired device with sources turned on or paused shows as quiet instead of awaiting its first upload. paired apps reading your journal's shared sources list also get the latest sync time for Safari on an iphone or ipad.
- page names in the side rail, such as suggestions in narrower browser windows or on tablets, no longer get cut off or clip at the bottom, and wrap onto a second line when needed. counts on the side rail and dock stay clear of their icons, and labels on the dock no longer clip at the bottom.
- background checks for unfinished work on larger journals now do much less repeated disk reading and processing without changing what gets checked.
- an import no longer briefly shows an error or unavailable status while it is starting or finishing.

## [2.0.91] - 2026-11-25

### Added

- when your journal runs on a computer, you can now sync Garmin Connect with your own Personal API key under settings → sync. your journal brings in workouts, sleep, HRV, heart rate, Body Battery, stress, SpO2, weight, steps, hydration, cycle and nutrition logs directly from Garmin Connect, lists Garmin under sources, and lets you move individual sync runs to trash from the Garmin card.
- connected agents with body permission now have a separate cycle and pregnancy option, off for every agent, including ones you've already connected, for menstrual cycle, fertility, pregnancy and related logs across your body sources. Garmin workout location coordinates follow your places permission and location detail (exact locations, ~1 km areas, or none when location detail is names only or places is off).
- in a facet's list of entities, you can now select several and detach them from that facet in one go. they stay in your journal, your journal won't add them back to that facet on its own, and you can re-attach any of them anytime. thanks @dvanduzer for the suggestion (#429).
- in agents, the page for an agent you've connected that hasn't asked your journal anything this week now offers up to three ideas to ask it, based on what your journal holds and what that agent may see, each with a copy button. you also see them right after you connect one.

### Changed

- your journal now also suggests possible duplicates among the people, companies and other entities in your journal when two share an email address or another name, or have similar names in different facets. nothing is merged unless you choose it.
- the side rail now sorts your pages into three groups: your journal, shaping and running. home shows a count when something needs your attention, and suggestions and import show how many things wait for your review. the counts update as things change and take the place of the status mark that used to sit in the side rail.
- the health page is now called status.
- if you haven't chosen your own pins, the side rail now pins transcripts, entities, activities and suggestions instead of search, entities and thinking. every page is still in more. when body, map or speakers first has something in it, your journal offers to pin that page; choose not now and it won't ask again.
- sources and import now share a switcher at the top of each page. sources also has a syncs section that shows Plaud, Granola and Garmin once connected, with when each last added something or was last checked and whether its hourly sync is off.
- your agents can now read daily active calories and time in each sleep stage (keeping awake time separate from time asleep) from Apple Health, Oura and Garmin when they ask for a body summary over a week or date range, along with daily resting heart rate and heart rate variability ranges from Apple Health and daily heart rate ranges with peak and low times from all three, each with its reading count. this applies when you've given them access to transcripts, summaries and body across your whole journal.
- each day's searchable body summary now includes reading values and ranges, daily totals for steps, distance and flights climbed (separately for each source and named app or device, where entries of the same kind don't overlap), and sleep-stage durations from Apple Health and Garmin. for Oura's daily readiness, sleep, activity and other daily entries, the searchable summary lists them by name only, without their scores or values.
- connected agents also receive updated instructions for reading daily body summaries across a week or date range, including that each night is filed on the morning it ended and that a split night can have more than one entry.

### Fixed

- settings replies from your journal's web app no longer include credentials saved in your journal: your backup keys and any credentials for your own backup storage, your Oura connection credentials, any saved key for your own endpoint kept when you turned on confidential processing, and an older voice API key if an upgraded journal still carried one. only what you'd already authorized could receive those replies, so this is added protection. your saved connections and backups keep working as before.
- accepting a suggested merge now keeps the merged name as another name, the way a merge you start yourself already did.
- an entity you move to the trash no longer appears in possible duplicates.
- if your journal's search index is missing, search now rebuilds it right away instead of waiting for the next daily check, and drops results from days that are no longer in your journal's folder. if many days disappear at once, for example when a drive isn't connected, search keeps their results instead of dropping them.
- calendar events now show on the right day after you change your home timezone in settings.
- a transcript with one damaged line now shows the rest of its lines instead of nothing, and the journal no longer drops an entry it was adding to a day when two of its parts write at once.
- when you type a request to an agent in a tmux session you've listed in `output_sessions`, your journal now keeps the request as yours and usually describes the work that follows as the agent's, so it is less likely to credit that work to you. thanks @dvanduzer for the retest (#424).
- on windows, a single slow status check during setup no longer leaves the journal window saying "the journal isn't answering". the window checks once more first.
- when `solstone journal importer` gets an audio file it can't read, it now prints one plain line, without the media library's extra log lines or an internal error dump.
- `solstone call` before first-run setup is finished now says your journal isn't set up yet, instead of saying the journal returned an unreadable error.

## [2.0.90] - 2026-11-24

### Changed

- connected agents allowed to see entities now see each one's type when listing people and projects, and a person or project in more than one facet shows once unless the agent asks about a single facet. they can also read several entities and their allowed profile pics at once, and weekly and date-range summaries now list up to 50 other people per day alongside a summary of who came up and who appeared together across the whole range.
- when connected agents read activities or a week, people seen in imported photos are now listed separately from people who appeared on screen, such as in screen frames and imported screenshots.
- connected agents also get updated instructions for reading people across a date range, counting both participants and people heard in a moment as present.

### Fixed

- audio recordings that stopped before any sound was saved no longer show up on your health page as recordings that could not be read. audio recordings already held that way get one more check, which takes the empty ones off your health page while unreadable recordings stay on hold.
- an audio file you imported now reads "audio" when you delete it from the import page. it read "audio folder" before, which only fits files the old audio folder sync brought in.
- during first-run setup, if your journal returned an error, the setup page could show a script error instead of the actual message. it now shows the error message.
- `solstone journal importer` now prints a short summary line when an audio import finishes instead of an internal debug dump.
- the journal storage reference for your agents no longer lists a `social/` folder that isn't part of your journal.
- `solstone journal doctor` now explains when thinking hasn't been checked yet instead of printing the raw code `brain_record_missing`.
- the import page's tray and history now use the same "review and confirm" label for files waiting on your review.
- a count of one now reads in the singular in more places, mostly when you delete or erase something: entities, imports, segments and what's in the trash, a backup that holds the only copy of a day, and a voice's statement count when you teach it. connecting an agent again also reads more clearly.

## [2.0.89] - 2026-11-23

### Added

- when you allow an agent to read places, you can choose how much location detail to share: exact locations (the default when you turn places on), ~1 km areas, or names only. you can pick or change this level when connecting an agent, on the agents page, or with `solstone journal mcp permission set --places-precision`. agents that already have places permission stay at names only until you change them, and places you hid stay out at every level.
- you can now import these chat and transcript exports directly: Telegram Desktop single-chat JSON and HTML exports, Slack channel JSON exports, Fireflies CSV transcripts, MacWhisper JSON transcripts, Whisper JSON and TSV transcripts, and Podcasting 2.0 JSON transcripts. other unrecognized JSON, CSV, TSV and HTML files are still refused.
- when you send a file to your journal from an up-to-date solstone app, the import page now shows it under "from this device" as it travels: sending, in your journal, waiting for your review, completed, or needs attention. a file that waits for you opens a review page that shows what your journal found, lets you choose its facet and add a short note where that applies, and start it or discard the waiting copy. import history marks these "ready to review" with a link to review and start.

### Changed

- connected agents with places permission now see up to 50 visits, stays and stretches of location readings per day in weekly and date-range summaries, a list of your places with day counts, every entry when reading a day's locations, and location details on listed activities, each carrying exact locations, ~1 km areas or names only, as you chose. searching places now returns one result per day.
- an agent connected to your journal now gets updated instructions for showing your photos or imported screenshots in a page it builds for you.
- Plaud sync now uses Plaud's official sign-in, in settings → sync or with `solstone journal importer --connect plaud`. if you used a web token before, sign in to keep syncing. disconnecting keeps the recordings already in your journal. settings no longer has an API keys tab. after signing in, use **check now** in settings → sync to look for new recordings, or turn on hourly sync.
- shared tools and everyday names are less likely to pull activity toward the wrong facet or crowd the list of names your journal reads for each facet when telling facets apart. an entity attached to more than one active facet now appears in that list only under a facet that holds more than half of its saved notes across active facets. when thinking runs for one facet, it still reads up to 20 of that facet's attached entities, shared ones included. thanks @dvanduzer for the report (#429).

### Fixed

- text and image imports now read "text" and "image" on the import page, like every other source, in the list, on an import's own page and while one is running. they could read "Text" or "Image" before.
- an agent working in a tmux session you've listed in `output_sessions` is now usually named by the session, as in "the agent in qa", rather than by its window's title. thanks @dvanduzer for the retest (#424).
- `solstone journal backup` and its offload, destination and recovery-key commands, and `solstone journal maintenance` and `maintenance run`, now say which command or ID is missing instead of printing an empty "unrecognized arguments" line. segment commands no longer put "unrecognized arguments" before that message, and `solstone journal doctor` no longer ends its caught-up line with an empty "set aside" when nothing is set aside.
- a count of one now reads in the singular in more places: Evernote, calendar and PDF import previews and summaries, the month map's description, and several `solstone journal` commands.
- when signing in to ChatGPT for thinking can't finish on its own, such as from a phone or a browser on another computer, the thinking page no longer says it will, and shows the box for the address your browser ends on. on a phone, that box stays above the keyboard.

## [2.0.88] - 2026-11-22

### Added

- agents have a new messages permission, and it's off for every agent, including agents you've already connected. if an agent has transcripts, it can still read the words spoken in a meeting. turn on messages for that agent to share written chats it has access to, including the meeting chat. a summary your journal made from a chat still reaches an agent you've let see summaries. an agent needs both transcripts and messages to read a conversation when your journal can't tell if it was spoken or written.
- for troubleshooting, setting `debug.log_talent_requests` to `true` in `config/journal.json` keeps the exact request each thinking run made in that run's log, so the run can be sent again exactly as it ran. it's off by default. while it's on, run logs hold another copy of what each run read, and a busy journal can grow by tens of megabytes a day. those copies are removed with the rest of the run log, after 30 days by default. deleting or erasing the segment they came from doesn't remove them sooner, and backups keep them as long as they keep the rest of your journal. thanks @dvanduzer for the report (#425).
- on a day with written chats, the transcripts page has a switch at the top: everything, transcripts or messages. what it leaves out stays on the day, drawn faintly. a chat or AI chat you imported reads as messages: who sent each one, who it went to and when it was sent, where the chat says so. a search match in a long message opens at the matching passage.
- when you import from the solstone app for linux, you can close the window while your files are on their way to your journal.

### Changed

- in the solstone app for mac, windows or linux, once that app has the update that adds it, signing in to ChatGPT for thinking finishes on its own after you've signed in to ChatGPT in your browser, even when your journal runs on a different computer. there's no address to copy and paste. on a phone, you still paste the address your browser ends on.
- an agent you've let see your photos or imported screenshots can now ask for thumbnails instead of the standard smaller copy, including in batches.
- for an agent you've let see your photos, day summaries now include up to 50 photos per day, load faster across a date range, and list each day's photos from earliest to latest. day summaries, search results, and photo entries the agent reads include each photo's time, leaving it out when a photo had no time of its own and was dated by its import.
- facets now have one picker for icons, emoji, or a color dot only, replacing the separate emoji and icon settings in facet appearance. the emoji tab includes a paste box that keeps joined emoji such as 🧑‍💻 whole and rejects digits or mixed text. adding a facet and adding a custom activity use the same picker. thanks @dvanduzer for the report and feedback (#427).
- a facet's chosen icon or emoji now shows across settings, activities, entities, agents, and home. on home, facet titles and icons show on the time-in-each-facet chips, and on today's activity rows when you have more than one active facet.
- adding a facet now includes an optional description field explaining how your journal uses it to tell facets apart. when you have more than one active facet, settings shows a note on any active facet missing a description.
- on the transcripts page, each column under "detail" is headed by the device that added it. audio, screen, imports, pages and photos each keep one color under "day" and under "detail", and a key above them lists the kinds that day has. when you're viewing today, a line by the date names the device with the latest recording and its time, and anything new appears while the page is open. long messages and transcript lines now wrap at a comfortable reading width.
- the sources page now links to the import page, for files and exports from other apps. the import page links to the sources page. the close button in dialogs is easier to hit, and on a phone so is a notification's. small text in notifications and the navigation labels is a little larger.
- recordings from your Plaud sync, and recordings the old audio folder sync brought in, no longer appear in import history or in the import list an agent can read, so history shows what you chose to import. you can still delete them from transcripts. Oura's syncs still appear in import history for now.
- an entity's all-facets page now shows its moments from every facet it's in that you haven't muted, newest first, each with the facet it came from. a moment's day, a connection's day and the day a face came from now open that day in transcripts instead of the thinking page; a connection's day and a face's day open at the recording where there is one. you can sort the entities list by name, and the sort stays when you go back or reload. the detected entities table no longer has a type column, and the small buttons on entities pages are easier to press.
- `solstone journal talent list` now shows what runs on a cadence, such as pulse, in its own group instead of under unscheduled. thanks @dvanduzer for the report (#426).

### Fixed

- photo descriptions a connected agent reads in search and day summaries no longer carry stray spaces around punctuation.
- if the last status update has no reliable time, health now explains why it can't tell whether your journal is caught up.
- an entity's notes count, on its all-facets page and in the entities list, no longer includes notes in facets you've muted, and its all-facets page no longer lists those facets. a moment now shows only the day it came up, not the time your journal wrote it down. each of a person's saved voice samples now names where it came from, such as the device, instead of the recording's internal name, which shows when you hover over the device.
- work an agent does on its own in a tmux session you've listed in `output_sessions` is now usually described as the agent's, such as "the agent in qa ran the tests", so your journal is less likely to credit it to you. thanks @dvanduzer for the report (#424).
- search results from imported captions show the speaker's name instead of caption markup.
- a count of one now reads in the singular across home, health, entities, import, backup and the map, and a few lines that read wrong now read right, such as a device that "last added to your journal just now."

## [2.0.87] - 2026-11-21

### Added

- an agent you've let see your whole journal, with transcripts and summaries, can now read a date range of up to a year as one row per day. each day carries its journal link and, when available, a top memory and quotes with their activity title. it can also include body, places, photos, notes and people for the kinds you've allowed.
- an agent connected to your journal now gets instructions for showing your photos in something it builds for you, such as a printable book. where the agent's own app lets a page reach your journal, the instructions are for a page that loads each photo from your journal when you open it. your journal makes no public link for them.
- an agent connected to your journal now sees where each search result and entry came from and what kind it is, such as a note, a photo or a transcript. asking for one source, such as Obsidian, now covers everything from that source it may read.
- notes shared alongside a photo from the solstone app for android now appear with the photo, separated from your journal's generated description.
- your import list now shows where an import came from when your journal knows, such as your browser, the command line or your phone.
- when you choose an Obsidian vault your journal already has from another device, the notice now names that device the way you named it, and leaves out devices you removed.

### Fixed

- imported conversations that opened to an empty pane now show their text in transcripts.
- when terminal text from earlier comes back into view, such as when an agent redraws its replies or you scroll back, your journal is less likely to describe it as something you just did. thanks @dvanduzer for the report (#422).
- profile pic suggestions from past meetings could take an extra day to appear.
- on linux, `solstone journal setup` could stop at its first step after you installed solstone with apt, dnf or zypper, with a `disk_space` error in `solstone journal doctor`. it now skips that check for package installs.
- on windows, setting up a journal could occasionally fail with an access-denied error while saving installation details.

## [2.0.86] - 2026-11-20

### Added

- you can let an agent see screenshots and ask for a picture from a specific moment on your screen.
- agents you allow to see photos now receive the photo itself, as a smaller copy without location or camera details, along with your journal's description of it.
- your agents can read several journal entries, transcripts or activities in one call.
- an agent can ask for daily summaries of body, places, photos, notes and people when it reads a week.
- your agents can now filter journal searches by person, place or activity, and by more than one kind at once. photo and note results can include a preview and a link into your journal.
- profile pics is a new choice under entities for each agent you connect. it starts on, and agents you connected before keep receiving profile pics until you turn it off on the agents page.

### Changed

- imported notes, documents, transcripts, screenshots and photos show their kinds on the transcripts page and in search. notes and documents show the day they belong to.
- "photos of people" and "photo" are now "profile pics" and "profile pic", in settings and on a person's page.
- your journal now sorts more of the files you import: meeting transcripts, chat exports and caption files go to transcripts, lists such as schedules, changelogs and glossaries stay notes, and more of the screenshots you import as images are recognized as screenshots.

### Fixed

- search and week summaries show your agents a photo description or caption when available. document search previews can now show text from the document.
- media offload on a large journal on linux or mac could stop at the computer's limit on open files and never finish. it now works through your older recordings in batches until it has proposed enough to bring your media back within your media budget. when the offload command stops while preparing proposals, it now says why.
- search could miss words in long paragraphs and code blocks in markdown files. those words now show up in search.
- photos you share or import now show their picture on the transcripts page, instead of text alone. click or tap a photo to open it larger.
- photos now land on the day and time they were taken, in the time zone where they were taken, rather than the time you imported them or a date guessed from the filename. when a photo has no date inside it, your journal places it at import time and says so on the photo and its import page.
- if you try to upload a HEIC or HEIF photo directly on the import page, your journal now tells you to add it through the solstone app on your phone or computer, or convert it to JPEG first.

## [2.0.85] - 2026-11-19

### Added

- thinking has a new thoughts per hour tab. it shows how many thoughts your journal finishes in a typical hour of thinking over the last 24 hours, 7 days or 30 days, how much of it was catching up on older days, and how much didn't finish. setup shows that number for the last 24 hours and links to it.

### Changed

- notes, documents, calendar, places and photos are now their own choices in what a connected agent may see. before, transcripts access let an agent read all of these. a new connection starts with them off, and an agent you connected before this update can't read them until you turn them on under what it may see on the agents page. to read the description of an image your journal recognizes as a screenshot, an agent needs screen text instead of photos.
- your journal keeps what it reads from new audio, PDF, chat, and Evernote imports, and no longer keeps its own copy of the file you imported. to keep that copy, turn on **keep originals** on the import screen or under Plaud on the settings page. your journal still keeps one copy of each photo you import directly.
- your journal now sorts the text files you import into notes, documents, and transcripts.
- home can open sooner on a slow connection the first time it loads, because its files now arrive smaller.
- on home, the time in each facet now shows hours and minutes, like 3h 46m, and "measured for 3 of 5 activities" appears only when some activities have no time measured.
- the `#today=2025-10-22T15:30` demo time on your journal's home page now also applies to the weekly reflection and connections.

### Fixed

- security fix: with confidential processing on, your journal now sends only to machines that booted the service's current published build. the previous build ran a linux kernel with a flaw in how it handles some incoming connection requests (CVE-2026-98432): anyone who could reach one of its machines could in principle have run their own code there and reached what it was processing. the published exploit relies on a network feature the service doesn't use. the previous build also let a request from any journal using confidential processing make the machine open a file on itself or fetch from its own internal services, by asking it to load an image or audio from a web link or file path instead of the request carrying it (CVE-2026-15974). the service keeps no record that could show whether either flaw was used. if your journal reaches a machine that booted the previous build, it refuses that machine and tries another. if you use confidential processing, install this update.
- a Strava or Apple Health export you upload is no longer included in your backups, even before its import starts.
- photos of people could be missing in large journals after overnight processing. your journal now checks only the activities with faces in them when it recovers those photos.
- the import page now shows when a file is uploading and asks you to keep the page open until it finishes.
- a facet's color now updates when you choose a swatch and press "apply color".
- when a summary on home was saved without a record of what it covers, the line under it now reads "what this summary covers wasn't saved with it."
- on the map, a link that wraps onto a second line no longer runs into the line below it.
- in thinking's runs tab, the dates under the day picker now say what they are: days thinking hasn't caught up with yet. they're also colored like thinking's other links, in light and dark mode.
- when your thinking provider refuses a request because it can't be used right now, your journal stops asking it about the rest of a day's backlog. it tries that day again later, waiting longer each time the provider still refuses, and picks the rest of the day back up once the provider answers.
- on the settings page, changing the priority of an activity a facet starts with, such as meetings or email, now saves. before, it was refused with "update failed" and the priority went back to "normal".
- on the settings page, adding your own activity to a facet that has only the activities it starts with now keeps them, where before it dropped all but meetings, email and messaging. editing the description or instructions of an activity a facet starts with, or removing one, now saves too (meetings, email and messaging still can't be removed). before, those changes were refused with "update failed" or "remove failed".
- when an agent you limited to some facets asks for an activity's sources and it may read none of them, your journal now tells it that it may not read them, and that asking again won't change that. before, it said a file couldn't be read and to try again later, so the agent would ask again for something it could never get. thanks @dvanduzer for the report (#415).

## [2.0.84] - 2026-11-19

on windows, 2.0.84 is the first update since 2.0.82, so it also brings everything listed under 2.0.83.

### Fixed

- on windows, an update could leave your journal unable to start on its own the next time you signed in or restarted your computer. it kept running until then. updates no longer do this, starting with the update to this version.

## [2.0.83] - 2026-11-18

2.0.83 isn't available on windows. on windows, your journal stays on 2.0.82 and gets these changes in 2.0.84.

### Added

- for demos, add `#today=2025-10-22T15:30` to the address of your journal's home page to show the today and yesterday summaries for an earlier date and time. the time uses your journal's time zone.
- a new year page shows a whole year of your journal at once. the days view shows each day, colored by how many activities or location records your journal holds for it. the threads view shows each place and each name your journal found as a row across the year's weeks. find it under "more".
- your connected agents can now suggest that two people in your journal are the same person, such as two spellings of one name. it waits in suggestions and shows both people from your journal. you choose which name they go by, and accepting merges them into one person. a merge can't be undone.

### Changed

- audio folder sync (`--sync audio`) is gone from the journal on your computer. recordings already in your journal stay, and new recordings in that folder no longer come in on their own. you can still import an audio file or an audio archive with `solstone journal importer`.
- the settings page no longer has a "re-validate all keys" button, because your journal can't check a Plaud token in this version. the check mark beside your token still shows whether one is saved.
- short new messages on a screen that otherwise looks the same, like a chat reply of a line or two, are now described in your journal more often.

### Fixed

- in transcripts, the names your journal found in a stretch now read plainly on a tab called names, each with its context and without the tags around it. search results show them the same way. screenshot entries show the caption without the category label.
- your journal is less likely to describe an old command or message that stays on your screen, like one in a terminal you left open, as something you just did.
- the entities list shows every name again when the list is narrow. before, the names could be pushed out of each row. rows also stop saying what kind of name each one is, since the folders already sort them that way.
- times were an hour off in places that changed their clock rules recently, including British Columbia, Alberta, Manitoba and Morocco. they're right again on windows. on mac and linux your journal now uses your computer's own time zone rules, so its times match your computer's clock once your system has its latest time zone update.
- some calendar files that were refused, came in with no events, or came in with lines run together, now import correctly. a repeating event that can never happen no longer stalls the import.
- on a day the clocks change, workouts and other body data now show at the right time in that day's activities.
- on linux computers with arm processors, media offload no longer stops every run before it begins.
- some older days could get stuck before their daily briefing. they now finish.
- people and activity details could be left out when nightly photo maintenance overlapped with thinking. this resolves that conflict.
- photos of people can now be suggested from more of your older meetings.
- in settings, a field you changed and moved off, or pressed Enter in, just before reloading the page, closing the tab or opening health, backup or suggestions is now saved too.
- on the settings page, focus now stays where you were when you press Enter to save your name, aliases, emails, time zone or Plaud token, turn "leave out other voices" or "suggest photos of people" on or off, erase face data, or connect, check or disconnect Granola: in the field, or on the button you pressed while it's working, then on what took its place, such as Granola's "check now" or the line saying what disconnecting kept. before, focus was dropped, so if you use a keyboard or a screen reader, you lost your place.
- on the settings page, focus now stays where you were when you add a facet, mute or unmute one, press Enter to save its name or emoji, load older entries in its activity log, or add or remove one of its activities: on the button you pressed while it's working, then on what took its place, such as the next activity or the older entries. choosing "facets" from the section menu on a narrow screen now puts focus on the facets heading. before, focus was dropped, so if you use a keyboard or a screen reader, you lost your place. an activity under "add activity", a facet's emoji and its color now answer Enter and Space as well as a click.
- fixed a case where home kept loading while live updates were unavailable.

## [2.0.82] - 2026-11-17

### Added

- a person's page now lists saved voice samples with their date, time and a link to the recording. you can remove a sample that belongs to someone else.
- merge previews now show voice samples added, notes under the name being merged, speaker labels and activities affected.
- on linux, a journal installed with `https://solstone.app/install.sh` the default way, not as a package, now updates itself once a day. it checks the signed release catalogue, checks the installer that catalogue names before running it, and installs a newer version in the background. it never restarts your journal: the new version starts the next time your journal does. a new install turns this on and says so, and a journal you already have asks you once in its status pane. `solstone update --automatic off` turns it off.
- on linux, if an automatic update doesn't work twice in a row, your journal stops trying, tells you, and keeps running the version it has. the status pane has a button to try again.

### Changed

- on linux, when a newer version is installed and waiting, the status pane now says it starts the next time your journal does. before, it said the update status was unknown.
- on linux, when a security update is installed and only a restart is missing, your journal now says so and has a button to restart it.
- on linux, `solstone update --check` and the status pane on a package install now say how updates arrive: through your system's updater, once the solstone repository is set up.
- the journal no longer describes a screen again when it looks the same as it did a few minutes earlier. it keeps the earlier description, so a quiet desk uses much less of the thinking you chose. when no screen changed and nothing was said, it also keeps its earlier account of what you were doing.
- on windows, with confidential processing your journal now keeps one secure connection open instead of opening a new one for each step, so each step starts sooner.
- the import page now works like home, transcripts and search: moving between it and the other pages that work this way no longer loads a new page, so it's quicker and the rest of the dashboard stays where it was.
- settings now works like home, transcripts and search: moving between it and the other pages that work this way, by the side rail or a link, no longer loads a new page, so it's quicker and the rest of the dashboard stays where it was.

### Fixed

- security fix: a connected agent suggesting a correction could use the reply to check guesses about your answers or a speaker the transcript did not name.
- health could overlook an unfinished screen file when another display from the same moment was ready. it now includes the unfinished work.
- in suggestions, a card saying something was a recording or video no longer shows "off" under "your journal says", speaker names stay on one line, and "today" and "yesterday" are lowercase mid-sentence.
- when you use your own model endpoint, the thinking page and connection test now wait for your journal's running request instead of reporting a failure while it is busy.
- recordings tagged with dominant television or music no longer add voice samples to a person. speech with light background music can still contribute samples. existing samples stay available for you to review.
- on linux, after an update that stopped part-way, `solstone update --check` and the status pane now say an update is still available, and running `solstone update` again finishes it. before, they could say your journal was up to date while the solstone app was still on its older version.
- after you merge two entities, the activities that named the one you merged away now name the one you kept, not an internal id, and an activity that already named the one you kept lists it once.
- a connected agent that may see entities now also finds, by name, the activities an earlier merge labelled with an internal id.
- the speakers page no longer lists you under "known voices" when voice samples were saved to you, for example by merging another person into you. your own voice stays under "your voice".
- new conversation could be treated as unchanged when it ran about as long as the one before it, so who said each line, and the people detected in it, weren't worked out for that stretch. any new speech now counts as a change.
- with your own endpoint, when the server answers that it doesn't have the model, that you've hit a rate limit, or with a server error, your journal now waits and tries that work again later. before, it could send the same request several times in a row.
- on the thinking page, focus now stays where you were when you check, clear or save a key, choose a model, switch where the thinking happens, turn confidential processing on or off, or change its audio setting, sign in to ChatGPT or sign out, install local thinking or cancel it, and when you open a choice or go back from it with "‹ thinking": on the same button if it's still there, otherwise on what took its place. a refresh that brings nothing new now leaves the page as it is, and an endpoint you're typing stays as you typed it. before, focus was dropped or landed on a status line, so if you use a keyboard or a screen reader, you lost your place.
- on the import page, focus now stays where you were when you open a source or go back to the sources, validate, preview or start an import, answer a facet question, delete an import, load more of your history, or turn a page of an import's content: on the same button if it's still there, otherwise on what took its place, such as the import's progress or the next import in your history. a refresh that brings nothing new now leaves the page as it is, and "bookkeeping" on an import's page stays open if you opened it. before, focus was dropped, so if you use a keyboard or a screen reader, you lost your place.
- in settings, the "clean up logs" box now closes, and a cleanup that ran no longer says it failed.
- in settings, a change you made just before moving to home, transcripts or another page that works like them is now saved.
- on the settings page, focus now stays where you were when you erase or recover something in the trash, turn "keep audio with no speech" on or off, clean up logs, or answer the question about local access: on the button you pressed while it's working, then on what took its place, such as the next thing in the trash or the local access switch. before, focus was dropped, or in the trash it landed above the list, so if you use a keyboard or a screen reader, you lost your place.

## [2.0.81] - 2026-11-16

### Added

- when you erase something from the trash, you can also remove it from your backups, so restoring your journal from a backup can't bring it back. your backups stay, with everything else in them. the choice starts unticked unless you turn on "also remove erased things from your backups" in trash settings, which also covers what the trash erases on its date. if backup is paused or can't reach your storage, erase still happens on time and your backups follow when they can. it doesn't reach a place your backup lived before, backups made while your journal was in another folder, some media an older version of your journal archived, copies your other devices made, or what was erased before this release. the journal on windows doesn't offer it yet. `--from-backups` and `--not-from-backups` choose it from the command line.
- your connected agents can suggest a correction when something in your journal is wrong: who said a line, what actually happened, that it was a recording or video playing, or a person's name. each one waits in suggestions with the agent named, and nothing changes until you accept it. you can edit an account of what happened or a name before you accept it, undo it afterwards, or turn suggestions off for an agent on its page in agents.

### Changed

- home's "add your phone" step points to solstone.app/mobile, the page for the solstone app on phones and tablets. the old address still works.
- the stats and thinking pages now work like home, transcripts and search: moving between them and the other pages that work this way no longer loads a new page, so it's quicker and the rest of the dashboard stays where it was.
- your journal now keeps working through older recordings and days whenever it has room, rather than pausing for minutes between small batches. newer work still goes first. if the model stops answering for a while, your journal tries again after five minutes and picks the older work back up as soon as the model answers again, instead of setting it aside until it next goes back through your older days.
- your journal now thinks one step at a time, whichever model you use, and always takes the most important step next, so a question you ask goes before older work. on mac and linux, with confidential processing it keeps one secure connection open instead of opening a new one for each step, so each step starts sooner. with your own keys or your own endpoint, your journal no longer sends several requests at once. the `confidential_history_rest_seconds` and `parallel_slots` settings are no longer used.

### Fixed

- while photos of people catch up, older meetings still waiting for one are no longer read again every hour.
- importing an audio file from the command line on a computer without a graphics card could stop waiting after 30 seconds and report the import as still processing. it now waits longer for longer recordings.
- the dashboard's confirmations and prompts now appear in the page, so actions such as unpairing a device or renaming an agent key work even when the app showing your journal doesn't draw browser dialogs.
- on the agents and network pages, when the page refreshes itself and nothing has changed, it now stays as it is, so a screen reader no longer reads the button you're on again each time. when it refreshes with something new, what you're typing in the "your own domain" setup on agents stays as you typed it, and so does an address you type under "use a different address" on network. before, a refresh like that could empty or reset it, and on network, "apply" could then send your journal's old address instead of the one you typed. if going back on the agents page closes a box, focus now moves to the start of the page instead of being dropped.
- on the stats page, focus now stays where you were when you press "process now", "redo from scratch", "refresh" or "try again": on the same button, or on "refresh" once the page has loaded after "try again". a refresh that brings nothing new now leaves the page as it is, and "processing details" stays open if you opened it. before, focus was dropped, so if you use a keyboard or a screen reader, you lost your place.

## [2.0.80] - 2026-11-15

### Added

- photos of people: on a computer, your journal now finds faces in your meeting recordings and offers photos on each person's page, where you choose one, say it isn't them, or choose none. it's on by default, and past meeting recordings still in your journal are read a little at a time in the background. the photo you choose shows beside their name. agents you connect can receive a person's photo, marked as a suggestion until you choose it. to turn it off, or to erase face data once it's off, go to settings, vision.
- your agent can now give you links to places in your journal, including activities, people, days and recordings. opening a place needs a version of the solstone app that supports journal links; older versions may open the app without opening the place.
- when you answer whether a name in your journal is one of your people, activities that already named them, in the facet where you answered, now follow your answer. they list that person. recent activities also show them as attending when the recording shows it, and older ones keep the role they had. change your answer and they follow that too. an activity whose people you edited yourself stays as you left it.
- your journal keeps the screenshots the solstone app takes in, each at the minute you took it. a journal from before 2.0.75 doesn't keep them, so the app says your screenshots are waiting for a journal update.

### Changed

- deleting one or several segments, an import or a stretch of time now changes what your journal made from it. activities made from it drop it at once, and the write-ups of its days and weeks leave search. your journal then writes those again from what's left, with the thinking you chose, however long ago the day was. detected entities drop it too, and any voice samples from it leave your known voices. recovering it from the trash writes the activities and write-ups again with it, and puts back its detected entities and the voice samples of anyone still in your journal. the entities you're tending stay, and what your journal wrote about them may still mention it. deleting body data works as before.
- the agents page now works like home, transcripts and search: moving between it and the other pages that work this way no longer loads a new page, so it's quicker and the rest of the dashboard stays where it was.

### Fixed

- in settings, under transcription, turning on "leave out other voices" now shows its confirmation. before, the confirmation never appeared, so the switch couldn't be turned on there.
- merging two entities no longer loses what the one merged away held: your own voice when it was you, and your answers about which person a name means.
- on windows, your journal no longer fails to start when another program, such as a backup tool, has some of your journal's setup files open to read them.
- fixed a problem after you answered whether a name in your journal was one of your people. later activities that named them could be left with no list of who was there, or no story. your answer now holds on days that never mention their full name.
- fixed catch-up on older days slowing to a crawl when one past day had a review step that could not finish on its own. that day is now set aside, and the rest keep going. where a fresh try can clear it, the "try again" button on the health page now retries just that step.
- on the network page, focus now stays where you were after you change a setting, or unpair or forget a device, and when the page refreshes itself: on the same button or choice if it's still there, otherwise on what took its place, such as the next device or the line that says what happened. in the "pair a device" box, it also stays when you check a pairing, when a code runs out or when you ask for a new one. before, focus was dropped, so if you use a keyboard or a screen reader, you lost your place.
- the "pair a device" box now fits your window, and its buttons stay in view while the rest scrolls.
- on every page, closing the "review this report" box or an error message now puts focus back where you were: on the button that opened it, in the box underneath if one is still open, or at the start of the page if that button is gone. an error message now takes focus when it appears, and escape closes it. before, focus was dropped, so if you use a keyboard or a screen reader, you lost your place.
- on every page, a notice that goes away by itself, like the one with "recover" after a delete, now stays while a box is open over the page, and its countdown starts over when you close the box. before, it kept counting down behind the box.
- on the agents page, focus now stays where you were after you change a setting, pause, resume or disconnect an agent, rename a key, delete a memory or dismiss a notice, when you close a box, and when the page refreshes itself: on the same button or choice if it's still there, otherwise on what took its place, such as the next agent, the next memory or the line that says what happened. going back from an agent's page to the list lands on that agent. before, focus was dropped, so if you use a keyboard or a screen reader, you lost your place.

## [2.0.79] - 2026-11-14

### Added

- you can now delete a stretch of time. on a day in transcripts, choose "delete a stretch of time" and pick a "from" and a "to", on one day or across several. everything in your journal from then goes to the trash together, as one thing: each device's audio, screen and location, what you imported, body data and anything else from then. it takes whole segments, so it can reach past the times you pick, and it shows you the times it takes before you confirm. recovering it puts all of it back, and erasing it erases all of it.
- what's still arriving from a device or still being worked on stays in your journal, and the delete says so before you confirm. an import with segments outside the stretch keeps its file. memories your agents saved about that time stay too, and so do activities, summaries and entities made from that stretch, which may still mention it.

### Changed

- a link to a segment that's in the trash now says so and the day it's erased, instead of opening the day as if the link led nowhere.
- on home, originals your retention settings marked now go to the trash when you delete them, one item for each segment. the segment and everything made from it stay in your journal. you can recover them until the trash erases them, and their space comes back then.
- erasing a segment from the trash now erases any originals deleted from it that are waiting there too.
- a segment's transcript now says when its original audio or screen media is in the trash, with a link to the trash.
- deleting the last segment from an import now deletes the import too: the file it kept and its row in your import history go to the trash with the segment, as one thing, and recovering it puts all three back. a photo shared from your iphone makes one segment, so deleting that segment takes the photo. deleting a segment that isn't an import's last leaves the import and its file in your journal, and the delete says so.
- a segment you deleted from an import can't be recovered while that import is in the trash: recover the import first, then the segment. erasing an import now erases its segments still waiting in the trash too, and the import page and the trash say so before you erase.
- connected agents can now read what was said on a day in one go, in time order. before, they read one segment at a time. they can also ask for one source's segments, by the label their list shows for it. what each agent may see hasn't changed.
- an activity that belongs to more than one facet now shows once to a connected agent, under the facet it belongs to most, with the others named beside it. before, it showed once for each facet, so an agent's count of your week ran high.
- connected agents now see what kind each activity was, such as a meeting or writing, and where it came from. a voice your journal has no name for is counted, and no longer listed as a person called Speaker 1.
- an agent asking about a week by a day in the middle of it now gets that week. before, it got nothing unless it named the sunday.
- connected agents now get a short name for each segment, activity, person and project, and it stays the same from one answer to the next, so an agent can keep one and come back to it later. before, each was a long code that changed on every answer and stopped working when your journal restarted or you changed what that agent may see. what each agent may see hasn't changed: your journal checks it every time an agent reads something by its name.
- the sources, support and network pages now work like home, transcripts and search: moving between them and the other pages that work this way no longer loads a new page, so it's quicker and the rest of the dashboard stays where it was.

### Fixed

- security fix: a connected agent that had already found one of your earlier Strava records by searching could still read that record after you hid its day, or after you connected that agent again without the body permission, until your journal next restarted. now that agent can't read it from that moment. only an agent you had connected could do this, and only for a record your journal had already shown it.
- security fix: after you hid a day's body data, a connected agent listing that day's segments could still see a segment that held body data along with a recording or notes, with its time, where it came from, how long it ran and how many lines it held. it couldn't read what was in it. now the list leaves that segment out. only an agent you had connected could see this.
- on windows, after you removed the journal app and installed it again, it could open to nothing but "installation identity record is tombstoned", and "try again" didn't help. it now starts setup instead, with your journal folder already filled in, and setup picks up your journal where it is, with everything in it.
- an activity whose pages, notes or summaries hold a heading the journal also uses, such as "Highlights" or "Note", now gets its list of people. before, the list was never made for it. on a long activity, a line shaped like a date and time range no longer cuts short what the list is made from.
- "finish them" on home now says what finishing does: any original a stopped deletion hadn't deleted yet goes back in its segment. before, it said nothing was put back.
- the network page on a paired device now shows when your journal is closed to devices on your network.
- on the sources page, focus now stays on the page after you press "try again", or when a narrower or wider window changes the layout: on the same button or link if it's drawn again, otherwise at the start of the page. before, focus was dropped, so if you use a keyboard or a screen reader, you lost your place.
- on linux, `solstone update --check` shows its `platform:` line again if you installed the journal as an `.rpm` package, or added the solstone app as a `.deb` or `.rpm` package. before, that line was missing, though updates were still offered.

## [2.0.78] - 2026-11-13

### Added

- on the body page you can now hide a day of body data: that day's readings from Apple Health, Oura and Strava, and a night or workout that starts on it, including the part after midnight. it stays in your journal, and it stays hidden when you import or sync it again or merge a journal archive that holds it. search and the activities page leave it out, and connected agents can't reach it. unhide brings it back as it was, and anything you hid on its own stays hidden.

### Changed

- connected agents now need body, a permission of its own, to read what you imported from Apple Health, Oura or Strava: readings, sleep, workouts, mindfulness sessions and what you logged there. the transcripts permission no longer includes it. a new connection has body ticked. a connection you approved before doesn't, and can't read that data until you tick body for it in the agents app.
- on linux, unless you installed the journal as a `.deb` or `.rpm` package, installing or updating it now removes older installed versions, and keeps this version and the two before it so the installer's `--version` can still take you back to either. a version that is still in use stays.
- entities and speakers now work like home, transcripts and search: moving between them and the other pages that work this way no longer loads a new page, so it's quicker and the rest of the dashboard stays where it was.

### Fixed

- security fix: on linux, local thinking now starts with a new key every time, and only your own account can get it from your journal. before, a web page open in your browser, or another account on the same computer, could use local thinking, read its replies, and make it fetch images from addresses they chose.
- on a large journal, a connected agent's search for a common word could take longer than the agent would wait, most often on the first search after your journal started. those searches are now much quicker. on a journal you already had, the faster search starts once your journal has been busy for a little while after you update.
- on transcripts and the other pages you step through by day, stepping onto the first or last day with an arrow now moves focus to the date between the arrows. before, focus was dropped, so if you use a keyboard or a screen reader, you lost your place.
- on a phone, the list of facets on the entities page now opens on screen, so you can choose one. before, it opened below the bottom of the screen.
- after restoring a backup during setup, new audio is now transcribed without restarting your journal, and it keeps its own troubleshooting logs rather than the backup's. backups now leave those logs out.
- changing your journal folder on linux no longer leaves your journal looking in the old folder, so it starts from the new one, and keeps your other settings.
- on linux, running `solstone journal service start` while your journal is already running no longer waits two minutes and then says it didn't become ready. your journal keeps running as it was.
- on linux and mac, turning on encrypted backup operated by sol pbc sometimes took a few minutes on slower computers. your journal no longer repeats a check of its own program files before it connects, which added to the wait.
- on linux, after installing the command-line tools alone (`--role cli`), a new terminal now finds the `solstone` command in bash and zsh when you have a `~/.bashrc` or `~/.zshrc`, and the installer names the files it changed. before, only a login shell found it, and on some computers not even that.
- importing the same journal archive again skips recordings already present, even after your journal has added processing results. existing duplicate copies stay as they are.
- when a connected agent reads a week that doesn't have its weekly page yet, such as the current week, `get_week` no longer marks every day as having nothing in your journal, which made busy days look empty. it still lists the week's activities and memories.
- `solstone journal archive merge --dry-run` now counts recordings it would skip, rather than files in the archive.
- when a phone sends your calendar again, for example after you pair it with your journal again, events your journal already has are no longer added a second time.
- on some older linux computers, the solstone app on iphone gave up waiting for your journal, so new Obsidian notes and calendar events stayed waiting on the phone. your journal checked its own installed files every time the app checked in, which took longer than the app waits; it now checks them once after it starts.
- when Oura moves an entry by more than a day, your journal keeps it where it was first saved, and the summary now says so instead of saying you deleted it.
- importing a file into a journal on windows no longer fails with "the import could not be prepared."
- on the activities page, a workout, night or mindfulness session from Apple Health, Oura or Strava now shows on the day at its own times, with its name and what kind it is. before, it sat under "without a time" with no name.
- moving quickly between pages in the dashboard now always lands on the page you chose, and a tap on the side rail or dock while a page is still changing is no longer lost.

## [2.0.76] - 2026-11-12

### Added

- connect Granola in settings → sync with your own personal API key, which comes with Granola Business and Enterprise, and the card walks you through getting one in Granola. your journal uses the key only to read your meetings from Granola. they come in with their transcripts, summaries and private notes, and new and edited meetings follow within the hour. a meeting shows under its Granola title, with Granola's summary and your notes kept apart from what was said. disconnecting keeps what is already in your journal.
- when the words change on a computer screen you share while it otherwise looks the same, such as new messages in a chat pane, new rows in your inbox or scrolling to a new part of a page, your journal now keeps that moment too. a screen that sits still adds no extra work.
- saving your own endpoint now also checks that its model can answer in the structured form processing asks for, and tells you if it can't, so you find out before processing fails. thanks @dvanduzer for the report (#418).

### Changed

- on the entities page, the button on a name in a facet's detected list now hides it instead of deleting it. a hidden name stays in your journal and stays hidden however often it's detected again: its detections there are left out of search, connected agents can't reach them, and your journal won't add it to that facet. you can see the names you hid in a facet and unhide them there.
- hiding a person or topic now also leaves its notes, and its detections in its facets, out of search, and connected agents can't reach them. its name, other names and emails can't be changed while it's hidden.
- a hidden activity and what your journal wrote for it, such as its story, are now left out of search, and connected agents can't reach them.
- hiding a place on the map now also leaves it out of what your journal writes about where you were each day: in search, for connected agents and in activities. new daily briefings leave it out too.
- when you leave a memory or a quote out of your week, that week's page is now left out of search. the memory itself stays in your journal and in search.
- when you tell your journal what actually happened in an activity, or that it was a recording or video playing, that now holds for every activity your journal made from the same stretch of the same source, in each of your facets. each one shows your correction and is written again, and removing it from any of them removes it from all. an activity that only partly overlaps takes your correction only for the part they share.
- in an activity you've marked as a recording or video playing, lines in your saved voice are now told as your own recorded voice playing back, not you taking part.
- your daily briefing now reads what you told your journal about an activity as what happened, and, where you've marked a recording, tells it as you watching or listening.
- on your week, "open that moment" now opens the activity it's from, where "that's not right" is. "this isn't right" opens the activity a memory is about, including a memory from your daily briefing that names no activity. when your journal can't tell which activity it is, it opens that day's activities.
- `solstone call entities delete`, `solstone call journal facet delete` and `solstone call speakers wipe --commit` now say the day something is erased in your own time zone, and `facet delete` now answers in a sentence instead of raw output.
- things you delete together, and things you recover or erase together from the trash, now share one line in the removal history for each step.
- on the month map, when a 1 km area would be too small to see, the map now draws the larger area that holds it, so areas no longer overlap. choose a larger area to zoom in to the areas inside it. the list of areas beside the map still shows each 1 km area and its days. thanks @dvanduzer for the suggestion (#419).
- the body page, the activities page, the map and search now work like home, the more page and transcripts: moving between them, or to another day or search on them, no longer loads a new page, so it's quicker and the rest of the dashboard stays where it was.
- on your own endpoint, leaving "leave room for the model to think" unticked now asks your model not to think, so a model that thinks by default usually answers sooner. tick it to let your model think. thanks @dvanduzer for the report (#418).
- your own name no longer takes one of the 20 places in each facet's list of names that your journal reads as it processes your day, so one more of the facet's own names fits. the facets reference your agents read now explains what a facet's description and that list do, and how to curate them. thanks @dvanduzer for the report (#417).

### Fixed

- a segment you deleted before your journal had finished with it could still turn up in search, and for connected agents, because your journal went on to think about it. it now stops thinking about a segment once you delete it, and search leaves out anything your journal wrote about it, including what search already held for it.
- after you correct an activity, your week is now remade only for the days you corrected. a corrected day's memory comes back corrected when the briefing still tells it, rather than being swapped for a different one, and your other days stay as they were.
- when a connected agent asks your journal for something it has none of, such as a transcript of time in your terminal, the answer now always carries the note saying where to look. some agents, Claude Code among them, never saw that note before. thanks @dvanduzer for the report (#415).
- a journal on a mac or linux computer that had been running for a long while could fail to start again after you stopped it, updated it or restarted the computer. it now starts as quickly after a month as after an hour, and it clears out the records it used to keep of every helper program it started, which could take up gigabytes. a stray file in its folders, like the ones Finder adds, no longer stops it from starting, and nor do most damaged records of a helper program. a journal that's already failing to start this way starts again on its own, including after the restart that installs this update.
- stories of long terminal and agent sessions no longer leave out part of the session, or fail to be written, when one stretch of it has no screen description.
- when you make a facet in settings with the name of a facet you deleted, search now sorts that name's segments into the new facet. before, a search of the new facet could miss them.
- since 2.0.74, restoring your journal from encrypted backup operated by sol pbc while you set up a new journal left the backup page showing an error, even though the restore had worked. it now shows the restore finished.
- after a restore during setup, from either kind of backup, or after you retried an interrupted restore, your backup's status could read "backup status is unavailable right now." it now shows your backup's status again.
- when a day mentioned a person or topic you had removed from a facet or hidden, your journal could skip that day's notes for every other person and topic in that facet. it now leaves out only that one and keeps the rest.
- in the frame viewer on transcripts, the left and right arrow keys now move between frames without also changing the day behind it, and the viewer's previous and next controls work from the keyboard.
- what comes in from your ipad is now labeled "your ipad", as the sources page already shows it, instead of "your tablet".
- search now shows when screen text was on screen as a time of day, such as 10:06:30, instead of a count from the start of its recording. so do the screen text tab on transcripts and an entry you open from search, which now reads without stray backslashes or codes like `&lt;`. connected agents get the same time with each screen-text result.
- screen text in a search result now reaches connected agents as it reads when they open the entry, without the extra symbols it used to carry.
- search says "1 match across 1 day" when there is one, and its labels and the app name on a dashboard notice are lowercase like the rest of the dashboard.

## [2.0.75] - 2026-11-11

### Added

- you can now delete a facet in settings. it waits in the trash with everything in it, and recovering it puts it back. segments sorted into it stay in your journal, and a new facet you give its name holds them. if you recover the old facet after making a new one with its name, recovering erases the new one, with everything in it, and the trash page asks you first. what came into your journal while it was in the trash isn't sorted into it when it comes back.
- `solstone call entities delete` moves a person or topic to the trash from the command line, and `--erase` erases it at once.
- when your journal runs on a computer, it reads a short notice, signed by sol pbc, when it starts and once a day after that. the notice names the versions missing a security fix. if your journal, or the solstone app on a computer paired with it, is on one of them, you get a notification and a banner on your journal's home page that says which version to update to and links to what it fixes. the check is a plain request for a public file, like visiting a web page. it carries no identifier and nothing from your journal or your devices.
- you can now bring an Apple Health export in from the Apple Health card on the import page, when your journal runs on a computer. the card shows what the export holds and how much space the import needs before you start, and the import keeps running if you close the page.
- you can bring Oura into your journal through an app you register with Oura yourself. `solstone journal importer --connect oura` asks for the app's client ID and secret the first time, then `--sync oura --save` brings Oura in. its workouts, sleep and readings land on their own days, the same way as Apple Health's. how to register it: [connecting Oura](https://github.com/solpbc/solstone-journal/blob/main/docs/health_imports.md#connecting-oura).
- text that showed in your terminal is now screen text, as text on your screens already was. search finds it, and an agent you let read screen text can read it, with the same best-effort masking of passwords and other secrets. it starts with terminal text your journal thinks about after you update. when an agent asks for a transcript or an activity's sources and gets nothing back, the answer now says where screen and terminal text is. thanks @dvanduzer for the report (#415).

### Changed

- deleting a person or topic on the entities page now moves it to the trash, with its notes in every facet and its voice, in place of a delete you could cancel for 10 seconds. you can select several and delete them together. if someone you deleted turns up again in what you share, they come back as someone new, and recovering the one in the trash puts them back beside the new one.
- clearing what your journal keeps about voices (`solstone call speakers wipe --commit`) now moves it to the trash as one item, which you can recover until it's erased. it now also reaches recordings it used to miss and the voices your journal was still grouping. voices you turned down, groups you dismissed and lines you marked as yours stay. people and recordings already in the trash keep theirs.
- when `solstone journal facet merge` finds a file of the same name in both facets, the copy from the facet merged away now waits in the trash. recovering it puts that copy in place of the one the merge kept.
- the trash page now shows anything that stopped part way into the trash or back out of it.
- `solstone journal entities doctor` is gone. it only recorded old deletes, and a name you delete is no longer kept from coming back.
- on linux, `solstone update` on a journal installed by the journal's own installer in its usual place now updates it through the solstone installer, which keeps it where it is and updates it from then on.
- on linux, when a journal was installed from a `.deb` or `.rpm` by hand, `solstone update` now names the one command that records it.
- the journal's own linux installer, run by itself in its usual place, no longer starts a new installation. it still updates one it installed before, and for a new one it names the solstone installer's command.
- on linux, the journal's own installer now always checks what it downloads against sol pbc's signature. `--skip-signature` is gone, and if minisign is missing, an online install downloads a checked copy of it.
- the areas on the month map keep their places. before, a stop far from the others could shift every area in that month.
- you can now delete a Strava, Apple Health or Oura import, from its page or by selecting several on the import page. it waits in the trash like any other import, and erase removes it. this now covers every import except journal archives. a delete takes only what that import was the first to bring in, and anything an earlier import brought in stays.
- deleting a Strava workout on the body page now moves it to the trash, where you can recover it, in place of a delete you could cancel for 10 seconds.
- importing an Apple Health export or a Strava download again brings back what you deleted from it. each Apple Health export holds your whole history, so a newer one brings back days you deleted too.
- a sync no longer brings back what you deleted. an Oura sync leaves out what you deleted, and an audio folder file or Plaud recording you deleted no longer comes back at the next sync. asking Oura for a range of days brings those days back, and importing a file again brings it back.
- when you delete an Evernote import after this update, the note text kept only for it goes to the trash too, and erase removes it. deleting a note on its own takes its kept text the same way.
- notes you deleted now come back in a later Evernote export. if you deleted the whole import, you can bring the same file in again.
- the journal app on windows checks for a journal update once a day, downloads it in the background on a connection that isn't metered, and installs it the next time the app starts, including a sign-in start. settings still checks, downloads, and installs now. a journal that was running starts again afterward. a journal that was stopped stays stopped.
- moving between home, the more page and transcripts, and to another day in transcripts, no longer loads a new page, so it's quicker and the rest of the dashboard stays where it was.
- `--sync oura` without `--save` now says which days it would ask Oura for, from what your journal already holds, and doesn't ask Oura anything.
- an earlier Strava record now becomes a listed workout only when your journal can confirm which workout it belongs to. records it can't match stay as they were, with your edits and hides, and the import summary counts them.
- `solstone call transcripts read` now names who spoke, the same way your agent's transcript reads do. a line your journal recognized as your voice, or that you marked as yours, shows your name with "(owner)". someone it recognized by voice, or that you named, shows by name. every other line keeps its speaker number.

### Fixed

- security fix: updated the journal's database library to fix a flaw that could expose memory when opening specially crafted database files.
- security fix: new Apple Health and Oura entries could inherit an earlier import's facet, making them readable to an agent limited to that facet. an import with a facet chosen now files its new entries under that facet. earlier entries filed elsewhere stay there unless you agree to move them, and the summary names any updated entries that kept their earlier facet. an import with no facet chosen can still add entries to a part of your journal that already carries a facet, and its summary says so.
- security fix: when your journal matched an earlier Strava record to a workout by time alone, it could file that workout under the record's facet, and what you wrote on the record could join the workout's listing in the workout's facet. either could then be read by an agent limited to the facet it landed in. it now does this only when it can confirm the record names that workout. if you ran 2.0.74, a workout filed that way stays where it is until you import that Strava download again and choose a facet for it, which moves the workout and its listing together. what you wrote that joined a listing stays on it, wherever it moves, until you change it.
- `solstone call journal facet delete` no longer refuses with "consent is required". it now moves the facet to the trash.
- the sources app now shows when screen and audio last came in from the solstone app on your computers, and audio, screen and location from your iphone or ipad. before, it left them out, so it could look as though they weren't coming in.
- the people and things a moment is about no longer include a name from earlier in your journal just because the moment holds a word that looks like part of it, such as "been" for someone called Ben, or "read" for Red Hat. thanks @dvanduzer for the report (#404).
- screen text in search results now shows punctuation and symbols as written, without extra backslashes or codes such as `&amp;`.
- photos from your android phone's camera now show in a segment's transcript and on its photos tab as soon as you open it. before, they showed only after you opened that segment's screen tab, so in a segment with no screen tab they never showed.
- on linux, setup no longer stops partway through downloading the speech-to-text model when the connection drops or pauses for a second or two. downloads now wait out a short pause, and after a dropped connection, setup tries again and picks up where it stopped. before, setup could end by asking you to run the install command again.
- on windows, restoring a journal from a backup now works while you set one up: choose restore from a backup, pick a backup by date, and your journal starts as that backup. a journal that's already set up can't be restored over, so the backup page no longer offers it. to go back to an older copy, start a new journal and choose restore during setup.
- restoring an older backup while you set up a new journal on a computer now keeps the backups made after it. before, the restored journal's own backups could push them out, the newest first.
- a stopped Apple Health import now says the disk that filled up is the one on the computer running your journal. the body page's empty state also makes clear that Apple Health and Oura imports need a journal running on a computer.
- a stopped Apple Health import's own page now says what its row in your import history says, in place of "import failed".
- the backup and health pages now say when another copy of your journal took over encrypted backup, in place of only "backup is off."
- some recordings transcribed by early versions of the journal read as never transcribed, so that day's daily briefing was never made. they now count as transcribed, and that day's daily briefing is made.
- if one of your journal's daily or weekly jobs fails, such as the weekly reflection, it now tries once more an hour later, or when your journal next starts if that is later, instead of waiting a whole day or week. if that try fails too, the job waits for its usual time.

## [2.0.74] - 2026-11-10

### Added

- you can bring an Evernote export into your journal from the import page. each note lands on the day it was last changed in Evernote, and a later export adds only what changed. scans, PDFs and images come in with the note. a part of a note that is encrypted in Evernote stays there, and the note says so.
- the journal dashboard now has a sources app. it shows when your devices last added something, and from which source when the device said.
- you can now bring an Apple Health export into your journal with `solstone journal importer <export> --confirm-body-save`. workouts, sleep and readings land on their own days and show in the body app, and workouts and sleep show in search too. it asks once which facet to file them under and remembers your answer. something it brings in for a time your journal already filed under another facet can join that facet, so agents limited to that facet can see it.
- an Apple Health import in your import history now says whether it was saved, partly saved, stopped or not brought in, and why. one that stopped part way, or whose missing parts a later import saved, no longer reads as failed.
- agents can now ask for one source's readings on a day: `list_transcripts` takes a `source` of Apple Health and marks the stretches where that agent can read nothing from it, and `get_transcript` pages through those readings.
- you can delete a whole import from its page. its own segments, any original file it kept and its row in your import history go to the trash together, and recovering it puts them all back. summaries and entities made from it elsewhere in your journal stay where they are. deleting an Evernote import leaves the text of each note behind, which your journal keeps to spot what changed in a later export, even after you erase the import. this covers every import except Strava, Apple Health, Oura and journal archives.
- on the import page and the transcripts page you can select several imports or segments and delete them with one confirmation. each one waits in the trash on its own.

### Changed

- the body app now shows what's in your journal: each source you hold, its days, and each day's readings, counts and logged entries. earlier Apple Health, Oura and Dexcom Clarity imports stay on disk and aren't read. the body app lists each one and says how to import it again, where there's still a way to.
- a damaged earlier Apple Health or Oura import no longer stops a restore from finishing.
- a file or export whose import you deleted now comes back when you import it again, in place of being called already imported. an audio folder file or Plaud recording comes back the same way at the next sync. an Evernote export is the exception: a note you deleted, alone or with its import, stays out when you import that notebook again, even if it changed.
- the dashboard now reconnects to your journal on its own after the connection drops, and stops showing it as connected soon after it goes quiet. a page that waits more than 10 seconds says it's still working, and one that never gets an answer offers to try again instead of waiting forever.
- your journal's dashboard opens faster, most of all on a slow connection, because it waits on fewer of its own files before showing your first page.
- on mac and linux, restoring a journal from a backup now happens while you set one up: choose restore from a backup, pick a backup by date, and your journal starts as that backup. a journal that's already set up can't be restored over, so the backup page no longer offers it. to go back to an older copy, start a new journal and choose restore during setup.
- on windows, restoring a journal from a backup doesn't work in this version. your backups themselves are safe, and a fix is coming.
- Strava workouts your journal read on an earlier version are now listed the same way as new ones, each one once, keeping your edits and hides. a workout that was listed in two facets now shows in one, where you hadn't hidden it, and an agent limited to the other facet no longer sees it. one listing that covered two workouts becomes two.
- choosing a facet when you import from Strava now moves every workout in that download there, including ones already listed. the import page and the terminal question say how many before anything moves, and if more would move by the time it runs, none do and its summary says so. with `--facet` on the command line, its summary says afterward how many moved. an import you didn't choose a facet for moves nothing already listed.
- once after this update, your journal thinks again about days that hold notes it once wrote about a Strava workout, now leaving those notes out. this morning's daily briefing can change until noon, and earlier ones don't.
- when a check on your journal's thinking runs out of time, the thinking and health pages now offer to check again.

### Fixed

- an agent connected to your journal now gets a plain reason when a call is refused, such as a single day sent alongside a date range, so it can correct the call and try again.
- a terminal segment from a computer with eight or more tmux sessions open is no longer turned away. one your computer is still trying to send goes in on its next try.
- recovering a segment from the trash now puts back the name you gave a place on the map, and a place you hid stays hidden while its segments wait in the trash.
- an Apple Health export that was cut off is now refused, and none of it is saved.

### Removed

- the body app's trends page and its highest, lowest and comparison lines are gone. the transcripts day panel's body line shows counts now.
- an Apple Health import no longer keeps a copy of your export or takes a date range. it reads the whole export each time, and importing it again changes nothing.

## [2.0.73] - 2026-11-09

### Added

- deleting a segment or a memory an agent saved now moves it to the trash, in settings › trash, in place of the 10 seconds you had to cancel. it leaves your journal at once and waits in the trash until the date beside it, 7 days later unless you choose from 1 to 30, and you can recover it as it was or erase it sooner. summaries made from it elsewhere in your journal stay where they are.
- settings › trash has a removal history. your journal now adds a line each time something leaves it, comes back from the trash or is erased: what it was, when, and where. the history never keeps what was in it, and nothing removed before this version is listed.

### Changed

- a segment you deleted now comes back if a device sends it again or an archive you merge in holds it. before, your journal refused it.
- your journal's thinking no longer reads your Strava workouts to describe them or your day. each new workout is now listed with your activities on its day, as Strava recorded it, under the facet you choose for the import. workouts already listed stay as they are.
- the next time you import from Strava, your journal offers a facet for your workouts: a facet you named body or health, if you have one, or a new body facet. before you answer it says what a no means: new workouts aren't listed with your activities, no people or things come from them, and agents limited to some facets won't see them, though search and the body app still show them. your answer is remembered, and you can choose another facet, or none, for any import.
- people and gear you named in your Strava workouts, such as a training partner or your bike, can now become people and things in your journal once they turn up in enough workouts. your journal reads only what you wrote: the name you gave a workout, its description and private note, and its gear. it reads them only for workouts filed under a facet you haven't muted. it uses the thinking you chose for your journal, as importing a document already does.
- once after this update, your journal thinks again about days that hold both a Strava workout and something else you did, now leaving the workout out. a daily briefing already written doesn't change.
- the activities page now says what became of a workout's or a night's record when part or all of it is gone or can't be read: removed by you, removed, part of it removed, can't be read right now, or no longer in your journal. "part of it removed" now shows when you delete a later part of a night or a workout too, not only its start.
- search now finds a title, description or details you wrote on a workout, a night's sleep or a mindfulness session listed with your activities. agents you've connected find them only when they can read it.
- importing a folder of notes is gone, and so is the hourly Obsidian sync. that covers Obsidian and Logseq vaults and plain folders of markdown. notes already in your journal stay and read as before. an Obsidian vault now comes into your journal when you turn it on in the solstone app on the computer where the vault lives.
- your journal no longer guesses your mood. it no longer labels each part of your day with a mood like "tense" or "celebratory". labels an older version added, to a summary or to a line of a transcript, no longer show when you or agents you've connected read it, though a search result can still show one. they stay in your journal, unchanged.
- pairing a device no longer offers a terminal. the solstone app on mac and linux now takes in your terminal once you turn it on, and all of it goes into your journal. a terminal you already paired keeps sending to your journal.

### Fixed

- a journal archive you import now keeps the time zone of its body data, so Strava workouts still show on the days they happened. if your journal already holds a different time zone for that source, the import says how many hours may show at the wrong time.
- on mac and linux, fixed an intermittent failure that could leave new recordings unprocessed after your journal started.
- importing a Strava download again now picks up a description, private note or gear you changed on Strava, and search finds the new words.
- someone or something you removed from a facet no longer comes back on its own. before, if the name kept turning up in your journal, it could add them back after a few days and replace the description you'd kept for them.
- on windows, running setup again soon after an update no longer fails with "access is denied".

## [2.0.72] - 2026-11-08

### Changed

- moving between pages of your journal's dashboard is faster, most of all on a slow connection, because your browser now keeps the dashboard's code and styles instead of downloading them again for every page. nothing from your journal itself is kept this way.

### Fixed

- a damaged line in a day's activities no longer stops that day from opening, and hiding or editing an activity on that day no longer deletes the damaged line.
- if your name was set but your journal hadn't added you to its people, the speakers page showed an error where your voice belongs until you saved your profile again. your journal now adds you when it starts.
- if you haven't added your name yet, the speakers page now asks you to add it in settings, with a link, instead of showing errors that a reload couldn't fix.
- home no longer says yesterday's write-up is coming, late or missing on a day when nothing you did went into your journal.
- the people and things a moment is about no longer include someone or something from earlier in your journal that the moment itself never names, such as a film you looked up weeks ago beside today's terminal work. the day's note about someone or something is also less likely to repeat what it did on an earlier day. thanks @dvanduzer for the report (#404).
- `solstone journal mcp token create --help`, `mcp permission set --help` and the other `solstone journal mcp` subcommands now show their own usage and options, instead of the `solstone journal mcp` usage. thanks @dvanduzer for the report (#413).
- `solstone call journal facet create --help`, `rename` and `delete` now say what `--consent` does: it notes in the facet's log that you approved the change, and on delete it's accepted but changes nothing, since `--yes` is what confirms a delete (#413).

## [2.0.71] - 2026-11-07

### Added

- on windows, you can close local access in your journal's settings, so other accounts on your computer get a page that shows nothing from it. your browser keeps working.
- on windows, one journal runs on a computer at a time, and the journal app says so when another account's journal is running, instead of showing that journal as yours.
- on windows, a journal folder other accounts can read is made private to your windows account and this computer's administrators when your journal starts. a folder that's already private is left alone.
- `solstone journal open` now works on windows too, and `--print-url` prints a one-time link.

### Changed

- a new journal now starts with local access closed, on mac, linux and windows, so other accounts on your computer get a page that shows nothing from it. a journal you already have stays as it is, and you can change this either way in your journal's settings.
- on mac and linux, a closed journal opens in your browser with a one-time link, from the journal app on a mac or with `solstone journal open` on linux, and a script or program that uses `localhost:5015` gets refused until it's updated or you open local access.
- on windows, a closed journal opens directly for your windows account, with no link, and programs running under your windows account keep working. one running as a service or inside WSL gets refused until you open local access.
- if you close local access on a journal you already have, devices already paired and agents already connected keep their access, so look over your devices and your agents in case another account added one.
- the empty "your · journal" mark, on the network page and in the journal app on windows, is now easy to see on any background.

### Fixed

- when an agent reads your week with `get_week`, it now gets up to seven of your week's activities by name, instead of one for each activity type, so a week of meetings no longer reads as one meeting. it also gets how many activities the week holds in all.
- searching your journal from a connected agent is much faster on a large journal, and it finds the same things.
- when your journal can't reach your thinking provider, it now tries again every few minutes instead of nonstop, and leaves far fewer log files behind. once the provider is back, your journal starts catching up by itself soon after, and a daily briefing that failed during the outage no longer waits up to a day to try again.
- if you use your own key with a cloud provider and its answer for a step on a recording is cut off on its way back, your journal now stops asking for that step after several tries over a couple of hours and lists it in health, so the same step doesn't keep costing you. you can try it again from health.
- fixed cases where long transcripts lost a speaker from an activity's people list or gave a voice someone else's name.
- the date picker on the transcripts page no longer makes you wait each time on a journal with many older days.
- on windows, turning on encrypted backup could show an error and not open the services portal, even though setup had started. the services portal now opens.
- on windows, `solstone journal service start` or `restart`, or setup, could say your journal was ready, then report a failure, even though your journal was running. the command now finishes its own cleanup before it ends.
- on mac and linux, if your journal was stopped just as it was starting a task, for example by a restart or a shutdown, it could refuse to start again every time after that, saying "this start could not continue." your journal now sets aside what that stop left behind and starts, and your memories are untouched.

## [2.0.70] - 2026-11-06

### Fixed

- on a mac, the solstone app works with this journal release. it didn't with 2.0.69, which is why the journal app skipped that version.

## [2.0.69] - 2026-11-06

### Added

- when you pair the solstone app on this computer from your journal, the dialog now says an unpaired app can find your journal by itself, so you don't need the link.

### Changed

- the recovery key step in backup now has "save recovery key", which saves the key as a file, or opens your browser's share options where it has them. it replaces "save to my password manager", which only copied the key. if copying or saving the key fails, the page now says so.
- your journal's notification history now lasts only while its browser tab is open, and history an earlier version saved in your browser is removed.

### Fixed

- when you correct an activity, your journal now reads your correction last when it writes the story. when you remove a correction that said an activity was a recording, the description no longer carries it into the next story.
- home now says your recent activity couldn't be summarized when everything recent has been deleted, hidden or left empty.
- on windows, the journal no longer gains an open system handle every time it checks your journal folder. before, its open handles kept growing the longer it ran.
- deleting a segment on a large journal is much faster and no longer stops partway when your journal starts a new day. if your journal is busy with another job, the transcripts page says so and your journal keeps the segment so you can try again. a slow delete shows its result when it finishes.
- on a large journal, search health no longer stays on "search is catching up with your journal" for a very long time.
- opening a screen frame from a recording now selects that frame instead of the first one.
- on a mac, when `solstone journal open` finds your journal isn't running, it now says to open the journal app.
- on a mac or linux computer, when `solstone journal open` can't open a browser, it now says how to reach the link from another computer over SSH.
- when redoing a day from scratch runs past its time limit, your journal now moves straight on to an ordinary reprocess of that day, and the parts it hadn't reached keep their earlier results. before, it started the whole day over once more, which stopped at the same point again.
- with your own endpoint or confidential processing, each new run on the thinking page now names the model that did the work, not the default local model.
- new journals create your identity from the name you enter during setup.
- the date picker on the transcripts page says when your journal is still counting days, and fills in on its own.
- on a mac without apple's developer tools, your journal no longer asks you to install them when it starts turning speech into text.

## [2.0.68] - 2026-11-05

### Added

- on linux, `solstone journal open` opens your journal in your browser with a one-time link, and `solstone journal setup` and `solstone journal up` now point you to it instead of printing your journal's web address. on a mac or linux computer, a new local access setting decides whether other accounts on the computer, and programs there that use your journal's web address, can open your journal without a link. programs running under your own account can still reach your journal through a connection only your account can use. local access stays open, as it always has been, until you close it in settings.

### Changed

- recordings you play from your journal's dashboard start sooner, because they now stream instead of loading whole first. skipping ahead starts sooner too. your journal now tells your browser not to save a copy of a recording. a copy your browser saved before this update stays until your browser clears it.
- ultrawide screens you share are now described from a larger image. with the local model, text on a 3440×1440 screen is misread about half as often. when the model runs on your own computer, each of these screens takes longer to describe, longest on a smaller graphics card. with your own model, some providers' newest models count more of each image toward your usage. other screen shapes are described as before.
- when the transcripts calendar, speakers, health or search takes a while, reloading the page or asking again no longer piles more of the same work onto your journal. requests that arrive together share one fresh answer, and no answer is older than your request.

### Fixed

- search results no longer show the formatting marks that start a line in your journal's notes, such as `##` before a heading or `-` before a list item, in the text under each result.
- importing a journal archive no longer sets aside someone from the archive to ask you about because their name is close to another name in the same archive, such as Javier and Javier Garcia. names are checked only against the people and things already in your journal.
- when importing a journal archive matches someone in it to a person or thing already in your journal, the facets the archive had them in now list them. before, those facets could leave them out, or list someone else in their place.
- when you reprocess a day, or redo it from scratch, and part of it can't finish on its own, such as an entity review that conflicts with a change already in your journal, your journal no longer runs that day again as soon as each try ends. it now waits between tries, as it does for any other day.
- `solstone status` and other `solstone` commands that take no input no longer wait forever when you run them over ssh without a terminal, or from a script that leaves their input open. commands that read input you pipe in, such as `solstone call activities create`, still read it.
- operational logs from reprocessing or importing an older day now stay for your log retention period, counted from when that work ran. before, the next cleanup removed them because the day itself was older than the period.
- when you redo a day from scratch and one part of it fails, such as one activity taking too long to process, the rest of the day now finishes and your journal tries that part again on its own. before, the day's briefing and its other daily results were skipped, and the day stayed on hold until you asked again. if redoing a day from scratch is interrupted partway, for example when your journal closes or updates, your journal now starts that day over on its own instead of waiting for you.
- `solstone` commands sent through `solstone link serve` now reach your journal. before, they were refused.
- days whose recordings sit directly in the day's folder no longer stall when your journal revisits them, so the day's summaries now finish.
- older days with a screen description written by an earlier version of the journal no longer stall when your journal revisits them. that description stays in your journal as it was, and the day's summaries now finish.
- two names that look or sound alike, such as Muñoz and Munoz, no longer share one entry in detected entities, where one's description replaced the other's. entries already in your journal stay as they are, and your transcripts were never affected.
- on windows, the journal app's pairing view now keeps your journal's mark on screen after a device uses the link, says to check the mark on that device, and offers to unpair it.
- on a mac, a journal on an exFAT or FAT drive now says plainly that it can't run there and to use a mac-formatted drive. before, it failed without saying why.
- a full search rebuild your journal runs on its own, such as after a restore, no longer keeps what you save out of search until it's done. it works in short turns, newest days first, and new saves go ahead of it.
- if the search index itself is damaged, search now rebuilds it from your journal on its own, newest days first, after checking the damage is real. what you save waits to reach search while it checks, then keeps reaching it during the rebuild. the health page says when it's checking.
- `solstone journal indexer --reset --rescan-full` now works on a damaged search index. it used to fail on the damage it was meant to clear.
- importing a large journal archive no longer runs out of open files partway through and leaves part of the archive in your journal.
- importing a journal archive with many people and things in it no longer slows to a crawl while it notes the names it couldn't match for sure.
- thinking now shows the model your own endpoint serves, not the local model, and the local model's name no longer repeats `local/`.
- one frame that takes the model more than two minutes no longer stops a whole screen video from being described. that frame is tried again, the rest of the video is described either way, and with your own model a frame now gets the extra time your thinking setting allows.
- importing a journal archive now adds the people and things whose names don't closely match anyone or anything already in your journal. before, it set most of them aside to ask you about, each with a long list of unrelated possible matches.

## [2.0.67] - 2026-11-04

### Added

- on macos and linux, health now shows which programs reach your journal through the older local connection.
- the agents app now shows what each agent has saved, newest first, and you can delete any of it there. a search result for a memory opens it there too.
- each agent now shows a short id beside its name, so two agents with the same name are easy to tell apart.
- you can pause any agent from its page and resume it later. it keeps its memories and what it may see.
- if you set an agent up again, you can connect it again from its page, or from the earlier agents list, and it keeps its memories.
- activity now names each agent by its name and short id.

### Changed

- an agent you paired with your journal now stays connected while it's in use. after 30 days unused it pauses instead of disconnecting, and you resume it from its page in the agents app, which also shows whether it tried to reach your journal while paused.
- `solstone link join` now asks whether the mark it shows is your journal's before it saves anything. at a terminal you answer yes or no. in a script, give your journal's mark, its two words, with `--mark`. with neither, it stops and says what to do, and your pairing link isn't used up.
- a show, podcast or audiobook you import as an audio file is now a media activity instead of video, and a show, podcast or other recording playing near you, with nothing on your screen showing it, can now be a media activity too. imported recordings are now much less often summarized as something you watched, and a show playing nearby is a little less often mistaken for a conversation. activities already in your journal keep their type unless your journal processes those recordings again.

### Fixed

- this is a security fix. someone who got you to use a pairing link they had swapped could link this computer to something that isn't your journal, while `solstone link join` printed your own journal's mark. what this computer then sent through `solstone link serve` would have gone to them instead of your journal. `solstone link join` now refuses a link when what answers claims to be a different journal from the one the link points to, before it asks you anything or saves anything. a swapped link whose journal doesn't pretend to be yours reaches the mark question showing its own mark, so if it doesn't match your journal's, answer no. once you've installed this update, if you linked a computer before it, restart `solstone link serve` and compare the mark it names with the one in your journal's network app. if they don't match, that computer isn't linked to your journal, and what it sends keeps going to whatever it's linked to until you link it again: stop `solstone link serve`, delete that pairing's folder under `~/.config/solstone-observer/spl/`, run `solstone link join` with a fresh pairing link, then start `solstone link serve` again. if `solstone link serve` says it's waiting for you to confirm your journal's mark, run `solstone link confirm`. if `confirm` says it couldn't verify, type cancel, then run `solstone link join` with a fresh pairing link.
- search now finds a number with or without commas or periods, so `1200` also finds `1,200` and `1.200`, and `1,200` also finds `1200`.
- a name that only appeared in a window's title, like a shop in your browser named after a person, is now listed as on screen, not as heard or as someone mentioned. before, a window's title counted as heard whenever there was speech at the time. activities already in your journal keep their people as they are. thanks @dvanduzer for the report.
- on linux, journals on FAT or exFAT drives, common on USB sticks and external drives, can now start and save entries after you accept the storage warning. agents can't connect to these journals on the same computer, on your network or through your own domain, and may not be able to connect through solstone.me.
- a story no longer swaps words from a recording for a possible name when those words are already solstone or sol pbc, or the name of someone or something else in your facets. your transcript and search are unchanged.
- from this update on, an activity's list of people and things keeps every name from each part of it, not only the last few minutes. stories, your agents and the daily briefing read that list.
- from this update on, an agent that can no longer reach your journal, because you changed or removed your journal's address on your own domain or revoked it from the command line, drops out of the agents app instead of showing as connected. one left from before this update stays listed until you disconnect it.
- `solstone journal importer --facet` now files an audio or text file under the facet you name, so a connection limited to that facet can read its transcript and activities if you've let it see those. a muted or missing facet, or an import `--facet` does not apply to, is refused before anything is imported.
- five minutes of browsing too long for the local model to read whole now reaches it with every page you had in front of you, by name, and each page's opening, its newest text and the start of some of its sections. before, only the last part was read, so the summary missed more of the earlier pages and their titles. a model with room for all of it still reads it whole.
- a page that is one long list of names, like a live changes feed, no longer leaves five minutes of your day without a summary. to make that possible, the summary of any five minutes, or of a document you import, now lists at most 40 names and 12 topics.
- a PDF too long for the local model to read whole is now read from its first and last pages, where its parties, dates and signatures usually are, plus the opening lines of some pages in between. before, only its last pages were read, so its summary could miss its title and who it named. a model with room for the whole PDF still reads every page.
- the card after you pair a device now shows your journal's mark. it no longer shows a fingerprint or says the pairing is finished before you've answered on that device.
- on windows, the journal app shows your journal's mark as unavailable when it can't read it, instead of saying your journal isn't set up.
- on windows, the journal app now draws your journal's mark whole. before, some marks were missing parts of their icons.
- notifications no longer stop reaching a phone that hasn't connected to your journal for 30 days.
- when everything indexed so far is dated after today, a search by you or your agents now finds no matches, rather than saying there's nothing indexed yet.

## [2.0.66] - 2026-11-03

### Added

- the health page now says when search's daily check has run but not finished for more than two days, so you know some changes may be missing from search. a journal that was simply off or asleep doesn't count. `solstone journal indexer status` also shows how long the oldest queued update has waited.
- your journal now tells you when a newly paired device or a newly connected agent can reach it: one notification to the phones where you turned notifications on, and a card on any journal page you have open that opens the page where you can unpair or disconnect it. an agent is announced the first time it connects, not each time it reconnects or is paired again.
- your journal now lets you know, the same way, when the disk it's on is running low on space, early enough to free some up, and again once there's space. the notice opens storage settings.
- when backup keeps failing with your current backup settings, several attempts in a row over at least two days, your journal now tells you why, the same way. the notice opens the backup page. it tells you once more when an attempt works again, and pausing backup ends it quietly.
- when your journal keeps turning away uploads from one of your devices because the solstone app or solstone for tmux on it is too old, or newer than your journal, it now tells you what to update, the same way. the notice opens your devices on the health page. it tells you once more when uploads from that device are accepted again.
- browser pages in your journal now show their context: whether the tab was in front and its window focused, whether audio or video was playing, whether the solstone app was paused, how long the tab had been open, the page's language and which browser it was. agents reading your journal see the same line. pages from solstone extension versions before 0.5.0 look as before.

### Changed

- on linux, your journal now checks for updates once a day on its own, instead of once a minute for every open journal page. the update status it shows can be up to a day behind; `solstone update --check` checks at that moment and changes nothing.
- with version 0.5.0 or later of the solstone extension, your journal now describes time in your browser by the pages you had in front of you. a video playing in a background tab, or a page left open behind another app, is mentioned as open rather than as something you watched or read, and what a page or video shows is now less often written as something you did.
- each stretch's screen description now does the same: it covers the browser pages you had in front of you and lists the others as open, so what a video in a background tab says or shows is less often written in your activity stories as something you did or planned.
- search, agents reading your journal and connections now return nothing dated after today. a calendar event you add for a later day is found on the day it came into your journal, as before, and by its own day once that day arrives. connections no longer show upcoming dates, and an activity can't be created for a day that hasn't started. a day counts as started once it has begun anywhere in the world, so no time zone hides something that already happened.

### Fixed

- security fix: on macos and linux, other accounts on this computer can no longer open your journal's folder or read what's in it, when your journal is on a drive that keeps folders private.
- on linux, when your computer's clock jumps, as on a virtual machine whose clock is set right when it wakes from sleep, your journal no longer stops responding until you restart it.
- your journal no longer shows a card each time a file can't be processed. a file it has stopped retrying is still listed under set-aside work on the health page, with a try again button.
- `solstone call transcripts scan` now lists audio that runs until midnight. a day with audio up to midnight could list no transcripts, or only the stretches before its last one, even though `solstone call transcripts read` still showed every line.
- when your journal had only you down as a speaker, like a talk you sat in on, it no longer puts your name on other voices' lines. from now on, your name goes on a line only when your journal recognizes your voice, or when you labeled the line yourself.
- your journal no longer sends a blank notification when screen descriptions can't run. for a refused or missing key, a ChatGPT sign-in or account, or confidential processing that's no longer active for your journal, it now says what to fix, and the card in your journal opens the thinking page. other holdups send nothing, and the work is retried on its own.
- search now catches up with your journal faster, most on journals with years in them.
- when you give someone in your journal a new name, alias or email, or someone new shows up in your journal, the days that already mentioned them now show the connection, newest days first. this used to wait for a weekly pass that a long journal could run out of time to finish, so on years of history those connections often never appeared.
- `solstone journal indexer status` now shows the same queued updates, waiting removals and last search check as the health page. before, it could say search was up to date while updates were waiting.
- search now works through a long backlog newest days first, so today's changes no longer wait for the rest of it. a full rescan now starts with your newest days.
- search no longer gives up after three failed tries at work that covers your whole journal, like sorting entries into your facets. it keeps trying every hour, and the health page shows it as failing until it works.
- opening a search result after its file was indexed again now shows what's indexed there today, with a note that it may not match the result, instead of saying it's no longer indexed. agents reading your journal get the same note.
- the entities page and the more page are easier to read at night: their text now sits on a panel, not directly on the night sky.
- home now sits centered beside the side rail instead of off to the left.
- in search and for agents reading your journal, a name that only appeared on a browser page, like the person a shop is named after, is now listed as on screen, not as someone mentioned. activities already in your journal keep their people as they are. thanks @dvanduzer for the report.
- plans that older versions of your journal inferred no longer turn up in search, for agents reading your journal or in `solstone call journal search`, including plans dated years ahead. they stay in your journal's folder, and search drops them the next time it checks your journal.
- your pulse no longer suggests getting ready for upcoming calendar events. it isn't given your calendar.

## [2.0.65] - 2026-11-02

### Added

- you can now tell your journal an activity isn't right. "that's not right" on an activity, and "this isn't right" on your week, let you say who said its lines, tell it what actually happened in your own words, or say it was a recording or video playing. your journal then writes that activity's story and people again, and that day's daily briefing and that day's memory on your week follow. each correction shows on the activity, and you can remove it.
- on a transcript, you can now say who said a line: you, a person in your journal, or someone you don't know. the answer is for that line, not its voice, and the activities it's part of are written again. teaching your journal a voice stays on the speakers page.

### Changed

- after you save or remove your voice, or name a voice everywhere, activities from today and the last 7 days get their people and story rewritten to match. older ones stay as written.
- when you import a recording you're in, its summary now tells what you said as yours. it needs your saved voice. a recording with only one voice counts as yours only when most of it sounds like you, so someone who only sounds a bit like you is still told as "a speaker".

### Fixed

- security fix: with confidential processing on, your journal now sends only to machines that booted the service's current published build. the previous build didn't check how its disk was laid out. whoever controlled the disk one of its machines booted from, or could redirect your journal's connection to their own copy of it, could have added a disk area for the machine to spill its memory into. parts of what your journal sent could then have been written to disk unencrypted. if your journal reaches a machine that booted the previous build, it refuses that machine and tries another. if you use confidential processing, install this update.
- after an update, while your journal named the speakers in older audio, it could skip noting the people and things that came up in other recordings it was working on at the same time. it now pauses between older recordings so that noting gets its turn.
- one damaged speaker file in a single recording no longer stops your journal from naming the speakers in other audio still waiting for them. that recording is left as it is.
- fixed a confidential processing connection failure on devices that take longer to verify the service.
- in older transcripts, lines your journal had already named on the transcript page went unnamed in your activity stories and people. they're now named there too when one of those activities is written again, such as after you correct or edit it.

## [2.0.64] - 2026-11-01

### Added

- with your own storage, you can now change where your backup lives, or its credentials, without turning backup off. new credentials are saved once they open your backup. switching to a different repository asks first, and says your existing backup stays where it is, untouched. a Backblaze B2 bucket that doesn't exist is now refused instead of created, so a mistyped bucket name is caught before the first backup.
- you can now pause backup and resume it, on the backup page or with `solstone journal backup pause` and `solstone journal backup resume`. while it's paused, no backups, spot-checks, cleanup or media offload run, and the backup page, health and `solstone journal doctor` say it's paused.

### Changed

- the description of a calendar on your screen less often guesses whether you accepted or declined an event, and can now leave the response out when the calendar shows none.
- the description of a code editor on your screen less often invents a conversation with an AI assistant.
- when a stretch has few screens worth describing, a video or a call on screen only briefly is no longer skipped in the screen description.
- an activity's one line, on home and in activities, now comes from the opening of its story, which is written from the whole activity rather than its last few minutes. an activity without a story keeps its line. a podcast or show that played through an activity is named in that line more often. a title or description you wrote or edited stays as you left it.
- when you edit an activity's description or details, your journal now writes that activity's story and people again from what you wrote, and that day's daily briefing and that day's memory on your week follow. what you write in details is now read as your own account of what happened: where a transcript or what was on screen disagrees, your journal goes by what you wrote.

### Fixed

- some PDF imports could finish while their progress page still showed them as pending. the page now shows the result of that import.
- in conversations your journal didn't take for a meeting, such as chatting or dictating, lines in your own voice, or from voices already saved in your journal, weren't named. they now are, and your journal catches up on audio you already have.
- on mac and linux, when a call reached your journal only as your computer's own sound, with no microphone, what the other people said could be told as things you said. in those recordings, lines no voice was matched to are now treated as someone else's, so your stories of those calls less often give their words to you.
- a stretch when nobody touched your computer could still be described as you browsing whatever was on screen. on windows and linux, when your computer was idle or locked for nearly the whole stretch and little or nothing was said or changed on screen, your journal now treats it as idle and leaves it out of your activities.
- on arm64 windows computers, the local model check no longer rejects the computer just for its processor type. setup now checks the GPU and memory requirements, as it does on x64 windows. arm64 GPU use remains untested.
- your journal no longer treats the details of how audio was turned into text, such as the speech model's name or your watch's battery level, as part of what was said. those details stop turning up among the people and things a moment is about, and audio from your phone or watch is less often taken for a meeting.
- merge suggestions are now set aside when either name is missing from your saved entities.
- setting up backup to Backblaze B2 with a key limited to one bucket now says when the repository names a different bucket, for example when the key's name is typed where the bucket's belongs. it also now says when B2 rejects the credentials themselves. both used to read as "the destination couldn't be reached."
- for audio from the solstone app on your mac, an agent reading your journal now sees one number for each unnamed voice through a continuous recording, instead of a new number every few minutes.
- an agent following a link in its search or activity results to a recording's transcript could be told the transcript wasn't found, when your journal hadn't yet worked out who was speaking in that recording. those links now open.

## [2.0.63] - 2026-10-31

### Added

- an activity now says where your phone or watch was while it ran, in the words your map uses: "your watch was near Golden, Colorado then". the line opens that place on your map when it's a place in your journal, otherwise that day on the map. agents that can read your whole journal's transcripts see the same, in words and never coordinates.

### Changed

- summaries of recordings you import now credit what was said to whoever said it, by name when the recording gives one and as "a speaker" otherwise. a summary now rarely says you discussed, planned or asked for what someone else said in one.
- each stretch's screen description now rarely calls you "the user": it addresses you as "you" and calls the AI agent working for you "your agent".
- a show, film or podcast playing near you is now less often mistaken for a conversation, so fewer of them get a story as if the people in it were with you.
- people mentioned by their full name in an activity now link to the person your journal remembers, including by another name you've saved for them.
- a misheard or misspelled form of your full name is now recognized as you, so it no longer appears among an activity's people or gets saved as a new person.
- your journal can now suggest merging two names that look like one thing written two ways, and only when each is saved or about to be. it no longer suggests merging a product with its company, a part with its project or a first name with a full name, which are often different things, and it doesn't ask again about a pair you've already accepted or dismissed.
- the people on a calendar invite now help your journal put names to voices during that meeting, for people it remembers.
- when your journal has a possible name spelled differently from the words it labels, the stories it writes about your work and conversations now use that name. your transcript still shows what was heard, with the possible name beside it.
- your transcript, and the transcripts your agents read, no longer show a possible name that only repeats the words beside it, such as "ChatGPT (possible name: ChatGPT)". search still finds the mention under that name.

### Fixed

- backup settings for your own storage now refuse a repository that doesn't start with `s3:` or `b2:` to match the kind of storage you chose. without that prefix, backups went to a folder on your computer instead of your bucket. on a mac that folder sat inside your journal, so every backup copied it into itself and it kept growing until it could fill your disk. a backup already set up that way now stops with a message saying so. restoring from it, or turning it off and deleting it, still works.
- links in dashboard sentences are now always underlined, not only when you point at them, in an orange that reads on the page, and the time beside each piece of evidence is now dark enough to read. help and errors no longer call a solstone app or a linked device an observer.
- on a mac, the local model sometimes kept adding names and topics to a list until it reached its limit. those runs took minutes, failed and were tried again later. this now happens far less often.
- fixed a case where your journal didn't check confidential processing again after you allowed it in your browser.
- in imports, checking a folder's status now clears an earlier read error when the check succeeds. an unconfirmed sync or folder change stays visible.

## [2.0.62] - 2026-10-30

on windows computers with arm processors, 2.0.62 is the first update since 2.0.59, so it also brings everything listed under 2.0.61 and 2.0.60.

### Changed

- activities your journal sorts as social, such as a conversation where no one is named or time on social media, now get a story, as meetings, calls, email and messages do.
- stories of your conversations more often credit what was said to the person who said it. each story of a spoken conversation is now written from a count of how many lines were yours.
- with a smaller thinking model, stories of long conversations and of email your agent handled cover the whole activity instead of only its most recent part. a story now gets the same input whichever model writes it. before, other models read all of it.
- for long activities, the list of people for new activities now draws on a sample from across the whole activity, whichever model your journal thinks with. before, with the local model it drew only on the most recent part, and with other models on all of it.
- on a mac, your journal no longer starts new thinking while your mac is asleep, including the short spells when it wakes itself with the screen off. your journal picks up again when you wake your mac. if you choose a processing window on a mac, your journal now tells you how to keep your mac awake through it.
- an agent reading your journal now sees one number for each unnamed voice through a continuous recording, instead of a new number every few minutes. the number starts over after a pause or on another device.
- an unnamed voice such as "Speaker 3" is now listed with a new meeting's people only when it spoke at least two lines there. before, a voice that spoke once, or a number no line in the meeting carried, could show up as someone the meeting mentioned.
- a day's daily outputs no longer wait on a few stretches whose thinking was set aside, as long as those stretches are no more than a twentieth of the day's recorded time. when that thinking later finishes, the day's outputs are made again, apart from a daily briefing once noon the next day has passed.
- what your journal writes about each screen frame stays closer to what is on your screen. it now rarely includes the journal's own placeholder titles, instruction headings or sample values, and a blank or nearly empty screen frame gets a paragraph about it far less often.
- each stretch's screen description now sticks closer to what your journal holds: it invents fewer details, and in your terminal it more often credits an agent's work to the agent rather than to you.
- the list of people for new activities is more accurate, and it rarely lists the tools, projects and companies an activity names as people. people you talked with in a conversation that wasn't a meeting, when their voice matches someone your journal remembers, are now listed among the activity's people instead of as mentioned.
- in each new stretch, your journal less often lists AI agents, numbered voices such as "Speaker 2", names that never came up, or you yourself as people, and more often gets right whether each person spoke or was only mentioned.
- on linux computers where local thinking runs without an nvidia graphics card, your journal downloads an updated runtime for it after this update: about 35 MB, or about 29 MB on arm computers. local thinking waits until the download finishes.

### Fixed

- security fix for the private network: your journal now proves it holds its own private key each time it renews its place on the relay, and once it has, the relay refuses anyone who only knows your journal's public key. before, someone holding that public key, such as a device you had removed, could take your journal's place, keep your devices from reaching it and see when they tried to reach it, but never anything in your journal. your journal also no longer puts its relay credential in the web address it connects to.
- when the local model takes too long to answer, your journal no longer says it couldn't connect to the provider. a few error messages, including the one for an answer the model didn't finish, no longer show test wording.
- your journal no longer treats a placeholder such as "Speaker 2" as a person it can recognize by voice. lines it had matched to one now show an unnamed speaker.
- when nothing in a stretch names anyone your journal knows, it now names a voice only when it sounds clearly more like one person you know than like anyone else, and it no longer learns that person's voice from such a guess. an unfamiliar voice, a show playing nearby or your own quieter speech now gets the name of someone you know less often, and such a guess can no longer teach your journal the wrong voice for them.
- when a stretch names the person you were talking with, your journal now puts that name only on the lines that sound like them, not on every line it couldn't tell was you. a voice that sounds more like someone else you know, or like no one your journal knows, stays unnamed. if your journal doesn't know their voice yet, the name goes only to the main other voice in that stretch, where your journal can tell the voices apart.
- your journal now matches voices to the people you know using only lines it has reason to believe are theirs: lines from stretches that named them, and lines you labeled yourself. voice it saved from guesses stays saved, but no longer decides whom a voice sounds like, so a show playing nearby or your own quieter speech pulls other people's names onto those lines less often. someone your journal has only guessed at goes unrecognized until a stretch names them or you label them.
- stretches set aside because their thinking kept coming back unfinished get one more try with this version, so the daily outputs waiting on them can be made.
- if your journal's pages stopped loading and paired devices couldn't reach it until you restarted the journal, this resolves it.
- on a mac, home could say the local model didn't finish downloading after it had. home now agrees with the thinking page.
- approving the removal of media your backup already holds could say the removal didn't finish, even though the files had been removed and were safe in your backup. it was more likely on windows. it now finishes.

## [2.0.61] - 2026-10-29

2.0.61 isn't available yet on windows computers with arm processors. on those, your journal stays on 2.0.59 and gets these changes, and everything listed under 2.0.60, in a later version.

on windows, 2.0.61 is the first update since 2.0.59, so it also brings everything listed under 2.0.60.

### Changed

- when everything that went into your journal for a stretch came from your terminal, that stretch's description and its screen description are now written from what you typed at the prompt (with an up-to-date solstone for tmux) and the new lines on screen, with repeats read once, sized to fit even the local model. before, much of a long terminal stretch went unread, and its screen description came in several pieces joined together.
- the `journal` command is gone on every platform; use `solstone journal` instead.
- on linux computers where local thinking runs on an nvidia graphics card, your journal downloads an updated runtime for it after this update: about 600 MB, or about 700 MB on arm computers. local thinking waits until the download finishes.

### Fixed

- security fix: through the command-line tools, an agent reading your journal could still get live image and link markup from a full search result, a single activity, a profile, a transcript's sentences, the entity overview or the names or records a command shows back. a connected agent got it from most of what it reads, such as activities, the week, entities and fetched entries. if someone got that markup into your journal, an app that showed the agent's reply could load an image from their server, telling them when it was read and passing along anything placed in the image's address. these results now keep the markup as text. this changes only what agents are given. (#401)
- re-running setup now keeps the port your journal already uses instead of moving it back to the default.
- activity summaries no longer include "debugged the retry handling in the ingest worker", a sample sentence from the journal's own instructions. summaries also credit you with an assistant's or agent's work less often, and a conversation where no one is named is marked as a meeting far less often.
- on linux computers with one graphics card of 8 GB or less, speech-to-text now uses the processor by default when local thinking is selected. before, both used the graphics card, which doesn't have room for both.
- the local thinking model now unloads when you switch thinking away from the local model, freeing memory for other work.

## [2.0.60] - 2026-10-28

2.0.60 isn't available on windows. on windows, your journal stays on 2.0.59 and gets these changes in a later version.

### Changed

- the local model can now read about twice as much in a single request on every mac and windows computer, and on linux computers with smaller graphics cards (larger ones already could).

### Fixed

- security fix: image markup in your journal could load outside images when an agent read it through the command-line tools. search, transcript, activity list and entity list results now keep image and link markup as text. thanks @dvanduzer for the report (#401).
- security fix on linux: your journal now checks for updates using only release information signed by sol pbc. before, every update check downloaded the installer and ran it without checking it first, even when you hadn't asked to update, so a tampered download could have run on your computer. the check now runs nothing it downloads.
- restoring a whole journal from backup now waits for active journal work to finish.
- on computers that can run two local thinking requests at once, your journal now uses both. before, it could do one at a time even when the model was ready for two.
- on mac, when a local thinking request is too large for the model, your journal now reports that limit instead of a generic server error.
- in a segment's screen tab, pictures of an android phone's screen now show the moment each one was taken. before, most of them showed the recording's last moment.
- the backup page now updates after a backup finishes, so you no longer have to leave and reopen it to see the result.
- after you answer a calendar invitation on your iphone, your journal still marks you on it, and still knows when you declined, as long as another copy of that event in your journal lists you under the same name with one of your email addresses, from any device. events already in your journal are updated once after this update. thanks @dvanduzer for the report.
- an activity no longer ends holding a stretch from another part of your life. before, the stretch right after an activity could be added to it even when your journal filed that stretch elsewhere, and the activity's story mixed the two. for example, a phone recording of an airport announcement pulled in the video call you recorded right after it.
- when a video call is on your screen with no sound, the people on the call now show as "appeared on screen". before, they could show as "heard them speak in this meeting".
- screen text now leaves out single characters and words read with low confidence. on a phone these were often status-bar icons read as letters or symbols.
- when a voice in a transcript sounds only a little like someone you know, and about as much like someone else, the sentence is now left without a name. before, a stranger's voice, or an airport announcement on your phone, could show up as someone you know.
- when you record your phone's screen during a video call, the phone's own "screen sharing" panel rarely reads as you sharing your screen to the call, and an app open under the small call window rarely reads as something you shared. the call's app is also named wrongly far less often.
- transcription now keeps more quiet or distant speech, such as people across the table from your watch. to do this, your journal sends a little more of each recording to the speech model. transcripts you already have stay as they are.
- your daily briefing is now less likely to say you did something your agent did. when an activity's story starts with what you did, the briefing now leads with that sentence instead of the activity's title.

### Removed

- the sparkle button ("generate with AI") in an entity's description editor is gone. it has not worked since 2.0. you can still type a description and save it.

## [2.0.59] - 2026-10-26

### Changed

- the list of journal apps is now a page called more. it lists every view with what it shows and where its contents come from, and, for some, where it stands: how far back it goes, how many suggestions wait for you, how many agents are connected, or what still needs setting up. pin a view to the side rail, or unpin it, and your journal keeps that choice wherever you open it. curation is now called suggestions, matching its page.
- work stories use the original material when it fits. when your journal thinks on your computer, with a model at your own URL, or with confidential processing, and the original is too long, they use saved screen descriptions and topics to leave more room for the activity. spoken words and other context stay alongside them.
- work stories can quote up to five messages shown on screen. the quotes are labelled unverified, with the time they entered your journal kept separate from the message date.
- on mac, local thinking now starts directly in the runtime included with your journal. leftovers from the 2.0.58 switch can no longer stop it. if that runtime's model is still downloading, local thinking waits for it. files from the older runtime stay on your mac.

### Fixed

- the weekly reflection that runs early sunday morning covers the week that just ended again. in 2.0.58 it wrote over the reflection for the week before instead, and the week that just ended got none.
- when your journal thinks with Claude, a stretch where everything came from your terminal is described again. in 2.0.58, when an AI assistant's input box or menu was on screen, your journal asked Claude for it in a form Claude doesn't accept, and the stretch was left without a description.
- the side rail names its pages again: on a wide window each icon has its name beside it, and on a narrower one the name sits under it.
- on a new journal, home no longer adds a "your first week" card a moment after it opens.
- on windows, first-time setup no longer stops partway on a computer with a slower disk. setup checks the files that came with your journal, including a large speech model, and it now waits as long as that check keeps moving, up to 10 minutes, instead of stopping after a minute. if setup stopped partway for you, this resolves it.
- on the transcripts page, every dot in the timeline's legend now matches what the timeline draws. workouts are clay instead of a second gold, so they no longer look like screen. a stretch still awaiting thinking is now an empty outline, so it no longer looks like a finished screen stretch.
- when your journal had thought about an older recording with a model, then more of it arrived with nothing new to think about, your journal could keep re-checking it and never make that day's daily outputs, like entity suggestions. it now counts as thought, and the day's outputs are made.
- your journal no longer saves a label for someone it couldn't name, like "Speaker 2" or "Unknown", as one of your entities. and when you come up under more than one of the names your journal has for you, like a nickname and your full name, they now all lead to you instead of each being saved as someone new. entities already saved this way stay until you hide or merge them. thanks @dvanduzer for the report.
- when an agent lists your entities, each one now says which facet it's from, so someone in two of your facets no longer looks like two people with the same name.
- your journal now starts when its folder is reached through a symbolic link, such as a folder under `/var/tmp` on a mac. before, it refused to start and said the saved installation was for a different journal.
- `solstone journal setup` now accepts your journal folder when you run it from inside that folder, as in `--journal .`, instead of stopping with `--journal must not be empty`.
- after you confirm your recovery key, opening backup setup again now picks up at choosing where your backup goes, instead of starting over.
- media offload no longer stops partway when a scheduled backup finishes while it runs. the note your journal keeps about each backup's last run no longer counts as a change to your journal. if something in your journal does change while offload runs, offload now says so and tells you nothing was removed, instead of only saying it didn't finish.
- media offload no longer stops when your backup is clearing out older copies at the same time. both run on the same daily schedule, and offload now waits up to 30 minutes for the cleanup to finish. approving an offload proposal and bringing offloaded media back wait the same way.

## [2.0.58] - 2026-10-25

### Added

- when a recording mentions someone or something from your facets that the summaries of that moment leave out, the transcript now adds the name those words might be, right after them, such as "Margarete (possible name: Margarethe)". searching your journal for that name, yourself or through an agent, then finds the recording. a label can come from their name, another name you've given them, or a close spelling. the words in the transcript don't change, and an agent sees these names only if it may see your entities.

### Changed

- when your journal has little to go on for a stretch of work, the work story for that stretch now guesses less. work stories also less often add what a session was for, how it turned out, or an app or file that nothing in your journal names.
- on mac, local thinking now uses a runtime included with your journal. your existing setup keeps working while the new model files download. the switch waits for background thinking to finish. the journal removes the old files after the new runtime is ready.
- when you chat with an AI assistant like ChatGPT or Claude, the screen description of that chat now nearly always includes the questions you asked, and marks which messages are yours and which are the assistant's. before, your question was often left out and the assistant's answer read like a plain web page.
- a calendar event now says which account its calendar belongs to, such as "Home (iCloud)", once the solstone app on your phone includes the account, so two calendars with the same name can be told apart. thanks @dvanduzer for the report.
- when everything that went into your journal for a stretch came from your terminal, the description of that stretch now quotes the text that was on screen, such as an input line, instead of paraphrasing it. this works with whichever model your journal thinks with.
- the description of a long stretch at your terminal is now written in parts with every model and wherever your journal runs, as it already was on linux with the local model. your journal no longer drops the start of that stretch for a model that can't take it all at once, unless the stretch is too long to split.
- in a meeting, a person whose voice your journal recognized on at least two lines is now listed as attending, even if nothing written that day named them, and so is a voice you haven't named yet, like "Speaker 2". a single matched line is no longer enough unless you assigned that line yourself, so that person is listed as mentioned. activities already in your journal keep their people as they are.
- the morning briefing is now the daily briefing. on home, a switch moves between yesterday's daily briefing and today, and it opens on yesterday until something goes into your journal today. anything waiting on you, like originals to review or a voice to confirm, now sits in a list under the status line that appears only when something is waiting, and originals have their own page.

### Fixed

- security fix: updated notification encryption to remove a timing weakness. someone able to measure encryption operations on the same computer could have used it to learn information about a notification's encryption key.
- a screen description of a terminal less often comes back as your journal's own instructions instead of the text that was there.
- on a calendar event in your journal, the invitee marked as you is now the one whose email is one of the addresses in your identity settings. before, each phone decided, and on a calendar someone shared with you, it could mark that person as you. if your identity has no email addresses, no one on an invite is marked as you. events already in your journal are updated the next time your journal checks them. thanks @dvanduzer for the report.
- work stories now less often say you did something that was only on your screen. a page you read, an answer from a chat assistant, or work an agent did in your terminal is more often described as something you read, reviewed or asked your agent to do, and what your agent did is credited to your agent. thanks @dvanduzer for the report.
- weekly reflections started on saturday now use the previous completed week, so they can finish without including the current day.
- searching your journal now lists names that only appeared on your screen, such as an author on a web page, on their own line, apart from who attended and who was mentioned, and agents reading your journal get them as a separate list instead of under mentioned. activities already in your journal keep their people as they are. thanks @dvanduzer for the report.
- when a moment has no recording, or its recording never says a name that only appeared on screen, that name is no longer marked as heard. it's listed as coming from the screen, and repeats are dropped. names that were said keep their source. thanks @dvanduzer for the report.
- some recordings whose file is named differently than usual stayed "waiting for media processing" in health, and that day's summaries waited with them. they now finish processing and show up in counts.
- after you save a model or select check again, the thinking page now shows the check's result as soon as your journal has it. before, it showed "thinking status unavailable" until you reloaded the page.
- the welcome on a new journal's home page no longer promises tasks or calendar events, which that page doesn't show.
- when you think with your own endpoint and something your journal sends is too long for it, your journal now uses the model's own count, when it gives one, to trim it closer to what fits. before, it cut the input to half the space it expected, which often dropped more than it needed to.
- each transcript an agent reads now says where it came from, in the words your journal uses, such as "your mac · audio". before, when two devices added to your journal over the same minutes, an agent saw two identical entries. thanks @dvanduzer for the report.
- when an agent searches your journal through a connection that sees only some of your facets, the result now says that calendar events and anything else outside a facet aren't included. before, a day with only calendar events looked empty to it. thanks @dvanduzer for the report.
- searching your journal from the command line for a facet or kind of entry that doesn't exist now says so and lists the ones that do. before, a mistyped name came back as no results. thanks @dvanduzer for the report.
- reading transcripts for a stretch of time from the command line now keeps only the device you name with `--stream`. before, it returned every device. thanks @dvanduzer for the report.
- the instructions your journal gives a coding agent for reading it no longer show commands that fail or come back empty, such as reading transcripts without a day. thanks @dvanduzer for the report.
- fixed "show details" in system messages showing only a status, or nothing at all, for some errors. it shows the error's message, context and stack again.

## [2.0.57] - 2026-10-24

### Added

- the journal's night background now has gold stars, meteor trails and an aurora.

### Changed

- local transcription on linux, windows and mac skips long gaps with no speech again, keeping a little of the recording around each part with speech. times in your transcripts still match the recording. 2.0.56 transcribed the whole recording.

### Fixed

- security fix: imported image descriptions, and results your agents get from search or transcripts, could load images from outside your journal. image markup in those excerpts now stays text. thanks @dvanduzer for the report.
- the journal's titles, topics, summaries and stories now spell solstone and sol pbc correctly for common speech-to-text mix-ups. transcripts keep what was said.
- fixed your journal on a mac or linux getting stuck after it was force-stopped or lost power at the wrong moment. every start after that ended with "a helper process did not answer in time". it now starts normally.
- fixed your journal on a mac sometimes giving up after it stopped unexpectedly. at the end of its wait it showed "a recent heartbeat from another run is present". this happened while the mac was syncing its clock.
- when a start can't continue because a helper process stopped, the message now says "a helper process stopped before it was ready" instead of "did not answer in time". on a mac or linux, `solstone journal health logs` now shows the helper's own reason.
- media offload now works with encrypted backup operated by sol pbc. since 2.0.42, offload stopped before moving anything into that backup. nothing was removed, and your media stayed on this computer.
- checking for updates on linux now allows more time for a slow connection and shows why a check failed.
- fixed screen descriptions stopping when the on-device model lost its connection mid-request. your journal now restarts the on-device model if it stopped, and retries that request.
- on an entity's page, the line "this name looks like an ID" now shows when you open the page from a link or reload it. before, it showed only when you got there from the list.
- on a phone, the message that shows hiding progress and undo on the entities page no longer sits under the bar at the bottom of the screen.
- merging possible duplicates now merges one pair at a time, so other changes to your entities can save while a long merge runs. before, those changes could give up partway through a merge of many pairs.
- an entity's connections no longer list words only ever mentioned in your journal, such as "just" or "think", or names matched on a single word like "the". home already left these out.
- health's all-clear line no longer says when the solstone app last added to your journal. that time came from any event in your journal, so it could say "just now" before any device was set up.

## [2.0.56] - 2026-10-23

on windows, 2.0.56 is the first update since 2.0.54, so it also brings everything listed under 2.0.55, including the windows changes there.

### Changed

- breaking CLI change: `journal` now prints the equivalent `solstone journal` command and exits with an error without running it. update scripts and any hand-written schedules or service commands that use it.
- unhiding an entity now puts it back in the facets it was in when you hid it. a facet you removed it from yourself before hiding stays removed. this works for entities you hide from now on.
- the entities page now shows your entities as rows instead of cards, sorted into folders by type, with hidden entities in a folder of their own. each row shows how many notes it has.
- the entities page now has two lists to tidy up. names that look like an ID and have no notes, such as file names or request numbers, can be hidden all at once, and one undo puts them all back. possible duplicates can be merged or kept separate in one step. a merge asks first, lists every pair, and can't be undone. possible duplicate entities have moved here from the curation page.
- restoring an earlier version of a hidden entity now asks you to unhide it first.

### Fixed

- security fix on windows, first listed under 2.0.55: someone impersonating the update server could supply altered journal software as an update; updates now require a valid sol pbc signature on the complete package.
- on linux and windows, fixed local models using a different GPU from the one you selected. if that GPU can't be used, local models now don't start instead of using another one.
- fixed Apple Health and Oura imports stopping with an error after saving when your journal also holds a large import from another source, such as a long ChatGPT history. imports already saved are kept and show up on your next Oura sync or Apple Health import, with nothing to redo.
- fixed Oura sync failing with an error from Oura on some connections, including ones carried over from an earlier version.
- in the map's day and week views, a visit no longer shows a second time as "no departure reported" once your phone has reported when you left. if you left after midnight, the day you arrived now shows when you left.
- on mac, local transcription now recovers opening words that it could silently leave out of a long recording. existing transcripts keep the words they have.
- on linux, windows and mac, local transcription no longer cuts quiet stretches out of a recording, such as a conversation from your watch. it now transcribes the whole recording, so background tv or radio may show up in your transcripts too. existing transcripts keep the words they have.
- in your connections, plans inferred by older versions of your journal no longer count as events attended together.
- in your connections, people linked only by a calendar invite no longer show as "events together" or "often around", for you or for agents reading your journal. they're now labeled "calendar only".
- on the page for someone linked to you only by a calendar invite, "with you" no longer counts moments together. it now says "on your calendar only" with the latest day.
- in your connections, people linked to you only by a calendar invite now show by name. before, they could show as an ID.
- on home, a connection's row no longer shows its latest meeting or calendar title. before, the title showed up labeled "transcribed as".
- an entity you delete no longer shows up in connections, for you or for agents reading your journal. before, it could stay listed, and asking for its connections found no match.
- on windows, the journal window no longer shows "setup stopped before it finished" when your journal takes a while to start for the first time. the window now waits longer for it, and setup goes on to the window's home screen.
- when the only sign that someone was in a conversation is a name two people in your journal share, such as a first name, the activity no longer lists one of them as attending. that person is listed as mentioned instead, unless their voice or their full name shows which one it was. activities already in your journal keep their people as they are.
- agents reading your journal now see who attended an activity apart from who was only mentioned in it. before, both were listed as participants.
- your morning briefing no longer treats people an activity only mentions, such as someone named in an email you read, as being there. it's now less likely to say you met or talked with someone you only read about.

## [2.0.55] - 2026-10-22

2.0.55 isn't available on windows. on windows, your journal stays on 2.0.54 and gets these changes, including the windows ones below, in a later version.

### Added

- your journal now keeps each word's timing and the speech model's confidence, when available, with new audio transcripts. existing transcripts stay as they are.
- a month view in the map app shows visits and stays as areas shaded by how many days had one there, with a calendar and each trip away listed on its own. open it from "this month" on a day or week.
- when an activity ran while your calendar had a meeting scheduled, the activity now shows the meeting beside it, with the people on the invite already in your journal. the activity keeps its own title. the meeting shows what was planned, not who came. agents you've let read your whole journal's transcripts see the meeting too, and its people if you've also let them see entities. your morning briefing can call yesterday's activity by the meeting's name.
- people on a calendar invite who are already in your journal, found by their email or a name your journal has for them written the same way, now show in your connections.
- events in calendar files you import from now on can also be found by the day each one happens, not only the day it was added or last changed. repeating events are listed up to a year after you import them. calendars you imported before aren't listed this way.
- your journal now recognizes text from your screens on windows computers with intel or amd processors and linux computers with 64-bit arm processors. find it in search, including commands, errors and reference numbers. connected agents can read it when you enable screen text in their permissions; existing connections keep their current permissions. masking passwords and other secrets is best effort; your written redaction rules do not apply to screen text.

### Changed

- your morning briefing no longer has sections about the day ahead. new briefings were already leaving them empty, and older briefings no longer show them.
- people on a calendar that was on a screen you shared are now linked only by their email or a name your journal already has for them, written the same way. a partial name no longer links anyone.

### Fixed

- security fix on windows: someone impersonating the update server could supply altered journal software as an update; updates now require a valid sol pbc signature on the complete package.
- setup logs now keep more detail when your journal fails to start.
- on windows, long continuous recordings and some queued recordings now transcribe. on windows and linux, recordings that local transcription gave up on because it couldn't start are tried again after you update.
- on linux, local transcription uses less memory when it runs on the cpu.
- when you import a calendar file from Outlook, or another calendar that names windows time zones, its events now show their time and length instead of only their title.
- on a day with hundreds of activities, your morning briefing now arrives, leaving out what doesn't fit, instead of not at all.
- on mac, local transcription now leaves out long stretches of speech much less often. a transcript could miss a sentence or more, sometimes more than ten seconds of speech. now and then a short recording's transcript was empty. neither showed an error. recordings your journal already transcribed keep the transcripts they have.

## [2.0.54] - 2026-10-21

on linux and mac, this version fixes two problems that came with 2.0.53, listed under fixed right after the security fix, and everything else below came in 2.0.52 and 2.0.53. on windows, this is your journal's first update since 2.0.51, so it brings the changes from 2.0.52 and 2.0.53, listed below. recognizing text from your screens, new in 2.0.53, isn't part of your journal on windows.

### Added

- a new setting in transcription settings, "leave out other voices", keeps your words in your journal and leaves out stretches where only other people speak. it's off until you turn it on. while it's on, your journal deletes the original audio of each recording it processes once its words are saved, and tries again each day for recent recordings it couldn't delete right away. other voices may remain, and some of your words may be missed. audio processed before you turned it on, imported audio and existing backups are unchanged. it needs your saved voice.
- `solstone journal doctor` now shows recorded backup problems and the last successful copy, with dates, and says when that history is incomplete or belongs to an older setup.
- on windows, setup stays in the journal window through choosing your mark and where thinking runs, then opens on the window's home screen. its steps share the solstone app's look, with progress dots and a step count and every thinking choice shown at once. thinking download progress stays available there, and you can try again there if a model doesn't install.
- when you first set up your journal on windows, you can choose whether it starts when you sign in. it's on unless you turn it off, and setting up your journal again keeps the choice you made.
- after setup on windows, the journal window can continue in the solstone app. if that app is missing or too old, the window offers the download page for the solstone app for windows, and you can try again after installing it.
- the day now lists a segment that only has desktop activity notes, and you can read and search those notes.
- agents you've let see facets can now list your activities, and those you've also let see transcripts can read the passages each one draws on.

### Changed

- your journal no longer guesses your upcoming plans from what you share. plans it already wrote stay in your journal's folder, but nothing shows them anymore: not activities, home, your morning briefing or connected agents. your morning briefing no longer lists what's ahead today or in the coming week.
- when something your journal writes covers only part of what it was given because the rest didn't fit, it now says so, and health shows it apart from runs that failed.
- saving or importing something no longer waits for search to finish updating. search catches up in the background, and health shows pending updates and removals that need another try.
- when your agent reads what was said in a recording your journal transcribed, it now sees a speaker's name only when your journal recognized the voice or you named the speaker, and lines your journal recognized as yours carry your name with "(owner)". a name your journal guessed from what was said no longer appears as who spoke.
- when an activity's whole source is short recorded speech you didn't import, its story now quotes it word for word, crediting a line to you or to someone by name only when your journal recognized the voice or you named the speaker. stories already written stay as they are.
- on windows, setup in the journal window now has the sun behind it, moving with the time of day, as it does on mac.
- when your journal works through an older day's recordings again, it now remakes that day's daily outputs right after them, instead of after all older history. its entity review still waits until older history is done. until the rest are remade, health's line about older history counts that day as still to do.
- connected agents are now told that an activity shows up once it has ended, and that the last one from a device that stops sending shows up about an hour later.
- facet newsletters are retired. your morning briefing now draws on activities and their stories. existing newsletters stay in your journal's folder, but the journal no longer shows them.

### Fixed

- security fix: your journal no longer accepts certificates issued through emSign certificate authorities whose private keys are now public. this includes its connections to the relay, to solstone.me, to the services portal and to a thinking provider you connect with your own key or sign-in, and its update checks and downloads. before, someone between your computer and one of these services could have used one of the exposed keys to pose as that service. posing as that thinking provider, they could have read what your journal sent it, and the key or sign-in your journal uses there. what your journal sends to confidential processing or local thinking wasn't exposed this way.
- on linux and mac, your journal now brings search up to date before its daily thinking starts, and its daily thinking no longer shows as failed. on 2.0.53 it showed as failed even when its thinking was done.
- on linux and mac, when you reach your journal's folder through a symbolic link, what you save reaches search soon after you save it, instead of up to a day later.
- when your morning briefing leaves something out to keep within its size limit, its note now says how many activities, stories or location entries it left out, instead of listing internal names.
- health shows processing progress sooner when you open it.
- on windows, home in the journal window shows download progress in sizes like 1.2 GB of 4.8 GB, instead of two bare numbers.
- long morning briefings and entity reviews no longer lose part of their instructions to fit your model. when one can't fit with its instructions whole, it stops.
- if your thinking provider refuses an activity because it's too long, your journal sets it aside instead of trying the same request every hour. you can try it again after changing your thinking choice.
- the health page's backup spot-check now says it checked 1 of 52 parts of your backup, as the backup page does, instead of a bare 42/52, which read as 42 parts checked.
- health's line about older history no longer stops at a day whose recordings are finished but not yet searchable. those recordings now become searchable on their own.
- in the agents app, the "what it did" filter now includes `list_activities` and `get_activity_sources`.
- when a local thinking model download is interrupted, your journal picks it up where it stopped instead of starting over.
- on windows, when your journal can't check whether its computer can run local thinking, the thinking page says it couldn't check and won't set up local, and setup doesn't offer it, instead of letting you pick it and then refusing.
- pairing the solstone app on the journal's own computer now shows the steps for that computer, without the phone steps or the QR code, and on windows without the linux commands.
- on a computer that can't run local thinking, home and the thinking page say so, and no longer offer to install the local model.
- while the local thinking model downloads after setup, home says local thinking is being set up instead of saying something needs your attention, and the thinking page no longer says its status is unavailable or that local thinking isn't set up.
- on a computer that can't run local thinking, setup no longer shows local as a choice you can't pick. it says to choose thinking when you're ready, and that your journal keeps everything until then.
- setup in your browser shows each download as a progress bar with its size, and links to support if you get stuck.
- home puts the getting started card first, right under the status line, every time it loads.
- after you save a thinking choice in setup, the thinking page no longer says "nothing chosen yet" under it.
- if your iphone loses its connection while it is starting an import in your journal, it can send it again without the import running twice, failing, or being left marked "needs attention" on your iphone.
- an import started more than an hour after it was saved no longer shows "import never completed" while it runs.
- when an import can't start, on the import page and on your iphone, its message now says what happened in plain words, without the importer's internal output.
- if the connection drops while the local thinking model downloads, your journal tries again twice before saying the download didn't finish.

## [2.0.53] - 2026-10-21

2.0.53 isn't available on windows. on windows, your journal stays on 2.0.51 and gets these changes, including the windows ones below, in 2.0.54, except recognizing text from your screens.

### Added

- a new setting in transcription settings, "leave out other voices", keeps your words in your journal and leaves out stretches where only other people speak. it's off until you turn it on. while it's on, your journal deletes the original audio of each recording it processes once its words are saved, and tries again each day for recent recordings it couldn't delete right away. other voices may remain, and some of your words may be missed. audio processed before you turned it on, imported audio and existing backups are unchanged. it needs your saved voice.
- your journal recognizes text from your screens on apple silicon macs and linux computers with intel or amd processors. find it in search, including commands, errors and reference numbers. connected agents can read it when you enable screen text in their permissions; existing connections keep their current permissions. masking passwords and other secrets is best effort; your written redaction rules do not apply to screen text.
- `solstone journal doctor` now shows recorded backup problems and the last successful copy, with dates, and says when that history is incomplete or belongs to an older setup.

### Changed

- your journal no longer guesses your upcoming plans from what you share. plans it already wrote stay in your journal's folder, but nothing shows them anymore: not activities, home, your morning briefing or connected agents. your morning briefing no longer lists what's ahead today or in the coming week.
- when something your journal writes covers only part of what it was given because the rest didn't fit, it now says so, and health shows it apart from runs that failed.
- saving or importing something no longer waits for search to finish updating. search catches up in the background, and health shows pending updates and removals that need another try.
- when your agent reads what was said in a recording your journal transcribed, it now sees a speaker's name only when your journal recognized the voice or you named the speaker, and lines your journal recognized as yours carry your name with "(owner)". a name your journal guessed from what was said no longer appears as who spoke.
- when an activity's whole source is short recorded speech you didn't import, its story now quotes it word for word, crediting a line to you or to someone by name only when your journal recognized the voice or you named the speaker. stories already written stay as they are.
- on windows, setup in the journal window now has the sun behind it, moving with the time of day, as it does on mac.
- when your journal works through an older day's recordings again, it now remakes that day's daily outputs right after them, instead of after all older history. its entity review still waits until older history is done. until the rest are remade, health's line about older history counts that day as still to do.
- connected agents are now told that an activity shows up once it has ended, and that the last one from a device that stops sending shows up about an hour later.

### Fixed

- security fix: your journal no longer accepts certificates issued through emSign certificate authorities whose private keys are now public. this includes its connections to the relay, to solstone.me, to the services portal and to a thinking provider you connect with your own key or sign-in, and its update checks and downloads. before, someone between your computer and one of these services could have used one of the exposed keys to pose as that service. posing as that thinking provider, they could have read what your journal sent it, and the key or sign-in your journal uses there. what your journal sends to confidential processing or local thinking wasn't exposed this way.
- when your morning briefing leaves something out to keep within its size limit, its note now says how many activities, stories or location entries it left out, instead of listing internal names.
- health shows processing progress sooner when you open it.
- on windows, home in the journal window shows download progress in sizes like 1.2 GB of 4.8 GB, instead of two bare numbers.
- long morning briefings and entity reviews no longer lose part of their instructions to fit your model. when one can't fit with its instructions whole, it stops.
- if your thinking provider refuses an activity because it's too long, your journal sets it aside instead of trying the same request every hour. you can try it again after changing your thinking choice.
- the health page's backup spot-check now says it checked 1 of 52 parts of your backup, as the backup page does, instead of a bare 42/52, which read as 42 parts checked.
- health's line about older history no longer stops at a day whose recordings are finished but not yet searchable. those recordings now become searchable on their own.
- in the agents app, the "what it did" filter now includes `list_activities` and `get_activity_sources`.
- when a local thinking model download is interrupted, your journal picks it up where it stopped instead of starting over.

### on windows, also new since 2.0.51

- on windows, setup stays in the journal window through choosing your mark and where thinking runs, then opens on the window's home screen. its steps share the solstone app's look, with progress dots and a step count and every thinking choice shown at once. thinking download progress stays available there, and you can try again there if a model doesn't install.
- when you first set up your journal on windows, you can choose whether it starts when you sign in. it's on unless you turn it off, and setting up your journal again keeps the choice you made.
- after setup on windows, the journal window can continue in the solstone app. if that app is missing or too old, the window offers the download page for the solstone app for windows, and you can try again after installing it.
- the day now lists a segment that only has desktop activity notes, and you can read and search those notes.
- agents you've let see facets can now list your activities, and those you've also let see transcripts can read the passages each one draws on.
- facet newsletters are retired. your morning briefing now draws on activities and their stories. existing newsletters stay in your journal's folder, but the journal no longer shows them.
- on windows, when your journal can't check whether its computer can run local thinking, the thinking page says it couldn't check and won't set up local, and setup doesn't offer it, instead of letting you pick it and then refusing.
- pairing the solstone app on the journal's own computer now shows the steps for that computer, without the phone steps, the QR code or the linux commands.
- on a computer that can't run local thinking, home and the thinking page say so, and no longer offer to install the local model.
- while the local thinking model downloads after setup, home says local thinking is being set up instead of saying something needs your attention, and the thinking page no longer says its status is unavailable or that local thinking isn't set up.
- on a computer that can't run local thinking, setup no longer shows local as a choice you can't pick. it says to choose thinking when you're ready, and that your journal keeps everything until then.
- setup in your browser shows each download as a progress bar with its size, and links to support if you get stuck.
- home puts the getting started card first, right under the status line, every time it loads.
- after you save a thinking choice in setup, the thinking page no longer says "nothing chosen yet" under it.
- if your iphone loses its connection while it is starting an import in your journal, it can send it again without the import running twice, failing, or being left marked "needs attention" on your iphone.
- an import started more than an hour after it was saved no longer shows "import never completed" while it runs.
- when an import can't start, on the import page and on your iphone, its message now says what happened in plain words, without the importer's internal output.
- if the connection drops while the local thinking model downloads, your journal tries again twice before saying the download didn't finish.

## [2.0.52] - 2026-10-20

2.0.52 isn't available on windows. on windows, your journal stays on 2.0.51 and gets these changes, including the windows ones below, in a later version.

### Added

- on windows, setup stays in the journal window through choosing your mark and where thinking runs, then opens on the window's home screen. its steps share the solstone app's look, with progress dots and a step count and every thinking choice shown at once. thinking download progress stays available there, and you can try again there if a model doesn't install.
- when you first set up your journal on windows, you can choose whether it starts when you sign in. it's on unless you turn it off, and setting up your journal again keeps the choice you made.
- after setup on windows, the journal window can continue in the solstone app. if that app is missing or too old, the window offers the download page for the solstone app for windows, and you can try again after installing it.
- the day now lists a segment that only has desktop activity notes, and you can read and search those notes.
- agents you've let see facets can now list your activities, and those you've also let see transcripts can read the passages each one draws on.

### Changed

- facet newsletters are retired. your morning briefing now draws on activities and their stories. existing newsletters stay in your journal's folder, but the journal no longer shows them.

### Fixed

- on windows, when your journal can't check whether its computer can run local thinking, the thinking page says it couldn't check and won't set up local, and setup doesn't offer it, instead of letting you pick it and then refusing.
- on a linux computer whose memory your journal can't check, setup lets you choose local thinking and says it couldn't check, instead of refusing it.
- pairing the solstone app on the journal's own computer now shows the steps for that computer, not the phone steps and QR code.
- on a computer that can't run local thinking, home and the thinking page say so, and no longer offer to install the local model.
- while the local thinking model downloads after setup, home says local thinking is being set up instead of saying something needs your attention, and the thinking page no longer says its status is unavailable or that local thinking isn't set up.
- on a computer that can't run local thinking, setup no longer shows local as a choice you can't pick. it says to choose thinking when you're ready, and that your journal keeps everything until then.
- setup in your browser shows each download as a progress bar with its size, and links to support if you get stuck.
- home puts the getting started card first, right under the status line, every time it loads.
- after you save a thinking choice in setup, the thinking page no longer says "nothing chosen yet" under it.
- if your iphone loses its connection while it is starting an import in your journal, it can send it again without the import running twice, failing, or being left marked "needs attention" on your iphone.
- an import started more than an hour after it was saved no longer shows "import never completed" while it runs.
- when an import can't start, on the import page and on your iphone, its message now says what happened in plain words, without the importer's internal output.
- if the connection drops while the local thinking model downloads, your journal tries again twice before saying the download didn't finish.

## [2.0.51] - 2026-10-19

### Fixed

- on the agents page, the steps to forward port 443 yourself warn again that a tunnel that ends HTTPS can read your agent's traffic and reuse its credential to reach your journal.
- your journal can start again after an unexpected stop, even if it had been running for days. recovery keeps its progress between startup attempts instead of starting over each time.
- on a journal with a long history, the nightly search update could run for an hour without finishing, and while it ran, new things in your journal couldn't be added to search. it finishes again, and the first run after you update adds anything it left out.
- during setup on a computer that can't run local thinking, local shows as unavailable, with the reason beside it, instead of as an error.
- home no longer shows "queued work status is unavailable" for the first few seconds after you open it.
- the SSH command the installer prints for a computer without a desktop now forwards the agent port too, so an agent on that computer can finish connecting from your other computer's browser.
- the installer no longer says solstone is set up before you've finished setup in your browser.
- if setup saved a way of thinking that isn't running yet, home, health, stats and the thinking page no longer ask you to choose. they say what's left to set up and link to it.
- when a conversation is too long to quote in full in a daily newsletter, its story uses a summary.
- `solstone call health` didn't count a daily newsletter that drew on a story written from only part of a long activity. it now counts it as degraded and names the day.
- an archive import is now refused when two of its files' names would end up the same.
- a name that came up on several days in a week could be left out of a facet's entities when your journal sorted it as two kinds of thing, for example a project on three days and a tool on one. the daily entity review now goes by the kind it was given on the most days, and counts only the days it was that kind. when two kinds come up equally often, the name still waits.

## [2.0.50] - 2026-10-18

### Added

- agents you've let see your whole journal, with transcripts and facets, can now read a week at a time with `get_week`. if you leave something out of a week, agents can still find its source through search and transcripts.
- in its first week, a new journal's home page shows a "getting started" card. it shows which of your devices are adding to your journal, the local model and speech model downloads, and your first segment and whether thinking has read it. say a sentence out loud near one of your devices, and the card shows it as text once it's written out. its next steps are connect an agent, add your phone, and finish choosing where the thinking happens. each step leaves once it's done, and the card leaves when they all are and something you said has shown up as text.
- when a device finishes pairing, the dialog names it by the name the device gave itself, and "didn't do this?" now has a button that unpairs that device straight away.
- `solstone journal talent passages` copies passages from the source an activity's story is written from, word for word, with where each one sits in that source. each short part of the source is kept whole without asking your model anything. each longer part takes one request to your model to choose what to keep, and the passages are still the source's own words. stories are written the same way as before.
- health now shows when local speech recognition is missing, installing, paused or needs attention.

### Changed

- journal exports now include your credentials and saved connections, along with your settings, app data and other journal files that were previously left out. processing logs, rebuildable indexes and caches, locks and temporary files stay out. merging keeps the receiving journal's settings and connections.
- certificates for solstone.me and your own domain now follow the issuer's renewal schedule, including after a journal restart.
- setup confirms the journal mark you see and saves where thinking runs, then opens home, with links to finish setting up your own model or confidential processing. finishing setup again keeps your settings.
- the status lines on home, the thinking app and health now say "thinking" where they said "processing", and say in plain words why thinking isn't set up. "processing needs a setup" is now "thinking isn't set up yet", with a reason such as "the local model isn't installed yet". a local model that has stopped now reads "local thinking isn't running". `solstone journal top` and `solstone journal brain refresh` call it thinking, not brain. on a page opened from another device, the thinking app and health now say "your journal's computer", so it's clear which machine they mean.
- while no device is paired, home keeps "set one up →" next to anything that needs your attention. before, it disappeared whenever anything else showed, which on a new journal was almost always.
- not having chosen where the thinking happens yet no longer counts as something that needs your attention on home. a note says your journal starts catching up once you choose, and links to the thinking app.
- when your journal's computer can't run local thinking, the thinking app says so in a card of its own instead of a greyed-out option.
- the agents app now has a place in the side rail.
- in the agents app, "your hostname" is now "your own domain" and walks you through setup. it first lists what you need: a domain whose DNS takes an A record and a CAA record, a linux server with a public IPv4 address, an SSH login with admin rights and port 443 open, and your journal's computer on and online. then it gives you one command to paste on your server, shows the two DNS records to add, and checks each step. your journal now holds the connection to your server itself, so there's no `ssh -R` to keep running, and it reconnects on its own after sleep or a network change. once your address works, it checks it from the outside, and if solstone.me is also on, it lists the agents to connect again at your domain. if you already forward port 443 yourself, that keeps working.
- "pair a device" now asks what's joining (a phone, another computer or a terminal) and shows how that device pairs: scan the code, paste the pairing link, or save it as pairing-link.txt. the time left on the code counts down while the dialog is open, and a link that goes through your private network says the device can be anywhere.
- when your journal is closed to devices on your network, "pair a device" says what opening it means before you choose, and that on windows, windows may also ask your permission.
- home and your morning briefing now say "plans" where they said "anticipated activities", the same word the activities app uses.
- when today has no activities yet, the activities app still shows today's hours, with a line at the current time.
- the note at the top of your morning briefing says what it drew on in plain words, and names anything that was missing. it no longer counts "source paths", which always read 0.
- the first-run setup page opens with how your journal, the solstone app and thinking fit together. its thinking section now asks where the thinking happens and says your journal stays on your computer whichever you pick.
- retrying the speech model download keeps going after you close the page and shows how far the download has gotten. on windows, the speech model comes inside the journal app, so there's nothing to download, and a package that does not verify tells you to repair or reinstall the journal app and start your journal again.
- when an activity's whole source is short and is one imported AI conversation or one line from a speaker your journal doesn't recognize, its story now quotes that source word for word. it says which messages were yours and which were your agent's, and the date each message was sent. topics and relationships are written as before, and it takes no extra request to your thinking provider. stories already written stay as they are.

### Fixed

- security fix: a symbolic link in a recording's metadata could make a transcript page read time-zone information from outside your journal. those links are now refused.
- your backup now clears older copies on schedule even after your computer's name changes, your journal moves to another folder, or you restore it onto a new computer. before, copies taken under the earlier name or folder were kept indefinitely. the first cleanup after you update removes the ones outside your retention setting. offloaded media stays as before.
- agent search and transcript reads now leave out deleted recordings without waiting for the search index to catch up.
- transcript reads by your agent now include the recording's reported time zone when its UTC offset differs from your journal's.
- your agent can continue through facet and entity lists instead of stopping at the first page, and can tell when an entity description was shortened.
- when thinking can't connect to its model, or the model answers in a way your journal can't use, the thinking app and health now say so. before, both showed "probe internal error".
- on linux, the installer opens setup in your browser and shows where to add the solstone app. without a desktop, it prints the setup link and an SSH tunnel command for another computer.
- agent reads leave out activities whose source has changed until your journal indexes them again.
- transcripts warn when a sentence may contain words from more than one speaker.
- linux: `solstone update` and the status pane now recognize installs made by the public installer.
- on linux, if your journal is missing its transcription model, it now downloads the model on its own (about 1 GB) and then transcribes the recordings that were waiting. before, they waited until you ran `solstone journal install-provider parakeet`.
- on mac, if your journal is missing its transcription model, it now downloads the model on its own (about 500 MB) and then transcribes the recordings that were waiting. before, each recording failed to transcribe, with a message telling you to run `solstone journal install-models --force --variant coreml`.
- in the activities app, today's column now ends at the right hour, with its line at the current time. before, it ran far past the end of the day.
- restoring your whole journal from a backup you set up in your own storage now works even after media offload has moved anything into that backup. before, the restore stopped and said "the list of backups is invalid". nothing in your backup was changed.
- on windows, `solstone journal service stop`, `start` and `restart` work right away after you restore your journal from a backup. before, they said "your journal didn't report ready" until you restarted your computer.

## [2.0.49] - 2026-10-17

### Added

- with `solstone journal importer --audio-archive`, you can import a folder of Ogg Opus recordings as one archive. give a folder the time zone it was recorded in (times come from Limitless pendant filenames), or a manifest with each recording's time. the import shows its size before saving and says how many recordings it left out and why. interrupted runs resume without replacing parts already saved.
- on linux, `solstone update` checks for updates and installs them through the installer that owns your copy. the health page shows the same update availability, including when it cannot tell.
- the activities app draws your day to scale, and each activity shows where it came from, the segments it's based on, and its history. you can edit an activity or hide it.

### Changed

- imported recordings waiting to be transcribed now wait behind today's recordings, with the most recent recordings first. audio-folder sync also accepts `.ogg` files.
- wherever the dashboard shows where something came from, it now names the device or import, like "your mac · screen" or "Apple Health · imported", instead of an internal id.
- the health page no longer keeps its own list of your devices; it says how many are adding to your journal, shows any that need attention, and links to the network app, where you manage them. the settings page's devices section is gone for the same reason.
- on large journals, the health page takes less time to open after your journal starts. the speakers calendar and stats also load faster.
- `solstone journal importer --timestamp` also takes a date and time with its offset, such as `2025-11-02T01:30:00-07:00`, so a recording from the hour that repeats when daylight saving time ends can be placed at its true time. the `YYYYMMDD_HHMMSS` form works as before.

### Fixed

- home's cards no longer list activities you've hidden.
- a plan you hid or edited stays that way when it shows up again in what you share, unless its start time, kind of activity or facet changes.
- while catching up on older recordings, your journal could think about the same recording over and over. this happened when an earlier version had started a step for it, and that step no longer exists. each recording like this now gets at most one more look, and then it is left alone.
- after you restore your journal onto a new device, you can bring your solstone.me address back to it in the agents app. before, the address stayed off. your journal tells you when the address has come back, and the other copy stops using it.
- downloading location accuracy no longer pauses to save its progress after every small piece of the download, which could make it very slow on windows.
- on linux, installing your journal now retries interrupted downloads and temporary download errors. an incomplete download reports a download failure instead of a signature mismatch.
- on ubuntu 22.04, the installer points you to Minisign's installation page when the verifier is missing.
- with media offload turned off, its nightly run no longer reports that offload didn't start or didn't finish. it now notes that offload is off and stops there. nothing was removed, and your media stayed on this computer.

## [2.0.48] - 2026-10-16

### Changed

- new imports use creation dates in common filenames, photos, audio and video files instead of the date a file was copied. when no creation date is found, you can choose one. this works from the import page and the command line without installing an extra tool. audio you sync from a folder still uses the time the file was last changed when it has no creation date.
- returning to health or known voices takes less time on large journals.

### Fixed

- security fix: app updates on mac now check each download address before connecting. before, a redirected update download could contact another website and reveal that you were checking for updates.
- security fix: on mac, a redirected speech-model download could tell another website that you were using transcription. when a speech model fails to load, your journal now leaves the installed files in place and reports the problem instead of downloading a replacement.
- security fix: exports from older journals could include private keys for connections to other journals, giving a copy of those keys to anyone you shared the export with. exports now leave out those keys.
- security fix: a redirect could disclose an install or update request to another website. the linux installer's wget downloads now check each redirect before following it, and windows update checks and downloads refuse redirects.
- on the command line, audio processing now says when it is waiting or has failed, instead of saying it has finished.
- photo blocks in transcripts' detail column now have a shaded fill and a visible border. before, they blended into the background with only a faint shadow.
- after a linux package upgrade, you no longer need to run setup again. your journal refreshes what you've installed on its next start.
- on mac, installed transcription models now refresh in the background when an update includes changed files, and on every platform installed location data does the same. if the refresh fails, the installed copy stays usable and your journal tries again on a later start.
- new conversations imported across midnight and daylight saving changes keep their source times. conversations in the repeated hour are kept separately, and timed text that crosses midnight continues on the next day. existing imports stay where they are.
- fixed an access-denied error when importing a journal archive on windows.
- when older recordings arrive late, your journal no longer links them as if they were recorded after newer ones.
- changing your backup recovery key now saves and checks the replacement before removing the old key. if removal is interrupted, trying again finishes the same change.
- small orange links and labels in your journal dashboard are easier to read in light appearance. if your journal's mark cannot be read, its placeholder now follows the dashboard's appearance. opening support keeps the navigation in place.
- the location accuracy download prompt now names updates.solstone.app.
- in the date picker, each day now sits under its day of the week, and the days of the week are labeled along the top. before, every month started in the first column, so most dates looked like they fell on the wrong day. the up and down arrow keys now move a week at a time.
- on windows, links to saved output from a thinking run open again.
- on windows, `solstone link join` can finish pairing and save connection settings.
- on windows, you can preview an import again.
- sharing to your journal from your iphone or ipad works again. since 2.0.42, your journal turned away every photo, voice memo, pdf and piece of text you shared from your phone, saying to preview the import first, which the phone has no way to do. anything your phone is still holding goes into your journal on its own once your journal is updated and your phone connects to it again.
- on the import page, dropping a photo or a pdf into quick import works again. since 2.0.42, its preview stopped with an error instead.
- media offload runs again on some journals that go back to before version 2.0. 2.0.47 said offload ran again on a large journal, but on these journals the check it runs first still stopped it before it began. nothing was removed, and your media stayed on this computer.
- Opus recordings you import now keep their opening sound. before, each imported Opus file lost about 20 milliseconds from its start.
- when part of an audio file can't be imported, the command line now names the part that's missing, and the file is no longer counted as imported. before, trying the file again was turned away as already imported. importing it again adds a second copy of the parts that did get in.

## [2.0.47] - 2026-10-15

### Changed

- with confidential processing, your journal no longer waits between requests while it catches up on older recordings and days, so it gets through them faster.

### Fixed

- with confidential processing, older recordings and days waiting their turn no longer hold up new recordings and recent days. your journal works on one older item at a time, and newer work starts ahead of older work still waiting.
- stopping or restarting your journal no longer waits several extra seconds when a background job left a helper program running. that time now goes to letting your journal's other programs stop cleanly.
- media offload runs again on a large journal. a check it runs first mistook your journal's ordinary activity for unfinished work, so offload stopped before it began. nothing was removed, and your media stayed on this computer.
- when one step of thinking about a recording failed the same way every time, your journal kept running it over and over. once a step has kept failing like that for a couple of hours, your journal now stops repeating it and lists it in health's set-aside work, where you can try again. it also tries once more on its own when the recording changes or an update fixes that failure. while the step is set aside, that day's daily outputs wait for it, so nothing from the recording is left out.
- health counted some set-aside work, like a story your journal couldn't use, as work still left, so it kept saying your journal was still catching up on older days. everything in the set-aside list now counts as set aside.
- health's line about older history now moves as your journal works back through older recordings. before, it could stay on one date while a few newer days waited only for their daily outputs to be updated. those updates still count in what's left. the line also stays on screen while your journal checks its work, and no longer switches to "last checked" just because the next check starts a few minutes later than planned.

## [2.0.46] - 2026-10-14

on windows, this version brings every change in [2.0.45](https://solstone.app/releases#v2.0.45) and [2.0.44](https://solstone.app/releases#v2.0.44), including the security fix in 2.0.44, so please update. where 2.0.44 says offload, approving or restoring is paused or isn't available on windows, this version turns it back on.

### Fixed

- on mac, confidential processing works again. in 2.0.45, health said processing needed attention and that your journal's install didn't match. your install was fine: your journal couldn't check the service, so it sent nothing and kept that work for later. it catches up after you update, with nothing for you to redo.

## [2.0.45] - 2026-10-14

2.0.45 isn't available on windows. on windows, your journal stays on 2.0.43 and gets these changes, and those in 2.0.44, in a later version.

### Changed

- your journal now shows some of the objects it finds in screen frames and photos. they appear as an "objects" line beside the frame's description, like "person ×2, car", and opening the frame or photo in transcripts outlines each one on the image. new recordings also list their objects so a search can find them.
- health now shows how far back your journal has caught up, how many older recordings and daily outputs are left, and the recent pace when it has enough progress to compare. items set aside and days it could not check are listed separately.
- when you save your own endpoint in thinking settings, your journal now sends it one built-in test image and tells you right away if the model didn't read it, so you can switch models. before, a model that can't read images only showed up later, as screens and photos that failed to process or were described wrongly.

### Fixed

- your journal now renews its access to the relay on its own, so your devices keep reaching your journal from anywhere without you turning your private network off and on.
- when something said in a recording or shown on your screen begins with words like "I can't", your journal no longer throws away what it wrote about that part of your day or that screen frame. it used to mistake those words for the model refusing the work. when a model turns the work down in plain words, and its provider doesn't mark that as a refusal, its reply now shows up as written, instead of nothing.
- when an older day has daily results that were never made, your journal now makes them after finishing that day's recordings, before moving on to older recordings. before, those results waited until every older recording was finished.
- on windows, media offload runs again. you can approve its proposals, and the removals your retention settings propose, from the home page and bring the media back from the backup page or with `solstone journal backup offload restore`, including media an earlier version offloaded.
- backups and portable exports now keep entities and facets named cache or indexer. portable exports also keep files ending in .key; your next backup picks up previously skipped entities and facets automatically.
- home now points to health when your current backup key can't open the destination. changing the setup removes the old warning; ordinary retries stay in backup details.
- new conversations you import from ChatGPT, Claude or Gemini now label your messages as "You" instead of "Human", so your journal can tell them apart from the assistant's replies. Claude messages without a known sender are labeled "Unknown".
- when your journal can't set up its solstone.me address, the agents app now says the problem is on this computer and needs a fix, instead of saying this computer isn't reaching solstone.me and will keep trying. `solstone journal health logs` names the step that failed.
- `solstone journal mcp token create` now says that an agent using a new token can't read your journal until you grant it access, and prints the command to do that.
- when the model copies something said in a recording but makes a small slip, like leaving out an "um", your journal now keeps that quote with what it wrote about that part of your day, in the recording's own words. before, it dropped the quote.

## [2.0.44] - 2026-10-13

2.0.44 isn't available on windows. on windows, your journal stays on 2.0.43 and gets these changes, including the windows ones below, in a later version.

### Changed

- playing a voice sample on the speakers page now reads only the part of the audio your browser asks for, using less memory for long recordings.
- health now shows recorded backup attempts, successful copies and spot-checks. the backup page also shows a status summary and links to those details.
- in entities, "block" is now "hide", "unblock" is "unhide", and "blocked" is "hidden". the actions work as before.
- confidential processing now finishes older recordings and day updates automatically. with your own key, you still choose whether to allow this work and any provider charges.
- when your journal's thinking runs on a local model, on confidential processing or at your own endpoint, it now settles which kind of app is in a screen frame consistently, rather than sometimes landing on a different kind for the same frame. that choice decides what it reads in detail.
- when a 5 minute recording of a screen comes down to a single frame, your journal no longer asks the thinking model which frames to read in detail, so it spends fewer tokens. what it keeps is the same.
- the agents app's steps for connecting Claude through solstone.me now say to choose solstone in Claude's connector directory if it's there, and to add your journal's address as a custom connector if it isn't. through your own hostname the steps are the same as before: a custom connector.

### Fixed

- this is a security fix, please update. text from outside your journal could run as code in your journal's browser pages. the text could come from words written in a photo or on your screen, which your journal describes, or from a place name in the location accuracy download. that code could read your journal and send it to another website, starting when you opened that day's transcripts or went to name that place on the map. your journal keeps no record of what its pages do, so your journal can't tell you whether this happened. those pages now show such text only as text.
- daily results, like your morning briefing, arrive again after each day ends. since 2.0.42, your journal waited for each of the day's recordings to be checked off one by one, a few every hour or so. when recordings ran all day, those results stopped coming. days already waiting catch up soon after you update, and catching up on older recordings keeps going as each one finishes instead of a few at a time.
- some long conversations you imported from ChatGPT, Claude, Gemini or a text file were never read. your journal kept waiting on them, so that day's daily results never finished, and nothing said why. they're now read like any other conversation, and when a day's daily results can't finish, your journal's log names the recordings or conversations holding it up.
- on mac and windows, turning on encrypted backup operated by sol pbc and restoring your journal from it work again. since 2.0.41 both stopped as soon as they started.
- a failed backup attempt no longer replaces the record of your last successful backup. the backup page shows both, including when a stored copy was incomplete.
- a missing part of the search index could stop all search updates. your journal now rebuilds that part automatically, keeping the text already indexed. agents limited to a facet may see fewer results while it catches up.
- facet newsletters no longer change when search is behind or incomplete.
- fixed a problem that made saved agent notes unreadable after restoring or copying your journal.
- backup settings appear before the storage measurement finishes. health groups repeated items on hold and pages the list.
- a failed voice-status check now shows an error instead of asking you to teach your voice again. health uses reported device information instead of assuming an unnamed source is a desktop.
- on phones, transcripts have a segment picker and more room for text, import history keeps filenames and statuses visible, and dialogs stay above navigation. long names, facet details and settings explanations fit more comfortably.
- activity filters stay visible after applying them, import source filters cover the full history, and support opens from settings on phones. chart values are available by keyboard and touch, without covering nearby bars.
- originals waiting for approval now load in pages, each with its own selection. a single item too large to review is identified without offering a deletion action, and you can continue to the next page.
- dismissed voices could reappear in the speakers app after a scan. the list now applies your earlier dismissals consistently.
- on linux, media offload could stop proposing anything to move into your backup when one screen or audio recording had a long description or transcript. that no longer stops it.
- on mac and windows, you can turn off and delete encrypted backup operated by sol pbc again. as on linux, your journal won't delete it while your backup holds the only copy of some of your media.
- on linux, mac and windows, you can turn off and delete a backup you set up in your own storage again. your journal deletes every snapshot in it, but not while your backup holds the only copy of some of your media. if your storage may keep deleted files anyway, for example when versioning or object lock is on, or a B2 bucket has no rule that removes hidden files, your journal says so, and also says when it couldn't check.
- on windows, if your computer loses power just as turning off and deleting your backup finishes, your backup may be on again, though what it held is already deleted. turning it off and deleting it again finishes the job.
- on mac, you can approve the removals your retention settings propose again, from your journal's home page. on windows, approving stays paused.
- on mac, you can bring back media that offload moved into your backup from the backup page again, including media offloaded by an earlier version of your journal. each file is checked against the record of what was offloaded before it comes back, and a file already on this computer is kept as it is. on windows, restoring stays paused.
- on mac, media offload runs again. as on linux, before it proposes a file, and again when you approve, your journal reads the file's copy back from your backup and checks that it matches. on windows, offload stays paused.
- on linux, if your journal stopped suddenly while offload was running, for example when your computer lost power, offload could stay on hold from then on, and so could approving removals and turning off and deleting your backup. your journal now removes the copies offload left on this computer the next time offload runs. your original media was never touched.
- on linux and mac, `solstone journal backup offload restore` now brings back media that offload moved into your backup, for one day or with `--all`, the same way the backup page does. before, it said restoring offloaded files was temporarily unavailable.
- when bringing back offloaded media left a file out because a different file was already where one belongs, or because a file couldn't be put back, the backup page didn't say why. it now does.
- your journal's home page no longer offers to delete originals for offload proposals made by an earlier version, which it couldn't do. your originals stay on this computer.
- when you redo a past day with `solstone journal reprocess`, your journal now remakes that day's daily results soon after it finishes redoing its recordings. before, they could wait for your journal's next check of its recorded days, close to an hour on a large journal.
- a screen category in the ignored group in settings was still read in detail when it was the first thing on screen in a recording, or when it was on screen beside another app. it's now never read in detail, and your journal still keeps a short description of it.
- the help under "frames read in detail" in settings said the number counted frames across your whole screen segment. it counts for each screen separately, and the help now says so.
- on windows, the health page no longer lists "original media cleanup" as scheduled, and your journal no longer starts it every day. offload isn't available there in this version, so each run stopped without doing anything.
- your activities, and the people and things your journal detects in each facet, now show up in search as soon as they're saved. before, they waited for your journal's daily search update, and until then the health page said search was catching up.
- a facet's entity review for a day could stop for good when one entity it added was named by another's alias, for example Ali, and Alice Smith with the alias Ali, or when two of them shared an alias. the later one now leaves that alias out, and the review finishes.
- if a review already stopped this way, `solstone journal reprocess DAY --unit entities:entities_review --facet FACET` now runs it again, and `solstone journal doctor` names that command. what the stopped review already added stays. before, the command said the review couldn't be retried, and nothing else could finish it.
- when another daily step stopped after its automatic retry, `solstone journal doctor` suggested `solstone journal reprocess --unit`, which refuses that step. it now suggests redoing the day with `--from-scratch`.

## [2.0.43] - 2026-10-12

### Changed

- on windows, the journal app now opens the first-run setup page in your browser. there, along with your mark, you now also add your name and choose how your journal thinks and what happens to your original media. the journal app moves on once you finish.

### Fixed

- security: text that lands in your journal, such as a web page or something said in a conversation, could ask a connected agent to call tools, save notes or send what's in your journal elsewhere. your journal now tells connected agents to treat that text as untrusted data and ignore those requests.
- if your journal was set up without a way to think, it held new recordings without transcribing them until you chose one. setup leaves a mac without enough memory for local thinking that way, and a linux or windows computer without a usable GPU unless you choose another option on the first-run setup page. your journal now transcribes new recordings before you choose. recordings it already held still wait for your choice, as do describing your screen and the rest of its thinking.
- on Debian 12, the installer no longer stops with "libstdc++.so.6 was not found" when you run it as yourself and the library is already installed. if it stopped for you, run the install command again.
- on a large journal, 2.0.42 could keep one processor core busy for as long as your journal ran while it checked your recorded days for unfinished thinking. the larger your journal, the longer each check took, and a new one started a minute after the last. your journal now rests between checks, so checking takes a small share of one core. health also no longer calls the check incomplete because of import records saved by earlier versions, or a long web page in your journal.
- 2.0.42 set aside redoing the thinking an earlier version did for many recordings, and never went back to it. your journal now redoes that thinking in the background with your other older work, after newer work, and health no longer lists those recordings as set aside.
- the first-run setup page said it couldn't check whether this computer can run local thinking, and let you choose local on a computer where the install then stopped. it now checks, and says so when local thinking won't run here.
- the first-run setup page said your name was "saved" as soon as you left the field. it is saved when you finish setup, and the page no longer says otherwise.

## [2.0.42] - 2026-10-12

### Added

- a new map app shows the location the solstone app on your phone adds to your journal, a day at a time. each record is named after the town it was near, like "near Golden, Colorado". visits your iphone reported show when you arrived and left. a small map draws the towns and borders around them. the town and border names come with your journal, so no map service is asked for anything, and streets aren't shown. every record opens in transcripts, where you can delete the segments it came from.
- your journal now works out stays from your iphone's precise readings: when they keep within 100 m of the first of them for at least five minutes, the day shows one stay instead of a run of readings. approximate location never makes a stay.
- a spot with visits or stays on two or more dates becomes a place, described by what the record shows, like "visits or stays here on 9 dates". you can name a place, call it home or work, or hide it from the map. what you call a place is used in search and by your journal's own thinking, and agents that may see transcripts across your whole journal can read it too. a place lasts as long as a segment it came from does.
- the map app offers "location accuracy", a download you choose. with it, a visit your iphone reports, or a stay, is named by the places within its margin of error, like "near Pigtrain Coffee Company", and by the named building or area the whole margin falls inside, like "at Red Rocks Park". a visit, stay or reading whose whole margin falls inside a neighbourhood or town says "in" it. each record says why it reads the way it does. it's the same download for everyone, so getting it says nothing about where you've been, and names are looked up on your computer. search, your journal's own thinking, and agents that may see transcripts across your whole journal find those names too. you can remove it from the same place.
- a week view in the map app shows the visits and stays of each day.
- searching your journal now finds a day by the towns your phone's location was near. your journal's own thinking, and agents that may see transcripts across your whole journal, can read these names, never the coordinates.
- imports now show how many recordings they will add or update, and how many days they cover, before they start. the import page keeps showing how many are ready to find, still waiting or set aside after the recordings are saved.
- health now brings set-aside work into one list, with a reason and a try-again for each failed step. your request joins the priority order and keeps accepted results. your journal also tries once more on its own when the step's input changes or an update names that failure as fixed.

### Changed

- on mac and windows, and for a backup you set up in your own storage, turning off and deleting your backup isn't available in this version. nothing is deleted when you try.
- your journal now checks all its recorded days for unfinished thinking. imports and requests to reprocess a day wait in the same order as other work, with today's work first. local model calls follow the same order, with newer recordings first within each priority. work already running can finish. health shows progress and offers one choice to allow older work with your own model or confidential processing. importing recordings already allows their own processing.
- your journal now looks for your voice by itself each day. from your first day, your journal's home page says when it has found a voice that may be yours, or what it still needs. once you confirm it, your past conversations are updated in the background to show who said what, and the speakers page shows how far along that is. only the speaker names change: stories and weekly reflections already written stay as they were. on the speakers page you can also teach your voice from the last two weeks, teach it again later, or remove your saved voice. a voice you say isn't yours isn't offered again, and after a "no" your journal looks again in 14 days. transcripts now show your lines as "you".
- on a mac or linux computer, a local thinking install now stops before downloading when that computer is known not to have enough memory for it or has no usable GPU. when its memory cannot be read, the install still starts and the thinking page keeps a warning for that attempt.
- each tool your journal offers a connected agent now has a short name. saving a note, the one tool that doesn't only read, now says it adds without changing anything already in your journal. when an agent's call has arguments your journal can't use, it's told what to fix.

### Fixed

- on linux, you can bring back media that offload moved into your backup from the backup page again, including media offloaded by an earlier version of your journal. each file is checked against the record of what was offloaded before it comes back, and a file already on this computer is kept as it is. on mac and windows, restoring stays paused.
- on linux, your journal now won't turn off and delete encrypted backup operated by sol pbc while your backup holds the only copy of some of your media.
- on linux, media offload runs again, and approving an offload proposal now frees its space even when your settings keep media forever. before it proposes a file, and again when you approve, your journal reads the file's copy back from your backup and checks that it matches. proposals made by an earlier version are withdrawn, and offload proposes again from scratch. on mac and windows, offload stays paused.
- on linux, you can approve the removals your retention settings propose again, and on every platform you can decline proposed removals again. a file that's already gone, or that your settings now keep, is reported as such instead of holding up the rest. on mac and windows, approving stays paused.
- turning on solstone.me works again on linux and mac. since 2.0.18 it could stop at "your journal could not prepare its agent address" and not get further. if that happened to you, it finishes on its own once your journal is updated.
- when your journal tries again on screen video it only partly read, it now keeps what it had if the new try gets less, or can't open the video. before, the new try replaced it. your journal can't open screen video in the format the solstone app on your mac used from january to mid-april 2026, so when it tried again on one it had only partly read, it lost even that partial reading, and this update doesn't bring it back.
- your weekly page is written again on large journals. in 2.0.41, putting the week together could take longer than the ten minutes your journal allows, so no page was written for that week, and it isn't written later on its own.
- when your journal can't get a usable story for an activity even after trying again, it now waits until the activity changes, you request a retry in health, or an update names that failure as fixed before it asks again. before, it kept asking again, at least once an hour, with no end, and each try used your thinking provider.
- importing the same AI conversation export, calendar file or notes again with `solstone journal import` now skips it, as the import page already does. before, it wrote everything again and your journal processed every day it covered again. to import it again on purpose, add `--force`.
- the local model's dropdown label no longer says "8 GB", which could be mistaken for its graphics memory requirement.

## [2.0.41] - 2026-10-11

### Added

- `solstone link serve` now warns at startup that it is for development on trusted systems, because local callers can use the paired owner's full journal API authority.
- when an agent you've connected searches your journal and may see transcripts, a result about a conversation now links to the transcript behind it, with its time, so the agent can read what was actually said before telling you who said what.
- each segment your journal processes from now on also gets a list of what it was about and up to eight short passages copied word for word from what was said, so a search can find a conversation by its subject or by a line someone said in it. a passage is kept only when it matches the transcript exactly.
- `solstone journal reprocess FIRST --through LAST --owed --json` reports, for each day in the range, whether the day is marked finished, the state of its daily results, how many there are, and how many are owed and why.

### Changed

- older solstone apps must update to keep syncing with your journal. minimum versions: tmux 2.0.6, linux 2.0.7, macos 2.0.15, windows 2.0.10, android 2.1.9, and ios 2.0.5 (build 107).
- your journal no longer makes separate lists of decisions or commitments, counts them in profiles, or lets you mark them complete. your morning briefing no longer tells you what you owe or what you're waiting on. activities still describe what happened and who did it, and your weekly page still includes quotations from audio in which your voice is recognized. existing records stay as written.
- for now, you can't bring back media your journal moved into your backup, or approve or decline the files it proposes to remove. while these are paused, your journal removes no media on its own, and files proposed for removal stay on your journal's computer. if your backup holds media that's no longer on that computer, keep your backup: turning it off and deleting it, or letting encrypted backup run by sol pbc end, deletes the only copy.
- a connected agent can now list what a day or a range of days holds without searching for a word, and its list of transcripts shows each one's time, can be narrowed to part of a day, and continues past its first page.
- when you ask a connected agent to remember something, it's now told to save it in your journal.
- when you import a text or markdown transcript and the journal can't find turn times in it, the import now says so, both in the command's output and on the import's page, with a link to ask us to support how your transcript marks times. the file still lands as one segment at the import's start time, each line as written.
- after midnight, your journal now waits at least ten minutes, and up to an hour, for what's still coming in from the day that just ended before it makes that day's daily results and your morning briefing. when something was still coming in at midnight, it used to start on the day straight away and make part of it again ten to fifteen minutes later.
- your morning briefing now stays as it was from noon on the morning it's for. until noon, something that arrives late for the day before, such as audio from your watch, can still change it. before, that could happen until midnight. to have it written again, run `solstone journal reprocess DAY --from-scratch` for the day before that morning. it redoes that whole day.
- `solstone journal doctor --json` and `solstone journal doctor --verbose` now list which days are still being processed, which are stuck and which it couldn't check, not only how many.

### Fixed

- security fix: agents on your network now stay disconnected while your journal's settings file is missing, unreadable or malformed. before, a file that couldn't be read could turn network access on even when you had turned it off. access resumes when the file is readable and network access is on.
- copying older media to your backup now waits when your backup hasn't passed a check yet, or its last check can't be read. before, it went ahead.
- deferred processing now starts during your chosen time window, or when all connected displays have been asleep for two minutes on mac or linux and that option is enabled. new material keeps reaching your journal while processing waits. work already running can finish after the window closes or a display wakes.
- when a screen summary runs out of room, your journal now retries it more concisely while keeping the same source material.
- your agents can now see speaker names in transcripts when the speaker is named for those sentences in your journal.
- when a connected agent searches for a person's or project's full name, the results can now include a short description and notes from the facets you shared with it. for names such as "Project Juniper", the search also finds entries that call the project "Juniper".
- starting the same connected agent repeatedly for short tasks no longer stops it with "MCP bearer session limit reached". your journal makes room by closing that connection's least recently used session. a quiet agent whose session was closed may have to reconnect.
- on mac, installing local thinking or transcription now also clears quarantine, macos's marker for downloaded files, inside the downloaded folder.
- a connected agent can now read transcripts of imported audio, and reads imported AI conversations and imported text transcripts as plain text with their times. before, imported audio couldn't be opened, and the others came back as raw data.
- a transcript your journal can't read no longer stops a connected agent from listing that day's other transcripts.
- if the model returns no text for an activity's story, your journal can now try once more through the same thinking provider.
- home now names devices with rejected uploads, even when another source is still arriving, and shows queued work held for a safety check. both link to their details in health. when status is unavailable, the last known issues stay labeled as such.
- health shows queued work held for a safety check, with the affected work, technical details and a way to get help. if live status becomes unavailable, the last check stays visible.
- the backup page and the backup offload status command now count all original media on this device, including files proposed for removal. when a media total can't be checked completely, they show the amount counted so far separately.
- when a backup action fails, the backup page now shows any guidance the tool gave on what to do next.
- your journal no longer saves a transcript or description after the media has changed or its segment has been deleted.
- the health page now shows which source on a device had uploads turned away, even when another source is still adding material. after a successful check, if device status can't be checked again, it keeps that last result and shows when it was checked.
- backup commands now report when media offload couldn't finish, even if some files were marked for removal first. the backup page shows the latest offload and verification results separately from the last completed run.
- moving a segment now stops if another operation is changing either its current directory or the directory it would move to. try the move again once that operation finishes.
- a week your journal makes after you've deleted every segment of a conversation now leaves that conversation's words out of "said by you". before, they could still appear there.
- `solstone call health pipeline --day DAY` now says when it couldn't read a day's processing record, as `scan_failed` with a reason. before, on a day with a very large record, it said the day's recordings hadn't been processed.
- on the entities page, when your journal refuses something you asked for, such as a merge or a restore, it now says why, for example that one side of a merge is blocked. before, it often said only "Entity request refused".
- when your journal can't use what the model wrote for an activity's story, such as a story with nothing in it, the health page now says so. the activity is still left without a story; before, nothing said so.
- the description of what was on your screen during a segment now shows in your search as soon as that segment is processed. before, it waited for the journal's daily search update, so the health page said search was catching up all day.

## [2.0.40] - 2026-10-10

### Changed

- on windows, this release brings everything in [2.0.39](https://solstone.app/releases#v2.0.39) that applies to windows. 2.0.39 wasn't released for windows.
- on mac and linux, nothing changes from 2.0.39.

## [2.0.39] - 2026-10-10

### Changed

- if you keep your encrypted backup in storage sol pbc runs for you, it no longer carries your computer's name or your username on it. the small files that unlock your backup used to include both, readable without your key. they now say "solstone" instead. a backup you already have changes over at its next daily backup cleanup, and there's nothing for you to do.
- agents connected to your journal now get guidance on how to search it: a few keywords rather than a sentence, how to write a date, where the things you committed to are kept, and to say so when nothing matched. this helps agents that don't have the solstone skill, such as ChatGPT.
- when an agent looks up a person or project, it now gets what your journal has noted about them in the facet the agent found them in, and the last day they came up there, not only the name.
- when an agent searches for a keyword of at least four characters that matches nothing on its own, such as "commit", it now also finds longer words that start with it, such as "commitment".
- the agents app's ChatGPT steps now name the exact place to add your journal on chatgpt.com, and say that a journal added in ChatGPT's desktop app settings works only in Codex.
- importing a text or markdown transcript now takes each turn's time, speaker and words from the file when it marks its turns in one of three ways, with times written to the second: headings counted from the start, such as `## 00:05:12`, followed by `**Ana Lima:** …`; `[00:05:12] Ana Lima: …`; or `Ana Lima (14:05:12)` with the words after it. in the last two, if the first time is under an hour, every time counts from the import's start time; otherwise each is read as a time of day. any other text file lands as one segment at its start time, each line as written. before, a model could change the times, speakers and words.

### Fixed

- on mac and linux, encrypted backup to storage sol pbc runs for you works again. since 2.0.38, no backup there finished. your backups resume on their own after this update, and everything backed up before 2.0.38 is still there.
- on windows, a journal saved inside the journal's program folder now refuses to start, because reinstalling or uninstalling removes that folder. the message it shows walks you through moving it.
- on windows, installing the local model now stops before downloading if the GPU has less than 6 GB of memory or its memory cannot be checked. a new setup leaves thinking for you to choose on those computers. the thinking page now explains why an install failed, or why the local model couldn't start for lack of GPU memory.
- if you turn on solstone.me or your private network before finishing in the services portal, your journal now finishes turning it on by itself once you do. for your private network, finish there within the hour. before, you had to come back, turn it on again and approve it a second time.
- when you name someone else's voice, or correct who said a line, the activities your journal already wrote from those conversations now show that person in place of "Speaker 2", as long as that speaker's named lines all name the same person.
- if, in the past week, your journal wrote commitments or decisions as yours before it had marked which person is you, they now count as yours, including in your morning briefing. commitments and decisions from older days, or from meetings, stay as they were written.
- in a new meeting, someone who introduces themselves, such as "my name is Dana", is listed as attending even before their voice has a name. before, they were listed only as mentioned.
- if your own lines read "unknown voice" because something in your journal that isn't a person had been marked as you, your journal no longer counts that mark. the next time it starts, it marks you when exactly one person in your journal has the name in your settings, so your voice can then be set up and your lines can show you.
- on windows, installing the local model from the thinking page works again. in 2.0.38 it stopped almost as soon as it started and the page said "local setup didn't finish". if that happened to you, choose "try setup again" on the thinking page.
- on windows, `solstone journal service logs` now shows the journal's recent output, as on mac and linux.
- on windows, when a local model install ends partway, the thinking page now says "installation stopped" instead of still showing "setting up".
- on a new journal, `solstone journal setup` no longer warns "the journal response couldn't be read." it now says to choose "install local model" on the thinking page once you've created your journal.
- `solstone journal setup` now runs its readiness checks against the journal folder you chose, not one you used before or the default one.
- on linux, the GPU permissions hint in `solstone journal check` told you to run `sol check` again, which no longer exists. it now names `solstone journal check`, and so does the readout's title.
- when an agent searches your journal by date, a date written as 2026-10-05 now finds the same entries as 20261005. before, it found nothing. a date that isn't a real day is now refused, so the agent can correct it, instead of quietly matching nothing.
- when an agent searches your journal with a whole sentence and no entry has every word, it now gets entries that match some of the words, and the response says so. before, it got nothing.
- if your journal restarted while it was downloading the local thinking model or the transcription model, it no longer says the download is still going when nothing is downloading.
- if your agents couldn't recall the notes they saved in your journal, or entity search wasn't available, both now work once everyday use has brought search up to date with your journal. before, they waited for a full rebuild of search, which everyday use never does.

## [2.0.38] - 2026-10-09

### Added

- `solstone journal indexer status` shows how far search is behind your journal, without changing either.

### Changed

- on windows, setup's refusal message and the [windows removal steps](https://github.com/solpbc/solstone-journal/blob/main/INSTALL.md#uninstall-on-windows) now say to move a journal kept inside the program folder before reinstalling or uninstalling, because either one deletes that folder, journal included. the steps explain how to remove its old background registration and select the moved journal again.
- on linux, the journal now needs glibc 2.34 or newer with the GCC 11 C++ runtime, such as Ubuntu 22.04, Debian 12, RHEL 9, Fedora 35 or newer releases of each. local transcription also needs the GCC 12 C++ runtime, which RHEL 9 and Fedora 35 don't include.
- the thinking page now says when confidential processing is no longer active for your sign-in, and how to get it back.
- on windows, the thinking page now offers confidential processing, as on mac and linux. before sending anything, your journal checks the service's hardware, and sends nothing if it can't verify it.
- before your journal sends anything to confidential processing, it now also checks most of the boot measurements the service's machine reports, one by one, against their published values, and sends nothing to a machine where any one doesn't match.
- on mac and linux, your journal no longer downloads tools the first time you use encrypted backup, confidential processing or sound tagging. those tools now come inside the journal package, as the sound-tagging model now does on windows, and your journal checks each one against the package's own record before using it.
- segments from your phone that hold only location now show in transcripts, so you can delete them like any other segment. the delete dialog now says when a segment holds location.
- the health page now checks search against your journal: it says when search is up to date, when it's catching up and by how many changes, and when it has stopped updating. `solstone call health` no longer calls search stale just because it hasn't changed in a week, and `solstone journal doctor` checks search too.
- `solstone journal indexer --rescan-full` now ends with an error when something couldn't be added to search.
- the encrypted backup screen now says up front that restoring takes two things: your recovery key, and either your storage details or a sign-in to the services portal. restoring from storage sol pbc runs now points you to the services portal.
- your journal now writes an activity once it has ended and nothing new has arrived for it for at least five minutes, so activities from every source except imports appear later than before. an activity written since this update can grow when more of it arrives, and its story is then written again, which means more requests to your thinking provider.
- devices paired with your journal now also get the address you chose for your journal when they check its current addresses. while your journal is closed to devices on your network, it no longer gives them addresses it can't be reached at.

### Fixed

- audio from your watch that lands in your journal late or out of order now joins the activity it belongs to far more often. before, some of it could still be left out of every activity. activities from before this update stay as they are.
- on a journal that had never paired a device or turned on another service, turning on confidential processing no longer stops at "confidential processing couldn't be turned on".
- on mac and linux, "install local model" on the thinking page no longer says "local setup didn't start" when a local model is already installed.
- on linux, if you installed local transcription before, your journal now installs what it needs when an update changes it. before, transcription could stop until you installed it again.

## [2.0.37] - 2026-10-08

### Changed

- on windows, this release brings everything in [2.0.36](https://solstone.app/releases#v2.0.36) that applies to windows. 2.0.36 wasn't released for windows.
- on mac and linux, nothing changes from 2.0.36.

## [2.0.36] - 2026-10-08

### Added

- until a device is paired, the thinking page links to where you pair one. setup ends on that page, so you see the link as soon as your journal is set up.
- your week now shows things you said, word for word, under "said by you": up to three a day, taken only from conversations where your journal recognized your voice, each with a link to where you said it. you can leave one out of the page, as with a memory.

### Changed

- on windows, setup requires your journal to be outside the program folder. if your journal is already there, follow the [windows removal steps](https://github.com/solpbc/solstone-journal/blob/main/INSTALL.md#uninstall-on-windows) to remove its old background registration, move the whole journal folder and select its new location before reinstalling or uninstalling.
- uninstall cleanup now removes more files outside your journal on linux, mac and windows. it keeps your journal's setup record and removes unedited copies of the solstone skill.
- each time your journal starts, on mac and linux, it replaces existing copies of the solstone skill with its current one, including copies you edited.

### Fixed

- if your journal thinks on this computer and you installed its local model before, it now installs what local thinking needs on its own when an update changes it, on mac, linux and windows. since 2.0.34, on mac and linux, an update could stop your journal's thinking, and home said "processing needs a setup" until you installed the local model again. you can cancel the download on the thinking page, and it stays cancelled until you install again.
- when your screen stayed the same at the start of a stretch but changed later, your journal could skip writing about that stretch. it now uses those later changes too.
- a link to the devices section of the network page now opens the page at that section. before, it could open at the top.
- on windows, the network page now tells you when Windows Defender Firewall has kept a Block rule for "journal" after you chose Cancel, and how an administrator can remove it. opening your journal to the network alone couldn't get past that rule.
- the date on each card on the entities page is now the last day its name came up in your journal. before, a card could show the day it was added to your journal or last changed, so after an import every card could say "Today".
- on a mac, the solstone skill points your agent at the `solstone` command inside the journal app. before, the skill told your agent solstone wasn't installed.
- setup and `solstone skills install` on mac and linux no longer create a folder for an agent you haven't set up.
- some weeks wouldn't open, and their card on home said they couldn't be read. they open now.
- when a page in your journal can't load because the connection dropped or took too long, the page now shows its own message instead of the browser's wording, like "Load failed". on the curation page, "show more" now says when the next suggestions didn't load. before, it went quiet.
- on the entities page, if no one is marked "you" yet, your journal now marks at most one new person whose name matches yours.
- the agents page now says a browser-paired agent can read for at most 30 days after pairing, or until you disconnect it, and that turning solstone.me back on reuses your certificate only while the one you have is still good.
- when your phone lost its connection partway through sending, home said your phone "isn't reaching your journal" until something new from it went into your journal, sometimes all night. what was cut off still goes into your journal when your phone tries again, so home no longer shows that line for it.
- `solstone journal doctor` no longer warns that a device "had requests turned away" when the last time was more than a week ago.

## [2.0.35] - 2026-10-07

### Changed

- your journal's pages now arrive compressed, so they load faster when you open your journal from another device. a large curation list, for example, arrives at about a tenth of its size.
- your journal now sends newer Gemini models the thinking setting Google asks for, and your saved thinking choice stays as it was.

### Fixed

- the curation page now loads its long lists 50 suggestions at a time, with "show more" for the next 50, so it no longer waits on thousands of suggestions. if your journal stops answering while it loads, the page now stops after a minute and offers "try again" instead of loading forever.
- if you couldn't find the developer mode setting the agents app told you to turn on for ChatGPT, the connect steps now say to add your journal's address as a custom MCP server.
- your morning briefing now includes what you owe and what you're waiting on, with how long older items have been open. since 2.0.33, the briefing your journal makes on its own each morning could leave them out or list them without their age.
- on windows, `solstone journal setup --clean-uninstall` now finishes and removes your journal's background task. before, it stopped responding and left the background task running. your journal itself is never removed.

## [2.0.34] - 2026-10-06

### Added

- you can run search classification updates in small batches from the command line with `solstone journal indexer classifications --apply`, with progress reported after each batch.
- in the body app, each Strava workout now lists everything else Strava exported for it, like your description, private notes, gear and weather, under "more from Strava".

### Changed

- your Strava workouts now turn up in search and when your agents read your journal, including the description and private notes Strava exported for each. your journal's own thinking now includes workouts from the past seven days, and a large import doesn't start thinking over years of past days.
- the health page now shows search updates that could not finish and whether search classification is still incomplete.
- when you name a voice with "everywhere this voice appears", the name now goes only on the segments where that voice closely matches, plus the segment you named it from. in segments where the match is weaker, that voice's sentences read "probably" and the name instead, so you can check them yourself.
- the body app now shows only what your journal holds: the values your sources recorded, with where each came from, and counts, ranges and dates. it no longer works out its own averages, 90-day medians or a "strongest" contributor, and each section is named for the data it holds. the trends page is now called "daily values" and shows each day's own value instead of weekly medians. what your agents read from the body app follows the same rule.

### Fixed

- security fix: with confidential processing on, your journal now checks who signed the firmware the service's computer starts from, and only uses the service when that signer is the one your journal accepts. before, your journal checked the service's hardware and that its computer booted the exact image we pinned, but not who signed that firmware, so firmware someone else signed could have reported that boot falsely.
- search now tries to include saved thinking results even when a later step fails. changing a segment's facets also refreshes the search classification of its saved results.
- workouts from a Strava download now show at their real start time. before, they could land hours off, and an evening workout could land on the wrong day. import your download again and your earlier workouts move to the right time; a workout you deleted stays deleted.

## [2.0.33] - 2026-10-05

### Added

- on windows, open journal from Start to set up your journal, see its mark, start or stop it, and manage updates and paired devices.
- your agents can now save notes in your journal and recall the notes saved through their own connection, even when you haven't given that connection permission to read anything else. other journal tools keep the permissions you chose in agents.
- you can bring in your workouts from a Strava download on the import page. only the list of your workouts is read, and the download itself isn't kept after the import. each workout shows in the body app, where you can delete it, and you can delete a whole Strava import from its page.

### Changed

- when you unpair a device on the network page, your journal now tells you that anything still waiting on it goes to the journal you pair it with next.

### Fixed

- on windows, the thinking and health pages could keep saying "brain record missing" while your local model was working. they now check the model and show its health.
- importing the same chat, calendar, or notes export again no longer brings back a segment you deleted.
- if a device sent a segment again while you were deleting it, it could end up back in your journal. it now stays deleted.
- the content tab on the import page could keep showing the title and preview of a conversation, note, or document you had deleted any part of. it's now left off.
- on windows, your own hostname can now get past the DNS check, which was looking for a file used on mac and linux. it uses the DNS servers configured on your PC.
- deferred follow-ups stay open, dropped follow-ups are marked dropped, and an earlier completion no longer closes later work.
- your morning briefing includes what you owe and what you're waiting on, with the age of older open items. activities you've hidden stay out of pulse summaries.
- deleting the newest segments an import added no longer stops later imports of that source from finishing.
- on windows, material that arrived late for an earlier day, like what a device was still holding when you paired it again, could be left out of that day's daily results. your journal on windows now brings a day's daily results up to date when something new arrives for it, whatever day it's from, as it does on mac and linux.
- when you merged another journal's archive into yours, material from one of your sources could be left out if your journal already had different material from that source at the same moment, and the merge was marked incomplete. your journal now keeps it alongside what's there when it can find a free place for it, the way it does when a device sends material for a moment it already holds.
- Apple Health workouts showed no distance or energy in the body app; now they do, including for imports already in your journal.
- on windows, importing an unzipped Apple Health export folder from the command line could fail when you'd chosen to keep a complete copy of the export in your journal. it now works.

## [2.0.32] - 2026-10-04

### Added

- on windows, your agents can now reach your journal at a public hostname you own, as they can on mac and linux; your OpenSSH forward goes to a local address, `127.0.0.1:7661`, and the agents app shows the command for it. requests stay encrypted until your journal opens them, as long as your route only passes the bytes through; anything that opens them first can read what your agent reads and reuse its access to reach your journal.

### Changed

- you're no longer asked to name your journal. paired devices and `solstone status` show its mark's two words, and the network page no longer calls your journal "home".
- on windows, the thinking page no longer offers to turn on confidential processing, because your journal can't check the service's hardware there yet. it now says confidential processing isn't on windows yet, and so do the home page and the health page, which said processing needed attention. if you already turned it on, you can still turn it off on the thinking page. either way, nothing is sent to confidential processing.
- when activities from two of your sources land in the same facet at the same time, the home page now says where each one came from if your journal can tell, for example "from your watch".
- when your journal has a meeting's audio, something in that meeting's story written as yours now reads "unknown" unless it quotes your own words from that meeting, from a line your journal recognized as your voice. your morning briefing now works first from your own follow-ups and decisions that quote what you said.
- `solstone call profile full` now marks a commitment or decision "said by you" when it quotes a line your journal recognized as your voice, and lists those first among open commitments and decisions. `solstone call profile item` marks it too. commitments and decisions saved before this release don't carry the mark.

### Fixed

- reprocessing older material, or receiving it late, could end an activity still underway or keep it open after an hour of quiet. older material now leaves the current activity's start and end alone.
- when material from your phone or watch landed in your journal out of order, one activity could show up as several, and late material could be left out of every activity. your journal now waits a while for earlier material, and anything later joins the activity underway it belongs to or goes into a new one, unless it falls inside one already saved.
- when two of your sources had material from the same moment, an activity's story could be written from the other source's material. a new activity's story now comes only from its own source's material.
- when two of your sources started the same kind of activity in the same facet at the same moment, your journal kept only one of them. from this release on, it keeps both.
- in the story of a meeting, message or email, reading an email, an inbox, an invitation or a settings page could be written as something you owe, finished or decided. your journal now asks for the story to count a message or choice on screen as yours only when you sent or submitted it.
- retrying processing for part of an earlier day could add an extra activity for the middle of one already in your journal. it now uses the surrounding activity boundaries.
- when activities ended together and the journal stopped while writing the first one's story, the ones after it could be left out of your journal. every ended activity is now saved before any story is written, and an unfinished story is picked up again on its own.
- if something new arrived just as an hour of quiet ended the activity before it, the activity it started could be lost, or it could be left out of the activity it continued. ending the quiet activity and thinking through what arrived now happen one at a time.

## [2.0.31] - 2026-10-03

### Added

- on windows, you can now turn on solstone.me in the agents app, so agents anywhere, like Claude on the web, can reach your journal at its own address, the same way they do on mac and linux, and the agents app is still where you choose what each one may see. your own hostname isn't available on windows yet.

### Changed

- command-line help and install instructions now use `solstone journal`, such as `solstone journal setup`. `journal` still runs the same commands.

### Fixed

- if the journal stopped partway through processing a segment, for example when it quit or shut down unexpectedly, a temporary copy of that segment's audio could stay behind in your computer's temporary folder. the journal now removes these leftovers on its own.
- on windows, a request to the local model or your own endpoint could fail when another one got its turn at that same moment. it now waits its turn.
- something from your phone or watch could end an activity you were in the middle of on your computer, so one activity showed up as two, or it could carry an activity across a break. each source's activities now start and end on their own.
- with "agents on your network" on, the network page and `solstone call link local-network status` and `open` said turning it off would close your journal to devices on your network, even when your journal would have stayed open to them without it. they now say that only when "agents on your network" is what keeps it open.
- when a backlog from your phone or watch landed in your journal all at once, the journal could think through each part of it two or three times. it now thinks through each part once, unless something new arrived for it in between.

## [2.0.30] - 2026-10-03

### Added

- `journal reprocess DAY --unit TALENT` resets one failed daily unit for its next eligible run. When that unit has a facet, add `--facet FACET`. It does not redo the day.
- run `journal about` or `solstone about` to see the journal's version, operating system and architecture.
- every `journal` command now also runs as `solstone journal`, for example `solstone journal setup` or `solstone journal think`. `journal` keeps working as a shorter name for the same commands.

### Changed

- on windows, `journal doctor` spends less time waiting for status updates.
- the version line in status details now links to journal update instructions, including when the version is unknown.
- `solstone import` no longer accepts `--deterministic-only`. in 2.x it had no effect on an import. a script that still passes it now stops with an error; drop the flag. `journal importer --deterministic-only` still works, and its help now says what it does: a file with no readable date is skipped instead of failing.

### Fixed

- security fix: with confidential processing on, your journal now checks whether each GPU certificate sent for confidential processing has been withdrawn, using the certificate that actually issued it. before, an extra certificate slipped in among them could point that check at the wrong certificate. none of your journal data is known to have been exposed.
- a daily review could stop before finishing when another day changed its merge suggestions, or the calendar changed. It can now recover. After two of these conflicts in a local day, it can retry on a later eligible run. Conflicts involving a recorded change still need attention. `journal doctor` offers a one-unit reset when it is safe.
- a day's processing could stop when this computer briefly ran out of capacity. It now retries that step once. A successful retry lets daily processing continue without repeating successful steps. Both attempt logs stay.
- on windows, a PDF or an image you add on the import page now imports. before, the import failed.
- after a PDF import failed without making a transcript, adding the same file again could skip it as already imported. adding it again now creates the transcript.

## [2.0.29] - 2026-10-02

### Added

- thinking › your own model can now use ChatGPT, signed in with your own ChatGPT account, so there's no key to paste. pick one of your ChatGPT models after you sign in. your computer talks to OpenAI directly, and OpenAI sees the parts of your journal that processing uses. if a usage limit is reached, thinking says so, and "Manage usage" opens your ChatGPT settings. your journal never switches to another provider on its own.

### Changed

- confidential processing no longer downloads the files used to check the hardware before each request.
- with confidential processing on, describing your screen, importing text and importing documents with many pages now go faster. your journal now reuses a verified connection while it works through one video, text or document, instead of opening a new one for every step. every connection is still checked before anything is sent over it.
- the list of journal apps now opens as a panel down the left side, next to the menu, in a wide window. in a narrow window it rises from the bottom, above the menu. before, it opened in the middle of the screen.
- your journal now asks for each activity's story to say who did, owes, closed or decided each item in it: you, your agent, someone by name, or unknown, and to count a decision only when someone decided, not a suggestion, a question, a draft or a form option nobody submitted. you no longer appear among the people in your activities. activities that end after you update get this; earlier ones stay as they are.

### Fixed

- on windows, setup now finishes on older pcs that could stop while checking the journal's installed files. your journal also does less work to check its files when processing your audio.
- importing two PDFs at the same time could replace one PDF's original or transcript in your journal. both now keep their own.
- adding two different files with the same time could replace the first import's details. each now has its own import entry in your journal.
- when your journal couldn't describe a photo, it left no failure result. it now keeps the failure result, so health can show what happened.
- when your thinking provider is OpenAI with your own key, your journal now asks OpenAI not to keep the responses it generates. before, OpenAI kept each one for at least 30 days by default. a provider you reach through your own endpoint is unchanged.
- on windows, your journal couldn't write screen descriptions or describe your images. each run stopped about three seconds in and failed. those runs now go ahead.
- importing a video, such as an .mp4, .mov or .webm file, now transcribes its sound, the same as importing an audio file. before, the import showed "failed" and no transcript was made. some videos still can't be imported, such as a .mov with uncompressed sound, and show "failed".
- an import that takes a while to transcribe now shows "completed" once its transcript is ready, including an import from before this update. before, it showed "import unconfirmed" and "this import couldn't be confirmed as finished", and kept showing them after the transcript was ready.
- a facet's entity review for a day could stop without finishing when other steps changed the merge suggestions it started from, for example when your journal redid past days after an update. it now starts over from the merge suggestions as they are then, which is one more request to your thinking provider, instead of retrying the same result.
- going to `/app/agents` without a slash at the end now opens agents. before, it showed a bare "Not Found" page.
- on the settings page, in import history and in the entities list, the text no longer touches the edge of its panel, and settings now sits in the middle of a wide window instead of off to the left.
- drop-down lists, buttons and other controls now use the same typeface and size as the rest of the page. on the network page, the "pair a device" button above your devices now looks like the page's other buttons.
- on the network page, "use a different address" showed two arrows. it now shows one.
- small labels on a light orange background, such as the step numbers on import and the date-range chip on an entity, are now dark text, which is easier to read.

## [2.0.28] - 2026-10-01

### Added

- agents now lists ChatGPT, Gemini CLI and Grok Build, with steps for adding your journal.
- your weekly reflection now has its own page, your week, opened from its card on home. it shows a memory from each day that has one, word for word from the next morning's briefing, each with a link to its source, and marks which days are on it and which couldn't be read. you can leave a memory out of the page, and undo it; the memory stays in your journal. search results for a week open its page.
- thinking › your own model has a new tuning section. turn on its thinking setting to let the model think longer before it answers, with a thinking budget of 8k, 16k or 32k tokens. on your own endpoint, turning it on leaves room for a model that thinks on its own, since processing doesn't turn thinking on or off there.
- on your transcripts page, you can now name a voice once. pick a person on a "voice 12" line with "everywhere this voice appears" checked, and that voice's sentences with no name take that person's name, in every conversation. names already given stay as they are, and the rest of that voice, now and later, reads "probably" and the name. there's no undo.
- `journal reprocess FIRST --through LAST --owed` lists the daily processing your journal still owes for those days, and why, without changing anything.
- on your transcripts page, an unnamed sentence your journal matched to a voice now shows its voice, such as "voice 12", in place of "unknown voice". the same voice keeps its number across conversations. a voice you named on the speakers page reads "probably" and the name. a number can change when your journal later merges two voices into one.
- when your week is ready, each phone with notifications turned on now gets one notification, "your week is ready", between 9 in the morning and 9 at night in your home timezone. tapping it opens your week. it never shows anything from your week.
- on your transcripts page, a day with recordings from a phone or computer set to a timezone other than your home timezone now says so under the day, such as "some of this day's times are on New York time". those recordings' times are on that device's clock. older recordings don't carry their timezone, so they never show this line.

### Changed

- on windows, your journal now starts closed to devices on your network, so windows no longer asks whether journal can use the network when it first starts. if you already paired a device from somewhere other than this computer, or turned on "agents on your network" in agents, your journal stays open to devices on your network. the solstone app on the same computer still pairs: choose "pair a device" on the network page, then "pair the solstone app on this computer". another device can still pair through the relay, once your private network is on. to pair a phone or another computer over your own network, choose "open to devices on your network" on the network page, or run `solstone call link local-network open`. windows asks then if it hasn't asked before, and on a standard account an administrator has to allow it.
- `journal setup` and `journal up` now end by telling you where to open your journal in your browser, such as http://localhost:5015. the rest of setup happens there, pairing a phone included.
- `solstone activities create --source cogitate` now turns down that source. use `--source user`, or leave `--source` out, to add an activity. activities already marked `cogitate` keep their source and can still be read and edited.
- under thinking › your own model, the GPT choice now says it connects to OpenAI itself. for another OpenAI-compatible provider, it points you to your own endpoint.
- a morning briefing from an earlier day now stays as it was. before, an update that changed how briefings are written, an edited facet or a different model could rewrite past briefings. to have a past one written again, run `journal reprocess DAY --from-scratch` for the day before that morning. it redoes that whole day.
- when an update changes how your journal writes its daily results, or you edit a facet or choose a different model, your journal now redoes only today and the seven days before it, apart from morning briefings. older days keep what they have. they're redone only when something new arrives for that day, or when you ask with `journal reprocess DAY --from-scratch`.
- your journal's pages now show days and times in the home timezone in your settings, even when you open it from a phone or computer in another zone. when that device's clock reads differently, the page names your home timezone once, such as "Tokyo time" beside the day. before, each page used the zone of the browser you opened it in, so its "today" could be a different day from your journal's.
- if your journal thinks with your own model, through a GPT, Claude or Gemini key, your journal now asks it to think as little as that model allows. a model that thinks by default could spend a whole reply thinking and hand back nothing.
- when your own endpoint doesn't say how much text it can take at once, your journal now plans for 32,768 tokens and trims what it sends from a long day to fit, the same way it does when the endpoint says. before, a long day could be turned away. you don't need to set `served_context_window` for this.
- each part of your journal's thinking now has its own reply limit, measured on the local model, and no model you choose raises it. `max_output_tokens` under `talent_overrides` in your journal's settings no longer changes it, and your journal ignores it if you added it.

### Fixed

- security fix: text in your journal, including text an agent wrote, could contain a working form. one click on a button in it could point your journal's local thinking at someone else's server, so later thinking could send what it reads from your journal there. your journal's pages no longer show forms or buttons from that text, and your journal now turns away a change sent by a form, apart from file uploads. a checklist in that text now shows ☐ and ☑ in place of checkboxes. if your journal thinks with the local model or your own endpoint, check the endpoint URL under thinking › your own model: it should be empty, or the one you set.
- connecting Codex to your journal could stop before the page where you choose what it may see.
- on windows, setup now waits longer for its checks to finish before reporting a timeout.
- fixes a certificate issue that blocked some agents from connecting on your network.
- on windows, when the local thinking model isn't set up yet, your journal's status now says to choose "install local model" on the thinking page, where that button sets it up. before, it named a terminal command.
- if your journal thinks with your own Claude key, it now gives Claude the shape an answer must take, as it already did for GPT and Gemini. before, Claude was only told the shape in words, and Claude Haiku 4.5 answered in a form your journal couldn't read, so that part of its thinking failed.
- the thinking check now asks your model for a reply without asking it to use tools. before, a model that could write the replies your journal needed could still fail that check because it could not use tools.
- on the transcripts page, screen readers ran a speaker's name straight into its description. they now pause between the two.
- if you use your own endpoint, the thinking check and your weekly reflection asked it for the local model by name, not the model you set. an endpoint that checks the name, such as a hosted provider's, turned those requests away, so thinking showed that processing needs attention. your journal now always asks for the model you set.
- when your own endpoint turns down your key, thinking now says the key is the problem, as it already does for an OpenAI, Anthropic or Google key. if the endpoint needs a key and you haven't set one, thinking says the key is missing. before, it said the endpoint's reply couldn't be used.
- when your AI provider turns down your key, your journal's health and stats pages now say so and point you to thinking. before, they said the provider was unreachable, or that a processing step kept failing.
- the thinking status your journal prints, such as after `journal thinking set-lane`, said your own endpoint couldn't be reached when its address was a name, such as a hosted provider's address or `mybox.local`. it now says that only when it can't connect to that address.
- after your journal finished a past day, it could process that same day again and again overnight, finding nothing new and re-reading your whole journal each time. it now processes the day once, and a run that finds nothing new no longer re-reads your whole journal.
- every night your journal rewrote the morning briefings of the eight days before the day that had just ended. it now leaves them as they are.
- if your first install into a folder that already existed, such as `~/.local`, stopped partway, for example because you pressed Ctrl-C or closed the terminal while it unpacked, running the same `install.sh` command again could refuse with `route-unknown` and tell you to run `journal setup`, which wasn't installed yet. the same command now clears what the stopped install left behind and installs the journal.
- during a first install with `install.sh`, if the folder for your journal already held a journal, setup stopped and told you to run `journal setup --accept-existing-journal`, which wasn't installed yet. it now names the full path of the `journal` command it just unpacked, so the command runs as shown, and says to run the same `install.sh` command again after it.
- source links in your journal now take you to where they came from: the moment in your transcripts, the newsletter, or the run in thinking. a link in a "needs attention" item on your morning briefing now works as a link, not bracketed text. when a source can't be opened, a page says why. before, most of these links did nothing.
- home could show "Couldn't load pulse" in place of your day when your morning briefing's first line was long and had a long dash, an accented letter or a similar character where home shortens it. it now shows your day.
- stats, thinking, agents and entities now go by your home timezone for "today" and each day, like the rest of your journal. when your home timezone differed from your computer's, they could put a run, a token count or an agent's request under a different day. what's already filed under a day stays there.
- the `solstone` command, `journal reprocess` and the reprocess button on health now go by your home timezone for "today", like the rest of your journal. when your home timezone differed from your computer's, `solstone activities` and `solstone health pipeline` could look up a different day from your journal's today, and reprocess could turn away a finished day or start on one that wasn't over. the times `journal talent logs` and `journal talent log` print, the time shown beside your morning briefing, and the time an import shows for a file you imported after this update now read in your home timezone too.
- an empty reply no longer counts as a result. before, a reply that ran out of room with nothing written could be kept as done. when the model used the whole reply thinking, your journal's health page now says so.
- if the model behind your own endpoint writes out its thinking between `<think>` tags, that thinking no longer ends up in your journal.
- importing a transcript file with the local model now splits it into segments. before, the local model turned the request away, and your journal saved the whole file as one segment while reporting the import complete.
- on windows, stopping the journal now finishes well inside its 30-second limit, including the first time after you sign in to windows, so `journal service restart` starts your journal again and `journal service uninstall` removes the journal's background task. before, a stop could take longer, and both ended before finishing. 2.0.27 said this was fixed, but it could still happen.
- in settings, a facet's activities include planned kinds, such as call, deadline and appointment, and they described themselves with the name of an internal file. they now say the "upcoming schedule" run adds them from plans in what your journal holds for that day. in thinking, a run that timed out or was cancelled also named internal parts of your journal in its details. it now says what happened to that run.

## [2.0.27] - 2026-09-30

### Added

- the agents app now follows an agent's connection while you set it up. after you make a pairing code, it names the next step for the agent you pick, such as Tiles, Claude Code, Codex or Claude. once the agent connects, the same window says which agent it is, how it reaches your journal and what it may see, then lists each request it makes as it arrives, without a reload. if the code expires, is replaced or is entered wrong too many times, the window says so and offers a new one.
- you can close a commitment on a person's profile: `solstone call profile close <id> --note "..."` marks it closed, as done. add `--dropped` to mark it dropped instead. it then stops counting as open. before, a commitment stayed open until a later story happened to say it was done. `solstone call profile item <id>` shows whether a commitment is open, closed or dropped, and `--dry-run` shows what a close would change.
- when a segment comes from a phone or computer that was in a different time zone from the home timezone in your settings, your transcripts page now names that zone beside the segment's times, such as "Tokyo time". with no home timezone set, that's the time zone of the computer running your journal. segments show their zone once the app they came from reports one. segments from before then show none.

### Changed

- the agents app now says how solstone.me protects what passes between your agents and your journal: your journal holds its own private key, the relay passes along encrypted bytes it can't read, and sol pbc sees that there was an encrypted connection. the details, including what whoever controls the solstone.me name could still do, are under "how this is protected".
- the home timezone in your settings now decides what "today" is across your journal: the daily summary, scheduled tasks, home, the health page, search, imports and the transcripts page. with none set, your journal uses the time zone of the computer running it.

### Fixed

- on the transcripts page, going back after opening a segment left the transcripts page instead of returning to the segment before it. back now returns to the previous segment, and then to the day.
- west of UTC, an activity still going in the evening could be ended as if the day were over. it now goes by your time zone.
- calendar events with no time zone, and all-day events, could be imported a day off. they now go by your time zone.
- on days across a daylight-saving change, some times on home and the health page were an hour off. they're now right on both sides of the change.
- settings saved any value as the home timezone, including a misspelled one. it now takes only a real time zone name, such as America/Denver.
- if a segment couldn't be loaded, the transcripts page could show it as having no transcript. it now shows a loading error.
- a stuck day's reason could hide the instruction to re-import damaged media, or say to retry a processing step while repair had stalled. health and stats now show the damaged-media or stalled-repair message, and keep an automatic retry's wait message when another step also failed.
- when health couldn't read the folder from a journal run's check-in, it showed empty brackets after the run's name. it now leaves those brackets out.
- several speakers-page errors began with a capital letter. they now use lowercase like the rest of the page.
- segments stored directly under a day folder can now be removed or processed again from the transcripts page.
- after a journal archive import sets people aside for review, its details now list their names and where to find them. the list used to stay empty.

- on your journal's page for connecting an agent, sending the code without choosing what the agent may see showed only an error, with no way back to the form. your browser now asks you to choose first. if something is still missing, the page comes back with your choices kept, and the same code still works.
- on windows, stopping the journal could run past its deadline, leaving `journal service restart` with the journal off or `journal service uninstall` with its background task still registered. restart and uninstall now finish after the journal stops.
- when turning on confidential processing didn't finish, its setup page said why twice. it now says it once, just above the button to turn it on again.
- after an import finished, its progress could keep showing it as still going for up to ten minutes, and the import detail page until you reloaded. both now show how the import went as soon as it ends.
- on a mac, the journal app didn't keep your journal's own warnings and errors, so they never reached a log you could read. they now stay in your journal with its other logs, where `journal health logs` and `journal service logs` show them.
- `journal health logs` left out your journal's own warnings and errors, and `--since` only looked at today. the command now shows them, and `--since 2d` reaches back two days.
- on a journal started on 2.0 or later, adding a person with the name you gave at setup didn't mark them as you, so setting up your voice said your owner identity needed attention. your journal now marks that person as you, when they're added or, if they're already in your journal, the next time it starts. if more than one person already in your journal matches your name, your preferred name or an alias, none of them is marked.
- on a journal started on 2.0 or later, setting up your voice never found a voice to offer as yours, because transcribed audio didn't add voices to the list it chooses from. audio transcribed from now on adds them, and your journal also adds the voices in audio transcribed before this update, a little each day until it has caught up.
- after you confirmed your voice, the speakers page said it appears in 0 places. it now shows how many places it appeared in when you confirmed it.
- on a journal upgraded from 1.x, setting up your voice could stop with "that speaker command didn't finish." it now skips the older voice data it can't use.
- if the person a journal archive named as its owner was set aside as staged instead of added, the import page didn't warn that the other journal names a different owner. it now does, and says that person wasn't added.
- filtering the speakers page by a person showed an id instead of their name. it now shows their name.
- some segments opened empty on the transcripts page, as if they had no transcript. they now open with their transcript, audio and images.
- the health page counted a journal run that stopped checking in, such as an earlier run that didn't shut down cleanly or one on another computer, as a service that needs attention. it now shows on its own line, under its own name, once no service needs attention.
- the stats page could give a stuck day a different reason than the health page. both now give the same reason.
- an image or PDF import started from the import page that ran past 10 minutes showed as stalled while it was still running. it now shows as running until it finishes, with how long it has been going.

### Removed

- your journal no longer builds a weekly profile of you, and the morning briefing no longer reads one. a profile your journal already wrote stays in your journal, untouched, and nothing reads it.
- your journal no longer asks a model for a health summary every 30 minutes. that summary never reached home, which reads your journal's health directly, so home looks the same and the model does less work.
- `journal identity`, `journal engage` and `solstone call sol` are gone, and a script or agent that runs one now gets a usage error. `journal health` shows how your journal is doing, and home shows the morning briefing. to set your name, use settings, or `solstone call settings identity set --name` in a script. `journal engage` has no replacement.

## [2.0.26] - 2026-09-29

### Fixed

- security fix: opening text in your journal, including text written by an agent, could make your browser load an image or other resource from an outside website. that could tell the website when you opened the page or send it text placed in the address. your journal's pages now block those loads. outside links in that text still appear, but are no longer clickable.
- importing two different images whose files were saved in the same second put both in the same place in your journal, and the second replaced the first. each image now gets its own place.
- if importing an image failed, importing the same file again could be refused because your journal thought it was already imported. you can now import it again, and it finishes in the same place in your journal, with no second copy.
- if object detection wasn't working on the computer running your journal, photos from your phone's camera never got a description, and your journal kept asking your provider to describe them again. each photo now keeps its description, including ones still waiting.
- new entities showed Dec 31 (or Jan 1, east of UTC) as the day they were last active, whatever day they actually appeared. each entity now shows the latest day it appears in your journal, and one with no activity yet shows no date instead of a made-up one. sorting by most recent uses the same dates.
- a search limited to a date range left out entities added since the 2.0 update. it now finds them.
- merging two entities could keep the wrong dates for when each joined a facet and when it last changed. a merge now keeps the earliest and the latest.
- in a facet, every entity read "no description", the list showed a dash, and a detached entity offered to detach instead of re-attach. each entity now shows its description, tags and detached state in that facet.
- a merge's preview always said 0 aliases, 0 facet links, 0 moments and 0 speaker labels. it now shows how many aliases and emails the merge adds, and says the merge may change more. on the curation page, a merge's preview now shows how many aliases it adds.
- if your journal couldn't read an entity's history, the page said it had no history. it now says the history couldn't be loaded.
- naming a voice, adding it to someone you already know, or dismissing it from the "who is this" sheet always failed. it now works.
- assigning or correcting a speaker from a transcript, or marking a line as your own voice, always failed. these changes now go through.
- voices you confirm or name from now on show when they were actually last heard, instead of showing as heard just now. `solstone call speakers backfill-last-seen` also set last-heard times off by hours unless your journal's timezone was UTC. it now uses your timezone, or your computer's when none is set.
- when the people in your journal couldn't be read, a transcript showed every line without a speaker and didn't say why. it now shows a warning.
- a speaker repair dry run (`solstone call speakers repair` without `--commit`) didn't list what it would change. it now lists whose voiceprints it would remove, and how many segments it would fix.
- in the evening, if you live west of UTC, your journal cleared its own maintenance logs a day early and offered original media for removal a day before your retention setting allowed, so approving the removal failed. both now go by your computer's local day.
- when an agent used your journal in the evening west of UTC, its activity was filed under the next day in the small hours. agent activity is now filed under your local day and time, and the agents app counts requests "this week" from your local Monday. activity filed earlier stays where it is.
- activities you added were stamped hours off, so four or more hours west of UTC, as in North America, a new activity never showed in home's recent list. new activities and edits now carry the right time, and ones added earlier keep their old time.
- home never showed "import complete" after an import finished. it now shows it for an hour after an import finishes.
- in the evening west of UTC, a person's profile worked out the last day they appear in your journal, their 30-day count and how long they'd gone quiet from tomorrow instead of today. it now counts from your local day.
- in the evening west of UTC, the body page could show a source as a day staler than it was. it now goes by your local day.
- in a segment's transcript, speech was placed hours away from what was on screen at the same moment, and clicking a line could play from the wrong spot. speech and screen now line up.
- the list of background runs showed a run with no saved time with a false time and as 0.0s long, and a run's log could fail to open when an event had a bad time. a missing time or runtime now shows as "-".
- the health report's note about a quiet facet gave its last time in UTC. it now gives your local time.
- days from an Apple Health import showed no sleep card, no glucose and no workout times. those days now show them.
- an activity's story could list commitments or decisions from a meeting or messages happening at the same time. each story now also gets what you were doing in its own facet, so it can leave the rest out.
- your morning briefing always showed no follow-ups and no decisions from the day before, even when your activities' stories had saved them. it now shows that day's commitments as follow-ups, along with its decisions.
- `solstone call health pipeline` showed 0 ms of run time for every kind of thinking run. it now shows each kind's total run time, for runs after this update.
- in settings, a default activity you added to a facet showed no name or icon, and its priority read high even after you chose normal. it now shows its name, icon and description, and the priority you chose.
- adding a custom activity with an emoji in settings was refused. the emoji is now saved.
- the import detail page said "completed at" or "failed at" with no time for every import. it now shows when the import finished and how long it took.
- importing a journal archive never kept the merge's summary, including the warning that the other journal names a different owner. the import detail page now shows the summary and that warning, with both owners' names.
- a merged journal archive was listed as a text import. it's now listed as a journal import.
- choosing "meeting audio" or "quick import" in the import history's source filter always showed no imports. the filter now offers the sources your imports actually have.
- the status pane never said since when a device's uploads were being turned away, or when the latest one was turned away. it now does.
- on a mac, the health page never recognized this computer and said its stream wasn't reporting yet. it now recognizes it.
- on a journal with nothing running, the health page read thinking as unavailable and never showed that everything was quiet. an idle journal now reads as idle.
- a thinking run that wasn't for a particular day showed no day once it finished, so its links didn't open and its output tab stayed empty. it now uses the day it ran.
- the backup page showed no reason for some failed backups, including encrypted backup failures, and never warned when a backup stored an incomplete copy. it now says why, and warns about an incomplete copy.
- keeping several items from the removal list when only some could be kept said none were kept. it now says how many were kept and how many stay on the list.

## [2.0.25] - 2026-09-28

### Changed

- search now includes an activity's saved commitments, closures, decisions and relations, so you and your agents can find an activity by them and read them in its entry. if they don't all fit, the entry says so, and the activity's full record still has every one. when an activity's story and the items saved with it were written from only part of the activity, its entry now says that too. activities from before this update show these once an activity in the same facet on that day changes, or after you rebuild search with `journal indexer --reset --rescan-full`. a very long activity's entry stays as it was.

### Fixed

- `solstone call speakers repair --commit` could stop with "the journal didn't answer in time" while the repair kept going. the journal now answers as soon as the repair starts: the command names the repair, shows how many segments have been repaired so far, and waits until the repair finishes. if the repair stops, the command says so, and tells you how to resume it when it can be resumed. `repair-resume` works the same way, and `repair-status` now shows where the repair stands.
- in the journal's thinking app, when something you ask for is turned down or can't be finished, the page now says so in plain words. before, it could show an internal message instead, like a setting's field name or a code. if a change was saved but your journal couldn't add it to its log, the page now says it was saved.
- on a mac, the transcription settings no longer offer parakeet.cpp, which can't run there. if yours was already set to it, the page now says to choose "Parakeet - local processing" instead.
- when a day's processing adds an upcoming event to a later day, it no longer keeps trying without finishing because another day added events there too. if one of the events it was adding changed while it worked, like an edit you made, it now starts that step over on its next run, which is one more request to your thinking provider, instead of retrying the same result. when any step stops because something it was about to change changed while it ran, it now tries once more, and then a recent day shows in `journal doctor` with the reprocess command that finishes it, instead of trying again every day.
- on a mac, `solstone call settings transcribe set-backend` no longer accepts `parakeet-cpp`, which can't run there. use `parakeet` instead.
- on windows, the transcription settings now say that parakeet.cpp and its speech model come with the journal and run on your computer's processor. they no longer show a device choice or an install command, since neither applies there.
- on linux computers with an Arm processor, the transcription settings now show the parakeet.cpp device choice, instead of "platform runtime: unsupported".
- if you added a reading or browsing activity yourself, `journal think --activity` can now make a story for it when it has a segment. before, your journal skipped it when its engagement level was absent.
- on windows, `journal install-provider parakeet` now says parakeet.cpp and its speech model come with the journal. before, it described a download it doesn't do, then printed an error code.
- on a mac, `journal install-provider parakeet` now says parakeet.cpp can't run there and a mac uses the Core ML model, instead of printing an error code.
- on linux and windows, the transcription settings now ask for about 4 GB of free memory instead of 6 GB.
- transcripts made with parakeet.cpp now record whether it ran on the processor or the graphics card. before, they recorded the device setting, usually "auto".

## [2.0.24] - 2026-09-28

### Added

- on windows, you can now install the local thinking model from local setup in the journal's thinking app. it runs on your computer using a compatible GPU.
- on windows, agents on your computer can now connect to your journal, the same way they do on mac and linux, and agents on your wifi or VPN can too once you turn that on in the agents app. each agent needs a pairing code from your journal and reads only what you let it see, and your journal records each thing an agent asks for before it's served. solstone.me and your own hostname aren't available on windows yet.

### Changed

- on a mac, the stats page and the paired-devices error now say where to run the `journal` command they ask for: in the admin terminal, from the journal app's journal menu. `journal doctor` no longer looks for the `journal` and `solstone` commands in your home folder, and `journal setup` no longer puts them there or edits your shell files.
- your journal now also writes a story for terminal, AI conversation, writing, planning, design and productivity activities. each story lists that activity's commitments and decisions. activities that end after you update get one; earlier ones stay as they are. each story is one more request to your thinking provider.
- search results, including `solstone call journal search` output, no longer include the match counts by facet and by kind of result.
- an agent can start connecting to your journal only while you have a pairing code open. make the code first, in agents › connect an agent, then connect from your agent. at any other time, your journal turns the attempt away and stores nothing from it. agents you've already connected keep working. the page where you enter the code no longer shows your journal's mark; the code is what proves it's you.
- when you import an image and your provider describes it, your journal now sends only a fresh copy of the picture, turned upright and scaled down if it's large. details stored inside the file, like where and when a photo was taken and on what camera, no longer go with it. the image kept in your journal is unchanged.
- the Kindle importer is gone. highlights you imported before stay in your journal.
- on mac and linux, when sol pbc runs your encrypted backup, your journal now gets the rclone tool from `updates.solstone.app` instead of rclone.org.
- on windows, your journal now also reads Apple Lossless, AC-3, E-AC-3, G.711 phone audio, common ADPCM audio and more kinds of uncompressed audio in the files you import.
- `journal facet doctor --fix` now only repairs. it no longer turns leftover folders into new facets: `journal facet doctor --adopt` registers the ones it can, all at once. a leftover folder named like a facet you already have, like `blue_sky` beside `bluesky`, is never added as a second facet. `--adopt --merge` folds it into the one you have, and a merge can't be undone, so run `journal facet doctor` first to see what each would do.

### Fixed

- if you turned confidential processing off before turning it on had finished, it could finish turning on anyway. it now stays off, and you can turn it on again straight away.
- in local setup, in the journal's thinking app, if "install local model" or "cancel" is turned down, or the page can't check local setup, the page now says so until you do something else there or leave it. before, the message showed for a moment and then disappeared, so the button looked like it did nothing. if local setup is already running, the page now says that without showing it as an error.
- in the journal's thinking app, when local thinking isn't ready, the local card on the main page now says so, like "not set up on this computer yet." before, it could show an internal phrase or code instead.
- an activity's story is now kept when it has no topics worth saving. before, your journal threw that story away.
- if a task ends and the journal cannot prove its processes are gone, that kind of task is held, `journal health` shows it as held, and the next one waits until they are gone. on mac and linux, a hold lasts when your journal restarts, and `journal doctor` shows it while the journal is stopped.
- a recording that finishes importing from this release on isn't added a second time if you import it again. `journal importer` now says the file was already imported, and `--force` imports it again. an audio-folder sync also leaves out a recording you imported by hand from this release on. recordings imported before this release aren't recognized, so importing one again still adds a second copy.
- calendar files, Obsidian and Logseq notes, and conversation exports from ChatGPT, Claude and Gemini go into your journal again. until this release, importing any of them showed a preview and then saved nothing. each lands on a day in your own time zone: a conversation on the day its messages were sent, a note on the day you last changed it, and a calendar event on the day it was added or last changed, not the day it's scheduled for. you can search them as soon as the import finishes.
- Plaud device sync, Obsidian sync and audio-folder sync go into your journal again, including the hourly Plaud and Obsidian syncs you turn on in settings. until this release they only listed what was new. a Plaud recording you already imported by hand is not brought in a second time.
- in a rare case, importing an archive could replace an entity already in your journal: when a new entity in the archive had the same folder name, and the file in that folder was damaged or named a different entity. the import now sets the archive's entity aside and lists it as staged. an entity replaced this way by an earlier import isn't brought back by this update.
- if the weekly reflection or your profile's weekly update stopped partway through a busy week, they now search one day at a time instead of the whole week at once.
- `solstone call journal search --day` now limits results to that day instead of being ignored, and can't be combined with `--day-from` or `--day-to`.
- on linux, if minisign (the tool that checks the download's signature) is missing, the journal installer now says that nothing was changed, names the command that adds minisign on Arch, openSUSE Tumbleweed, AlmaLinux and Rocky as well as Debian, Ubuntu and Fedora, and tells you to run the installer again afterward.
- on windows, `journal doctor` now checks your installation and reports what it finds, as it does on mac and linux. before, it skipped every check.
- on windows, a new screen description now shows up in the journal while it's open, without a refresh.
- on windows, if `journal install-models` finds the installed journal doesn't match its signed contents, it now says so and asks you to reinstall, instead of pointing at the sound-tagging files.
- on windows, when `journal service start` can't confirm your journal started, it now tells you to run `journal service logs` to see why.
- on windows, `journal health` now shows your journal's status while your journal is running. before, it always said it couldn't connect.
- a recording with a very short remark in it, about a quarter of a second, now gets its full transcript. before, your journal couldn't finish transcribing it and kept trying again without ever writing one.
- when the model your journal uses turns down the work with a reply like "I'm sorry, I can't", in a summary your journal writes automatically, or on a page of a document you import, your journal now counts that as a failure instead of saving the reply as the result. the imported page says its text or image description is unavailable and keeps the page image. a summary or page already saved that way isn't changed by this update.
- with confidential processing, your journal could stop sending work to the service after about ten quiet minutes and hold it until the next run. it now checks the service again and carries on.
- when an agent searches your journal for "yesterday" or "last week", it now gets the days you'd expect in your own time zone. before, those dates followed UTC, so for part of each day they could be a day off.
- with confidential processing, if turning it on didn't finish, for example because you took longer than about fifteen minutes in your browser, the journal's thinking app said it couldn't verify the service, and that message disappeared half a minute later. it now says confidential processing isn't on and what went wrong, and the message no longer disappears after half a minute.
- if you drop a text file or a recording on the import page without picking what kind it is, it now imports, and so does a calendar file or a ChatGPT, Claude or Gemini export. before, the import never started, and the page said it was running for an hour before saying "Import never completed". the page now says a file your journal can't recognize failed within a second or so, not an hour later.
- the thinking and health apps now say "run" or "thinking" where they used to say "talent".
- when your exact search finds nothing and the search page shows broader matches instead, it now says so. before, it said the search had few results.
- an import that stops partway, because your journal restarted or something went wrong while it ran, now shows as unconfirmed as soon as you look, instead of saying it was running for up to an hour, and you can start it again. a long document your journal is still importing now stays running until it's done, instead of turning unconfirmed after an hour. and when you try a failed import again, it shows running while it waits to start, instead of still saying it failed.
- when no intake reaches your journal for an hour, for example because your screen is locked, your journal now finishes your last activity after that hour and writes its story. before, that activity stayed open until intake resumed, sometimes the next day.
- activities you bring in from another journal's archive can now be edited, hidden and summarized like your own. before, the ones that landed in a facet you already had couldn't be changed. activities imported before this update aren't changed by it.
- after you merge two entities, when the speakers pages suggest who an unknown voice might be, the conversations and meetings the one you merged away was in now count for the one you kept. that includes merges from earlier versions, unless an earlier version brought the merged-away entity back.
- search now finds an entity's description and tags in a facet under that entity, even when they're kept under the name of one you merged away earlier. results already in search catch up on their own.
- with confidential processing, when your journal can't verify the service right before sending it work, the thinking app and the home page now say so straight away, and the work waits until it can. before, they only showed it after the journal's next regular check of the service, which could be several minutes later.
- with confidential processing, if your thinking runs on your own model or the local one and your journal can't verify the service right before sending it work, the thinking app and the home page now say so, and the work waits until it can. before, the thinking app showed confidential processing as available.
- if you use confidential processing, when your journal can't reach the service, or is still getting ready to check it, the home page and the thinking and health apps no longer say "processing needs a setup". they now say "can't reach confidential processing right now" or "checking confidential processing", and processing waits until your journal can verify the service.
- while your journal is installing or starting its local model, the home page and the thinking and health apps now say "setting up local processing" instead of "processing needs a setup", and the home page no longer lists it as something that needs your attention.
- if you use confidential processing and this computer can't run the check on the service's hardware, or something it needs isn't installed, the home page and the thinking and health apps now say "processing needs attention" instead of "processing needs a setup". `journal brain refresh` now describes a check that couldn't reach the service, or one that's still getting ready, in the same words as the thinking app.
- with confidential processing, if your journal couldn't verify the service for more than about two hours, it gave up pulling the details out of documents you imported in that time. from this update on, it waits and pulls them out once it can verify the service again. documents it gave up on before this update aren't picked up again automatically.
- in a rare case, turning confidential processing off could leave the service's address in your thinking settings. it's now always removed.
- on the curation page, accepting a suggestion to merge two entities you've already merged somewhere else, like on the entities page, now closes it. before, the merge failed and the suggestion stayed open. for two speakers, if that merge didn't keep the other name, the page asks you to first add it to the alternative names of the one you kept, so the one you kept still goes by that name.
- an archive import no longer writes over a change you make to an entity or facet while the import runs.
- an entity that showed up twice on pages that list your entities, like speakers, now shows once. the other copy stays in your journal as it was.
- `journal facet doctor` no longer fails when an entity link in a facet points to nothing. it reports that link as unreadable and checks the rest.
- for some entities, the people they spoke with in conversations were missing from their connections. conversations your journal reads from this release on include them, and your journal adds the earlier ones at its weekly refresh, or right away when you run `journal indexer --rebuild-edges`.

## [2.0.23] - 2026-09-27

### Added

- `journal entities doctor` finds entities you deleted before 2.0.22, from what your journal's action log still shows. `--fix` records those deletions, so your journal never brings those names back on its own. it leaves out an entity that's back in your journal or was merged after you deleted it, and it tells you which days of the log it could read.

### Changed

- when you merge two entities, your journal no longer keeps a copy of the one you merged away. copies from earlier merges remain until you merge the entity holding them into another.
- if the token an agent uses to stay connected is used twice, your journal now disconnects that agent and tells you in the agents app. connect it again with a new pairing code.

### Fixed

- security fix: when `solstone link join` paired with a journal whose private network was on, it sent the pairing link's one-time secret through the relay before checking it had reached that journal, so someone who could sit where the relay sits could have read the secret and used it to pair their own device. it now checks first that it's talking to the journal that made the link. please install this update before you pair again. if you paired this way, open your journal's network app and remove any device you don't recognize, including under "nothing added yet".
- security fix: another website could show your journal's web app inside its own page, where a click you meant for that site could land on your journal instead. your journal's web app now refuses to be shown inside another site's page, and `http://localhost:5015` works as before.
- `journal describe --frames-only FILE` now lists the frames in a video instead of rejecting `--frames-only`.
- on linux, `journal setup` now shows progress while it downloads the parakeet speech model. a slow connection can finish without a 30-minute cutoff.

## [2.0.22] - 2026-09-27

### Changed

- your journal now sends what solstone.me needs to lock your solstone.me address to your journal, so certificates for your address are issued only to your journal, not to the relay that carries its traffic. once sol pbc turns on the lock at solstone.me, a journal without this update won't be able to use solstone.me until it's updated.
- on mac and linux, your journal now reads fewer formats in the files you import. flac, m4a, mov, mp3, mp4, ogg, opus, wav and webm imports keep working with AAC, Apple Lossless, AC-3, E-AC-3, FLAC, MP3, Opus, Vorbis, G.711 phone audio, uncompressed and common ADPCM audio. rarer audio inside those files, such as G.723.1 or Yamaha ADPCM in a wav, no longer imports, so convert it to one of those first.
- journal packages on mac and linux now include the third-party licence and model notices for the components they carry.
- when you connect an agent, you now choose between an agent on this computer and one that reaches your journal through solstone.me, instead of one choice for both. each pairing code works only the way you chose it for, so a code for an agent on this computer can't be used through solstone.me.
- `journal mcp pairing generate` now makes a code for an agent on this computer unless you pass `--door lan`, `--door solstone.me` or `--door hostname`, and says which way the code works.
- renaming a facet now changes only its title. its name, the one commands and agent permissions use, stays the same, so what's filed under it stays put and every agent you've given it to keeps its access.
- from this version on, once you delete or merge a facet, its name is never used again. a new facet with the same title gets a new name, so nothing filed under the old facet can end up in the new one.
- merging facets can't be undone, so `journal facet merge` now needs `--yes` to run. check first what a merge would lose with `--dry-run`.
- merging entities can't be undone any more, and the confirmation before a merge now says so. an entity that was merged away is never created again: a new mention of its name doesn't bring it back, and adding it yourself is refused with the name of the entity it joined.
- `solstone call entities merge --commit`, `solstone call entities accept-merge-candidate --commit`, `solstone call speakers merge-names` and `solstone call speakers resolve-names --commit` now need `--yes`. `solstone call entities undo-merge` is gone. a script that runs one of these needs to add `--yes`.
- when you delete an entity, your journal now remembers that you deleted it, so it never brings the entity back on its own when the name comes up again. if you add the name yourself later, you get a new entity, and the one you deleted stays gone. adding notes to the deleted name is refused until you add it again. this applies to entities you delete from this version on.
- importing an archive no longer brings back an entity you delete in this journal from this version on. the archive's copy shows as staged in the import's details, and its links and notes aren't added. if you've added the name again, the archive's copy joins the one you added instead, as any matching entity does.

### Removed

- your journal can no longer read screen video saved as HEVC, the format the solstone app on your mac used from January to mid-April 2026. what your journal already holds from it stays, but it can't read it again or show frames from it.
- your journal no longer deletes every segment that holds your location when a phone asks it to, and anything already deleted that way stays deleted. an older solstone app on your iphone that still offers this will say it couldn't reach your journal, and nothing is deleted.
- the import screen and the command line no longer offer heic, heif or tiff images. your journal can't read those formats, so an import of one couldn't succeed. save the picture as jpeg or png first, then import that.

### Fixed

- `journal grab` no longer quits on screen video that was cut off partway. it now says it couldn't read the video.
- security fix: since 2.0.9, anyone who could reach your journal could see your facets' names and colors on the page your browser opens to finish connecting an agent, before a pairing code was entered, and a wrong code could confirm whether a guessed facet name existed. that page now shows your facets only after the code matches, so if you limit an agent to chosen facets, you choose them on the next step.
- when you import an m4a audio file sampled below 16 kHz, your journal now uses its full length for transcription.
- merging away an entity whose id is part of a longer one, like `sam` inside `samantha_ortiz`, could fail on a large journal with a "No file descriptors available" error, because the merge held open every file that mentioned the longer id. it now holds only the files it changes.
- when you delete a segment, search and the agents you've connected stop finding that segment as soon as the delete finishes. before, it could keep turning up in search until your journal next processed that day, and on some setups indefinitely.
- a facet's entity review no longer stops for the day when another facet saved merge suggestions while it was running. if `journal doctor` already names a day that stopped this way, the reprocess command it suggests finishes that day's review.
- after you merge one facet into another, search and the agents you've given the remaining facet now find what was filed under the old one. an agent you'd given only the old facet needs the remaining one.
- `journal facet doctor --fix` can now record facets you renamed, merged or deleted before this version, so material from a renamed or merged facet shows up under the facet it became. run it before you create new facets. `journal facet doctor --retire NAME --into FACET` does the same for a name the journal has no record of.
- adding an entity could erase the aliases, emails and "this is you" mark of an existing entity when the added name matched that entity's original name, even with different punctuation. it now uses the existing entity and leaves its details alone. entities already affected aren't changed by this update.
- after you merge two entities, their connections show together right away. before, connections were unavailable for up to about an hour after a merge while your journal updated them. connections filed under an entity you merged away, including merges from earlier versions, now count toward the entity it joined, unless an earlier version brought the merged-away entity back.
- in a facet that held an entity you later merged into another, mentions of the entity it joined weren't counted as connections. they are now. mentions your journal already passed over are counted at its weekly connections rebuild, or sooner if you run `journal indexer --rebuild-edges`.
- after you merge one facet into another, days filed under the facet you merged away now count for the facet it joined, so that facet's daily and weekly work runs for them. before, it skipped them. for a merge made before this version, run `journal facet doctor --fix` first.
- activities that came across in a facet merge can be edited and hidden again. before, they still showed but every change to them was refused. activities from some merges made before this version may still refuse changes.
- merging two facets could list an entity twice when both facets had it, or put one entity's notes under a different entity. now each entity ends up once in the remaining facet, with the notes from both.
- merging one entity into another could bring back notes your journal had removed, and could leave some notes behind when the entity was listed more than once in a facet. every note now carries over as it was, and removed ones stay removed.
- moving an entity's notes to another facet could file them under a different entity, and so could importing an archive. an import could also replace notes your journal already kept under the same name in the facet. both now file every note they bring with the entity it's about, and an import keeps the notes already there. notes already replaced that way aren't restored by this update.
- `journal facet doctor` now also finds an entity listed more than once in a facet. `--fix` combines those entries into one, and moves notes still filed under an entity you merged away to the entity it joined. notes already filed under another entity, or brought back after your journal removed them, aren't changed by this update. if a merge or a move stops and points you to `journal facet doctor`, run it with `--fix`, and try again once it lists that folder as repaired.
- moving an entity to the facet it was already in could delete it from that facet, notes included. that move is now refused.

## [2.0.21] - 2026-09-26

### Added

- the journal now installs on windows 11 computers with Intel or AMD 64-bit processors, for your windows account, without needing administrator access. after installing, open a new terminal window and run `journal setup`.
- on windows, the speech model for transcription comes with the journal and runs on your computer. the local thinking model isn't available on windows.
- the journal on windows can run beside the solstone app for windows, which connects to it on the same computer. connecting your agents to the journal isn't available on windows yet.
- this windows build is signed by sol pbc. transparency.solstone.app has no signed evidence for it.
- this release is windows only; the journal on mac and linux doesn't change.

## [2.0.19] - 2026-09-26

### Added

- your agents, wherever they run, can now reach your journal at a public hostname you own. it's off until you set it up in the agents app: you provide the public server, DNS pointing straight at it and an OpenSSH forward, and your journal gets its own certificate. requests stay encrypted until your journal opens them, as long as your route only passes the bytes through; anything that opens them first can read what your agent reads and reuse its access to reach your journal. each agent still needs a pairing code made for this address and gets only what you let it see; a key you created won't work there. the certificate puts your hostname in public certificate logs permanently.

### Fixed

- security fix: if you renamed, merged or deleted a facet, an agent you had limited to chosen facets could read a segment filed under both that facet and one the agent was allowed. those segments are now out of reach for agents limited to chosen facets. agents you let see your whole journal aren't affected.
- merging or undoing entities no longer waits for connections to update. while they update, connections say they're unavailable instead of appearing empty, and your journal keeps processing.
- when you accept a merge suggestion, it now stays marked accepted if the request disconnects after acceptance begins. other open suggestions for the merged-away entity are resolved.
- merge previews now distinguish alias and email additions from other changes they can't show.
- descriptions missing from profiles after an entity merge can appear again.
- if `journal setup` can't tell which installation its command-line tools or background support belong to, the error now asks you to leave them in place and include the details in a support request.
- agents you connect can now read what was said in recorded audio segments when you grant transcript access.
- a segment you delete in transcripts is now deleted even if your journal stops during the 10 seconds you have to cancel. the delete finishes when your journal starts again, unless the segment changed in between.
- if your journal can't delete a segment, transcripts now tells you and puts the segment back, instead of showing it as deleted. cancel says a segment was already deleted only when it was.
- the delete dialog now says what it deletes: the segment's own audio, screen frames, transcript and the analysis stored with it. summaries made from it elsewhere in your journal aren't deleted and may still mention it.
- after you erase location data, the list of what wasn't removed no longer shows an activity summary for a day that has none.
- an entity you delete is now deleted even if your journal stops during the 10 seconds you have to cancel. the delete finishes when your journal starts again, unless your journal can't confirm it's still the entity you chose.
- if your journal can't delete an entity, entities now tells you and shows it again, instead of showing it as deleted. cancel says an entity was already deleted only when it was.
- if your journal's setup isn't finished, saving a provider key or model in thinking settings now takes you to setup instead of showing a JSON error.

## [2.0.18] - 2026-09-25

### Added

- agents on the same computer as your journal can now connect to it directly, at `http://127.0.0.1:7659/mcp`, without solstone.me. it's on unless you turn it off in the agents app, and each agent still needs your pairing code, or a key you created, and gets only what you let it see.
- agents on other computers on the same wi-fi or VPN as your journal can now reach it too, at its addresses on that network. it's off until you turn it on in the agents app. each agent still needs a pairing code made for network connections and gets only what you let it see; don't give it a key you created, which won't work there. your journal makes its own certificate for these addresses, so the browser on the other computer warns that the connection isn't private; check the page shows your journal's mark before you enter the code.

### Changed

- the agents app is laid out like network and backup now, and connect an agent walks you through the address, your journal's mark and a pairing code. the agents app works with your own route or with solstone.me; solstone.me is the address, `agents` is where you manage what connects.
- when an agent's search finds nothing, it now gets a plain-words note saying so, so it can tell you instead of reading through your journal one piece at a time.

### Fixed

- security fix: the page your browser opens to finish connecting an agent showed an empty circle where your journal's mark belongs, with the words only on hover, so a page pretending to be your journal to collect your pairing code, and use it to connect an agent to your journal, looked the same as the real one. it now shows the mark in full, both icons and both words, and agents › connect an agent shows the same mark beside the pairing code, so you can check they match before you enter the code.
- in Chrome and possibly other browsers, connecting an agent stopped after you entered the pairing code and never finished. it now finishes and returns you to the agent.
- your journal labels every tool it offers agents as read-only again. agents that look for that label can see that these tools only read.
- in a journal with no transcripts yet, an agent that asks for transcripts now gets an empty list instead of an error.
- if your journal runs out of disk space, the message now says it's out of space and to free some up, instead of saying its installation is incomplete and needs reinstalling.

## [2.0.17] - 2026-09-24

### Added

- `journal facet merge --dry-run` shows what a merge would lose before you merge: how many records and entity fields in each file would give way to a different version with the same id or field, the files both facets have that can't be combined, and the settings of the facet you merge away. it changes nothing.

### Changed

- names to clarify groups repeated questions across facets. choose which names your answer applies to. questions about missing entities, speaker labels, and weak name matches move to automatic review, where you can see why and bring them back.
- your journal's web app now follows your device's light or dark setting, and so does the page where you let an agent read your journal. search now puts its text on a panel.

### Fixed

- this is a security fix. if you use confidential processing, the tool your journal installs to check the confidential hardware could have been made to run someone else's code as you. on linux, it looked for some of the files it loads in whatever folder you ran a command from, when that command used confidential processing, so a file someone else put there (a shared temporary folder, or a download or project you unpacked) could have run as you. your journal now always starts the tool from a folder only an administrator can change. on a mac, it looked for its settings in the home folder of an account with one particular name, so another account on your mac with that name could have put a settings file there that ran code as you. the tool no longer looks there. please install this update.
- if a device's backup was replaced by a newer one somewhere else, it used to keep trying every hour, forever, without telling you. this release notices it once, clears the backup settings, and lets you know to run `journal backup enable` if you want a new backup here.
- importing a file you already imported now says so. when a name clarification fails, it now distinguishes a busy journal, a missing suggestion or match, and a choice it could not apply.

## [2.0.16] - 2026-09-24

### Removed

- `journal transfer send` is gone. it couldn't deliver into another journal, so nothing that worked was lost. to bring one journal into another, download it from the journal card in that journal's import app, or run `journal archive export`. then merge the zip with the journal card in the receiving journal's import app, or run `journal archive merge`.
- journal sources, the receiving end of `journal transfer send`, are gone too: `journal importer journal-source`, and `solstone call import list-staged`, `resolve-entity`, `resolve-staged-facet`, `resolve-config` and `resolve-config-all`. anything a source already merged stays in your journal. items a source left waiting for your review can no longer be resolved.
- pairing a device as a peer is no longer offered. a device you paired that way before stays paired until you unpair it.
- `journal export`, `journal transfer export`, `journal transfer import` and `journal config journal PATH --merge` are gone. they only printed a message. use `journal archive export` and `journal archive merge`.
- the `--remote` option on `journal supervisor` and `journal start` is gone. it did nothing except stop parts of your journal from running. if a script passes it, remove it, or your journal won't start.
- your journal no longer reads the `.tgz` day archives `journal transfer export` made before 2.0. if you have one, merge it before you install this update. if you've already updated, export that day again as a zip from the journal it came from (`journal archive export --day YYYYMMDD`) and merge that zip, or merge the `.tgz` into a new, empty journal on an earlier 2.x release, export that journal as a zip, and merge that zip into your journal.

### Changed

- the background of your journal's web app no longer turns dark brown at sunset, so the search hints and the settings sidebar are easy to read at night. after sunset a warm glow stays in the corner where the sun went down, fading out around the middle of the night.

### Fixed

- if sol pbc runs your encrypted backup and media offload moved older media into it, you can now bring that media back. before, every try failed, though the media itself stayed in your backup.
- `journal backup status` now shows the schedule your backups actually run on. before, it showed the schedule as off and daily while backups ran every hour.
- `journal facet merge` now lists the files it didn't keep because both facets had a file with that name. the facet you merge into keeps its own copy, and the other copy is deleted with the facet you merged. before, that happened without a word. a `facet.json` file inside a folder both facets had is now handled like any other file in that folder; before, it was deleted.
- on a new journal, home said something needed your attention before the journal had had a single night to catch up, or while processing wasn't set up yet, and the morning briefing card said a briefing wasn't prepared when none was due yet. home, the health page and the stats page now say when you'll see whether your journal is caught up, and the briefing card says when your first briefing is due. if it's still unclear after the first night, they say so, as before.
- your journal could keep your computer busy while a paired device had nothing new to send, because each time that device checked in, your journal looked through every day and everything in it. it now looks only at that device's own folders.

## [2.0.15] - 2026-09-23

### Added

- your journal's health page now shows when search last caught up. if search couldn't update, or it's been more than a week, it tells you recent moments may not turn up in search yet.

### Changed

- journal sources no longer use an API key. `journal importer journal-source create` doesn't give you one, and a key from a source you made earlier stops working and is removed from that source. sending into a source you made now works only from the computer your journal runs on. paired devices are unchanged and keep reaching your journal through their pairing.
- your journal now keeps at least one facet unmuted. when your journal starts with every facet muted, or with none, it unmutes Personal, or adds it if you don't have one. you can't mute or delete the last unmuted facet.
- when you use your own provider key, you now type the model id yourself, exactly as your provider lists it. the short built-in list of models is gone, because it went out of date every time a provider released new models. your journal still checks the model with your provider before saving it.
- on the thinking page, "how it works" for confidential processing now sits in the card's description and opens the card's own page, instead of expanding underneath the card. that page now also says who confidential processing is available to.

### Fixed

- with a local model installed, opening home or thinking could wait while your journal reread the model's files. those pages now check setup quickly; starting the model still checks its files before it runs.
- on the first-run setup page, the icon beside "your own model" showed as an empty box on some linux computers. the three thinking options no longer have icons.
- adding and renaming devices, using the journal's agents app and erasing location data worked only on the computer your journal runs on. they now work from any device you've paired, like your phone.
- a recent update left most of what went into your journal under none of your facets, so it was missing from your activity lists, including today's. new additions again go under the unmuted facet that fits best. this release doesn't refile what already went in under no facet.
- with your own Anthropic key, newer Claude models like Claude Sonnet 5 could turn away much of your journal's work, such as understanding screens and importing documents. your journal no longer sends the settings those models refuse, so they work again.
- with your own Gemini key, some models, such as Gemini 3.1 Pro Preview and Gemini 3.5 Flash Lite, failed your journal's model check and couldn't be chosen. they can now.
- when you add a key for a different provider, your journal now checks it with that provider, not the one you were already using.
- a mistyped model id now tells you your provider doesn't offer it to your key, instead of showing a general error.
- in rare cases, audio from right after your journal started could go untranscribed, with no warning shown. it's now transcribed once the app catches up on what it missed.
- the health page could say your journal was all caught up based on an update from days earlier. it now tells you when it can't tell, and how long ago it was last updated.
- if your journal couldn't finish processing an activity on a day that was otherwise done, the problem disappeared from the health page. it now says how many couldn't finish, with a link to the oldest day affected, and `journal doctor` mentions them too.
- the stats page warned that your stats were in an older format and asked you to regenerate them. the warning was mistaken, so regenerating couldn't clear it, and it no longer appears.
- the first-run setup page said your journal's mark was "locked in" before you had locked it. it now says so only after you press "lock it in".
- on the thinking page, the local card said "checking whether this computer can run a local model." when nothing was checking. once your local model is installed, it now says "installed. waiting for processing to confirm it's ready." and the card updates on its own once processing does.
- the health and stats pages said "still checking where your journal stands." when nothing was checking, such as on a new journal before its first full day. they now say "it's unclear whether your journal is caught up right now.", the same as the home page.
- after you set up your local model, the home page and the thinking page could keep saying "processing needs a setup" while the model was already running, for up to a day. your journal now checks again as soon as the local model is ready.
- when `journal backup run` saves a partial backup, it now says how many files it couldn't read and gives the first reason. until now it only said "some files couldn't be read".

## [2.0.14] - 2026-09-22

### Fixed

- your morning briefing works again when your journal uses the configured SGLang local-model service. the last update could stop every briefing before the model answered.
- reading documents, understanding screens and writing stories no longer stop before the local model included with your journal can answer. the last update could send format rules that stopped this work before the model answered.
- when a local-model service rejects the same daily request, your journal now waits until the next day before trying it again instead of repeatedly retrying it.

## [2.0.13] - 2026-09-22

### Added

- agents can now read from your journal, once you turn it on. Claude, Codex, or any agent that speaks MCP can search and read your journal, within what you let it see: your whole journal, or only the facets you choose. it reads only, and can't add, change or delete anything. this is off by default; nothing is reachable until you turn it on, and you can turn it off any time.
- turning it on gives your journal an address on the internet through solstone.me, a paid agent-connector service operated by sol pbc. the solstone.me relay passes the traffic along and can't read it: sol pbc can see that an agent connected to your journal, when, and how much passed, nothing inside. the address is public once it's issued, and stays public for good, even after you turn this off or ask sol pbc to delete everything it holds for you. it's an identifier, not your data: eight random characters with nothing of yours in it. every request an agent makes is recorded in your journal: what it asked and what it got or was refused.

### Fixed

- this is a security fix. a paired device could ask for a speaker recording using a path built to reach outside where your journal keeps them. it's now rejected before your journal reads anything, and naming or reviewing a speaker works the same as before.
- on mac, the journal could silently stall backfilling a missed day, or finishing today's day, with no error shown. both now run reliably.
- viewing an entity with a lot of connections in its network could stall or time out. it now loads reliably, with the same results as before.
- your morning briefing could show a broken time for something that spans a range, like a meeting from 9 to 10; it now shows the real start and end. this also holds your own local model to the same format rules as every other provider, for your schedule and morning briefing.

## [2.0.12] - 2026-09-21

### Fixed

- this is a security fix. on the computer your journal runs on, your journal's web app used to accept requests from other websites. it now only works at `localhost`, `127.0.0.1` or `[::1]`, and turns away a change sent to it by another website. `http://localhost:5015` and your paired devices work as before.
- an import still in progress, unconfirmed, unavailable, or failed no longer says where it landed. completed imports still show where to find what they added, and image and document imports use the same source name in their detail and history views.
- an audio import used to read as failed about an hour after you started it, even though the audio had already imported successfully. it now shows its real outcome, and the import history now names it "audio" instead of leaving it blank.

## [2.0.11] - 2026-09-20

### Added

- your journal's web app now shifts its background with the time of day, a glow that follows the sun and goes by your device's time zone.

### Fixed

- a facet name your journal suggested, but that you had never created, could still be used to file an activity and hold its results. an activity now goes only to a facet that exists, and its results stay with the facet that started it.
- editing an activity could drop a damaged entry from its saved settings. the edit now stops and leaves those settings unchanged, and damaged activity settings show an error when you open them.
- at the command line, restoring, backup cleanup, rotating your recovery key, turning off backup, and moving older media to your backup and bringing it back now say what went wrong in plain language when they fail, instead of a raw internal code.
- a saved home address your journal can't use for pairing no longer goes into pairing links, and no longer counts as your journal being reachable on your own network. the network page says the saved address can't be used and leaves it under "use a different address" so you can correct it, and pairing looks for a working address instead.
- home now catches up after a dropped connection. if your journal finished your "recent activity" summary or your "morning briefing" while the connection was down, they show up when it reconnects, without a reload.
- if an image or PDF import still stalled on "preparing…" after the last update, this resolves it. the progress panel now shows when the import has finished and what you can browse, and "import another image" (or document) goes straight to a fresh upload instead of back to the list of sources. an import that only partly worked says so, and one that can't be confirmed as finished offers "check status" in place of a spinner.
- the install command on solstone.app now works on a computer that still has the older version of solstone. it used to stop and point you back to the older `journal` command, and install nothing. it now installs the current version, replaces the old one, and leaves the memories already in your journal as they were.
- when the journal app set up your journal on a mac that still had the older version's command-line tools, `sol` and `journal` kept answering as the older version. when it recognizes them as the older version's, setup now removes them and saves a backup of each in `~/.local/share/solstone/setup-backups`, so `sol` and `journal` stop answering. installing the current command-line tools gives you `journal` and `solstone`, but not `sol`.
- when setup stopped because the command-line tools or background support on your computer were set up by a different solstone installation, it listed commands that would delete them. it now lists none and says nothing was changed. when setup does list commands, it now includes a leftover `sol` from the older version.
- when setup can't verify an installation, the commands it lists did nothing in the `Application Support` folder on a mac, because its name has a space in it. they now work there too.
- `journal service start` said "service started" as soon as it asked your computer to start it, even if your journal never came up. it now waits for your journal to be ready, as `journal service restart` and `journal up` already did, and reports an error if it isn't.
- a large upload from a device could fail over and over on a connection that was working fine. while saving an upload, or listing what a device already had, your journal went quiet on that connection, and the device treated the silence as a dropped connection and started the upload again. your journal now stays responsive while that work runs.

## [2.0.10] - 2026-09-19

### Changed

- a device doing several things at once has more room before your journal starts refusing requests. it now handles sixteen at a time on one connection instead of eight; a ninth at the same time used to be refused.
- pairing a device directly with your journal now works at a public address too. it already worked at the addresses your journal has on a home or Tailscale network, so a journal reachable only at a public address had to pair through the relay.
- confirming your own voice now happens in the browser only. the confirm button waits until a sample's audio has loaded and can play, and until that sample still matches the recording it was built from. you can now set a suggestion aside as well as reject it. `solstone call speakers confirm-owner` no longer saves a voiceprint or starts naming speakers across your recordings; it points you at the review page instead.

### Fixed

- a backup that saved your journal but could not read every file now reports as a partial backup, not a failed one, and names how many files it couldn't read and the first reason given. a run with no snapshot at all is still a failure, and when a backup does fail it now says what went wrong in a sentence instead of an internal code.
- naming or correcting a speaker now works on recordings stored directly under a day, not only on recordings grouped by device. those used to be refused.
- `solstone call speakers backfill` no longer gives up while the work is still running. on a long backfill it used to stop after about twenty seconds, with the run carrying on out of sight; it now follows the operation to the end, and stopping the command does not cancel it.
- an entity that changes while your journal is reviewing it no longer leaves the day retrying without end. the review retries once on its own, then stops and leaves the day unfinished, and journal doctor names the day, the facet and what to do next.

## [2.0.9] - 2026-09-18

### Added

- `solstone link join` now shows your journal's mark right after pairing, so you can confirm you connected to the journal you meant.
- your journal's mark is now read aloud by screen readers on first-run setup and the network page, not just shown.

### Changed

- settings now name updates.solstone.app as the source for the parakeet-cpp server and speech model, along with their licenses and where to find the notices.

### Fixed

- the journal now cleans up an earlier start that stopped partway through before starting again; if it cannot prove cleanup is safe, it still stops rather than risk two copies
- journal setup now sets a twenty-second stop limit on linux.
- a damaged recoverable bookkeeping file no longer stops the journal from starting or finishing its day; the damaged file is kept beside the original and journal doctor lists it
- days with a lot of context about a person or thing no longer get stuck while your journal considers new memories. it now fits source excerpts and existing memories within the available space before asking the model.
- the network page's pairing confirmation no longer asks you to compare a fingerprint nothing else shows; it points at the journal mark shown on the same page instead.
- first-run setup and the network page now show the plain "your journal" mark instead of an error message when your journal's mark isn't ready yet or can't be read.
- `solstone link status` now says "unknown journal seen at" an address, matching the wording used elsewhere.
- turning on "keep audio with no speech" now clears matching audio from your pending removal list, not just future recordings.
- transcribing everything at once now finds audio that was stored directly under a day instead of grouped by device, rather than silently skipping it; and a day the journal could not scan for recordings is now reported instead of silently counting as nothing to transcribe.

## [2.0.8] - 2026-09-16

### Added

- pairing and `solstone link status` now explain more of what they find: why no reachable address could be used, when something else answered where your journal was expected, whether this device is unpaired or your journal is only unreachable, and how to pair again. a sighting through the relay is called out as weaker evidence than an address on your own network. linked devices are also told when your journal cannot check its paired-device list or when they are no longer paired.

### Fixed

- "keep audio with no speech" now works from storage settings: when it is on, that audio stays off the deletion list, anything already listed comes off at the next daily rebuild, and the home page and first-run setup describe the setting accurately. nothing on the list is deleted until you say so, and an existing choice to keep this audio is preserved.
- a transcript or `journal grab` no longer says missing original media was removed by retention when the reason is unknown. for deletions made through your journal from this release on, it shows the saved deletion reason; otherwise it simply says the media is no longer in your journal. a picture, recording or video that stops arriving partway through `solstone link serve` now fails to load instead of appearing complete.
- a day no longer retries forever when punctuation or accents kept a recurring person or thing from matching. a memory is now treated as a repeat only when its words, day and relationship all match, so the same words can still belong to another day or relationship.
- on linux, pressing "install local model" started local setup, and setup stopped a few seconds later, every time. trying again, restarting your journal and rebooting all did the same, and installing from the terminal with `journal install-provider local` was the only way through. this release fixes that install failure.
- the import page's progress panel stayed on "preparing…" for the whole import and after it had finished, and reloading the page left it there. it now follows the import as it runs, and once it finishes shows what the import wrote, with links to browse what was imported or import another source.

## [2.0.7] - 2026-09-15

### Added

- `journal doctor` now reports when a linked device cannot sync a recent day because that day in your journal cannot be read, naming the day and linked device. the device can appear offline; until this release, the journal kept no note of why.

### Changed

- an entity now opens with its 50 most recent moments and tells you when older ones are available. choose show all to load the rest.

### Fixed

- transfers to a journal you have already paired with are no longer refused just because recordings from one source on different days share the same start time and length. two recordings from one source on the same day with the same start time and length are still refused, and the message names the day.
- moving recordings and pictures to your backup, and restoring them, now handles the same cross-day case.

## [2.0.6] - 2026-09-15

### Added

- `journal health` now shows how many segments are still waiting to have their audio transcribed or pictures described, instead of only reporting once everything is caught up.

### Changed

- the agent-connection permissions announced in 2.0.5 are not available yet. this release does not turn them on.
- daily processing now waits until each part of the day has been saved before calling the day complete, and interrupted work resumes without starting over.
- default importance settings for screen categories now take effect during picture description, so categories set to low importance capture fewer pictures, and ignored categories are skipped while still keeping the first picture of each capture.

### Fixed

- unless you've set processing to deferred, work interrupted by a restart now resumes the next time your journal starts, instead of waiting until the next day.
- `journal doctor` now identifies audio that cannot be transcribed, instead of leaving it in a retry loop that cannot succeed.
- reprocessing a past day no longer says the work is queued when no model is chosen, or when this copy of the journal is following another machine.

## [2.0.5] - 2026-09-14

### Added

- agent connections now have read-only permissions you can set, review, or clear before they search or fetch from your journal. each connection sees only the tools its current permission allows.

### Fixed

- pictures from your screen no longer stall before description when the journal runs with detailed diagnostics. journal health now also recognizes pictures that were already handled another way instead of leaving them marked as waiting.
- when a connected device asks for too many things at once, `journal doctor` now identifies the connection and explains that it stayed up.

## [2.0.4] - 2026-09-13

### Changed

- encrypted backup setup now gets restic from `updates.solstone.app` instead of github.

### Fixed

- details your journal remembers about people could be updated without the passages behind them. those source passages now take priority, and a malformed memory entry stops the whole update before anyone's memory is partly changed.
- support reports opened from an error now keep the page, error code, and recent error text from that failure, even if you move elsewhere before sending.
- long or structured text sent to a local model now gets progressively shorter working copies if the model still says it is too large, instead of stopping after the first size error.

## [2.0.3] - 2026-09-12

### Fixed

- on apple silicon, local transcription no longer gets turned away because available-memory readings dip below a fixed threshold.
- journal health no longer reports false long gaps or places activity in the wrong hour when your local clock differs from utc.

## [2.0.1] - 2026-09-11

### Added

- you can now install a local model from thinking in your journal, see download progress, cancel setup, and choose it once installed. interrupted setup offers a retry, and a failed check no longer says your computer is unsupported.

### Changed

- "report this" and the support page now let you review a report in your journal, edit its recent error lines, and continue to the support website. the journal's built-in support agent and ticket controls are gone.

### Fixed

- generated text now replaces its previous version in one step, avoiding a partly written entry in your journal. a failed save no longer appears first as completed work.
- when a model returns structured results in the wrong format or cuts them short, the journal tries once more before stopping.
- on linux, text that is too long for a local model now gets a shorter working copy instead of stopping immediately. the original journal text stays intact, and work that still cannot fit reports why.
- on apple silicon macs, local transcription can start when there is enough memory. the journal had treated the memory check as unavailable. transcription also follows your saved choice of where it runs.

## [2.0.0] - 2026-09-10

### Changed

- the journal-access command is now `solstone` only. `sol` as a command name is gone, with no alias: a script, cron job, or muscle memory that still types `sol` needs to type `solstone` instead. `journal` is unchanged: it is still the journal's own command, separate from day-to-day journal access. `solstone call <app> <verb>` is the form that used to be `sol call`. the solstone app on your devices is unchanged by this rename.
- chat is gone. you have a working chat today. this upgrade takes it away. the chat bar in your journal, the chat page, and `solstone chat` are gone. on iphone, the ask bar on the day home is gone too, and nothing takes its place. that screen is your day.
- chats you already have in your journal stay on your disk, untouched. they are no longer shown, and they no longer come up in search.
- solstone is a personal memory platform. to ask questions of your journal, use your own agent, or the command line.
- filing support through the chat bar is gone. compose, review, and send now happen on the support page. the review card shows every field and every diagnostic value before anything leaves your machine.
- chat requests to your phone are paused, not gone.
- the timeline view is gone. your journal no longer picks a headline event out of every five-minute slice, or picks the few events it judged most important to stand for a day, a month, or a year. the timeline entries it already wrote stay on your disk, untouched, and nothing reads them. a link that used to open a day in the timeline opens it in the transcripts view now.

## [1.0.22] - 2026-08-01

### Changed

- turning on confidential processing finishes on its own now. once you finish turning it on in your browser, your journal runs its check and shows "confidential processing is ready" when it passes, instead of stopping short until you press check again. that button is still there, and a setup that needs repair, or one still in progress, is left alone.
- your journal no longer gets you a Gemini key. that option is gone from the thinking app and from the command line. the scout program itself is still running. a Gemini key already saved in your journal keeps working, untouched, with nothing to re-enter and nothing to reconfigure. choosing Gemini and adding your own Google AI Studio key is unchanged: same field, same models, same check that the key works.
- pairing your browser with your journal, and sending pages to it that way, is gone. sol in the browser is on hold for now. pages already in your journal stay exactly as they are, searchable and readable.
- on an Intel mac, the journal now says plainly that Apple Silicon is what it needs on a mac, and points you at where it does run: an Apple Silicon mac, or supported linux.

### Fixed

- your journal turns away malformed device authorization it used to let through. an entry in its list of authorized devices could be damaged in a way that still read as a valid certificate. separately, a device whose pairing was stored as empty could skip the check that ties it to that list. both are refused now, before anything gets in. neither shape is one your journal writes, so a device you paired the ordinary way authorizes as it always has. if a device does stop authorizing after this update, pair it again.

## [1.0.21] - 2026-08-01

### Changed

- adding a device by hand is gone. the page in your journal that lists your devices no longer offers it, and the request behind it now refuses. pairing is how a device joins your journal.
- `sol export --to <url> --key <key>` is retired. it refuses now and points at the paired form instead. `sol export --to <label>`, sending to a journal you have already paired with, is unchanged and works as it always has.
- the part of your journal that carries the private network is now native Rust in place of Python. your paired devices reach your journal exactly as before, over the same private network, with nothing to re-pair and nothing to set up. it runs as a single program that starts and stops with your journal, with no Python in between.
- two devices with the same name are told apart now. a second device calling itself "iPhone" is listed as "iPhone (2)" rather than reading the same as the first. on a journal that already holds two devices sharing a name, one of them takes its number on its own the first time the journal starts after this upgrade, so a device whose name reads differently afterwards is that, not a fault. the name you give a device is the name that shows, and the name a device proposed for itself at pairing is noted separately.

### Fixed

- unpairing a device by name could take away the wrong device's access. when two of your devices shared a name, unpairing by that name acted on whichever one it found first. separately, a device that was reinstalled and paired again would revoke the older entry with the same name on its own, whether or not it was the same device. unpairing by name now only proceeds when the name points at exactly one device, and when it does not, it lists each candidate with the date it was paired and the exact command for the one you mean. pairing again revokes nothing, and an entry you no longer want stays until you remove it.
- speaker analysis works on your audio again. on the last two releases every clip was turned away at that step as invalid, so nothing was analyzed for who was speaking.
- a local model that has finished starting is left running. a model server that had loaded and was answering could be stopped about a minute later, because the check for whether there was room to start one was re-run against memory the model itself was now holding. it would start again and be stopped again, so a day's work could never finish and a backlog could sit still. that check now only decides whether to start a model, never whether to stop one that is already serving.
- an import you open while it is still working now says it is running. the import history listed it correctly, but opening that same import showed it as failed until it finished — on every file type, and most noticeable on longer imports. the page now also keeps up on its own while the import runs, instead of waiting for a reload. reported and fixed by ha-ye.

## [1.0.20] - 2026-07-30

### Added

- `journal reprocess <start> --through <end> --from-scratch --yes` redoes a range of days rather than one at a time. days queue oldest first and run one at a time, so a long range can take hours and the current day waits until it finishes. `journal top` and `journal health` show where it is.

### Changed

- importing from Granola is gone. Granola removed the local file access this import read from, and every remaining route to that data needs a paid Granola plan and a network call, which this import never made. a scheduled Granola sync goes with it, so nothing is left retrying every hour. Granola transcripts already in your journal stay exactly as they are, searchable and readable.

### Fixed

- an upload your journal turns away now leaves a trace. something can arrive carrying a key your journal does not know, or one that has since been withdrawn, and it is refused. until now that left no sign anywhere: no way to see it had happened, or how often. a refusal is now noted while it is going on, and again once it stops, with how many were turned away.
- what sol takes in on a paired device reaches your journal byte-for-byte. a read over the link could add two stray bytes to the front of a file while still reporting that the transfer finished.
- a day that stalled on a local model moves again. work could be handed to a model that was still loading and fail there, and in chat a reply that was still being written could be ended with an error while the answer arrived moments later. queued work now waits for the models it needs to finish starting instead of waiting on a timer, and a reply still being written is no longer read as a stopped one. when a day is held back for a retry, process now says so instead of reporting it queued.
- a model that declines a piece of work no longer has its refusal kept as the answer. text along the lines of "I cannot view images" could be written into your journal as a screen description, or come back in chat as a reply. that now ends with a stated reason and nothing written, and a model that keeps declining the same frame is no longer asked over and over.
- an import started while another one is running now waits its turn. it used to report that it started and then never run, and the file it came from could not be started again afterwards. an import that failed or never ran can now be started again, and a start that cannot be handed off to run says so instead of reporting success.

## [1.0.19] - 2026-07-29

### Added

- the entities overview in your journal now shows what each entity is, read from that entity's own record and never guessed from its name. an entity with no type of its own still appears in the list with everything else about it unchanged.

### Changed

- speaker analysis now uses the native helper only. if the helper is missing, damaged, or returns invalid data, journal startup and transcription fail loudly instead of falling back to the old python speaker path.
- new transcript headers name `solstone-core-speakers-analyze-v1` as the speaker-analysis producer whenever the helper actually ran, including when it declines speaker labels. transcripts with no speech-bearing statements still omit the field because no speaker-analysis producer touched them.
- long audio no longer quietly changes engines. with confidential processing turned on, audio longer than the confidential service accepts used to be handed to the built-in local engine instead. it now stops with a stated reason and the audio is kept as it is, so nothing gets processed somewhere you didn't choose.

### Fixed

- what sol takes in on your paired devices keeps reaching your journal. an unsteady connection could leave a transfer stalled and holding one of the journal's slots for incoming work indefinitely. enough of those and nothing arrived at all, with no error, and with pairing, the connection, and the device's last-seen time all still reading healthy until the journal was restarted. stalled transfers are now bounded and cleared, everyday arrivals have room reserved for them so long streams can't take every slot, and a stall that does happen is logged with how long it waited.
- a day sol is thinking through no longer stalls on unusual text. a stray half of an emoji, or another unpaired character, could stop the request while it was still being built on your machine, and the failure was reported against the endpoint, which never received it. that text is repaired before the request is built now, and text that was already valid is unchanged.

## [1.0.18] - 2026-07-28

### Added

- `sol link join` and `sol link serve` are now native commands, like `sol` and `solstone` before them. same commands, same pairing, and no python on any path they own.

### Changed

- `journal link` is gone. listing paired devices, checking a device's status, unpairing one, and seeing what's authorized now live in the network app in your journal, with no command-line equivalent. anything built on `journal link` needs the network app instead.
- the base install is thinner. `pip install solstone` no longer brings along the compiled cryptography and websocket libraries only the journal needs; they install with `solstone-journal` and `solstone-journal-cuda`, so a journal install is unchanged and pairing works the same way. anything that relied on those libraries being present in a base install needs a journal package now.

### Fixed

- installing the Apple Silicon `solstone-core` wheel no longer leaves its signing facts as a stray file in site-packages. the signing evidence stays in the release rail instead of the installed package.
- sol thinks through your days more reliably. a run through a local model, confidential processing, or an endpoint you bring could be refused for being too long: the length sol measured before sending came out under what the model itself counted, so sol now leaves room for the difference. a run could also stall on sol retrying a command in a form your journal doesn't accept; sol now gets the working form back instead.
- the voice evidence in your journal stays with the voice it came from. when your journal grouped a conversation's voices again and came out with a different number of them, statements could shift onto a different voice, either one it was still learning or a person you had already named. a voice now carries the statements it was built from, so this can no longer happen. entries from before this release that carry none are skipped rather than guessed at, and a maintenance pass recovers the ones it can.
- a day's record of sol's thinking is no longer cleared before its time. those records were aged by the date in their filename while the runs inside them could be from the last day, so a recent one could be removed early. a record is now kept unless everything in it is genuinely past the cutoff, and one that can't be read is kept rather than discarded.
- the apps in your journal read and behave better. faint text in the health logs, in empty-state messages, and on the body app's main button now has enough contrast to read; the charts in stats no longer overlap their own labels or push the page sideways on a phone; and tokens shows the day you're looking at, where an earlier day used to show today's numbers. Tab stays inside an open dialog instead of jumping out to the browser, the network app's pair dialog closes when you click outside it, and closing a dialog no longer leaves part of the page behind it unresponsive.

## [1.0.17] - 2026-07-26

### Fixed

- setting up your journal now finishes cleanly. two of its own steps were failing on every run, so setup reported a problem at the end even when your journal was fine, and on a Mac a brand new install could sit waiting at the last step and never finish.

## [1.0.16] - 2026-07-25

### Fixed

- pairing a device with your journal over your own network now completes. attempts your journal had already authorized were reaching the device as a failure, often reading there as a pairing code that had expired. every attempt that failed this way still left an authorized device behind, so open the network app and remove any unnamed devices you don't recognize.
- `sol link join` now reads a pasted pair link in full before it connects to anything. an address in the link that sits outside your own network refuses the whole link rather than being skipped, the identity of the journal you're joining is confirmed from the connection itself before the request goes out, and each run makes exactly one pairing request. a run that fails partway no longer leaves a half-written credentials folder behind.
- if you use Google as your AI provider, sol can think about your days. Google was refusing nearly every request sol sent about a day, so your days were taken into your journal and never thought through, while your journal's health still reported that sol could think.
- home now tells you when a day in your journal is stuck, or when it can't tell whether your journal is caught up. before, home could still show as healthy in both cases.
- on a Mac, doctor no longer warns that your `sol` and `journal` commands were installed by something else and asks you to run `journal setup`. every install done by the macOS app got that warning, and running setup would have replaced a working launcher.

## [1.0.15] - 2026-07-25

### Fixed

- installing with `uv tool install solstone` now puts the `sol` and `solstone` commands on your path. the 1.0.14 install could finish without them.

### Changed

- the main package now owns the public `sol` and `solstone` commands, and the native package owns the compiled program they run.

## [1.0.14] - 2026-07-24

### Added

- `sol` and `solstone` are now native commands on supported Linux and Apple Silicon Mac systems, with the same Python compatibility commands still available while the final porting work finishes.
- unsupported platforms now stop during installation with a clear message instead of installing without a working `sol`.

### Changed

- the native command package now owns `sol`, `solstone`, and `solstone-core`, so installs have one deterministic owner for each executable.

## [1.0.13] - 2026-07-24

### Added

- the `sol` command can now turn confidential processing on, check its verification again, turn it off, and show where setup stands.

### Changed

- thinking through a local model, confidential processing, or an endpoint you bring now fits each request to the model's real working limit. longer prompts and image-heavy work retry once at a tighter limit instead of repeating the same failure.

### Fixed

- confidential processing now renews its verification before it expires, so a journal can stay connected across long unattended runs. if verification cannot renew, the connection stays closed before any request is sent and recovers on its own after verification succeeds again.
- a routine confidential-processing status check now shows the operation phase without repeating its one-time setup link.
- damaged or empty screen video now reaches a finished error state instead of leaving the whole day waiting for analysis forever.

## [1.0.12] - 2026-07-22

### Added

- every release now publishes signed evidence of exactly what shipped at transparency.solstone.app. anyone can check a release against it independently.

### Changed

- one version number for the journal everywhere now. the pip-installed journal and the native journal apps used to count releases separately; from this release they share the same version, which is why the number jumps. same journal, nothing was skipped.
- on supported machines, the journal's index is now updated by new native code. what the index holds is unchanged, and a setting can put the previous indexer back at any time.

### Fixed

- a journal with leftover confidential processing settings, but with the built-in local model doing its thinking, could stop thinking entirely. sol now goes by where thinking actually runs, not by what's left in settings, so the built-in model keeps working. while confidential processing is on, switching providers now requires turning it off first, so a settings change can't leave the journal in that state again.
- the same leftover settings could quietly stall transcription while everything else looked fine, leaving new audio waiting. transcription now falls back to local speech-to-text in that state. the separate safeguard that decides whether audio may leave your machine is unchanged.

## [0.9.1] - 2026-07-22

### Added

- recurring voices now open in one who-is-this sheet from home, speakers, or a transcript. it shows the evidence, searches known people before offering a new person, keeps similar names separate only after confirmation, routes your own voice to its teaching path, and lets you preview, apply, or undo corrections across matching statements. speaker identification is also more cautious when voices sound alike.
- the journal now names which brain produced each new image description and each run of screen descriptions.

### Changed

- thinking status now agrees everywhere it appears. background checks, blank replies, and model readiness all resolve to one state with one next action.
- sol now suggests exact Gemini models instead of moving aliases and keeps confidential processing active while saving a model for later. confidential processing sets up verification on first use and names setup or integrity problems, while a failed local-model replacement leaves the working model available.

### Fixed

- image imports now reach each brain in a format it understands, including webp with local models. markdown with accented or non-latin text keeps the same size and grouping rules as other text, and an interrupted index update no longer leaves a partial result.
- links inside the journal on ios now open reliably instead of stalling. `journal doctor` now finds background launchers that keep reopening the legacy mac app, and a full index rescan explains why it found no new relationships and how to rebuild them.

## [0.9.0] - 2026-07-19

### Added

- the calendar day grid now reaches entities and news. pick a day on an entity to narrow its page to that day, and browse news one day at a time.

### Changed

- setting up a local AI model no longer loses your settings when two changes save at the same time, and the install status now reflects what's actually ready instead of showing a model as ready before it can run.
- speaker naming is more accurate. sol is less likely to mistake another person's voice for yours, and busy conversations with many similar-sounding voices now settle to the true set of speakers for you to review and confirm.
- on Linux, local speech-to-text now uses much less memory, so more graphics cards can run it on the GPU instead of the CPU. transcription quality is unchanged.

### Fixed

- when you send anonymous feedback, it now uses a generated handle instead of your device's name, no longer attaches diagnostic details automatically, and scrubs secrets from any error text before it's included.
- if a local AI model stops responding, your settings now show a repair action that gets it working again in place, without restarting your whole journal.

## [0.8.9] - 2026-07-17

### Added

- journal installs now carry a native `solstone-core` helper on Linux x86_64, Linux aarch64, and Apple Silicon macOS. the Linux wheels are static manylinux2014 builds, and startup now checks that the helper beside your active Python belongs to the installed `solstone-core` package before the supervisor touches the journal. the helper is installed and checked now; the journal does not use it for work yet.
- your journal can now keep older media in your backup instead of on disk. it's off until you turn it on: you set a media budget and a free-space floor, and when the original screen and audio files pass them, the oldest fully-processed media your backup has confirmed moves out, oldest first, with the local copy removed only after that confirmation. transcripts and everything else your journal holds stay where they are, and any offloaded day restores on demand. once media has moved, your backup holds the only copy of it: turning offload on walks through your recovery key first, offloaded media is pinned so your backup's normal rotation can't age it out, and a weekly read-back check samples the backup itself. if a backup lapses or a check fails, offload halts with nothing deleted and says so on the backup page, and turning your backup off now tells you what it holds the only copy of and offers to restore everything first.
- timeline, search, speakers, and reflections now show your days as a calendar grid. timeline reaches back through your whole journal instead of stopping twelve months ago, search lets you drag a date range right on the grid, speakers shows which days still need names, and reflections shows which weeks have one.

### Changed

- analysis that stops partway now picks itself back up. your journal sizes its analysis work to what your model can actually serve, treats a busy endpoint as busy rather than unreachable, and re-runs a failed day on the next daily pass, paying only for the frames that failed and keeping the ones that already worked. before, the densest screen days could sit unanalyzed indefinitely, and a day that failed stayed failed until you re-ran it by hand. after three tries your journal stops and the day completes with the gap named in its health summary rather than holding the day open.

### Fixed

- a segment whose analysis had failed could still be marked finished, and the check that removes raw media once it's processed trusted that mark. the mark is now written after every stage completes, and any unresolved error holds the raw media in place. your journal keeps raw media unless you've asked for it to be removed after processing, so that setting is who this reached. it's the same mark offload reads before any media moves.
- changing your retention settings from the backup page now saves. if you tried and got an error, this resolves it.
- naming yourself as a speaker now works on a fresh journal. before your voice had been identified, tagging a sentence as you failed on every sentence, which left no way to seed it. when detection can't find your voice, the speakers page and the `sol` command now name the next step rather than stopping.
- `journal doctor` now detects when the macOS app and the legacy background service both target one journal, and points to the single service removal step before other repair actions.

## [0.8.8] - 2026-07-16

### Added

- your journal now keeps pages from the solstone browser extension: what you read in the browser shows up in the timeline and transcripts, site by site, and sol's thinking works from pages along with everything else.

### Changed

- journal audio transcription now uses only the local Parakeet paths or the confidential lane; legacy Rev.ai/Gemini STT, default transcript enrichment, noisy-audio cloud upgrade, and the `google-genai` dependency were removed.
- machines below the local STT memory floor now surface a local/confidential setup requirement instead of falling back to hosted Google transcription.
- thinking now has one active brain for every task: bundled local by default, a personal OpenAI, Anthropic, or Google AI Studio key, or an owner-supplied OpenAI-compatible endpoint. legacy split lanes, tier and talent routing, Vertex support, and duplicate cloud-provider adapters have been removed.

### Fixed

- a key set for an owner-supplied thinking endpoint could appear in error details when a request failed. keys are now removed from every error, event, and trace.
- the settings page's data included whether cloud thinking keys were set. it no longer does; thinking is the only place that holds provider configuration.
- pointing thinking at your own compatible endpoint is more dependable: requests no longer carry local-only fields some endpoints rejected, and an endpoint that can't be reached now says so quickly instead of timing out.
- the bundled local model now downloads at full speed on first setup; some installs saw it crawl at a fraction of their connection's speed.

## [0.8.7] - 2026-07-15

### Added

- older journals with repeated copies of the same segment can now preview and safely remove only proven duplicates, including copies filed under different start times.

### Changed

- pdf imports now handle each page separately, keep extracted text distinct from model-assisted text, and preserve a page image anywhere a model helps.
- dated journal views now use one in-page date control, with day, month, and year zoom plus week-by-week movement for reflections.

### Fixed

- when sol sends the same moment again, your journal now reuses what it already has instead of creating extra copies.
- text, markdown, and document imports that produce nothing now say so clearly and can be retried without a false "already imported" result.
- private-network errors now stay contained, so one failed request no longer drops the whole link or forces repeat pairing.

## [0.8.6] - 2026-07-14

### Fixed

- on a fresh install, checking your thinking providers now reaches every provider instead of stopping before the checks begin.

## [0.8.5] - 2026-07-14

### Added

- confidential processing can now be enabled from the thinking app and includes a separate audio transcription switch. when audio transcription is on, that step uses the same verified confidential connection as thinking; the rest of audio processing stays local.
- you can now bring Apple Health exports and Oura into your journal, then explore sleep, activity, heart, recovery, and other signals by day or across trends. your raw-retention choice is enforced when the import is saved, saved health material has owner-only file access, and its summary cards stay out of sol's thinking.
- the home and entities views now show how people and organizations connect. identity changes keep a history, merges can be undone, and an ambiguous name waits for your choice before the journal changes anything.
- when you add a Google, Anthropic, or OpenAI key, the thinking app checks it before anything is saved. then you can choose from three model options or name a specific model, which is checked before it becomes sol's active brain.

### Changed

- sol now uses one brain chosen in the thinking app for each lane and no longer ranks or switches engines behind the scenes. older tier, routing, and fallback settings remain untouched but no longer steer model choice. if you bring a paid vendor key, some frequent work may cost more because it now uses the model you chose.

### Fixed

- long hosted backups and restores no longer lose access partway through. each job now uses narrowly scoped access that lasts for the operation, while older snapshots remain append-only.

## [0.8.4] - 2026-07-12

### Added

- when solstone suggests merging duplicate people or companies in your journal, you can now review several of those suggestions at once. select a batch and accept or dismiss them together instead of one by one; if some can't be merged, the rest still go through and the ones that need attention stay listed.

### Changed

- sol's chat replies now display formatting properly, so lists, emphasis, and code render instead of showing as raw text, and long code blocks stay contained inside the reply rather than stretching it wider. when you ask sol about your own life or history, it also now checks your journal by default instead of answering from general knowledge, while everyday conversation like greetings and follow-ups still answers directly.
- setting up local thinking now shows live progress while the model downloads and installs, picks up where it left off if you reload the page, and shows a clear error with a retry if an install doesn't finish.

### Fixed

- the words in your transcripts are never meant to appear in solstone's internal error reports. we closed a gap where a failed transcription could put a short fragment of that text into one, and made the guarantee structural: those reports now carry only the kind of error, never any of your content.
- local thinking and transcription handle their limits more honestly now. when a request is too long for the local model or your machine is busy, sol says so in plain words instead of showing a raw code; when local transcription can't finish a clip, sol keeps the audio and retries next time instead of quietly treating it as finished; and truncated local runs no longer leave partial results in your journal.

## [0.8.3] - 2026-07-10

### Added

- the journal now builds a rebuildable relationship layer from evidence already in your journal. it connects people, projects, decisions, and documents without invented links.

### Changed

- setup and thinking settings now separate the three ways for sol to think: local on this machine, confidential processing, or an engine you bring yourself. on capable machines, local setup starts in the background; when no engine is chosen, sol says so plainly instead of choosing one silently.

### Fixed

- local thinking on your own machine is steadier under busy stretches and backlogs. sol now keeps repeat loops from taking over a run, waits out brief overload, and avoids starting more work than the local engine can handle.
- on machines where local model work shares system memory, sol now waits for memory to free up before starting heavy work, instead of launching into out-of-memory failures.
- speaker review can get through the first speaker setup on fresh or migrated journals. it finds a starting voice sample quickly, plays audio from mac journals, and offers your own name when the journal is new.

## [0.8.2] - 2026-07-07

### Added

- sol now notices calendar and scheduling moments and files them as their own category in your journal, so appointments and plans are easier to find.

### Fixed

- the screen and combined-transcript tabs no longer go blank when a moment comes through in an unexpected shape. if you'd seen either tab empty out, this resolves it.
- the home page no longer shows the same thing to do twice across its "needs you" and "needs attention" lists.
- adding an alternate name to a person or company no longer trips a false "name already in use" warning against that same person or company. real conflicts between different ones still flag.
- local thinking on your own machine is more reliable. sol now uses the right runtime for your hardware instead of quietly falling back to cpu, and local requests that use time-like patterns no longer fail before the model starts.
- on linux, sol check no longer reports "no usable gpu" when the gpu is present but the current user lacks permission to reach it. it now flags this as a permission problem you can fix instead of a wrong "no gpu" verdict.

## [0.8.1] - 2026-07-07

### Added

- `sol check` (also `journal check`) gives a one-shot readiness verdict for whether this computer can run the journal with the bundled local models — a zero-install pre-flight you can run with `uvx solstone check`, human-readable by default or `--json` for agents.

### Fixed

- sol-only installs now render provider readiness in `sol call health summary` without importing journal-only model setup code.

## [0.8.0] - 2026-07-07

### Added

- journal search now starts with exact matches for agent calls and returns an honest zero when nothing matches, so agents can broaden their own query instead of getting silent near-misses.
- sol can now add local media, social, and ambient-sound hints to material already kept in your journal, using local model installs that stay on your machine.
- the journal can prepare and verify local vision and audio helper models from settings, including host-fit checks before a download starts.

### Changed

- journal screens now stay in one app frame, so moving between home, health, settings, search, transcripts, and the other screens is faster and steadier.
- media and social classification now use one shared prompt, so the same moment is described more consistently across install paths.

### Fixed

- search totals and segment details are now de-duplicated, so agent and journal search results no longer over-count the same stretch of the day.
- settings pages no longer flash or blank when switching views in the new app frame.

## [0.7.0] - 2026-07-05

### Added

- `sol doctor` and `journal doctor` now check that the installed packages fit together, and name the exact fix when they don't. the checks read only what's installed locally, nothing goes over the network.
- the `journal` command now refuses to start when an upgrade left packages out of step, and prints the fix command instead of running with mismatched pieces.

### Changed

- the journal is now its own package: install `solstone-journal` (or `solstone-journal-cuda` for NVIDIA GPUs) and sol comes included. bare `solstone` still installs just sol.
- the old install spellings (`solstone[journal]`, `solstone[journal-cuda]`, and `solstone-journal-host`) are retired. they now stop at install time with a message pointing at the new packages, instead of quietly producing an install missing the `journal` command.
- a sol-only install is much smaller: the speech models that used to ship inside every install now come with the journal, so a plain `solstone` install (and `uvx solstone` one-shots) drops from about 34 MB to about 3 MB, and journal upgrades no longer re-download models that haven't changed.

### migrating from an earlier version

if you already have solstone installed, run the one line that matches how you installed it:

```
pip uninstall solstone-journal-host && pip install solstone-journal
pipx uninstall solstone && pipx install solstone-journal && pipx install solstone
uv tool uninstall solstone && uv tool install solstone-journal && uv tool install solstone
```

## [0.6.24] - 2026-07-04

### Fixed
- if screen processing fell a few days behind, sol now catches up instead of stalling. it used to chip away at a backlog in one short nightly window, one piece at a time, so a pile could sit for days; sol now works through more at once and keeps going until the backlog clears.
- a stretch of the day still being processed is no longer mistaken for an empty one. sol used to sometimes mark that stretch done too soon, so what was on your screen never made it into the day's summary; it now waits and comes back, so the summary in your journal reflects the full day.

## [0.6.23] - 2026-07-04

### Added
- a browser observer can now sync to your journal even when the journal runs on a different machine. it reaches your home over the private relay and seals what it sends end to end, so the relay only moves the bytes and can't read them.

### Changed
- the journal's own screens and the customer-facing docs now follow the sol naming model: sol lives on your devices and keeps everything in your journal.

### Fixed
- sol reports its own health and a day's processing truthfully. status and health views now show a real state instead of an optimistic guess, a day where every image read failed is marked done-until-you-redo instead of looking stuck, and work that already retried and finished is no longer counted as a problem.
- your journal holds onto your data more safely. a single corrupt reading no longer aborts the whole day, imported data is checked against its fingerprint before it's trusted, a segment copy either finishes or leaves nothing half-written, backups keep the health record they used to drop, and older media is only cleared once sol can confirm the results derived from it are safely stored.
- hardened the journal's local connections. the local web surface now turns away requests from unexpected sites, audio and segment files are only served from inside your journal, and searching with an apostrophe no longer errors out.

## [0.6.22] - 2026-07-03

### Added
- you can now pair a device to your journal over a Tailscale network, not only a shared wi-fi. if your phone and your journal are on the same Tailscale network but different wi-fi, that direct connection now works for pairing.

### Fixed
- sol's summary of a day's processing now reflects what actually happened. the 'yesterday's processing' view used to flag problems on nearly every normal day, counting work that had already retried and finished, or that belonged to a different day, and cutting long lists short. it now shows only what genuinely didn't finish for that day, grouped by name with an honest count.
- sol gets through a full day's processing more reliably. scheduled work that didn't run at its set time is now retried instead of waiting out a full cycle, the switch to a new day at midnight no longer gets stuck, and if one step runs into trouble sol keeps going with the rest instead of stalling. work that sol used to occasionally lose track of now either finishes or is recorded as a clear failure.

## [0.6.21] - 2026-07-02

### Changed
- on linux, sol now uses a single local engine to turn your speech into text. it runs entirely on your own machine, and your audio never leaves it.
- the first time that engine runs, it downloads the model files it needs to work, the same as the previous engine did. that download only brings files in; nothing from your journal goes out.

## [0.6.20] - 2026-07-01

### Added
- on linux, you can now opt into an alternative local transcription engine. the default engine is unchanged.

### Changed
- sol now does less repeated work on the video and on-screen activity it takes in. it skips near-identical moments while keeping the ones where something on screen changed, so nothing that changed gets missed.

### Fixed
- catching up on past days is steadier. sol re-does only the parts of a day that didn't finish rather than walking the whole day from the start, and it skips audio it has already turned into text.
- if one audio file in your day couldn't be read, it used to be able to stop the rest of the day from being transcribed. now sol sets that one file aside and keeps going, so the rest of your day still becomes text in your journal.

## [0.6.19] - 2026-07-01

### Fixed
- a stretch of your day with nothing for sol to think about, like a quiet passage with no speech or one where your phone only had your location, used to keep the day from finishing. sol would keep re-trying that stretch and never mark the day done. now sol recognizes there's nothing there to read, marks that stretch done, and moves on, so the day completes.
- if one step sol runs on a stretch of your day kept failing, it could hold the whole day open, re-attempted each time solstone caught up and never finishing. now sol sets a step aside after it fails enough times in a row, so the day completes, and leaves it there to try again later. your transcript and media stay in your journal the whole time.
- asking sol to re-process part of a day is steadier now. it used to be able to get wedged partway and not restart, and now it recovers. and if an earlier version already left days stuck this way, running `journal backfill-processing-records` clears them so they can finish, previewing the change before you apply it.

## [0.6.18] - 2026-06-30

### Added
- you can now pair a device to your journal over your private network from the command line, even when that device isn't on the same local network as your home. your home opens a brief pairing window directly to do it, instead of relying on a short code that kept rotating, so it's more reliable and there's no shared code sitting anywhere in between. if the window isn't ready yet, pairing waits for it and tells you plainly when it's unavailable, rather than failing with a confusing error.

### Fixed
- your private network's status now stays honest while it's running. it used to be able to read as connected while the link that reaches your journal from afar was actually failing. now it tells those apart, recovers on its own when the link goes stale, and never puts access tokens or connection secrets into its status or logs.
- a local command that talks to your journal no longer waits forever if the journal stops responding. it now stops after a set wait and tells you "the journal didn't answer in time," instead of hanging.
- status about finishing up your days is honest now too. when sol re-processes part of a day or re-analyzes a transcript, a step that had only started, or hadn't been verified, used to be able to read as done. your health could even read as well while it hadn't. anything that hasn't truly finished and produced a result now shows as still running or as a clear error, and a day that didn't finish re-processing no longer reads as fully caught up.
- catching up on your days is steadier when something goes wrong. if sol gets stuck finishing one day, solstone now keeps working through the rest of your days instead of letting that one hold everything up, and a single stalled step can no longer tie up sol's daily work.

## [0.6.17] - 2026-06-29

### Added
- you can now begin pairing over your private network without waiting for the whole pairing to finish first. start it and carry on while it completes.

### Changed
- your home screen now shows your solstone's health as a single honest verdict. it rolls every signal into one line, always reflects the most serious thing happening, and never reads "everything's working" while something is failing or can't be checked. anything it flags is now a link you can follow to learn more or fix it, and it will tell you if sol has no working way to think. day-to-day activity counts moved off the glance so it stays focused on what needs your attention.

### Fixed
- deleting a location source now also removes location data that was bundled inside mixed mobile observations, where it used to be left behind.
- if an observer was running but its observations were silently never reaching your journal, solstone used to show it as fine, unknown, or stale. that state now shows up clearly wherever you check on solstone, in red, with what went wrong and how to recover.
- observations from a terminal or screen-only observer, which have no separate media to send, were being turned away and set aside. they're now accepted into your journal.
- when turning on your private network runs into a problem, you now get the specific reason and what to do about it, instead of one generic error message.

## [0.6.16] - 2026-06-28

### Added
- setting up solstone now gives your journal its own identity. you'll see your journal's mark, a small visual of two icons and two words derived from your journal's own key, and you can regenerate it until you like the one you get, then lock it in. your journal id comes from that same key, so it's unique to your journal and the same wherever it appears. after setup, your mark and journal id also stay visible where your devices connect to your journal.

### Changed
- if you run solstone fully on your own device, sol's local work, like summarizing your day and your weekly reflection, now stays on your device as intended even when no cloud key is set up. before, some of it could stop with a setup error. this keeps more of sol's work on your device.
- re-registering an observer after a restart or reinstall no longer creates a duplicate entry; it reuses the one already there. a new `observer reconcile` command also collapses any duplicate observer entries you already have.

### Fixed
- re-pairing a device after a reinstall or restore used to leave its previous credential active, so old credentials could accumulate over time. re-pairing now retires the credential it replaces, leaving one current credential per device.
- a chat reply that took too long to finish could later appear as the answer to a different message. that no longer happens. a reply that times out is now closed out cleanly and can't carry into your next message.
- when sol prepared a message to solstone support for you to review, it could be described as a failure to reach support even though the draft was ready. the wording now matches what happened: your draft is prepared for you to review and send.

## [0.6.15] - 2026-06-26

### Added
- you can now give any facet its own icon. open a facet's appearance settings, search the icon set, see each option in your facet's color, and apply the one you want. your emoji stays the default, so you can switch back to it anytime.

### Changed
- the menu in your journal's web app and your facets now show clean, consistent icons. each facet's icon comes from its emoji by default; the icons are simply a crisper way to render it.
- for new owners, the welcome now sets a more accurate expectation: sol's insight starts to feel useful after about a week, not the third or fourth week.

## [0.6.14] - 2026-06-25

### Added
- pairing a new device to your journal now matches how you're pairing it. pick phone, computer, or glasses, and solstone shows the right hand-off for each: a large QR code for glasses to point at, a copy-to-clipboard link for a computer, and the usual flow for a phone. and when your journal can be reached more than one way, you can pick which to use.
- solstone can now tidy up its own behind-the-scenes logs and caches on a schedule, so they don't pile up over time. in your storage settings there's a cleanup that removes only these dated housekeeping files (health logs, run logs, and similar caches) once they age out, on by default at 30 days. it never touches what sol has taken in or anything in your memories, only solstone's own bookkeeping. you can preview exactly what a cleanup would remove before anything is deleted, and run it by hand anytime.

### Changed
- your journal's web app is easier to read. text that used to sit on bright facet-colored fills (a selected facet, your chat bubble, the active settings tab) now has stronger contrast, the app matches sol pbc's current look, and a spot where the home screen could get clipped on a narrow window is fixed.
- sol now scopes each lookup in your journal to just the part it needs, rather than reaching across the whole journal at once. this keeps what sol reads tightly scoped, and keeps sol quick to respond even when your journal has grown large.

### Fixed
- a piece of work sol finished could show as failed even though it completed and saved its result. that's resolved; each run now reflects its true outcome.
- when a single activity spanned several facets, each of those facets' history could end up showing the same description copied from one of them. each facet now keeps its own accurate activity history.

## [0.6.13] - 2026-06-24

### Changed
- importing the same thing twice no longer doubles it up in your journal. when you import a file or paste text, whether from the web import page or `sol import`, solstone now recognizes content it has already taken in and skips it instead of creating a second copy. re-running an import that got interrupted picks up where it left off rather than starting over.
- imported items now get the right date straight from the file when solstone can tell. for filenames that already carry a full timestamp, exports from tools that stamp their own times, and media that carries the time it was taken, solstone reads the date directly instead of asking a model to guess it. anything ambiguous still falls back to a best guess as before.

## [0.6.12] - 2026-06-23

### Added
- a new way to run sol on a box that can't keep up with heavy local analysis in real time. pick "deferred" in your processing settings and solstone takes in your day exactly as before, in real time, nothing dropped, while the heavier analysis waits and runs in a window you choose (overnight by default) or while your display is asleep. your journal's health view shows how many segments are waiting and when they last caught up. built for owners running sol on their own hardware, like a single GPU, who want to observe all day and let the deep work happen while the machine is idle.
- while you're in deferred mode, if you ask sol about today and the answer would come up empty, sol now tells you it has taken your day in but hasn't analyzed it yet and will during your chosen window, instead of just coming back with nothing.

### Changed
- your journal's activity records read cleaner. a single moment used to spawn several near-duplicate entries that all shared one summary, including minor ones that didn't warrant their own; now only the ones worth their own entry get one, each described in its own words. existing records are untouched.

### Fixed
- running sol on a local model no longer stalls or comes back empty on a dense, busy day. on constrained hardware a packed day could overflow the local model and produce nothing for that stretch with an opaque error; the local model now sizes itself to your graphics card and fits each request to what it can hold, so a long day finishes cleanly. surfaced by an owner running this on an AMD card.
- the row of active-work dots next to the chat bar reflects what's actually running again. it had been collecting grey "finished" dots and replaying them every time you reloaded or restarted; now it shows only work in flight and clears each item as it finishes.

## [0.6.11] - 2026-06-23

### Changed
- a plain `solstone` install now carries only the thin client commands, `sol` and `solstone`. it no longer puts journal-host commands on your PATH. the `journal` and `mlx-vlm-server` host commands now come with `solstone[journal]` or `solstone[journal-cuda]`, through the new `solstone-journal-host` package. with `uv tool`, install with `uv tool install --with-executables-from solstone-journal-host 'solstone[journal]'`; with pipx, use `pipx install --include-deps 'solstone[journal]'`; with pip, `pip install 'solstone[journal]'` exposes them on its own.
- a couple of settings rough edges are smoothed. naming sol in the sol identity section now commits the name you typed when you press Enter, instead of quietly resetting it to "sol," and a quiet notification in the status-icon list now opens to its full text instead of clipping to a one-line snippet you couldn't expand.
- a day waiting on a local model that's still loading or installing now reads "try again" rather than "a setting's missing," so the days-that-need-a-hand list points you at the right next step.

### Fixed
- observer uploads are being saved to your journal again. on a 0.6.10 install, everything your observers took in returned an error and nothing new landed in your journal; this restores it. if you upgraded to 0.6.10, please install this update.
- on a Mac, your local "how sol thinks" choice sticks. on Apple Silicon it could silently fall back to "no provider chosen" even with a working on-device model; it now reads the actual model state on your Mac. linux is unchanged.
- a partial journal-host install now tells you what to do instead of looping. if the host pieces aren't fully in place, setup stops with reinstall guidance up front rather than starting and failing over and over.

## [0.6.10] - 2026-06-22

### Changed
- the feature that connects all your devices to your journal is now called your private network, in the labels, the setup screens, and the toggle. it's the same encrypted connection among your devices it has always been, just named for what it does. you'll see "your private network" where it used to say "private link."
- the journal backup feature is now called encrypted backup, and its setup copy reads the same way: only you can read your backup, not even sol pbc. nothing about how it works changed, just the name and the wording.
- your health page now reads "all data stored locally on your device" wherever it shows where your journal lives, and notifications now show as built in rather than coming later. the trust details didn't change, the wording is just clearer and current.

### Fixed
- the "minimum requirements" help link now opens a live page. if you're on linux without a supported gpu, the link shown when local models can't run pointed at a page that no longer existed; it now goes to the right support article so you can see what you need.

## [0.6.9] - 2026-06-19

### Fixed
- the error view on your health page now opens the way you'd expect. the "errors today" count jumps you to recent errors every time you click it, not just the first time, and each error row opens in place to show the full plain-language message (and the technical detail when there is one). before, some rows wouldn't open at all. the "api keys" link in settings also now jumps you to the right section on a repeat click.

## [0.6.8] - 2026-06-18

### Added
- you can now import a single image, and sol describes what's in it and adds the entry to your journal. drop in a png, jpeg, webp, gif, or tiff from the web interface or the command line, the same way you import a recording.

### Changed
- chatting with sol no longer makes you wait. when sol kicks off a longer piece of work from a chat, it tells you what it's doing right away and keeps the conversation open, then folds the answer back in once it's ready. the chat shows how many jobs sol has running so you can keep going in the meantime.

### Fixed
- settings now save again. for the past several days, changes you made in settings would quietly revert on reload, with no save button and no error to tell you why. this resolves the underlying cause, so every section saves and sticks.
- finishing the private link setup no longer looks unfinished. when you turned link on and paired a device, a leftover "continue to approve" prompt could linger next to the success message, and the pairing screen could show the wrong text and a code that didn't refresh. the screen now reflects what's actually happening.
- on linux, installing solstone with gpu support no longer fails partway through. some installs pulled a graphics runtime that didn't match the rest of the install, so transcription couldn't load. the install now keeps the pieces in step.
- previewing an import no longer imports it for real. on the command-line importer, asking for a preview while also passing the save flag would import the media live instead of just showing you what it found. a preview now always wins, so you can look before you commit.

## [0.6.7] - 2026-06-18

### Changed
- stretches where nothing on your screen changes (a long overnight, a static window left open) now fold into a single continuation entry in your journal instead of many near-identical ones. sol skips re-describing what hasn't moved, so those stretches process faster and your journal reads cleaner.

### Fixed
- imported recordings now get their own activity record. before, an imported meeting that ran as one continuous stretch could finish without an activity record for it; now it gets one like everything else.
- scheduled tasks that had quietly stopped running now run again on their own, with no action needed from you. an earlier change to how commands are named had left some saved schedules pointing at a form that no longer worked, and this repairs them.
- a settings change you made could be lost if another change landed at the same moment. settings now save one at a time, so concurrent edits all stick.
- your weekly reflection now completes and writes its summary reliably. before, it could spend its whole time budget looking in the wrong place and finish with nothing; it now reads from the right source and lands every time.

## [0.6.5] - 2026-06-17

### Added
- you can mark a single day to be processed again with `journal reprocess DAY --mark-updated`. it re-queues that day even if it already finished, so you can pick up a day that needs another pass without re-running everything.

### Changed
- when sol files something with solstone support on your behalf, you now see and confirm the exact message before it leaves your machine. sol drafts the report, your journal shows you the full contents plus the diagnostic details that would be attached, and nothing is sent until you press send. sol has no path to send on its own; pressing send is the only way anything reaches support, and you can cancel instead and nothing leaves.
- the local web interface no longer has its own password, login page, session cookie, or localhost-trust switch. once setup is complete, the local interface serves directly on the journal machine; linked devices continue to use their paired-device identity through link.
- the connection-and-health indicator now shows the sol ring, with the ring itself carrying live status: whether your journal is reachable, whether observing is healthy, and whether a quiet notification is waiting. it updates continuously while the page is open.

### Fixed
- closed a window during device pairing where someone on your local network could have placed themselves in the middle of the exchange. when a new device pairs with your journal over the local network, it now cryptographically verifies it is talking to your real journal and refuses to continue if anything doesn't match. if you pair devices on shared or untrusted wi-fi, please update.
- pairing a phone or tablet to your journal now works when the journal's machine has more than one network connection. before, the pairing code could advertise an address your other device couldn't actually reach, so the pairing would fail; it now offers every local address so your device can find one that works.
- your journal keeps making progress even when one piece of work stalls. before, a single stuck step (transcribing a clip, thinking through a day, or a model call that never returned) could quietly freeze that part of your journal for hours or days while everything behind it waited; now every piece of work has a time limit, a stall surfaces instead of hiding, and the rest keeps flowing. re-processing a day that had no new activity also no longer loops on itself.
- setting up a hosted service (private link or scout) from the web interface now works when your journal runs on a remote or headless machine. before, the approval step could stall at "setting up…" and never show you the link to continue; it now always gives you a one-tap link to approve.
- installing from source on an aarch64 nvidia machine no longer fails partway through, and transcription works there. if you ran into this, this resolves it.

## [0.6.4] - 2026-06-15

### Added
- `sol link serve --direct` keeps a linked machine's traffic on your private link's direct path and never falls back to the relay — useful when the journal's machine is reachable on the same network, so there's no dependency on the relay.

### Fixed
- an observer on a machine you've linked to your journal can now send everything it takes in over your private link, no matter the size. before, anything larger than a small message stalled partway and never arrived, so those observers couldn't finish uploading and uploads timed out; now they go through reliably. a separate cleanup issue that could leave a stale connection behind after a reconnect is also resolved.

## [0.6.3] - 2026-06-15

### Fixed
- a machine that reaches your journal over your private link now stays connected. before, that connection would go quiet after a minute or two and not recover on its own, so observers on that machine stopped reaching your journal; it now sends a steady heartbeat to stay alive and reconnects automatically if it ever drops, so they keep streaming without interruption.

## [0.6.2] - 2026-06-15

### Changed
- an observer running on another machine you've linked now streams to your journal over your private link. each observer is identified by its own handle, kept fully separate from the machine's link identity, so the two can change independently and one never stands in for the other. observers running on the same machine as your journal are unaffected. what your observers take in, and where your journal lives, are unchanged.

## [0.6.1] - 2026-06-15

### Changed
- desktop observers now use the journal's current callosum connection path,
  with the observer key kept in the authorization header.

## [0.6.0] - 2026-06-14

### Added
- you can now run sol from one machine against a journal that lives on another. once you've paired the two over your solstone private link, `sol chat` and `sol call` reach the remote journal the same way they reach a local one, with live progress and answers streaming back as sol works. a machine set up this way runs its own observers and its own `sol`, while its journal stays on the machine that holds it.
- managing your paired devices now has its own home in `journal link`: list what's paired, check a device's status, and unpair one when you're done with it. `sol link` stays the device-side command for joining and serving a link.

### Changed
- installing solstone now gives you the lightweight `sol` client by default. `pip install solstone` (or `uv tool install solstone`, or `uvx solstone`) installs a small client that talks to a journal running elsewhere, without the full set of components a journal host needs. to run a journal on this machine, install `solstone[journal]` for the full stack, or `solstone[journal-cuda]` for the version that uses your graphics card for transcription. the macOS app is unaffected; it still includes everything to run a journal.
- your journal's local web and api address is now reachable only from the same machine. the older option that opened it to your network behind a password is gone. to use a journal from another device, you now pair that device over your solstone private link, the same pairing flow as before, rather than opening a port. this is a tightening of how a journal can be reached; what your observers take in, where your journal lives, and what leaves the machine are all unchanged.

## [0.5.6] - 2026-06-14

### Added
- the backup page now lets you choose where your encrypted backup lives. keep using your own bucket as before, or pick solstone hosted, which is on the way and shown as coming later with a clear path back to your own bucket in the meantime.

### Changed
- the backup page got a clearer pass over its layout and wording, the routine actions sit apart from the one that erases a backup, and the page now carries the same naming as the rest of solstone, including the `journal backup` terminal command's help text.
- the link page now matches the rest of solstone's look. the pairing button and links on that surface read in the warm palette instead of an off-tone blue, so the page reads as one piece.

### Fixed
- pairing a new device over your solstone private link now completes instead of stalling. before, the join would reach your journal but hang for about half a minute and then give up; it now connects cleanly, with a plain one-line message if anything goes wrong. what travels and where your journal lives are unchanged; this is the connection itself finishing the way it should.
- the recovery-key Copy button on the backup page now copies your key, where before it could copy a stray bit of internal text. some loose setup labels that were never meant to show are gone too.
- when sol's background thinking is cut short at a budget or step limit, that run now closes honestly and its cost shows up on your spending view like any other. before, a cut-short run could sit in limbo and its spend never appeared, so your spending view was lower than what was actually used. a cut-short run now reads plainly as cut short rather than as a clean finish, and keeps whatever partial work it had.

## [0.5.5] - 2026-06-14

### Added
- before sol reaches solstone support on your behalf, it now asks first. reaching support is the one moment something may leave your machine, so sol offers it in the chat bar and waits for your yes; decline and the conversation stays entirely local. when you do say yes, the chat bar shows the reach-out plainly as it happens, and the offer survives a reload so you never lose your place.
- there's a new Thinking app in your journal that owns how sol thinks. provider, key, and on-device setup all live there now, with three clear lanes: become a solstone scout, bring your own key for Claude, Gemini, or GPT, or run local thinking models on your own device. first-run setup now routes you straight into Thinking to pick your lane instead of asking for a single key up front.
- you can now point the local (on-device) option at your own OpenAI-compatible server instead of the bundled engine. when you configure an endpoint, sol's generation and background thinking run there, including screen content for vision; transcription always stays on your machine, and there is no silent fallback to the cloud. it's your server, by your choice, and the local card spells out plainly what goes where.
- linux machines with an arm64 GPU (like the NVIDIA DGX Spark / GB10) can now run the local on-device option, and on-device transcription defaults to whisper on those boxes. previously these setups had no on-device path for sol's thinking.

### Changed
- pairing a new device over your home network is smoother and clearer. a brand-new device on your local network now reaches the pairing step to earn its credentials, the same step it always had to pass; it still has to present your one-shot pairing code, can only talk to the pairing endpoint, and your journal stays local-only until you pair. the pairing command now hands you a ready-to-use link to paste on the other device, and a refused or mistyped attempt now tells you exactly what went wrong instead of a generic error. a paired device also keeps both the name you give it and its own hostname, so they no longer overwrite each other in the list.
- setting up how sol reaches the world is reorganized around the apps that own each piece. Thinking owns scout and your provider setup, Link owns your solstone private link, and the old "your services" switchboard is gone; Settings now opens to a simple guide that points you to each app. the Thinking app also reads scout's real status directly (requested, invited, on), with a "check now" option, instead of guessing from local state.

### Fixed
- the web app's search summary now counts results correctly, reading "1 result" or "2 results" as it should.
- internal stability improvements.

## [0.5.4] - 2026-06-12

### Added
- you can now back up your journal to your own cloud storage, encrypted before it ever leaves your machine. set up a destination you own (an S3 or B2 bucket), and solstone keeps an encrypted copy there on a schedule, with restore and prune built in. you hold the keys: a daily key that runs the backup and a separate recovery key you save somewhere safe, and you need the recovery key to restore. nothing routes through sol pbc, ever; the backup goes straight from your machine to your bucket and back. set it up from the new backup page in your journal, or from the terminal with `journal backup`.
- your journal now has a "your services" page that gathers the optional extras you can turn on, like scout and your private link, in one place. each one shows whether it's on and lets you turn it on or off from inside your journal, with backup linked from there too.
- on-device transcription can now tell voices apart on its own. when the local engine handles your audio, it now labels who's speaking the same way the hosted option already did, so a conversation reads as a back-and-forth rather than one undivided block. this runs entirely on your machine; nothing new leaves it.
- the curation page now suggests when two speaker names look like the same person, alongside the facet and entity merges it already offered, so tidying up who's who has one clear place to happen. it only ever suggests; you decide.

### Changed
- solstone no longer includes todos, skills, routines, or the daily digest. these came out as a deliberate narrowing of what solstone does. anything you'd already saved under them stays untouched on disk; nothing is deleted.
- on Linux, the on-device (local) option now runs on your graphics card instead of the processor. it needs a usable GPU; a Linux machine without one uses a hosted option instead. on macOS, the local option runs on Apple's MLX, as before.
- turning on solstone scout is now a single sign-in link that works the same on every machine, including headless ones. the older code-based path could stall or report a confusing failure on some setups; that path is gone.

### Fixed
- a computer running more than one observer no longer blends them into a single stream. if you ran, say, a desktop observer and a terminal observer on the same machine, they could collapse into one and overwrite each other; each observer now registers itself and keeps its own identity. this happens locally on your machine; nothing new leaves it.

## [0.5.3] - 2026-06-10

### Added
- whether your journal is reachable over your local network is now a setting in journal settings, alongside everything else. it used to live only behind a command-line flag. the default is unchanged: your journal stays local-only until you turn this on.

### Changed
- your journal's own config is now the single source for your managed provider keys. a key set only in your shell environment, and not in your journal config, is no longer picked up. this keeps where your keys come from predictable, and your journal config the one place that decides. nothing about what leaves your machine changes.
- the words across health, settings, and sol now read "talents" where they used to say "agents," with a few labels clarified along the way (disk usage, error counts, and a stray "None" that no longer shows up on the command line).

### Fixed
- search in the web app works again. every search was failing with a generic error; this resolves the underlying cause, and results come back as they should.
- importing a transfer or peer archive now refuses anything that would write outside your journal folder. a malformed or hostile archive is turned away whole, writing nothing — your journal folder stays the only place an import can land.
- marking a todo done or cancelled when it was already finished is now refused with a clear message, instead of leaving it recorded as both at once.
- an entity active right now no longer shows "Last active: Tomorrow" in the evening. the day is computed on your local time, so it reads correctly.
- the chat box no longer shows a provider-setup notice as its placeholder on every page, and a day with nothing in it now gets the same friendly empty state as the other timeline views.
- on macOS, installing or upgrading the journal service no longer fails on a slow machine. some upgrades could stop on an input/output error while the old service was still unloading; this now waits and retries instead of giving up.

## [0.5.2] - 2026-06-05

### Changed
- terminal `sol chat` now runs through the same chat that the web app uses, so you get the same answer whichever way you ask. it shows its progress as it works and prints the final answer at the end.

### Fixed
- on-device transcription no longer splits words apart. transcripts from the local engine were coming through with letters scattered ("Tak ing out the m one y" instead of "Taking out the money"); new transcriptions now read as natural words and sentences. anything already stored garbled needs a fresh re-transcription to clean up.
- asking sol about your own journal now gets an answer. questions that look something up in your memory, like past conversations, your notes, a quote, or your name, used to get declined; sol answers them now. reflection-style questions are unchanged.
- on macOS, setup and upgrade no longer stall at the readiness check. a diagnostic step could take long enough to time out on a fresh or cold machine; it now runs in a fraction of a second.
- syncing a folder of audio now tells you what it couldn't read. `sol import --sync audio` used to fold an unreadable file in with the ones it intentionally skipped; an unreadable file is now called out on its own line, with a reason, and the per-file list shows up with `-v`. `--auto` guidance also works alongside `--sync --save` now.
- on Linux, installing or reinstalling the journal service no longer removes other services you set up. if you had your own solstone-related units, like a desktop observer or your own backup job, an upgrade could delete them. that cleanup step is gone.

## [0.5.1] - 2026-06-05

### Fixed
- macOS installs now get the same clean journal package as every other platform. the Apple Silicon wheel no longer carries retired internal talent prompts from an earlier build, so provider readiness stays available after install.

## [0.5.0] - 2026-06-05

### Added
- you can now point solstone at a folder of audio files and keep it in sync with your journal. `sol import --sync audio --path <folder>` shows what is new, and `--save` imports only what has not already been brought in.
- sol now surfaces suggested facets and entity merges for review, so organizing the journal has a clear place to happen.

### Changed
- provider readiness is now one signal across Settings, Health, support diagnostics, chat, and the command line. when a provider or model is blocking work, solstone shows the affected task and the next step instead of scattering the reason across pages.
- on Apple Silicon, the local setup path now matches the on-device engine the journal actually runs, including the right memory requirement before activation.
- transcription setup is more careful about memory. when the local model is a poor fit for the machine, solstone says so up front and points to a hosted option instead of trying to push through.

### Fixed
- provider settings load cleanly from a direct link and show each task's defaults.
- audio folder sync retires missing skipped files when the source folder changes, so a dry run does not keep warning about files that are no longer there.

## [0.4.10] - 2026-06-02

### Added
- pdfs and still images that come in with your day are now read into your journal and made searchable, the same way a transcript is. sol can find what a document or an image actually contains, not just that one was there. on a scanned pdf with no selectable text, sol reads the page itself. nothing new leaves your machine, and what's kept on disk is unchanged.

### Fixed
- if you run the on-device option on a Mac, it works again. on apple silicon, on-device thinking and vision had started turning away every request, so the day's processing stalled; this resolves it. and if the on-device engine ever restarts, your journal now catches up on anything it missed while it was down.
- solstone no longer tells you an update is available when there isn't one. if you were already on the latest build, or running a pre-release or development build that's ahead of it, the check could nudge you for nothing. it now points to an update only when a genuinely newer published version exists.

## [0.4.9] - 2026-06-02

### Fixed
- upgrading on macos is steadier when the journal service is already running. setup waits for the old service to finish unloading and uses the service's real start time, so a healthy upgrade does not stall at readiness.
- solstone raises the file limit for the installed journal service, giving long-running journals more room for observers, local providers, and background work.
- revealing a provider key in settings is now only visual. clicking the eye button no longer triggers an unwanted save, validation, or clear.

## [0.4.8] - 2026-06-01

### Fixed
- macos setup now tolerates a launchd race where the journal service starts and becomes healthy even though `launchctl kickstart` reports a transient error. setup trusts the supervisor readiness marker, so an upgrade can continue to observer registration instead of stopping at "service up failed".

## [0.4.7] - 2026-05-31

### Fixed
- upgrading over an older install no longer stops because the `sol` or `journal` shortcut in your shell points somewhere stale. setup now repairs the shortcuts it owns and keeps going, whether solstone came from the macos app or from the terminal.
- sol's background thinking can ask the journal for identity, routines, health, and talent context again. those approved journal tools were being turned away before sol could use them; now they work without widening what sol is allowed to run.
- fresh installs from PyPI resolve cleanly when pip chooses the dependencies. the journal now pins matching versions of a few libraries its thinking depends on, so install no longer lands on an incompatible mix.

## [0.4.6] - 2026-05-31

### Added
- you can now re-run sol's thinking on any day from the page, either "process now" to pick up where it left off or "redo from scratch" to start the day over. the same is available in the terminal with `sol reprocess <day>`.

### Changed
- your journal now tells you plainly whether it's caught up. the stats and health pages show an honest "is my journal caught up?" answer plus a "days that need a hand" list for any day it can't finish on its own, like one with corrupted data or a step that keeps failing. catch-up runs on its own in the background, never leaves older days behind, and `journal doctor` reports the same answer from the terminal.
- the on-device option is now a single "Local (on-device)" choice on both macOS and linux. on a Mac it now runs entirely on your machine, including sol's thinking, so the local-only path covers more of your journal without anything leaving your machine.
- on linux, the default on-device transcription now works the moment you install, with no extra to add. the runtime ships with the install and `journal setup` fetches the model. owners with an NVIDIA GPU can still opt into a GPU-accelerated build, and `journal doctor` now reports whether the default transcription runtime and model are ready.
- local journal commands now live with the journal service. things like navigating, routines, identity, on-device provider install, health, and stats moved from `sol` to `journal` (for example `journal navigate`, `journal health`, `journal reprocess`). the old `sol` forms now point you to the new one.

### Fixed
- your journal no longer shows finished work as still pending. days that had an earlier error but later completed were being counted as outstanding, so the backlog looked larger than it was. the count now reflects what's actually still incomplete.

## [0.4.5] - 2026-05-30

### Added
- you can now reach your journal from your phone or laptop even when they aren't on the same network as your home machine. setup lives at the connections page, which is now the single home for how you connect, your network access, and your paired devices. pairing shows a fresh code, lets you name each device, and lets you see and remove any device with one tap.
- the local model that runs entirely on your machine can now take in images as well as text, so the on-device option works on more of what's in your journal. nothing new leaves your machine.

### Changed
- the local model is now kept running for you in the background instead of starting up on demand, so it's ready the moment sol needs it. fresh installs launch it reliably the first time, and a model download now shows real progress instead of sitting at 0 percent through several gigabytes.
- diagnostics are now two clearer commands. `sol doctor` checks that the `sol` command itself is working, from anywhere. the new `journal doctor` checks the health of your journal and its background service. each asks only the question that fits where you run it, so neither raises a false alarm.
- the entities and devices views read more clearly: plain empty states when there's nothing yet, a retry when something fails to load, and detaching a facet now spells out what will happen and offers a one-tap way to undo it.

### Fixed
- your journal now shows when a moment has been transcribed but not yet thought through, instead of looking finished, and catches those moments up on its own. day-by-day status and the transcripts view reflect this honestly, so nothing sits half-processed without you knowing.

## [0.4.4] - 2026-05-27

### Changed
- when sol is catching up on a backlog, today's thinking no longer waits in line behind it. on a busy journal, or right after an install, the day's catch-up work and sol's thinking on fresh observations now run alongside each other, so new moments get attended to in seconds instead of waiting hours.

### Fixed
- transcripts come through on every audio format again. if you run a transcription backend other than whisper, some audio was making it into your journal but quietly producing no transcript. this resolves it, so the moments you spoke are written down the way you'd expect.
- upgrading from an older install no longer trips a setup check. if you first installed solstone a different way and then moved to the current method, `sol doctor` now adjusts the older `sol` and `journal` shortcuts for you instead of stopping. if you hit this, this resolves it.

## [0.4.3] - 2026-05-27

### Added
- a dedicated reader for facet newsletters at `/app/news/`. reverse-chrono index across all your facets, per-day detail with a copy button and a pdf download, and a sample newsletter so you can see the shape before your first one lands. newsletters sit next to reflections in the sidebar.

### Changed
- the participation tab on an activity now shows a structured list of people, grouped into attendees and mentioned, with a short note next to each name about how that person showed up in the activity. low-confidence entries appear muted with a "less certain" tag, and empty or unavailable states read in plain language instead of raw json.

### Fixed
- weekly reflection writes a full reflection to your journal again. on busy journals it was running out of room mid-gather and either saving nothing or saving only a short summary; both paths are resolved, and the reflections page renders again.
- attendee lists are stricter about who counts as an attendee. someone whose name only appeared in a transcript, without other corroboration, is now demoted to mentioned rather than surfaced as an attendee. reported by Ryan during a walkthrough.
- background work sol runs through google (morning briefings and other scheduled talents) no longer fails silently on a size limit. a request-budget calculation was landing one over the supported maximum, rejecting every call on the default settings; the calculation is corrected.
- sidebar labels in the expanded menu no longer truncate. entities, transcripts, and other longer labels show in full at narrower window widths. reported by Ryan.

## [0.4.2] - 2026-05-26

### fixed
- on a fresh install, `journal setup` could stop on a doctor check that flagged the `sol` command on your machine as out of place — even when it was the one journal had just put there. if you hit this setting up 0.4.1, this resolves it.

## [0.4.1] - 2026-05-26

### fixed
- some 0.4.0 installs didn't come back up after upgrading — sol wouldn't start, and journal commands timed out. this resolves it.

## [0.4.0] — 2026-05-26

### changed
- **service commands moved fully to `journal`.** Service commands (supervisor, cortex, heartbeat, setup, transcribe, services, etc.) are no longer surfaced under `sol` — they live exclusively under `journal`. Your existing solstone service migrates itself automatically on the next service restart; no action needed.
- `journal start` is now the canonical run command (replaces `journal supervisor` as the service-unit entry point — old units self-migrate).
- the `sol` CLI continues to be your day-to-day surface (chat, call, top, import, search across the journal).
- cogitate is now baseline — the openhands-sdk runtime that powers sol's tool-calling agents ships in the wheel, so a fresh install with a hosted provider key runs cogitate immediately with no extra install step. wheel size grows by about 337 MB on install to carry openhands-sdk, litellm, and their transitive dependencies.
- minimum python is now 3.12 (was 3.11) — required by the openhands-sdk runtime that ships baseline. if you installed solstone with a 3.11 interpreter, reinstall under 3.12+ before updating.

### removed
- `sol <service-cmd>` paths typed by a human now redirect to `journal <cmd>` with a clear error and exit non-zero. Service units still pointing at the old paths self-migrate; nothing on disk breaks.
- the built-in `sol observer install` command is gone. linux and tmux observers now install from their own published packages: `pipx install solstone-linux` (or `solstone-tmux`), then `solstone-linux install-service` (or `solstone-tmux install-service`) pairs with the running journal. the macOS observer continues to come from the signed app bundle at solstone.app/observers.
- the bundled per-provider install commands are gone — `sol call settings providers install` now accepts `local` only (cogitate runs out of the box for hosted providers with a key set), and `uninstall`/`disable`/`enable`/`validate-key` are removed entirely. local install continues to work via `sol call settings providers install local`.

## [0.3.10] — 2026-05-26

### Added
- **journal CLI** — `solstone` now installs two CLI binaries: `sol` (the day-to-day surface for talking to your journal — chat, call, top, import, etc.) and `journal` (host operations — supervisor, setup, install-models, the daemons that tend your journal). `sol --help` shows both surfaces; `journal --help` shows just the host commands. Existing `sol <cmd>` invocations all keep working. Internal docs and scripts use `journal <cmd>` for host operations going forward.

## [0.3.9] - 2026-05-25

### Added
- solstone now has a "services" layer for the optional cloud-backed extras sol pbc offers alongside your local solstone. today that means solstone scout, the alpha-tester program that provisions a Google Gemini key for you and unlocks scout-only features. services are off by default; you turn them on from `services.solstone.app` or `sol services enable scout`, and solstone itself still runs entirely on your machine.
- you can now move days or whole journals between your own machines, and connect an observer on one machine to a journal on another, over a direct private link between your devices. `sol link join` pairs them; `sol transfer send --to <peer>` and `sol export --to <peer>` push from one to the other. revoking a paired device at the `/link` dashboard, with `sol observer revoke`, or with `sol call link unpair` cuts the connection at TLS the moment you revoke.
- a new "Local (on-device)" provider runs sol from a bundled `llama-server` on your own machine with a pinned Qwen model. zero-egress: when sol is set to local, it never falls through to a cloud provider.
- a new daily `journal/identity/health.md` surface tells you whether solstone is OK at a glance. sol reads its own signals, auto-recovers from things like stuck transcripts, and the home page and morning briefing now read its summary.

### Changed
- a few of the surfaces you touch most are now more direct. creating a facet lands you on a real detail page that confirms what you just made and offers next steps. clicking a "needs you" item on the home page opens a fresh chat with editable starter text already in the box (not as ghost placeholder), and sol knows which item you came from. each modality on segment-detail pages has its own "analyze now" button so you can re-run analysis on one part of a day without dropping to a terminal. the health, tokens, and service-log pages were rebuilt around a glance row that answers the first question (is solstone OK, is this costing too much, where did the pipeline fail) with the detail kept under progressive disclosure; service log lines now carry severity colors with screen-reader announcements on errors.

### Fixed
- segments that were already analyzed sometimes painted as still-pending on the day timeline; they now render correctly. audio playback on segment pages now shows the real duration and the right format, transcript lines no longer carry a doubled timestamp, the day view scrolls naturally on short windows, and a cold-load race on transcripts pages is resolved. internal stability improvements across providers install, background tasks, and the convey wizard.

## [0.3.8] - 2026-05-22

### Added
- you can now run sol's on-screen analysis fully on your own Mac. on Apple Silicon with at least 16 GB of memory, "MLX (Local, Apple Silicon)" appears in Settings under Providers; choose it once, sol downloads a local model in the background, and from then on the part of sol that makes sense of your screen runs on your machine, with nothing sent to a cloud provider. it's opt-in and covers vision today; the rest of sol stays on whichever provider you've chosen.
- you can now power sol with Anthropic or OpenAI without installing anything extra. choose the provider in Settings and solstone sets it up for you, with no separate command-line tool to install first. running on a hosted Google key needs no extra setup either.
- `sol setup --clean-uninstall` removes the pieces setup added to your machine, behind a confirmation that lists exactly what it will remove. your journal is never touched.

### Changed
- the timeline view is rebuilt. it opens straight into your real journal, fits any window from a phone-width pane to a wide desktop, and every entry shows which AI produced it with a link to that day. when sol finishes summarizing a new day, the view updates on its own.
- long todo lists now load fast and stay readable: solstone shows the most recent items first with a "show more" control for the rest, instead of rendering everything at once.
- api keys in setup and Settings are now masked as you type, and the validate button tells you plainly whether the key connected or failed.
- on Linux, bringing an observer online no longer needs git or a build step on the host; observers now install straight from their published packages.

### Fixed
- video and audio in your journal that showed "format not supported" now play. some entries with video or audio hit this; it's resolved.
- on installs from PyPI, sol's meeting-screen analysis was coming back as freeform notes instead of the structured entries it was built to produce. the missing piece now ships with the package, so meeting frames return to their intended shape.
- transcription that gave up on a long, dense stretch of audio now retries and recovers, so days that previously failed to transcribe complete. this also recovered a backlog of past days that had errored.
- pages that occasionally didn't finish loading now load cleanly.
- on some machines the background service could stop overnight and not restart; it now restarts as intended.
- pairing a phone by QR code now works in Safari on iPhone and Mac, where the code could previously render too small to scan.
- internal stability improvements, plus quieter local logs.

## [0.3.6] - 2026-05-18

### Changed
- solstone now uses each provider's current models, and the structured results sol asks providers for are validated the same way across every provider, including the backup one. this makes the AI features more reliable, with no change to how you use solstone.

### Fixed
- in some cases what sol wrote to your journal from a screen could be off. a frame with little on it could pick up names from your own contacts as if they'd been on screen, and an occasional runaway from the model could write a long block of repeated text into an entry. both are now caught before anything is written, so your journal reflects what was actually there.
- when sol fell back to a backup AI provider for a task that involved an image, the image could be left out of the request, so the result was a confident guess instead of something grounded in what was on screen. images are now sent correctly on every provider, and structured results from the backup provider are read correctly.
- upgrading solstone over an existing install now works cleanly. before, an upgrade could stop partway: setup could wrongly report that port 5015 was in use when it was solstone's own running service, and re-registering this machine's observer could fail as "already exists." if an upgrade left you stuck, this resolves it.

## [0.3.5] - 2026-05-17

### Added
- a new data-flow page explains, in plain language, what solstone sends to your chosen AI provider and what never leaves your machine. it covers local-first processing, that each task is scoped (not your whole journal), that the keys and the account are yours, and the things sol pbc is bound never to do with your data. it's linked from setup, the install guide, and the readme so you can read it before you connect a provider.
- the install guide now has a section on how to power sol: starting with a hosted provider key is recommended, running fully local is a real supported goal but not yet the default daily experience, with a heads-up on the hardware that takes. setup and the api-key settings now also tell you, per provider, to use a developer api key from the provider's console rather than your consumer chat login, with the right console link for each.

### Changed
- in-app support and feedback now point to support.solstone.app, and that's the default in support settings for new journals. if your settings still point at the old support address, nothing breaks and you can leave it as is. setup, the install guide, and the readme now also lead with following and tagging @solstone.app on Bluesky for feedback, then GitHub issues, then the support site.

## [0.3.4] - 2026-05-16

### Added
- a fresh journal now opens with a useful set of starred apps in the nav rail instead of a blank one. if you've already arranged your own starred apps, your choices are left exactly as they are.

### Changed
- the deprecated `precision` setting for parakeet transcription has been removed. `quantization` (auto, fp32, or int8) is the setting to use. if your journal config still carries the old `precision` line it's now simply ignored, with no change to how transcription runs.

### Fixed
- browsing back from the all-facets entity edit view now returns you to the entity you were looking at, in the same facet. before, back could land you on a different view.
- the bundled `transcripts read` documentation now shows the correct options. the previous example listed the wrong units for `--start` and `--length`, so following it as written would have failed.

## [0.3.3] - 2026-05-16

### Added
- a validate button now sits next to the gemini api key on the setup page, so you can confirm the key works before finalizing.

### Changed
- the setup page is reworked: cleaner typography, retention preferences as three explicit choices (always keep, keep for a set number of days, don't retain), enter-to-submit from any field, and your journal version and path surfaced up top.
- a fresh `sol setup` now installs the solstone bundle into all three coding-agent configs (claude, codex, gemini) at once, and lands the per-talent skill files in your journal so sol's sub-agents can find them.

### Fixed
- the setup page works end-to-end on a fresh install. earlier builds had a silent javascript bug that left the validate button, retention radios, and finalize submit unresponsive.
- on macos, your local timezone now resolves correctly on first setup. earlier installs could land in utc because the resolver missed where macos stores zone data.

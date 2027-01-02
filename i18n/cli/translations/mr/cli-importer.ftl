journal.cli.doctor.backlog.backfill.consolidation.failed = जुन्या इतिहासातील घटकांचे अपडेट अयशस्वी झाले: { $error }

journal.cli.doctor.backlog.backfill.consolidation.fix = वरील त्रुटीचे कारण दूर करा, { $path } असल्यास काढून टाका आणि पुन्हा प्रयत्न करण्यासाठी तुमचे जर्नल रीस्टार्ट करा

journal.cli.doctor.backlog.backfill.consolidation.unreadable = जुन्या इतिहासातील घटकांच्या अपडेटची स्थिती वाचता आली नाही: { $error }

journal.cli.doctor.backlog.band = { $recording_count ->
    [one] गट { $band }: { $recordings } भाग तयार / { $recordings_left } बाकी, { $outputs } दैनिक { $output_count ->
        [one] आउटपुट
       *[other] आउटपुट
    } तयार / { $outputs_left } बाकी, { $activities } { $activity_count ->
        [one] ॲक्टिव्हिटी
       *[other] ॲक्टिव्हिटी
    } बाकी, { $requests } मालकांची { $request_count ->
        [one] विनंती
       *[other] विनंत्या
    }, { $permission } परवानगीच्या प्रतीक्षेत, { $prerequisites } पूर्वअटींच्या प्रतीक्षेत
   *[other] गट { $band }: { $recordings } भाग तयार / { $recordings_left } बाकी, { $outputs } दैनिक { $output_count ->
        [one] आउटपुट
       *[other] आउटपुट
    } तयार / { $outputs_left } बाकी, { $activities } { $activity_count ->
        [one] ॲक्टिव्हिटी
       *[other] ॲक्टिव्हिटी
    } बाकी, { $requests } मालकांची { $request_count ->
        [one] विनंती
       *[other] विनंत्या
    }, { $permission } परवानगीच्या प्रतीक्षेत, { $prerequisites } पूर्वअटींच्या प्रतीक्षेत
}

journal.cli.doctor.backlog.caught = सर्व अद्ययावत आहे

journal.cli.doctor.backlog.caught.capped = { $day_count ->
    [one] सर्व अद्ययावत आहे; { $days } दिवस { $unit_count ->
        [one] मर्यादित दैनिक युनिटसह
       *[other] मर्यादित दैनिक युनिटसह
    } पूर्ण झाला
   *[other] सर्व अद्ययावत आहे; { $days } दिवस { $unit_count ->
        [one] मर्यादित दैनिक युनिटसह
       *[other] मर्यादित दैनिक युनिटसह
    } पूर्ण झाले
}

journal.cli.doctor.backlog.change.recorded = { $location } येथे { $name } ने बदलाची नोंद केली आहे; तो दिवस पुन्हा प्रोसेस करण्यापूर्वी ती नोंद सोडवा

journal.cli.doctor.backlog.change.started = { $location } येथे { $name } ने बदल सुरू केला असावा, पण तो पूर्ण झाल्याची पुष्टी झाली नाही; पुन्हा प्रोसेस करण्यापूर्वी सुरू असलेला बदल सोडवा

journal.cli.doctor.backlog.checked = अलीकडचे काम तपासले

journal.cli.doctor.backlog.checked.capped = { $day_count ->
    [one] अलीकडचे काम तपासले; { $days } दिवस { $unit_count ->
        [one] मर्यादित दैनिक युनिटसह
       *[other] मर्यादित दैनिक युनिटसह
    } पूर्ण झाला
   *[other] अलीकडचे काम तपासले; { $days } दिवस { $unit_count ->
        [one] मर्यादित दैनिक युनिटसह
       *[other] मर्यादित दैनिक युनिटसह
    } पूर्ण झाले
}

journal.cli.doctor.backlog.deferred = { $location } येथे { $name } थांबले; लोकल दिवस बदलल्यावर पुढच्या फेरीत ते पुन्हा प्रयत्न करू शकते

journal.cli.doctor.backlog.deferred.reason = { $location } येथे { $name } या कारणाने थांबले ({ $reason }); लोकल दिवस बदलल्यावर पुढच्या फेरीत ते पुन्हा प्रयत्न करू शकते

journal.cli.doctor.backlog.eligible = { $location } येथे { $name } थांबले; पुढच्या पात्र फेरीत ते पुन्हा प्रयत्न करू शकते

journal.cli.doctor.backlog.eligible.reason = { $location } येथे { $name } या कारणाने थांबले ({ $reason }); पुढच्या पात्र फेरीत ते पुन्हा प्रयत्न करू शकते

journal.cli.doctor.backlog.empty.date = एकही नाही

journal.cli.doctor.backlog.exhausted = आपोआप केलेल्या पुन्हा प्रयत्नानंतरही { $location } येथे { $name } थांबले; { $command } चालवा

journal.cli.doctor.backlog.exhausted.reason = आपोआप केलेल्या पुन्हा प्रयत्नानंतरही { $location } येथे { $name } या कारणाने थांबले ({ $reason }); { $command } चालवा

journal.cli.doctor.backlog.hold.retry = { $day }: { $reason } (पुन्हा प्रयत्न: { $unit })

journal.cli.doctor.backlog.inventory.partial.current = { $quantity ->
    [one] { $total } पैकी { $inspected } दिवस तपासला ({ $oldest } ते { $newest }), { $as_of } पर्यंतची स्थिती; { $bands }; अपूर्ण तपासणी; बाजूला ठेवलेले: { $holds }
   *[other] { $total } पैकी { $inspected } दिवस तपासले ({ $oldest } ते { $newest }), { $as_of } पर्यंतची स्थिती; { $bands }; अपूर्ण तपासणी; बाजूला ठेवलेले: { $holds }
}

journal.cli.doctor.backlog.inventory.partial.current.clear = { $quantity ->
    [one] { $total } पैकी { $inspected } दिवस तपासला ({ $oldest } ते { $newest }), { $as_of } पर्यंतची स्थिती; { $bands }; अपूर्ण तपासणी
   *[other] { $total } पैकी { $inspected } दिवस तपासले ({ $oldest } ते { $newest }), { $as_of } पर्यंतची स्थिती; { $bands }; अपूर्ण तपासणी
}

journal.cli.doctor.backlog.inventory.partial.last = { $quantity ->
    [one] { $total } पैकी { $inspected } दिवस तपासला ({ $oldest } ते { $newest }), { $as_of } पर्यंतची स्थिती; { $bands }; अपूर्ण तपासणी; शेवटची ज्ञात प्रगती; बाजूला ठेवलेले: { $holds }
   *[other] { $total } पैकी { $inspected } दिवस तपासले ({ $oldest } ते { $newest }), { $as_of } पर्यंतची स्थिती; { $bands }; अपूर्ण तपासणी; शेवटची ज्ञात प्रगती; बाजूला ठेवलेले: { $holds }
}

journal.cli.doctor.backlog.inventory.partial.last.clear = { $quantity ->
    [one] { $total } पैकी { $inspected } दिवस तपासला ({ $oldest } ते { $newest }), { $as_of } पर्यंतची स्थिती; { $bands }; अपूर्ण तपासणी; शेवटची ज्ञात प्रगती
   *[other] { $total } पैकी { $inspected } दिवस तपासले ({ $oldest } ते { $newest }), { $as_of } पर्यंतची स्थिती; { $bands }; अपूर्ण तपासणी; शेवटची ज्ञात प्रगती
}

journal.cli.doctor.backlog.inventory.whole.current = { $quantity ->
    [one] { $total } पैकी { $inspected } दिवस तपासला ({ $oldest } ते { $newest }), { $as_of } पर्यंतची स्थिती; { $bands }; संपूर्ण जर्नलची तपासणी; बाजूला ठेवलेले: { $holds }
   *[other] { $total } पैकी { $inspected } दिवस तपासले ({ $oldest } ते { $newest }), { $as_of } पर्यंतची स्थिती; { $bands }; संपूर्ण जर्नलची तपासणी; बाजूला ठेवलेले: { $holds }
}

journal.cli.doctor.backlog.inventory.whole.current.clear = { $quantity ->
    [one] { $total } पैकी { $inspected } दिवस तपासला ({ $oldest } ते { $newest }), { $as_of } पर्यंतची स्थिती; { $bands }; संपूर्ण जर्नलची तपासणी
   *[other] { $total } पैकी { $inspected } दिवस तपासले ({ $oldest } ते { $newest }), { $as_of } पर्यंतची स्थिती; { $bands }; संपूर्ण जर्नलची तपासणी
}

journal.cli.doctor.backlog.inventory.whole.last = { $quantity ->
    [one] { $total } पैकी { $inspected } दिवस तपासला ({ $oldest } ते { $newest }), { $as_of } पर्यंतची स्थिती; { $bands }; संपूर्ण जर्नलची तपासणी; शेवटची ज्ञात प्रगती; बाजूला ठेवलेले: { $holds }
   *[other] { $total } पैकी { $inspected } दिवस तपासले ({ $oldest } ते { $newest }), { $as_of } पर्यंतची स्थिती; { $bands }; संपूर्ण जर्नलची तपासणी; शेवटची ज्ञात प्रगती; बाजूला ठेवलेले: { $holds }
}

journal.cli.doctor.backlog.inventory.whole.last.clear = { $quantity ->
    [one] { $total } पैकी { $inspected } दिवस तपासला ({ $oldest } ते { $newest }), { $as_of } पर्यंतची स्थिती; { $bands }; संपूर्ण जर्नलची तपासणी; शेवटची ज्ञात प्रगती
   *[other] { $total } पैकी { $inspected } दिवस तपासले ({ $oldest } ते { $newest }), { $as_of } पर्यंतची स्थिती; { $bands }; संपूर्ण जर्नलची तपासणी; शेवटची ज्ञात प्रगती
}

journal.cli.doctor.backlog.pending = बाकी: { $days }

journal.cli.doctor.backlog.pending.counts = { $pending_count ->
    [one] { $pending } दिवस बाकी, { $stuck } { $stuck_count ->
        [one] दिवस अडकला आहे
       *[other] दिवस अडकले आहेत
    }
   *[other] { $pending } दिवस बाकी, { $stuck } { $stuck_count ->
        [one] दिवस अडकला आहे
       *[other] दिवस अडकले आहेत
    }
}

journal.cli.doctor.backlog.pending.oldest = { $pending_count ->
    [one] { $pending } दिवस बाकी, { $stuck } { $stuck_count ->
        [one] दिवस अडकला आहे
       *[other] दिवस अडकले आहेत
    }; सर्वात जुना बाकी दिवस { $day }
   *[other] { $pending } दिवस बाकी, { $stuck } { $stuck_count ->
        [one] दिवस अडकला आहे
       *[other] दिवस अडकले आहेत
    }; सर्वात जुना बाकी दिवस { $day }
}

journal.cli.doctor.backlog.resolve = { $location } येथे { $name } थांबले; जुना दिवस पुन्हा प्रोसेस करण्यापूर्वी हा विरोधाभास सोडवा

journal.cli.doctor.backlog.resolve.reason = { $location } येथे { $name } या कारणाने थांबले ({ $reason }); जुना दिवस पुन्हा प्रोसेस करण्यापूर्वी हा विरोधाभास सोडवा

journal.cli.doctor.backlog.retry = { $location } येथे { $name } थांबले; { $command } चालवा

journal.cli.doctor.backlog.retry.reason = { $location } येथे { $name } या कारणाने थांबले ({ $reason }); { $command } चालवा

journal.cli.doctor.backlog.review.started = { $location } येथे { $name } ने घटकाच्या तपासणीत बदल सुरू केला असावा, पण तो पूर्ण झाल्याची पुष्टी झाली नाही; पुन्हा प्रोसेस करण्यापूर्वी सुरू असलेला बदल सोडवा

journal.cli.doctor.backlog.stuck = अडकलेले: { $days }

journal.cli.doctor.backlog.unfinished = { $activity_count ->
    [one] { $days } पूर्ण झालेल्या { $day_count ->
        [one] दिवसातील
       *[other] दिवसांतील
    } { $activities } ॲक्टिव्हिटीचे प्रोसेसिंग पूर्ण होऊ शकले नाही
   *[other] { $days } पूर्ण झालेल्या { $day_count ->
        [one] दिवसातील
       *[other] दिवसांतील
    } { $activities } ॲक्टिव्हिटींचे प्रोसेसिंग पूर्ण होऊ शकले नाही
}

journal.cli.doctor.backlog.unknown = अज्ञात: { $days }

journal.cli.doctor.backlog.unknown.count = { $quantity ->
    [one] पूर्णपणे ठरवता आले नाही; { $days } दिवस अज्ञात
   *[other] पूर्णपणे ठरवता आले नाही; { $days } दिवस अज्ञात
}

journal.cli.doctor.backup.association = { $association ->
    [unbound] सेटअपची जोडणी अज्ञात; फक्त इतिहास आहे
    [unknown] सध्याच्या सेटअपची जोडणी उपलब्ध नाही
    [superseded] आधीचा सेटअप; फक्त इतिहास आहे
    [current] निवडलेल्या सेटअपशी जुळते
   *[invalid] सेटअपच्या जोडणीची नोंद उपलब्ध नाही
}

journal.cli.doctor.backup.attempt.incomplete = { $outcome ->
    [success] बॅकअप चालू आहे; शेवटचा नोंदलेला प्रयत्न: { $date } रोजी यशस्वी कॉपी; काही फाइल कॉपी झाल्या नाहीत; { $history }; { $association }
    [incomplete] बॅकअप चालू आहे; शेवटचा नोंदलेला प्रयत्न: { $date } रोजी अपूर्ण कॉपी; काही फाइल कॉपी झाल्या नाहीत; { $history }; { $association }
   *[failed] बॅकअप चालू आहे; शेवटचा नोंदलेला प्रयत्न: { $date } रोजी अयशस्वी; काही फाइल कॉपी झाल्या नाहीत; { $history }; { $association }
}

journal.cli.doctor.backup.attempt.locked = { $outcome ->
    [success] बॅकअप चालू आहे; शेवटचा नोंदलेला प्रयत्न: { $date } रोजी यशस्वी कॉपी; रिपॉझिटरी लॉक होती; { $history }; { $association }
    [incomplete] बॅकअप चालू आहे; शेवटचा नोंदलेला प्रयत्न: { $date } रोजी अपूर्ण कॉपी; रिपॉझिटरी लॉक होती; { $history }; { $association }
   *[failed] बॅकअप चालू आहे; शेवटचा नोंदलेला प्रयत्न: { $date } रोजी अयशस्वी; रिपॉझिटरी लॉक होती; { $history }; { $association }
}

journal.cli.doctor.backup.attempt.ordinary = { $outcome ->
    [success] बॅकअप चालू आहे; शेवटचा नोंदलेला प्रयत्न: { $date } रोजी यशस्वी कॉपी; { $history }; { $association }
    [incomplete] बॅकअप चालू आहे; शेवटचा नोंदलेला प्रयत्न: { $date } रोजी अपूर्ण कॉपी; { $history }; { $association }
   *[failed] बॅकअप चालू आहे; शेवटचा नोंदलेला प्रयत्न: { $date } रोजी अयशस्वी; { $history }; { $association }
}

journal.cli.doctor.backup.attempt.refused = { $outcome ->
    [success] बॅकअप चालू आहे; शेवटचा नोंदलेला प्रयत्न: { $date } रोजी यशस्वी कॉपी; बॅकअप की नाकारली; { $history }; { $association }
    [incomplete] बॅकअप चालू आहे; शेवटचा नोंदलेला प्रयत्न: { $date } रोजी अपूर्ण कॉपी; बॅकअप की नाकारली; { $history }; { $association }
   *[failed] बॅकअप चालू आहे; शेवटचा नोंदलेला प्रयत्न: { $date } रोजी अयशस्वी; बॅकअप की नाकारली; { $history }; { $association }
}

journal.cli.doctor.backup.attempt.timeout = { $outcome ->
    [success] बॅकअप चालू आहे; शेवटचा नोंदलेला प्रयत्न: { $date } रोजी यशस्वी कॉपी; टाइमआउट झाला; { $history }; { $association }
    [incomplete] बॅकअप चालू आहे; शेवटचा नोंदलेला प्रयत्न: { $date } रोजी अपूर्ण कॉपी; टाइमआउट झाला; { $history }; { $association }
   *[failed] बॅकअप चालू आहे; शेवटचा नोंदलेला प्रयत्न: { $date } रोजी अयशस्वी; टाइमआउट झाला; { $history }; { $association }
}

journal.cli.doctor.backup.attempt.unknown = { $outcome ->
    [success] बॅकअप चालू आहे; शेवटचा नोंदलेला प्रयत्न: { $date } रोजी यशस्वी कॉपी; कारण अज्ञात; { $history }; { $association }
    [incomplete] बॅकअप चालू आहे; शेवटचा नोंदलेला प्रयत्न: { $date } रोजी अपूर्ण कॉपी; कारण अज्ञात; { $history }; { $association }
   *[failed] बॅकअप चालू आहे; शेवटचा नोंदलेला प्रयत्न: { $date } रोजी अयशस्वी; कारण अज्ञात; { $history }; { $association }
}

journal.cli.doctor.backup.check.failed = { $found ->
    [damage] बॅकअप चालू आहे; शेवटची अधूनमधून केलेली तपासणी: { $date } रोजी अयशस्वी; नुकसान आढळले
    [refused] बॅकअप चालू आहे; शेवटची अधूनमधून केलेली तपासणी: { $date } रोजी अयशस्वी; बॅकअप की नाकारली
    [missing] बॅकअप चालू आहे; शेवटची अधूनमधून केलेली तपासणी: { $date } रोजी अयशस्वी; या ठिकाणी बॅकअप नाही
   *[unrecorded] बॅकअप चालू आहे; शेवटची अधूनमधून केलेली तपासणी: { $date } रोजी अयशस्वी
}

journal.cli.doctor.backup.check.failed.elsewhere = { $found ->
    [damage] बॅकअप चालू आहे; शेवटची अधूनमधून केलेली तपासणी: { $date } रोजी अयशस्वी; नुकसान आढळले; हा आधीचा सेटअप आहे, ज्याच्याकडे बॅकअपमध्ये हलवलेल्या मीडियाची एकमेव कॉपी असू शकते
    [refused] बॅकअप चालू आहे; शेवटची अधूनमधून केलेली तपासणी: { $date } रोजी अयशस्वी; बॅकअप की नाकारली; हा आधीचा सेटअप आहे, ज्याच्याकडे बॅकअपमध्ये हलवलेल्या मीडियाची एकमेव कॉपी असू शकते
   *[missing] बॅकअप चालू आहे; शेवटची अधूनमधून केलेली तपासणी: { $date } रोजी अयशस्वी; या ठिकाणी बॅकअप नाही; हा आधीचा सेटअप आहे, ज्याच्याकडे बॅकअपमध्ये हलवलेल्या मीडियाची एकमेव कॉपी असू शकते
}

journal.cli.doctor.backup.date.unknown = अज्ञात तारीख

journal.cli.doctor.backup.history.incomplete.dated = { $quantity ->
    [one] शेवटची यशस्वी कॉपी (पूर्वीची): स्नॅपशॉट { $snapshot }, { $date } रोजी ({ $seconds } सेकंद जुना); अपूर्ण कॉपी, काही फाइल कॉपी झाल्या नाहीत; सध्या कोणता डेटा समाविष्ट आहे आणि पडताळणी झाली आहे का, हे अज्ञात
   *[other] शेवटची यशस्वी कॉपी (पूर्वीची): स्नॅपशॉट { $snapshot }, { $date } रोजी ({ $seconds } सेकंद जुना); अपूर्ण कॉपी, काही फाइल कॉपी झाल्या नाहीत; सध्या कोणता डेटा समाविष्ट आहे आणि पडताळणी झाली आहे का, हे अज्ञात
}

journal.cli.doctor.backup.history.incomplete.undated = शेवटची यशस्वी कॉपी (पूर्वीची): स्नॅपशॉट { $snapshot }, { $date } रोजी, किती जुना ते अज्ञात; अपूर्ण कॉपी, काही फाइल कॉपी झाल्या नाहीत; सध्या कोणता डेटा समाविष्ट आहे आणि पडताळणी झाली आहे का, हे अज्ञात

journal.cli.doctor.backup.history.success.dated = { $quantity ->
    [one] शेवटची यशस्वी कॉपी (पूर्वीची): स्नॅपशॉट { $snapshot }, { $date } रोजी ({ $seconds } सेकंद जुना); सध्या कोणता डेटा समाविष्ट आहे आणि पडताळणी झाली आहे का, हे अज्ञात
   *[other] शेवटची यशस्वी कॉपी (पूर्वीची): स्नॅपशॉट { $snapshot }, { $date } रोजी ({ $seconds } सेकंद जुना); सध्या कोणता डेटा समाविष्ट आहे आणि पडताळणी झाली आहे का, हे अज्ञात
}

journal.cli.doctor.backup.history.success.undated = शेवटची यशस्वी कॉपी (पूर्वीची): स्नॅपशॉट { $snapshot }, { $date } रोजी, किती जुना ते अज्ञात; सध्या कोणता डेटा समाविष्ट आहे आणि पडताळणी झाली आहे का, हे अज्ञात

journal.cli.doctor.backup.history.unknown = शेवटची यशस्वी कॉपी अज्ञात

journal.cli.doctor.backup.invalid.history = बॅकअप चालू आहे; नोंदलेली स्थिती उपलब्ध नाही; { $history }

journal.cli.doctor.backup.paused.history = तुम्ही { $date } पासून बॅकअप पॉज केला आहे; { $history }

journal.cli.doctor.backup.see.status = त्रुटी पाहण्यासाठी `{ $command_status }` चालवा

journal.cli.doctor.backup.snapshot.unknown = अज्ञात

journal.cli.doctor.backup.status.invalid.pause = बॅकअपची स्थिती उपलब्ध नाही: पॉज सेटिंग अवैध आहे

journal.cli.doctor.backup.status.invalid.settings = बॅकअपची स्थिती उपलब्ध नाही: बॅकअप सेटिंग्ज अवैध आहेत

journal.cli.doctor.backup.status.invalid.switch = बॅकअपची स्थिती उपलब्ध नाही: चालू/बंद सेटिंग अवैध आहे

journal.cli.doctor.backup.status.no.attempt = बॅकअप चालू आहे; अजून एकाही प्रयत्नाची नोंद नाही

journal.cli.doctor.backup.status.off = बॅकअप बंद आहे

journal.cli.doctor.backup.status.taken.over = बॅकअप बंद आहे; तुमच्या जर्नलच्या दुसऱ्या कॉपीने एन्क्रिप्टेड बॅकअपची जबाबदारी घेतली आहे

journal.cli.doctor.backup.status.unavailable.journal = बॅकअपची स्थिती उपलब्ध नाही: जर्नल वाचता आले नाही

journal.cli.doctor.backup.status.unavailable.settings = बॅकअपची स्थिती उपलब्ध नाही: सेटिंग्ज वाचता आल्या नाहीत

journal.cli.doctor.backup.status.unconfigured = बॅकअप सेट अप केलेला नाही

journal.cli.doctor.brain.age.unknown = अज्ञात

journal.cli.doctor.brain.no.component = एकही नाही

journal.cli.doctor.brain.report = { $headline }; { $state_key }={ $state }; { $reason_key }={ $reason }; { $component_key }={ $component }; { $age_key }={ $age }

journal.cli.doctor.brain.unknown = अज्ञात: मेंदूची स्थिती उपलब्ध नाही

journal.cli.doctor.brain.unknown.reason = अज्ञात: { $reason }

journal.cli.doctor.capture.health.active = { $rollup }; तुमच्या जर्नलमध्ये डेटा जोडणाऱ्या प्रत्येक डिव्हाइसवरील { $brand } ॲप अद्ययावत आहे

journal.cli.doctor.capture.health.data.unavailable = { $rollup }; डिव्हाइस ॲक्टिव्हिटी उपलब्ध नाही

journal.cli.doctor.capture.health.inspect = प्रत्येक डिव्हाइस तपासण्यासाठी { $health_path } उघडा

journal.cli.doctor.capture.health.no.senders = { $rollup }; { $brand } ॲपने अजून तुमच्या जर्नलमध्ये काहीही जोडलेले नाही

journal.cli.doctor.capture.health.quiet = { $rollup }; नाकारलेल्या अपलोडची नोंद नाही; शेवटचा डेटा कधी पोहोचला ते पाहण्यासाठी डिव्हाइस पहा

journal.cli.doctor.capture.health.registry.unavailable = { $rollup }; डिव्हाइसची सूची उपलब्ध नाही

journal.cli.doctor.capture.recent = { $client } वरील { $brand } ॲपने शेवटचे { $hours } ता पूर्वी जोडले

journal.cli.doctor.capture.recent.sources = { $quantity ->
    [one] { $client } वरील { $brand } ॲपने शेवटचे { $hours } ता पूर्वी जोडले (लक्ष देण्याची गरज: { $sources })
   *[other] { $client } वरील { $brand } ॲपने शेवटचे { $hours } ता पूर्वी जोडले (लक्ष देण्याची गरज: { $sources })
}

journal.cli.doctor.capture.rollup = { $rollup }; { $devices }

journal.cli.doctor.capture.sources = { $client } वरील { $brand } ॲपला { $sources } जोडण्यात अडचण येत आहे

journal.cli.doctor.capture.trouble = { $client } वरील { $brand } ॲपला डेटा जोडण्यात अडचण येत आहे

journal.cli.doctor.capture.trouble.sources = { $quantity ->
    [one] { $client } वरील { $brand } ॲपला डेटा जोडण्यात अडचण येत आहे (लक्ष देण्याची गरज: { $sources })
   *[other] { $client } वरील { $brand } ॲपला डेटा जोडण्यात अडचण येत आहे (लक्ष देण्याची गरज: { $sources })
}

journal.cli.doctor.client.binding.active = सक्रिय क्लायंट नोंदी={ $records }; जोडणी नसलेले=0; { $certificate_term } जोडणी अधिकृत आहे

journal.cli.doctor.client.delivery.stall.activity.unavailable = डिव्हाइस ॲक्टिव्हिटी उपलब्ध नाही

journal.cli.doctor.client.delivery.stall.inspect = नाकारलेले अपलोड तपासण्यासाठी { $health_path } उघडा

journal.cli.doctor.client.delivery.stall.list.unavailable = डिव्हाइसची सूची उपलब्ध नाही

journal.cli.doctor.client.delivery.stall.no.senders = { $brand } ॲपने अजून तुमच्या जर्नलमध्ये काहीही जोडलेले नाही

journal.cli.doctor.client.delivery.stall.quiet = नाकारलेल्या अपलोडची नोंद नाही; शेवटचा डेटा कधी पोहोचला ते पाहण्यासाठी डिव्हाइस पहा

journal.cli.doctor.client.ingest.health.healthy = कोणत्याही डिव्हाइसचा डेटा जर्नलमध्ये येण्यात अडचण नाही

journal.cli.doctor.client.ingest.health.rejection = { $device } डिव्हाइसवरून डेटा घेणे अयशस्वी: { $reason }, { $since } पासून { $attempts } वेळा

journal.cli.doctor.client.ingest.health.repair = डिव्हाइस अपडेट किंवा रीस्टार्ट करा, नंतर वैध अपलोड झाल्यावर ही त्रुटी निघून गेल्याची खात्री करा

journal.cli.doctor.client.transport.refusal.healthy = मागील 7 दिवसांत कोणत्याही डिव्हाइसच्या विनंत्या परत पाठवलेल्या नाहीत

journal.cli.doctor.client.transport.refusal.repair = कनेक्शन व्यस्त आहे, बंद पडलेले नाही; हे पुन्हा पुन्हा घडत राहिल्यास कळवा

journal.cli.doctor.clients.ledger.unavailable = अधिकृत क्लायंट नोंद उपलब्ध नाही: { $reason }

journal.cli.doctor.config.dir.readable.config.unwritable = सर्व्हिस कॉन्फिगरेशन डिरेक्टरीमध्ये लिहिता येत नाही: { $path }

journal.cli.doctor.config.dir.readable.config.will.create = होम डिरेक्टरीमध्ये लिहिता येते; इंस्टॉल करताना { $path } तयार केली जाईल

journal.cli.doctor.config.dir.readable.config.writable = होम आणि सर्व्हिस कॉन्फिगरेशन डिरेक्टरीमध्ये लिहिता येते ({ $path })

journal.cli.doctor.config.dir.readable.home.missing = होम डिरेक्टरी अस्तित्वात नाही: { $path }

journal.cli.doctor.config.dir.readable.home.unusable = होम डिरेक्टरी वाचता आणि लिहिता येत नाही: { $path }

journal.cli.doctor.config.dir.readable.owner.unavailable = तुमची होम डिरेक्टरी सापडली नाही: { $error }

journal.cli.doctor.config.dir.readable.owner.windows = Windows होम डिरेक्टरी फक्त Windows वरच वाचता येते

journal.cli.doctor.config.restore = बॅकअपमधून { $config_file } दुरुस्त किंवा रिस्टोअर करा

journal.cli.doctor.context.failed = doctor ला संदर्भ शोधून काढता आला नाही: { $error }

journal.cli.doctor.default.stt.ready.backend = कॉन्फिगर केलेले बॅकएंड { $backend } आहे; parakeet तयारी लागू नाही

journal.cli.doctor.default.stt.ready.download = { $coreml } parakeet मॉडेल डाउनलोड केलेले नाही, ते याने डाउनलोड करा: { $models_command }

journal.cli.doctor.default.stt.ready.other.model.ready = { $path } येथे parakeet मॉडेल तयार आहे

journal.cli.doctor.default.stt.ready.unsupported = या प्लॅटफॉर्मवर parakeet ला सपोर्ट नाही

journal.cli.doctor.delivery.rejected = जर्नलने { $client } कडून आलेले अपलोड नाकारले

journal.cli.doctor.delivery.rejected.sources = { $quantity ->
    [one] जर्नलने { $client } कडून आलेले अपलोड नाकारले (लक्ष देण्याची गरज: { $sources })
   *[other] जर्नलने { $client } कडून आलेले अपलोड नाकारले (लक्ष देण्याची गरज: { $sources })
}

journal.cli.doctor.device.day.listing.chronicle.error = डिव्हाइस स्ट्रीम उपलब्ध नाहीत: chronicle वाचता आली नाही: { $error }

journal.cli.doctor.device.day.listing.continuity.error = डिव्हाइस स्ट्रीम उपलब्ध नाहीत: स्ट्रीमचे सातत्य वाचता आले नाही: { $error }

journal.cli.doctor.device.day.listing.continuity.malformed = डिव्हाइस स्ट्रीम उपलब्ध नाहीत: स्ट्रीमचे सातत्य वाचता आले नाही: सातत्याची नोंद चुकीच्या स्वरूपात आहे किंवा तिला सपोर्ट नाही

journal.cli.doctor.device.day.listing.fault = दिवस { $day } स्ट्रीम { $stream } डिव्हाइस { $device }: { $reason }

journal.cli.doctor.device.day.listing.readable = प्रत्येक जोडलेल्या डिव्हाइससाठी जर्नल मागील { $days } दिवस वाचू शकते

journal.cli.doctor.device.day.listing.record.line = डिव्हाइस स्ट्रीम उपलब्ध नाहीत: स्ट्रीमचे रजिस्टर वाचता आले नाही: चुकीच्या स्वरूपातील स्ट्रीम नोंद { $record }: { $path } मधील ओळ { $line } वर चुकीच्या स्वरूपातील डेटा आहे

journal.cli.doctor.device.day.listing.record.malformed = डिव्हाइस स्ट्रीम उपलब्ध नाहीत: स्ट्रीमचे रजिस्टर वाचता आले नाही: चुकीच्या स्वरूपातील स्ट्रीम नोंद { $record }: { $path } मध्ये चुकीच्या स्वरूपातील डेटा आहे

journal.cli.doctor.device.day.listing.registry.error = डिव्हाइस स्ट्रीम उपलब्ध नाहीत: स्ट्रीमचे रजिस्टर वाचता आले नाही: { $error }

journal.cli.doctor.device.day.listing.repair = तो दिवस सिंक करणाऱ्या डिव्हाइसला सांगितले जाते की जर्नल तो वाचू शकत नाही; 2026-09 च्या दुरुस्तीपेक्षा जुने { $brand } ॲप ते ऑफलाइन म्हणून दाखवते; नमूद केलेल्या स्ट्रीम डिरेक्टरीतील भाग आणि त्यांची { $events_file } तपासून पहा

journal.cli.doctor.device.day.listing.streams.unbound = कोणतीही डिव्हाइस स्ट्रीम जोडलेली नाही

journal.cli.doctor.device.refusal.count = { $quantity ->
    [one] { $device } डिव्हाइसची विनंती परत पाठवली गेली: { $reason }, { $last_seen } पर्यंत { $attempts } वेळा
   *[other] { $device } डिव्हाइसच्या विनंत्या परत पाठवल्या गेल्या: { $reason }, { $last_seen } पर्यंत { $attempts } वेळा
}

journal.cli.doctor.devices.absent = नोंद केलेले डिव्हाइस नाही

journal.cli.doctor.devices.more = { $devices }{ $separator }+{ $extra } आणखी

journal.cli.doctor.devices.unavailable = डिव्हाइसच्या नोंदी उपलब्ध नाहीत: { $error }

journal.cli.doctor.disk.space.layout.unsupported = शोधून काढलेले इंस्टॉलेशन रूट लेआउट इंस्टॉल डिरेक्टरी ट्री नाही

journal.cli.doctor.disk.space.package.install = अपडेट होताना पॅकेज इंस्टॉलेशन आहे तिथेच बदलले जाते, त्यामुळे दुसऱ्या कॉपीची गरज नाही

journal.cli.doctor.disk.space.root.unresolved = इंस्टॉल bin डिरेक्टरीवरून इंस्टॉलेशन रूट शोधून काढता आले नाही: { $path }

journal.cli.doctor.disk.space.size.overflow = { $path } येथे इंस्टॉलेशन डिरेक्टरी ट्रीचा आकार मर्यादेबाहेर गेला

journal.cli.doctor.disk.space.size.unreadable = { $path } येथे इंस्टॉलेशन डिरेक्टरी ट्री मोजता आला नाही: { $error }

journal.cli.doctor.disk.space.space.available = { $path } असलेल्या फाइलसिस्टमवर { $free_gib } { $gib } मोकळी जागा आहे ({ $required_gib } { $gib } म्हणजे या इंस्टॉलेशनची दुसरी कॉपी आणि अतिरिक्त जागा)

journal.cli.doctor.disk.space.space.inspect = { $path } येथे मोकळी जागा तपासता आली नाही: { $error }

journal.cli.doctor.disk.space.space.low = { $path } असलेल्या फाइलसिस्टमवर फक्त { $free_gib } { $gib } मोकळी जागा आहे; { $required_gib } { $gib } म्हणजे या इंस्टॉलेशनची दुसरी कॉपी आणि अतिरिक्त जागा

journal.cli.doctor.disk.space.space.unreadable = { $path } येथे मोकळी जागा वाचता येत नाही

journal.cli.doctor.durability.action.recovered = कोणतीही कृती करण्याची गरज नाही: परत मिळवलेल्या नोंदी मूळ नोंदींच्या शेजारीच राहतात आणि येथे सूचीत दिल्या आहेत

journal.cli.doctor.durability.action.refused = हे सुटेपर्यंत जर्नल सुरू होणार नाही; वरील प्रत्येक ओळ सांगते की हे कॉम्प्युटर रीस्टार्ट केल्यावर सुटेल की मदतीची गरज आहे

journal.cli.doctor.durability.action.restored.v2 = रिस्टोअरला कोणत्याही रेकॉर्डिंगशी जुळवता न आलेल्या फाइल परत ठेवण्यासाठी किंवा काढून टाकण्यासाठी मदत घ्या: { $support_link }

journal.cli.doctor.durability.action.unreadable = 'तपासता आले नाही' खालील पाथ तपासा; परत मिळवलेल्या कोणत्याही नोंदी मूळ नोंदींच्या शेजारीच राहतात आणि येथे सूचीत दिल्या आहेत

journal.cli.doctor.durability.admission.helper = { $finding ->
    [exited] फेरी क्रमांक { $generation }, प्रोग्राम { $admission }: हेल्पर { $identity }, संपला
    [escalated] फेरी क्रमांक { $generation }, प्रोग्राम { $admission }: हेल्पर { $identity }, थांबवला (escalated: true)
    [retired] फेरी क्रमांक { $generation }, प्रोग्राम { $admission }: हेल्पर { $identity }, थांबवला
    [unacknowledged] फेरी क्रमांक { $generation }, प्रोग्राम { $admission }: हेल्पर { $identity }, कधीही स्वीकृती मिळाली नाही
    [spawn] फेरी क्रमांक { $generation }, प्रोग्राम { $admission }: हेल्पर { $identity }, सुरू करता आला नाही
    [unidentified] फेरी क्रमांक { $generation }, प्रोग्राम { $admission }: हेल्पर { $identity }, ओळख पटली नाही
    [rejected] फेरी क्रमांक { $generation }, प्रोग्राम { $admission }: हेल्पर { $identity }, नाकारून साफ केला
   *[reused] फेरी क्रमांक { $generation }, प्रोग्राम { $admission }: हेल्पर { $identity }, PID दुसऱ्या खात्याने पुन्हा वापरला
}

journal.cli.doctor.durability.admission.service = { $finding ->
    [exited] फेरी क्रमांक { $generation }, प्रोग्राम { $admission }: सर्व्हिस { $identity }, संपली
    [escalated] फेरी क्रमांक { $generation }, प्रोग्राम { $admission }: सर्व्हिस { $identity }, थांबवली (escalated: true)
    [retired] फेरी क्रमांक { $generation }, प्रोग्राम { $admission }: सर्व्हिस { $identity }, थांबवली
    [unacknowledged] फेरी क्रमांक { $generation }, प्रोग्राम { $admission }: सर्व्हिस { $identity }, कधीही स्वीकृती मिळाली नाही
    [spawn] फेरी क्रमांक { $generation }, प्रोग्राम { $admission }: सर्व्हिस { $identity }, सुरू करता आली नाही
    [unidentified] फेरी क्रमांक { $generation }, प्रोग्राम { $admission }: सर्व्हिस { $identity }, ओळख पटली नाही
    [rejected] फेरी क्रमांक { $generation }, प्रोग्राम { $admission }: सर्व्हिस { $identity }, नाकारून साफ केली
   *[reused] फेरी क्रमांक { $generation }, प्रोग्राम { $admission }: सर्व्हिस { $identity }, PID दुसऱ्या खात्याने पुन्हा वापरला
}

journal.cli.doctor.durability.clean = कळवण्यासाठी कोणतीही रिकव्हरी नोंद नाही

journal.cli.doctor.durability.clean.outstanding = { $quantity ->
    [one] कळवण्यासाठी कोणतीही रिकव्हरी नोंद नाही; सर्वात नवीन फेरीत (फेरी क्रमांक { $generation }) सुरू केलेले आणि अजून संपल्याची नोंद नसलेले प्रोग्राम: { $launches }
   *[other] कळवण्यासाठी कोणतीही रिकव्हरी नोंद नाही; सर्वात नवीन फेरीत (फेरी क्रमांक { $generation }) सुरू केलेले आणि अजून संपल्याची नोंद नसलेले प्रोग्राम: { $launches }
}

journal.cli.doctor.durability.closed = { $quantity ->
    [one] फेरी क्रमांक { $successor } सुरू होताना ({ $time }) फेरी क्रमांक { $generation } बंद केली गेली. प्रोग्राम: { $total }, आधीच संपलेले: { $exited }, जर्नलने थांबवलेले: { $retired }, कधीही न स्वीकारलेले: { $never }
   *[other] फेरी क्रमांक { $successor } सुरू होताना ({ $time }) फेरी क्रमांक { $generation } बंद केली गेली. प्रोग्राम: { $total }, आधीच संपलेले: { $exited }, जर्नलने थांबवलेले: { $retired }, कधीही न स्वीकारलेले: { $never }
}

journal.cli.doctor.durability.closed.restarted = { $quantity ->
    [one] फेरी क्रमांक { $successor } सुरू होताना ({ $time }) फेरी क्रमांक { $generation } बंद केली गेली. प्रोग्राम: { $total }, आधीच संपलेले: { $exited }, जर्नलने थांबवलेले: { $retired }, कधीही न स्वीकारलेले: { $never }; फेरी क्रमांक { $generation } सुरू झाल्यानंतर कॉम्प्युटर रीस्टार्ट झाला होता
   *[other] फेरी क्रमांक { $successor } सुरू होताना ({ $time }) फेरी क्रमांक { $generation } बंद केली गेली. प्रोग्राम: { $total }, आधीच संपलेले: { $exited }, जर्नलने थांबवलेले: { $retired }, कधीही न स्वीकारलेले: { $never }; फेरी क्रमांक { $generation } सुरू झाल्यानंतर कॉम्प्युटर रीस्टार्ट झाला होता
}

journal.cli.doctor.durability.heading.aside = बाजूला ठेवलेल्या अंतर्गत फाइल ({ $count }):

journal.cli.doctor.durability.heading.closed = नंतर सुरू होताना बंद केलेल्या फेऱ्या ({ $count }):

journal.cli.doctor.durability.heading.refused = सुरू करण्याचे नाकारलेले प्रयत्न ({ $count }):

journal.cli.doctor.durability.heading.restored = रिस्टोअरला रेकॉर्डिंगशी जुळवता न आलेल्या फाइल ({ $count }):

journal.cli.doctor.durability.heading.unreadable = तपासता आले नाही ({ $count }):

journal.cli.doctor.durability.heading.unresolved = नीट न थांबलेल्या फेऱ्या ({ $count }):

journal.cli.doctor.durability.more = ... आणि आणखी { $count }

journal.cli.doctor.durability.outstanding = { $quantity ->
    [one] सर्वात नवीन फेरीत (फेरी क्रमांक { $generation }) सुरू केलेले आणि अजून संपल्याची नोंद नसलेले प्रोग्राम: { $launches }
   *[other] सर्वात नवीन फेरीत (फेरी क्रमांक { $generation }) सुरू केलेले आणि अजून संपल्याची नोंद नसलेले प्रोग्राम: { $launches }
}

journal.cli.doctor.durability.refusal.restart = फेरी क्रमांक { $generation }: बंद करताना सुरू झालेल्या प्रोसेसची नोंद हरवली आहे, त्यामुळे जर्नल सुरू होणार नाही; कॉम्प्युटर रीस्टार्ट झाल्यावर हे सुटेल

journal.cli.doctor.durability.refusal.support = फेरी क्रमांक { $generation }: बंद करताना सुरू झालेल्या प्रोसेसची नोंद हरवली आहे, त्यामुळे जर्नल सुरू होणार नाही; हे आपोआप सुटणार नाही आणि सपोर्टची मदत लागेल

journal.cli.doctor.durability.unresolved = फेरी क्रमांक { $generation }: { $reason }

journal.cli.doctor.executable.directory = एक्झिक्युटेबल फाइलची डिरेक्टरी शोधून काढता आली नाही: { $path }

journal.cli.doctor.execution.error = तपासणी चालवता आली नाही: { $kind }

journal.cli.doctor.execution.error.detail = तपासणी चालवता आली नाही: { $kind }: { $error }

journal.cli.doctor.facet.fix = { $unrouted_quantity ->
    [one] तो भाग ॲक्टिव्हिटीच्या सूचीमध्ये नाही; `{ $doctor_command }` ने पैलूच्या घोषणा आणि `{ $logs_command }` ने अलीकडच्या sense फेऱ्या तपासा
   *[other] ते भाग ॲक्टिव्हिटीच्या सूचीमध्ये नाहीत; `{ $doctor_command }` ने पैलूच्या घोषणा आणि `{ $logs_command }` ने अलीकडच्या sense फेऱ्या तपासा
}

journal.cli.doctor.facet.no.active = नवीनतम दिवसांत कोणताही सक्रिय भाग नाही

journal.cli.doctor.facet.routed = { $active_quantity ->
    [one] { $since } पासून { $active } पैकी { $routed } सक्रिय भाग एका पैलूमध्ये ठेवला आहे
   *[other] { $since } पासून { $active } पैकी { $routed } सक्रिय भाग एका पैलूमध्ये ठेवले आहेत
}

journal.cli.doctor.facet.unrouted = { $active_quantity ->
    [one] { $since } पासून { $active } पैकी { $unrouted } सक्रिय भाग { $unrouted_quantity ->
        [one] कोणत्याही पैलूमध्ये ठेवला गेला नाही
       *[other] कोणत्याही पैलूमध्ये ठेवले गेले नाहीत
    }
   *[other] { $since } पासून { $active } पैकी { $unrouted } सक्रिय भाग { $unrouted_quantity ->
        [one] कोणत्याही पैलूमध्ये ठेवला गेला नाही
       *[other] कोणत्याही पैलूमध्ये ठेवले गेले नाहीत
    }
}

journal.cli.doctor.help = वापर: { $syntax }{ $line_break }{ $line_break }{ $brand } तपासण्या चालवा.{ $line_break }{ $line_break }पर्याय:{ $line_break }{ $indent }{ $help_option }{ $help_gap }हा मदतीचा मेसेज दाखवून बाहेर पडा{ $line_break }{ $indent }{ $verbose_option }{ $verbose_gap }प्रत्येक तपासणीचा निकाल दाखवा{ $line_break }{ $indent }{ $json_option }{ $json_gap }मजकुराऐवजी JSON द्या{ $line_break }{ $indent }{ $jsonl_option }{ $jsonl_gap }मजकुराऐवजी प्रत्येक ओळीवर एक JSON इव्हेंट द्या{ $line_break }{ $indent }{ $port_option }{ $port_gap }तपासायचा पोर्ट (डीफॉल्ट: { $port }){ $line_break }{ $indent }{ $readiness_option }{ $readiness_gap }सेटअप तयारी तपासणी संच चालवा{ $line_break }{ $line_break }'{ $command }' उपलब्ध नसल्यास, या चेकआउटमधून नेटिव्ह doctor बिल्ड करा:{ $line_break }{ $build_command }

journal.cli.doctor.holds.partition = रोखून ठेवलेला विभाग { $partition }

journal.cli.doctor.holds.partition.stopped = जर्नल थांबले तेव्हा विभाग { $partition } सुरू होता; त्याच्या प्रोसेस संपेपर्यंत जर्नल पुढच्या वेळी सुरू होताना तो रोखून ठेवते

journal.cli.doctor.holds.record.empty = नोंद फाइल रिकामी आहे

journal.cli.doctor.holds.record.filename = व्याप्ती डिरेक्टरीमध्ये विभाग फाइलचे नाव अवैध आहे; जर्नल तरीही ती टास्क नोंद म्हणून वाचते

journal.cli.doctor.holds.record.invalid = नोंद पार्स करता आली नाही: { $error }

journal.cli.doctor.holds.record.stray = व्याप्ती डिरेक्टरीमध्ये नोंदीव्यतिरिक्त आयटम

journal.cli.doctor.holds.record.unreadable = नोंद वाचता आली नाही: { $error }

journal.cli.doctor.holds.remove = { $path } काढून टाका: त्यात काहीही रोखून ठेवलेले नाही

journal.cli.doctor.holds.scope.unknown = व्याप्ती डिरेक्टरीचे स्वरूप ओळखले नाही; त्यात नोंद असलेले कोणतेही टास्क जर्नल तरीही रोखून ठेवते

journal.cli.doctor.holds.scope.unreadable = व्याप्ती डिरेक्टरीची सूची वाचता आली नाही: { $error }

journal.cli.doctor.holds.stray = टास्क रांगेतील सुरू असलेल्या कामांच्या पाथमध्ये डिरेक्टरी नसलेला अनपेक्षित आयटम

journal.cli.doctor.holds.unreadable = सुरू असलेल्या रोखून ठेवलेल्या कामांची डिरेक्टरी सूची वाचता आली नाही: { $error }

journal.cli.doctor.index.fix.checking = शोध स्वतःच हे तपासत आहे आणि नुकसान निश्चित झाल्यास पुन्हा तयार करेल; तपशिलासाठी { $command } चालवा

journal.cli.doctor.index.fix.deletions = शोध हे काढून टाकण्याचे प्रयत्न पुन्हा करत आहे; तपशिलासाठी { $command } चालवा

journal.cli.doctor.index.fix.errors = { $command } चालवा आणि त्याच्या त्रुटी तपासा

journal.cli.doctor.index.fix.failed.files = शोध दररोजच्या तपासणीत हे अपडेट पुन्हा करून पाहतो; तपशिलासाठी { $command } चालवा

journal.cli.doctor.index.fix.failed.work = शोध दर तासाला हे काम पुन्हा करून पाहतो; तपशिलासाठी { $command } चालवा

journal.cli.doctor.index.fix.full = { $command } चालवा

journal.cli.doctor.index.fix.rebuild = नुकसान निश्चित झाल्यावर शोध तुमच्या जर्नलमधून निर्देशिका पुन्हा तयार करतो; समस्या राहिल्यास { $command } चालवा

journal.cli.doctor.index.fix.reset = { $command } चालवा

journal.cli.doctor.index.fix.upgrade = { $brand } नवीनतम आवृत्तीवर अपडेट करा

journal.cli.doctor.index.fix.warnings = { $command } चालवा आणि त्याच्या चेतावण्या तपासा

journal.cli.doctor.journal.absent = लोकल जर्नल नाही

journal.cli.doctor.journal.caught.up.backlog.unavailable = पूर्णपणे ठरवता आले नाही; राहिलेले काम वाचता आले नाही: { $error }

journal.cli.doctor.journal.caught.up.chronicle.entry.unavailable = पूर्णपणे ठरवता आले नाही; chronicle मधील नोंद वाचता आली नाही: { $error }

journal.cli.doctor.journal.caught.up.chronicle.unavailable = पूर्णपणे ठरवता आले नाही; chronicle वाचता आली नाही: { $error }

journal.cli.doctor.journal.caught.up.configs.unavailable = पूर्णपणे ठरवता आले नाही; दैनिक कॉन्फिगरेशन वाचता आले नाही: { $error }

journal.cli.doctor.journal.caught.up.coverage.unavailable = { $day } रोजी दैनिक युनिटमध्ये कोणता डेटा समाविष्ट आहे हे ठरवता आले नाही: { $error }

journal.cli.doctor.journal.caught.up.definitions.unavailable = पूर्णपणे ठरवता आले नाही; दैनिक प्रोसेसिंगच्या व्याख्या सापडल्या नाहीत: { $error }

journal.cli.doctor.journal.caught.up.facets.day.unavailable = पूर्णपणे ठरवता आले नाही; { $day } चे सक्रिय पैलू तपासता आले नाहीत: { $error }

journal.cli.doctor.journal.caught.up.facets.unavailable = पूर्णपणे ठरवता आले नाही; पैलू वाचता आले नाहीत: { $error }

journal.cli.doctor.journal.caught.up.inspect = प्रतीक्षेत असलेले काम आणि खर्चाची कोणतीही पुष्टी पाहण्यासाठी स्थिती उघडा; जुन्या दिवसाला आजच्या नंतर प्राधान्य देण्यासाठी तो पुन्हा प्रोसेस करा

journal.cli.doctor.journal.caught.up.inventory.fix = प्रतीक्षेत असलेले काम आणि पुढची पायरी पाहण्यासाठी स्थिती उघडा

journal.cli.doctor.journal.caught.up.inventory.unavailable = संपूर्ण जर्नलची तपासणी उपलब्ध नाही: { $error }

journal.cli.doctor.journal.caught.up.inventory.waiting = संपूर्ण जर्नलच्या तपासणीचा अहवाल अजून आलेला नाही

journal.cli.doctor.journal.caught.up.outside.backlog = { $day } रोजी अलीकडील बाकी कामाच्या बाहेरचे दैनिक युनिट

journal.cli.doctor.journal.caught.up.repair = { $doctor_command } पुन्हा चालवा; समस्या राहिल्यास तुमच्या जर्नलचे लॉग तपासा

journal.cli.doctor.journal.caught.up.unit.identity = { $day } रोजी दैनिक युनिट फाइल { $file_name } वाचता आली नाही: नोंदीची ओळख तिच्या पाथशी जुळत नाही

journal.cli.doctor.journal.caught.up.unit.invalid = पूर्णपणे ठरवता आले नाही; { $day } रोजी चुकीच्या स्वरूपातील दैनिक युनिट फाइल { $file_name }: { $source }

journal.cli.doctor.journal.caught.up.unit.unreadable = पूर्णपणे ठरवता आले नाही; { $day } रोजी वाचता न येणारी दैनिक युनिट फाइल { $file_name }: { $source }

journal.cli.doctor.journal.caught.up.unit.version = { $day } रोजी दैनिक युनिट फाइल { $file_name } वाचता आली नाही: सपोर्ट नसलेली नोंद आवृत्ती { $version }

journal.cli.doctor.journal.caught.up.units.entry.unavailable = पूर्णपणे ठरवता आले नाही; { $day } ची दैनिक युनिट नोंद वाचता आली नाही: { $error }

journal.cli.doctor.journal.caught.up.units.unavailable = पूर्णपणे ठरवता आले नाही; { $day } ची दैनिक युनिट डिरेक्टरी वाचता आली नाही: { $error }

journal.cli.doctor.journal.dir.writable.move = { $path } हलवा किंवा काढून टाका, नंतर पुन्हा चालवा

journal.cli.doctor.journal.dir.writable.not.directory = जर्नलचा पाथ अस्तित्वात आहे, पण ती डिरेक्टरी नाही: { $path }

journal.cli.doctor.journal.dir.writable.parent.unwritable = जर्नल डिरेक्टरी नाही; सर्वात जवळच्या अस्तित्वात असलेल्या वरच्या डिरेक्टरीमध्ये लिहिता येत नाही: { $path }

journal.cli.doctor.journal.dir.writable.parent.writable = जर्नल डिरेक्टरी नाही; वरच्या डिरेक्टरीमध्ये ({ $path }) लिहिता येते

journal.cli.doctor.journal.dir.writable.unwritable = जर्नल डिरेक्टरीमध्ये लिहिता येत नाही: { $path }

journal.cli.doctor.journal.dir.writable.writable = जर्नल डिरेक्टरीमध्ये लिहिता येते: { $path }

journal.cli.doctor.journal.disk.space.available = तुमचे जर्नल जिथे आहे तिथे { $free } मोकळी जागा आहे ({ $path }; { $floor } पेक्षा कमी असल्यास चेतावणी)

journal.cli.doctor.journal.disk.space.low = तुमचे जर्नल जिथे आहे तिथे फक्त { $free } मोकळी जागा आहे ({ $path }; { $used }% भरले आहे; { $floor } पेक्षा कमी असल्यास चेतावणी)

journal.cli.doctor.journal.disk.space.low.fix = तुमचे जर्नल असलेल्या ड्राइव्हवर मोकळी जागा करा

journal.cli.doctor.journal.disk.space.unknown = तुमचे जर्नल जिथे आहे तिथे मोकळी जागा तपासता आली नाही ({ $path })

journal.cli.doctor.journal.disk.space.unknown.error = तुमचे जर्नल जिथे आहे तिथे मोकळी जागा तपासता आली नाही ({ $path }): { $error }

journal.cli.doctor.journal.disk.space.unknown.fix = { $path } उपलब्ध असल्याची खात्री करा आणि त्या ड्राइव्हवरील मोकळी जागा थेट तपासा

journal.cli.doctor.journal.sources.readable.healthy = शेवटच्या स्कॅनमध्ये कोणतेही वाचता न येणारे दिवस आढळले नाहीत

journal.cli.doctor.journal.sources.readable.inspect.folders = वर दिलेली दिवसांची फोल्डर तपासा. कॅलेंडर तारखेच्या स्वरूपात नसलेले नाव म्हणजे जर्नलला प्रोसेस करता येणारा दिवस नाही

journal.cli.doctor.journal.sources.readable.repair.files = वर दिलेली फाइल दुरुस्त करा, नंतर सूचीतील आधीच संपलेल्या प्रत्येक दिवसासाठी { $reprocess_command } चालवा

journal.cli.doctor.journal.sources.readable.reprocess = सूचीतील आधीच संपलेल्या प्रत्येक दिवसासाठी { $reprocess_command } चालवा

journal.cli.doctor.journal.sources.readable.stats.invalid = तपासता आले नाही: आकडेवारी वाचता येत नाही

journal.cli.doctor.journal.sources.readable.stats.missing = तपासता आले नाही: वाचण्यासाठी आकडेवारी नाही

journal.cli.doctor.journal.sources.readable.stats.predates = तपासता आले नाही: ही आकडेवारी या आवृत्तीपूर्वीची आहे

journal.cli.doctor.launchd.stale.plist.absent = launchd plist नाही

journal.cli.doctor.launchd.stale.plist.arguments.missing = plist मध्ये { $plist_argument } नाही

journal.cli.doctor.launchd.stale.plist.invalid = plist पार्स करता आली नाही: { $plist_error }: { $error }

journal.cli.doctor.launchd.stale.plist.repair.managed = ही जुनी plist काढून टाकण्यासाठी { $uninstall_command } चालवा, नंतर journal ॲप उघडा

journal.cli.doctor.launchd.stale.plist.repair.manual = { $path } तपासून पहा आणि ते कशाने तयार झाले याची खात्री नसेल तर आहे तिथेच राहू द्या; { $uninstall_command } फक्त अपेक्षित स्वरूपातील साध्या XML plist फाइलच काढून टाकते

journal.cli.doctor.launchd.stale.plist.target.exists = launchd plist चे लक्ष्य अस्तित्वात आहे ({ $path })

journal.cli.doctor.launchd.stale.plist.target.missing = plist अस्तित्वात नसलेल्या एक्झिक्युटेबल फाइलकडे निर्देश करते: { $path }

journal.cli.doctor.local.bin.solstone.reachable.file.invalid = { $path } ही फाइल नाही

journal.cli.doctor.local.bin.solstone.reachable.file.missing = { $path } नाही

journal.cli.doctor.local.bin.solstone.reachable.path.absent = { $brand } हे { $path_variable } मध्ये नाही

journal.cli.doctor.local.bin.solstone.reachable.path.mismatch = { $path_variable } मधील { $brand } हे { $resolved } कडे जाते, अपेक्षित { $expected }

journal.cli.doctor.local.bin.solstone.reachable.path.ready = { $wrapper_path } हे { $path_variable } मध्ये { $path } येथे आहे

journal.cli.doctor.local.bin.solstone.reachable.path.repair = { $path_variable } मध्ये { $bin_dir } आधी ठेवा, किंवा व्यवस्थापित रॅपरची जोडणी पुन्हा करण्यासाठी { $setup_command } चालवा

journal.cli.doctor.local.bin.solstone.reachable.symlink.ready = { $wrapper_path } ही { $path_variable } मधील { $brand } साठी { $path } येथील सिम्बॉलिक लिंक आहे

journal.cli.doctor.local.bin.solstone.reachable.windows.path.priority = तुमच्या { $path_variable } मध्ये { $install_dir } ला { $other_dir } च्या आधी ठेवा

journal.cli.doctor.local.bin.solstone.reachable.windows.ready = { $brand } हे { $path_variable } मध्ये { $path } येथे आहे

journal.cli.doctor.local.bin.solstone.reachable.windows.repair = { $executable } परत मिळवण्यासाठी जर्नल पुन्हा इंस्टॉल करा

journal.cli.doctor.local.bin.solstone.reachable.windows.terminal = नवीन टर्मिनल विंडो उघडून पुन्हा प्रयत्न करा; तरीही { $brand } सापडले नाही तर जर्नल पुन्हा इंस्टॉल करा

journal.cli.doctor.local.bin.solstone.reachable.wrapper.install = व्यवस्थापित { $brand } रॅपर इंस्टॉल करण्यासाठी { $setup_command } चालवा

journal.cli.doctor.orphan.pdf.found = { $quantity ->
    [one] वाचता येणारे दस्तऐवजाचे ट्रान्सक्रिप्ट नसलेली { $count } मूळ PDF फाइल: { $paths }
   *[other] वाचता येणारे दस्तऐवजाचे ट्रान्सक्रिप्ट नसलेल्या { $count } मूळ PDF फाइल: { $paths }
}

journal.cli.doctor.orphan.segment.pdf.chronicle.unavailable = chronicle डिरेक्टरी उपलब्ध नाही

journal.cli.doctor.orphan.segment.pdf.clear = सर्व मूळ PDF फाइलना वाचता येणारे दस्तऐवजाचे ट्रान्सक्रिप्ट आहे

journal.cli.doctor.orphan.segment.pdf.repair = मूळ PDF फाइलच्या शेजारी वाचता येणारी { $transcript_file } जोडा, नंतर { $doctor_command } पुन्हा चालवा

journal.cli.doctor.package.executable.parent = एक्झिक्युटेबल फाइलची वरची डिरेक्टरी नाही

journal.cli.doctor.package.layout = एक्झिक्युटेबल डिरेक्टरी { $directory } वरून पॅकेज केलेले प्रोसेसिंग मॉड्यूल रूट सापडले नाही{ $newline }वरची डिरेक्टरी तपासली: { $ancestor }{ $newline }site-packages संभाव्य स्थान: { $site }{ $newline }चेकआउट संभाव्य स्थान ({ $pyproject } + { $git_dir }): { $checkout }{ $newline }लेआउट शेअर अँकर { $bundle }, { $layout }, { $template }: { $install }{ $newline }Apple बंडल { $journal_payload } संभाव्य स्थान: { $embedded }

journal.cli.doctor.package.missing = इंस्टॉलेशन रूट { $root } मध्ये डिरेक्टरी { $path } नाही

journal.cli.doctor.package.none = एकही नाही

journal.cli.doctor.package.target = { $newline }Cargo टार्गेट डिरेक्टरी { $target } कोणत्याही चेकआउटच्या बाहेर आहे: तिथे बिल्ड केलेली बायनरी पेलोड शोधू शकत नाही, त्यामुळे { $target_env } चेकआउटच्या आतच ठेवा

journal.cli.doctor.package.unavailable = एक्झिक्युटेबल डिरेक्टरी { $directory } वरून पॅकेज केलेले प्रोसेसिंग मॉड्यूल रूट सापडले नाही

journal.cli.doctor.parakeet.coreml.configured = parakeet तपासणी अयशस्वी: इंस्टॉल केलेला कॅशे { $installed } कॉन्फिगर केलेल्या { $configured } शी जुळत नाही

journal.cli.doctor.parakeet.coreml.digest = parakeet तपासणी अयशस्वी: { $file } चा हॅश जुळला नाही: अपेक्षित { $expected }, आढळले { $found }

journal.cli.doctor.parakeet.coreml.failed = parakeet तपासणी अयशस्वी: { $error }

journal.cli.doctor.parakeet.coreml.missing = parakeet तपासणी अयशस्वी: फाइल नाही: { $file }

journal.cli.doctor.parakeet.coreml.missing.error = parakeet तपासणी अयशस्वी: फाइल नाही: { $file }: { $error }

journal.cli.doctor.parakeet.coreml.sentinel = parakeet तपासणी अयशस्वी: { $path } येथे सेंटिनल तयार नाही

journal.cli.doctor.parakeet.coreml.size = parakeet तपासणी अयशस्वी: { $file } चा आकार जुळला नाही: अपेक्षित { $expected }, आढळले { $found }

journal.cli.doctor.parakeet.coreml.unreadable = parakeet तपासणी अयशस्वी: { $file } वाचता आली नाही: { $error }

journal.cli.doctor.parakeet.cpp.executable = { $parakeet_cpp } तपासणी अयशस्वी: { $path } येथील { $name } एक्झिक्युटेबल नाही

journal.cli.doctor.parakeet.cpp.missing = { $parakeet_cpp } तपासणी अयशस्वी: { $path } येथे { $name } नाही

journal.cli.doctor.parakeet.cpp.model = { $parakeet_cpp } तपासणी अयशस्वी: { $path } येथे मॉडेल नाही

journal.cli.doctor.parakeet.cpp.pin = { $parakeet_cpp } पिनमध्ये { $key } नाही

journal.cli.doctor.parakeet.cpp.platform = { $os }/{ $arch } वर { $parakeet_cpp } ला सपोर्ट नाही

journal.cli.doctor.parakeet.cpp.stt.ready.backend.not.selected = कॉन्फिगर केलेले बॅकएंड { $backend_name } नाही; तपासणी लागू नाही

journal.cli.doctor.parakeet.cpp.stt.ready.binary.unavailable = { $backend_name } बायनरी सुरू होऊ शकत नाही

journal.cli.doctor.parakeet.cpp.stt.ready.install = { $backend_name } तयार नाही: { $provider_command } ने स्पीच मॉडेल डाउनलोड करा, किंवा बंडल केलेला हेल्पर नसेल तर जर्नल पुन्हा इंस्टॉल करा

journal.cli.doctor.parakeet.cpp.stt.ready.online = { $backend_name } तयार आहे (हेल्पर आणि मॉडेल स्वाक्षरी केलेल्या पॅकेजशी जुळतात, हेल्परशी संपर्क होतो)

journal.cli.doctor.parakeet.cpp.stt.ready.ready = { $backend_name } तयार आहे (बंडल केलेला हेल्पर उपलब्ध आहे, मॉडेल इंस्टॉल आहे, हेल्परशी संपर्क होतो)

journal.cli.doctor.parakeet.cpp.stt.ready.runtime.install = { $runtime_file } देणारे सिस्टमचे { $openmp } रनटाइम इंस्टॉल करा, नंतर { $doctor_command } पुन्हा चालवा

journal.cli.doctor.parakeet.cpp.stt.ready.runtime.unavailable = { $backend_name } सुरू होऊ शकत नाही: { $openmp } रनटाइम उपलब्ध नाही ({ $runtime_file })

journal.cli.doctor.parakeet.cpp.stt.ready.unsupported = { $backend_name } ला फक्त linux आणि windows वर सपोर्ट आहे

journal.cli.doctor.parakeet.helper.missing = { $parakeet } हेल्परशी संपर्क होत नाही: तुमचे जर्नल सुरू आहे, पण हेल्पर सुरू नाही

journal.cli.doctor.parakeet.helper.offline = { $parakeet } हेल्परशी संपर्क होत नाही: तुमचे जर्नल सुरू नाही

journal.cli.doctor.parakeet.helper.phase = { $parakeet } हेल्परशी संपर्क होत नाही: तुमचे जर्नल त्याची स्थिती { $phase } असल्याचे दाखवते

journal.cli.doctor.parakeet.helper.phase.checking = { $parakeet } हेल्परशी संपर्क होत नाही: तुमचे जर्नल त्याची स्थिती तपासत असल्याचे दाखवते

journal.cli.doctor.parakeet.helper.start = { $parakeet } हेल्परशी संपर्क होत नाही; तुमचे जर्नल सुरू करा: { $start_command }

journal.cli.doctor.parakeet.helper.status.unreachable = { $cause ->
    [absent] { $parakeet } हेल्परशी संपर्क होत नाही: कोणतीही प्रोसेस कनेक्शनच्या प्रतीक्षेत नाही
    [unknown] { $parakeet } हेल्परशी संपर्क होत नाही: कोणतीही प्रोसेस कनेक्शनच्या प्रतीक्षेत आहे का ते सांगता येत नाही
    [runtime] { $parakeet } हेल्परशी संपर्क होत नाही: कोणताही प्रतिसाद मिळाला नाही
    [timeout] { $parakeet } हेल्परशी संपर्क होत नाही: प्रतिसाद मिळायला खूप वेळ लागला
   *[transport] { $parakeet } हेल्परशी संपर्क होत नाही: कनेक्शन तुटले
}

journal.cli.doctor.parakeet.helper.unreachable = { $parakeet } हेल्परशी संपर्क होत नाही: { $error }

journal.cli.doctor.parakeet.reinstall = जर्नल पुन्हा इंस्टॉल करा

journal.cli.doctor.path.repair = { $path } ची मालकी/परवानग्या दुरुस्त करा

journal.cli.doctor.platform.unsupported = { $platform } वर सपोर्ट नाही

journal.cli.doctor.progress.check = { $seconds } से: { $name } तपासत आहे

journal.cli.doctor.progress.hash = { $seconds } से: { $member } पडताळत आहे ({ $total } { $megabytes } पैकी { $hashed })

journal.cli.doctor.search.log.finished = शेवटची पूर्ण झालेली शोध तपासणी वाचता आली नाही: { $error }

journal.cli.doctor.search.log.unavailable = शोध निर्देशिकेची स्थिती उपलब्ध नाही: { $error }

journal.cli.doctor.search.log.work = शोधाच्या कामाची सूची वाचता आली नाही: { $error }

journal.cli.doctor.sense.dispatch.capped.reason = शेवटच्या यशस्वी हँडलर सिंकपासून किमान 99 Sense पाठवणीच्या त्रुटी; शेवटचे कारण: { $reason }

journal.cli.doctor.sense.dispatch.capped.unknown = शेवटच्या यशस्वी हँडलर सिंकपासून किमान 99 Sense पाठवणीच्या त्रुटी; शेवटचे कारण उपलब्ध नाही

journal.cli.doctor.sense.dispatch.clear = शेवटच्या यशस्वी हँडलर सिंकपासून Sense पाठवणीच्या कोणत्याही त्रुटी नाहीत

journal.cli.doctor.sense.dispatch.count.invalid = Sense स्थिती अपूर्ण आहे: पाठवणीच्या त्रुटींची कोणतीही वैध, ऋण नसलेली संख्या नाही

journal.cli.doctor.sense.dispatch.count.out.of.range = Sense स्थिती अपूर्ण आहे: पाठवणीच्या त्रुटींची संख्या सपोर्ट असलेल्या श्रेणीच्या बाहेर आहे

journal.cli.doctor.sense.dispatch.errors.reason = { $quantity ->
    [one] शेवटच्या यशस्वी हँडलर सिंकपासून { $count } Sense पाठवणीची त्रुटी; शेवटचे कारण: { $reason }
   *[other] शेवटच्या यशस्वी हँडलर सिंकपासून { $count } Sense पाठवणीच्या त्रुटी; शेवटचे कारण: { $reason }
}

journal.cli.doctor.sense.dispatch.errors.unknown = { $quantity ->
    [one] शेवटच्या यशस्वी हँडलर सिंकपासून { $count } Sense पाठवणीची त्रुटी; शेवटचे कारण उपलब्ध नाही
   *[other] शेवटच्या यशस्वी हँडलर सिंकपासून { $count } Sense पाठवणीच्या त्रुटी; शेवटचे कारण उपलब्ध नाही
}

journal.cli.doctor.sense.dispatch.unreachable = { $cause ->
    [absent] Sense पाठवणी स्थितीची पुष्टी करता आली नाही: कोणतीही प्रोसेस कनेक्शनच्या प्रतीक्षेत नाही
    [unknown] Sense पाठवणी स्थितीची पुष्टी करता आली नाही: कोणतीही प्रोसेस कनेक्शनच्या प्रतीक्षेत आहे का ते सांगता येत नाही
    [runtime] Sense पाठवणी स्थितीची पुष्टी करता आली नाही: कोणताही प्रतिसाद मिळाला नाही
    [timeout] Sense पाठवणी स्थितीची पुष्टी करता आली नाही: प्रतिसाद मिळायला खूप वेळ लागला
   *[transport] Sense पाठवणी स्थितीची पुष्टी करता आली नाही: कनेक्शन तुटले
}

journal.cli.doctor.service.absent = कोणतीही लोकल जर्नल सर्व्हिस नाही

journal.cli.doctor.service.conflict.warning = तुमचे जर्नल बदलण्यापूर्वी macos सुपरवायझर टक्करीची चेतावणी सोडवा

journal.cli.doctor.service.crash.list = वारंवार क्रॅश होत आहे: { $services }

journal.cli.doctor.service.identity.repair = सर्व्हिस पुन्हा इंस्टॉल करण्यासाठी { $setup_command } चालवा

journal.cli.doctor.service.identity.repair.force = सर्व्हिस रिफ्रेश करण्यासाठी या इंस्टॉलेशनमधून { $setup_command } चालवा

journal.cli.doctor.service.identity.target.absent = सर्व्हिस युनिट चुकीच्या स्वरूपात आहे: { $path } मध्ये कोणतेही एक्झिक्युटेबल लक्ष्य नाही

journal.cli.doctor.service.identity.target.current = सर्व्हिसचे लक्ष्य सध्याच्या इंस्टॉलेशनशी जुळते: { $raw } -> { $path }

journal.cli.doctor.service.identity.target.mismatch = सर्व्हिसचे लक्ष्य जुळत नाही: { $raw } हे { $resolved } कडे जाते, अपेक्षित { $expected }

journal.cli.doctor.service.identity.windows.current = सर्व्हिसचे लक्ष्य सध्याच्या इंस्टॉलेशनशी जुळते: { $command }

journal.cli.doctor.service.identity.windows.mismatch = सर्व्हिसचे लक्ष्य जुळत नाही: { $mismatch }

journal.cli.doctor.service.registration.unreadable = जर्नलची सर्व्हिस नोंदणी वाचता आली नाही: { $reason }

journal.cli.doctor.service.restart.attempts = { $quantity ->
    [one] { $name } ({ $attempts } रीस्टार्ट प्रयत्न)
   *[other] { $name } ({ $attempts } रीस्टार्ट प्रयत्न)
}

journal.cli.doctor.service.running.logs = { $logs_command } चालवा

journal.cli.doctor.service.running.pid.invalid = चाचणीच्या चाइल्ड प्रोसेसचा PID प्रोसेस-ग्रुप ID मध्ये बसत नाही

journal.cli.doctor.service.running.registration.no.reader = सर्व्हिस नोंदणी वाचण्याची कोणतीही सोय नाही

journal.cli.doctor.service.running.restart = { $restart_command } चालवा; समस्या राहिल्यास { $logs_command } चालवा

journal.cli.doctor.service.running.running = जर्नल सर्व्हिस सुरू आहे

journal.cli.doctor.service.running.start = { $start_command } चालवा

journal.cli.doctor.service.running.stopped = सर्व्हिस इंस्टॉल आहे पण सुरू नाही

journal.cli.doctor.service.running.unit.failed = जर्नल सर्व्हिस युनिट अयशस्वी झाले आहे

journal.cli.doctor.service.running.unreachable = { $cause ->
    [absent] स्थिती मिळवता आली नाही: कोणतीही प्रोसेस कनेक्शनच्या प्रतीक्षेत नाही
    [unknown] स्थिती मिळवता आली नाही: कोणतीही प्रोसेस कनेक्शनच्या प्रतीक्षेत आहे का ते सांगता येत नाही
    [runtime] स्थिती मिळवता आली नाही: कोणताही प्रतिसाद मिळाला नाही
    [timeout] स्थिती मिळवता आली नाही: प्रतिसाद मिळायला खूप वेळ लागला
   *[transport] स्थिती मिळवता आली नाही: कनेक्शन तुटले
}

journal.cli.doctor.skill.state.checkout.required = राउटर skill ची स्थिती फक्त सोर्स चेकआउटमधूनच उपलब्ध आहे

journal.cli.doctor.skill.state.conflict.fix = तुम्हाला तिथे { $brand } ची skill लिंक हवी असल्यास { $paths } बाजूला ठेवा, मग { $command } चालवा

journal.cli.doctor.skill.state.directories.missing = राउटर skill डिरेक्टरी उपलब्ध नाहीत

journal.cli.doctor.skill.state.install = { $skills_command } चालवा

journal.cli.doctor.skill.state.install.project = { $command } चालवा

journal.cli.doctor.skill.state.link.foreign = { $path } येथील { $skill } दुसरीकडे निर्देश करते

journal.cli.doctor.skill.state.link.missing = { $path } येथे { $skill } नाही

journal.cli.doctor.skill.state.link.outdated = { $path } येथे { $skill } जुने झालेले आहे

journal.cli.doctor.skill.state.link.stale = { $path } येथे जुनी झालेली राउटर skill लिंक

journal.cli.doctor.skill.state.links.ready = राउटर skill { $brand }, journal इंस्टॉल आहेत आणि अद्ययावत आहेत

journal.cli.doctor.skill.state.mixed.fix = बाकीच्या लिंक अपडेट करण्यासाठी { $command } चालवा; तुम्हाला तिथे { $brand } ची skill लिंक हवी असल्यास आधी { $paths } बाजूला ठेवा

journal.cli.doctor.source.default = डीफॉल्ट

journal.cli.doctor.sources.days.more = { $days }, आणि आणखी { $more }

journal.cli.doctor.sources.fold.failed = { $quantity ->
    [one] { $count } दिवसाचे प्रोसेसिंग पूर्ण झाले नाही ({ $days })
   *[other] { $count } दिवसांचे प्रोसेसिंग पूर्ण झाले नाही ({ $days })
}

journal.cli.doctor.sources.statistics.refresh = { $command } चालवा; समस्या राहिल्यास तुमच्या जर्नलचे लॉग तपासा

journal.cli.doctor.sources.statistics.stale = तपासता आले नाही: ही आकडेवारी { $hours } तास जुनी आहे

journal.cli.doctor.sources.unreadable = { $quantity ->
    [one] { $count } दिवस स्कॅन करता आला नाही ({ $days })
   *[other] { $count } दिवस स्कॅन करता आले नाहीत ({ $days })
}

journal.cli.doctor.sources.unreadable.cause = { $quantity ->
    [one] { $count } दिवस स्कॅन करता आला नाही ({ $days }): { $day }: { $cause }
   *[other] { $count } दिवस स्कॅन करता आले नाहीत ({ $days }): { $day }: { $cause }
}

journal.cli.doctor.sources.unreadable.undated = { $quantity ->
    [one] { $count } दिवस स्कॅन करता आला नाही ({ $days }): तो दिवस: { $cause }
   *[other] { $count } दिवस स्कॅन करता आले नाहीत ({ $days }): तो दिवस: { $cause }
}

journal.cli.doctor.speakers.installation.app = { $speakers_name } चे इंस्टॉलेशन अपूर्ण आहे ({ $detail }). दुरुस्ती: journal ॲप पुन्हा इंस्टॉल करा.

journal.cli.doctor.speakers.installation.journal = { $speakers_name } चे इंस्टॉलेशन अपूर्ण आहे ({ $detail }). दुरुस्ती: जर्नल पुन्हा इंस्टॉल करा.

journal.cli.doctor.speakers.ready = { $command } इंस्टॉलेशन तयार आहे

journal.cli.doctor.speakers.reinstall.app = journal ॲप पुन्हा इंस्टॉल करा

journal.cli.doctor.speakers.unavailable = { $command } इंस्टॉलेशन उपलब्ध नाही

journal.cli.doctor.status.error = त्रुटी

journal.cli.doctor.status.fail = अयशस्वी

journal.cli.doctor.status.ok = OK

journal.cli.doctor.status.skip = वगळले

journal.cli.doctor.status.warn = चेतावणी

journal.cli.doctor.storage.inspection.log = स्टोरेज गोपनीयता: { $error }

journal.cli.doctor.storage.privacy.choice = या कॉम्प्युटरवरील इतर खात्यांना तुमचे जर्नल वाचता येऊ शकते. या ड्राइव्हवर त्याचे फोल्डर खाजगी करता आले नाही. तुम्ही ते या ड्राइव्हवर ठेवू शकता किंवा फोल्डर खाजगी ठेवणाऱ्या ड्राइव्हवर हलवू शकता. ते या ड्राइव्हवर ठेवण्यासाठी तुमच्या जर्नलच्या स्थिती पेजवर तसे निवडा.

journal.cli.doctor.summary = { $total_quantity ->
    [one] doctor: { $total } तपासणी, { $failed } अयशस्वी, { $warnings } { $warning_quantity ->
        [one] चेतावणी
       *[other] चेतावण्या
    }, { $skipped } वगळल्या, { $errors } { $error_quantity ->
        [one] त्रुटी
       *[other] त्रुटी
    }
   *[other] doctor: { $total } तपासण्या, { $failed } अयशस्वी, { $warnings } { $warning_quantity ->
        [one] चेतावणी
       *[other] चेतावण्या
    }, { $skipped } वगळल्या, { $errors } { $error_quantity ->
        [one] त्रुटी
       *[other] त्रुटी
    }
}

journal.cli.doctor.supervisor.conflict.clear = macOS सुपरवायझर टक्कर नाही (नेटिव्ह तपासणी: फक्त दुसऱ्या प्रोग्रामचे लाँचर स्कॅन; कोणताही स्पर्धक KeepAlive लाँचर आढळला नाही)

journal.cli.doctor.supervisor.conflict.repair = { $quantity ->
    [one] { $app_path } कडे निर्देश करणारा दुसऱ्या प्रोग्रामचा लाँचर काढून टाका: { $commands }; नंतर { $doctor_command } पुन्हा चालवा
   *[other] { $app_path } कडे निर्देश करणारे दुसऱ्या प्रोग्रामचे लाँचर काढून टाका: { $commands }; नंतर { $doctor_command } पुन्हा चालवा
}

journal.cli.doctor.supervisor.conflict.report = { $quantity ->
    [one] macOS सुपरवायझर टक्कर: दुसऱ्या प्रोग्रामचा { $count } { $keep_alive } लाँचर { $app_path } कडे निर्देश करतो
   *[other] macOS सुपरवायझर टक्कर: दुसऱ्या प्रोग्रामचे { $count } { $keep_alive } लाँचर { $app_path } कडे निर्देश करतात
}

journal.cli.doctor.supervisor.conflict.resolve = { $quantity ->
    [one] आधी macOS सुपरवायझर टक्कर सोडवा: { $app_path } कडे निर्देश करणारा दुसऱ्या प्रोग्रामचा लाँचर काढून टाका: { $commands }; नंतर { $doctor_command } पुन्हा चालवा
   *[other] आधी macOS सुपरवायझर टक्कर सोडवा: { $app_path } कडे निर्देश करणारे दुसऱ्या प्रोग्रामचे लाँचर काढून टाका: { $commands }; नंतर { $doctor_command } पुन्हा चालवा
}

journal.cli.doctor.supervisor.conflict.unsupported = windows वर सपोर्ट नाही

journal.cli.doctor.sync.directory.required = फ्लॅट-डिरेक्टरीमधील आतील आयटम डिरेक्टरी नाही: { $path }

journal.cli.doctor.sync.entry.changed = तपासणीदरम्यान नोंद बदलली: { $reason }

journal.cli.doctor.sync.entry.invalid = अवैध फ्लॅट-डिरेक्टरी नोंद { $entry }: { $reason }

journal.cli.doctor.sync.entry.replaced = तपासणीदरम्यान बदलले किंवा नाहीसे झाले

journal.cli.doctor.sync.entry.unsafe = इंस्टॉलेशन: लक्ष देण्याची गरज आहे{ $newline }तुमच्या जर्नलमध्ये असा एक आयटम आहे जो सुरक्षितपणे तपासता येत नाही.{ $newline }तपशिलामध्ये दिलेला आयटम तुमच्या जर्नलच्या `{ $sync_folder }` फोल्डरमधून बाहेर हलवा, नंतर पुन्हा प्रयत्न करा.{ $newline }{ $newline }तपशील:{ $newline }पाथ: { $path }{ $newline }प्रकार: { $entry_type }{ $newline }कारण: { $reason }

journal.cli.doctor.sync.entry.unsafe.bytes = इंस्टॉलेशन: लक्ष देण्याची गरज आहे{ $newline }तुमच्या जर्नलमध्ये असा एक आयटम आहे जो सुरक्षितपणे तपासता येत नाही.{ $newline }तपशिलामध्ये दिलेला आयटम तुमच्या जर्नलच्या `{ $sync_folder }` फोल्डरमधून बाहेर हलवा, नंतर पुन्हा प्रयत्न करा.{ $newline }{ $newline }तपशील:{ $newline }पाथ: { $path }{ $newline }प्रकार: { $entry_type }{ $newline }कारण: { $reason }{ $newline }नावाचे बाइट: { $bytes }

journal.cli.doctor.sync.entry.vanished = सूची वाचताना फ्लॅट-डिरेक्टरीमधील नोंद नाहीशी झाली: { $path }

journal.cli.doctor.sync.file.required = फ्लॅट-डिरेक्टरीमधील नोंद ही साधी फाइल नाही: { $path }

journal.cli.doctor.sync.folder.full = इंस्टॉलेशन: लक्ष देण्याची गरज आहे{ $newline }सुरक्षितपणे तपासण्यासाठी तुमच्या जर्नलमध्ये खूप जास्त आयटम आहेत.{ $newline }तुमच्या जर्नलच्या `{ $sync_folder }` फोल्डरमधील आयटम तपासा. तिथे नसायला हवेत याची तुम्हाला खात्री असलेलेच आयटम, 256 किंवा त्यापेक्षा कमी उरेपर्यंत बाहेर हलवा, नंतर पुन्हा प्रयत्न करा.{ $newline }{ $newline }तपशील:{ $newline }फोल्डर: { $folder }{ $newline }आढळलेले आयटम: 256 पेक्षा जास्त{ $newline }जास्तीत जास्त तपासले: 256

journal.cli.doctor.sync.folder.unsafe = इंस्टॉलेशन: लक्ष देण्याची गरज आहे{ $newline }तुमच्या जर्नलचा एक भाग सुरक्षितपणे तपासता येत नाही.{ $newline }तपशिलामध्ये दिलेला पाथ तपासा. पुन्हा प्रयत्न करण्यापूर्वी ते तुमच्या जर्नलमधील उघडता येण्याजोगे साधे फोल्डर असले पाहिजे.{ $newline }{ $newline }तपशील:{ $newline }पाथ: { $path }{ $newline }कारण: { $reason }

journal.cli.doctor.sync.heartbeat = इंस्टॉलेशन: लक्ष देण्याची गरज आहे{ $newline }दुसऱ्या फेरीकडून आलेला अलीकडचा नियमित सिग्नल आढळला आहे.{ $newline }थोडा वेळ थांबा, नंतर पुन्हा प्रयत्न करा.

journal.cli.doctor.sync.identity.changed = फ्लॅट-डिरेक्टरीची ओळख बदलली: { $path }

journal.cli.doctor.sync.io = { $path } साठी { $operation } अयशस्वी: { $reason }

journal.cli.doctor.sync.kind.blockdevice = ब्लॉक डिव्हाइस

journal.cli.doctor.sync.kind.characterdevice = कॅरेक्टर डिव्हाइस

journal.cli.doctor.sync.kind.directory = डिरेक्टरी

journal.cli.doctor.sync.kind.fifo = नेम्ड पाइप

journal.cli.doctor.sync.kind.other = इतर फाइलसिस्टम ऑब्जेक्ट

journal.cli.doctor.sync.kind.regularfile = साधी फाइल

journal.cli.doctor.sync.kind.socket = Unix सॉकेट

journal.cli.doctor.sync.kind.symlink = सिम्बॉलिक लिंक

journal.cli.doctor.sync.local = फक्त हा कॉम्प्युटर ({ $host })

journal.cli.doctor.sync.path.invalid = अवैध फ्लॅट-डिरेक्टरी पाथ { $path }: { $reason }

journal.cli.doctor.sync.peer.legacy = फक्त हा कॉम्प्युटर ({ $host }){ $newline }  शेवटची इतर लिहिणारी प्रोसेस: { $writer } (जुना कॉम्प्युटर { $prefix }...)

journal.cli.doctor.sync.peer.unknown = फक्त हा कॉम्प्युटर ({ $host }){ $newline }  शेवटची इतर लिहिणारी प्रोसेस: { $writer } (ओळख न पटलेला नियमित सिग्नल)

journal.cli.doctor.sync.peer.writer = फक्त हा कॉम्प्युटर ({ $host }){ $newline }  शेवटची इतर लिहिणारी प्रोसेस: { $writer } (लिहिणारी प्रोसेस { $prefix }... फेरी { $run })

journal.cli.doctor.sync.reason.disappeared = तपासणीदरम्यान नोंद नाहीशी झाली

journal.cli.doctor.sync.reason.nonregular = साधी फाइल नाही ({ $kind })

journal.cli.doctor.sync.reason.oversized = साधी फाइल { $size } बाइट आहे, मर्यादा { $limit } आहे

journal.cli.doctor.sync.reason.read = तपासलेली फाइल वाचता आली नाही

journal.cli.doctor.sync.size = तपासण्यासाठी खूप मोठे: { $path } ({ $kind }) ही फाइल { $size } बाइट आहे, { $limit } मर्यादेपेक्षा जास्त

journal.cli.doctor.sync.symlink = फ्लॅट-डिरेक्टरीमधील आतील आयटम सिम्बॉलिक लिंक आहे: { $path }

journal.cli.doctor.sync.unsupported = इंस्टॉलेशन: लक्ष देण्याची गरज आहे{ $newline }या प्लॅटफॉर्मवर सिंक पुन्हा स्कॅन करण्याची सुविधा उपलब्ध नाही.

journal.cli.doctor.sync.unverifiable = इंस्टॉलेशन: लक्ष देण्याची गरज आहे{ $newline }स्टार्टअपची स्थिती पडताळता आली नाही.{ $newline }थोडा वेळ थांबा, नंतर पुन्हा प्रयत्न करा.

journal.cli.doctor.sync.waiting = इंस्टॉलेशन: प्रतीक्षेत{ $newline }दुसऱ्या फेरीकडून आलेला अलीकडचा नियमित सिग्नल आढळला.{ $newline }ती ॲक्टिव्हिटी सुरू राहते का ते तपासताना { $brand } ॲप प्रतीक्षेत आहे. ते लवकरच पुन्हा तपासेल.

journal.cli.doctor.task.pace.about.cap = एक काम जास्त वेळ चालत आहे; त्याने मर्यादा ओलांडल्यास ते आपोआप थांबवले जाईल. ते सतत घडल्याशिवाय काही करण्याची गरज नाही

journal.cli.doctor.task.pace.healthy = टास्क वेळेनुसार सुरू आहेत

journal.cli.doctor.task.pace.retry.wait = विचारप्रक्रिया अनेक वेळा अयशस्वी झाली. पुन्हा प्रयत्न करण्यापूर्वी तुमचे जर्नल काही मिनिटे थांबत आहे.

journal.cli.doctor.task.pace.status.unavailable = सुपरवायझर स्थिती उपलब्ध नाही

journal.cli.doctor.task.queue.holds.absent = सुरू असलेल्या किंवा रोखून ठेवलेल्या टास्क विभागाच्या नोंदी नाहीत

journal.cli.doctor.task.queue.holds.clear = सर्व टास्क विभागाच्या नोंदी व्यवस्थित आहेत

journal.cli.doctor.tasks.duration = { $task } ({ $limit } से मर्यादेपैकी { $seconds } से)

journal.cli.doctor.tasks.long = जास्त वेळ सुरू असलेले: { $tasks }

journal.cli.doctor.transcription.unretryable = { $quantity ->
    [one] { $count } रेकॉर्डिंगवर जर्नल स्वतः पुन्हा प्रयत्न करणार नाही ({ $handler_key }: { $handler }, { $reason_key }: { $reason_code }): { $identities }
   *[other] { $count } रेकॉर्डिंगवर जर्नल स्वतः पुन्हा प्रयत्न करणार नाही ({ $handler_key }: { $handler }, { $reason_key }: { $reason_code }): { $identities }
}

journal.cli.doctor.unretryable.transcribe.input.clear = 0 रेकॉर्डिंगवर जर्नल स्वतः पुन्हा प्रयत्न करणार नाही (handler: { $handler }, { $reason_key }: { $reason_code })

journal.cli.doctor.unretryable.transcribe.input.days.unreadable = chronicle दिवस वाचता आले नाहीत: { $error }

journal.cli.doctor.unretryable.transcribe.input.directory.unreadable = भाग डिरेक्टरी { $path } वाचता आली नाही: { $error }

journal.cli.doctor.unretryable.transcribe.input.entry.unreadable = { $path } मधील भाग नोंद वाचता आली नाही: { $error }

journal.cli.doctor.unretryable.transcribe.input.handler.missing = { $path } मधील प्रोसेसिंग नोंदीत handler फील्ड नाही

journal.cli.doctor.unretryable.transcribe.input.identity.invalid = { $path } मधील भाग ओळख अवैध आहे: { $error }

journal.cli.doctor.unretryable.transcribe.input.open = { $path } उघडता आले नाही: { $error }

journal.cli.doctor.unretryable.transcribe.input.read = { $path } वाचता आले नाही: { $error }

journal.cli.doctor.unretryable.transcribe.input.row.encoding = { $path } मधील पहिली ओळ वैध UTF-8 नाही: { $error }

journal.cli.doctor.unretryable.transcribe.input.row.json = { $path } मधील पहिली ओळ वैध JSON नाही: { $error }

journal.cli.doctor.unretryable.transcribe.input.row.large = { $path } मधील पहिली ओळ बाइट मर्यादेपेक्षा मोठी आहे

journal.cli.doctor.unretryable.transcribe.input.row.unavailable = { $path } मधील पहिली ओळ ठरवता येत नाही किंवा बाइट मर्यादेपेक्षा मोठी आहे

journal.cli.doctor.unretryable.transcribe.input.scan.failed = किती रेकॉर्डिंगवर जर्नल स्वतः पुन्हा प्रयत्न करणार नाही हे ठरवता आले नाही ({ $reason })

journal.cli.doctor.unretryable.transcribe.input.segments.unreadable = दिवस { $day } साठी भागांची सूची वाचता आली नाही: { $error }

journal.cli.doctor.usage.argument = वापर: { $syntax }{ $line_break }{ $command }: त्रुटी: अनपेक्षित आर्ग्युमेंट

journal.cli.doctor.usage.formats = वापर: { $syntax }{ $line_break }{ $command }: त्रुटी: { $json_flag } आणि { $jsonl_flag } एकत्र वापरता येत नाहीत

journal.cli.doctor.usage.port = वापर: { $syntax }{ $line_break }{ $command }: त्रुटी: { $port_flag } साठी पूर्णांक आवश्यक आहे

journal.cli.doctor.vad.contract = { $vad } हेल्पर चालला, पण त्याने closed-stdin वापर करार कळवला नाही (एक्झिट { $exit_code }): { $stderr }

journal.cli.doctor.vad.executable = { $vad } हेल्परसाठी सध्याची एक्झिक्युटेबल फाइल शोधून काढता आली नाही: { $error }

journal.cli.doctor.vad.layout = { $vad } हेल्परचा शोध सुरू असलेल्या स्वाक्षरी केलेल्या ॲप पेलोडच्या बाहेर आहे

journal.cli.doctor.vad.loader = { $vad } हेल्परला { $library } लोड करता आले नाही

journal.cli.doctor.vad.missing = { $vad } हेल्पर बायनरी नाही: { $path }

journal.cli.doctor.vad.parent = { $vad } हेल्पर शोधण्यासाठी सध्याच्या एक्झिक्युटेबल फाइलची वरची डिरेक्टरी नाही

journal.cli.doctor.vad.probe.log = { $vad } हेल्परची चाचणी अयशस्वी: { $error }

journal.cli.doctor.vad.ready = { $vad } हेल्पर सुरू करण्यायोग्य आहे (closed-stdin वापर करार)

journal.cli.doctor.vad.repair.install = जर्नल पुन्हा इंस्टॉल करा, नंतर { $doctor_command } पुन्हा चालवा

journal.cli.doctor.vad.repair.install.app = journal ॲप पुन्हा इंस्टॉल करा, नंतर { $doctor_command } पुन्हा चालवा

journal.cli.doctor.vad.repair.restart = जर्नल रीस्टार्ट करा, नंतर { $doctor_command } पुन्हा चालवा; तरीही टाइमआउट झाल्यास जर्नल पुन्हा इंस्टॉल करा

journal.cli.doctor.vad.repair.restart.app = journal ॲप रीस्टार्ट करा, नंतर { $doctor_command } पुन्हा चालवा; तरीही टाइमआउट झाल्यास journal ॲप पुन्हा इंस्टॉल करा

journal.cli.doctor.vad.spawn = { $vad } हेल्पर चालवता आला नाही: { $cause }

journal.cli.doctor.vad.timeout = { $vad } हेल्पर { $timeout } वेळेत बंद झाला नाही

journal.cli.doctor.vad.unresolved = { $vad } हेल्परचा पाथ शोधून काढता आला नाही: { $cause }

journal.cli.doctor.windows.onnx.helper = { $onnx } हेल्पर स्वाक्षरी केलेल्या ॲप पेलोडचा घोषित कॉम्पोनंट नाही

journal.cli.doctor.windows.onnx.member = स्वाक्षरी केलेला { $onnx } ॲप पेलोड { $member } नाकारतो: { $error }

journal.cli.doctor.windows.onnx.platform = { $windows } { $onnx } पॅकेज पडताळणीसाठी { $windows } रनटाइम आवश्यक आहे

journal.cli.doctor.windows.onnx.verification = स्वाक्षरी केलेल्या { $onnx } ॲप पेलोडची पडताळणी करता आली नाही: { $error }

journal.cli.doctor.windows.parakeet.executable = सुरू असलेली जर्नलची एक्झिक्युटेबल फाइल शोधता आली नाही: { $error }

journal.cli.doctor.windows.parakeet.layout = सुरू असलेली जर्नलची एक्झिक्युटेबल फाइल पॅकेजच्या bin डिरेक्टरीमध्ये नाही: { $path }

journal.cli.doctor.windows.parakeet.member = स्वाक्षरी केलेला { $parakeet_name } ॲप पेलोड { $member } नाकारतो: { $error }

journal.cli.doctor.windows.parakeet.parent = सुरू असलेल्या जर्नलच्या एक्झिक्युटेबल फाइलची वरची डिरेक्टरी नाही: { $path }

journal.cli.doctor.windows.parakeet.platform = Windows { $parakeet_name } पॅकेज पडताळणीसाठी Windows रनटाइम आवश्यक आहे

journal.cli.doctor.windows.parakeet.root = पॅकेजच्या bin डिरेक्टरीला पॅकेज रूट नाही: { $path }

journal.cli.doctor.windows.parakeet.verification = स्वाक्षरी केलेल्या { $parakeet_name } ॲप पेलोडची पडताळणी करता आली नाही: { $error }

journal.cli.importer.arg.archive.conflict.commands = अनोळखी आर्ग्युमेंट: ऑडिओ संग्रह कमांडमध्ये टक्कर

journal.cli.importer.arg.archive.conflict.flags = अनोळखी आर्ग्युमेंट: ऑडिओ संग्रह फ्लॅगमध्ये टक्कर

journal.cli.importer.arg.archive.identity.scope = --archive-identity फक्त --audio-archive सोबतच वैध आहे

journal.cli.importer.arg.archive.identity.sha256 = --archive-identity हा SHA-256 आयडेंटिफायर असला पाहिजे

journal.cli.importer.arg.error = solstone journal importer: त्रुटी: { $detail }

journal.cli.importer.arg.expected.one = आर्ग्युमेंट { $argument }: एक आर्ग्युमेंट अपेक्षित आहे

journal.cli.importer.arg.facet.scope = --facet फक्त एक ऑडिओ किंवा मजकूर फाइल किंवा शरीर इंपोर्ट करतानाच वैध आहे

journal.cli.importer.arg.invalid.int = आर्ग्युमेंट { $flag }: अवैध पूर्णांक मूल्य: '{ $value }'

journal.cli.importer.arg.media.required = पुढील आर्ग्युमेंट आवश्यक आहेत: media

journal.cli.importer.arg.offset.limit.scope = अनोळखी आर्ग्युमेंट: --offset/--limit फक्त --audio-archive-members सोबतच वैध आहेत

journal.cli.importer.arg.resume.scope = अनोळखी आर्ग्युमेंट: --resume फक्त --audio-archive सोबतच वैध आहे

journal.cli.importer.arg.source.zone.scope = अनोळखी आर्ग्युमेंट: --source-zone फक्त --audio-archive सोबतच वैध आहे

journal.cli.importer.arg.unrecognized = अनोळखी आर्ग्युमेंट: { $arguments }

journal.cli.importer.arg.usage = वापर: solstone journal importer [-h] [options] media [timestamp]

journal.cli.importer.audio.archive.admitted.line1 = संग्रह { $run_id }: { $members }, { $source_bytes }, { $days }, { $tiles }

journal.cli.importer.audio.archive.changed = प्रीव्ह्यूनंतर संग्रह बदलला; त्याचा पुन्हा प्रीव्ह्यू पहा

journal.cli.importer.audio.archive.complete.line2 = सेव्ह केलेले: { $parts } ({ $tiles }); प्रोसेसिंग बाकी: { $pending }, प्रोसेस केलेले: { $processed }, उपलब्ध नसलेले: { $unavailable }, नाकारलेले: { $rejected }

journal.cli.importer.audio.archive.complete.run = { $operation ->
    [new] नवीन ऑडिओ संग्रह फेरी: { $run_id }
    [resume] ऑडिओ संग्रह फेरी पुन्हा सुरू केली: { $run_id }
   *[unchanged] ऑडिओ संग्रह फेरी, सेव्ह करण्यासाठी काहीही बाकी नाही: { $run_id }
}

journal.cli.importer.audio.archive.dry.run.resume = स्वीकारलेली फेरी तपासण्यासाठी --audio-archive-status वापरा

journal.cli.importer.audio.archive.failed = ऑडिओ संग्रह अयशस्वी: { $error }

journal.cli.importer.audio.archive.folder.needs.zone = फोल्डरसाठी --source-zone आवश्यक आहे

journal.cli.importer.audio.archive.left.out.count = { $reason }: { $count }

journal.cli.importer.audio.archive.left.out.header = वगळले:

journal.cli.importer.audio.archive.left.out.inline = वगळले: { $counts }

journal.cli.importer.audio.archive.left.out.reason = { $reason ->
    [source_rejected] फाइल वापरता आली नाही
    [unreadable] फाइल वाचता आली नाही
    [unsupported] खराब झालेली, किंवा हा इंपोर्ट वापरू शकणारा प्रकार नाही
    [changed] पहिल्यांदा वाचल्यानंतर फाइल बदलली
    [bad_duration] रेकॉर्डिंग रिकामे आहे
    [unsettled_time] सुरुवातीची वेळ अज्ञात आहे
    [nonexistent_local_time] घड्याळ बदलल्यामुळे सुरुवातीची वेळ वगळली गेली
    [conflicting_evidence] सुरुवातीच्या वेळा जुळत नाहीत
    [interval_conflict] दुसऱ्या रेकॉर्डिंगशी ओव्हरलॅप होते
    [held_by_existing_run] आधीच दुसऱ्या फेरीत आहे
    [duplicate_member] तेच रेकॉर्डिंग आधीच या फेरीत आहे
    [published_tile] त्या वेळेसाठी काहीतरी आधीच सेव्ह केले आहे
   *[other] इतर कारण
}

journal.cli.importer.audio.archive.members.failed = ऑडिओ संग्रहाचे सदस्य वाचता आले नाहीत: { $error }

journal.cli.importer.audio.archive.members.included = समाविष्ट

journal.cli.importer.audio.archive.members.row = { $name } ({ $bytes } बाइट, { $duration } ms): { $state }

journal.cli.importer.audio.archive.members.summary = ऑडिओ संग्रहाचे सदस्य: run_id={ $run_id } offset={ $offset } count={ $count }

journal.cli.importer.audio.archive.preview.line1 = ऑडिओ संग्रह प्रीव्ह्यू: { $members }, { $source_bytes }, { $days }, { $tiles }

journal.cli.importer.audio.archive.progress.saved = सेव्ह केलेले: { $saved }, एकूण { $total } ({ $tiles })

journal.cli.importer.audio.archive.span.line = कालावधी: { $span }

journal.cli.importer.audio.archive.span.none = एकही नाही

journal.cli.importer.audio.archive.span.range = { $first } ते { $last }

journal.cli.importer.audio.archive.status.failed = ऑडिओ संग्रहाची स्थिती उपलब्ध नाही: { $error }

journal.cli.importer.audio.archive.status.summary = ऑडिओ संग्रहाची स्थिती: run_id={ $run_id } total_parts={ $total_parts } saved_parts={ $saved_parts } saved_tiles={ $saved_tiles } pending_processing={ $pending } processed_parts={ $processed } unavailable_parts={ $unavailable } rejected_parts={ $rejected } save_complete={ $save_complete }

journal.cli.importer.audio.archive.zone.changed = प्रीव्ह्यूनंतर टाइम झोन बदलला; त्याचा पुन्हा प्रीव्ह्यू पहा

journal.cli.importer.audio.complete = सामान्य ऑडिओ इंपोर्ट पूर्ण झाला: { $outcome }

journal.cli.importer.audio.dropped.notice = या रेकॉर्डिंगचा काही भाग इंपोर्ट करता आला नाही: रेकॉर्डिंगमध्ये { $ranges }. इतर भाग तुमच्या जर्नलमध्ये आहेत आणि फाइल पुन्हा इंपोर्ट केल्यास ते दुसऱ्यांदा जोडले जातील.

journal.cli.importer.audio.dropped.range = { $start } ते { $end }

journal.cli.importer.audio.failed = ऑडिओ इंपोर्ट अयशस्वी: { $error }

journal.cli.importer.audio.manifest.failed = ऑडिओ इंपोर्ट तुमच्या जर्नलमध्ये सेव्ह झाला, पण या फाइलवर इंपोर्ट झाल्याचा मार्कर लावता आला नाही, त्यामुळे ती पुन्हा इंपोर्ट केल्यास दुसऱ्यांदा जोडली जाईल: { $error }

journal.cli.importer.audio.processing.failed = ऑडिओ इंपोर्ट प्रोसेसिंग अयशस्वी: { $segments }

journal.cli.importer.audio.processing.stalled = इंपोर्टरने प्रतीक्षा थांबवली तेव्हा ऑडिओ इंपोर्ट प्रोसेसिंग अजून सुरू होते: { $segments }

journal.cli.importer.audio.runtime.failed = ऑडिओ इंपोर्ट रनटाइम अयशस्वी: { $error }

journal.cli.importer.backends.header = सिंक करता येणारी बॅकएंड:

journal.cli.importer.blog.by = लेखक: { $value }

journal.cli.importer.blog.choose = निवडा…

journal.cli.importer.blog.clock = घड्याळ मागे नेले गेले तेव्हा ती वेळ दोनदा आली; या नोंदींसाठी त्यापैकी कोणती वापरायची?

journal.cli.importer.blog.comments = टिप्पण्या त्यांच्या लेखकांसह समाविष्ट करा

journal.cli.importer.blog.conflict = { $value } ची ही आवृत्तीसुद्धा तुमच्या जर्नलमध्ये जोडायची का?

journal.cli.importer.blog.current.mood = मूडची नोंद: { $value }

journal.cli.importer.blog.current.music = संगीत: { $value }

journal.cli.importer.blog.description = जुन्या ब्लॉगमधील पोस्ट आणि टिप्पण्या तुमच्या जर्नलमध्ये आणा

journal.cli.importer.blog.dreamwidth = Dreamwidth

journal.cli.importer.blog.earlier = पहिल्यांदा आलेली वेळ

journal.cli.importer.blog.future = भविष्यातील तारखेच्या नोंदी

journal.cli.importer.blog.kept = तुमच्या जर्नलने तुमच्या ब्लॉग एक्सपोर्टची कॉपी ठेवली आहे

journal.cli.importer.blog.later = दुसऱ्यांदा आलेली वेळ

journal.cli.importer.blog.links = लिंक म्हणून ठेवलेले मीडिया संदर्भ: { $value }

journal.cli.importer.blog.livejournal = LiveJournal

journal.cli.importer.blog.missingdate = वापरण्यायोग्य तारीख नसलेल्या नोंदी

journal.cli.importer.blog.missingid = ID नसलेल्या नोंदी

journal.cli.importer.blog.name = या ब्लॉगचे नाव (त्याच्या इतर एक्सपोर्टसाठी हेच नाव वापरा)

journal.cli.importer.blog.no = नाही

journal.cli.importer.blog.on = पोस्ट { $value } ला उत्तर

journal.cli.importer.blog.originals = जोडलेल्या मीडियाच्या कॉपी ठेवा

journal.cli.importer.blog.orphans = या एक्सपोर्टमध्ये जुळणारी पोस्ट नसलेली उत्तरे: { $value }

journal.cli.importer.blog.other = दुसरी ब्लॉग साइट

journal.cli.importer.blog.partial = वर सूचीत दिलेल्या आयटमशिवाय पुढे सुरू ठेवायचे का?

journal.cli.importer.blog.platform = हा ब्लॉग कुठून आला आहे?

journal.cli.importer.blog.reply = उत्तर

journal.cli.importer.blog.revised = या नोंदीची दुसरी आवृत्ती

journal.cli.importer.blog.revision = ही आवृत्ती जोडा

journal.cli.importer.blog.skip = ही आवृत्ती वगळा

journal.cli.importer.blog.skipped = वगळलेल्या नोंदी: { $value }

journal.cli.importer.blog.undated = उत्तराची तारीख अज्ञात, पोस्टच्या तारखेवर दाखवले आहे

journal.cli.importer.blog.unplacedmedia = जुळणारी पोस्ट नसलेला मीडिया

journal.cli.importer.blog.untitled = शीर्षक नसलेली पोस्ट

journal.cli.importer.blog.yes = होय

journal.cli.importer.blog.zone = ब्लॉगने वापरलेला टाइम झोन

journal.cli.importer.body.apple.already.ran = हा इंपोर्ट आधीच चालला आहे, त्यामुळे काहीही आणले गेले नाही. Apple Health कार्डवरून नवीन इंपोर्ट सुरू करा.

journal.cli.importer.body.apple.card.only = --import-id फक्त Apple चे आरोग्य ॲप एक्सपोर्ट त्याच्या कार्डवरून सेव्ह करण्यासाठी आहे, त्यामुळे काहीही आणले गेले नाही.

journal.cli.importer.body.apple.preview.intro = हे Apple चे आरोग्य ॲप एक्सपोर्ट असल्याचे दिसते. हे सेव्ह करताना हे वाचले जाते: { $head } आणि { $tail }.

journal.cli.importer.body.apple.preview.moves = { $quantity ->
    [one] होय म्हटल्यास दुसऱ्या पैलूमध्ये आधीच सूचीत असलेली जास्तीत जास्त 1 नोंद हलवली जाऊ शकते.
   *[other] होय म्हटल्यास दुसऱ्या पैलूमध्ये आधीच सूचीत असलेल्या जास्तीत जास्त { $count } नोंदी हलवल्या जाऊ शकतात.
}

journal.cli.importer.body.apple.preview.span = हा डेटा { $first } पासून { $last } पर्यंत आहे: { $workouts }, { $nights } (झोपेच्या टप्प्यांवरून), { $mindful }, { $readings }, { $daily } आणि { $logged }.

journal.cli.importer.body.apple.reads.daily = पावले आणि अंतर यांसारख्या दिवसाच्या एकूण बेरजा

journal.cli.importer.body.apple.reads.logged = अन्न आणि लक्षणे यांसारख्या नोंद केलेल्या नोंदी

journal.cli.importer.body.apple.reads.mindful = माइंडफुल वेळ

journal.cli.importer.body.apple.reads.readings = हृदयाचे ठोके आणि इतर मोजमापे

journal.cli.importer.body.apple.reads.sleep = झोप

journal.cli.importer.body.apple.reads.workouts = वर्कआउट

journal.cli.importer.body.apple.unknown.import = --import-id शी जुळणारा कोणताही इंपोर्ट नाही, त्यामुळे काहीही आणले गेले नाही.

journal.cli.importer.body.apple.whole = Apple चे आरोग्य ॲप इंपोर्ट नेहमी संपूर्ण एक्सपोर्ट वाचतो, त्यामुळे त्यात --date-from, --date-to किंवा --force चालत नाहीत. काहीही सेव्ह केले नाही; ते काढून पुन्हा चालवा.

journal.cli.importer.body.apple.wrong.export = त्या इंपोर्टमध्ये हे एक्सपोर्ट नाही, त्यामुळे काहीही आणले गेले नाही.

journal.cli.importer.body.days.hidden = { $quantity ->
    [one] आर्काइव्हमध्ये शरीराच्या डेटाचा 1 दिवस लपवलेला होता, त्यामुळे तो या जर्नलमध्येही लपवला आहे.
   *[other] आर्काइव्हमध्ये शरीराच्या डेटाचे { $count } दिवस लपवलेले होते, त्यामुळे ते या जर्नलमध्येही लपवले आहेत.
}

journal.cli.importer.body.facet.ask.existing = तुमचे वर्कआउट, झोप आणि शरीराचा इतर डेटा तुम्ही { $facet } असे नाव दिलेल्या पैलूमध्ये ठेवायचा का?

journal.cli.importer.body.facet.ask.make.body = तुमचे वर्कआउट, झोप आणि शरीराचा इतर डेटा यांसाठी शरीर पैलू तयार करायचा का?

journal.cli.importer.body.facet.ask.unmute = तुमचा शरीर पैलू म्यूट केलेला आहे. तुमचे वर्कआउट, झोप आणि शरीराचा इतर डेटा यांसाठी तो पुन्हा चालू करायचा का?

journal.cli.importer.body.facet.moves.body = { $quantity ->
    [one] होय म्हटल्यास ॲक्टिव्हिटी व्ह्यूवर आधीच सूचीत असलेली जास्तीत जास्त 1 नोंद { $from } मधून हलवली जाऊ शकते.
   *[other] होय म्हटल्यास ॲक्टिव्हिटी व्ह्यूवर आधीच सूचीत असलेल्या जास्तीत जास्त { $count } नोंदी { $from } मधून हलवल्या जाऊ शकतात.
}

journal.cli.importer.body.facet.moves.strava = { $quantity ->
    [one] होय म्हटल्यास आधीच वर्गीकरण केलेला 1 वर्कआउट { $from } मधून हलवला जातो.
   *[other] होय म्हटल्यास आधीच वर्गीकरण केलेले { $count } वर्कआउट { $from } मधून हलवले जातात.
}

journal.cli.importer.body.facet.no.means.body = तुम्ही नाही म्हटल्यास, नवीन वर्कआउट आणि झोप ॲक्टिव्हिटी व्ह्यूवर सूचीबद्ध केली जात नाहीत आणि काही पैलूंपुरते मर्यादित एजंट ती पाहू शकणार नाहीत. शोध आणि शरीर व्ह्यूमध्ये ती अजूनही दिसतात.

journal.cli.importer.body.facet.no.means.strava = तुम्ही नाही म्हटल्यास, नवीन वर्कआउट ॲक्टिव्हिटी व्ह्यूवर सूचीबद्ध केले जात नाहीत, त्यांतून कोणतेही लोक किंवा गोष्टी येत नाहीत आणि काही पैलूंपुरते मर्यादित एजंट ते पाहू शकणार नाहीत. शोध आणि शरीर व्ह्यूमध्ये ते अजूनही दिसतात.

journal.cli.importer.body.facet.prompt.yn = { $question } [y/n]

journal.cli.importer.body.facet.save.failed = तुमचे उत्तर सेव्ह करता आले नाही: { $error }

journal.cli.importer.body.oura.bad.date = { $flag } साठी 2026-01-31 सारखी तारीख लागते, आणि { $text } तशी तारीख नाही. काहीही वाचले गेले नाही.

journal.cli.importer.body.oura.date.to.needs.from = --date-to सोबत --date-from आवश्यक आहे. काहीही वाचले गेले नाही.

journal.cli.importer.body.oura.range.future = ती श्रेणी आजच्या पुढे जाते आणि Oura कडे तिथे अजून काहीही नाही. काहीही वाचले गेले नाही.

journal.cli.importer.body.oura.window.conflict = --window-days किंवा तारखा वापरा, दोन्ही एकत्र नाही. काहीही वाचले गेले नाही.

journal.cli.importer.body.oura.window.zero = --window-days साठी किमान एक दिवस लागतो. काहीही वाचले गेले नाही.

journal.cli.importer.body.zones.hours = { $quantity ->
    [one] { $source } चा 1 तास चुकीच्या वेळेत दिसू शकतो: या जर्नलने { $source } साठी ठेवलेल्या टाइम झोनपेक्षा वेगळ्या टाइम झोनमध्ये तो सेव्ह झाला होता.
   *[other] { $source } चे { $count } तास चुकीच्या वेळेत दिसू शकतात: या जर्नलने { $source } साठी ठेवलेल्या टाइम झोनपेक्षा वेगळ्या टाइम झोनमध्ये ते सेव्ह झाले होते.
}

journal.cli.importer.body.zones.under.hour = { $source } मधील एका तासापेक्षा कमी कालावधीचा डेटा चुकीच्या वेळेत दिसू शकतो: या जर्नलने { $source } साठी ठेवलेल्या टाइम झोनपेक्षा वेगळ्या टाइम झोनमध्ये तो सेव्ह झाला होता.

journal.cli.importer.connect.available = कनेक्ट करता येणारी बॅकएंड: oura, plaud

journal.cli.importer.connect.oura.both.required = Oura साठी क्लायंट ID आणि क्लायंट सीक्रेट दोन्ही लागतात, त्यामुळे काहीही सेव्ह केले नाही.

journal.cli.importer.connect.oura.done = Oura कनेक्ट झाले आहे, आणि कनेक्शन या जर्नलच्या सेटिंग्जमध्ये सेव्ह केले आहे.

journal.cli.importer.connect.oura.scopes = मागितलेल्या परवानग्या: { $scopes }

journal.cli.importer.connect.unknown.backend = अज्ञात कनेक्ट बॅकएंड: { $backend }

journal.cli.importer.count.attendee = { $quantity ->
    [one] 1 स्वतंत्र सहभागी
   *[other] { $count } स्वतंत्र सहभागी
}

journal.cli.importer.count.calendar.event = { $quantity ->
    [one] 1 कॅलेंडरमधील इव्हेंट
   *[other] { $count } कॅलेंडरमधील इव्हेंट
}

journal.cli.importer.count.conversation = { $quantity ->
    [one] 1 संभाषण
   *[other] { $count } संभाषणे
}

journal.cli.importer.count.daily.total = { $quantity ->
    [one] 1 दिवसाची एकूण बेरीज
   *[other] { $count } दिवसांच्या एकूण बेरजा
}

journal.cli.importer.count.day = { $quantity ->
    [one] 1 दिवस
   *[other] { $count } दिवस
}

journal.cli.importer.count.entity = { $quantity ->
    [one] 1 घटक
   *[other] { $count } घटक
}

journal.cli.importer.count.event = { $quantity ->
    [one] 1 इव्हेंट
   *[other] { $count } इव्हेंट
}

journal.cli.importer.count.facet = { $quantity ->
    [one] 1 पैलू
   *[other] { $count } पैलू
}

journal.cli.importer.count.logged.entry = { $quantity ->
    [one] नोंद केलेली 1 नोंद
   *[other] नोंद केलेल्या { $count } नोंदी
}

journal.cli.importer.count.member = { $quantity ->
    [one] 1 सदस्य
   *[other] { $count } सदस्य
}

journal.cli.importer.count.message = { $quantity ->
    [one] 1 मेसेज
   *[other] { $count } मेसेज
}

journal.cli.importer.count.mindful.session = { $quantity ->
    [one] 1 माइंडफुल सेशन
   *[other] { $count } माइंडफुल सेशन
}

journal.cli.importer.count.night = { $quantity ->
    [one] 1 रात्र
   *[other] { $count } रात्री
}

journal.cli.importer.count.part = { $quantity ->
    [one] 1 भाग
   *[other] { $count } भाग
}

journal.cli.importer.count.pdf.document = { $quantity ->
    [one] 1 दस्तऐवज
   *[other] { $count } दस्तऐवज
}

journal.cli.importer.count.reading = { $quantity ->
    [one] 1 मोजमाप
   *[other] { $count } मोजमापे
}

journal.cli.importer.count.recording = { $quantity ->
    [one] 1 रेकॉर्डिंग
   *[other] { $count } रेकॉर्डिंग
}

journal.cli.importer.count.segment = { $quantity ->
    [one] 1 भाग
   *[other] { $count } भाग
}

journal.cli.importer.count.source.byte = { $quantity ->
    [one] 1 मूळ बाइट
   *[other] { $count } मूळ बाइट
}

journal.cli.importer.count.tile = { $quantity ->
    [one] 1 ऑडिओचा तुकडा
   *[other] { $count } ऑडिओचे तुकडे
}

journal.cli.importer.count.total.page = { $quantity ->
    [one] एकूण 1 पान
   *[other] एकूण { $count } पाने
}

journal.cli.importer.count.warning = { $quantity ->
    [one] 1 चेतावणी
   *[other] { $count } चेतावण्या
}

journal.cli.importer.count.workout = { $quantity ->
    [one] 1 वर्कआउट
   *[other] { $count } वर्कआउट
}

journal.cli.importer.desktop.exe.no.parent = सध्याच्या एक्झिक्युटेबल फाइलची वरची डिरेक्टरी नाही

journal.cli.importer.desktop.missing.sibling = शेजारची एक्झिक्युटेबल फाइल नाही: { $path }

journal.cli.importer.embedded.body.refusal = Apple चे आरोग्य ॲप एक्सपोर्ट आणि Oura डेटा कॉम्प्युटरवरील जर्नल आणते, त्यामुळे काहीही आणले गेले नाही.

journal.cli.importer.error.apple.inspect = Apple चे आरोग्य ॲप एक्सपोर्ट तपासता आले नाही; वैध एक्सपोर्टसह पुन्हा प्रयत्न करा

journal.cli.importer.error.facet.not.unmuted = "{ $facet }" हा तुमच्या म्यूट नसलेल्या पैलूंपैकी एक नाही, त्यामुळे काहीही इंपोर्ट केले नाही. तुमचे म्यूट नसलेले पैलू: { $enabled }

journal.cli.importer.error.facet.scope = --facet फक्त ऑडिओ फाइल, साधी मजकूर फाइल किंवा शरीर इंपोर्टसाठी लागू होते, त्यामुळे काहीही इंपोर्ट केले नाही; हे त्याशिवाय इंपोर्ट करा

journal.cli.importer.error.facets.unreadable = तुमचे पैलू वाचता आले नाहीत, त्यामुळे काहीही इंपोर्ट केले नाही: { $error }

journal.cli.importer.error.no.facet.conflict = आर्ग्युमेंट --no-facet: आर्ग्युमेंट --facet सोबत वापरण्यास परवानगी नाही

journal.cli.importer.error.no.facet.scope = --no-facet फक्त शरीर इंपोर्टसाठी लागू होते, त्यामुळे काहीही इंपोर्ट केले नाही; हे त्याशिवाय इंपोर्ट करा

journal.cli.importer.error.preview.failed = इंपोर्टचा प्रीव्ह्यू पाहता आला नाही: { $error }

journal.cli.importer.error.stopped = इंपोर्ट थांबला

journal.cli.importer.error.timestamp.format = टाइमस्टँप YYYYMMDD_HHMMSS स्वरूपात असला पाहिजे

journal.cli.importer.error.timestamp.format.offset = टाइमस्टँप YYYYMMDD_HHMMSS स्वरूपात, किंवा ऑफसेटसह तारीख आणि वेळ (उदाहरणार्थ 2025-11-02T01:30:00-07:00) असा असला पाहिजे

journal.cli.importer.error.unknown.source = अज्ञात इंपोर्टर स्रोत: { $source }

journal.cli.importer.error.zone.changed.preview = प्रीव्ह्यूनंतर टाइम झोन बदलला; इंपोर्ट करण्यापूर्वी पुन्हा प्रीव्ह्यू पहा

journal.cli.importer.facebook.added = जोडलेले आयटम: { $value }

journal.cli.importer.facebook.album = Facebook वर जोडलेले फोटो

journal.cli.importer.facebook.albumpicturesadded = फक्त तुमच्या अल्बममध्ये असलेले फोटो समाविष्ट केले, प्रत्येक फोटो Facebook वर जोडला गेला त्या दिवशी: { $value }

journal.cli.importer.facebook.albumpicturesleft = तुमच्या पोस्टवरही कोणते फोटो आहेत हे जर्नलला ठरवता न आल्यामुळे अल्बममधील वगळलेले फोटो: { $value }

journal.cli.importer.facebook.already = आधीच आणलेले: { $value }

journal.cli.importer.facebook.archived = आर्काइव्ह केलेली Facebook पोस्ट

journal.cli.importer.facebook.chatpicturesadded = तुमच्या चॅटसोबत समाविष्ट केलेले फोटो: { $value }

journal.cli.importer.facebook.chatpicturesheld = चॅटमधील फोटो किंवा त्यांचे मेसेज आधीच आणले गेल्यामुळे न जोडलेले फोटो: { $value }

journal.cli.importer.facebook.chatpicturesleft = कोणत्या चॅट किंवा मेसेजसोबत आहेत हे जर्नलला खात्रीने सांगता न आल्यामुळे चॅटमधील वगळलेले फोटो: { $value }

journal.cli.importer.facebook.chatpicturesover = कोणत्याही चॅटच्या पाच मिनिटांतून फक्त 20 येऊ शकत असल्यामुळे वगळलेले फोटो: { $value }

journal.cli.importer.facebook.chats = न आणलेली Messenger चॅट: { $value }

journal.cli.importer.facebook.comment = Facebook टिप्पणी

journal.cli.importer.facebook.dated = तुम्ही दिलेली तारीख: { $value }

journal.cli.importer.facebook.description = Facebook एक्सपोर्टमधून तुमच्या पोस्ट, टिप्पण्या, इव्हेंट आणि Messenger चॅट आणा

journal.cli.importer.facebook.edited = पहिल्यांदा आणल्यापासून संपादित केलेले, जसे होते तसे ठेवलेले: { $value }

journal.cli.importer.facebook.event = Facebook इव्हेंट

journal.cli.importer.facebook.friend = Facebook वर मैत्रीतील नवीन व्यक्ती

journal.cli.importer.facebook.going = तुम्ही जाणार असल्याचे सांगितले होते

journal.cli.importer.facebook.group = गट: { $value }

journal.cli.importer.facebook.groupcomment = Facebook गटातील टिप्पणी

journal.cli.importer.facebook.groupjoin = Facebook गटात सामील झालात

journal.cli.importer.facebook.grouppost = Facebook गटातील पोस्ट

journal.cli.importer.facebook.held = हे चॅट तुम्ही आधीच आणले आहे, की या एक्सपोर्टमधील दुसरे चॅट आहे? { $value }

journal.cli.importer.facebook.heldchoose = उत्तर दिले नाही, वगळा

journal.cli.importer.facebook.heldlater = तुम्हाला विचारण्यासाठी आणखी चॅट आहेत, सध्या वगळली आहेत: { $value }. त्यांची उत्तरे देण्यासाठी हे एक्सपोर्ट पुन्हा इंपोर्ट करा.

journal.cli.importer.facebook.heldseparate = नाही, वेगळे चॅट आहे

journal.cli.importer.facebook.heldthat = होय, { $value } हेच ते चॅट आहे

journal.cli.importer.facebook.heldwaiting = तुम्ही उत्तर देईपर्यंत वगळलेली चॅट: { $value }

journal.cli.importer.facebook.hosted = तुम्ही हा इव्हेंट आयोजित केला होता

journal.cli.importer.facebook.html = हे एक्सपोर्ट HTML स्वरूपात आहे. तुमची माहिती पुन्हा एक्सपोर्ट करा आणि स्वरूप म्हणून JSON निवडा.

journal.cli.importer.facebook.inalbum = अल्बम: { $value }

journal.cli.importer.facebook.media = न आणलेले फोटो, व्हिडिओ आणि ऑडिओ फाइल: { $value }

journal.cli.importer.facebook.mediaonly = या ZIP मध्ये फक्त फोटो आणि व्हिडिओ आहेत. इंपोर्ट व्ह्यूवर आधी तुमच्या पोस्ट किंवा चॅट असलेली ZIP निवडा, नंतर इंपोर्ट सुरू करण्यापूर्वी ही ZIP त्यात जोडा.

journal.cli.importer.facebook.messages = जोडायचे मेसेज: { $value }

journal.cli.importer.facebook.messagesadded = जोडलेले मेसेज: { $value }

journal.cli.importer.facebook.messagesalready = आधीच आणलेले मेसेज: { $value }

journal.cli.importer.facebook.messagesedited = पहिल्यांदा आणल्यापासून संपादित केलेले मेसेज, जसे होते तसे ठेवलेले: { $value }

journal.cli.importer.facebook.messagesundated = वापरण्यायोग्य तारीख नसल्यामुळे वगळलेले मेसेज: { $value }

journal.cli.importer.facebook.newchats = मेसेज जोडण्यासाठी असलेली Messenger चॅट: { $value }

journal.cli.importer.facebook.nothing = या एक्सपोर्टमधून आणण्यासाठी कोणत्याही पोस्ट, टिप्पण्या, इव्हेंट किंवा चॅट नाहीत.

journal.cli.importer.facebook.notyours = ज्या चॅटमध्ये तुम्ही कधीही काही लिहिले नाही ती, वगळली: { $value }

journal.cli.importer.facebook.otherpage = दुसऱ्या पेजवरील किंवा प्रोफाइलवरील Facebook पोस्ट

journal.cli.importer.facebook.otherpeople = इतर लोकांनी तुमच्या टाइमलाइनवर लिहिलेल्या पोस्ट, वगळल्या: { $value }

journal.cli.importer.facebook.partial = वाचता न आलेल्या फाइलशिवाय पुढे सुरू ठेवा

journal.cli.importer.facebook.picturechoice = तुमच्या पोस्टवरील आणि अल्बममधील फोटो

journal.cli.importer.facebook.picturechoicechats = या एक्सपोर्टमधील फोटो

journal.cli.importer.facebook.pictures = न आणलेले फोटो आणि व्हिडिओ: { $value }

journal.cli.importer.facebook.picturesadded = तुमच्या पोस्टसोबत समाविष्ट केलेले फोटो: { $value }

journal.cli.importer.facebook.pictureselsewhere = न सापडलेले पण या एक्सपोर्टच्या दुसऱ्या ZIP मध्ये असू शकणारे फोटो: { $value }

journal.cli.importer.facebook.picturesheld = पोस्ट आधीच आणल्या गेल्यामुळे न जोडलेले फोटो: { $value }

journal.cli.importer.facebook.picturesinchats = तुमच्या पोस्ट, अल्बम आणि तुम्ही आणत असलेल्या चॅटमधील लहान कॉपी आणा

journal.cli.importer.facebook.picturesmissing = न सापडल्यामुळे वगळलेले फोटो: { $value }

journal.cli.importer.facebook.picturesnone = वगळा

journal.cli.importer.facebook.picturesnoroom = तुमचे जर्नल चालणाऱ्या कॉम्प्युटरवर या फोटोंसाठी पुरेशी मोकळी जागा नाही. थोडी जागा मोकळी करा, किंवा फोटो वगळा.

journal.cli.importer.facebook.picturesonposts = तुमच्या पोस्ट आणि अल्बममधील लहान कॉपी आणा

journal.cli.importer.facebook.picturesover = कोणत्याही पोस्टच्या पाच मिनिटांतून फक्त 20 येऊ शकत असल्यामुळे वगळलेले फोटो: { $value }

journal.cli.importer.facebook.picturesposts = लहान कॉपी आणा

journal.cli.importer.facebook.picturesunusable = खूप मोठे, ॲनिमेटेड किंवा वाचता न येणारे असल्यामुळे वगळलेले फोटो: { $value }

journal.cli.importer.facebook.place = ठिकाण: { $value }

journal.cli.importer.facebook.post = Facebook पोस्ट

journal.cli.importer.facebook.reach = किती मागच्या काळापर्यंतची Messenger चॅट आणायची

journal.cli.importer.facebook.reachall = सर्व काही

journal.cli.importer.facebook.reachchoose = किती मागच्या काळापर्यंत ते निवडा

journal.cli.importer.facebook.reachfive = मागील 5 वर्षे

journal.cli.importer.facebook.reachnone = चॅट आणू नका

journal.cli.importer.facebook.reachone = मागील वर्ष

journal.cli.importer.facebook.reachthree = मागील 3 वर्षे

journal.cli.importer.facebook.reaction = Facebook प्रतिक्रिया

journal.cli.importer.facebook.reel = Facebook रील

journal.cli.importer.facebook.several = या ZIP मध्ये एकापेक्षा जास्त Facebook एक्सपोर्ट आहेत. प्रत्येक एक्सपोर्ट वेगळी ZIP म्हणून इंपोर्ट करा.

journal.cli.importer.facebook.small = प्रतिक्रिया, नवीन मैत्रीतील व्यक्ती आणि तुम्ही सामील झालेले गट समाविष्ट करा

journal.cli.importer.facebook.smallfound = प्रतिक्रिया, नवीन मैत्रीतील व्यक्ती आणि सामील झालेले गट, वगळले: { $value }

journal.cli.importer.facebook.span = या एक्सपोर्टमधील तारखा: { $value }

journal.cli.importer.facebook.story = Facebook स्टोरी

journal.cli.importer.facebook.trash = तुमच्या Facebook ट्रॅशमधील पोस्ट, वगळल्या: { $value }

journal.cli.importer.facebook.twoyou = त्यातील दोन लोकांचे नाव तुमचेच असल्यामुळे वगळलेले चॅट: { $value }

journal.cli.importer.facebook.undated = वापरण्यायोग्य तारीख नसल्यामुळे वगळलेले आयटम: { $value }

journal.cli.importer.facebook.unnamed = नाव नसलेले चॅट

journal.cli.importer.facebook.unreadable = या फाइल वाचता आल्या नाहीत: { $value }

journal.cli.importer.facebook.unrecognized = जर्नल अजून वाचू शकत नसल्यामुळे वगळलेले आयटम: { $value }

journal.cli.importer.facebook.unsent = मागे घेतलेले मेसेज, वगळले: { $value }

journal.cli.importer.facebook.upcoming = अजून न झालेले इव्हेंट, वगळले: { $value }. ते जोडण्यासाठी नंतरचे एक्सपोर्ट इंपोर्ट करा.

journal.cli.importer.facebook.who = या चॅटमध्ये कोणते नाव तुमचे आहे?

journal.cli.importer.facebook.whochoose = तुमचे नाव निवडा

journal.cli.importer.facebook.whosure = { $value } (प्रत्येक चॅटमध्ये)

journal.cli.importer.facebook.with = टॅग केलेले: { $value }

journal.cli.importer.facebook.wordless = फोटो आणि स्टिकर यांसारखे शब्द नसलेले मेसेज, वगळले: { $value }

journal.cli.importer.facebook.yourname = या चॅटमधील तुमचे नाव: { $value }

journal.cli.importer.force.day.notice = सूचना: या फाइलची तारीख { $fresh } आहे, आणि मागील इंपोर्टने { $stored } वापरले होते. हा --force इंपोर्ट { $planned } वापरेल. आधीचे भाग हलवले जात नाहीत.

journal.cli.importer.force.pdf.day.notice = सूचना: या फाइलच्या नावातील तारीख { $fresh } आहे, आणि मागील इंपोर्टने { $stored } वापरले होते. PDF मधील स्वतःच्या तारखा वेगळा दिवस निवडू शकतात. तारीख ठरवण्यासाठी --timestamp निवडा. आधीचे भाग हलवले जात नाहीत.

journal.cli.importer.generic.text.complete = सामान्य मजकूर इंपोर्ट पूर्ण झाला: segments={ $segments }

journal.cli.importer.generic.text.untimed.line1 = या फाइलमध्ये बोलण्याच्या वेळा सापडल्या नाहीत, त्यामुळे ती प्रत्येक ओळ जशी लिहिली होती तशीच ठेवून, इंपोर्टच्या सुरुवातीच्या वेळी एकच भाग म्हणून आली.

journal.cli.importer.generic.text.untimed.line2 = जर तुमच्या ट्रान्सक्रिप्टमध्ये वेळा अशा पद्धतीने दिलेल्या असतील ज्या जर्नल अजून वाचत नाही, तर आम्हाला त्या जोडायला सांगा: { $url }

journal.cli.importer.help.opt.archive.members = { $indent }ऑडिओ संग्रह फेरीतील सदस्यांची सूची दाखवा (--offset आणि --limit सोबत वापरा)

journal.cli.importer.help.opt.archive.status = { $indent }ऑडिओ संग्रह फेरीची संक्षिप्त स्थिती दाखवा

journal.cli.importer.help.opt.audio.archive.line1 = { $indent }--audio-archive PATH  Ogg Opus रेकॉर्डिंगचे फोल्डर किंवा JSON मॅनिफेस्ट इंपोर्ट करा

journal.cli.importer.help.opt.audio.archive.line2 = { $indent }फोल्डर: Limitless फाइलची नावे आणि --source-zone आवश्यक आहेत.

journal.cli.importer.help.opt.audio.archive.line3 = { $indent }मॅनिफेस्ट: { $example }

journal.cli.importer.help.opt.audio.archive.line4 = { $indent }किंवा सदस्याच्या वेळेसाठी local_civil आणि source_zone वापरा.

journal.cli.importer.help.opt.audio.archive.line5 = { $indent }पाथ संपूर्ण किंवा मॅनिफेस्टच्या सापेक्ष असतात.

journal.cli.importer.help.opt.audio.archive.line6 = { $indent }फाइलच्या नावांपेक्षा मॅनिफेस्टमध्ये स्पष्टपणे दिलेल्या वेळांना प्राधान्य दिले जाते.

journal.cli.importer.help.opt.audio.archive.line7 = { $indent }एकच स्ट्रीम असलेले मोनो/स्टिरिओ Ogg Opus सपोर्ट केले जाते; इतर कंटेनर वगळले जातात.

journal.cli.importer.help.opt.audio.archive.line8 = { $indent }सेव्ह करण्यापूर्वी आकार दाखवते; --dry-run काहीही सेव्ह करत नाही.

journal.cli.importer.help.opt.auto = { $indent }--auto                आढळलेला टाइमस्टँप वापरा

journal.cli.importer.help.opt.backends = { $indent }--backends            सिंक करता येणारी इंपोर्टर बॅकएंड दाखवा

journal.cli.importer.help.opt.confirm.body = { $indent }--confirm-body-save   ही फेरी संवेदनशील शरीर इंपोर्टर आउटपुट सेव्ह करू शकते याची पुष्टी करा

journal.cli.importer.help.opt.debug = { $indent }-d, --debug            डीबग लॉगिंग चालू करा

journal.cli.importer.help.opt.deterministic.line1 = { $indent }--deterministic-only  फाइलमधून कोणतीही तारीख वाचता येत नसल्यास, अयशस्वी होण्याऐवजी

journal.cli.importer.help.opt.deterministic.line2 = { $indent }ती फाइल वगळा (एक्झिट 0)

journal.cli.importer.help.opt.dry.run = { $indent }--dry-run             जर्नलमध्ये काहीही न लिहिता काय इंपोर्ट होईल ते दाखवा

journal.cli.importer.help.opt.facet.line1 = { $indent }--facet FACET         ही ऑडिओ किंवा मजकूर फाइल, किंवा हा शरीर इंपोर्ट, FACET मध्ये ठेवा,

journal.cli.importer.help.opt.facet.line2 = { $indent }जर्नलला निवडू देण्याऐवजी तुमच्या म्यूट नसलेल्या पैलूंपैकी एकामध्ये

journal.cli.importer.help.opt.facet.line3 = { $indent }(शरीर इंपोर्टसाठी: तुमचा लक्षात ठेवलेला पैलू, किंवा एकही नाही)

journal.cli.importer.help.opt.force = { $indent }--force               पुन्हा इंपोर्ट करा. रेकॉर्डिंगचे आधीचे भाग राहतात, त्यामुळे ते दोनदा ठेवले जाते; शरीर स्रोत वेगळा इंपोर्ट तयार करतात

journal.cli.importer.help.opt.help = { $indent }-h, --help            हा मदतीचा मेसेज दाखवून बाहेर पडा

journal.cli.importer.help.opt.json.line1 = { $indent }--json                निकाल JSON म्हणून द्या; संग्रह सेव्ह करताना प्रगतीचे ऑब्जेक्ट

journal.cli.importer.help.opt.json.line2 = { $indent }आणि अंतिम निकाल दिले जातात, प्रत्येक ओळीवर एक JSON ऑब्जेक्ट.

journal.cli.importer.help.opt.limit = { $indent }--limit LIMIT         दाखवायच्या सदस्यांची कमाल संख्या (डीफॉल्ट 100, जास्तीत जास्त 1000)

journal.cli.importer.help.opt.list.importers = { $indent }--list-importers      उपलब्ध फाइल इंपोर्टर दाखवा

journal.cli.importer.help.opt.no.facet.line1 = { $indent }--no-facet            लक्षात ठेवलेला डीफॉल्ट काहीही असला तरी हा शरीर इंपोर्ट

journal.cli.importer.help.opt.no.facet.line2 = { $indent }कोणत्याही पैलूमध्ये ठेवू नका

journal.cli.importer.help.opt.offset = { $indent }--offset OFFSET       सदस्यांच्या सूचीसाठी सुरुवातीचा ऑफसेट

journal.cli.importer.help.opt.resume = { $indent }--resume IMPORT_ID    ऑडिओ संग्रहाच्या निश्चित केलेल्या प्लॅनमधील न सेव्ह केलेले भाग पूर्ण करा

journal.cli.importer.help.opt.save = { $indent }--save                --sync सोबत: नवीन फाइल डाउनलोड आणि इंपोर्ट करा (डीफॉल्ट सराव चाचणी आहे)

journal.cli.importer.help.opt.source = { $indent }--source SOURCE       वर्गीकृत स्वरूपांसाठी आवश्यक (ics, चॅट एक्सपोर्ट, इमेज, PDF)

journal.cli.importer.help.opt.source.zone = { $indent }--source-zone IANA    फोल्डर ऑडिओ संग्रह किंवा स्थानिक वेळेसाठी टाइम झोन (उदा. America/New_York)

journal.cli.importer.help.opt.timestamp = { $indent }सामान्य .txt/.md साठी हे वापरा, किंवा आढळलेला टाइमस्टँप वापरण्यासाठी --auto वापरा (--timestamp YYYYMMDD_HHMMSS, किंवा ऑफसेटसह तारीख आणि वेळ, उदा. 2025-11-02T01:30:00-07:00)

journal.cli.importer.help.opt.verbose = { $indent }-v, --verbose         सविस्तर आउटपुट चालू करा

journal.cli.importer.help.options.header = पर्याय:

journal.cli.importer.help.positional.header = स्थितीनुसार आर्ग्युमेंट:

journal.cli.importer.help.positional.media = { $indent }media                 ऑडिओ किंवा मजकूर फाइलचा पाथ

journal.cli.importer.help.summary = मीडिया फाइल जर्नलमध्ये इंपोर्ट करा

journal.cli.importer.help.usage = वापर: solstone journal importer [-h] [--timestamp TIMESTAMP] [--facet FACET] [--no-facet]

journal.cli.importer.instagram.archived = आर्काइव्ह केलेली Instagram पोस्ट

journal.cli.importer.instagram.chats = वगळलेली Instagram चॅट: { $value }

journal.cli.importer.instagram.comment = Instagram टिप्पणी

journal.cli.importer.instagram.left = या एक्सपोर्टमध्ये न उघडलेल्या इतर फाइल: { $value }

journal.cli.importer.instagram.mediaonly = तुमची Instagram ॲक्टिव्हिटी JSON स्वरूपात असलेली ZIP निवडा.

journal.cli.importer.instagram.newchats = मेसेज जोडण्यासाठी असलेली Instagram चॅट: { $value }

journal.cli.importer.instagram.nothing = कोणत्याही Instagram पोस्ट, स्टोरी, रील, टिप्पण्या किंवा चॅट सापडल्या नाहीत. तुमची Instagram ॲक्टिव्हिटी JSON स्वरूपात असलेली ZIP निवडा.

journal.cli.importer.instagram.omitted = प्रतिक्रिया किंवा स्टिकर यांसारखे मेसेजमधील वगळलेले भाग: { $value }

journal.cli.importer.instagram.picturechoice = तुमच्या पोस्ट आणि स्टोरीवरील फोटो

journal.cli.importer.instagram.picturesinchats = तुमच्या पोस्ट, स्टोरी आणि तुम्ही आणत असलेल्या चॅटमधील लहान कॉपी आणा

journal.cli.importer.instagram.picturesonposts = तुमच्या पोस्ट आणि स्टोरीमधील लहान कॉपी आणा

journal.cli.importer.instagram.post = Instagram पोस्ट

journal.cli.importer.instagram.reach = किती मागच्या काळापर्यंतची Instagram चॅट आणायची

journal.cli.importer.instagram.reaction = Instagram लाइक

journal.cli.importer.instagram.reel = Instagram रील

journal.cli.importer.instagram.several = या ZIP मध्ये एकापेक्षा जास्त Instagram एक्सपोर्ट आहेत. एका वेळी एकच एक्सपोर्ट निवडा.

journal.cli.importer.instagram.small = लाइक समाविष्ट करा

journal.cli.importer.instagram.smallfound = वगळलेले लाइक: { $value }

journal.cli.importer.instagram.story = Instagram स्टोरी

journal.cli.importer.instagram.videos = पोस्ट, स्टोरी आणि रीलमधून वगळलेले व्हिडिओ आणि ऑडिओ: { $value }

journal.cli.importer.keep.added = जोडलेल्या नोट्स आणि नोंदी: { $value }

journal.cli.importer.keep.additional = या नोट्समध्ये आढळलेला इतर तपशील: { $value }

journal.cli.importer.keep.already = तुमच्या जर्नलमध्ये आधीच असलेल्या नोट्स: { $value }

journal.cli.importer.keep.archived = आर्काइव्ह केलेल्या नोट्स समाविष्ट करा

journal.cli.importer.keep.calendar = कॅलेंडर आणण्यासाठी कॅलेंडर इंपोर्ट निवडा.

journal.cli.importer.keep.description = Google Takeout ZIP मधून Google Keep नोट्स आणा

journal.cli.importer.keep.keep.attachments = जोडण्यांची कॉपी ठेवा

journal.cli.importer.keep.labels = या एक्सपोर्टमधील लेबले: { $value }

journal.cli.importer.keep.match = जर्नलने { $value } कसे जोडावे?

journal.cli.importer.keep.media.failed = { $value } वाचता आले नाही. तुमचे अपलोड अजून उपलब्ध आहे.

journal.cli.importer.keep.missing = या फाइल आणता आल्या नाहीत: { $value }

journal.cli.importer.keep.no = नाही

journal.cli.importer.keep.other = या इंपोर्टमधून वगळलेली इतर फोल्डर: { $value }

journal.cli.importer.keep.partial = उपलब्ध नोट्स आणि जोडण्यांसह पुढे सुरू ठेवा

journal.cli.importer.keep.pending = आधीचा इंपोर्ट अजून पूर्ण होत आहे. तो पूर्ण झाल्यावर पुन्हा प्रयत्न करा.

journal.cli.importer.keep.product = Google Keep समाविष्ट करा

journal.cli.importer.keep.retained = ठेवलेल्या मूळ जोडण्या: { $value }

journal.cli.importer.keep.retention = ही निवड या इंपोर्टमध्ये समाविष्ट केलेल्या नोट्समधील जोडण्यांना लागू होते. जर्नल ZIP मधील इतर फाइल वगळते.

journal.cli.importer.keep.revision.of = { $value } मध्ये संपादन म्हणून जोडा

journal.cli.importer.keep.separate = वेगळी नोट म्हणून जोडा

journal.cli.importer.keep.stale = तुमचा इंपोर्ट बदलला आहे. सुरू करण्यापूर्वी तो पुन्हा तपासा.

journal.cli.importer.keep.trash = ट्रॅशमधील नोट्स समाविष्ट करा

journal.cli.importer.keep.untitled = शीर्षक नसलेली नोट

journal.cli.importer.keep.yes = होय

journal.cli.importer.linkedin.added = जोडलेले आयटम: { $value }

journal.cli.importer.linkedin.already = आधीच आणलेले: { $value }

journal.cli.importer.linkedin.article = LinkedIn लेख

journal.cli.importer.linkedin.articleundated = हे कधी प्रसिद्ध झाले हे एक्सपोर्टमध्ये दिलेले नाही

journal.cli.importer.linkedin.badrows = वाचता न आल्यामुळे वगळलेले आयटम: { $value }

journal.cli.importer.linkedin.basic = या एक्सपोर्टमध्ये पोस्ट, टिप्पण्या किंवा प्रतिक्रिया नाहीत. तुम्ही मोठा डेटा आर्काइव्ह मागितला असल्यास LinkedIn त्या दुसऱ्या ईमेलमध्ये जास्तीत जास्त दोन दिवसांनंतर पाठवते. ती ZIP सुद्धा इंपोर्ट करा आणि फक्त नवीनच जोडले जाईल.

journal.cli.importer.linkedin.career = तुमचे LinkedIn प्रोफाइल

journal.cli.importer.linkedin.careernote = तुमच्या प्रोफाइलवर { $value } रोजी काय होते ते, त्या दिवशी घडलेली गोष्ट नाही

journal.cli.importer.linkedin.chats = न आणलेली LinkedIn चॅट: { $value }

journal.cli.importer.linkedin.comment = LinkedIn टिप्पणी

journal.cli.importer.linkedin.companyfollow = LinkedIn कंपनी फॉलो

journal.cli.importer.linkedin.connectedwith = { $value } सोबत LinkedIn वर कनेक्ट झाले

journal.cli.importer.linkedin.connections = नवीन LinkedIn कनेक्शन: { $value }

journal.cli.importer.linkedin.course = पूर्ण केलेला LinkedIn Learning कोर्स

journal.cli.importer.linkedin.description = LinkedIn एक्सपोर्टमधून तुमच्या पोस्ट, टिप्पण्या, कनेक्शन, इव्हेंट आणि मेसेज आणा

journal.cli.importer.linkedin.drafts = लेखांचे मसुदे, वगळले: { $value }

journal.cli.importer.linkedin.edited = पहिल्यांदा आणल्यापासून संपादित केलेले, जसे होते तसे ठेवलेले: { $value }

journal.cli.importer.linkedin.endorsementgiven = तुम्ही दिलेली LinkedIn कौशल्याची शिफारस

journal.cli.importer.linkedin.endorsementreceived = तुम्हाला मिळालेली LinkedIn कौशल्याची शिफारस

journal.cli.importer.linkedin.event = LinkedIn इव्हेंट

journal.cli.importer.linkedin.eventnote = तुमच्या LinkedIn इव्हेंटमध्ये सूचीत आहे. तुम्ही गेला होता की नाही हे एक्सपोर्टमध्ये दिलेले नाही.

journal.cli.importer.linkedin.facts = लोकांच्या पेजवर तुम्ही कधी कनेक्ट झालात ते आणि एक्सपोर्टमध्ये असल्यास LinkedIn ने दिलेली नोकरी दाखवा

journal.cli.importer.linkedin.jobapplication = LinkedIn नोकरीचा अर्ज

journal.cli.importer.linkedin.jobs = तुम्ही अर्ज केलेल्या किंवा सेव्ह केलेल्या नोकऱ्या समाविष्ट करा

journal.cli.importer.linkedin.jobsfound = तुम्ही अर्ज केलेल्या किंवा सेव्ह केलेल्या नोकऱ्या, वगळल्या: { $value }

journal.cli.importer.linkedin.left = या एक्सपोर्टमधील इतर फाइल, न उघडलेल्या: { $value }

journal.cli.importer.linkedin.listedthen = { $day } पर्यंतच्या स्थितीनुसार LinkedIn ने { $value } दाखवले होते

journal.cli.importer.linkedin.matched = कनेक्शनसारखेच पूर्ण नाव असलेले तुमच्या जर्नलमधील लोक: { $value }. तुमच्या जर्नलमधील लोक जसे बदलतात, तसे हे बदलते.

journal.cli.importer.linkedin.media = यासोबत असलेला फोटो किंवा व्हिडिओ आणला गेला नाही

journal.cli.importer.linkedin.memberfollow = LinkedIn फॉलो

journal.cli.importer.linkedin.messagedrafts = मेसेजचे मसुदे, वगळले: { $value }

journal.cli.importer.linkedin.messagesadded = जोडलेले मेसेज: { $value }

journal.cli.importer.linkedin.namelessnotes = कोणत्या चॅटमधील आहेत हे एक्सपोर्टमध्ये नसल्यामुळे वगळलेल्या आमंत्रण नोट्स: { $value }

journal.cli.importer.linkedin.newchats = मेसेज जोडण्यासाठी असलेली LinkedIn चॅट: { $value }

journal.cli.importer.linkedin.nothing = हे LinkedIn चे मोठे डेटा आर्काइव्ह असल्याचे दिसत नाही. ते मागवा आणि त्याची ZIP इंपोर्ट करा.

journal.cli.importer.linkedin.partial = वाचता न आलेल्या फाइलशिवाय पुढे सुरू ठेवा

journal.cli.importer.linkedin.post = LinkedIn पोस्ट

journal.cli.importer.linkedin.reach = किती मागच्या काळापर्यंतचे LinkedIn मेसेज आणायचे

journal.cli.importer.linkedin.reaction = LinkedIn प्रतिक्रिया

journal.cli.importer.linkedin.reactioncelebrate = प्रतिक्रिया: अभिनंदन

journal.cli.importer.linkedin.reactioncurious = प्रतिक्रिया: उत्सुक

journal.cli.importer.linkedin.reactionfunny = प्रतिक्रिया: मजेदार

journal.cli.importer.linkedin.reactioninsightful = प्रतिक्रिया: अभ्यासपूर्ण

journal.cli.importer.linkedin.reactionlike = प्रतिक्रिया: लाइक

journal.cli.importer.linkedin.reactionlove = प्रतिक्रिया: प्रेम

journal.cli.importer.linkedin.reactionsupport = प्रतिक्रिया: समर्थन

journal.cli.importer.linkedin.receivedfrom = { $value } यांनी तुमच्याबद्दल लिहिलेले:

journal.cli.importer.linkedin.recommendationgiven = तुम्ही लिहिलेली LinkedIn शिफारस

journal.cli.importer.linkedin.recommendationreceived = तुमच्याबद्दलची LinkedIn शिफारस

journal.cli.importer.linkedin.repost = LinkedIn रीपोस्ट

journal.cli.importer.linkedin.savedjob = LinkedIn सेव्ह केलेली नोकरी

journal.cli.importer.linkedin.sectioncertification = प्रमाणपत्रे

journal.cli.importer.linkedin.sectioneducation = शिक्षण

journal.cli.importer.linkedin.sectionheadline = मुख्य ओळ

journal.cli.importer.linkedin.sectionposition = पदे

journal.cli.importer.linkedin.sectionproject = प्रकल्प

journal.cli.importer.linkedin.sectionpublication = प्रकाशने

journal.cli.importer.linkedin.sectionskill = कौशल्ये

journal.cli.importer.linkedin.sectionsummary = सारांश

journal.cli.importer.linkedin.several = या ZIP मध्ये एकापेक्षा जास्त LinkedIn एक्सपोर्ट आहेत. प्रत्येक एक्सपोर्ट वेगळी ZIP म्हणून इंपोर्ट करा.

journal.cli.importer.linkedin.small = प्रतिक्रिया, पोल मते, फॉलो, कौशल्यांच्या शिफारसी आणि पूर्ण केलेले कोर्स समाविष्ट करा

journal.cli.importer.linkedin.smallfound = प्रतिक्रिया, पोल मते, फॉलो, कौशल्यांच्या शिफारसी आणि पूर्ण केलेले कोर्स, वगळले: { $value }

journal.cli.importer.linkedin.span = या एक्सपोर्टमधील तारखा: { $value }

journal.cli.importer.linkedin.twoyou = त्यातील दोन प्रोफाइल तुमची असू शकतात म्हणून वगळलेले चॅट: { $value }

journal.cli.importer.linkedin.undated = वापरण्यायोग्य तारीख नसल्यामुळे वगळलेले आयटम: { $value }

journal.cli.importer.linkedin.unfollowed = नंतर अनफॉलो केले

journal.cli.importer.linkedin.unnamed = एक्सपोर्टमध्ये नावे नसल्यामुळे वगळलेली कनेक्शन: { $value }

journal.cli.importer.linkedin.unplaced = वेळांवर विश्वास ठेवता येत नसल्यामुळे वगळलेल्या पोस्ट, टिप्पण्या, प्रतिक्रिया, मते आणि रीपोस्ट: { $value }

journal.cli.importer.linkedin.unplacedmessages = कोणत्या चॅटमधील आहेत हे एक्सपोर्टमध्ये नसल्यामुळे वगळलेले मेसेज: { $value }

journal.cli.importer.linkedin.unreadable = या फाइल वाचता आल्या नाहीत: { $value }

journal.cli.importer.linkedin.upcoming = अजून न झालेले इव्हेंट, वगळले: { $value }. ते जोडण्यासाठी नंतरचे एक्सपोर्ट इंपोर्ट करा.

journal.cli.importer.linkedin.vote = LinkedIn पोल मत

journal.cli.importer.list.desc.apple.health = जर्नलमध्ये न लिहिता Apple चे आरोग्य ॲप export.xml डेटाचा प्रीव्ह्यू पहा

journal.cli.importer.list.desc.apple.journal = Apple चे डायरी ॲप एक्सपोर्टमधील नोंदी

journal.cli.importer.list.desc.chatgpt = ChatGPT एक्सपोर्टमधून संभाषणे इंपोर्ट करा

journal.cli.importer.list.desc.claude = Claude चॅट एक्सपोर्टमधून संभाषणे इंपोर्ट करा

journal.cli.importer.list.desc.day.one = { $slot1 } { $slot2 } एक्सपोर्टमधील नोंदी आणि जोडण्या

journal.cli.importer.list.desc.daylio = { $slot1 } { $slot2 } एक्सपोर्टमधील मूड, ॲक्टिव्हिटी आणि नोट्स

journal.cli.importer.list.desc.document = वर्करने मजकूर आणि रास्टर काढून दस्तऐवज इंपोर्ट करा

journal.cli.importer.list.desc.evernote = Evernote एक्सपोर्टमधील नोट्स

journal.cli.importer.list.desc.gemini = Google Takeout Gemini किंवा Bard एक्सपोर्टमधून संभाषणे इंपोर्ट करा

journal.cli.importer.list.desc.ics = ICS कॅलेंडर फाइल किंवा Google Calendar एक्सपोर्ट ZIP मधून इव्हेंट इंपोर्ट करा

journal.cli.importer.list.desc.image = एकच इमेज इंपोर्ट करा आणि इमेज ओळखणे वापरून तिचे वर्णन करा

journal.cli.importer.list.desc.journal.archive = एक्सपोर्ट केलेले जर्नल आर्काइव्ह सध्याच्या जर्नलमध्ये एकत्र करा

journal.cli.importer.list.desc.oura = Oura API v2 JSON दस्तऐवजांचा प्रीव्ह्यू पहा (कृत्रिम चाचणी नमुने; सेव्ह मार्ग नंतरच्या टप्प्यात आहे)

journal.cli.importer.list.desc.strava = Strava डाउनलोडमधील वर्कआउट (फक्त त्याची activities.csv वाचली जाते)

journal.cli.importer.list.header = फाइल इंपोर्टर:

journal.cli.importer.mem.absent = तुमच्या नोट्समध्ये लिंक असलेल्या पण ZIP मध्ये नसलेल्या फाइल: { $value }

journal.cli.importer.mem.added = जोडलेल्या नोट्स: { $value }

journal.cli.importer.mem.already = तुमच्या जर्नलमध्ये आधीच असलेल्या नोट्स: { $value }

journal.cli.importer.mem.collections = संग्रह: { $value }

journal.cli.importer.mem.description = Mem एक्सपोर्टमधून तुमच्या नोट्स आणि फोटो आणा

journal.cli.importer.mem.files = वगळलेल्या इतर फाइल: { $value }

journal.cli.importer.mem.incomplete = Mem ला या एक्सपोर्टमध्ये सर्वकाही समाविष्ट करता आले नाही. ZIP मध्ये export-report.md असल्यास त्यात काय बाकी आहे ते दिलेले असते.

journal.cli.importer.mem.linked = लिंक केलेल्या { $value } फाइलमधून:

journal.cli.importer.mem.nothing = कॉम्प्युटरवर एक्सपोर्ट करताना Mem जी ZIP बनवते तशी ही दिसत नाही. Mem मध्ये नवीन एक्सपोर्ट सुरू करा, "My Computer" निवडा आणि ती ZIP जशी आहे तशी आणा.

journal.cli.importer.mem.recordings = वगळलेली ऑडिओ आणि व्हिडिओ रेकॉर्डिंग: { $value }

journal.cli.importer.mem.span = या नोट्सच्या तारखा: { $value }

journal.cli.importer.mem.texts = कोणत्याही नोटमध्ये लिंक नसलेल्या मजकूर फाइल, वगळल्या: { $value }

journal.cli.importer.mem.undated = वापरण्यायोग्य तारीख नसल्यामुळे वगळलेल्या नोट्स: { $value }

journal.cli.importer.mem.unread = वाचता न आल्यामुळे वगळलेल्या नोट्स: { $value }

journal.cli.importer.mem.untitled = शीर्षक नसलेली नोट

journal.cli.importer.notes.folder.retired = नोट्सचे फोल्डर इंपोर्ट करण्याची सुविधा बंद केली आहे; Obsidian vault ज्या कॉम्प्युटरवर आहे तिथे solstone ॲपमध्ये चालू केल्यावर ते तुमच्या जर्नलमध्ये येते

journal.cli.importer.oura.app.needed = हे जर्नल तुम्ही Oura कडे नोंदणी केलेल्या ॲपशी अजून कनेक्ट नाही. ॲपची नोंदणी करा, नंतर टर्मिनलमध्ये `solstone journal importer --connect oura` चालवा आणि त्याचा क्लायंट ID आणि क्लायंट सीक्रेट पेस्ट करा. पद्धत: { $how }

journal.cli.importer.oura.app.prompt.client.id = क्लायंट ID:

journal.cli.importer.oura.app.prompt.client.secret = क्लायंट सीक्रेट:

journal.cli.importer.oura.app.prompt.intro = हे जर्नल तुम्ही Oura कडे नोंदणी केलेल्या ॲपशी अजून कनेक्ट नाही. कनेक्ट करण्यासाठी:

journal.cli.importer.oura.app.prompt.note = हे या जर्नलच्या सेटिंग्जमध्ये ठेवले जातात आणि फक्त Oura शी कनेक्ट करण्यासाठीच वापरले जातात. Oura होय म्हणेपर्यंत काहीही सेव्ह केले जात नाही. पद्धत: { $how }

journal.cli.importer.oura.app.prompt.step1 = { $indent }1. https://developer.ouraring.com येथे साइन इन करून ॲप तयार करा

journal.cli.importer.oura.app.prompt.step2 = { $indent }2. रीडिरेक्ट URI http://localhost:8765/callback जोडा

journal.cli.importer.oura.app.prompt.step3 = { $indent }3. ॲपचा क्लायंट ID आणि क्लायंट सीक्रेट खाली पेस्ट करा

journal.cli.importer.oura.connect.failed.browser = इथे ब्राउझर उघडता आला नाही. हे रिमोट सेशनवरून नाही तर जर्नलच्या कॉम्प्युटरवरच चालवा.

journal.cli.importer.oura.connect.failed.callback = Oura चे साइन-इन पोर्ट 8765 वर या कॉम्प्युटरवर परत येते आणि दुसरे काहीतरी तो वापरत आहे. ते बंद करून पुन्हा चालवा.

journal.cli.importer.oura.connect.failed.declined = Oura कनेक्ट झाले नाही, त्यामुळे काहीही सेव्ह केले नाही.

journal.cli.importer.oura.connect.failed.exchange = Oura ने कनेक्शन स्वीकारले नाही, त्यामुळे काहीही सेव्ह केले नाही. Oura वरील तुमच्या ॲपच्या पेजवरील क्लायंट सीक्रेट तपासा आणि पुन्हा चालवा.

journal.cli.importer.oura.connect.failed.timeout = Oura चे साइन-इन पाच मिनिटांत पूर्ण झाले नाही, त्यामुळे काहीही सेव्ह केले नाही. पुन्हा प्रयत्न करण्यासाठी ते पुन्हा चालवा.

journal.cli.importer.plaud.begin.invalid.redirect = अवैध Plaud कॉलबॅक रीडिरेक्ट URI

journal.cli.importer.plaud.begin.loopback.bind = लोकल कॉलबॅक लिसनर बाइंड करता आला नाही

journal.cli.importer.plaud.begin.random.failed = साइन-इन आयडेंटिफायर तयार करता आला नाही

journal.cli.importer.plaud.connect.detail.busy = दुसरे साइन-इन किंवा सिंक आधीच सुरू आहे

journal.cli.importer.plaud.connect.detail.callback.invalid = साइन-इन पत्ता अवैध होता

journal.cli.importer.plaud.connect.detail.cancelled = साइन-इन रद्द झाले

journal.cli.importer.plaud.connect.detail.denied = साइन-इनला मंजुरी मिळाली नाही

journal.cli.importer.plaud.connect.detail.exchange.failed = साइन इन करणे पूर्ण करता आले नाही

journal.cli.importer.plaud.connect.detail.expired = साइन-इन प्रयत्नाची वेळ संपली

journal.cli.importer.plaud.connect.detail.storage = या जर्नलमध्ये साइन-इन सेव्ह करता आले नाही

journal.cli.importer.plaud.connect.done = { $provider } कनेक्ट झाले आहे आणि तुमचे साइन-इन या जर्नलमध्ये सेव्ह केले आहे.

journal.cli.importer.plaud.connect.done.account = { $provider } हे { $account } म्हणून कनेक्ट झाले आहे आणि तुमचे साइन-इन या जर्नलमध्ये सेव्ह केले आहे.

journal.cli.importer.plaud.connect.failed = { $provider } कनेक्ट करता आले नाही: { $detail }

journal.cli.importer.plaud.connect.next = आता रेकॉर्डिंग आणण्यासाठी { $command } चालवा, किंवा सेटिंग्जमध्ये दर तासाचा सिंक चालू करा.

journal.cli.importer.plaud.connect.open = { $provider } सह साइन इन करण्यासाठी ही लिंक उघडा:

journal.cli.importer.plaud.connect.retry.url = हा { $provider } चा साइन-इन पत्ता नव्हता. तुमच्या ब्राउझरच्या ॲड्रेस बारमधील पूर्ण पत्ता पेस्ट करा, किंवा ब्राउझरमध्ये पूर्ण करा.

journal.cli.importer.plaud.connect.waiting = { $provider } कडून साइन-इन पूर्ण होण्याची प्रतीक्षा करत आहे. तुमचा ब्राउझर दुसऱ्या डिव्हाइसवर असल्यास, ॲड्रेस बारमधील शेवटचा पत्ता पेस्ट करा आणि Enter दाबा:

journal.cli.importer.plaud.failure.audio.not.ready = ऑडिओ डाउनलोड लिंक अजून तयार नाही; पुढच्या सिंकमध्ये पुन्हा प्रयत्न केला जाईल

journal.cli.importer.plaud.failure.catalogue = कॅटलॉग अयशस्वी

journal.cli.importer.plaud.failure.download = डाउनलोड अयशस्वी

journal.cli.importer.plaud.failure.manifest = इंपोर्ट जुळणी अयशस्वी

journal.cli.importer.plaud.failure.pipeline = इंपोर्ट अयशस्वी

journal.cli.importer.plaud.failure.temporary.url = डाउनलोड URL मिळवता आली नाही

journal.cli.importer.plaud.failure.token.refused = साइन-इनची मुदत संपली किंवा ॲक्सेस काढून घेतला आहे; सेटिंग्जमध्ये पुन्हा साइन इन करा

journal.cli.importer.plaud.preview.complete = Plaud सिंक प्रीव्ह्यू पूर्ण झाला: files={ $files }

journal.cli.importer.plaud.sync.busy = तुमचे जर्नल आधीच { $provider } तपासत आहे. ते पूर्ण झाल्यावर पुन्हा प्रयत्न करा.

journal.cli.importer.plaud.sync.missing.credential = Plaud क्रेडेंशियल सेट अप केलेले नाही

journal.cli.importer.plaud.sync.operation = Plaud { $detail }

journal.cli.importer.plaud.sync.state.failed = Plaud सिंक स्थिती अयशस्वी: { $message }

journal.cli.importer.preview.chatgpt = ChatGPT एक्सपोर्टमधून { $messages }

journal.cli.importer.preview.claude = Claude चॅट एक्सपोर्टमधून { $messages }

journal.cli.importer.preview.document.counts = { $documents }, { $pages }

journal.cli.importer.preview.document.none = कोणतेही दस्तऐवज सापडले नाहीत

journal.cli.importer.preview.document.unreadable = { $documents }, { $pages }; वाचता न आलेले: { $unreadable } ({ $failures })

journal.cli.importer.preview.gemini = Gemini एक्सपोर्टमधून { $messages }

journal.cli.importer.preview.ics.counts = { $events }, { $attendees }

journal.cli.importer.preview.ics.no.events = ICS डेटामध्ये कोणतेही इव्हेंट सापडले नाहीत

journal.cli.importer.preview.ics.none = ICS डेटा सापडला नाही

journal.cli.importer.preview.image.one = 1 इमेज ({ $format }, { $width }×{ $height })

journal.cli.importer.registry.archive.error.and.record.failed = { $source } इंपोर्ट अयशस्वी: { $error }; प्रयत्नाची नोंद करता आली नाही: { $record_error }

journal.cli.importer.registry.archive.missing.facts = { $source } इंपोर्ट अयशस्वी: { $attempt } साठी प्रयत्नाची माहिती नाही

journal.cli.importer.registry.archive.missing.provenance = { $source } इंपोर्ट अयशस्वी: प्रयत्न { $attempt } साठी मूळ स्रोत नाही

journal.cli.importer.registry.archive.record.attempt.failed = { $source } इंपोर्ट अयशस्वी: प्रयत्नाची नोंद करता आली नाही: { $error }

journal.cli.importer.registry.archive.record.completed.failed = { $source } इंपोर्ट अयशस्वी: पूर्ण झालेल्या प्रयत्नाची नोंद करता आली नाही: { $error }

journal.cli.importer.registry.archive.record.merge.failed = { $source } इंपोर्ट अयशस्वी: एकत्र केल्याच्या निकालांची नोंद करता आली नाही: { $error }

journal.cli.importer.registry.attempt.superseded = { $source } इंपोर्ट अयशस्वी: प्रयत्न { $import_id }:{ $generation } ची जागा दुसऱ्याने घेतली आहे

journal.cli.importer.registry.evernote.attachments.failed = Evernote इंपोर्ट अयशस्वी. { $error }

journal.cli.importer.registry.found.nothing = { $source } इंपोर्ट अयशस्वी: इंपोर्ट करण्यासारखे काहीही सापडले नाही

journal.cli.importer.registry.gemini.folder.unreadable = Gemini इंपोर्ट अयशस्वी. सेव्ह केलेले एक्सपोर्ट फोल्डर वाचता आले नाही.

journal.cli.importer.registry.originals.choice.unreadable = मूळ फाइल ठेवण्याची निवड वाचता आली नाही. पुन्हा प्रयत्न करण्यासाठी इंपोर्ट पुन्हा उघडा.

journal.cli.importer.registry.originals.cleanup.failed = तुमच्या जर्नलमध्ये सेव्ह केले. जादा कॉपी काढून टाकता आली नाही.

journal.cli.importer.registry.originals.keep.failed = मूळ फाइलची कॉपी ठेवता आली नाही. पुन्हा प्रयत्न करा.

journal.cli.importer.registry.preview.failed = इंपोर्टचा प्रीव्ह्यू अयशस्वी: { $error }

journal.cli.importer.registry.strava.discard.failed = तयार ठेवलेले Strava डाउनलोड काढून टाकता आले नाही: { $error }

journal.cli.importer.registry.strava.filing.failed = { $source } इंपोर्ट अयशस्वी: वर्कआउटचे वर्गीकरण करता आले नाही: { $error }

journal.cli.importer.registry.strava.release.failed = चुकीच्या वेळी ठेवलेले वर्कआउट मोकळे करता आले नाहीत

journal.cli.importer.registry.summary.image = 1 इमेज इंपोर्ट केली

journal.cli.importer.registry.summary.pdf = इंपोर्ट केलेले: { $documents }

journal.cli.importer.registry.unconfirmed = { $source } इंपोर्ट तुमच्या जर्नलमध्ये सेव्ह केला, पण नोंदी शोधण्यासाठी तयार असल्याची पुष्टी करता आली नाही; तो पुन्हा चालवा

journal.cli.importer.size.listed.moves = { $quantity ->
    [one] ॲक्टिव्हिटी व्ह्यूवर आधीच सूचीत असलेला 1 वर्कआउट { $from } मधून या इंपोर्टच्या पैलूमध्ये हलवला जाईल
   *[other] ॲक्टिव्हिटी व्ह्यूवर आधीच सूचीत असलेले { $count } वर्कआउट { $from } मधून या इंपोर्टच्या पैलूमध्ये हलवले जातील
}

journal.cli.importer.size.recordings.across = { $recordings } ({ $days })

journal.cli.importer.size.skipped = वगळलेले: { $count }

journal.cli.importer.skipped.already = इंपोर्ट वगळला: ही फाइल आधीच इंपोर्ट केली होती; पुन्हा इंपोर्ट करण्यासाठी --force वापरा

journal.cli.importer.skipped.confirm.date = इंपोर्ट वगळला: फाइलच्या तारखेची पुष्टी करणे आवश्यक आहे; --timestamp किंवा --auto सह पुन्हा चालवा

journal.cli.importer.skipped.no.date = इंपोर्ट वगळला: फाइलमधून कोणतीही तारीख वाचता आली नाही; --timestamp YYYYMMDD_HHMMSS ने एक तारीख द्या

journal.cli.importer.source.archive.already.present = { $source } इंपोर्टने काहीही एकत्र केले नाही: आर्काइव्हमधील मजकूर आधीच उपलब्ध आहे

journal.cli.importer.source.archive.complete = { $source } इंपोर्ट पूर्ण झाला: segments_copied={ $segments_copied } imports_copied={ $imports_copied } entities_created={ $entities_created } entities_merged={ $entities_merged } facets_created={ $facets_created } facets_merged={ $facets_merged }

journal.cli.importer.source.archive.incomplete = { $source } इंपोर्ट अपूर्ण: { $detail }

journal.cli.importer.source.complete = { $source } इंपोर्ट पूर्ण झाला: entries_written={ $entries } files_created={ $files } errors={ $errors } summary={ $summary }

journal.cli.importer.source.failed = { $source } इंपोर्ट अयशस्वी: { $detail }

journal.cli.importer.source.preview = { $source } प्रीव्ह्यू: date_range={ $start }..{ $end } items={ $items } entities={ $entities } summary={ $summary }

journal.cli.importer.summary.archive = जर्नल एक्सपोर्ट: { $days }, { $entities }, { $facets } ({ $warnings })

journal.cli.importer.summary.conversations = इंपोर्ट केलेले: { $messages } ({ $conversations }, { $days })

journal.cli.importer.summary.document = इंपोर्ट केलेले: { $documents } ({ $days }, { $segments })

journal.cli.importer.summary.ics.base = इंपोर्ट केलेले: { $events } ({ $days })

journal.cli.importer.summary.ics.over.limit = ; एका इंपोर्टमध्ये दाखवल्या जाणाऱ्या { $limit } तारखांच्या पलीकडे असल्यामुळे घडण्याच्या दिवशी सूचीत नसलेले: { $count }

journal.cli.importer.summary.ics.reason.invalid = वाचता न येणारे: { $count }

journal.cli.importer.summary.ics.reason.no.change = बदलाची वेळ नसलेले: { $count }

journal.cli.importer.summary.ics.reason.unknown.zone = अज्ञात टाइम झोनमधील: { $count }

journal.cli.importer.summary.ics.skipped = ; घडण्याच्या दिवशी सूचीत नसलेले: { $skipped } ({ $reasons })

journal.cli.importer.summary.ics.truncated.series = { $quantity ->
    [one] ; 1 पुन्हा होणारी मालिका फक्त तिच्या शेवटच्या { $limit } तारखांसाठी सूचीत आहे
   *[other] ; { $count } पुन्हा होणाऱ्या मालिका फक्त त्यांच्या शेवटच्या { $limit } तारखांसाठी सूचीत आहेत
}

journal.cli.importer.summary.ics.unexpandable.series = { $quantity ->
    [one] ; 1 पुन्हा होणारी मालिका फक्त तिच्या पहिल्या तारखेसाठी सूचीत आहे
   *[other] ; { $count } पुन्हा होणाऱ्या मालिका फक्त त्यांच्या पहिल्या तारखेसाठी सूचीत आहेत
}

journal.cli.importer.summary.image.none = कोणतीही वाचता येण्याजोगी इमेज सापडली नाही

journal.cli.importer.sync.available = उपलब्ध बॅकएंड: { $backends }

journal.cli.importer.sync.complete = { $backend } सिंक पूर्ण झाले: saved={ $saved } errors={ $errors }

journal.cli.importer.sync.unknown.backend = अज्ञात सिंक बॅकएंड: { $backend }

journal.cli.importer.telegram.actions = कोणीतरी गटात सामील झाल्यासारख्या Telegram सूचना, वगळल्या: { $value }

journal.cli.importer.telegram.edits = एकाच मेसेजमध्ये वेगळे शब्द असल्यास तुमचे जर्नल दोन्ही आवृत्त्या ठेवते.

journal.cli.importer.telegram.extra = तुमच्या जर्नलला न ओळखता आलेला इतर तपशील: { $value }

journal.cli.importer.telegram.format = Telegram Desktop मध्ये तुमची चॅट JSON स्वरूपात एक्सपोर्ट करा. result.json निवडा, किंवा फोटो समाविष्ट करण्यासाठी एक्सपोर्ट फोल्डर ZIP करून ती ZIP निवडा.

journal.cli.importer.telegram.limits = Telegram गुप्त चॅट वगळते. काही गट आणि चॅनेलमध्ये फक्त तुमचे मेसेज दिसू शकतात.

journal.cli.importer.telegram.local = टाइम झोन नसलेले मेसेज, तुमच्या जर्नलचा टाइम झोन वापरून तारीख लावलेले: { $value }

journal.cli.importer.telegram.loose = फोटो समाविष्ट करण्यासाठी result.json असलेले फोल्डर ZIP करा आणि ती ZIP निवडा.

journal.cli.importer.telegram.media = वगळलेले व्हिडिओ, व्हॉइस मेसेज, स्टिकर आणि इतर फाइल: { $value }

journal.cli.importer.telegram.missingowner = या फाइलमध्ये तुम्ही स्वतः म्हणून निवडू शकाल असा कोणताही पाठवणारा नाही. तुमची चॅट खात्याच्या माहितीसह एक्सपोर्ट करून पहा.

journal.cli.importer.telegram.omitted = तुमच्या निवडीने वगळलेले फोटो: { $value }

journal.cli.importer.telegram.oneside = फाइलमध्ये फक्त तुमचेच मेसेज दिसणारे गट आणि चॅनेल: { $value }

journal.cli.importer.telegram.other = वगळलेले इतर विभाग आणि फाइल: { $value }

journal.cli.importer.telegram.outside = तुम्ही आणत असलेल्या तारखांच्या बाहेरील मेसेज: { $value }

journal.cli.importer.telegram.pictures = या चॅटमधील फोटोंच्या लहान कॉपी आणा

journal.cli.importer.telegram.reach = किती मागच्या काळापर्यंतची Telegram चॅट आणायची

journal.cli.importer.telegram.reactions = ज्यांच्या प्रतिक्रिया मजकुरात दिसणार नाहीत असे मेसेज: { $value }

journal.cli.importer.telegram.unread = तुमच्या जर्नलला वाचता न आलेली चॅट किंवा मेसेज: { $value }

journal.cli.importer.telegram.unwritten = या फाइलमध्ये किंवा आधीच्या इंपोर्टमध्ये तुमचा एकही मेसेज नसल्यामुळे वगळलेली चॅट: { $value }

journal.cli.importer.text.failed = मजकूर इंपोर्ट अयशस्वी: { $error }

journal.cli.importer.text.unconfirmed = मजकूर इंपोर्ट तुमच्या जर्नलमध्ये सेव्ह केला, पण नोंदी शोधण्यासाठी तयार असल्याची पुष्टी करता आली नाही; तो पुन्हा चालवा

journal.cli.importer.tiktok.activity = जोडायच्या टिप्पण्या आणि लिंक: { $value }

journal.cli.importer.tiktok.chats = वगळलेली TikTok चॅट: { $value }

journal.cli.importer.tiktok.comment = तुमची टिप्पणी

journal.cli.importer.tiktok.favorites = तुमच्या आवडत्यांच्या लिंक आणा: { $value }

journal.cli.importer.tiktok.fields = तुमच्या जर्नलने वगळलेली फील्ड: { $value }

journal.cli.importer.tiktok.files = फोटो आणि व्हिडिओसह वगळलेल्या इतर फाइल: { $value }

journal.cli.importer.tiktok.json = TikTok मधील JSON फाइल किंवा ती असलेली ZIP निवडा. तुमच्याकडे मजकूर फाइल असल्यास TikTok कडून तुमचा डेटा पुन्हा मागा आणि JSON निवडा.

journal.cli.importer.tiktok.liked = तुम्हाला आवडलेला व्हिडिओ

journal.cli.importer.tiktok.likes = तुम्हाला आवडलेल्या व्हिडिओंच्या लिंक आणा: { $value }

journal.cli.importer.tiktok.newchats = मेसेज जोडण्यासाठी असलेली TikTok चॅट: { $value }

journal.cli.importer.tiktok.outside = आजच्या नंतरच्या नोंदी, वगळल्या: { $value }

journal.cli.importer.tiktok.post = तुम्ही पोस्ट केलेला व्हिडिओ

journal.cli.importer.tiktok.reach = किती मागच्या काळापर्यंतची TikTok चॅट आणायची

journal.cli.importer.tiktok.saved = आवडते

journal.cli.importer.tiktok.sections = तुमच्या जर्नलने वगळलेले विभाग: { $value }

journal.cli.importer.tiktok.several = या ZIP मध्ये एकापेक्षा जास्त TikTok एक्सपोर्ट आहेत. एका वेळी एक JSON फाइल निवडा.

journal.cli.importer.tiktok.unreadable = तुमच्या जर्नलला वाचता न आलेल्या नोंदी: { $value }

journal.cli.importer.tiktok.watch = तुमचा पाहण्याचा इतिहास आणा: { $value }

journal.cli.importer.tiktok.watched = तुम्ही पाहिलेला व्हिडिओ

journal.cli.importer.tiktok.zone = काही वेळांना टाइम झोन नाही. तुमचे जर्नल त्या वेळा UTC मानते, त्यामुळे काही नोंदी वेगळ्या दिवशी पडू शकतात.

journal.cli.importer.timestamp.confirm = आढळलेला टाइमस्टँप { $timestamp }; --timestamp { $timestamp } किंवा --auto सह पुन्हा चालवा

journal.cli.importer.whatsapp.dates = या चॅटमध्ये तारखा कशा लिहिल्या आहेत?

journal.cli.importer.whatsapp.held = तुम्ही हे चॅट यापूर्वी तुमच्या जर्नलमध्ये आणले आहे का? { $value }

journal.cli.importer.whatsapp.invalid = WhatsApp मधून मजकूर फाइल म्हणून एक्सपोर्ट केलेले एक चॅट किंवा एक चॅट असलेली ZIP निवडा.

journal.cli.importer.whatsapp.legacy = तुम्ही मजकूर म्हणून आणलेले हेच ते चॅट आहे का? असल्यास, जुळणारे मेसेज मूळ पाठवण्याच्या वेळेशिवाय तिथेच राहतील.

journal.cli.importer.whatsapp.mixed = काही तारखांमध्ये दिवस आधी आहे आणि काहींमध्ये महिना. सर्व तारखांसाठी एकच क्रम निवडा. त्या क्रमात न बसणाऱ्या तारखांचे मेसेज वगळले जातील.

journal.cli.importer.whatsapp.notices = वगळलेल्या चॅट सूचना: { $value }

journal.cli.importer.whatsapp.omitted = एक्सपोर्टमधून मीडिया गहाळ असलेले मेसेज: { $value }

journal.cli.importer.whatsapp.partial = फक्त या फाइलमधील मेसेज येऊ शकतात. आधीचे मेसेज गहाळ असू शकतात.

journal.cli.importer.whatsapp.photos = या चॅटसोबत समाविष्ट केलेले फोटो: { $value }

journal.cli.importer.whatsapp.skipped = तुम्ही निवडलेल्या तारखांच्या बाहेरचे किंवा आजच्या नंतरचे मेसेज: { $value }

journal.cli.importer.whatsapp.untimed = मूळ पाठवण्याच्या वेळेशिवाय तुमच्या जर्नलमध्ये आधीच असलेले मेसेज: { $value }

journal.cli.importer.whatsapp.who = या चॅटमध्ये कोणते नाव तुमचे आहे?

journal.cli.importer.whatsapp.zone = या फाइलला टाइम झोन नाही. तुमचे जर्नल { $value } वापरेल.

journal.cli.setup.after.logout.keeps.running = तुम्ही लॉग आउट केल्यानंतरही तुमचे जर्नल सुरू राहते आणि हा कॉम्प्युटर सुरू झाल्यावर तेही सुरू होते. त्यासाठी सेटअपमध्ये तुमच्या खात्यासाठी lingering चालू केले आहे, त्यामुळे solstone ॲपसह तुमच्या इतर बॅकग्राउंड सर्व्हिसही सुरू राहतात. lingering बंद करण्यासाठी: { $command }

journal.cli.setup.after.logout.stops = तुम्ही या कॉम्प्युटरवरून लॉग आउट केल्यावर तुमचे जर्नल थांबते आणि रीस्टार्टनंतर तुम्ही लॉग इन करेपर्यंत बंद राहते. ते सुरू ठेवण्यासाठी: { $command }

journal.cli.setup.clean.changed.during.service = सर्व्हिस काढून टाकताना इंस्टॉलेशन बदलले

journal.cli.setup.clean.child.exited = सर्व्हिस अनइंस्टॉल एक्झिट कोड { $code } सह थांबले

journal.cli.setup.clean.child.exited.detail = सर्व्हिस अनइंस्टॉल एक्झिट कोड { $code } सह थांबले: { $detail }

journal.cli.setup.clean.child.timed.out = सर्व्हिस अनइंस्टॉल एक्झिट कोड { $code } सह थांबले (टाइमआउट)

journal.cli.setup.clean.child.timed.out.detail = सर्व्हिस अनइंस्टॉल एक्झिट कोड { $code } सह थांबले (टाइमआउट): { $detail }

journal.cli.setup.clean.config.invalid.toml = कॉन्फिगरेशन वैध TOML नाही

journal.cli.setup.clean.config.io = कॉन्फिगरेशन वाचता आले नाही: { $error }

journal.cli.setup.clean.config.missing.journal = कॉन्फिगरेशनमध्ये journal की नाही

journal.cli.setup.clean.config.not.absolute = कॉन्फिगरेशनमधील journal पाथ संपूर्ण नाही

journal.cli.setup.clean.config.not.string = कॉन्फिगरेशनमधील journal मूल्य स्ट्रिंग नाही

journal.cli.setup.clean.confirm.detail.clear.if.present = असल्यास साफ करते

journal.cli.setup.clean.confirm.detail.service.check = सुरू असलेली सर्व्हिस तपासते आणि थांबवते

journal.cli.setup.clean.confirm.detail.service.linux = सर्व्हिस थांबवते आणि बंद करते

journal.cli.setup.clean.confirm.detail.service.macos = सर्व्हिस लोड असल्यास अनलोड करते आणि तिची plist फाइल काढून टाकते

journal.cli.setup.clean.confirm.detail.updates.off = आपोआप होणारे अपडेट बंद करते

journal.cli.setup.clean.confirm.detail.windows.task = टास्क थांबवते आणि हटवते

journal.cli.setup.clean.confirm.header.none = { $command } ला या इंस्टॉलेशनसाठी काढून टाकण्यासारखे कोणतेही आयटम सापडले नाहीत; खालील सर्वकाही आधीपासून अस्तित्वात नाही किंवा [{ $keep_marker }] म्हणून चिन्हांकित आहे.

journal.cli.setup.clean.confirm.header.remove = { $command } खाली [{ $remove_marker }] म्हणून चिन्हांकित केलेले आयटम काढून टाकण्याचे आणि [{ $keep_marker }] म्हणून चिन्हांकित केलेले ठेवण्याचे नियोजन करत आहे.

journal.cli.setup.clean.confirm.keep.header = काढून टाकले जाणार नाही:

journal.cli.setup.clean.confirm.keep.journal = { $indent }- तुमचे जर्नल: { $path }

journal.cli.setup.clean.confirm.keep.macos.app = { $indent }- /Applications/solstone.app

journal.cli.setup.clean.confirm.keep.macos.permissions = { $indent }- macos मायक्रोफोन किंवा स्क्रीन रेकॉर्डिंग परवानग्या

journal.cli.setup.clean.confirm.keep.macos.support = { $indent }- ~/Library/Application Support/solstone/, काढून टाकण्यासाठी वर दर्शवलेले वगळून

journal.cli.setup.clean.confirm.keep.python = { $indent }- उरलेले pip, uv किंवा pipx जर्नल इंस्टॉलेशन

journal.cli.setup.clean.confirm.label.agent.skill = एजंट skill

journal.cli.setup.clean.confirm.label.config = कॉन्फिगरेशन

journal.cli.setup.clean.confirm.label.launcher = कमांड लाँचर

journal.cli.setup.clean.confirm.label.launcher.older = जुना कमांड लाँचर

journal.cli.setup.clean.confirm.label.package.receipt = पॅकेज इंस्टॉलेशनची पोचपावती

journal.cli.setup.clean.confirm.label.rclone.cache = { $tool } कॅशे

journal.cli.setup.clean.confirm.label.service = बॅकग्राउंड सर्व्हिस

journal.cli.setup.clean.confirm.label.setup.backups = सेटअप लाँचर बॅकअप

journal.cli.setup.clean.confirm.label.setup.state = जर्नल सेटअप स्थिती

journal.cli.setup.clean.confirm.label.skills.lock = skill लॉक

journal.cli.setup.clean.confirm.label.skills.state = skill स्थिती

journal.cli.setup.clean.confirm.label.update.service = आपोआप अपडेट सर्व्हिस

journal.cli.setup.clean.confirm.label.update.timer = आपोआप अपडेट टाइमर

journal.cli.setup.clean.confirm.label.windows.app.icon = journal ॲप आयकन

journal.cli.setup.clean.confirm.label.windows.app.settings = journal ॲप सेटिंग्ज

journal.cli.setup.clean.confirm.label.windows.app.settings.temp = journal ॲप तात्पुरत्या सेटिंग्ज

journal.cli.setup.clean.confirm.label.windows.app.window = journal ॲप विंडो डेटा

journal.cli.setup.clean.confirm.label.windows.resume.entry = साइन-इनच्या वेळी पुन्हा सुरू करणारी नोंद

journal.cli.setup.clean.confirm.label.windows.resume.script = साइन-इनच्या वेळी पुन्हा सुरू करणारी स्क्रिप्ट

journal.cli.setup.clean.confirm.label.windows.task = शेड्यूल केलेली टास्क

journal.cli.setup.clean.confirm.label.windows.task.xml = बॅकग्राउंड टास्क व्याख्या

journal.cli.setup.clean.confirm.label.windows.update.receipt = अपडेट पोचपावती

journal.cli.setup.clean.confirm.marker.absent = नाही

journal.cli.setup.clean.confirm.marker.keep = ठेवा

journal.cli.setup.clean.confirm.marker.remove = काढा

journal.cli.setup.clean.confirm.note.none = तुमच्या जर्नलला काहीही होत नाही. कोणतीही पायरी अयशस्वी झाल्यास साफसफाई थांबते आणि पुढील पायऱ्या वगळल्या जातात; सर्व पायऱ्या यशस्वी झाल्यास हे इंस्टॉलेशन अनइंस्टॉल म्हणून चिन्हांकित केले जाते.

journal.cli.setup.clean.confirm.note.remove = तुमच्या जर्नलला काहीही होत नाही. कोणतीही पायरी अयशस्वी झाल्यास साफसफाई थांबते आणि पुढील पायऱ्या वगळल्या जातात.

journal.cli.setup.clean.confirm.reason.journal = तुमच्या जर्नलचा भाग

journal.cli.setup.clean.confirm.reason.launcher.other = या इंस्टॉलेशनचा लाँचर नाही

journal.cli.setup.clean.confirm.reason.launcher.step.skipped = कमांड लाँचरसोबत वगळले

journal.cli.setup.clean.confirm.reason.mismatch = इंस्टॉलेशन तपासणी जुळली नाही

journal.cli.setup.clean.confirm.reason.not.file = येथे फाइल अपेक्षित होती

journal.cli.setup.clean.confirm.reason.not.folder = साधे फोल्डर नाही

journal.cli.setup.clean.confirm.reason.other.install = दुसरे इंस्टॉलेशन अजूनही हे वापरते

journal.cli.setup.clean.confirm.reason.other.install.unknown = इतर इंस्टॉलेशन तपासता आली नाहीत

journal.cli.setup.clean.confirm.reason.service.step.skipped = बॅकग्राउंड सर्व्हिससोबत वगळले

journal.cli.setup.clean.confirm.reason.skill.modified = या इंस्टॉलेशनच्या skill पेक्षा वेगळे

journal.cli.setup.clean.confirm.reason.skill.other = या इंस्टॉलेशनची skill नाही

journal.cli.setup.clean.confirm.reason.unverified = हा आयटम पडताळता आला नाही; पायरी अयशस्वी होऊ शकते

journal.cli.setup.clean.confirm.reason.worktree = git worktree मध्ये वगळले

journal.cli.setup.clean.confirm.row = { $indent }{ $marker } { $label }: { $target }

journal.cli.setup.clean.confirm.row.detail = { $indent }{ $marker } { $label }: { $target } ({ $detail })

journal.cli.setup.clean.confirm.service.unavailable = { $indent }सर्व्हिसचे स्थान उपलब्ध नाही: { $error }

journal.cli.setup.clean.confirm.target.windows.task = windows बॅकग्राउंड टास्क

journal.cli.setup.clean.journal.line = जर्नल: { $path }

journal.cli.setup.clean.no.binding = पूर्णपणे अनइंस्टॉल करणे नाकारले: हस्तांतरित इंस्टॉलेशन ओळख नाही

journal.cli.setup.clean.no.owned.path = मालकीचा पाथ नाही

journal.cli.setup.clean.outcome.already.complete = पूर्णपणे अनइंस्टॉल करणे आधीच पूर्ण झाले आहे

journal.cli.setup.clean.outcome.cancelled = रद्द केले

journal.cli.setup.clean.outcome.complete = पूर्णपणे अनइंस्टॉल करणे पूर्ण झाले: काढले: { $removed }, आधीच नव्हते: { $already_absent }, जतन केले: { $preserved }, वगळले: { $skipped }, अयशस्वी: { $failed }

journal.cli.setup.clean.outcome.no.eligible = काढून टाकण्यासाठी कोणत्याही पात्र सेटअप फाइल नाहीत

journal.cli.setup.clean.outcome.not.tty = tty नाही; इंटरॲक्शनशिवाय पुढे जाण्यासाठी --yes सह पुन्हा चालवा (रद्द केले)

journal.cli.setup.clean.outcome.service.unavailable = सर्व्हिसचे स्थान उपलब्ध नाही: { $error }

journal.cli.setup.clean.outcome.stopped.failed = एक पायरी अयशस्वी झाल्यानंतर पूर्णपणे अनइंस्टॉल करणे थांबले

journal.cli.setup.clean.preflight.census.error = इंस्टॉलेशन ओळख मोजणी वाचता येत नाही: { $error }

journal.cli.setup.clean.preflight.census.unreadable = इंस्टॉलेशन ओळख मोजणी वाचता येत नाही

journal.cli.setup.clean.preflight.config.mismatch = कॉन्फिगरेशन जर्नल इंस्टॉलेशन ओळखीशी जुळत नाही

journal.cli.setup.clean.preflight.failed = पूर्णपणे अनइंस्टॉल करण्याची पूर्वतपासणी अयशस्वी: { $error }

journal.cli.setup.clean.preflight.overlap = ओळख स्टोरेज संरक्षित जर्नलशी ओव्हरलॅप होते

journal.cli.setup.clean.preflight.prepared = इंस्टॉलेशन ओळख फक्त तयार केलेली आहे

journal.cli.setup.clean.readmit.failed = सर्व्हिस काढून टाकल्यानंतर इंस्टॉलेशन पुन्हा स्वीकारता आले नाही: { $error }

journal.cli.setup.clean.reason.manifest.preserved = जर्नल मॅनिफेस्ट जतन केले आहे

journal.cli.setup.clean.reason.no.owned.path.known = कोणताही मालकीचा पाथ ज्ञात नाही

journal.cli.setup.clean.reason.no.owned.path.platform = या प्लॅटफॉर्मवर कोणताही मालकीचा पाथ नाही

journal.cli.setup.clean.reason.preserved.mark = जतन केले: { $mark }

journal.cli.setup.clean.reason.preserved.non.dir = डिरेक्टरी नसलेले लक्ष्य जतन केले

journal.cli.setup.clean.reason.preserved.symlink = सिम्बॉलिक लिंक जतन केली

journal.cli.setup.clean.reason.service.guard.mismatch = सर्व्हिस किंवा रॅपरची संरक्षक तपासणी या इंस्टॉलेशनशी जुळत नाही, काढून टाकत नाही

journal.cli.setup.clean.reason.skill.foreign = सिम्बॉलिक लिंकचे लक्ष्य बाहेरील आहे

journal.cli.setup.clean.reason.skill.preserved = तुमचा स्वतःचा skill मजकूर जतन केला आहे

journal.cli.setup.clean.reason.skipped.after.failure = आधीच्या अयशस्वी पायरीनंतर ही पायरी चालवली नाही

journal.cli.setup.clean.reason.wrapper.cross.repo = उपनाम { $target } कडे निर्देश करते, काढून टाकत नाही

journal.cli.setup.clean.reason.wrapper.dangling = उपनाम तुटलेले आहे (लक्ष्य { $target } नाही), काढून टाकत नाही

journal.cli.setup.clean.reason.wrapper.foreign = उपनाम ही व्यवस्थापित सिम्बॉलिक लिंक नाही, काढून टाकत नाही

journal.cli.setup.clean.reason.wrapper.guard.mismatch = रॅपरची संरक्षक तपासणी या इंस्टॉलेशनशी जुळत नाही, काढून टाकत नाही

journal.cli.setup.clean.reason.wrapper.unexpected = अनपेक्षित उपनाम स्थिती: { $state }

journal.cli.setup.clean.reason.wrapper.unknown = अज्ञात

journal.cli.setup.clean.reason.wrapper.worktree = git worktree मधून काम करण्यास नकार देत आहे

journal.cli.setup.clean.refusal.incompatible = --clean-uninstall हे { $flags } सोबत वापरता येत नाही

journal.cli.setup.clean.refusal.jsonl = या आवृत्तीमध्ये --clean-uninstall साठी JSONL आउटपुटला सपोर्ट नाही.

journal.cli.setup.clean.refused = पूर्णपणे अनइंस्टॉल करणे नाकारले: { $reason }

journal.cli.setup.clean.step.running = [पायरी { $step }/{ $total }] { $name } अनइंस्टॉल चालवत आहे...

journal.cli.setup.error.home.dir = सेटअपला तुमची होम डिरेक्टरी शोधून काढता आली नाही

journal.cli.setup.error.refused.before.mutation = solstone journal setup: बदल करण्यापूर्वी नाकारले: { $error }

journal.cli.setup.error.sign.in.windows.only = solstone journal setup: --initial-start-at-sign-in फक्त Windows वरच उपलब्ध आहे

journal.cli.setup.host.journal.binding.changed = जर्नलची जोडणी बदलली

journal.cli.setup.host.packaged.speech.unavailable = पॅकेज केलेल्या स्पीचचा पुरावा उपलब्ध नाही

journal.cli.setup.identity.adopted.no.marker = हस्तांतरित केलेल्या नोंदीवर हस्तांतरणाचा मार्कर नाही

journal.cli.setup.identity.changed.retry = जर्नल फोल्डर बदलताना इंस्टॉलेशन बदलले; पुन्हा प्रयत्न करा

journal.cli.setup.identity.executable.unavailable = सध्याची एक्झिक्युटेबल फाइल उपलब्ध नाही

journal.cli.setup.identity.finish.recovery.first = जर्नल फोल्डर बदलण्यापूर्वी सेटअप किंवा रिकव्हरी पूर्ण करा

journal.cli.setup.identity.finish.setup.first = जर्नलचे फोल्डर बदलण्यापूर्वी सेटअप पूर्ण करा

journal.cli.setup.identity.foreign.artifacts = रॅपर किंवा सर्व्हिसच्या आधीच्या फाइल दुसऱ्या इंस्टॉलेशनशी जोडलेल्या आहेत

journal.cli.setup.identity.generation.decimal = इंस्टॉलेशन क्रमांक प्रमाण दशांश स्वरूपात नाही

journal.cli.setup.identity.generation.nonzero = इंस्टॉलेशन क्रमांक शून्यापेक्षा मोठा असणे आवश्यक आहे

journal.cli.setup.identity.generation.overflow = इंस्टॉलेशन क्रमांक मर्यादेबाहेर गेला

journal.cli.setup.identity.generation.range = इंस्टॉलेशन क्रमांक श्रेणीबाहेर आहे

journal.cli.setup.identity.guard.duplicate = डुप्लिकेट ओळख संरक्षक तपासणी { $field }

journal.cli.setup.identity.guard.incomplete = तयार झालेल्या फाइलची संरक्षक तपासणी पूर्ण जुळणारी ओळख नाही

journal.cli.setup.identity.guard.invalid = अवैध ओळख संरक्षक तपासणी { $field }

journal.cli.setup.identity.guard.mismatch = तयार झालेल्या फाइलची संरक्षक तपासणी ओळखीशी जुळत नाही

journal.cli.setup.identity.guard.missing = ओळख संरक्षक तपासणीची फील्ड अपूर्ण आहेत

journal.cli.setup.identity.guard.root.mismatch = तयार झालेल्या फाइलची संरक्षक तपासणी स्वीकारलेल्या रूटशी जुळत नाही

journal.cli.setup.identity.guarded.no.record = आधीच्या रॅपर किंवा सर्व्हिस फाइल संरक्षित आहेत, पण ओळख स्टोरेजमध्ये जुळणारी इंस्टॉलेशन नोंद अस्तित्वात नाही

journal.cli.setup.identity.home.unset = HOME सेट केलेले नाही

journal.cli.setup.identity.io.create.home = सेटअप होम डिरेक्टरी तयार करणे: { $error }

journal.cli.setup.identity.legacy.manifest.invalid = जुन्या मॅनिफेस्टचा पुरावा चुकीच्या स्वरूपात आहे किंवा वाचता येत नाही

journal.cli.setup.identity.legacy.needs.manifest = जुन्या फाइलसाठी प्रदाता नसलेले वैध schema-v1 मॅनिफेस्ट लागते

journal.cli.setup.identity.namespace.mismatch = नेमस्पेस नोंद तिच्या रूट नेमस्पेसशी जुळत नाही

journal.cli.setup.identity.no.bootstrap.evidence = आधीच्या फाइलकडे वैध बूटस्ट्रॅप पुरावा नाही

journal.cli.setup.identity.not.found = इंस्टॉलेशन ओळख अस्तित्वात नाही

journal.cli.setup.identity.owner.root.changed = लॉक दरम्यान मालकाचे स्वीकारलेले रूट बदलले

journal.cli.setup.identity.path.outside = PATH हे V2 इंस्टॉलेशनच्या बाहेर जाते

journal.cli.setup.identity.prepared.uninstall = तयार ठेवलेली ओळख अनइंस्टॉल करता येत नाही

journal.cli.setup.identity.provider.app.dir = इंस्टॉलेशन प्रदाता मूळ फोल्डरमध्ये ॲप्लिकेशन डिरेक्टरी नाही

journal.cli.setup.identity.provider.parent = इंस्टॉलेशन प्रदाता मूळ फोल्डरला वरची डिरेक्टरी नाही

journal.cli.setup.identity.record.stage.malformed = तयार ठेवलेली नोंद चुकीच्या स्वरूपात आहे

journal.cli.setup.identity.record.stage.stale = तयार ठेवलेली जुनी नोंद तिच्या नावाशी जुळत नाही

journal.cli.setup.identity.root.unavailable = इंस्टॉलेशन रूट उपलब्ध नाही

journal.cli.setup.identity.tombstoned.no.marker = हटवल्याची खूण असलेल्या नोंदीवर हस्तांतरणाचा मार्कर नाही

journal.cli.setup.identity.uncertain.artifacts = तयार झालेल्या फाइलची जोडणी चुकीच्या स्वरूपात किंवा संदिग्ध आहे

journal.cli.setup.identity.windows.path.odd = Windows पाथच्या बाइटची संख्या विषम आहे

journal.cli.setup.identity.windows.platform.mismatch = मालकाचा प्लॅटफॉर्म या Windows बिल्डशी जुळत नाही

journal.cli.setup.identity.wrapper.journal.unsafe = प्रत्यक्ष जर्नल पाथ व्यवस्थापित रॅपरमध्ये सुरक्षितपणे दर्शवता येत नाही

journal.cli.setup.narrate.artifacts.header = तयार झालेल्या फाइल:

journal.cli.setup.narrate.artifacts.none = { $indent }एकही नाही

journal.cli.setup.narrate.close.finish.unix = सेटअप पूर्ण करा: solstone journal open /init

journal.cli.setup.narrate.close.finish.url = सेटअप पूर्ण करा: { $url }/init

journal.cli.setup.narrate.close.open.unix = तुमचे जर्नल उघडा: solstone journal open

journal.cli.setup.narrate.close.open.url = तुमचे जर्नल उघडा: { $url }

journal.cli.setup.narrate.close.skip.service.unix = तुमचे जर्नल सुरू झाल्यावर ते याने उघडा: solstone journal open

journal.cli.setup.narrate.close.skip.service.url = तुमचे जर्नल सुरू झाल्यावर ते { $url } वर उघडा

journal.cli.setup.narrate.complete.counts = एकूण पायऱ्या: { $total }; आधीच पूर्ण: { $skipped }; आता चालवल्या: { $ran }

journal.cli.setup.narrate.complete.installed = solstone इंस्टॉल झाले आहे.

journal.cli.setup.narrate.complete.set.up = solstone सेट अप झाले आहे.

journal.cli.setup.narrate.model.recovery.direct = मॉडेल इंस्टॉलेशन पूर्ण झाले नाही. { $journal } install-models --variant { $variant } चालवा, नंतर { $journal } setup चालवा.

journal.cli.setup.narrate.model.recovery.installer = मॉडेल इंस्टॉलेशन पूर्ण झाले नाही. { $journal } install-models --variant { $variant } चालवा.

journal.cli.setup.narrate.prior.clean.force = solstone journal setup शेवटचे { $completed_at } रोजी व्यवस्थित चालले होते; सर्व पायऱ्या पुन्हा चालवत आहे (--force).

journal.cli.setup.narrate.prior.clean.verify = solstone journal setup शेवटचे { $completed_at } रोजी व्यवस्थित चालले होते; सध्याची स्थिती पडताळत आहे.

journal.cli.setup.narrate.prior.force.hint = सर्व पायऱ्या अटींशिवाय पुन्हा चालवण्यासाठी --force वापरा.

journal.cli.setup.narrate.prior.incomplete.header = solstone journal setup च्या { $started_at } च्या मागील फेरीत या पायऱ्या अपूर्ण राहिल्या:

journal.cli.setup.narrate.prior.incomplete.hint = पुन्हा चालवल्याने स्थिती पडताळली जाईल आणि अपूर्ण पायऱ्या पुन्हा चालवल्या जातील.

journal.cli.setup.narrate.prior.incomplete.item = { $indent }- { $name } (अयशस्वी)

journal.cli.setup.narrate.sol.keeps.journal = या Mac वरील solstone आधीच हे जर्नल सांभाळते, त्यामुळे सेटअपने बॅकग्राउंड लाँचर इंस्टॉल केला नाही.{ $line_break }काही चुकीचे दिसल्यास solstone journal doctor चालवा.

journal.cli.setup.narrate.step.failed = solstone journal setup: { $name } अयशस्वी: { $message }

journal.cli.setup.narrate.step.running = [पायरी { $index }/{ $total }] { $name } चालवत आहे...

journal.cli.setup.narrate.step.running.command = [पायरी { $index }/{ $total }] { $name } चालवत आहे: { $command }

journal.cli.setup.narrate.step.skipped = [पायरी { $index }/{ $total }] { $name } वगळले: { $reason }

journal.cli.setup.narrate.step.warning = solstone journal setup: { $name } चेतावणी: { $message }

journal.cli.setup.parser.cwd = सध्याची डिरेक्टरी शोधून काढता आली नाही: { $error }

journal.cli.setup.parser.path.empty = { $journal_flag } रिकामे असू शकत नाही

journal.cli.setup.parser.path.encoding = { $journal_flag } शोधून काढता आले नाही: पाथ { $encoding } नाही

journal.cli.setup.parser.path.resolve = { $journal_flag } शोधून काढता आले नाही: { $error }

journal.cli.setup.parser.port = { $port_flag } हे { $range } मध्ये असले पाहिजे (मिळाले { $value })

journal.cli.setup.parser.sign.in.encoding = आर्ग्युमेंट { $sign_in_flag }: { $on_value } किंवा { $off_value } अपेक्षित आहे

journal.cli.setup.parser.sign.in.invalid = आर्ग्युमेंट { $sign_in_flag }: अवैध निवड: { $value } ({ $choices } मधून निवडा)

journal.cli.setup.parser.sign.in.repeated = आर्ग्युमेंट { $sign_in_flag }: पुन्हा देता येत नाही

journal.cli.setup.parser.timeout = आर्ग्युमेंट { $timeout_flag }: अवैध पूर्णांक मूल्य

journal.cli.setup.parser.unknown = अनोळखी आर्ग्युमेंट

journal.cli.setup.parser.variant = आर्ग्युमेंट { $variant_flag }: अवैध निवड: { $value } ({ $choices } मधून निवडा)

journal.cli.setup.path.added = पाथ: शेल PATH मध्ये ~/.local/bin जोडले

journal.cli.setup.path.added.restart = पाथ: शेल PATH मध्ये ~/.local/bin जोडले. ते लागू होण्यासाठी तुमचे शेल रीस्टार्ट करा किंवा 'exec $SHELL -l' चालवा

journal.cli.setup.path.already = पाथ: ~/.local/bin आधीच PATH मध्ये आहे

journal.cli.setup.path.manual = पाथ: ~/.local/bin आपोआप PATH मध्ये जोडता आले नाही. ही ओळ तुमच्या शेल rc मध्ये स्वतः जोडा: export PATH="$HOME/.local/bin:$PATH"

journal.cli.setup.path.windows = Windows पॅकेज solstone थेट उपलब्ध करून देतात; कोणताही POSIX PATH रॅपर इंस्टॉल केला नाही.

journal.cli.setup.plan.brain = हा कॉम्प्युटर लोकल मॉडेल चालवू शकत असल्यास लोकल प्रदाता पर्याय सेट केला जाईल आणि काही अडथळा नसल्यास तो बूटस्ट्रॅप केला जाईल

journal.cli.setup.plan.doctor = चालवले जाईल: { $binary } journal doctor --readiness

journal.cli.setup.plan.heading.dry.run = सेटअप सराव चाचणी:

journal.cli.setup.plan.heading.explain = सेटअप प्लॅन:

journal.cli.setup.plan.identity.admission = ओळख स्वीकारण्याची तपासणी: सेटअप बदल करण्यापूर्वी चालवली जाईल

journal.cli.setup.plan.install.models = चालवले जाईल: { $binary } journal install-models --variant { $variant }

journal.cli.setup.plan.journal = { $indent }जर्नल: { $path } ({ $source })

journal.cli.setup.plan.mode = { $indent }मोड: { $mode }

journal.cli.setup.plan.model.download.default = { $indent }मॉडेल डाउनलोड: सेटअपची कोणतीही वेळ मर्यादा नाही (डीफॉल्ट)

journal.cli.setup.plan.port = { $indent }पोर्ट: { $value } ({ $source })

journal.cli.setup.plan.service = जर्नल सर्व्हिस इंस्टॉल करून सुरू केली जाईल

journal.cli.setup.plan.skills.journal = चालवले जाईल: { $binary } skills install --project { $journal } --agent all

journal.cli.setup.plan.skills.user = चालवले जाईल: { $binary } skills install --agent all

journal.cli.setup.plan.source.checkout.false = { $indent }Git चेकआउट: नाही

journal.cli.setup.plan.source.checkout.true = { $indent }Git चेकआउट: होय

journal.cli.setup.plan.step.header = [पायरी { $index }/{ $total }] { $name }

journal.cli.setup.plan.step.timeout = { $indent }step_timeout_seconds: { $value } ({ $source })

journal.cli.setup.plan.variant = { $indent }पर्याय: { $value } ({ $source })

journal.cli.setup.plan.wrapper.unix = व्यवस्थापित solstone आणि journal रॅपर इन-प्रोसेस तयार केले जातील

journal.cli.setup.plan.wrapper.windows = POSIX रॅपर तयार करणे वगळले जाईल; Windows पॅकेज कमांड थेट उपलब्ध करून देते

journal.cli.setup.plan.write.config = लिहिले जाईल: { $path }

journal.cli.setup.prompt.existing.journal = { $path } मध्ये आधीच जर्नलचा डेटा आहे; पुढे सुरू ठेवायचे का? [y/N]:

journal.cli.setup.prompt.proceed = पुढे सुरू ठेवायचे का? [y/N]:

journal.cli.setup.retarget.config.unreadable = सेव्ह केलेल्या जर्नल सेटिंग्ज वाचता आल्या नाहीत: { $error }

journal.cli.setup.retarget.rollback.failed = सेटअप अयशस्वी झाला आणि आधीची सेव्ह केलेली जर्नल जोडणी रिस्टोअर करता आली नाही: { $error }

journal.cli.setup.service.restart.exited = सर्व्हिस रीस्टार्ट एक्झिट कोड { $code } सह थांबले

journal.cli.setup.warning.launcher.ownership = चेतावणी: solstone लाँचरची मालकी तपासता आली नाही: { $error }

journal.cli.setup.warning.manifest = चेतावणी: सेटअप मॅनिफेस्ट लिहिता आले नाही: { $error }

journal.cli.setup.warning.package.receipt = solstone journal setup: चेतावणी: पॅकेजची पोचपावती लिहिली गेली नाही: { $error }

journal.cli.setup.wrapper.retired.note = जुन्या आवृत्तीची कमांड लाइन टूल्स काढून टाकली; त्यांचा बॅकअप ~/.local/share/solstone/setup-backups मध्ये आहे

journal.cli.setup.wrapper.skip.path = --skip-path निवडले असल्यामुळे शेल लॉग-इन फाइल जशा होत्या तशाच ठेवल्या

journal.cli.speakers.backfill.error.flags.mismatch = { $operation_id } साठी राहिलेले काम पूर्ण करण्याचे निश्चित फ्लॅग जुळत नाहीत: अपेक्षित commit={ $expected_commit } reattribute={ $expected_reattribute } accumulation={ $expected_accumulation }, मिळाले commit={ $got_commit } reattribute={ $got_reattribute } accumulation={ $got_accumulation }

journal.cli.speakers.backfill.error.invalid.flags = राहिलेले काम पूर्ण करण्याचे अवैध फ्लॅग: { $detail }

journal.cli.speakers.backfill.error.journal.root = जर्नल रूट स्वीकारण्याची तपासणी अयशस्वी: { $error }

journal.cli.speakers.backfill.error.ledger = नोंदपुस्तक क्रिया अयशस्वी: { $error }

journal.cli.speakers.backfill.error.lock = राहिलेले काम पूर्ण करण्याचे लॉक अयशस्वी: { $error }

journal.cli.speakers.backfill.error.not.found = राहिलेले काम सापडले नाही: { $id }

journal.cli.speakers.backfill.error.scan = राहिलेले काम पूर्ण करण्याचे स्कॅन अयशस्वी: { $error }

journal.cli.speakers.owner.voice.error.identity.invalid = कॉन्फिगर केलेली मालक ओळख स्वीकारलेली नाही

journal.cli.speakers.owner.voice.error.no.candidate = कोणताही सुचवलेला आवाज उपलब्ध नाही

journal.cli.speakers.owner.voice.error.no.saved.voice = मालकाचा कोणताही आवाज सेव्ह केलेला नाही

journal.cli.speakers.owner.voice.error.stale.candidate = सुचवलेल्या आवाजाची आवृत्ती जुळत नाही किंवा आवृत्ती क्रमांक जुना झाला आहे

journal.cli.speakers.pool.error.centroid.width = संभाव्य वक्त्यांच्या सूचीतील सेंट्रॉइडची रुंदी जुळत नाही

journal.cli.speakers.pool.error.lock = संभाव्य वक्त्यांच्या सूचीचे लॉक अयशस्वी: { $error }

journal.cli.speakers.pool.error.read = संभाव्य वक्त्यांच्या सूचीचे वाचन अयशस्वी: { $error }

journal.cli.speakers.pool.error.write = संभाव्य वक्त्यांच्या सूचीचे लेखन अयशस्वी: { $error }

journal.cli.speakers.pool.refusal.days.unreadable = आवाजांच्या सूचीतील राहिलेले काम पूर्ण करणे नाकारले: जर्नलच्या दिवसांची सूची वाचता आली नाही

journal.cli.speakers.pool.refusal.format.unsupported = आवाजांच्या सूचीतील राहिलेले काम पूर्ण करणे नाकारले: ही आवृत्ती आवाजांच्या सूचीच्या या स्वरूपात जोडू शकत नाही

journal.cli.speakers.pool.refusal.lock.timeout = आवाजांच्या सूचीतील राहिलेले काम पूर्ण करणे नाकारले: आवाजांच्या सूचीच्या लॉकचा टाइमआउट झाला

journal.cli.speakers.pool.refusal.lock.timeout.kept = आवाजांच्या सूचीतील राहिलेले काम पूर्ण करणे नाकारले: आवाजांच्या सूचीच्या लॉकचा टाइमआउट झाला; जे जोडले आहे ते ठेवले आहे

journal.cli.speakers.pool.refusal.pool.unreadable = आवाजांच्या सूचीतील राहिलेले काम पूर्ण करणे नाकारले: आवाजांची सूची वाचता आली नाही

journal.cli.speakers.pool.refusal.pool.write.failed = आवाजांच्या सूचीतील राहिलेले काम पूर्ण करणे नाकारले: आवाजांची सूची लिहिता आली नाही

journal.cli.speakers.pool.refusal.pool.write.failed.kept = आवाजांच्या सूचीतील राहिलेले काम पूर्ण करणे नाकारले: आवाजांची सूची लिहिता आली नाही; जे जोडले आहे ते ठेवले आहे

journal.cli.speakers.pool.refusal.progress.invalid = आवाजांच्या सूचीतील राहिलेले काम पूर्ण करणे नाकारले: प्रगती फाइल अवैध आहे; तुमच्या जर्नलमधून awareness/speaker_candidates_backfill.json काढून टाकल्यास राहिलेले काम सुरक्षितपणे पुन्हा सुरू होते

journal.cli.speakers.pool.refusal.progress.unreadable = आवाजांच्या सूचीतील राहिलेले काम पूर्ण करणे नाकारले: प्रगती फाइल वाचता आली नाही; तुमच्या जर्नलचे awareness फोल्डर वाचता येते याची खात्री करा

journal.cli.speakers.pool.refusal.progress.write.failed = आवाजांच्या सूचीतील राहिलेले काम पूर्ण करणे नाकारले: प्रगती फाइल लिहिता आली नाही

journal.cli.speakers.pool.refusal.progress.write.failed.kept = आवाजांच्या सूचीतील राहिलेले काम पूर्ण करणे नाकारले: प्रगती फाइल लिहिता आली नाही; जे जोडले आहे ते ठेवले आहे

journal.cli.think.activity.blocked = ॲक्टिव्हिटी थांबवली आहे

journal.cli.think.activity.body.data = ही ॲक्टिव्हिटी { $provider } वर्कआउटमधून आली आहे, जो शरीराचा डेटा आहे; त्यावर पुढे काही चालत नाही.

journal.cli.think.activity.day.missing = ॲक्टिव्हिटीच्या दिवसाची फाइल नाही: { $path }

journal.cli.think.activity.fingerprint.failed = ॲक्टिव्हिटी इनपुटचे फिंगरप्रिंट तयार करता आले नाही

journal.cli.think.activity.malformed = पैलूची घोषणा चुकीच्या स्वरूपात आहे. ती दुरुस्त करा, नंतर { $reactivate_flag } सह पुन्हा प्रयत्न करा.

journal.cli.think.activity.missing = लक्ष्य पैलू नाही. त्याची घोषणा रिस्टोअर केल्यानंतर { $reactivate_flag } सह पुन्हा प्रयत्न करा; नाहीतर मूळ भागाचे पुन्हा वर्गीकरण करा.

journal.cli.think.activity.muted.blocked = लक्ष्य पैलू म्यूट केलेला आहे. तो अनम्यूट करा, नंतर थांबलेली ॲक्टिव्हिटी { $reactivate_flag } सह पुन्हा प्रयत्न करा.

journal.cli.think.activity.muted.retry = लक्ष्य पैलू म्यूट केलेला आहे. अपूर्ण ॲक्टिव्हिटी प्रोसेसिंग पुन्हा सुरू करण्यासाठी तो अनम्यूट करा.

journal.cli.think.activity.owner.field.held = ॲक्टिव्हिटीचे आउटपुट मालकांनी रोखून ठेवले आहे

journal.cli.think.activity.pending = ॲक्टिव्हिटीचा पुन्हा प्रयत्न बाकी आहे

journal.cli.think.activity.read.blocked = पैलूची घोषणा वाचता आली नाही. ॲक्सेस रिस्टोअर केल्यानंतर थांबलेली ॲक्टिव्हिटी { $reactivate_flag } सह पुन्हा प्रयत्न करा.

journal.cli.think.activity.read.retry = पैलूची घोषणा वाचता आली नाही. अपूर्ण ॲक्टिव्हिटी आपोआप पुन्हा प्रयत्न करेल.

journal.cli.think.activity.record.missing = या वर्गीकरणासाठी कोणतीही ॲक्टिव्हिटी नोंद नाही. घोषणा दुरुस्त केल्यानंतर मूळ भाग पुन्हा प्रोसेस करा.

journal.cli.think.activity.repair.required = दुरुस्ती आवश्यक आहे

journal.cli.think.activity.replaced = लक्ष्य पैलू बदलला आहे. मूळ भागाचे पुन्हा वर्गीकरण करा; जुना निकाल नवीन पैलूला लागू करता येत नाही.

journal.cli.think.activity.retry.identity = ॲक्टिव्हिटी कामाची ओळख जुळत नाही

journal.cli.think.activity.retry.kind = हे ॲक्टिव्हिटीचे काम नाही

journal.cli.think.activity.retry.muted = ॲक्टिव्हिटीचा पैलू म्यूट केलेला आहे

journal.cli.think.activity.routing = घोषणा दुरुस्त करा, नंतर हा मूळ भाग पुन्हा प्रोसेस करा.

journal.cli.think.activity.row.missing = ॲक्टिव्हिटी ओळ नाही: { $path }

journal.cli.think.activity.settled = { $facet }/{ $activity } पूर्ण झाले: ही ॲक्टिव्हिटी { $provider } वर्कआउटमधून आली आहे, जो शरीराचा डेटा आहे; त्यावर पुढे काही चालत नाही.

journal.cli.think.activity.state = ॲक्टिव्हिटी स्थिती सेव्ह झाली नाही: { $error }

journal.cli.think.activity.state.segment = { $segment }: ॲक्टिव्हिटी स्थिती सेव्ह झाली नाही: { $error }

journal.cli.think.activity.work.malformed = चुकीच्या स्वरूपातील ॲक्टिव्हिटी काम: { $path }

journal.cli.think.activity.work.pending = ॲक्टिव्हिटी काम बाकी आहे: { $failures }

journal.cli.think.activity.work.running = मागील ॲक्टिव्हिटी इनपुट अजून सुरू आहे

journal.cli.think.activity.work.unreadable = ॲक्टिव्हिटी काम { $path } वाचता येत नाही: { $error }

journal.cli.think.activity.work.version = ॲक्टिव्हिटी कामाच्या या आवृत्तीला सपोर्ट नाही

journal.cli.think.argument.integer = आर्ग्युमेंट { $option }: अवैध पूर्णांक मूल्य

journal.cli.think.argument.unknown = अनोळखी आर्ग्युमेंट: { $argument }

journal.cli.think.argument.value = आर्ग्युमेंट { $option }: एक आर्ग्युमेंट अपेक्षित आहे

journal.cli.think.cancelled = विचारप्रक्रिया रद्द केली

journal.cli.think.daily.blockers.more = { $names }, +{ $count } आणखी

journal.cli.think.daily.incomplete = { $units ->
    [one] { $blockers ->
        [one] { $phase } ({ $units } दैनिक युनिट अपूर्ण; { $blockers } भागांमधील अडथळा राहिला आहे{ $details })
       *[other] { $phase } ({ $units } दैनिक युनिट अपूर्ण; { $blockers } भागांमधील अडथळे राहिले आहेत{ $details })
    }
   *[other] { $blockers ->
        [one] { $phase } ({ $units } दैनिक युनिट अपूर्ण; { $blockers } भागांमधील अडथळा राहिला आहे{ $details })
       *[other] { $phase } ({ $units } दैनिक युनिट अपूर्ण; { $blockers } भागांमधील अडथळे राहिले आहेत{ $details })
    }
}

journal.cli.think.daily.incomplete.record = { $phase } ({ $units } दैनिक युनिट अपूर्ण; { $blockers } भागांमधील अडथळे राहिले आहेत{ $details })

journal.cli.think.daily.inputs.changed = संपूर्ण दिवसाच्या प्रोसेसिंगदरम्यान मूळ इनपुट बदलले

journal.cli.think.daily.location.packet = दैनिक स्थान पुन्हा वापरण्यासाठी साठवलेले पॅकेट नाही

journal.cli.think.daily.location.read = दैनिक स्थान वाचता आले नाही

journal.cli.think.daily.snapshot.changed = तयारीपूर्वी दैनिक पुरावा बदलला

journal.cli.think.daily.snapshot.changed.after = तयारीदरम्यान दैनिक पुरावा किंवा करार बदलला

journal.cli.think.daily.snapshot.freeze = दैनिक इनपुट तयारी: { $error }

journal.cli.think.daily.snapshot.parent = प्रोसेसिंग मॉड्यूल रूटला वरची डिरेक्टरी नाही

journal.cli.think.daily.snapshot.removed = तयारीदरम्यान दैनिक प्रोसेसिंग मॉड्यूल काढून टाकले

journal.cli.think.error = { $command }: { $message }

journal.cli.think.error.with.log = { $primary }; { $log }

journal.cli.think.health.day.invalid = अवैध दिवस { $day }; अपेक्षित { $date_format }

journal.cli.think.health.directory = डिरेक्टरी { $path } वाचता येत नाही: { $detail }

journal.cli.think.health.marker = स्थिती मार्कर त्रुटी: { $detail }

journal.cli.think.health.marker.atomic = स्थिती मार्कर जागी ठेवणे अयशस्वी: { $error }

journal.cli.think.health.marker.fingerprint = स्थिती मार्कर फिंगरप्रिंट वाचन अयशस्वी: { $detail }

journal.cli.think.health.marker.io = { $path } येथे स्थिती मार्कर I/O अयशस्वी: { $error }

journal.cli.think.health.marker.lock = स्थिती मार्कर लॉक अयशस्वी: { $error }

journal.cli.think.health.marker.malformed = स्थिती मार्कर चुकीच्या स्वरूपात आहे: { $path }

journal.cli.think.health.marker.stream = स्ट्रीम स्थिती मार्कर चुकीच्या स्वरूपात आहे

journal.cli.think.health.metadata = फाइल मेटाडेटा { $path } वाचता येत नाही: { $detail }

journal.cli.think.health.progress.unreadable = भागाच्या प्रगतीमध्ये वाचता न येणाऱ्या नोंदी आहेत

journal.cli.think.health.read = जर्नल I/O त्रुटी: { $detail }

journal.cli.think.health.source = स्थिती-लॉग स्रोत त्रुटी: { $detail }

journal.cli.think.help = वापर: { $syntax }

journal.cli.think.host.sense.missing = होस्ट केलेले Sense एक्झिक्युटर उपलब्ध नाही

journal.cli.think.intent.gone = डेटा हटवणारी विनंती आता प्रतीक्षेत नाही

journal.cli.think.log.activity.join = { $command }: उशिरा आलेला { $day }/{ $segment } त्याच्या सुरू असलेल्या ॲक्टिव्हिटीमध्ये सामील झाला

journal.cli.think.log.activity.no.advance = { $command }: { $day }/{ $segment } लाइव्ह ॲक्टिव्हिटी स्थिती पुढे नेत नाही

journal.cli.think.log.activity.replay = { $command }: उशिरा आलेला { $day }/{ $segment } त्याच्या स्ट्रीमच्या दिवसासोबत पुन्हा चालवला जातो

journal.cli.think.log.activity.turn = { $stream } ॲक्टिव्हिटी स्थिती तिच्या पाळीशिवाय पुढे नेत आहे: { $error }

journal.cli.think.log.budget = विचारप्रक्रियेचा निकाल कामकाजाच्या लॉग नोंद मर्यादेपेक्षा जास्त आहे

journal.cli.think.log.cadence.read = वारंवारता स्थिती लोड करता आली नाही: { $error }

journal.cli.think.log.cadence.set.aside = वारंवारता स्थिती लोड करता आली नाही: खराब झालेली फाइल बाजूला ठेवली

journal.cli.think.log.daily.search = दैनिक विचारप्रक्रियेपूर्वी शोधाचे काम तपासता आले नाही: { $error }

journal.cli.think.log.day.format = दिवस { $date_format } स्वरूपात असला पाहिजे

journal.cli.think.log.day.local = अवैध लोकल दिवस

journal.cli.think.log.display.metadata = { $path } साठी दिसणारा मेटाडेटा सेव्ह करता आला नाही: { $error }

journal.cli.think.log.failed = विचारप्रक्रिया फेरी लॉग { $path } अयशस्वी: { $detail }

journal.cli.think.log.failure.lock = विचारप्रक्रिया फेरी लॉगच्या अपयश नोंदीचे लॉक वापरासाठी अयोग्य झाले आहे

journal.cli.think.log.held.release = { $segment } साठी रोखून ठेवलेले { $name } मोकळे करता आले नाही: { $error }

journal.cli.think.log.lock = विचारप्रक्रिया फेरी लॉगचे लॉक वापरासाठी अयोग्य झाले आहे

journal.cli.think.log.name.answers = नावांची उत्तरे: बदललेली: { $answers }, पुन्हा तपासलेल्या ॲक्टिव्हिटी: { $judged }, बदललेल्या: { $changed }, प्रतीक्षेत: { $waiting }

journal.cli.think.log.provider = { $left ->
    [one] विचारप्रक्रिया प्रदाता उपलब्ध नाही; { $left } भाग पुढच्या फेरीच्या प्रतीक्षेत आहे
   *[other] विचारप्रक्रिया प्रदाता उपलब्ध नाही; { $left } भाग पुढच्या फेरीच्या प्रतीक्षेत आहेत
}

journal.cli.think.log.provider.record = विचारप्रक्रिया प्रदाता उपलब्ध नाही; { $left } भाग पुढच्या फेरीच्या प्रतीक्षेत आहेत

journal.cli.think.log.reconciliation = पुन्हा प्रयत्नांचा ताळमेळ अयशस्वी: { $error }

journal.cli.think.log.segment.turn = पाळीशिवाय { $day }/{ $segment } ची विचारप्रक्रिया करत आहे: { $error }

journal.cli.think.log.work.discovery = कामाचा शोध: { $days } पैकी { $inspected } दिवसांवर फेरीला { $elapsed } ms लागले; रांगेसाठी क्रमवारीत लावलेल्या टास्क: { $handed }

journal.cli.think.markdown.entities = Sense घटक

journal.cli.think.markdown.entity = { $kind }: { $name } (role={ $role }, source={ $source }), { $context }

journal.cli.think.markdown.object.both = { $frames ->
    [one] { $photos ->
        [one] { $class }: { $frames } फ्रेम आणि { $photos } फोटोमध्ये
       *[other] { $class }: { $frames } फ्रेम आणि { $photos } फोटोमध्ये
    }
   *[other] { $photos ->
        [one] { $class }: { $frames } फ्रेम आणि { $photos } फोटोमध्ये
       *[other] { $class }: { $frames } फ्रेम आणि { $photos } फोटोमध्ये
    }
}

journal.cli.think.markdown.object.both.maximum = { $frames ->
    [one] { $photos ->
        [one] { $class }: { $frames } फ्रेम आणि { $photos } फोटोमध्ये, एका वेळी जास्तीत जास्त { $most }
       *[other] { $class }: { $frames } फ्रेम आणि { $photos } फोटोमध्ये, एका वेळी जास्तीत जास्त { $most }
    }
   *[other] { $photos ->
        [one] { $class }: { $frames } फ्रेम आणि { $photos } फोटोमध्ये, एका वेळी जास्तीत जास्त { $most }
       *[other] { $class }: { $frames } फ्रेम आणि { $photos } फोटोमध्ये, एका वेळी जास्तीत जास्त { $most }
    }
}

journal.cli.think.markdown.object.frames = { $frames ->
    [one] { $class }: { $frames } फ्रेममध्ये
   *[other] { $class }: { $frames } फ्रेममध्ये
}

journal.cli.think.markdown.object.frames.maximum = { $frames ->
    [one] { $class }: { $frames } फ्रेममध्ये, एका वेळी जास्तीत जास्त { $most }
   *[other] { $class }: { $frames } फ्रेममध्ये, एका वेळी जास्तीत जास्त { $most }
}

journal.cli.think.markdown.object.photos = { $photos ->
    [one] { $class }: { $photos } फोटोमध्ये
   *[other] { $class }: { $photos } फोटोमध्ये
}

journal.cli.think.markdown.object.photos.maximum = { $photos ->
    [one] { $class }: { $photos } फोटोमध्ये, एका वेळी जास्तीत जास्त { $most }
   *[other] { $class }: { $photos } फोटोमध्ये, एका वेळी जास्तीत जास्त { $most }
}

journal.cli.think.markdown.objects = वस्तू

journal.cli.think.markdown.partial.counts = वगळले: { $details }

journal.cli.think.markdown.partial.input = वगळले: काही इनपुट बसले नाही. हा निकाल इनपुटच्या एका भागावरून लिहिला गेला आहे.

journal.cli.think.markdown.partial.story = ही माहिती आणि त्यासोबत सेव्ह केलेले सर्वकाही पूर्ण ॲक्टिव्हिटीवरून नाही तर तिच्या एका भागावरून लिहिले गेले आहे.

journal.cli.think.markdown.quotes = उतारे

journal.cli.think.markdown.sense.entities = ### घटक

journal.cli.think.markdown.sense.facets = ### पैलू

journal.cli.think.markdown.sense.record = ## Sense: { $kind }

journal.cli.think.markdown.sense.speakers = **वक्ते:** { $names }

journal.cli.think.markdown.speaker = वक्ता { $number }

journal.cli.think.markdown.terminal.clock = { $clock } · टर्मिनल

journal.cli.think.markdown.terminal.notice = तुमच्या टर्मिनलमध्ये दिसलेला मजकूर. यात काय दिसत होते ते आहे, तुम्ही काय वाचले, टाइप केले किंवा केले ते नाही. पासवर्ड आणि इतर गुपिते लपवण्याचा शक्य तितका प्रयत्न केला जातो; स्क्रीनच्या वर्णनातून तुम्ही जे वगळता ते या मजकुरातून काढून टाकले जात नाही.

journal.cli.think.markdown.topics = विषय

journal.cli.think.outcome.completed = { $command }: { $count } पूर्ण

journal.cli.think.outcome.failed = { $command }: { $count } अयशस्वी

journal.cli.think.phase.daily.prerequisites = दैनिक काम त्याच्या भागातील पूर्वअटींच्या प्रतीक्षेत आहे

journal.cli.think.phase.exit = एक्झिट { $code }

journal.cli.think.phase.segment.prerequisites = भागाच्या पूर्वअटी बदलल्या

journal.cli.think.plan.activity.count = भाग: { $segments }

journal.cli.think.plan.activity.empty = ॲक्टिव्हिटी प्रकार '{ $kind }' शी कोणताही एजंट जुळत नाही

journal.cli.think.plan.activity.heading = { $operation ->
    [refresh] दिवस { $day } { $activity_flag } { $activity } { $facet_flag } { $facet } (रिफ्रेश)
   *[ordinary] दिवस { $day } { $activity_flag } { $activity } { $facet_flag } { $facet }
}

journal.cli.think.plan.activity.missing = ॲक्टिव्हिटी सापडली नाही: { $day } रोजी पैलू '{ $facet }' मधील { $activity }

journal.cli.think.plan.activity.type = प्रकार:   { $kind }

journal.cli.think.plan.cadence = दिवस { $day }: वारंवारता एजंट

journal.cli.think.plan.cadence.fire = { $segments ->
    [one] { $activities ->
        [one] सुरू करा { $name }, कालावधी: { $segments } भाग, { $activities } ॲक्टिव्हिटी
       *[other] सुरू करा { $name }, कालावधी: { $segments } भाग, { $activities } ॲक्टिव्हिटी
    }
   *[other] { $activities ->
        [one] सुरू करा { $name }, कालावधी: { $segments } भाग, { $activities } ॲक्टिव्हिटी
       *[other] सुरू करा { $name }, कालावधी: { $segments } भाग, { $activities } ॲक्टिव्हिटी
    }
}

journal.cli.think.plan.cadence.fire.record = सुरू करा { $name }, कालावधी: { $segments } भाग, { $activities } ॲक्टिव्हिटी

journal.cli.think.plan.cadence.idle = काही नाही { $name }: मागील वारंवारता फेरीपासून नवीन काम नाही

journal.cli.think.plan.cadence.skip = वगळा { $name }: अंतर पूर्ण झाले नाही ({ $seconds } से < { $minutes } मि)

journal.cli.think.plan.day = दिवस { $day }

journal.cli.think.plan.day.refresh = दिवस { $day } (रिफ्रेश)

journal.cli.think.plan.day.segment = दिवस { $day } भाग { $segment }

journal.cli.think.plan.day.segment.refresh = दिवस { $day } भाग { $segment } (रिफ्रेश)

journal.cli.think.plan.empty.cadence = वेळापत्रकासाठी कोणतेही प्रॉम्प्ट नाहीत: { $cadence }

journal.cli.think.plan.empty.weekly = वेळापत्रकासाठी कोणतेही प्रॉम्प्ट नाहीत: { $weekly }

journal.cli.think.plan.flush = दिवस { $day } { $flush_flag } भाग { $segment }

journal.cli.think.plan.flush.empty = भाग बंद करण्यासाठी पात्र एजंट नाहीत

journal.cli.think.plan.flush.talent = { $kind ->
    [generate] gen  { $name }
   *[agent] agent  { $name }
}

journal.cli.think.plan.idle = वापरात नसलेले भाग: फक्त प्लेसहोल्डर लिहा ({ $refresh_flag } नसल्यास)

journal.cli.think.plan.orchestrator = Sense संयोजक (क्रमवार):

journal.cli.think.plan.post.indexer = नंतरचा टप्पा: { $command }

journal.cli.think.plan.post.stats = नंतरचा टप्पा: { $command }

journal.cli.think.plan.pre = आधीचा टप्पा: { $command } { $day } { $jobs_flag } { $jobs }

journal.cli.think.plan.priority = प्राधान्य { $priority }:

journal.cli.think.plan.reprocess = { $count ->
    [one] दिवस { $day }: { $count } भाग पुन्हा प्रोसेस करा
   *[other] दिवस { $day }: { $count } भाग पुन्हा प्रोसेस करा
}

journal.cli.think.plan.reprocess.record = दिवस { $day }: { $count } भाग पुन्हा प्रोसेस करा

journal.cli.think.plan.schedule.empty = वेळापत्रकासाठी कोणतेही प्रॉम्प्ट नाहीत: { $schedule }

journal.cli.think.plan.segment.row = [{ $index }/{ $total }] { $segment } ({ $start }-{ $end }) stream={ $stream }

journal.cli.think.plan.skip = वगळा { $name }: ॲक्टिव्हिटी नाही: { $facets }

journal.cli.think.plan.state = ॲक्टिव्हिटी स्थिती यंत्रणा: प्रत्येक भागासाठी अपडेट होते

journal.cli.think.plan.step.entities = { $presence ->
    [existing] { $step }. { $name } ({ $kind }/{ $format }) (अस्तित्वात आहे): वापरात असलेल्या प्रत्येक भागासाठी नेहमी
    [new] { $step }. { $name } ({ $kind }/{ $format }) (नवीन): वापरात असलेल्या प्रत्येक भागासाठी नेहमी
   *[plain] { $step }. { $name } ({ $kind }/{ $format }): वापरात असलेल्या प्रत्येक भागासाठी नेहमी
}

journal.cli.think.plan.step.possible = { $presence ->
    [existing] { $step }. { $name } ({ $kind }/{ $format }) (अस्तित्वात आहे): स्पीच ट्रान्सक्रिप्ट असल्यास (भाग कधीही अडवत नाही)
    [new] { $step }. { $name } ({ $kind }/{ $format }) (नवीन): स्पीच ट्रान्सक्रिप्ट असल्यास (भाग कधीही अडवत नाही)
   *[plain] { $step }. { $name } ({ $kind }/{ $format }): स्पीच ट्रान्सक्रिप्ट असल्यास (भाग कधीही अडवत नाही)
}

journal.cli.think.plan.step.screen = { $presence ->
    [existing] { $step }. { $name } ({ $kind }/{ $format }) (अस्तित्वात आहे): { $recommend_screen_record } असल्यास
    [new] { $step }. { $name } ({ $kind }/{ $format }) (नवीन): { $recommend_screen_record } असल्यास
   *[plain] { $step }. { $name } ({ $kind }/{ $format }): { $recommend_screen_record } असल्यास
}

journal.cli.think.plan.step.sense = { $presence ->
    [existing] { $step }. { $name } ({ $kind }/{ $format }) (अस्तित्वात आहे): अनिवार्य
    [new] { $step }. { $name } ({ $kind }/{ $format }) (नवीन): अनिवार्य
   *[plain] { $step }. { $name } ({ $kind }/{ $format }): अनिवार्य
}

journal.cli.think.plan.step.speaker.voices = { $presence ->
    [existing] { $step }. { $name } ({ $kind }/{ $format }) (अस्तित्वात आहे), ऑडिओ एम्बेडिंग असल्यास
    [new] { $step }. { $name } ({ $kind }/{ $format }) (नवीन), ऑडिओ एम्बेडिंग असल्यास
   *[plain] { $step }. { $name } ({ $kind }/{ $format }), ऑडिओ एम्बेडिंग असल्यास
}

journal.cli.think.plan.table.facet = { $row ->
    [generator_existing] gen  { $name }/{ $facet } (अस्तित्वात आहे)
    [generator_new] gen  { $name }/{ $facet } (नवीन)
    [generator_plain] gen  { $name }/{ $facet }
    [agent_existing] agent  { $name }/{ $facet } (अस्तित्वात आहे)
    [agent_new] agent  { $name }/{ $facet } (नवीन)
   *[agent_plain] agent  { $name }/{ $facet }
}

journal.cli.think.plan.table.talent = { $row ->
    [generator_existing] gen  { $name } (अस्तित्वात आहे)
    [generator_new] gen  { $name } (नवीन)
    [generator_plain] gen  { $name }
    [agent_existing] agent  { $name } (अस्तित्वात आहे)
    [agent_new] agent  { $name } (नवीन)
   *[agent_plain] agent  { $name }
}

journal.cli.think.plan.total = { $total ->
    [one] एकूण: { $total } एजंट
   *[other] एकूण: { $total } एजंट
}

journal.cli.think.plan.total.record = एकूण: { $total } एजंट

journal.cli.think.plan.weekly = दिवस { $day }: साप्ताहिक एजंट

journal.cli.think.preflight.disk = तुमच्या जर्नलची डिस्कवरील जागा संपली आहे ({ $detail }). दुरुस्ती: त्या डिस्कवर जागा मोकळी करा, नंतर तुमचे जर्नल पुन्हा सुरू करा.

journal.cli.think.preflight.held = { $reason }: { $role_key }{ $role } { $pid_key }{ $pid } { $time_key }{ $started } { $generation_key }{ $generation } { $age_key }{ $age }; सुपरवायझरच्या नियंत्रणाखाली चालवा किंवा ती प्रोसेस नीट थांबवा

journal.cli.think.preflight.held.unavailable = { $reason }: { $owner }; सुपरवायझरच्या नियंत्रणाखाली चालवा किंवा सध्याची प्रोसेस नीट थांबवा

journal.cli.think.priority.environment = कामाचे अवैध प्राधान्य: { $error }

journal.cli.think.priority.syntax = कामाचे अवैध प्राधान्य; गट 1 ते 6 आणि मूळ वेळ अपेक्षित आहे

journal.cli.think.repair.segment.missing = दुरुस्तीसाठीचा भाग नाही

journal.cli.think.reprocess.record = पुन्हा प्रोसेस करण्याच्या निकालाची नोंद करता आली नाही: { $error }

journal.cli.think.retry.activity.changed = ॲक्टिव्हिटी पुन्हा प्रयत्न करण्याची परवानगी बदलली

journal.cli.think.retry.activity.released = ॲक्टिव्हिटी आता बाजूला ठेवलेली नाही

journal.cli.think.retry.daily.changed = दैनिक पुन्हा प्रयत्न करण्याची परवानगी बदलली

journal.cli.think.retry.daily.missing = दैनिक परवानगी नाही

journal.cli.think.retry.daily.released = दैनिक युनिट आता रोखून ठेवलेले नाही

journal.cli.think.retry.daily.terminal.missing = दैनिक अंतिम नोंद नाही

journal.cli.think.retry.daily.unresolved = दैनिक पुन्हा प्रयत्न अजून सुटलेला नाही

journal.cli.think.retry.daily.unused = दैनिक लिहिणाऱ्या प्रोसेसने पुन्हा प्रयत्नाची परवानगी वापरली नाही

journal.cli.think.retry.day.mismatch = पुन्हा प्रयत्नाचा दिवस जुळत नाही

journal.cli.think.retry.evidence.missing = पुन्हा प्रयत्नाचा पुरावा नाही

journal.cli.think.retry.permission.changed = पुन्हा प्रयत्नाची परवानगी बदलली

journal.cli.think.retry.raw.coordinate.invalid = पुन्हा प्रयत्नाचा नेटिव्ह निर्देशांक अवैध आहे

journal.cli.think.retry.raw.coordinate.utf8 = पुन्हा प्रयत्नाचा निर्देशांक UTF-8 नाही

journal.cli.think.retry.raw.fingerprint.invalid = नेटिव्ह अयशस्वी इनपुटचे फिंगरप्रिंट चुकीच्या स्वरूपात आहे

journal.cli.think.retry.raw.handler.missing = नेटिव्ह अपयशाला हँडलर नाही

journal.cli.think.retry.raw.header.incomplete = नेटिव्ह प्रोसेसिंग हेडर अपूर्ण आहे

journal.cli.think.retry.raw.header.kind = नेटिव्ह प्रोसेसिंग हेडर ऑब्जेक्ट नाही

journal.cli.think.retry.raw.kind = नेटिव्ह विश्लेषण नाही

journal.cli.think.retry.raw.parent.missing = नेटिव्ह आउटपुटला वरची डिरेक्टरी नाही

journal.cli.think.retry.raw.permission.unused = नेटिव्ह लिहिणाऱ्या प्रोसेसने पुन्हा प्रयत्नाची परवानगी वापरली नाही

journal.cli.think.retry.raw.receipt.changed = नेटिव्ह अंतिम पुरावा बदलला

journal.cli.think.retry.raw.receipt.missing = नेटिव्ह अंतिम पुरावा नाही

journal.cli.think.retry.raw.receipt.unpublished = नेटिव्ह लिहिणाऱ्या प्रोसेसने या पुन्हा प्रयत्नाचा अंतिम पुरावा अजून जागी ठेवलेला नाही

journal.cli.think.retry.raw.receipt.unreadable = नेटिव्ह अंतिम पुरावा वाचता येत नाही

journal.cli.think.retry.raw.record.malformed = नेटिव्ह प्रोसेसिंग नोंद चुकीच्या स्वरूपात आहे

journal.cli.think.retry.raw.released = नेटिव्ह आउटपुट आता रोखून ठेवलेले नाही

journal.cli.think.retry.raw.schema.unknown = नेटिव्ह प्रोसेसिंग स्कीमा ओळखला नाही

journal.cli.think.retry.raw.source.invalid = नेटिव्ह अपयशासाठी सुरक्षित मूळ फाइल नाव नाही

journal.cli.think.retry.raw.source.mismatch = नेटिव्ह अपयशाचा स्रोत त्याच्या आउटपुटशी जुळत नाही

journal.cli.think.retry.segment.changed = भागाच्या पुन्हा प्रयत्नाची परवानगी बदलली

journal.cli.think.retry.talent.disabled = रोखून ठेवलेले प्रोसेसिंग मॉड्यूल आता चालू नाही

journal.cli.think.retry.talent.dispatch = रोखून ठेवलेले प्रोसेसिंग मॉड्यूल पाठवता आले नाही

journal.cli.think.retry.talent.segment.missing = भाग आता अस्तित्वात नाही

journal.cli.think.retry.talent.skipped = रोखून ठेवलेल्या प्रोसेसिंग मॉड्यूलवर पुन्हा प्रयत्न करता आला नाही

journal.cli.think.routing.log.malformed = चुकीच्या स्वरूपातील स्थिती लॉगमधून मार्ग रिकव्हरी वाचता येत नाही

journal.cli.think.routing.source.invalid = ठेवलेला मार्ग स्रोत अवैध आहे

journal.cli.think.segment.ambiguous = { $count ->
    [one] संदिग्ध भाग { $day }/{ $segment }: { $count } स्ट्रीम हेच नाव शेअर करते
   *[other] संदिग्ध भाग { $day }/{ $segment }: { $count } स्ट्रीम हेच नाव शेअर करतात
}

journal.cli.think.sense.complete = बॅच प्रोसेसिंग पूर्ण झाले

journal.cli.think.sense.config.concurrency = sense: अवैध { $handler }.{ $setting }; डीफॉल्ट 1 वापरत आहे

journal.cli.think.sense.config.read = sense: जर्नल कॉन्फिगरेशन उपलब्ध नाही: { $error }

journal.cli.think.sense.config.runtime = sense: अवैध { $handler }.{ $setting }; डीफॉल्ट { $seconds } से वापरत आहे

journal.cli.think.sense.conflict = { $sense_batch_flag } हे { $options } सोबत वापरता येत नाही

journal.cli.think.sense.day = { $sense_batch_flag } साठी { $day_flag } आवश्यक आहे

journal.cli.think.sense.day.missing = दिवस डिरेक्टरी सापडली नाही: { $path }

journal.cli.think.sense.deferred = { $quantity ->
    [one] बॅच प्रोसेसिंग पुढे ढकलले: { $ran } पैकी { $deferred } हँडलर प्रतीक्षेत आहे; अपूर्ण फाइलसाठी पुन्हा प्रयत्न केला जाईल
   *[other] बॅच प्रोसेसिंग पुढे ढकलले: { $ran } पैकी { $deferred } हँडलर प्रतीक्षेत आहेत; अपूर्ण फाइलसाठी पुन्हा प्रयत्न केला जाईल
}

journal.cli.think.sense.dry.empty = प्रोसेस न झालेल्या कोणत्याही फाइल सापडल्या नाहीत

journal.cli.think.sense.dry.would.process = { $quantity ->
    [one] { $count } फाइल प्रोसेस होईल ({ $breakdown }):
   *[other] { $count } फाइल प्रोसेस होतील ({ $breakdown }):
}

journal.cli.think.sense.error.delete = { $path } हटवता आले नाही: { $error }

journal.cli.think.sense.error.deleted.dirty = पुन्हा प्रोसेस करताना { $path } काढून टाकले, पण दिवस { $day } वर बदल झाल्याची टिकाऊ खूण करता आली नाही: { $detail }

journal.cli.think.sense.error.failed = चालवलेल्या { $ran } पैकी { $failed } अयशस्वी

journal.cli.think.sense.error.held = दिवस { $day } ची sense बॅच लीज दुसऱ्या प्रोसेसकडे आहे

journal.cli.think.sense.error.join = Sense वर्कर नीट थांबला नाही

journal.cli.think.sense.error.lease = sense बॅच लीज त्रुटी: { $error }

journal.cli.think.sense.error.runtime = बॅच callosum रनटाइम उपलब्ध नाही

journal.cli.think.sense.error.scan = { $path } स्कॅन करता आले नाही: { $error }

journal.cli.think.sense.error.timeout = { $duration } नंतर sense बॅच टाइमआउट झाले

journal.cli.think.sense.files = { $quantity ->
    [one] प्रोसेस करण्यासाठी प्रोसेस न झालेली { $count } फाइल आढळली ({ $extensions })
   *[other] प्रोसेस करण्यासाठी प्रोसेस न झालेल्या { $count } फाइल आढळल्या ({ $extensions })
}

journal.cli.think.sense.interrupted.write = { $path } मध्ये { $event } इव्हेंटची नोंद करता आली नाही: { $error }

journal.cli.think.sense.lease.skip = दिवस { $day } ची Sense बॅच लीज दुसऱ्याकडे आहे; बॅच तपासणी वगळत आहे

journal.cli.think.sense.nothing = { $path } मध्ये प्रोसेस न झालेल्या कोणत्याही फाइल सापडल्या नाहीत

journal.cli.think.sense.priority.encoding = { $variable } मध्ये अवैध UTF-8 आहे

journal.cli.think.sense.processing.day = { $quantity ->
    [one] एकाच वेळी चालणाऱ्या { $jobs } कामासह दिवस { $day } मधील फाइल प्रोसेस करत आहे
   *[other] एकाच वेळी चालणाऱ्या { $jobs } कामांसह दिवस { $day } मधील फाइल प्रोसेस करत आहे
}

journal.cli.think.sense.processing.segment = { $quantity ->
    [one] एकाच वेळी चालणाऱ्या { $jobs } कामासह दिवस { $day } (भाग: { $segment }) मधील फाइल प्रोसेस करत आहे
   *[other] एकाच वेळी चालणाऱ्या { $jobs } कामांसह दिवस { $day } (भाग: { $segment }) मधील फाइल प्रोसेस करत आहे
}

journal.cli.think.sense.refused = sense बॅच नाकारले: { $reason }

journal.cli.think.sense.reprocess.deleted.count = { $quantity ->
    [one] { $count } आउटपुट फाइल हटवली
   *[other] { $count } आउटपुट फाइल हटवल्या
}

journal.cli.think.sense.reprocess.deleted.file = हटवले: { $path }

journal.cli.think.sense.reprocess.dry.empty = हटवण्यासाठी फाइल नाहीत

journal.cli.think.sense.reprocess.dry.would.delete = { $quantity ->
    [one] { $count } आउटपुट फाइल हटवली जाईल:
   *[other] { $count } आउटपुट फाइल हटवल्या जातील:
}

journal.cli.think.sense.reprocess.kept.before.voice.only = { $quantity ->
    [one] "इतरांचे आवाज वगळा" चालू होण्याआधी बनवलेले { $count } ट्रान्सक्रिप्ट ठेवले: ते पुन्हा प्रोसेस करण्यासाठी हे बंद करा
   *[other] "इतरांचे आवाज वगळा" चालू होण्याआधी बनवलेली { $count } ट्रान्सक्रिप्ट ठेवली: ती पुन्हा प्रोसेस करण्यासाठी हे बंद करा
}

journal.cli.think.sense.reprocess.kept.only.copy = { $quantity ->
    [one] ही फेरी पुन्हा बनवणार नाही अशी { $count } आउटपुट फाइल ठेवली
   *[other] ही फेरी पुन्हा बनवणार नाही अशा { $count } आउटपुट फाइल ठेवल्या
}

journal.cli.think.sense.reprocess.kept.voice.only = { $quantity ->
    [one] "इतरांचे आवाज वगळा" चालू असताना बनवलेली { $count } आउटपुट फाइल ठेवली: ती पुन्हा प्रोसेस केली जात नाही
   *[other] "इतरांचे आवाज वगळा" चालू असताना बनवलेल्या { $count } आउटपुट फाइल ठेवल्या: त्या पुन्हा प्रोसेस केल्या जात नाहीत
}

journal.cli.think.sense.reprocess.kept.waiting.speech = { $quantity ->
    [one] अजून पुन्हा ट्रान्सक्राइब करता येत नाही असे { $count } ट्रान्सक्रिप्ट ठेवले. ते कशाच्या प्रतीक्षेत आहे हे ट्रान्सक्रिप्शन सेटिंग्जमध्ये दिसेल. ते तयार झाल्यावर ही कमांड पुन्हा चालवा
   *[other] अजून पुन्हा ट्रान्सक्राइब करता येत नाहीत अशी { $count } ट्रान्सक्रिप्ट ठेवली. ती कशाच्या प्रतीक्षेत आहेत हे ट्रान्सक्रिप्शन सेटिंग्जमध्ये दिसेल. ती तयार झाल्यावर ही कमांड पुन्हा चालवा
}

journal.cli.think.sense.retry.changed = नेटिव्ह पुन्हा प्रयत्नाची इनपुट बदलली

journal.cli.think.sense.retry.handler = पुन्हा प्रयत्नाचा अज्ञात नेटिव्ह हँडलर

journal.cli.think.sense.retry.kind = पुन्हा प्रयत्न हे नेटिव्ह विश्लेषण नाही

journal.cli.think.sense.retry.mismatch = नेटिव्ह अपयशाचा हँडलर त्याच्या स्रोताशी जुळत नाही

journal.cli.think.sense.worker.authority = { $handler } सुरू करण्याचा अधिकार व्यवस्थापित नव्हता

journal.cli.think.sense.worker.deferred = पुढे ढकलले (एक्झिट { $code })

journal.cli.think.sense.worker.detail = sense: day={ $day } stream={ $stream } segment={ $segment } file={ $file } error={ $error }

journal.cli.think.sense.worker.exit = { $handler } एक्झिट { $code }

journal.cli.think.sense.worker.failed = अयशस्वी (एक्झिट { $code })

journal.cli.think.sense.worker.launch = { $handler } सुरू करता आले नाही

journal.cli.think.sense.worker.launch.failed = sense: { $handler } सुरू करणे अयशस्वी: { $error }

journal.cli.think.sense.worker.log.tail = sense: handler diagnostic log={ $log } tail={ $tail }

journal.cli.think.sense.worker.log.unreadable = sense: handler diagnostic log={ $log } वाचता येत नाही: { $error }

journal.cli.think.sense.worker.output.incomplete = { $handler } अपूर्ण आउटपुटसह एक्झिट 0 ने थांबले (विश्लेषण आउटपुट अपूर्ण): { $path }

journal.cli.think.sense.worker.output.nonregular = { $handler } साध्या आउटपुटशिवाय एक्झिट 0 ने थांबले: { $path }

journal.cli.think.sense.worker.output.unfinished = { $handler } अपूर्ण आउटपुटसह एक्झिट 0 ने थांबले ({ $reason }): { $path }

journal.cli.think.sense.worker.output.unreadable = { $handler } वाचता येण्याजोग्या आउटपुट { $path } शिवाय एक्झिट 0 ने थांबले: { $error }

journal.cli.think.sense.worker.pool = { $handler } पूल उपलब्ध नाही

journal.cli.think.sense.worker.program.executable = { $handler } डिस्पॅचर current_exe अयशस्वी: { $error }

journal.cli.think.sense.worker.program.missing = { $handler } डिस्पॅचर नाही: { $path }

journal.cli.think.sense.worker.program.nonexecutable = { $handler } डिस्पॅचर एक्झिक्युटेबल नाही: { $path }

journal.cli.think.sense.worker.program.nonregular = { $handler } डिस्पॅचर फाइल नाही: { $path }

journal.cli.think.sense.worker.status = sense: handler={ $handler } file={ $file } outcome={ $outcome } log={ $log }

journal.cli.think.sense.worker.survivors = sense: process-tree-not-reaped handler={ $handler } reason={ $reason } survivors={ $count }

journal.cli.think.sense.worker.termination = sense: व्यवस्थापित बंद करणे अयशस्वी handler={ $handler }: { $error }

journal.cli.think.sense.worker.timeout = { $seconds } से नंतर { $handler } watchdog_timeout झाले

journal.cli.think.sense.worker.watchdog = वॉचडॉग किंवा प्रोसेस प्रतीक्षा अयशस्वी

journal.cli.think.settle.save = ॲक्टिव्हिटी सेटल स्थिती सेव्ह झाली नाही: { $error }

journal.cli.think.updated.capability = या प्लॅटफॉर्मवर राहिलेले काम पूर्ण करण्याची सुविधा उपलब्ध नाही

journal.cli.think.updated.conflict = { $updated_flag } हे { $options } सोबत वापरता येत नाही

journal.cli.think.updated.io = { $path } येथे राहिलेल्या कामाचा I/O अयशस्वी: { $error }

journal.cli.think.updated.marker = राहिलेल्या कामाच्या मार्करमध्ये त्रुटी: { $error }

journal.cli.think.updated.path = राहिलेल्या कामाच्या जर्नल पाथमध्ये त्रुटी: { $error }

journal.cli.think.updated.state = राहिलेल्या कामाची स्थिती चुकीच्या स्वरूपात आहे: { $detail }

journal.cli.think.usage.error = वापर: { $syntax }{ $line_break }{ $command }: त्रुटी: { $message }

journal.cli.think.validation.activity.incompatible = { $activity_flag } हे { $segment_flag }, { $segments_flag } आणि { $flush_flag } सोबत वापरता येत नाही

journal.cli.think.validation.activity.requires.day = { $activity_flag } साठी { $day_flag } आवश्यक आहे

journal.cli.think.validation.activity.requires.facet = { $activity_flag } साठी { $facet_flag } आवश्यक आहे

journal.cli.think.validation.cadence.incompatible = { $cadence_flag } हे { $segment_flag }, { $segments_flag }, { $activity_flag }, { $flush_flag } आणि { $weekly_flag } सोबत वापरता येत नाही

journal.cli.think.validation.daily.only = { $daily_only_flag } साठी { $day_flag } आवश्यक आहे आणि ते दुसऱ्या विचारप्रक्रिया मोडसोबत वापरता येत नाही

journal.cli.think.validation.facet.requires.activity = { $facet_flag } साठी { $activity_flag } आवश्यक आहे

journal.cli.think.validation.flush.incompatible = { $flush_flag } हे { $segments_flag } आणि { $refresh_flag } सोबत वापरता येत नाही

journal.cli.think.validation.flush.requires.segment = { $flush_flag } साठी { $segment_flag } आवश्यक आहे

journal.cli.think.validation.multi.worker.unlimited.jobs = एकापेक्षा जास्त वर्कर असलेल्या { $segments_flag } सोबत { $jobs_flag } 0 वापरता येत नाही; { $jobs_flag } ला धन मर्यादा द्या किंवा { $segment_workers_flag } 1 ठेवा

journal.cli.think.validation.no.activity.prompts.with.activity = { $no_activity_prompts_flag } हे { $activity_flag } सोबत वापरता येत नाही

journal.cli.think.validation.reactivate.incompatible.refresh = { $reactivate_flag } हे { $refresh_flag } सोबत वापरता येत नाही

journal.cli.think.validation.reactivate.requires.activity = { $reactivate_flag } साठी { $activity_flag } आवश्यक आहे

journal.cli.think.validation.repair.segment = { $repair_segment_flag } साठी { $day_flag } आणि { $segment_flag } आवश्यक आहेत आणि ते दुसऱ्या विचारप्रक्रिया मोडसोबत वापरता येत नाही

journal.cli.think.validation.retry.unit = { $retry_unit_flag } साठी इतर कोणत्याही विचारप्रक्रिया मोडशिवाय { $day_flag } आणि { $retry_cause_flag } आवश्यक आहेत

journal.cli.think.validation.segment.workers.range = { $segment_workers_flag } हे 1 ते 32 मध्ये असले पाहिजे

journal.cli.think.validation.segments.incompatible = { $segments_flag } हे { $segment_flag } आणि { $facet_flag } सोबत वापरता येत नाही

journal.cli.think.validation.settle.incompatible = { $settle_flag } हे { $segment_flag }, { $segments_flag }, { $activity_flag }, { $flush_flag }, { $refresh_flag }, { $weekly_flag } आणि { $cadence_flag } सोबत वापरता येत नाही

journal.cli.think.validation.weekly.incompatible = { $weekly_flag } हे { $segment_flag }, { $segments_flag }, { $activity_flag } आणि { $flush_flag } सोबत वापरता येत नाही

journal.cli.think.validation.work.intent = { $work_intent_flag } साठी सुरुवातीपासूनची दैनिक विनंती आवश्यक आहे

journal.cli.think.wait.cortex = cortex प्रतीक्षा अयशस्वी: { $error }

journal.cli.think.wait.failed = प्रतीक्षा अयशस्वी: { $error }

journal.cli.importer.body.apple.space.estimate = या इंपोर्टसाठी सुमारे { $need } मोकळी जागा लागू शकते. डिस्कवर { $free } मोकळी जागा आहे. इंपोर्ट तरीही सुरू राहील.

journal.cli.think.plan.muted = म्यूट केलेल्या पैलूंमुळे { $name } वगळा: { $facets }

journal.cli.think.plan.no.active = कोणताही पैलू सक्रिय नसल्यामुळे { $name } वगळा

journal.cli.doctor.parakeet.not.used = हे जर्नल या कॉम्प्युटरवर Parakeet वापरत नाही

journal.cli.setup.clean.confirm.label.recognition.files = स्पीच रेकग्निशन आणि मजकूर ओळखण्याच्या फाइल

journal.cli.setup.clean.reason.journal.running = तुमचे जर्नल अजून सुरू आहे. journal ॲप बंद करा किंवा टर्मिनलमध्ये सुरू केले असल्यास तुमचे जर्नल थांबवा, मग ही कमांड पुन्हा चालवा

// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc
const { journalContext, readCopyTable } = require('./journal_catalog_dom.js');
const assert = require('assert');
const fs = require('fs');
const path = require('path');
const vm = require('vm');
const {Node} = require('./entities_faces_dom.js');
const {settleChangeAlone, followChangeAlone, chosenSource} = require('./entities_contract_dom.js');

module.exports = async function(manifestDir) {
  let cases = 0;
  const check = (ok, message) => { cases += 1; assert.ok(ok, message); };
  const workspace = fs.readFileSync(path.join(manifestDir,'assets/entities/workspace.html'),'utf8');
  const copy = readCopyTable(path.join(manifestDir,'../solstone-core-entities/src/data/entities_copy.json'));
  const section = new Node(null,'section');
  const previewPanel = new Node(null,'div');
  const chooseMerge = new Node(null,'button');
  section.querySelectorAll = (selector) => section.all((n) => n.classList.contains(selector.slice(1)));
  const doc = { createElement: tag => new Node(doc,tag), getElementById: id => id === 'journal-detail-voice-samples' ? section : id === 'journal-detail-merge-preview' ? previewPanel : id === 'journal-detail-merge-btn' ? chooseMerge : null };
  let fail = true;
  let samples = [{key:'selected', day:'20261112', stream:'mic', stream_layout:'named', segment_key:'120000_300', source:'audio', sentence_id:7}];
  const calls = [];
  const entity = {id:'person',type:'Person'};
  const context = {URLSearchParams, document:doc, ENT_COPY:copy, currentDetailEntity:entity, journalMergeTarget:{id:'target'}, ctx:{disposed:false},
    groupedCount: value => String(value),
    entitiesEntryId: () => null, entityVoiceRows: new Map(),
    entityErrorMessage:(_e,fallback) => fallback,
    apiJson:async (url, init={}) => {
      calls.push({url,init});
      if (init.method === 'POST') {
        if(fail) throw new Error('refused');
        samples=[]; return {removed:1};
      }
      return {total:samples.length,items:samples,cursor:null};
    },
    followChange:followChangeAlone, entitiesShowed:()=>{}, drawnFrom:()=>false, partsDrawn:new Map(), rested:false};
  context.settleChange = settleChangeAlone(context.apiJson);
  // Stand-ins that echo what they were given: the row must ask the
  // dashboard's own formatters, and their answers must reach it.
  context.JournalFormat = {
    knownStream: (raw) => `label<${raw}>`,
    dayFull: (day) => `day<${day}>`,
    segmentTimeOfDay: (segment) => `time<${segment}>`,
  };
  journalContext(context);
  vm.runInContext(chosenSource(workspace), context);
  vm.runInContext(workspace.slice(workspace.indexOf('function entityWindowArgs('), workspace.indexOf('// Every entities refusal')), context);
  vm.runInContext(workspace.slice(workspace.indexOf('function entityCountArgs('), workspace.indexOf('function fillLastMentionedDate(')), context);
  vm.runInContext(workspace.slice(workspace.indexOf('let voiceSamplesRequest ='), workspace.indexOf('function openFacesPanel(')),context);
  vm.runInContext(workspace.slice(workspace.indexOf('function renderJournalEntityMergePreview('),workspace.indexOf('async function commitJournalEntityMerge(')),context);
  context.renderJournalEntityMergePreview({id:'source',name:'Source'},{id:'target',name:'Target'},{aliases_added:0,emails_added:0,voiceprints_added:4,voiceprints_target_total:6,notes_on_source:2,speaker_labels:3,activity_records:1,other_changes_not_previewed:true,both_have_profile_pic:true});
  const previewButtons = previewPanel.all(n => n.tagName === 'BUTTON');
  check(previewPanel.children[0].textContent.includes('4') && !previewPanel.children[0].textContent.includes('0 alias') && previewButtons.length === 2,'the four samples to add are visible before the merge and swap controls, omitting zero-count fields');
  check(previewButtons[0].textContent.includes('Target'),'the merge confirmation control names the surviving entity');
  check(previewButtons[1].dataset.action === 'swap-merge-direction','a one-tap swap-direction control is offered');
  check(previewPanel.textContent.includes('chosen profile pic'),'profile pic conflict is shown when both have one');
  await context.loadVoiceSamples(entity);
  let rows = section.all(n => n.className === 'voice-sample-row');
  check(rows.length===1,'the owner sees the saved row');
  check(rows[0].textContent.includes('day<20261112>') && rows[0].textContent.includes('time<120000_300>'),'date and time are from the original segment');
  const device = rows[0].all(n => n.tagName === 'SMALL')[0];
  check(device && device.textContent === 'label<mic>', 'the device reads by its label');
  check(device.title.startsWith('mic / 120000_300'), 'the exact recording name stays in its tooltip');
  check(!rows[0].textContent.includes('mic / 120000_300'), 'the raw name is not in the row\'s text');
  const open = rows[0].all(n => n.tagName === 'A')[0];
  check(open.href.startsWith('/app/speakers/20261112#') && !open.href.includes('speaker='),'the recording opens even if its speaker is unknown');
  const button = rows[0].all(n => n.tagName === 'BUTTON')[0];
  await button.click();
  check(calls.filter(c => c.init.method === 'POST').length === 0, 'clicking remove opens confirmation without immediately removing');
  const confirmBox = rows[0].all(n => n.className === 'voice-sample-confirm')[0];
  check(confirmBox && !confirmBox.hidden, 'inline confirmation becomes visible on remove click');
  const cancelBtn = rows[0].all(n => n.classList.contains('voice-sample-confirm-cancel'))[0];
  const confirmBtn = rows[0].all(n => n.classList.contains('voice-sample-confirm-remove'))[0];
  check(confirmBtn && confirmBtn.textContent === copy.ENT_VOICE_REMOVE_LAST_CONFIRM, 'single remaining sample uses the last-sample confirm label');
  await cancelBtn.click();
  check(confirmBox.hidden && !button.hidden && calls.filter(c => c.init.method === 'POST').length === 0, 'canceling hides confirmation and keeps sample');
  await button.click();
  await confirmBtn.click();
  check(!confirmBtn.disabled && section.all(n => n.className==='voice-sample-row').length===1,'failure keeps the sample and makes removal retryable');
  // An appended page must not invalidate removal controls in earlier pages.
  await context.loadVoiceSamples(entity, 1, true);
  fail=false; await confirmBtn.click();
  check(JSON.parse(calls.find(c=>c.init.method==='POST').init.body).key==='selected','only the selected provenance is sent');
  check(section.all(n=>n.className==='voice-sample-row').length===0,'successful removal refreshes the list and count');
  check(section.textContent.includes('(0)'), 'the remaining count is zero');
  check(previewPanel.hidden && previewPanel.children.length===0, 'removing a sample clears the stale merge count and confirmation, requiring a fresh preview');

  // Principal ("You") with zero voiceprints points to the Speakers page instead of showing empty person copy.
  const owner = { id: 'owner', name: 'Owner', type: 'Person', is_principal: true };
  context.currentDetailEntity = owner;
  await context.loadVoiceSamples(owner);
  const speakersLink = section.all(n => n.tagName === 'A').find(a => a.href === '/app/speakers/#your-voice');
  check(Boolean(speakersLink), 'owner entity empty voice section points directly to /app/speakers/#your-voice');
  check(section.textContent.includes(copy.ENT_VOICE_OWNER_NOTICE), 'owner entity shows owner-managed voice notice');

  // Hydrated sample renders play button + spoken quote; removed recording hides audio/quote while keeping remove.
  samples = [
    { key: 'hyd-1', day: '20261112', stream: 'mic', stream_layout: 'named', segment_key: '120000_300', source: 'audio', sentence_id: 2, removed: false, audio_url: '/app/speakers/api/serve_audio/20261112/mic/120000_300/audio.flac', text: 'spoken sample line', offset_s: 1.0, end_s: 3.5, duration_s: 2.5 },
    { key: 'hyd-2', day: '20261113', stream: 'mic', stream_layout: 'named', segment_key: '130000_300', source: 'audio', sentence_id: 3, removed: true, audio_url: null, text: null },
  ];
  context.currentDetailEntity = entity;
  await context.loadVoiceSamples(entity);
  const hydRows = section.all(n => n.className === 'voice-sample-row');
  check(hydRows.length === 2, 'both hydrated rows render');
  check(Boolean(hydRows[0].all(n => n.dataset?.voiceAction === 'play')[0]), 'hydrated sample with audio renders play control');
  check(hydRows[0].textContent.includes('spoken sample line'), 'hydrated sample renders spoken quote');
  check(hydRows[1].all(n => n.dataset?.voiceAction === 'play').length === 0, 'removed recording renders no play control');
  check(hydRows[1].all(n => n.tagName === 'BUTTON').length >= 1, 'removed recording still lets the owner remove its voiceprint');
  return cases;
};

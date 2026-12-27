// Every way in which a pull request or an issue can stand: whose turn it is, its sign, its words, and the part of the list it belongs to.
const ago = (h) => new Date(Date.now() - h * 3600e3).toISOString();
const c = (n, h, title, who) => ({ commit: { oid: String(n).repeat(40), committedDate: ago(h), messageHeadline: title, author: { name: who, user: null } } });
const all = (h, by) => [c(1, 90, 'Start', by), c(2, h + 1, 'Add a quiet time', by), c(3, h, 'Add a test for the edge', by)];
const word = (state, by, n, h) => ({ state, submittedAt: ago(h), author: { login: by }, commit: { oid: String(n).repeat(40) } });
export const states = (edit) => edit((w) => {
  const like = w.pulls.find((p) => p.number === 15), face = (login) => ({ login, avatarUrl: like.author.avatarUrl.replace('piet', login) });
  // The newest commit is the third, and the first and second are older.
  const add = (number, title, by, h, more) => w.pulls.push({ ...structuredClone(like), number, title, still: true, author: face(by), viewerDidAuthor: by === 'ann', headRefOid: '3'.repeat(40), labels: { nodes: [] }, createdAt: ago(h + 90), updatedAt: ago(h), commits: { ...structuredClone(like.commits), totalCount: 3 }, additions: number * 3, deletions: number, url: `https://github.com/ann/tide-clock/pull/${number}`, recent: { nodes: all(h, by) }, log: { nodes: all(h, by) }, ...more });
  const mine = (state, n, h) => ({ viewerLatestReview: word(state, 'ann', n, h), opinions: { nodes: state === 'COMMENTED' ? [] : [word(state, 'ann', n, h)] } });
  const said = (by, h) => ({ thread: { nodes: [{ author: face(by), authorAssociation: 'CONTRIBUTOR', body: 'I think it is right as it is.', bodyHTML: '<p>I think it is right as it is.</p>', createdAt: ago(h), url: 'u' }] } });
  const checked = (state, all) => ({ commits: { totalCount: 3, nodes: [{ commit: { statusCheckRollup: { state } } }] }, last: { nodes: [{ commit: { statusCheckRollup: { contexts: { nodes: all.map(([name, conclusion]) => ({ name, status: conclusion ? 'COMPLETED' : 'IN_PROGRESS', conclusion, detailsUrl: 'https://github.com/ann/tide-clock/actions/runs/7' })) } } } }] } });
  add(31, 'Beep when the water is high', 'joan', 1, { ...mine('CHANGES_REQUESTED', 1, 24), reviews: { nodes: [{ ...word('CHANGES_REQUESTED', 'ann', 1, 24), author: face('ann'), authorAssociation: 'OWNER', body: 'It beeps all night. Please add a quiet time.', bodyHTML: '<p>It beeps all night. Please add a quiet time.</p>', createdAt: ago(24), url: 'r', comments: { nodes: [] } }] } });
  add(32, 'Remember the last harbour', 'willem', 30, mine('CHANGES_REQUESTED', 3, 20));
  add(33, 'Use a bigger font', 'greta', 9, { ...mine('CHANGES_REQUESTED', 3, 8), ...said('greta', 2) });
  add(34, 'Show the moon', 'piet', 3, mine('APPROVED', 2, 40));
  add(35, 'Support a second display', 'joan', 5, { opinions: { nodes: [word('APPROVED', 'zoe', 3, 4)] } });
  add(36, 'Read the settings from a file', 'marlow', 12, { viewerLatestReviewRequest: { id: 'x' }, ...checked('PENDING', [['test', null], ['lint', 'SUCCESS']]) });
  add(37, 'Draw the tide curve', 'ann', 7, { opinions: { nodes: [word('CHANGES_REQUESTED', 'zoe', 3, 6)] } });
  add(38, 'Speak the time aloud', 'ann', 2, { opinions: { nodes: [word('CHANGES_REQUESTED', 'zoe', 2, 26)] } });
  add(39, 'Sketch: a round case', 'willem', 4, { isDraft: true, ...mine('CHANGES_REQUESTED', 2, 26) });
});
export const options = { world: states, watch: 2 };
/** What the open stage shows: each part with its rows and what they say. */
export const seen = `Object.fromEntries([...document.querySelectorAll('.rows .part')].map((s) => [s.ariaLabel ?? '', Object.fromEntries([...s.querySelectorAll('.item')].map((i) => [i.querySelector('.title').innerText, i.querySelector('.how')?.innerText ?? '']))]))`;
/** The numbers next to the stages. */
const numbers = `[...document.querySelectorAll('.stage')].filter((s) => s.querySelector('.num')).map((s) => s.innerText.split(/\\s*\\n\\s*/).join(' ')).join()`;
export default async (t) => {
  await t.sees('Show the moon'); await t.sleep(300);
  t.check('the stages say how many there are', await t.js(numbers) === 'Being reviewed 0,Review queue 0,To review 5,Your decision 0,Delivered 1,Not delivered yet 2,Ready to merge 1,Held up 0,Your own 3,Drafts 1,All open 13', await t.js(numbers));
  const want = {
    'To review': { 'Checks fail': null, 'Still being checked': { 'Read the settings from a file': 'Your review is asked for' }, 'Checks pass': { 'Show the time until high water': '', 'Show the moon': '1 new commit since your review', 'Fix a typo in the README': '' }, 'No checks': { 'Speed up the build': '' } },
    Delivered: { 'Checks pass': { 'Beep when the water is high': 'joan pushed 2 new commits after your request' } },
    'Not delivered yet': { 'Answered, no commits': { 'Use a bigger font': 'greta answered your request' }, 'Nothing new yet': { 'Remember the last harbour': 'You asked for changes 20 hours ago' } },
    'Ready to merge': { '': { 'Support a second display': '' } },
    'Your own': { 'You have to do something': { 'Draw the tide curve': 'zoe asked for changes' }, 'Waiting for others': { 'Speak the time aloud': 'Waiting for zoe to look again' }, Drafts: { 'Draw the dial as SVG': '' } },
    Drafts: { '': { 'Sketch: a round case': '' } },
  };
  const tidy = (x) => JSON.stringify(Object.entries(x).filter(([, v]) => v).map(([k, v]) => [k, Object.entries(v).sort()]).sort());
  for (const [stage, all] of Object.entries(want)) { await t.click(stage, '.stage'); await t.sleep(120); const list = await t.js(seen); await t.shot(`stage-${stage.replaceAll(' ', '-').toLowerCase()}`); t.check(`“${stage}” holds the right ones`, tidy(list) === tidy(all), JSON.stringify(list)); }
  t.check('a draft says when something was pushed', await t.js("document.querySelector('.rows .item').innerText.includes('1 new commit')"));
  await t.click('Held up', '.stage'); await t.sees('Nothing that is approved is held up'); await t.shot('stage-empty');
  await t.click('All open', '.stage'); await t.sleep(200); t.check('all together, by stage and in their order', await t.js("[...document.querySelectorAll('.group h3')].map((x) => x.innerText).join()") === 'To review,Delivered,Not delivered yet,Ready to merge,Your own,Drafts', await t.js("[...document.querySelectorAll('.group h3')].map((x) => x.innerText).join()")); await t.shot('list');

  await t.click('Beep when', '.item .open'); await t.sees('You asked for changes yesterday'); await t.shot('back');
  t.check('the page says it too', await t.js("document.querySelector('.stand b').innerText") === 'joan pushed 2 new commits after your request');
  await t.click('Conversation', '.tabs button'); await t.sees('It beeps all night'); t.check('the newest comes first, with commits between the words', await t.js("[...document.querySelectorAll('.push')].map((x) => x.innerText.includes('Add a test for the edge')).join()") === 'true,false' && await t.js("(() => { const y = (s) => document.querySelector(s).getBoundingClientRect().top; return y('.say') < y('.push') && y('.push') < y('.body article'); })()"), await t.js("document.querySelector('.body').innerText")); await t.shot('talk');
  for (const [x, name] of [['Draw the tide curve', 'own'], ['Support a second', 'merge'], ['round case', 'draft'], ['Draw the dial', 'own-draft'], ['Speak the time', 'waiting']]) { await t.click(x, '.item .open'); await t.until(`document.querySelector('.detail h1')?.innerText.includes(${JSON.stringify(x)})`); await t.shot(`page-${name}`); }

  // What the project's own checks say, in the list, on the page, and in the inbox. It changes without a click.
  const chip = (x) => t.js(`[...document.querySelectorAll('.item')].find((i) => i.innerText.includes(${JSON.stringify(x)}))?.querySelector('.chips')?.innerText ?? ''`);
  t.check('says that something is being checked, that checks pass, and that they fail', (await chip('Read the settings')).includes('1 of 2 checks done') && (await chip('Support a second')).includes('Checks pass') && (await chip('Draw the dial')).includes('Checks fail') && !/Check/.test(await chip('Speed up the build')), await chip('Read the settings'));
  await t.click('Read the settings', '.item .open'); await t.until("document.querySelector('.detail h1')?.innerText.includes('Read the settings')"); await t.click('Conversation', '.tabs button'); await t.click('Being checked', '.by button'); await t.sees('1 still runs, 1 passes'); t.check('and lists the single ones', await t.js("[...document.querySelectorAll('.checks li')].map((x) => x.innerText.replace(/\\s+/g, ' ').trim()).join()") === 'test Being checked,lint Passes', await t.js("document.querySelector('.checks').innerText")); await t.shot('checks');
  t.edit((w) => { const p = w.pulls.find((p) => p.number === 36); p.commits.nodes[0].commit.statusCheckRollup.state = 'SUCCESS'; p.last.nodes[0].commit.statusCheckRollup.contexts.nodes[0].status = 'COMPLETED'; p.last.nodes[0].commit.statusCheckRollup.contexts.nodes[0].conclusion = 'SUCCESS'; });
  await t.until("document.querySelector('.by .chip')?.innerText.includes('Checks pass')"); await t.until("[...document.querySelectorAll('.item')].find((i) => i.innerText.includes('Read the settings')).innerText.includes('Checks pass')"); t.check('and follows them until they are done', true);

  // A part can be folded, stays that way, and the keys pass over it.
  await t.click('Delivered', '.group .fold'); t.check('folds', !(await t.has('Beep when the water is high'))); await t.key('?'); await t.sees('What the signs mean'); await t.shot('legend'); await t.key('Escape'); await t.until("!document.querySelector('.sheet')");
  await t.click('To review', '.group .fold'); await t.restart(); await t.sees('Support a second display'); t.check('and stays folded', !(await t.has('Beep when the water is high'))); await t.key('j'); await t.until("document.querySelector('.detail h1')?.innerText.includes('Remember the last')"); t.check('the keys go on with what is shown', true); await t.click('Delivered', '.group .fold'); await t.click('To review', '.group .fold');

  await t.key('i'); await t.sees('Needs you'); await t.until("document.querySelectorAll('.need').length > 6"); const box = await t.js(seen); await t.shot('inbox'); t.check('with the checks', (await chip('Read the settings')).includes('Checks pass'), await chip('Read the settings'));
  t.check('the inbox says the same', box.Delivered?.['Beep when the water is high'] === 'joan pushed 2 new commits after your request' && box['Answered, no commits']?.['Use a bigger font'] === 'greta answered your request' && box['Fix your pull requests']?.['Draw the tide curve'] === 'zoe asked for changes' && box['Ready to merge']?.['Support a second display'] === 'Approved, ready to merge' && box['To review']?.['Read the settings from a file'] === 'Your review is asked for' && !JSON.stringify(box).includes('Speak the time'), JSON.stringify(box));
  await t.key('2'); await t.click('All open', '.stage'); await t.sees('Clock shows 24:00'); await t.sleep(300); const issues = await t.js(seen); await t.shot('issues'); t.check('issues have parts too', issues['Needs your answer']?.['Clock shows 24:00 instead of 00:00'] === 'piet wrote last' && Object.keys(issues.New ?? {}).length === 4, JSON.stringify(issues));
  await t.key('1'); await t.click('Merged', '.stage'); await t.sees('Show the date'); await t.sleep(200); await t.shot('merged'); await t.click('Show the date', '.item .open'); await t.sees('This is part of main'); await t.shot('page-merged');
};

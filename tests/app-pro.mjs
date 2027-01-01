// PullPatrol Pro: the plans sheet (four plans, what each adds), pairing this computer, the plan card with percentages,
// upgrading through our payment provider, and a review on the included model with its receipt. All against the stand-in gateway.
export const options = { choices: { reviews: 8, agents: 8 }, limit: 260 };
export default async (t) => {
  const dialog = '[aria-label="PullPatrol Pro plans"]';

  // 0. The PullPatrol Pro card sits in the rail above the account. One click leads to the plans, and it can't be closed.
  const promoText = await t.js("document.querySelector('nav > .promo')?.innerText ?? ''");
  const promoShows = await t.js("document.querySelectorAll('.promo').length === 1 && !document.querySelector('.promo button') && document.querySelector('.promo').nextElementSibling.matches('.me, .sign')");
  t.check('the PullPatrol Pro card sits above the account and has no close button', promoShows && promoText.includes('DeepSeek V4.1 Flash 1214 included, about $110+ of AI a month, from $20.') && promoText.includes('See plans'), JSON.stringify({ promoText, promoShows }));
  await t.shot('p0-home');
  await t.size(900, 640); await t.sleep(300); await t.shot('p0-narrow');
  t.check('a narrow window still shows it', await t.js("(() => { const b = document.querySelector('.promo').getBoundingClientRect(); return b.height > 20 && b.width > 20 && b.bottom <= innerHeight; })()"));
  await t.size(1360, 860); await t.sleep(200);

  // 1. Before any plan: the plans sheet, like other AI services.
  await t.click('Settings', 'nav .item'); await t.sees('AI services'); await t.sleep(500);
  const offer = await t.js("document.querySelector('.procard')?.innerText ?? ''");
  t.check('Pro is offered first', offer.includes('PullPatrol Pro') && offer.includes('Included AI from $20 a month') && offer.includes('Subscribe or sign in'), offer);
  await t.shot('p1-offer');

  await t.click('Subscribe or sign in', '.procard button');
  await t.until(`document.querySelectorAll('${dialog} .plan').length === 4`, 15000);
  const plans = await t.js(`[...document.querySelectorAll('${dialog} .plan')].map(e => e.textContent).join(' || ')`);
  t.check('four plans with their prices', ['Starter', 'Pro', 'Max', 'Max X2'].every((n) => plans.includes(n)) && ['$20', '$50', '$100', '$200'].every((p) => plans.includes(p)), plans.slice(0, 200));
  t.check('Pro is marked most popular and every plan offers Get', plans.includes('Most popular') && plans.includes('Get Starter') && plans.includes('Get Pro') && plans.includes('Get Max') && plans.includes('Get Max X2'));
  t.check('each plan lists what it adds', plans.includes('Everything in Free, and:') && plans.includes('1 review + 1 agent at once') && plans.includes('Auto-review on 3 repositories') && plans.includes('DeepSeek V4.1 Flash 1214 included') && plans.includes('Commercial-use licence') && plans.includes('Everything in Starter, and:') && plans.includes('2.6× the AI usage of Starter') && plans.includes('2 reviews + 2 agents at once') && plans.includes('Auto-review on 15 repositories') && plans.includes('Everything in Pro, and:') && plans.includes('Unlimited repositories with auto-review') && plans.includes('Everything in Max, and:') && plans.includes('8 reviews + 8 agents at once') && plans.includes('5 computers'), plans.slice(0, 600));
  t.check('the plans sheet shows no usage money', !plans.includes('left this month') && !plans.includes('% used') && !plans.includes('of $30'));
  await t.shot('p2-plans');

  await t.click('Get Starter', `${dialog} .plan button`);
  await t.until(`document.querySelector('${dialog} .code')?.textContent === 'ABCD-EFGH'`, 10000);
  const waiting = await t.js(`document.querySelector('${dialog} .waiting')?.innerText ?? ''`);
  t.check('the waiting panel names the plan and shows the code', waiting.includes('Starter — $20 a month') && waiting.includes('ABCD-EFGH') && waiting.includes('Waiting for you to finish'), waiting);
  await t.shot('p3-waiting');
  await t.click('Cancel', `${dialog} .waiting button`);
  await t.until(`document.querySelectorAll('${dialog} .plan').length === 4`, 10000);
  await t.js(`document.querySelector('[aria-label="Close plans"]').click()`); await t.sleep(500);

  // 2. Pair this computer with an existing plan.
  await t.click('Settings', 'nav .item'); await t.sees('AI services'); await t.sleep(500);
  await t.click('I use Pro on another device', '.procard button');
  await t.until("document.querySelector('.procard input[aria-label=\"Pairing code\"]')");
  await t.js("document.querySelector('.procard input').focus()");
  await t.type('ABCD-EFGH');
  await t.click('Connect', '.procard .pline .btn');
  await t.until("document.querySelector('.ok')?.innerText.includes('connected to your PullPatrol Pro plan')", 15000);
  t.check('it says this computer is connected', true);

  await t.until("document.querySelectorAll('.procard .pbar').length === 3", 15000);
  const card = await t.js("document.querySelector('.procard').innerText");
  t.check('plan card shows tier and usage as percentages, without money', card.includes('PullPatrol Pro · Pro') && card.includes('% used') && !card.includes('$') && !card.includes('left this month'), card);
  const bars = await t.js("[...document.querySelectorAll('.procard .pbar')].map(e => e.innerText).join(' | ')");
  t.check('three bars are shown as percentages', bars.includes('5 hours') && bars.includes('Week') && bars.includes('Month') && bars.includes('3% used') && bars.includes('4% used'), bars);
  t.check('the plan limits are shown', card.includes('Renews') && card.includes('2 reviews + 2 agents at once') && card.includes('15 auto-review repositories') && card.includes('2 computers'), card);
  t.check('the PullPatrol Pro line goes away once a plan is connected', !(await t.js("!!document.querySelector('nav > .promo')")));
  await t.shot('p4-plan');

  await t.click('Add a device', '.procard button');
  await t.until("document.querySelector('.procard .ok')?.innerText.includes('On the other computer')", 10000);
  t.check('Add a device shows a pairing code', /[A-Z2-9]{4}-[A-Z2-9]{4}/.test(await t.js("document.querySelector('.procard .ok')?.innerText ?? ''")));

  // The plan's parallel limit clamps the reviews and agents that may run at once.
  await t.click('Reviews and agents', '.set nav button'); await t.sleep(500);
  const nums = await t.js("[...document.querySelectorAll('.set input[type=number]')].map(e => e.value).join(',')");
  t.check('reviews and agents are clamped to the plan', nums === '2,2', nums);
  const hint = await t.js("document.querySelector('.set .now')?.innerText ?? ''");
  t.check('the limit is explained', hint.includes('Your PullPatrol Pro plan runs up to 2 reviews and 2 agents at once'), hint);

  // 3. On a plan, the sheet marks it and sends upgrades and downgrades to the billing portal.
  await t.click('AI', '.set nav button'); await t.sleep(500);
  await t.click('Upgrade', '.procard button');
  await t.until(`document.querySelectorAll('${dialog} .plan').length === 4`, 15000);
  const cur = await t.js(`[...document.querySelectorAll('${dialog} .plan')].map(e => [e.getAttribute('aria-label'), e.querySelector('button').textContent.trim(), e.querySelector('button').disabled])`);
  t.check('the current plan is marked and cannot be picked again', JSON.stringify(cur.find((x) => x[0] === 'Pro plan')) === JSON.stringify(['Pro plan', 'Current plan', true]) && JSON.stringify(cur.find((x) => x[0] === 'Max plan')) === JSON.stringify(['Max plan', 'Upgrade to Max', false]) && JSON.stringify(cur.find((x) => x[0] === 'Starter plan')) === JSON.stringify(['Starter plan', 'Switch to Starter', false]), JSON.stringify(cur));
  await t.click('Upgrade to Max', `${dialog} .plan button`);
  await t.until(`document.querySelector('${dialog} .banner')?.innerText.includes('The billing portal opens in your browser — choose Max there to switch')`, 10000);
  const up = await t.js(`document.querySelector('${dialog} .banner')?.innerText ?? ''`);
  t.check('an upgrade opens the billing portal to switch to Max', up.includes('choose Max there to switch') && up.includes('updates as soon as you do'), up);
  await t.shot('p5-upgrade');
  await t.click('Switch to Starter', `${dialog} .plan button`);
  await t.until(`document.querySelector('${dialog} .banner')?.innerText.includes('takes effect at the end of the period')`, 10000);
  t.check('a downgrade opens the billing portal to switch to Starter and waits for the period end', (await t.js(`document.querySelector('${dialog} .banner')?.innerText ?? ''`)).includes('A switch to a lower plan takes effect at the end of the period you already paid for.'));
  await t.js(`document.querySelector('[aria-label="Close plans"]').click()`); await t.sleep(500);

  // 4. The Costs page shows the plan card, and the money counter is only for one's own services.
  await t.click('Settings', 'nav .item'); await t.sees('AI services'); await t.sleep(400);
  await t.click('Costs', '.set nav button'); await t.sleep(600);
  const money = await t.js("document.querySelector('.set .now')?.innerText ?? ''");
  t.check('the Costs page shows the plan card without money', money.includes('PullPatrol Pro · Pro') && money.includes('% used') && !money.split('What your own services cost')[0].includes('$'), money.slice(0, 400));
  t.check('the money counter waits for own services', money.includes('What your own services cost') && money.includes('Nothing yet on your own services') && !money.includes('Today'), money.slice(0, 600));
  await t.shot('p6-costs');

  // 5. Choose the included model for everything: reviews use it from now on.
  await t.click('AI', '.set nav button'); await t.sleep(500);
  await t.click('Model:', '.set .pick'); await t.sleep(200);
  const offered = await t.js("document.querySelector('.menu')?.innerText ?? ''");
  t.check('the picker marks Pro models as included', offered.includes('included') && offered.includes('below list'), offered.slice(0, 300));
  await t.click('included', '.menu button'); await t.sleep(300);
  const pick = await t.js("[...document.querySelectorAll('.set .pick')].map(b => b.getAttribute('aria-label')).join(' | ')");
  t.check('the Pro model can be chosen for everything', pick.includes('DeepSeek V4.1 Flash 1214'), pick);

  await t.key('Escape'); await t.sleep(400);
  await t.click('Show the time until', '.item .open'); await t.sees('What the author says');
  await t.key('r'); await t.sees('The AI would ask for changes', 90000); await t.sleep(500);
  const foot = await t.js("document.querySelector('.foot')?.innerText ?? ''");
  t.check('the review shows its Pro receipt without money', foot.includes('Included in PullPatrol Pro') && !foot.includes('$') && !foot.includes('under 1 cent') && !foot.includes('left this month'), foot);
  t.check('the review ran on the included model', foot.includes('deepseek/deepseek-v4.1-flash-1214'), foot);
  await t.shot('p7-receipt');
};

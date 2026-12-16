import { expect, test } from '@playwright/test';
import { HUB_ORIGIN } from '../../synthetic/access';
import { installSyntheticHub } from '../../synthetic/synthetic-hub';
import { DEVICE_IDS } from '../screens';

const drives = [
  { name: 'nvme0n1', kind: 'NVME', sizeBytes: 10000, mounted: true, mounts: [{path: '/', percent: 80, sizeBytes: 10000, usedBytes: 8000}] },
  { name: 'sda', kind: 'HDD', sizeBytes: 10000, mounted: true, mounts: [{path: '/mnt/media', percent: 41}] },
];

test.beforeEach(async ({ context, page }) => {
  const hub = await installSyntheticHub(context, {
    fixtures: (loaded) => ({
      ...loaded,
      extensionsOn: ['projects'],
      devices: loaded.devices.map(device => ({ ...device, storage: { drives, report: { sampledAt:'2026-12-16T00:00:00Z',dockerMount:'/',folders:[{id:'cache',path:'/cache',mount:'/',bytes:3000}] } } })),
    }),
  });
  await hub.signIn();
  await page.setViewportSize({ width: 1440, height: 940 });
});

test('MET-003: a keyboard pin carries the device and time to the full log', async ({ page }) => {
  await page.goto(`${HUB_ORIGIN}/devices/${DEVICE_IDS.gpuBox}`);
  await page.getByRole('slider', { name: 'Inspect resource history' }).press('ArrowLeft');
  await page.getByRole('link', { name: 'View logs' }).click();
  await expect(page.getByRole('button', { name: /Clear interval/ })).toBeVisible();
  expect(new URL(page.url()).searchParams.get('device')).toBe(DEVICE_IDS.gpuBox);
});

test('MET-029: changing mounts clears the previous capacity when only percent is known', async ({ page }) => {
  await page.goto(`${HUB_ORIGIN}/devices/${DEVICE_IDS.gpuBox}`);
  await page.getByRole('button', { name: /Explore storage/ }).click();
  await expect(page.getByRole('group', { name: 'Space allocation' })).toBeVisible();
  await expect(page.getByRole('button', { name: '/cache', exact:true })).toBeVisible();
  await expect(page.getByText('Docker data mount · /')).toBeVisible();
  await page.getByRole('button', { name: /sda .*media/ }).click();
  await expect(page.getByText(/Capacity breakdown unavailable/)).toBeVisible();
  await expect(page.getByRole('group', { name: 'Space allocation' })).toHaveCount(0);
});

test('PRO-001: the grid opens History and Back restores the chosen layout', async ({ page }) => {
  await page.goto(`${HUB_ORIGIN}/projects`);
  await page.getByRole('link', { name: 'anima', exact: true }).first().click();
  await expect(page).toHaveURL(/projects\/anima\?tab=history/);
  await page.goBack();
  await expect(page.getByRole('link', { name: 'anima', exact: true }).first()).toBeVisible();
});

test('LOG-009: selecting a loaded event opens its details and pauses follow', async ({ page }) => {
  await page.goto(`${HUB_ORIGIN}/logs`);
  await page.getByRole('button', { name: 'Sign-in refused' }).first().click();
  await expect(page.locator('aside strong', { hasText: 'Sign-in refused' })).toBeVisible();
  await expect(page.getByRole('button', { name: /Paused/ })).toBeVisible();
});

test('UI-009: the Storage panel and capacity table fit a narrow device', async ({ page }) => {
  await page.setViewportSize({ width: 430, height: 850 });
  await page.goto(`${HUB_ORIGIN}/devices/${DEVICE_IDS.gpuBox}?tab=storage`);
  await expect(page.getByRole('group', { name: 'Space allocation' })).toBeVisible();
  expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(430);
});

test('LOG-009: complete totals drive interval selection independently of the row limit',async ({page}) => {
  const start='2026-12-10T00:00:00.000Z';
  const end='2026-12-10T01:00:00.000Z';
  await page.route('**/graphql',async route => {
    const body = route.request().postDataJSON() as { query?:string };
    if (!body.query?.includes('query IntervalCounts')) return route.fallback();
    await route.fulfill({json:{data:{events:{timeline:[{start,end,error:510,warning:5,info:1}]}}}});
  });
  await page.goto(HUB_ORIGIN+'/logs');
  await expect(page.getByText('516 events')).toBeVisible();
  const interval = page.waitForRequest(request => request.url().endsWith('/graphql') && request.postData()?.includes(end) === true);
  await page.getByRole('button',{name:/510 errors/}).click();
  expect((await interval).postDataJSON()).toMatchObject({variables:{filter:{since:start,until:end}}});
});

test('PRJ-031: daily totals and a selected commit patch are independent of list paging', async ({page}) => {
  const sha = 'abc12345'.repeat(5);
  const now = Date.now();
  const read = {at:new Date(now).toISOString(),stale:false,problem:null};
  const days = Array.from({length:28},(_,i) => ({date:new Date(now-(27-i)*86400000).toISOString().slice(0,10),count:i===27?152:0}));
  const pageInfo = {hasNextPage:false,endCursor:null};
  const repository = {id:'repo',access:'READY',fullName:'example/anima',url:'https://github.com/example/anima',defaultBranch:'main',leftOut:false,gone:false,preview:null};
  const project = {id:'project',slug:'anima',name:'anima',repositories:[repository],resources:[],syncedAt:read.at};
  const node = {sha,parents:[],authorName:'Ada',authorLogin:'ada',title:'Update chart',committedAt:read.at,url:repository.url,message:null,checks:null};
  let reads = 0;
  await page.route('**/graphql',async route => {
    const {query} = route.request().postDataJSON() as {query:string};
    const reply = (data:unknown) => route.fulfill({json:{data}});
    if (query.includes('query ProjectActivity')) {
      const row = {activity:{days,partial:false},read,pageInfo:{hasNextPage:true},edges:[]};
      return reply({a:row,b:row,c:row,d:row});
    }
    if (/query Project(Plain|Access|Preview)?\(/.test(query)) return reply({project});
    if (query.includes('query ForgeDiff')) {
      reads++;
      const diff = {read,truncated:false,files:[{path:'chart.ts',status:'modified',additions:1,deletions:0,patch:'+const value = 1;',truncated:true}]};
      return reply({commits:{edges:[{node:{sha,diff}}]}});
    }
    if (/query ForgeCommits?/.test(query)) return reply({commits:{edges:[{node}],pageInfo,read}});
    return route.fallback();
  });
  await page.goto(HUB_ORIGIN+'/projects');
  await expect(page.getByText(/152 commits/).first()).toBeVisible();
  await page.getByRole('link',{name:'anima',exact:true}).first().click();
  const pick = page.getByRole('button',{name:/abc1234/}).first();
  await expect(pick).toBeVisible();
  expect(reads).toBe(0);
  await pick.click();
  await page.getByText(/chart.ts · modified/).click();
  await expect(page.getByText('+const value = 1;')).toBeVisible();
  await expect(page.getByText(/Excerpt only/)).toBeVisible();
  expect(reads).toBe(1);
});

test('MET-037: choose discovered folders, pause and restore automatic measurement across reloads', async ({page}) => {
  let selection: string[] | null = null;
  await page.route('**/graphql', async route => {
    const body = route.request().postDataJSON() as {query?:string; variables:{deviceId:string;folderIds:string[]|null}};
    if (body.query?.includes('mutation SaveStorageFolders')) {
      expect(body.variables.deviceId).toBe(DEVICE_IDS.gpuBox);
      selection = body.variables.folderIds;
      return route.fulfill({json:{data:{setStorageFolders:true}}});
    }
    if (!body.query?.includes('query DeviceStorageReport')) return route.fallback();
    return route.fulfill({json:{data:{device:{storage:{folderIds:selection,savedFolderIds:selection === null ? null : ['a'],folderPaths:['/cache'],report:selection?.length === 0 ? null : {
      sampledAt:'2026-12-16T00:00:00Z',dockerMount:null,
      folders:[{id:'a',path:'/cache',mount:'/',bytes:3000},{id:'b',path:'/srv',mount:'/',bytes:500}],
    }}}}}});
  });
  await page.goto(`${HUB_ORIGIN}/devices/${DEVICE_IDS.gpuBox}?tab=storage`);
  const panel=page.getByRole('region',{name:'Storage folders'});
  const edit=panel.getByRole('button',{name:'Edit folders'});
  await expect(panel).toContainText('Automatic');
  await edit.click();
  await panel.getByLabel('/srv').uncheck();
  await panel.getByRole('button',{name:'Save selection'}).click();
  await expect(panel).toContainText('1 selected');
  expect(selection).toEqual(['a']);
  await page.reload();
  await expect(panel).toContainText('1 selected');
  await edit.click();
  await panel.getByRole('button',{name:'Pause measurements'}).click();
  await expect(panel).toContainText('Paused');
  expect(selection).toEqual([]);
  await page.reload();
  await expect(panel).toContainText('Paused');
  await edit.click();
  await expect(panel.getByLabel('/cache')).toBeChecked();
  await panel.getByRole('button',{name:'Cancel'}).click();
  await panel.getByRole('button',{name:'Resume measurements'}).click();
  await expect(panel).toContainText('1 selected');
  expect(selection).toEqual(['a']);
  await edit.click();
  await panel.getByRole('button',{name:'Use automatic'}).click();
  await expect(panel).toContainText('Automatic');
  expect(selection).toBeNull();
});

test('MET-037: browse nested device folders and save a custom ID without its ancestor', async ({ page }) => {
  let saved: string[] | null = null;
  await page.route('**/graphql', async route => {
    const body = route.request().postDataJSON() as {query?:string; variables:{id:string; parent:string|null; folderIds:string[]}};
    if (body.query?.includes('mutation SaveStorageFolders')) {
      saved = body.variables.folderIds;
      return route.fulfill({json:{data:{setStorageFolders:true}}});
    }
    if (body.query?.includes('query DeviceStorageReport')) {
      return route.fulfill({json:{data:{device:{storage:{folderIds:saved,report:{
        sampledAt:'2026-12-16T00:00:00Z',dockerMount:null,folders:[{id:'cache',path:'/cache',mount:'/',bytes:3000}],
      }}}}}});
    }
    if (!body.query?.includes('query BrowseStorageFolders')) return route.fallback();
    expect(body.variables.id).toBe(DEVICE_IDS.gpuBox);
    const root = body.variables.parent === null;
    if (!root) expect(body.variables.parent).toBe('cache');
    const storageDirectory = root
      ? {path:'/',more:false,children:[{id:'cache',path:'/cache'}]}
      : {path:'/cache',more:false,children:[{id:'builds',path:'/cache/my builds'}]};
    return route.fulfill({json:{data:{device:{storageDirectory}}}});
  });
  await page.goto(`${HUB_ORIGIN}/devices/${DEVICE_IDS.gpuBox}?tab=storage`);
  const panel = page.getByRole('region',{name:'Storage folders'});
  await panel.getByRole('button',{name:'Edit folders'}).click();
  await panel.getByRole('button',{name:'Browse folders'}).click();
  await panel.getByRole('button',{name:'Open /cache'}).click();
  await panel.getByRole('button',{name:'Add /cache/my builds'}).click();
  await expect(panel.getByText(/this replaces/)).toBeVisible();
  await expect(panel.getByLabel('/cache',{exact:true})).not.toBeChecked();
  await panel.getByRole('button',{name:'Root'}).click();
  await panel.getByRole('button',{name:'Save selection'}).click();
  await expect(panel).toContainText('1 selected');
  expect(saved).toEqual(['builds']);
});

test('LOG-009: CSV follows cursors to the end of the frozen filter',async ({page}) => {
  const bounds:string[] = [];
  await page.route('**/graphql',async route => {
    const body = route.request().postDataJSON() as {query?:string; variables:{filter?:{until?:string};after?:string}};
    const until = body.variables?.filter?.until;
    if (!body.query?.includes('query Events(') || !until) return route.fallback();
    bounds.push(until);
    const more = !body.variables.after;
    const node = {id:more?'first':'last',at:until,severity:'INFO',source:'DEVICE',message:'Status',deviceId:null,deviceName:null};
    await route.fulfill({json:{data:{events:{edges:[{node}],pageInfo:{hasNextPage:more,endCursor:more?'next':null}}}}});
  });
  await page.goto(HUB_ORIGIN+'/logs');
  const saved = page.waitForEvent('download');
  await page.getByRole('button',{name:/Export filtered events/}).click();
  const download = await saved;
  expect(download.suggestedFilename()).toBe('events.csv');
  expect(bounds).toHaveLength(2);
  expect(bounds[0]).toBe(bounds[1]);
});

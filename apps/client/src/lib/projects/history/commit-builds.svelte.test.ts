import { expect, it, vi } from 'vitest';
import { fakeHub } from '$lib/devices/hub.fixture';
import { sourceBuildApi } from '../builds/api';
import { ProjectBuildList } from '../builds/list.svelte';

const project = { id: 'sample-project' };
const job = 'sample-job';
const commit = 'ab'.repeat(20);
const desktopJob = {
  id: job, type: 'build', state: 'QUEUED', attempt: 0, deviceId: null, placement: 'No Mac that takes native jobs asked for work',
  reason: null, createdAt: '2026-12-06T10:00:00Z',
  build: { recipe: 'desktop_release', commit, target: 'darwin-universal', version: '0.9.0' },
};

it('WS-09 searches older project jobs for this exact repository and commit',async () => {
  const api = sourceBuildApi(fakeHub().hub);
  const listing = vi.spyOn(api,'list');
  const row = {...desktopJob,claimedAt:null,endedAt:null,state:'QUEUED' as const,projectId:project.id,repository:'sample/app'};
  listing.mockResolvedValueOnce({ok:true,value:{jobs:{nodes:[],pageInfo:{hasNextPage:true,endCursor:'older'}}}});
  listing.mockResolvedValueOnce({ok:true,value:{jobs:{nodes:[row,{...row,id:'other',repository:'wrong'}],
    pageInfo:{hasNextPage:false,endCursor:null}}}});
  const list = new ProjectBuildList(api,project.id,{fullName:'sample/app',sha:commit});
  await list.refresh();
  expect(listing).toHaveBeenLastCalledWith(project.id,'older');
  expect(list.builds.map(item=>item.id)).toEqual([job]);
});

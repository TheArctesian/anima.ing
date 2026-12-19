import { expect, it } from 'vitest';
import { dailyActivity } from './api';
import { historyLanes } from '../history/lanes';

it('PRO-071: count full SHAs once per repository in 28 UTC days and disclose a truncated history', () => {
  const at = '2026-02-28T12:00:00Z';
  const edge = (sha: string, committedAt: string) => ({node:{sha,committedAt}});
  const recent = edge('a'.repeat(40),at);
  const page = { activity:null, edges:[recent,recent], pageInfo:{hasNextPage:true},read:{stale:false,at} };
  const result = dailyActivity([page,{...page,edges:[recent,edge('b','2026-02-01T00:00:00Z'),edge('c','2026-01-31T23:59:59Z')]}],Date.parse(at));
  expect(result.days[0]).toEqual({date:'2026-02-01',count:1});
  expect(result.days.at(-1)?.count).toBe(2);
  expect(result.total).toBe(3);
  expect(result.partial).toBe(true);
});

it('PRJ-031: a merge keeps its second lane through the other parent until both lines join', () => {
  const [merge,left,right,root] = historyLanes([
    {sha:'m',parents:['a','b']},{sha:'a',parents:['c']},{sha:'b',parents:['c']},{sha:'c',parents:[]},
  ]);
  expect(merge?.parents).toEqual([left?.lane,right?.lane]);
  expect(left?.through).toContain(right?.lane);
  expect(right?.parents).toEqual([root?.lane]);
  expect(root?.parents).toEqual([]);
});

it('PRO-071: complete daily totals are independent of commit pagination', () => {
  const at = '2026-02-28T12:00:00Z';
  const days = Array.from({length:28},(_,i) => ({date:new Date(Date.UTC(2026,1,i+1)).toISOString().slice(0,10),count:i===27?152:0}));
  const page = {activity:{days,partial:false},edges:[],pageInfo:{hasNextPage:true},read:{stale:false,at}};
  expect(dailyActivity([page], Date.parse(at))).toMatchObject({total:152,partial:false});
});

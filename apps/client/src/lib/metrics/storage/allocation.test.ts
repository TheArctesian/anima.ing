import { expect, it } from 'vitest';
import { allocation } from './api';

it('MET-037: isolates mount usage and preserves unclassified and unknown space', () => {
  const report = {sampledAt:'2026-12-16T00:00:00Z',dockerMount:'/data',folders:[
    {id:'example',path:'/cache',mount:'/',bytes:40},{id:'example',path:'/missing',mount:null,bytes:null},{id:'example',path:'/data/cache',mount:'/data',bytes:20},
  ]};
  expect(allocation('/',60,100,report).map(p => [p.label,p.bytes])).toEqual([['/cache',40],['Unclassified',20],['Free',40]]);
  expect(allocation('/',30,100,report).map(p => p.label)).toEqual(['Used','Free']);
});

it('MET-037: matches Windows drive letters and Mac data volumes', () => {
  const report = {sampledAt:'2026-12-16T00:00:00Z',dockerMount:null,folders:[
    {id:'a',path:'/C:/Users',mount:'/C:',bytes:30},
    {id:'b',path:'/Users',mount:'/System/Volumes/Data',bytes:50},
  ]};
  expect(allocation('C:\\',60,100,report)[0]?.bytes).toBe(30);
  expect(allocation('/System/Volumes/Data',60,100,report)[0]?.bytes).toBe(50);
});

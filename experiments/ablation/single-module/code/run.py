"""Run from any directory with Python 3.12 on this 24-logical-CPU Windows host."""
import os, csv, ctypes, datetime, sys, time, subprocess, threading, traceback, msvcrt
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
os.chdir(Path(__file__).resolve().parents[1])
K=ctypes.WinDLL('kernel32',use_last_error=True)
modes=['original','sparse','auction','heap','prune']
images=['wisetree','blackhole','cat','colorful']
cpus=[0,2,4,6,8,10,12,14,16,18,20,22]
lock=threading.Lock()
def now(): return datetime.datetime.now().astimezone().isoformat(timespec='seconds')
def record(msg):
    with lock: print(now(),msg,flush=True)
def run_one(n,i,r,m,cpu,seq):
    folder=Path(f'{n}x{n}/raw')
    folder.mkdir(parents=True,exist_ok=True)
    path=folder/f'{i}_{m}_{r}.csv'
    if path.exists():return
    start=now()
    p=subprocess.Popen(['runtime/ablate.exe',str(n),i,m],stdout=subprocess.PIPE,stderr=subprocess.PIPE,text=True)
    h=ctypes.c_void_p(int(p._handle))
    if not K.SetProcessAffinityMask(h,ctypes.c_size_t(1<<cpu)):
        p.terminate()
        raise ctypes.WinError(ctypes.get_last_error())
    record(f'start {path} cpu={cpu} pid={p.pid}')
    out,err=p.communicate()
    if p.returncode: raise RuntimeError((path,err,p.returncode))
    times=[ctypes.c_int64() for k in range(4)]
    if not K.GetProcessTimes(h,*(ctypes.byref(t) for t in times)):raise ctypes.WinError(ctypes.get_last_error())
    cpu_s=(times[2].value+times[3].value)/1e7
    ns,score=map(int,out.strip().split(','))
    assert ns>0 and score>=0
    data=dict(size=n,source=i,target='manba.jpg',slider=13,p=int(13*128/n),repeat=r,order=seq,mode=m,
              elapsed_ns=ns,elapsed_s=ns/1e9,score=score,permutation='OK',cpu=cpu,process_cpu_s=cpu_s,start=start,end=now())
    tmp=path.with_suffix('.tmp')
    with tmp.open('w',newline='') as f:
        writer=csv.DictWriter(f,list(data))
        writer.writeheader()
        writer.writerow(data)
    tmp.replace(path)
    record(f'done {path} {ns/1e9:.5f}s score={score}')
def lane(k):
    try:
        i=images[k%4]
        r=k//4+1
        for n in [64,128]:
            offset=(k%4+2*(r-1))%5
            for j in range(5):
                run_one(n,i,r,modes[(offset+j)%5],cpus[k],j+1)
    except Exception:
        traceback.print_exc()
        raise
def main():
    with open('runtime/run.lock','a+b') as mutex:
        mutex.seek(0)
        msvcrt.locking(mutex.fileno(),msvcrt.LK_NBLCK,1)
        record(f'runner pid={os.getpid()}')
        with ThreadPoolExecutor(len(cpus)) as pool:
            jobs=[pool.submit(lane,k) for k in range(len(cpus))]
            while True:
                done=all(job.done() for job in jobs)
                n=len(list(Path('.').glob('*x*/raw/*.csv')))
                if done:break
                time.sleep(10)
        for job in jobs:job.result()
        assert n==120
        record('finished all 120 trials')
if __name__=='__main__':main()

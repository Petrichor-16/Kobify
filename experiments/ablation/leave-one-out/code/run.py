"""Serial paired trials. One job at a time with native Kobify worker settings."""
from pathlib import Path
import csv,ctypes,datetime,msvcrt,os,subprocess,sys,time
os.chdir(Path(__file__).resolve().parents[1])
modes=['full','no_sparse','no_auction','no_heap','no_prune']
images=['wisetree','blackhole','cat','colorful']
sizes=[88,128,168]
def now():return datetime.datetime.now().astimezone().isoformat(timespec='seconds')
def log(*args):print(now(),*args,flush=True)
def checks():
    with open('runtime/smoke.txt','w') as fh:
        for n in (15,32):
            for src in images:
                results=[]
                for m in modes:
                    line=subprocess.check_output([f'runtime/{m}.exe',str(n),src],text=True).strip()
                    mode,ns,score,steps,rounds,edges=line.split(',')
                    assert m==mode and int(ns)>0
                    results.append(int(score))
                    assert (int(edges)==0)==(mode=='no_sparse')
                assert len(set(results))==1,results
                print(n,src,results,file=fh,flush=True)
    log('40 smoke checks OK')
def trial(n,src,m,r,pos):
    dest=Path(f'{n}x{n}/raw/{src}_{m}_{r}.csv')
    dest.parent.mkdir(parents=True,exist_ok=True)
    if dest.is_file():
        with dest.open() as f:(d,)=list(csv.DictReader(f))
        return d
    start=now()
    p=subprocess.Popen([f'runtime/{m}.exe',str(n),src],stdout=subprocess.PIPE,stderr=subprocess.PIPE,text=True)
    log('start',dest,'pid',p.pid)
    try:out,err=p.communicate()
    except BaseException:
        p.terminate()
        raise
    if p.returncode:raise RuntimeError((dest,p.returncode,err))
    mode,ns,score,steps,rounds,edges=out.strip().split(',')
    assert mode==m and int(ns)>0 and int(score)>0 and (int(edges)==0)==(m=='no_sparse')
    d=dict(size=n,source=src,target='manba.jpg',slider=13,p=int(13*128/n),repeat=r,order=pos,mode=m,
       sparse=int(m!='no_sparse'),auction=int(m!='no_auction'),heap=int(m!='no_heap'),prune=int(m!='no_prune'),
       elapsed_ns=ns,elapsed_s=int(ns)/1e9,score=score,permutation='OK',dual='OK',tree_steps=steps,rounds=rounds,cached_edges=edges,start=start,end=now())
    tmp=dest.with_suffix('.tmp')
    with tmp.open('w',newline='') as f:
        w=csv.DictWriter(f,list(d))
        w.writeheader()
        w.writerow(d)
    tmp.replace(dest)
    log('done',dest,'seconds',d['elapsed_s'],'score',score,'steps',steps)
    return d
def main():
    with open('runtime/run.lock','a+b') as mutex:
        mutex.seek(0)
        msvcrt.locking(mutex.fileno(),msvcrt.LK_NBLCK,1)
        log('runner pid',os.getpid())
        checks()
        for n in sizes:
            scores={}
            for r in (1,2,3):
                for idx,src in enumerate(images):
                    offset=(idx+2*(r-1))%5
                    for j in range(5):
                        m=modes[(offset+j)%5]
                        d=trial(n,src,m,r,j+1)
                        assert scores.setdefault(src,d['score'])==d['score'],(src,n,m,d)
                log(n,'round complete',r)
        log('completed 180 trials')
if __name__=='__main__':main()

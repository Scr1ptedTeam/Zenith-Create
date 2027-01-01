"""Compare Rust outputs with actual Create 6.0.10 methods read from the pinned Java checkout.
Mth dependencies below are standalone float math shims. This does not start NeoForge."""
import pathlib, subprocess, tempfile, os, struct, re
root=pathlib.Path(__file__).resolve().parent
src=root/'reference/src/main/java/com/simibubi/create/content/kinetics'
kin=root/'mod/src/kinetics'
def method(file, name):
    s=(src/(file+'.java')).read_text(encoding="utf-8")
    a=re.search(r'(?:public|protected) (?:static )?(?:float|int) '+name+r'\(',s).start()
    n=0
    for i in range(s.index('{',a),len(s)):
        if s[i]=='{': n+=1
        if s[i]=='}': n-=1
        if not n: return s[a:i+1]
    raise ValueError(name)
def fragment(file,first,last):
    s=(src/(file+'.java')).read_text(encoding="utf-8")
    a=s.index(first)
    return s[a:s.index(last,a)+len(last)]
fly_tick=fragment('flywheel/FlywheelBlockEntity','float targetSpeed =','angle %= 360;')
fly_frame=fragment('flywheel/FlywheelRenderer','float speed = be.visualSpeed','float angle = be.angle + speed * partialTicks;')
crank=(src/'crank/HandCrankBlockEntity.java').read_text(encoding="utf-8")
tick=crank[crank.index("float actualAngularSpeed ="):crank.index("independentAngle += chasingAngularVelocity;")+len("independentAngle += chasingAngularVelocity;")]
assert 'mod_version = 6.0.10' in (root/'reference/gradle.properties').read_text()
java="""import java.io.*;
class Ref{
 static class Mth{
 static float lerp(float t,float a,float b){return a+t*(b-a);}
 static float clamp(float x,float low,float high){return Math.max(low,Math.min(x,high));}
 static double clamp(double x,double low,double high){return Math.max(low,Math.min(x,high));}
 static int clamp(int x,int low,int high){return Math.max(low,Math.min(x,high));}
 static float cos(float a){return (float)Math.sin(((int)(a*10430.378F+16384F)&65535)*Math.PI*2/65536);}
 }
 static class KineticBlockEntity {""" + method('base/KineticBlockEntity','convertToAngular') + """}
 boolean running;
 int runningTicks,prevRunningTicks;
 final int CYCLE=240;
 float rpm, independentAngle,chasingAngularVelocity;
 Ref specifics=this;
 float getSpeed(){return rpm;}
 float getKineticSpeed(){return rpm;}
 void tick(){""" + tick + """}
 """+method('crank/HandCrankBlockEntity','getIndependentAngle')+method('press/PressingBehaviour','getRunningTickSpeed')+method('press/PressingBehaviour','getRenderedHeadOffset')+method('millstone/MillstoneBlockEntity','getProcessingSpeed')+"""
 class Mixer{"""+method('mixer/MechanicalMixerBlockEntity','getRenderedHeadOffset')+method('mixer/MechanicalMixerBlockEntity','getRenderedHeadRotationSpeed')+"""}
 class Speed {
    float prev,now,target;
    void updateChaseTarget(float v){target=v;}
    void tickChaser(){prev=now;double diff=(double)target-now;now=Math.abs(diff)<1e-5?target:(float)(now+diff/64.);}
    float getValue(){return now;}
    float getValue(float partial){return (float)(prev+(double)partial*((double)now-prev));}
 }
 class Fly {
    Speed visualSpeed=new Speed();
    float angle;
    void tick(){"""+fly_tick+"""}
    float render(float partialTicks){Fly be=this;"""+fly_frame+"""return angle;}
 }
 enum State {WAITING, EXPANDING, RETRACTING, DUMPING}
 enum PartialModel {POINT, PUNCH, HOLD}
 static class AllPartialModels{
    static final PartialModel DEPLOYER_HAND_POINTING=PartialModel.POINT, DEPLOYER_HAND_HOLDING=PartialModel.HOLD;
 }
 class Hand{
    boolean fistBump;
    State state;
    int timer;
    float reach;
    Speed animatedOffset=new Speed();
    boolean isVirtual(){return false;}
    PartialModel pose;
    PartialModel getHandPose(){return pose;}
    """+method('deployer/DeployerBlockEntity','getTimerSpeed')+method('deployer/DeployerBlockEntity','getHandOffset')+"""
 }
 public static void main(String[] args)throws Exception{
 Ref r=new Ref(); Mixer m=r.new Mixer();
 DataOutputStream out=new DataOutputStream(new BufferedOutputStream(System.out));
 for(int i=-2048;i<=2048;i++){
   r.rpm=i*.5f;
   out.writeInt(r.getRunningTickSpeed());out.writeInt(r.getProcessingSpeed());
 }
 for(int z=0;z<2;z++){
   r.running=z==1;
   for(int t=0;t<=256;t++)for(int frac=0;frac<=16;frac++){
     r.runningTicks=t==120?-120:t;r.prevRunningTicks=Math.max(0,t-17);
     out.writeFloat(r.getRenderedHeadOffset(frac/16f));
   }
   for(int t=0;t<=40;t++)for(int frac=0;frac<=16;frac++){
     r.runningTicks=t;r.rpm=-32;
     out.writeFloat(m.getRenderedHeadOffset(frac/16f));
     out.writeFloat(m.getRenderedHeadRotationSpeed(frac/16f));
   }
 }
 for(float rpm:new float[]{32,0,-32,128,-16,0}){
  r.rpm=rpm;
  for(int n=0;n<45;n++){r.tick();for(int f=0;f<=16;f++)out.writeFloat(r.getIndependentAngle(f/16f));}
 }
 Fly wheel = r.new Fly();
 for(float rpm:new float[]{32,0,-32,128,-16,0,1.5f,-3.25f,0}){
   r.rpm=rpm;
   for(int n=0;n<1152;n++){
     wheel.tick();
     for(int f=0;f<=16;f++)out.writeFloat(wheel.render(f/16f));
   }
 }
 Hand hand=r.new Hand();
 for(float rpm:new float[]{0,0.5f,32,-32,128,-16,256,512}){
   r.rpm=rpm;
   out.writeInt(hand.getTimerSpeed());
   for(State s:State.values())for(PartialModel p:PartialModel.values())for(boolean bump:new boolean[]{false,true})
    for(float reach:new float[]{.5f,.8125f,1.25f})for(int timer=-8;timer<1100;timer+=29){
       hand.state=s;hand.pose=p;hand.fistBump=bump;hand.reach=reach;hand.timer=timer;
       for(int f=0;f<=16;f++)out.writeFloat(hand.getHandOffset(f/16f));
    }
 }
 out.flush();
 }
}"""
rs="""use create_kinetics::{press,neoforge::*,rules::{mixer,millstone}};
use std::io::Write;
fn main(){
 let mut buf=Vec::new();
 for i in -2048..=2048{
   let rpm=i as f32*0.5;
   buf.extend(press::progress_per_tick(rpm).to_be_bytes());buf.extend(millstone::processing_speed(rpm).to_be_bytes());
 }
 for run in [false,true]{
   for t in 0..=256 {for f in 0..=16{
     buf.extend(press_head(run,(t-17).max(0),if t==120{-120}else{t},f as f32/16.).to_be_bytes());
   }}
   for t in 0..=40{for f in 0..=16{
     buf.extend(mixer::head_offset(run,t,f as f32/16.).to_be_bytes());
     buf.extend(mixer::head_rotation_speed(run,t,-32.).to_be_bytes());
   }}
 }
 let mut handle=CrankMotion::default();
 for rpm in [32.,0.,-32.,128.,-16.,0.]{for _ in 0..45{
   handle.tick(rpm);
   for f in 0..=16{buf.extend(handle.independent_angle(f as f32/16.).to_be_bytes());}
 }}
 let mut wheel=FlywheelMotion::default();
 for rpm in [32.,0.,-32.,128.,-16.,0.,1.5,-3.25,0.]{
   for _ in 0..1152{
     wheel.tick(rpm);
     for f in 0..=16{ buf.extend(wheel.angle(f as f32/16.).to_be_bytes()); }
   }
 }
 use create_kinetics::rules::deployer::*;
 for rpm in [0.,0.5,32.,-32.,128.,-16.,256.,512.]{
   buf.extend(timer_speed(rpm).to_be_bytes());
   for s in [State::Waiting,State::Expanding,State::Retracting,State::Dumping]{
    for p in [Pose::Pointing,Pose::Punching,Pose::Holding]{for bump in [false,true]{
     for reach in [0.5,0.8125,1.25]{for timer in (-8..1100).step_by(29){
       for f in 0..=16{
         let left=timer as f32 - f as f32/16. * timer_speed(rpm) as f32;
         buf.extend(hand_offset(s,left,bump,reach,p).to_be_bytes());
       }
     }}
    }}
   }
 }
 std::io::stdout().write_all(&buf).unwrap();
}"""
with tempfile.TemporaryDirectory() as td:
    d=pathlib.Path(td)
    (d/'Ref.java').write_text(java,encoding="utf-8")
    (d/'candidate.rs').write_text(rs,encoding="utf-8")
    env=dict(os.environ,CARGO_PROFILE_DEV_DEBUG='0',CARGO_INCREMENTAL='0')
    import json
    report=subprocess.check_output(['cargo','build','--offline','--message-format=json'],cwd=kin,env=dict(env,CARGO_TARGET_DIR=str(root/'target'/'parity')))
    lib=next(f for l in report.splitlines() for f in json.loads(l).get('filenames',[]) if f.endswith('.rlib') and 'libcreate_kinetics' in f)
    subprocess.run(['rustc','--edition=2024','candidate.rs','--extern','create_kinetics='+lib,'-o','candidate.exe'],check=True,cwd=d)
    a=subprocess.check_output(['java','Ref.java'],cwd=d)
    b=subprocess.check_output([d/'candidate.exe'],cwd=d)
    assert len(a)==len(b) and a
    diff=[i//4 for i in range(0,len(a),4) if a[i:i+4]!=b[i:i+4]]
    print(len(a)//4,'32-bit values checked,',len(diff),'mismatches',diff[:5])
    if diff: raise SystemExit(1)

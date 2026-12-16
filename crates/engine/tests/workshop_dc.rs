use engine::workshop::{*, dc::*, model::*, profile as p};

fn model(nodes: &[u32], resistors: &[(u32,u32,u32,f64)], sources: &[(u32,u32,u32,f64,f64)]) -> ValidatedModel {
    let heat_to=HeatTo::Body(BodyId::new(0));
    WorkshopModel {
        nodes:nodes.iter().copied().map(NodeId::new).collect(),
        resistors:resistors.iter().map(|&(id,a,b,r)|Resistor {id:BranchId::new(id),a:NodeId::new(a),b:NodeId::new(b),resistance:Resistance::new(r).unwrap(),heat_to}).collect(),
        sources:sources.iter().map(|&(id,a,b,e,r)|Source {id:BranchId::new(id),a:NodeId::new(a),b:NodeId::new(b),emf:Voltage::new(e).unwrap(),internal_resistance:Resistance::new(r).unwrap(),supply:Supply::External,heat_to}).collect(),
        bodies:vec![Body {id:BodyId::new(0),capacity:HeatCapacity::new(100.0).unwrap(),initial_temperature:AbsoluteTemperature::new(300.0).unwrap()}],
        reservoirs:vec![],thermal_links:vec![],reductions:vec![],
    }.validate(vec![StepRequest {duration:Duration::new(10.0).unwrap(),repeat:1}]).unwrap()
}

fn close(actual:f64, expected:f64, absolute:f64) {
    assert!((actual-expected).abs()<=absolute+p::REL_TOLERANCE*expected.abs(), "{actual} != {expected}");
}

fn branch(report:&DcReport,id:u32)->&BranchResult {
    report.branches.iter().find(|r|r.id==BranchId::new(id)).unwrap()
}

fn voltage(report:&DcReport,id:u32)->f64 {
    report.nodes.iter().find(|r|r.id==NodeId::new(id)).unwrap().potential.get()
}

fn verify(report:&DcReport) {
    for node in &report.nodes {
        assert!(node.kcl.residual.abs()<=p::ABS_CURRENT+p::REL_TOLERANCE*node.kcl.scale);
        let mut current=0.0;
        for b in &report.branches {
            let i=if b.emf.is_some(){-b.current.get()}else{b.current.get()};
            if b.a==node.id {current+=i;}
            if b.b==node.id {current-=i;}
        }
        assert!(current.abs()<=p::ABS_CURRENT+p::REL_TOLERANCE*node.kcl.scale);
    }
    for c in &report.components {
        assert!(c.power_balance.residual.abs()<=p::ABS_POWER+p::REL_TOLERANCE*c.power_balance.scale);
        if let Some(d)=c.linear {
            assert!(d.condition_estimate<=p::CONDITION_LIMIT);
            assert!(d.componentwise_error<=p::BACKWARD_ERROR);
            assert!(d.normwise_error<=p::BACKWARD_ERROR);
            assert!(d.condition_estimate*d.normwise_error<=p::CONDITION_ERROR_PRODUCT);
            assert!(d.refinements<=p::MAX_REFINEMENTS);
        }
    }
    close(report.emf_power.get(),report.internal_loss.get()+report.load_loss.get(),p::ABS_POWER);
    // Independent terminal form of Tellegen: signed sum of v * i_out.
    // The production audit instead uses the physical emf and I^2 R losses.
    let mut terminal_sum=0.0;
    let mut terminal_scale=0.0;
    for b in &report.branches {
        let term=b.voltage.get()*b.current.get()*if b.emf.is_some(){-1.0}else{1.0};
        terminal_sum+=term;
        terminal_scale+=term.abs();
    }
    assert!(terminal_sum.abs()<=p::ABS_POWER+p::REL_TOLERANCE*terminal_scale);
    assert!(report.power_balance.residual.abs()<=p::ABS_POWER+p::REL_TOLERANCE*report.power_balance.scale);
    assert!(report.budget.compile_operations<=p::OPERATIONS);
    assert!(report.budget.solve_operations<=p::OPERATIONS);
    assert!(report.budget.working_bytes<=p::WORKING_BYTES);
}

#[test]
fn w1_t01_dc_and_cached_repeat() {
    let m=model(&[0,1],&[(10,1,0,5.0)],&[(11,1,0,12.0,1.0)]);
    let state=m.initial_state().clone();
    let dc=CompiledDc::compile(&m).unwrap();
    let r=dc.solve_initial().unwrap();
    verify(&r);
    close(voltage(&r,1),10.0,p::ABS_VOLTAGE);
    close(branch(&r,10).current.get(),2.0,p::ABS_CURRENT);
    close(branch(&r,11).current.get(),2.0,p::ABS_CURRENT);
    close(r.emf_power.get(),24.0,p::ABS_POWER);
    close(r.internal_loss.get(),4.0,p::ABS_POWER);
    close(r.load_loss.get(),20.0,p::ABS_POWER);
    assert_eq!(dc.budget().factorizations,1);
    assert_eq!(dc.solve_initial().unwrap(),r);
    assert_eq!(m.initial_state(),&state);
}

#[test]
fn w1_t03_series_parallel() {
    for (m,losses) in [
        (model(&[0,1,2],&[(10,1,2,2.0),(12,2,0,3.0)],&[(11,1,0,12.0,1.0)]),[8.0,12.0]),
        (model(&[0,1],&[(10,1,0,10.0),(12,1,0,10.0)],&[(11,1,0,12.0,1.0)]),[10.0,10.0]),
    ] {
        let r=CompiledDc::compile(&m).unwrap().solve_initial().unwrap();
        verify(&r);
        close(voltage(&r,1),10.0,p::ABS_VOLTAGE);
        close(branch(&r,11).current.get(),2.0,p::ABS_CURRENT);
        close(r.load_loss.get(),20.0,p::ABS_POWER);
        close(branch(&r,10).dissipated.get(),losses[0],p::ABS_POWER);
        close(branch(&r,12).dissipated.get(),losses[1],p::ABS_POWER);
    }
}

#[test]
fn w1_t04_t05_zero_floating_isolated_and_invalid() {
    let m=model(&[0,1,2,3,4,5,6],&[(10,1,0,5.0),(20,4,3,5.0),(30,5,6,10.0)],&[(11,1,0,0.0,1.0),(21,4,3,12.0,1.0)]);
    let r=CompiledDc::compile(&m).unwrap().solve_initial().unwrap();
    verify(&r);
    assert_eq!(r.components.len(),4);
    for id in [0,1,2,3,5,6] {close(voltage(&r,id),0.0,p::ABS_VOLTAGE);}
    close(voltage(&r,4),10.0,p::ABS_VOLTAGE);
    assert_eq!(branch(&r,10).dissipated.get(),0.0);
    assert_eq!(branch(&r,30).current.get(),0.0);
    assert!(Resistance::new(0.0).is_err());
    assert!(Resistance::new(-1.0).is_err());
    assert!(Resistance::new(f64::NAN).is_err());
    assert!(Voltage::new(f64::INFINITY).is_err());
    let mut invalid=m.model().clone();
    invalid.resistors[0].resistance=Resistance::new(p::RESISTANCE.0/2.0).unwrap();
    assert!(invalid.validate(m.steps().to_vec()).is_err());
}

#[test]
fn w1_t07_t08_open_and_self_loop() {
    let m=model(&[0,1,2],&[(20,2,2,5.0)],&[(11,1,0,12.0,1.0),(12,2,2,12.0,1.0)]);
    let r=CompiledDc::compile(&m).unwrap().solve_initial().unwrap();
    verify(&r);
    close(voltage(&r,1),12.0,p::ABS_VOLTAGE);
    close(branch(&r,11).current.get(),0.0,p::ABS_CURRENT);
    close(branch(&r,11).emf_power.get(),0.0,p::ABS_POWER);
    close(branch(&r,11).dissipated.get(),0.0,p::ABS_POWER);
    close(branch(&r,12).voltage.get(),0.0,p::ABS_VOLTAGE);
    close(branch(&r,12).current.get(),12.0,p::ABS_CURRENT);
    close(branch(&r,12).dissipated.get(),144.0,p::ABS_POWER);
    close(r.emf_power.get(),144.0,p::ABS_POWER);
    assert_eq!(branch(&r,20).dissipated.get(),0.0);
}

#[test]
fn w1_v19_order_reference_and_condition_refusal() {
    let m=model(&[0,1,2],&[(10,1,2,2.0),(12,2,0,3.0)],&[(11,1,0,12.0,1.0)]);
    let r=CompiledDc::compile(&m).unwrap().solve_initial().unwrap();
    let same=model(&[2,1,0],&[(12,2,0,3.0),(10,1,2,2.0)],&[(11,1,0,12.0,1.0)]);
    assert_eq!(r,CompiledDc::compile(&same).unwrap().solve_initial().unwrap());
    // Relabel original node 1 as the minimum ID, forcing a different reference.
    let shifted=model(&[9,0,2],&[(10,0,2,2.0),(12,2,9,3.0)],&[(11,0,9,12.0,1.0)]);
    let other=CompiledDc::compile(&shifted).unwrap().solve_initial().unwrap();
    verify(&other);
    close(voltage(&other,9),-10.0,p::ABS_VOLTAGE);
    for id in [10,11,12] {
        close(branch(&other,id).current.get(),branch(&r,id).current.get(),p::ABS_CURRENT);
        close(branch(&other,id).voltage.get(),branch(&r,id).voltage.get(),p::ABS_VOLTAGE);
        close(branch(&other,id).dissipated.get(),branch(&r,id).dissipated.get(),p::ABS_POWER);
    }
    // A weak grounding link to a tightly coupled pair: scaled matrix
    // has eigenvalues approximately 1 +/- 1/(1+1e-14).
    let bad=model(&[0,1,2],&[(10,1,2,1e-5),(12,2,0,1e9)],&[]);
    let before=bad.initial_state().clone();
    let err=CompiledDc::compile(&bad).unwrap_err();
    match err {
        DcError::IllConditioned{estimate}=>assert!(estimate>p::CONDITION_LIMIT),
        DcError::NonPositivePivot{value,..}=>assert!(value<=0.0),
        other=>panic!("unexpected error: {other:?}"),
    }
    assert_eq!(bad.initial_state(),&before);
}

#[test]
fn w1a_signed_source_and_zero_store_static() {
    let m=model(&[0,1],&[],&[(10,1,0,12.0,1.0),(11,1,0,6.0,2.0)]);
    let r=CompiledDc::compile(&m).unwrap().solve_initial().unwrap();
    verify(&r);
    close(voltage(&r,1),10.0,p::ABS_VOLTAGE);
    close(branch(&r,10).current.get(),2.0,p::ABS_CURRENT);
    close(branch(&r,11).current.get(),-2.0,p::ABS_CURRENT);
    close(branch(&r,11).emf_power.get(),-12.0,p::ABS_POWER);
    close(branch(&r,11).dissipated.get(),8.0,p::ABS_POWER);
    let mut model=m.model().clone();
    model.sources[1].supply=Supply::Finite(Energy::new(0.0).unwrap());
    let m=model.validate(m.steps().to_vec()).unwrap();
    let r=CompiledDc::compile(&m).unwrap().solve_initial().unwrap();
    verify(&r);
    close(voltage(&r,1),8.0,p::ABS_VOLTAGE);
    assert_eq!(branch(&r,11).emf.unwrap().get(),0.0);
    close(branch(&r,11).current.get(),-4.0,p::ABS_CURRENT);
}

#[test]
fn w1a_p01_maximum_component_and_empty() {
    let empty=model(&[],&[],&[]);
    let r=CompiledDc::compile(&empty).unwrap().solve_initial().unwrap();
    verify(&r);
    assert!(r.nodes.is_empty());
    let nodes:Vec<_>=(0..128).collect();
    let resistors:Vec<_>=(1..128).map(|id|(id,id,0,1.0)).collect();
    let m=model(&nodes,&resistors,&[(1000,1,0,12.0,1.0)]);
    let r=CompiledDc::compile(&m).unwrap().solve_initial().unwrap();
    verify(&r);
    assert_eq!(r.nodes.len(),128);
    close(voltage(&r,1),6.0,p::ABS_VOLTAGE);
}

#[test]
fn w1_v19_condition_warning_and_pivot_fixture() {
    // Measured scaled condition, not inferred solely from R spread.
    let m=model(&[0,1,2],&[(10,1,2,1.0),(12,2,0,1e9)],&[]);
    let r=CompiledDc::compile(&m).unwrap().solve_initial().unwrap();
    verify(&r);
    let d=r.components[0].linear.unwrap();
    assert!(d.condition_warning);
    assert!(d.condition_estimate>p::CONDITION_WARNING && d.condition_estimate<=p::CONDITION_LIMIT);
    assert!(r.nodes.iter().all(|n|n.potential.get()==0.0));
}

#[test]
fn w1a_rejects_output_power_cap() {
    // Thevenin short circuits are real self-loop branch losses.
    // Each individual branch is legal, but aggregate power exceeds P01.
    let sources:Vec<_>=(0..32).map(|id|(id,0,0,1e4,1e-6)).collect();
    let m=model(&[0],&[],&sources);
    let before=m.initial_state().clone();
    assert_eq!(CompiledDc::compile(&m).unwrap().solve_initial().unwrap_err(),DcError::OutputRange("power"));
    assert_eq!(m.initial_state(),&before);
}

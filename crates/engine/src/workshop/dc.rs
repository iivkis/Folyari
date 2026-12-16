//! W1a: static DC solution of the original resistive network.
//! Currents for resistors point a -> b; source currents point b -> a.
//! Compilation caches the component factors. Solving does not advance state.
use super::{*, dense::{Factor, Sum}, model::{Supply, ValidatedModel}, profile as p};
use std::collections::BTreeMap;

pub use super::dense::LinearDiagnostics;

#[derive(Debug, Clone, PartialEq)]
pub enum DcError {
    BudgetExceeded(&'static str),
    NonFinite(&'static str),
    NonPositivePivot { index: usize, value: f64 },
    IllConditioned { estimate: f64 },
    BackwardError { componentwise: f64, normwise: f64, condition: f64 },
    OutputRange(&'static str),
    Kcl { node: NodeId, residual: f64, scale: f64 },
    PowerBalance { reference: Option<NodeId>, residual: f64, scale: f64 },
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Balance { pub residual: f64, pub scale: f64 }

#[derive(Debug, Clone, PartialEq)]
pub struct NodeResult {
    pub id: NodeId,
    pub reference: NodeId,
    pub potential: Voltage,
    pub kcl: Balance,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BranchResult {
    pub id: BranchId,
    pub a: NodeId,
    pub b: NodeId,
    pub voltage: Voltage,
    pub current: Current,
    pub emf: Option<Voltage>,
    pub emf_power: Power,
    pub dissipated: Power,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ComponentResult {
    pub reference: NodeId,
    pub nodes: usize,
    pub linear: Option<LinearDiagnostics>,
    pub power_balance: Balance,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DcBudget {
    /// Conservative preflight upper bounds, not measured CPU instructions or RSS.
    pub compile_operations: u64,
    pub solve_operations: u64,
    pub working_bytes: usize,
    pub factorizations: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DcReport {
    pub nodes: Vec<NodeResult>,
    pub branches: Vec<BranchResult>,
    pub components: Vec<ComponentResult>,
    pub emf_power: Power,
    pub internal_loss: Power,
    pub load_loss: Power,
    pub power_balance: Balance,
    pub budget: DcBudget,
}

#[derive(Debug, Clone, Copy)]
struct Branch { id: BranchId, a: usize, b: usize, resistance: f64, source: Option<usize> }

#[derive(Debug)]
struct Component { members: Vec<usize>, factor: Option<Factor> }

#[derive(Debug)]
pub struct CompiledDc<'a> {
    model: &'a ValidatedModel,
    branches: Vec<Branch>,
    components: Vec<Component>,
    component_of: Vec<usize>,
    local_of: Vec<usize>,
    budget: DcBudget,
}

fn root(parent: &[usize], mut i: usize) -> usize {
    while parent[i] != i { i = parent[i]; }
    i
}

fn checked_ops(total: u64, add: u64) -> Result<u64, DcError> {
    let n = total.checked_add(add).ok_or(DcError::BudgetExceeded("operations"))?;
    if n > p::OPERATIONS { Err(DcError::BudgetExceeded("operations")) } else { Ok(n) }
}

fn checked_bytes(total: usize, add: usize) -> Result<usize, DcError> {
    let n = total.checked_add(add).ok_or(DcError::BudgetExceeded("working bytes"))?;
    if n > p::WORKING_BYTES { Err(DcError::BudgetExceeded("working bytes")) } else { Ok(n) }
}

fn bound(value: f64, max: f64, label: &'static str) -> Result<f64, DcError> {
    if !value.is_finite() { Err(DcError::NonFinite(label)) }
    else if value.abs() > max { Err(DcError::OutputRange(label)) }
    else { Ok(value) }
}

fn power(v: f64) -> Result<Power, DcError> {
    Power::new(bound(v, p::SOLVED_POWER, "power")?).map_err(|_| DcError::NonFinite("power"))
}

fn total_power(v: f64) -> Result<Power, DcError> {
    Power::new(v).map_err(|_| DcError::NonFinite("total power"))
}

fn within(b: Balance, absolute: f64) -> bool {
    b.residual.is_finite() && b.scale.is_finite() && b.residual.abs() <= absolute+p::REL_TOLERANCE*b.scale
}

#[derive(Default, Clone, Copy)]
struct Audit { net: Sum, scale: Sum }

impl Audit {
    fn add(&mut self, value: f64) { self.net.add(value); self.scale.add(value.abs()); }
    fn result(self) -> Balance { Balance { residual: self.net.get(), scale: self.scale.get() } }
}

impl<'a> CompiledDc<'a> {
    pub fn compile(model: &'a ValidatedModel) -> Result<Self, DcError> {
        let m = model.model();
        let node_count = m.nodes.len();
        let branch_count = m.resistors.len()+m.sources.len();
        // These bounded linear allocations precede matrix allocation.
        let lookup: BTreeMap<_,_> = m.nodes.iter().enumerate().map(|(i,id)| (*id,i)).collect();
        let mut branches = Vec::with_capacity(branch_count);
        for r in &m.resistors {
            branches.push(Branch { id:r.id, a:lookup[&r.a], b:lookup[&r.b], resistance:r.resistance.get(), source:None });
        }
        for (i,s) in m.sources.iter().enumerate() {
            branches.push(Branch { id:s.id, a:lookup[&s.a], b:lookup[&s.b], resistance:s.internal_resistance.get(), source:Some(i) });
        }
        branches.sort_unstable_by_key(|b| b.id);
        let mut parent: Vec<_> = (0..node_count).collect();
        for b in &branches {
            let a = root(&parent,b.a);
            let z = root(&parent,b.b);
            parent[a.max(z)] = a.min(z);
        }
        let mut groups = BTreeMap::<usize,Vec<usize>>::new();
        for i in 0..node_count { groups.entry(root(&parent,i)).or_default().push(i); }

        // All counts are bounded by validated P01 input. Explicit checked
        // arithmetic also guards composition and future changes of the caps.
        let linear = (node_count as u64).checked_add(branch_count as u64).ok_or(DcError::BudgetExceeded("operations"))?;
        let mut compile_operations = checked_ops(0, linear.checked_mul(2048).ok_or(DcError::BudgetExceeded("operations"))?)?;
        let mut solve_operations = checked_ops(0, linear.checked_mul(2048).ok_or(DcError::BudgetExceeded("operations"))?)?;
        // Account for bounded topology/index/audit buffers as well as dense workspaces.
        let mut working_bytes = checked_bytes(0, (linear as usize).checked_mul(512).ok_or(DcError::BudgetExceeded("working bytes"))?)?;
        for members in groups.values() {
            let n = members.len()-1;
            if n > p::MAX_COMPONENT_UNKNOWNS { return Err(DcError::BudgetExceeded("component")); }
            let square = n.checked_mul(n).ok_or(DcError::BudgetExceeded("matrix size"))?;
            let cube = (square as u64).checked_mul(n as u64).ok_or(DcError::BudgetExceeded("operations"))?;
            // Includes compensated sums, n inverse-column solves, factorization,
            // scaling, and matrix assembly. Solve reserves two refinements.
            compile_operations = checked_ops(compile_operations, cube.checked_mul(40).ok_or(DcError::BudgetExceeded("operations"))?)?;
            compile_operations = checked_ops(compile_operations, (square as u64).checked_mul(64).ok_or(DcError::BudgetExceeded("operations"))?)?;
            solve_operations = checked_ops(solve_operations, (square as u64).checked_mul(160).ok_or(DcError::BudgetExceeded("operations"))?)?;
            let matrix_bytes = square.checked_mul(48).ok_or(DcError::BudgetExceeded("working bytes"))?;
            let vector_bytes = n.checked_mul(256).ok_or(DcError::BudgetExceeded("working bytes"))?;
            working_bytes = checked_bytes(checked_bytes(working_bytes,matrix_bytes)?,vector_bytes)?;
        }

        let mut component_of = vec![0;node_count];
        let mut local_of = vec![0;node_count];
        let mut components = Vec::with_capacity(groups.len());
        let mut factorizations = 0;
        for members in groups.into_values() {
            let index = components.len();
            for (j,&i) in members.iter().enumerate() { component_of[i]=index; local_of[i]=j; }
            let n = members.len()-1;
            let factor = if n == 0 { None } else {
                let mut entries = vec![Sum::default();n*n];
                for b in branches.iter().filter(|b| component_of[b.a]==index && component_of[b.b]==index) {
                    if b.a == b.b { continue; }
                    // component_of entries for future groups are not initialized yet;
                    // membership is explicit and avoids including any other group.
                    if members.binary_search(&b.a).is_err() || members.binary_search(&b.b).is_err() { continue; }
                    let a = local_of[b.a];
                    let z = local_of[b.b];
                    let g = b.resistance.recip();
                    if a>0 { entries[(a-1)*n+a-1].add(g); }
                    if z>0 { entries[(z-1)*n+z-1].add(g); }
                    if a>0 && z>0 {
                        entries[(a-1)*n+z-1].add(-g);
                        entries[(z-1)*n+a-1].add(-g);
                    }
                }
                let matrix = entries.into_iter().map(Sum::get).collect();
                factorizations += 1;
                Some(Factor::new(matrix,n)?)
            };
            components.push(Component {members,factor});
        }
        Ok(Self { model,branches,components,component_of,local_of,budget:DcBudget {
            compile_operations,solve_operations,working_bytes,factorizations } })
    }

    pub const fn budget(&self) -> DcBudget { self.budget }

    /// The original full network is always solved. Reduction plans are not
    /// executed in W1a; the CLI labels the report explicitly as full-network.
    pub fn solve_initial(&self) -> Result<DcReport, DcError> {
        let model=self.model.model();
        let state=self.model.initial_state();
        let emfs: Vec<f64> = model.sources.iter().map(|s| match s.supply {
            Supply::External => s.emf.get(),
            Supply::Finite(_) if state.source_energy()[&s.id].get()>0.0 => s.emf.get(),
            Supply::Finite(_) => 0.0,
        }).collect();

        let mut potentials=vec![0.0;model.nodes.len()];
        let mut diagnostics=Vec::with_capacity(self.components.len());
        for (index,c) in self.components.iter().enumerate() {
            if let Some(factor)=&c.factor {
                let mut rhs=vec![Sum::default();c.members.len()-1];
                for b in self.branches.iter().filter(|b| self.component_of[b.a]==index) {
                    if b.a==b.b {continue;}
                    if let Some(s)=b.source {
                        let j=emfs[s]/b.resistance;
                        let a=self.local_of[b.a]; let z=self.local_of[b.b];
                        if a>0 {rhs[a-1].add(j);}
                        if z>0 {rhs[z-1].add(-j);}
                    }
                }
                let rhs:Vec<_>=rhs.into_iter().map(Sum::get).collect();
                let (values,diag)=factor.solve(&rhs)?;
                for (&i,value) in c.members[1..].iter().zip(values) {
                    potentials[i]=bound(value,p::SOLVED_VOLTAGE,"potential")?;
                }
                diagnostics.push(Some(diag));
            } else { diagnostics.push(None); }
        }

        let mut kcl=vec![Audit::default();model.nodes.len()];
        let mut balances=vec![Audit::default();self.components.len()];
        let mut global=Audit::default();
        let (mut emf_total,mut int_total,mut load_total)=(Sum::default(),Sum::default(),Sum::default());
        let mut branches=Vec::with_capacity(self.branches.len());
        for b in &self.branches {
            let v=bound(potentials[b.a]-potentials[b.b],p::SOLVED_VOLTAGE,"branch voltage")?;
            let emf=b.source.map(|i|emfs[i]);
            let i=bound(match emf {Some(e)=>(e-v)/b.resistance,None=>v/b.resistance},p::SOLVED_CURRENT,"current")?;
            let pe=power(emf.unwrap_or(0.0)*i)?;
            let loss=power((i*i)*b.resistance)?;
            let outgoing=if emf.is_some() {-i} else {i};
            // Self-loops have exactly zero incidence, including in the KCL scale.
            if b.a!=b.b {kcl[b.a].add(outgoing);kcl[b.b].add(-outgoing);}
            let audit=&mut balances[self.component_of[b.a]];
            if emf.is_some() {
                emf_total.add(pe.get());int_total.add(loss.get());
                audit.add(pe.get());global.add(pe.get());
            } else { load_total.add(loss.get()); }
            audit.add(-loss.get());global.add(-loss.get());
            branches.push(BranchResult { id:b.id,a:model.nodes[b.a],b:model.nodes[b.b],
                voltage:Voltage::new(v).map_err(|_|DcError::NonFinite("voltage"))?,
                current:Current::new(i).map_err(|_|DcError::NonFinite("current"))?,
                emf:emf.map(|e|Voltage::new(e).expect("validated emf")),emf_power:pe,dissipated:loss });
        }
        let mut nodes=Vec::with_capacity(model.nodes.len());
        for (i,&id) in model.nodes.iter().enumerate() {
            let balance=kcl[i].result();
            if !within(balance,p::ABS_CURRENT) { return Err(DcError::Kcl {node:id,residual:balance.residual,scale:balance.scale}); }
            nodes.push(NodeResult {id,reference:model.nodes[self.components[self.component_of[i]].members[0]],
                potential:Voltage::new(potentials[i]).map_err(|_|DcError::NonFinite("potential"))?,kcl:balance});
        }
        let mut components=Vec::with_capacity(self.components.len());
        for (index,c) in self.components.iter().enumerate() {
            let balance=balances[index].result();
            let reference=model.nodes[c.members[0]];
            if !within(balance,p::ABS_POWER) {return Err(DcError::PowerBalance {reference:Some(reference),residual:balance.residual,scale:balance.scale});}
            components.push(ComponentResult {reference,nodes:c.members.len(),linear:diagnostics[index],power_balance:balance});
        }
        let balance=global.result();
        if !within(balance,p::ABS_POWER) {return Err(DcError::PowerBalance {reference:None,residual:balance.residual,scale:balance.scale});}
        Ok(DcReport {nodes,branches,components,emf_power:total_power(emf_total.get())?,
            internal_loss:total_power(int_total.get())?,load_loss:total_power(load_total.get())?,
            power_balance:balance,budget:self.budget})
    }
}

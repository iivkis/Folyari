//! Small, bounded SPD factorization for the P01 DC experiment.
//! No external linear-algebra dependency; not a general matrix package.
use super::{dc::DcError, profile as p};

#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Sum { sum: f64, correction: f64 }

impl Sum {
    pub(super) fn add(&mut self, value: f64) {
        let next = self.sum + value;
        self.correction += if self.sum.abs() >= value.abs() {
            (self.sum - next) + value
        } else {
            (value - next) + self.sum
        };
        self.sum = next;
    }
    pub(super) fn get(self) -> f64 { self.sum + self.correction }
}

pub(super) fn sum(values: impl IntoIterator<Item = f64>) -> f64 {
    let mut result = Sum::default();
    for x in values { result.add(x); }
    result.get()
}

#[derive(Debug)]
pub(super) struct Factor {
    n: usize,
    scaled: Vec<f64>,
    lower: Vec<f64>,
    scale: Vec<f64>,
    pub(super) condition: f64,
    norm: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LinearDiagnostics {
    pub condition_estimate: f64,
    pub componentwise_error: f64,
    pub normwise_error: f64,
    pub refinements: usize,
    pub condition_warning: bool,
}

fn finite(value: f64) -> Result<f64, DcError> {
    if value.is_finite() { Ok(value) } else { Err(DcError::NonFinite("linear algebra")) }
}

fn max_abs(values: &[f64]) -> f64 {
    values.iter().map(|x| x.abs()).fold(0.0, f64::max)
}

fn ratio(numerator: f64, denominator: f64) -> Result<f64, DcError> {
    if denominator == 0.0 {
        return if numerator == 0.0 { Ok(0.0) } else { Err(DcError::NonFinite("backward error denominator")) };
    }
    finite(numerator / denominator)
}

impl Factor {
    pub(super) fn new(matrix: Vec<f64>, n: usize) -> Result<Self, DcError> {
        debug_assert!(n > 0 && matrix.len() == n * n);
        let mut scale = Vec::with_capacity(n);
        for i in 0..n {
            let d = matrix[i*n+i];
            if !d.is_finite() || d <= 0.0 { return Err(DcError::NonPositivePivot { index: i, value: d }); }
            scale.push(finite(d.sqrt().recip())?);
        }
        let mut scaled = matrix;
        for i in 0..n {
            for j in 0..=i {
                let v = finite((scaled[i*n+j] * scale[i]) * scale[j])?;
                scaled[i*n+j] = v;
                scaled[j*n+i] = v;
            }
        }
        let mut norm: f64 = 0.0;
        for row in scaled.chunks_exact(n) {
            norm = norm.max(finite(sum(row.iter().map(|x| x.abs())))?);
        }
        let mut lower = vec![0.0; n*n];
        for i in 0..n {
            for j in 0..=i {
                let dot = sum((0..j).map(|k| lower[i*n+k]*lower[j*n+k]));
                let value = finite(scaled[i*n+j] - dot)?;
                if i == j {
                    if value <= 0.0 { return Err(DcError::NonPositivePivot { index: i, value }); }
                    lower[i*n+j] = finite(value.sqrt())?;
                } else {
                    lower[i*n+j] = finite(value/lower[j*n+j])?;
                }
            }
        }
        let mut factor = Self { n, scaled, lower, scale, condition: 0.0, norm };
        // Compute inverse infinity norm by solving one unit RHS at a time.
        // The inverse itself is never allocated.
        let mut row_sums = vec![Sum::default(); n];
        let mut rhs = vec![0.0; n];
        for i in 0..n {
            rhs[i] = 1.0;
            let col = factor.substitute(&rhs)?;
            for (row, value) in row_sums.iter_mut().zip(col) { row.add(value.abs()); }
            rhs[i] = 0.0;
        }
        let mut inverse_norm: f64 = 0.0;
        for row in row_sums {
            inverse_norm = inverse_norm.max(finite(row.get())?);
        }
        factor.condition = finite(norm*inverse_norm)?;
        if factor.condition > p::CONDITION_LIMIT {
            return Err(DcError::IllConditioned { estimate: factor.condition });
        }
        Ok(factor)
    }

    fn substitute(&self, rhs: &[f64]) -> Result<Vec<f64>, DcError> {
        let n = self.n;
        let mut x = vec![0.0; n];
        for i in 0..n {
            let dot = sum((0..i).map(|j| self.lower[i*n+j]*x[j]));
            x[i] = finite((rhs[i]-dot)/self.lower[i*n+i])?;
        }
        for i in (0..n).rev() {
            let dot = sum((i+1..n).map(|j| self.lower[j*n+i]*x[j]));
            x[i] = finite((x[i]-dot)/self.lower[i*n+i])?;
        }
        Ok(x)
    }

    fn residual(&self, rhs: &[f64], x: &[f64]) -> Result<(Vec<f64>, f64, f64), DcError> {
        let n = self.n;
        let mut r = Vec::with_capacity(n);
        let mut componentwise: f64 = 0.0;
        for (i, &bi) in rhs.iter().enumerate() {
            let row = &self.scaled[i*n..(i+1)*n];
            let ax = sum(row.iter().zip(x).map(|(a,b)| a*b));
            let ri = finite(bi-ax)?;
            let denom = finite(bi.abs()+sum(row.iter().zip(x).map(|(a,b)| (a*b).abs())))?;
            componentwise = componentwise.max(ratio(ri.abs(), denom)?);
            r.push(ri);
        }
        let normwise = ratio(max_abs(&r), finite(self.norm*max_abs(x)+max_abs(rhs))?)?;
        Ok((r, componentwise, normwise))
    }

    pub(super) fn solve(&self, rhs: &[f64]) -> Result<(Vec<f64>, LinearDiagnostics), DcError> {
        let rhs: Vec<_> = rhs.iter().zip(&self.scale).map(|(v,s)| finite(v*s)).collect::<Result<_,_>>()?;
        let mut x = self.substitute(&rhs)?;
        let warning = self.condition > p::CONDITION_WARNING;
        let mut refinements = 0;
        loop {
            let (r, componentwise, normwise) = self.residual(&rhs, &x)?;
            let good = componentwise <= p::BACKWARD_ERROR && normwise <= p::BACKWARD_ERROR &&
                self.condition*normwise <= p::CONDITION_ERROR_PRODUCT;
            if good && (!warning || refinements == p::MAX_REFINEMENTS || max_abs(&r) == 0.0) {
                let values = x.iter().zip(&self.scale).map(|(v,s)| finite(v*s)).collect::<Result<_,_>>()?;
                return Ok((values, LinearDiagnostics { condition_estimate: self.condition,
                    componentwise_error: componentwise, normwise_error: normwise, refinements,
                    condition_warning: warning }));
            }
            if refinements == p::MAX_REFINEMENTS {
                return Err(DcError::BackwardError { componentwise, normwise, condition: self.condition });
            }
            let delta = self.substitute(&r)?;
            // Retain a good iterate if optional refinement makes the residual worse.
            let candidate = x.iter().zip(delta).map(|(a,b)| finite(a+b)).collect::<Result<Vec<_>,_>>()?;
            let (_, next_component, next_norm) = self.residual(&rhs, &candidate)?;
            if good && (next_component > componentwise || next_norm > normwise) {
                let values = x.iter().zip(&self.scale).map(|(v,s)| finite(v*s)).collect::<Result<_,_>>()?;
                return Ok((values, LinearDiagnostics { condition_estimate: self.condition,
                    componentwise_error: componentwise, normwise_error: normwise,
                    refinements: refinements+1, condition_warning: warning }));
            }
            x = candidate;
            refinements += 1;
        }
    }
}

//! beUI's `scale.ts`.

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct XYDomain {
    pub min: f64,
    pub max: f64,
    pub ticks: Vec<f64>,
}

pub(crate) struct DomainOptions {
    pub include_zero: bool,
    pub count: usize,
    pub fixed: Option<(f64, f64)>,
}

impl Default for DomainOptions {
    fn default() -> Self {
        Self {
            include_zero: false,
            count: 4,
            fixed: None,
        }
    }
}

/// Drops the noise of binary fractions: `Number(value.toPrecision(12))`.
fn tidy(value: f64) -> f64 {
    format!("{value:.11e}").parse().unwrap_or(value)
}

fn nice_step(raw: f64) -> f64 {
    let power = 10f64.powf(raw.log10().floor());
    let fraction = raw / power;
    let nice = match fraction {
        f if f <= 1. => 1.,
        f if f <= 2. => 2.,
        f if f <= 5. => 5.,
        _ => 10.,
    };
    nice * power
}

/// Rounds a value range out to human tick steps: 1, 2 or 5 times a power of ten.
pub(crate) fn nice_domain(values: &[f64], options: DomainOptions) -> XYDomain {
    let DomainOptions {
        include_zero,
        count,
        fixed,
    } = options;
    let fixed = fixed.filter(|(low, high)| (high - low).is_finite());
    let (mut min, mut max) = fixed.unwrap_or_else(|| {
        if values.is_empty() {
            (0., 1.)
        } else {
            (
                values.iter().copied().fold(f64::INFINITY, f64::min),
                values.iter().copied().fold(f64::NEG_INFINITY, f64::max),
            )
        }
    });
    if include_zero && fixed.is_none() {
        min = min.min(0.);
        max = max.max(0.);
    }
    if min == max {
        if min == 0. {
            max = 1.;
        } else if include_zero && min > 0. {
            min = 0.;
        } else {
            let pad = min.abs() * 0.1;
            min -= pad;
            max += pad;
        }
    }
    // Less than this has no power of ten, and the step would be 0.
    let step = nice_step(((max - min) / count as f64).max(f64::MIN_POSITIVE));
    let (min, max) = match fixed {
        Some(_) => (min, max),
        None => (
            tidy((min / step).floor() * step),
            tidy((max / step).ceil() * step),
        ),
    };
    let mut ticks = Vec::new();
    let mut tick = (min / step).ceil() * step;
    while tick <= max + step / 1e6 {
        ticks.push(tidy(tick));
        // A range that is tiny next to its values has steps too small to add.
        if tick + step <= tick {
            break;
        }
        tick += step;
    }
    XYDomain { min, max, ticks }
}

/// Shows every nth label, so neighbours never overlap.
pub(crate) fn label_stride(count: usize, length: f32, min_gap: f32) -> usize {
    if count <= 1 || length <= 0. {
        return 1;
    }
    ((count as f32 * min_gap / length).ceil() as usize).max(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn domain(min: f64, max: f64, ticks: &[f64]) -> XYDomain {
        XYDomain {
            min,
            max,
            ticks: ticks.to_vec(),
        }
    }

    #[test]
    fn rounds_out_to_human_steps() {
        assert_eq!(
            nice_domain(&[3., 97.], DomainOptions::default()),
            domain(0., 100., &[0., 50., 100.])
        );
        assert_eq!(
            nice_domain(&[0.11, 0.42], DomainOptions::default()),
            domain(0.1, 0.5, &[0.1, 0.2, 0.3, 0.4, 0.5])
        );
    }

    #[test]
    fn a_fixed_domain_keeps_its_ends() {
        let options = DomainOptions {
            count: 6,
            fixed: Some((-5., 5.)),
            ..Default::default()
        };
        assert_eq!(
            nice_domain(&[], options),
            domain(-5., 5., &[-4., -2., 0., 2., 4.])
        );
    }

    #[test]
    fn a_single_value_still_has_a_range() {
        let zero = || DomainOptions {
            include_zero: true,
            ..Default::default()
        };
        let of = |values: &[f64], options| {
            let domain = nice_domain(values, options);
            (domain.min, domain.max)
        };
        assert_eq!(of(&[], DomainOptions::default()), (0., 1.));
        assert_eq!(of(&[0.], DomainOptions::default()), (0., 1.));
        assert_eq!(of(&[8.], zero()), (0., 8.));
        assert_eq!(of(&[100.], DomainOptions::default()), (90., 110.));
        assert_eq!(of(&[3., 9.], zero()), (0., 10.));
        assert_eq!(of(&[-9., -3.], zero()), (-10., 0.));
        let (min, max) = of(&[0., 5e-324], DomainOptions::default());
        assert!(min <= 0. && max > min && max < 1e-300);
    }

    #[test]
    fn odd_ranges_end() {
        for fixed in [
            (5., -5.),
            (1e16, 1e16 + 2.),
            (0., f64::INFINITY),
            (f64::NAN, 1.),
        ] {
            let options = DomainOptions {
                fixed: Some(fixed),
                ..Default::default()
            };
            let domain = nice_domain(&[], options);
            assert!(domain.ticks.len() < 100);
            assert!((domain.max - domain.min).is_finite());
        }
    }

    #[test]
    fn labels_keep_their_distance() {
        assert_eq!(label_stride(27, 576., 44.), 3);
        assert_eq!(label_stride(4, 576., 64.), 1);
        assert_eq!(label_stride(1, 10., 64.), 1);
        assert_eq!(label_stride(9, 0., 64.), 1);
    }
}

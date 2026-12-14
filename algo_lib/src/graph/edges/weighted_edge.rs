use crate::graph::edges::edge_trait::EdgeTrait;
use crate::graph::edges::weighted_edge_trait::WeightedEdgeTrait;
use crate::numbers::num_traits::algebra::AdditionMonoidWithSub;

#[derive(Clone)]
pub struct WeightedEdge<W: AdditionMonoidWithSub + Copy, P> {
    to: u32,
    weight: W,
    payload: P,
}

impl<W: AdditionMonoidWithSub + Copy> WeightedEdge<W, ()> {
    pub fn new(from: usize, to: usize, w: W) -> (usize, Self) {
        (
            from,
            Self {
                to: to as u32,
                weight: w,
                payload: (),
            },
        )
    }
}

impl<W: AdditionMonoidWithSub + Copy, P> WeightedEdge<W, P> {
    pub fn with_payload(from: usize, to: usize, w: W, payload: P) -> (usize, Self) {
        (from, Self::with_payload_impl(to, w, payload))
    }

    fn with_payload_impl(to: usize, w: W, payload: P) -> Self {
        Self {
            to: to as u32,
            weight: w,
            payload,
        }
    }
}

impl<W: AdditionMonoidWithSub + Copy, P: Clone> EdgeTrait for WeightedEdge<W, P> {
    type Payload = P;
    const REVERSABLE: bool = false;

    fn to(&self) -> usize {
        self.to as usize
    }

    fn reverse_id(&self) -> usize {
        panic!("no reverse")
    }

    fn set_reverse_id(&mut self, _: usize) {
        panic!("no reverse")
    }

    fn reverse_edge(&self, _: usize) -> Self {
        panic!("no reverse")
    }

    fn payload(&self) -> &P {
        &self.payload
    }
}

impl<W: AdditionMonoidWithSub + Copy, P: Clone> WeightedEdgeTrait<W> for WeightedEdge<W, P> {
    fn weight(&self) -> W {
        self.weight
    }

    fn weight_mut(&mut self) -> &mut W {
        &mut self.weight
    }
}

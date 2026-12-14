use crate::graph::edges::bi_edge_trait::BiEdgeTrait;
use crate::graph::edges::edge_trait::{BidirectionalEdgeTrait, EdgeTrait};
use crate::graph::edges::weighted_edge_trait::WeightedEdgeTrait;

#[derive(Clone)]
pub struct BiWeightedEdge<W: Copy, P> {
    to: u32,
    weight: W,
    payload: P,
}

impl<W: Copy> BiWeightedEdge<W, ()> {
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

impl<W: Copy, P> BiWeightedEdge<W, P> {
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

impl<W: Copy, P: Clone> BidirectionalEdgeTrait for BiWeightedEdge<W, P> {}

impl<W: Copy, P: Clone> EdgeTrait for BiWeightedEdge<W, P> {
    type Payload = P;
    const REVERSABLE: bool = true;

    fn to(&self) -> usize {
        self.to as usize
    }

    fn reverse_id(&self) -> usize {
        panic!("no reverse")
    }

    fn set_reverse_id(&mut self, _: usize) {}

    fn reverse_edge(&self, from: usize) -> Self {
        Self::with_payload_impl(from, self.weight, self.payload.clone())
    }

    fn payload(&self) -> &P {
        &self.payload
    }
}

impl<W: Copy, P: Clone> BiEdgeTrait for BiWeightedEdge<W, P> {}

impl<W: Copy, P: Clone> WeightedEdgeTrait<W> for BiWeightedEdge<W, P> {
    fn weight(&self) -> W {
        self.weight
    }

    fn weight_mut(&mut self) -> &mut W {
        &mut self.weight
    }
}

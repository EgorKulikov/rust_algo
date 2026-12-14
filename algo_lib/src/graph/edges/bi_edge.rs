use crate::graph::edges::bi_edge_trait::BiEdgeTrait;
use crate::graph::edges::edge_trait::{BidirectionalEdgeTrait, EdgeTrait};

#[derive(Clone)]
pub struct BiEdge<P> {
    to: u32,
    payload: P,
}

impl BiEdge<()> {
    pub fn new(from: usize, to: usize) -> (usize, Self) {
        (
            from,
            Self {
                to: to as u32,
                payload: (),
            },
        )
    }
}

impl<P> BiEdge<P> {
    pub fn with_payload(from: usize, to: usize, payload: P) -> (usize, Self) {
        (from, Self::with_payload_impl(to, payload))
    }

    fn with_payload_impl(to: usize, payload: P) -> BiEdge<P> {
        Self {
            to: to as u32,
            payload,
        }
    }
}

impl<P: Clone> BidirectionalEdgeTrait for BiEdge<P> {}

impl<P: Clone> EdgeTrait for BiEdge<P> {
    type Payload = P;

    const REVERSABLE: bool = true;

    fn to(&self) -> usize {
        self.to as usize
    }

    fn reverse_id(&self) -> usize {
        panic!("no reverse id")
    }

    fn set_reverse_id(&mut self, _: usize) {}

    fn reverse_edge(&self, from: usize) -> Self {
        Self::with_payload_impl(from, self.payload.clone())
    }

    fn payload(&self) -> &P {
        &self.payload
    }
}

impl<P: Clone> BiEdgeTrait for BiEdge<P> {}

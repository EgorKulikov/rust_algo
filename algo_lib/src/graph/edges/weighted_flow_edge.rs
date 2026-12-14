use crate::graph::edges::edge_trait::EdgeTrait;
use crate::graph::edges::flow_edge_trait::FlowEdgeTrait;
use crate::graph::edges::weighted_edge_trait::WeightedEdgeTrait;
use crate::graph::Graph;
use crate::numbers::num_traits::algebra::{AdditionGroup, AdditionMonoidWithSub};

#[derive(Clone)]
pub struct WeightedFlowEdge<W: AdditionGroup + Copy, C: AdditionMonoidWithSub + Ord + Copy, P> {
    to: u32,
    weight: W,
    capacity: C,
    reverse_id: u32,
    payload: P,
}

impl<W: AdditionGroup + Copy, C: AdditionMonoidWithSub + Ord + Copy> WeightedFlowEdge<W, C, ()> {
    pub fn new(from: usize, to: usize, w: W, c: C) -> (usize, Self) {
        (
            from,
            Self {
                to: to as u32,
                weight: w,
                capacity: c,
                reverse_id: 0,
                payload: (),
            },
        )
    }
}

impl<W: AdditionGroup + Copy, C: AdditionMonoidWithSub + Ord + Copy, P> WeightedFlowEdge<W, C, P> {
    pub fn with_payload(from: usize, to: usize, w: W, c: C, payload: P) -> (usize, Self) {
        (from, Self::with_payload_impl(to, w, c, payload))
    }

    fn with_payload_impl(to: usize, w: W, c: C, payload: P) -> Self {
        Self {
            to: to as u32,
            weight: w,
            capacity: c,
            reverse_id: 0,
            payload,
        }
    }
}

impl<W: AdditionGroup + Copy, C: AdditionMonoidWithSub + Ord + Copy, P: Clone + Default> EdgeTrait
    for WeightedFlowEdge<W, C, P>
{
    type Payload = P;
    const REVERSABLE: bool = true;
    const TRACKS_REVERSE: bool = true;

    fn to(&self) -> usize {
        self.to as usize
    }

    fn reverse_id(&self) -> usize {
        self.reverse_id as usize
    }

    fn set_reverse_id(&mut self, reverse_id: usize) {
        self.reverse_id = reverse_id as u32;
    }

    fn reverse_edge(&self, from: usize) -> Self {
        Self::with_payload_impl(from, -self.weight, C::zero(), P::default())
    }

    fn payload(&self) -> &P {
        &self.payload
    }
}

impl<W: AdditionGroup + Copy, C: AdditionMonoidWithSub + Ord + Copy, P: Clone + Default>
    WeightedEdgeTrait<W> for WeightedFlowEdge<W, C, P>
{
    fn weight(&self) -> W {
        self.weight
    }

    fn weight_mut(&mut self) -> &mut W {
        &mut self.weight
    }
}

impl<W: AdditionGroup + Copy, C: AdditionMonoidWithSub + Ord + Copy, P: Clone + Default>
    FlowEdgeTrait<C> for WeightedFlowEdge<W, C, P>
{
    fn capacity(&self) -> C {
        self.capacity
    }

    fn capacity_mut(&mut self) -> &mut C {
        &mut self.capacity
    }

    fn flow(&self, graph: &Graph<Self>) -> C {
        graph.edge_at(self.to as usize, self.reverse_id).capacity
    }
}

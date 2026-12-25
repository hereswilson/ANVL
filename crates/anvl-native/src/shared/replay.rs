//! Exact allocator input protocol; physical storage is handled by the byte oracle.
use anvl_runtime::{
    AllocationOperation, AllocationResponse, AllocationTranscriptEntry, EvaluationLimit,
    InvalidInput, MachineInput,
};

#[derive(Debug, PartialEq)]
pub(super) enum ReplayError {
    Invalid(InvalidInput),
    Limit(EvaluationLimit),
}

pub(super) struct Allocator {
    input: Box<[AllocationTranscriptEntry]>,
    sufficient: bool,
    max_requests: usize,
    max_events: usize,
    pub events: Vec<AllocationTranscriptEntry>,
}
impl Allocator {
    pub fn new(input: &MachineInput) -> Self {
        Self {
            input: input.allocator().to_vec().into_boxed_slice(),
            sufficient: input.sufficient_resources(),
            max_requests: input.limits().allocator_requests(),
            max_events: input.limits().trace_events(),
            events: Vec::new(),
        }
    }
    /// Refuse a request that the engine has no room for, whatever the caller allows.
    pub fn at_most(mut self, requests: usize) -> Self {
        self.max_requests = self.max_requests.min(requests);
        self
    }

    pub fn request(
        &mut self,
        operation: AllocationOperation,
        extent: u64,
        host_events: usize,
    ) -> Result<(u64, AllocationResponse), ReplayError> {
        let cursor = self.events.len();
        if cursor >= self.max_requests {
            return Err(ReplayError::Limit(EvaluationLimit::AllocatorRequests));
        }
        let ordinal = u64::try_from(cursor)
            .map_err(|_| ReplayError::Limit(EvaluationLimit::CounterOverflow))?;
        let entry = self
            .input
            .get(cursor)
            .cloned()
            .or_else(|| {
                (self.sufficient && !operation.is_fallible()).then(|| {
                    AllocationTranscriptEntry::new(
                        ordinal,
                        operation,
                        extent,
                        AllocationResponse::Success,
                    )
                })
            })
            .ok_or(ReplayError::Invalid(InvalidInput::MissingAllocatorResponse))?;
        if cursor
            .checked_add(host_events)
            .ok_or(ReplayError::Limit(EvaluationLimit::CounterOverflow))?
            >= self.max_events
        {
            return Err(ReplayError::Limit(EvaluationLimit::TraceEvents));
        }
        let request = entry.request();
        if request.ordinal() != ordinal
            || request.operation() != operation
            || request.fallible() != operation.is_fallible()
            || request.logical_extent() != extent
        {
            return Err(ReplayError::Invalid(InvalidInput::AllocatorRequestMismatch));
        }
        let response = entry.response();
        self.events.push(entry);
        Ok((ordinal, response))
    }
    pub fn finish(&self) -> Result<(), ReplayError> {
        if self.events.len() < self.input.len() {
            return Err(ReplayError::Invalid(InvalidInput::ExtraAllocatorResponse));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use anvl_runtime::MachineLimits;
    fn allocator(
        entries: impl IntoIterator<Item = AllocationTranscriptEntry>,
        sufficient: bool,
    ) -> Allocator {
        let input = MachineInput::new([], entries, [], MachineLimits::generous()).unwrap();
        Allocator::new(&if sufficient {
            input.with_sufficient_resources()
        } else {
            input
        })
    }
    #[test]
    fn replay_binds_operation_extent_and_order_without_shifting_responses() {
        use AllocationOperation::*;
        let entry =
            AllocationTranscriptEntry::new(0, TryTextConcat, 7, AllocationResponse::Failure);
        let mut a = allocator([entry.clone()], false);
        assert_eq!(
            a.request(TryTextConcat, 8, 0),
            Err(ReplayError::Invalid(InvalidInput::AllocatorRequestMismatch))
        );
        assert!(a.events.is_empty());
        assert_eq!(
            a.request(TryTextClone, 7, 0),
            Err(ReplayError::Invalid(InvalidInput::AllocatorRequestMismatch))
        );
        assert_eq!(
            a.request(TryTextConcat, 7, 0),
            Ok((0, AllocationResponse::Failure))
        );
        assert!(a.finish().is_ok());
        assert_eq!(
            a.request(Box, 1, 0),
            Err(ReplayError::Invalid(InvalidInput::MissingAllocatorResponse))
        );
        assert_eq!(
            allocator([entry], false).finish(),
            Err(ReplayError::Invalid(InvalidInput::ExtraAllocatorResponse))
        );
    }
    #[test]
    fn sufficient_resources_only_supplies_infallible_success() {
        let mut a = allocator([], true);
        assert_eq!(
            a.request(AllocationOperation::Box, 1, 0),
            Ok((0, AllocationResponse::Success))
        );
        assert_eq!(
            a.request(AllocationOperation::TryBox, 1, 0),
            Err(ReplayError::Invalid(InvalidInput::MissingAllocatorResponse))
        );
        assert_eq!(a.events.len(), 1);
    }
}

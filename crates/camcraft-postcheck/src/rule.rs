//! What each rule of a binding has in common: its cited fact, severity, codes and category. Our own
//! format (CamCraftLabs#663).

use crate::binding::{FactRef, Rule, Severity};
use crate::program_end::EndForm;

impl Rule {
    /// The cited fact of the rule.
    pub fn fact(&self) -> &FactRef {
        self.parts().0
    }

    /// The severity of a finding of the rule.
    pub fn severity(&self) -> Severity {
        self.parts().1
    }

    /// The codes that the rule lists, if it lists any.
    pub(crate) fn codes(&self) -> &[String] {
        match self {
            Rule::IoWords { codes, .. }
            | Rule::ModalGroup { codes, .. }
            | Rule::CycleWords { codes, .. }
            | Rule::PeckPositive { codes, .. }
            | Rule::CycleDwellNegative { codes, .. }
            | Rule::CodeInCycle { codes, .. }
            | Rule::ProbeLength { codes, .. }
            | Rule::SpindleForCycle { codes, .. }
            | Rule::NewFeedAfterSwitch { codes, .. }
            | Rule::CompAlreadyOn { codes, .. }
            | Rule::CompWords { codes, .. }
            | Rule::CompPlane { codes, .. }
            | Rule::PlaneUnderComp { codes, .. }
            | Rule::CodeUnderComp { codes, .. }
            | Rule::CompInArcMode { codes, .. }
            | Rule::BlockWords { codes, .. }
            | Rule::CodeInRotation { codes, .. }
            | Rule::PlaneInRotation { codes, .. }
            | Rule::AxisWordRequired { codes, .. } => codes,
            Rule::GCodes { set, .. } => set.listed(),
            Rule::Word { word, .. } => &word.codes,
            Rule::ProgramEnd {
                form: EndForm::Code { codes, .. },
                ..
            } => codes,
            Rule::ToolNumber { tool, .. } => &tool.codes,
            _ => &[],
        }
    }

    fn parts(&self) -> (&FactRef, Severity) {
        match self {
            Rule::IoWords { fact, severity, .. }
            | Rule::ModalGroup { fact, severity, .. }
            | Rule::GCodes { fact, severity, .. }
            | Rule::MWords { fact, severity, .. }
            | Rule::CycleWords { fact, severity, .. }
            | Rule::PeckPositive { fact, severity, .. }
            | Rule::CycleRBelowZ { fact, severity }
            | Rule::CycleAxisWord { fact, severity }
            | Rule::CycleUnderComp { fact, severity }
            | Rule::CycleInverseTime { fact, severity }
            | Rule::CycleRepeatCount { fact, severity }
            | Rule::CycleDwellNegative { fact, severity, .. }
            | Rule::CycleRotaryAxis { fact, severity }
            | Rule::CycleMixedAxes { fact, severity }
            | Rule::CodeInCycle { fact, severity, .. }
            | Rule::AxisAfterCancel { fact, severity }
            | Rule::SetBeforeMotion { fact, severity, .. }
            | Rule::AxisWordRequired { fact, severity, .. }
            | Rule::OffsetNumber { fact, severity, .. }
            | Rule::RestoreUnsaved { fact, severity }
            | Rule::ToolChangeNoTool { fact, severity }
            | Rule::ToolChangeUnderComp { fact, severity }
            | Rule::LengthAfterChange { fact, severity }
            | Rule::SpindleForCycle { fact, severity, .. }
            | Rule::SpindleInCss { fact, severity }
            | Rule::FeedSet { fact, severity }
            | Rule::InverseTimeEveryBlock { fact, severity }
            | Rule::NewFeedAfterSwitch { fact, severity, .. }
            | Rule::Word { fact, severity, .. }
            | Rule::ToolNumber { fact, severity, .. }
            | Rule::ArcRadius { fact, severity, .. }
            | Rule::ArcRadiusEndpoint { fact, severity }
            | Rule::ArcNoSize { fact, severity }
            | Rule::ArcRadiusAndCentre { fact, severity }
            | Rule::ArcOffPlaneCentre { fact, severity }
            | Rule::ProbeLength { fact, severity, .. }
            | Rule::ProbeInverseTime { fact, severity }
            | Rule::ProbeRotary { fact, severity }
            | Rule::ProbeLinearAxis { fact, severity }
            | Rule::SkipFeed { fact, severity }
            | Rule::SkipAxis { fact, severity }
            | Rule::MachineMoveMode { fact, severity }
            | Rule::MachineMoveUnderComp { fact, severity }
            | Rule::CompAlreadyOn { fact, severity, .. }
            | Rule::CompWords { fact, severity, .. }
            | Rule::CompPlane { fact, severity, .. }
            | Rule::PlaneUnderComp { fact, severity, .. }
            | Rule::CodeUnderComp { fact, severity, .. }
            | Rule::CompInArcMode { fact, severity, .. }
            | Rule::BlockWords { fact, severity, .. }
            | Rule::CompArc { fact, severity, .. }
            | Rule::CompChangeInArc { fact, severity }
            | Rule::CodeInRotation { fact, severity, .. }
            | Rule::PlaneInRotation { fact, severity, .. }
            | Rule::ProgramEnd { fact, severity, .. }
            | Rule::OWords { fact, severity, .. }
            | Rule::Parameters { fact, severity, .. }
            | Rule::RotationInScaledComp { fact, severity }
            | Rule::AbsoluteAfterRotation { fact, severity } => (fact, *severity),
        }
    }

    /// The category of the rule, for the coverage table.
    pub fn category(&self) -> crate::Category {
        use crate::Category as C;
        match self {
            Rule::IoWords { .. } => C::IoWords,
            Rule::ModalGroup { .. } => C::ModalGroups,
            Rule::GCodes { .. } => C::GCodes,
            Rule::MWords { .. } => C::MWords,
            Rule::CycleWords { .. }
            | Rule::PeckPositive { .. }
            | Rule::CycleRBelowZ { .. }
            | Rule::CycleAxisWord { .. }
            | Rule::CycleUnderComp { .. }
            | Rule::CycleInverseTime { .. }
            | Rule::CycleRepeatCount { .. }
            | Rule::CycleDwellNegative { .. }
            | Rule::CycleRotaryAxis { .. }
            | Rule::CycleMixedAxes { .. }
            | Rule::CodeInCycle { .. }
            | Rule::AxisAfterCancel { .. } => C::CannedCycles,
            Rule::SetBeforeMotion { .. }
            | Rule::AxisWordRequired { .. }
            | Rule::RestoreUnsaved { .. }
            | Rule::OffsetNumber { .. } => C::SetupState,
            Rule::ToolChangeNoTool { .. }
            | Rule::ToolChangeUnderComp { .. }
            | Rule::LengthAfterChange { .. } => C::ToolChange,
            Rule::SpindleForCycle { .. } | Rule::SpindleInCss { .. } => C::Spindle,
            Rule::FeedSet { .. }
            | Rule::InverseTimeEveryBlock { .. }
            | Rule::NewFeedAfterSwitch { .. } => C::Feed,
            Rule::Word { .. } => C::Words,
            Rule::ToolNumber { .. } => C::ToolNumbers,
            Rule::ArcRadius { .. }
            | Rule::ArcRadiusEndpoint { .. }
            | Rule::ArcNoSize { .. }
            | Rule::ArcRadiusAndCentre { .. }
            | Rule::ArcOffPlaneCentre { .. } => C::Arcs,
            Rule::ProbeLength { .. }
            | Rule::ProbeInverseTime { .. }
            | Rule::ProbeRotary { .. }
            | Rule::ProbeLinearAxis { .. }
            | Rule::SkipFeed { .. }
            | Rule::SkipAxis { .. } => C::ProbeMoves,
            Rule::MachineMoveMode { .. } | Rule::MachineMoveUnderComp { .. } => C::MachineMoves,
            Rule::CompAlreadyOn { .. }
            | Rule::CompWords { .. }
            | Rule::CompPlane { .. }
            | Rule::PlaneUnderComp { .. }
            | Rule::CodeUnderComp { .. }
            | Rule::CompInArcMode { .. }
            | Rule::CompArc { .. }
            | Rule::CompChangeInArc { .. } => C::CutterComp,
            Rule::BlockWords { .. } => C::BlockWords,
            Rule::ProgramEnd { .. } => C::ProgramEnd,
            Rule::OWords { .. } => C::OWords,
            Rule::Parameters { .. } => C::Parameters,
            Rule::CodeInRotation { .. }
            | Rule::PlaneInRotation { .. }
            | Rule::RotationInScaledComp { .. }
            | Rule::AbsoluteAfterRotation { .. } => C::Rotation,
        }
    }
}

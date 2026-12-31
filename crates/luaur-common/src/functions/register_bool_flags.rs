use std::sync::Once;

use crate::records::f_value::FValue;
use crate::{DFFlag, FFlag};

/// Every flag declared in [`FFlag`] and [`DFFlag`].
static BOOL_FLAGS: &[&FValue<bool>] = &[
    &FFlag::DebugCodegenChaosA64,
    &FFlag::DebugCodegenOptSize,
    &FFlag::DebugCodegenSkipNumbering,
    &FFlag::DebugLogFragmentsFromAutocomplete,
    &FFlag::DebugLuauAbortingChecks,
    &FFlag::DebugLuauAlwaysShowConstraintSolvingIncomplete,
    &FFlag::DebugLuauAssertOnForcedConstraint,
    &FFlag::DebugLuauCheckNormalizeInvariant,
    &FFlag::DebugLuauDumpCFGJson,
    &FFlag::DebugLuauForbidInternalTypes,
    &FFlag::DebugLuauForceAllNewSolverTests,
    &FFlag::DebugLuauForceAllOldSolverTests,
    &FFlag::DebugLuauForceNonStrictMode,
    &FFlag::DebugLuauForceOldSolver,
    &FFlag::DebugLuauForceStrictMode,
    &FFlag::DebugLuauFreezeArena,
    &FFlag::DebugLuauFreezeDuringUnification,
    &FFlag::DebugLuauLogBindings,
    &FFlag::DebugLuauLogCFG,
    &FFlag::DebugLuauLogSolver,
    &FFlag::DebugLuauLogSolverToJson,
    &FFlag::DebugLuauLogSolverToJsonFile,
    &FFlag::DebugLuauLogTypeFamilies,
    &FFlag::DebugLuauMagicTypes,
    &FFlag::DebugLuauMagicVariableNames,
    &FFlag::DebugLuauNoInline,
    &FFlag::DebugLuauSubtypingCheckPathValidity,
    &FFlag::DebugLuauTimeTracing,
    &FFlag::DebugLuauToStringNoLexicalSort,
    &FFlag::DebugLuauUserDefinedClasses,
    &FFlag::DebugLuauUserDefinedClassesRuntime,
    &FFlag::DesugaredArrayTypeReferenceIsEmpty,
    &FFlag::FixMathNoisePrecision,
    &FFlag::LuauAddRecursionCounterToNonStrictTypeChecker,
    &FFlag::LuauAllowGlobalDeclarationToBeCalledClass,
    &FFlag::LuauAlsoInstantiateInferredArguments,
    &FFlag::LuauAutocompleteConst,
    &FFlag::LuauAutocompleteExport,
    &FFlag::LuauAutocompleteStringSingletonIntersection,
    &FFlag::LuauBidirectionalInferenceBetterUnionHandling,
    &FFlag::LuauCallFeedback,
    &FFlag::LuauCheckFunctionStatementTypes,
    &FFlag::LuauClosureUsageCounter,
    &FFlag::LuauCodeGenCallWrapperEmitInst,
    &FFlag::LuauCodegenBufferInteger,
    &FFlag::LuauCodegenDsePtrStoreTagCheck,
    &FFlag::LuauCodegenDseRestoreHints,
    &FFlag::LuauCodegenExtraTableOpts,
    &FFlag::LuauCodegenFixBufferLenCheck,
    &FFlag::LuauCodegenForwardRematerialize,
    &FFlag::LuauCodegenFreeBlocks,
    &FFlag::LuauCodegenInteger2,
    &FFlag::LuauCodegenIntegerArg3Fix,
    &FFlag::LuauCodegenIntegerFastcall2k,
    &FFlag::LuauCodegenLinearSetupEntryState3,
    &FFlag::LuauCodegenLoadPropagateOrigin,
    &FFlag::LuauCodegenNopPadding,
    &FFlag::LuauCodegenProtectData,
    &FFlag::LuauCodegenRecordAllBlockExitInfo,
    &FFlag::LuauCodegenRegTag2,
    &FFlag::LuauCodegenSuggestArgumentRegisterX64,
    &FFlag::LuauCodegenVmExitSync,
    &FFlag::LuauCodegenVmExitSyncFix,
    &FFlag::LuauCompileDuptableConstantPack2,
    &FFlag::LuauCompileFastcall3CostModel,
    &FFlag::LuauCompileFoldOptimize,
    &FFlag::LuauCompileInlineTableFunctions,
    &FFlag::LuauCompileNewTableMutationTracker,
    &FFlag::LuauCompileNoOptNext,
    &FFlag::LuauCompilePropagateTableProps2,
    &FFlag::LuauCompileStringInterpTargetTop,
    &FFlag::LuauCompileTypeAliases,
    &FFlag::LuauCompileUdataDirect,
    &FFlag::LuauConcatDoesntAlwaysReturnString,
    &FFlag::LuauConst2,
    &FFlag::LuauConstJustReportErrorForUnderfill,
    &FFlag::LuauConstraintGraph,
    &FFlag::LuauCstExprGroup,
    &FFlag::LuauCstTypeGroup,
    &FFlag::LuauDirectFieldGet,
    &FFlag::LuauDisallowRedefiningBuiltinTypes,
    &FFlag::LuauEmitCallFeedback,
    &FFlag::LuauErrorTolerantPrettyPrinting,
    &FFlag::LuauExplicitTypeInstantiationSupport,
    &FFlag::LuauExportValueSyntax,
    &FFlag::LuauExportValueTypecheck,
    &FFlag::LuauExternTypesNormalizeWithShapes,
    &FFlag::LuauFixIndexerSubtypingOrdering,
    &FFlag::LuauFixPropReadsOnMetatableTypes,
    &FFlag::LuauInstantiateFunctionTypeBeforePush,
    &FFlag::LuauInstantiateInSubtyping,
    &FFlag::LuauInstantiationUsesPolarity,
    &FFlag::LuauIntegerBufferFastcalls,
    &FFlag::LuauIntegerFastcalls,
    &FFlag::LuauIntegerLibrary,
    &FFlag::LuauIntegerType2,
    &FFlag::LuauIterativeInstantiationQueuer,
    &FFlag::LuauKnowsTheDataModel3,
    &FFlag::LuauLValueCompoundAssignmentVisitLhs,
    &FFlag::LuauLimitUnificationRecursion,
    &FFlag::LuauNativeCodeTargetCheck,
    &FFlag::LuauNonStrictModeUseErrorSupressingTag,
    &FFlag::LuauOccursCheckForAllBindings,
    &FFlag::LuauPropagateFreeTypesIntoUnionAndIntersectionBounds,
    &FFlag::LuauPropagateTypeAnnotationsInForInLoops,
    &FFlag::LuauPropertyModifierMismatchErrors,
    &FFlag::LuauReadOnlyIndexers,
    &FFlag::LuauRefineNilFromTableIndexerResultType,
    &FFlag::LuauRemoveConstraintSolverEmplace,
    &FFlag::LuauReplacerIsSolverAgnostic,
    &FFlag::LuauRequireResolveAliasNullCheck,
    &FFlag::LuauResumeRestoreCcalls,
    &FFlag::LuauSilenceDynamicFormatStringErrors,
    &FFlag::LuauSolverV2,
    &FFlag::LuauSubtypingMissingPropertiesAsNil,
    &FFlag::LuauSubtypingTablesHasBetterErrorSuppression,
    &FFlag::LuauTableEntriesDontNeedToMatchIndent,
    &FFlag::LuauTableFreezeCheckIsSubtype,
    &FFlag::LuauTidyTypePrototyping,
    &FFlag::LuauTransitiveSubtyping,
    &FFlag::LuauTweakAccessViolationReporting,
    &FFlag::LuauTypeFunctionRobustness,
    &FFlag::LuauTypeFunctionSerializeArgNames,
    &FFlag::LuauTypeFunctionStructuredErrors,
    &FFlag::LuauTypeFunctionSupportsFrozen,
    &FFlag::LuauUdataDirectAccess6,
    &FFlag::LuauUdtfTypeIsSubtypeOf,
    &FFlag::LuauUseNativeStackGuard,
    &FFlag::LuauVisitCallTypeArgsInDfg,
    &FFlag::LuauYieldIter2,
    &DFFlag::AddReturnExectargetCheck,
    &DFFlag::DebugLuauReportReturnTypeVariadicWithTypeSuffix,
    &DFFlag::LuauRequireAliasOverrideOrderFix,
];

/// Puts every bool flag on `FValue<bool>::list`, so that flags can be found by
/// name. In C++ the flag constructors do this before `main`; Rust statics have
/// no constructors. Repeated calls do nothing.
///
/// Call it before starting threads that read or set flags, as in C++.
pub fn register_bool_flags() {
    static REGISTERED: Once = Once::new();
    REGISTERED.call_once(|| {
        for flag in BOOL_FLAGS {
            // SAFETY: `Once` registers each flag a single time, and the list
            // names each flag once (see the test below).
            unsafe { flag.register() };
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A flag missing from `BOOL_FLAGS` would be "unrecognized" on the command
    /// line, and a repeated one would make the list circular.
    #[test]
    fn list_matches_the_declarations() {
        let mut declared: Vec<&str> = include_str!("../lib.rs")
            .split("FASTFLAGVARIABLE!(")
            .skip(1)
            .map(|rest| rest.split([',', ')']).next().unwrap().trim())
            .collect();
        let mut listed: Vec<&str> = BOOL_FLAGS
            .iter()
            .map(|flag| flag.name().to_str().unwrap())
            .collect();
        declared.sort_unstable();
        listed.sort_unstable();
        assert_eq!(declared, listed);
        listed.dedup();
        assert_eq!(listed.len(), BOOL_FLAGS.len());
    }

    #[test]
    fn registering_twice_keeps_one_entry_per_flag() {
        register_bool_flags();
        register_bool_flags();
        assert_eq!(FValue::<bool>::registered().count(), BOOL_FLAGS.len());
    }
}

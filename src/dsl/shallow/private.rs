pub(super) mod sealed {
    pub trait MorphismFactor {}

    pub trait MorphismColumn {}
    pub trait ObjectColumn {}
    pub trait ValueColumn {}
    pub trait TensorOperand {}

    pub trait Normalized {}
    pub trait IntoTensor {}
    pub trait AtomicMorphism {}
    pub trait MorphismAppend<R> {}
    pub trait SameObject<R> {}

    pub trait CurryPrefix {}
    pub trait ObjectFactor {}
    pub trait NonEmptyValueColumn {}
}

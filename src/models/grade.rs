//! all informations about grades
//!
//! such as what kind of grade is it or out of what is the grade, 
//! the appreciation...

/// The value of a grade. Contains a value if needed.
#[derive(Debug, Copy, Clone)]
pub enum GradeValue {
    /// something wrong happened
    Error,

    /// a normal grade
    Normal(f64),

    /// absent, the student was not present during the test
    Abs,

    /// the student was exempted of this test
    Exempted,

    /// the teacher grants no grade to the student for this test, so it does not count
    NotGraded,

    /// The grade does not count, because it does not fit, whatever that means
    Unfit,

    /// The test was not handed back
    Unreturned,

    /// absent with zero, usually means the student 
    /// played truant and refused to be present
    AbsZero,

    /// usually means either the student did not returned the evaluation or he gave
    /// it back blank
    UnreturnedZero,

    /// the student was congratulated by the teacher for his/her excelent grade
    Congratulation(f64),
}

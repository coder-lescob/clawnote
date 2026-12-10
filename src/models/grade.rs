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

/// The grade structure, everything about a grade
#[derive(Debug)]
pub struct Grade {

    /// the value of the grade
    value : GradeValue,

    /// the usual max value of the grade
    out_of: f64,
    
    /// the averge of the class on this grade
    class_averge: Option<GradeValue>,

    /// the minimum of the class
    class_min   : Option<GradeValue>,

    /// the maximum of the class
    class_max   : Option<GradeValue>,
    
    /// the coeficient of the grade
    coef: f64,
    
    /// is this grade a bonus? (counts if only >10 points)
    is_bonus: bool,

    /// is this grade optional? (counts if it increases averge)
    is_optional: bool,
}

impl Grade {
    /// get the underlying grade value enum
    /// which only contains the raw points if they are defined properly 
    /// (for example not for GradeValue::Error)
    pub fn value(&self) -> GradeValue {
        self.value
    }
    
    /// get points normalized on 0..1
    /// None if not properly defined
    pub fn points_on_unit(&self) -> Option<f64> {
        match self.value {
            GradeValue::Normal(p) | GradeValue::Congratulation(p) => Some(p / self.out_of),
            GradeValue::AbsZero   | GradeValue::UnreturnedZero => Some(0.0),
            _ => None,
        }
    }

    /// get the coeficient of the grade
    pub fn coef(&self) -> f64 {
        self.coef
    }

    /// get the averge grade of the class, or None if it does not exist
    pub fn class_averge(&self) -> Option<GradeValue> {
        self.class_averge
    }

    /// get the tuple (min, max) of the class, any of which can be None if it does not exist
    pub fn class_extrems(&self) -> (Option<GradeValue>, Option<GradeValue>) {
        (self.class_min, self.class_max)
    }

    /// is the grade a bonus (does not count < 10/20)
    pub fn is_bonus(&self) -> bool {
        self.is_bonus
    }

    /// is the grade optional (counts only if it arguments the student's averge)
    pub fn is_optional(&self) -> bool {
        self.is_optional
    }
}

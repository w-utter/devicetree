







//TODO: the arrays can have constraints (min items)
//
// surely Array can just hold a Box<Ty> and constraints?
//
// integers also have some constraints (max / min / multipleof)..
enum Ty {
    String,
    Int, //int in zephyr, otherwise integer
    Bool,
    Array,
    /** zephyr specific **/
    ByteArray,
    StringArray,
    PHandle,
    PHandles,
    PHandleArray,
    Path,
    Compound,
    /** end zephyr specific **/
    Object,
    Any,
    User(()),
}

struct Array<T> {
    ty: T,
}

//

enum RValue {
    String(),
    Number(),
    Bool(),
    Array()
}

enum Priority {
    Required,
    Default(RValue),
    DependentRequired(()),
}

//TODO: implement the required / dependentrequired logic in ~/dev/tarjan_graph_cycle/src/main.rs .

enum PropertyBound {
    Const(RValue, Option<Ty>),
    Enum(Vec<RValue>, Option<Ty>, Option<Priority>),
    Type(Ty, Option<Priority>),
    Any(Option<Priority>),
}

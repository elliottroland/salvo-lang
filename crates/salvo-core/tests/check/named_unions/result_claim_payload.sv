// [union-ceiling] A written set whose payload carries a claim resolves to the union that holds it,
// the claim being part of the inferred argument: `Ok Long | Err Checked<StreamError>` is
// `Result<Long, Checked<StreamError>>`, not a structural provenance set.

//--- a_claim_on_the_err_payload_is_part_of_the_argument
import std.stream.StreamError

fn a(r: Ok Long | Err Checked<StreamError>) [] -> Result<Long, Checked<StreamError>> => !r {
    //~ type[Result<Long, Checked<StreamError>>]
    type?(r)
    return r
}

fn b(r: Ok NonEmpty Str | Err NonEmpty Str) [] -> Int => r {
    //~ type[Result<NonEmpty Str, NonEmpty Str>]
    type?(r)
    return 1
}

fn c(r: Ok Long | Err NonEmpty List<Str>) [] -> Int => r {
    //~ type[Result<Long, NonEmpty List<Str>>]
    type?(r)
    return 1
}

fn same_as_written_with_arguments(r: Ok Long | Err NonEmpty Str) [] -> Result<Long, NonEmpty Str> => !r {
    return r
}

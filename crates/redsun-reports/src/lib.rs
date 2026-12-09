pub mod plugins {
    typify::import_types!(
        schema = "../../vendor/redsun/schemas/plugins-report.schema.json",
        attrs = [#[derive(ts_rs::TS)], #[ts(optional_fields)]]
    );
}

pub mod describe {
    typify::import_types!(
        schema = "../../vendor/redsun/schemas/describe-report.schema.json",
        derives = [ts_rs::TS]
    );
}

pub mod check {
    typify::import_types!(
        schema = "../../vendor/redsun/schemas/check-report.schema.json",
        derives = [ts_rs::TS]
    );
}

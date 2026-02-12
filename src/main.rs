use crate::db::{executor::ExecutionEngine, parser::Parser, query::QueryPlanner, storage_engine::FileSystem};

mod db;

fn main() {
    println!("Hello, world!");

    let mut filesystem = FileSystem::new("database.db");
    filesystem.insert_row("users", db::schema::Row { 
        data: vec![
            ("id".to_string(), "1".to_string()),
            ("name".to_string(), "h.p. lovecraft".to_string()),
            ("email".to_string(), "h.p.lovecraft@mail.com".to_string()),
        ].into_iter().collect(),
    });

    let input = "SELECT * FROM users";
    let ast = Parser::parse().unwrap();
    let query_planner = QueryPlanner::new();
    let query_plan = query_planner.plan(&ast);

    // execution engine
    let execution_engine = ExecutionEngine::new(filesystem.storage_engine.clone());
    let result = execution_engine.execute(query_plan).unwrap();
    println!("the result: {:?}", result)
}

use axum::{
    Router,
    extract::Path,
    routing::{delete, get, patch, post},
};
use rusqlite::Connection;

const SQLITE_DB_PATH: &str = "db.sqlite3";

#[tokio::main]
async fn main() {
    DocType {
        name: None,
        field: None,
    }
    .create_table(); // This can likely be automated

    let app = Router::new()
        .route("/ping", get(ping))
        .route("/document/{doctype}", get(list_documents))
        .route("/document/{doctype}", post(create_document))
        .route("/document/{doctype}/{name}", get(get_document))
        .route("/document/{doctype}/{name}", patch(update_document))
        .route("/document/{doctype}/{name}", delete(delete_document));
    let listener = tokio::net::TcpListener::bind("0.0.0.0:8000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

// basic handler that responds with a static string
async fn ping() -> &'static str {
    "pong"
}

async fn list_documents(Path(doctype): Path<String>) -> String {
    let mut response = String::new();
    for document in (PlaceHolder {}).resolve(doctype).unwrap().list() {
        response.push_str(&format!("{:?}\n", document));
    }
    response
}

async fn create_document(Path(doctype): Path<String>) -> () {
    PlaceHolder {}.resolve(doctype).unwrap().create()
}

async fn get_document(Path((doctype, name)): Path<(String, String)>) -> String {
    let document = PlaceHolder {}.resolve(doctype).unwrap().get(name);
    format!("{:?}\n", document)
}

async fn update_document(Path((doctype, name)): Path<(String, String)>) -> () {
    PlaceHolder {}.resolve(doctype).unwrap().update(name)
}

async fn delete_document(Path((doctype, name)): Path<(String, String)>) -> () {
    PlaceHolder {}.resolve(doctype).unwrap().delete(name)
}

pub trait Document {
    fn resolve(&self, name: String) -> Option<Box<dyn Document>> {
        match name.as_str() {
            "DocType" => Some(Box::new(DocType {
                name: None,
                field: None,
            })),
            _ => Some(Box::new(PlaceHolder {})),
        }
    }

    fn list(&self) -> Vec<Box<dyn Document>>;
    fn create(&self) -> ();
    fn get(&self, name: String) -> Option<Box<dyn Document>>;
    fn update(&self, name: String) -> ();
    fn delete(&self, name: String) -> ();
    fn create_table(&self) -> ();
    fn get_doctype(&self) -> &str {
        std::any::type_name::<Self>()
    }
}

use core::fmt::Debug;
impl Debug for dyn Document {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "Document{{{}}}", self.get_doctype())
    }
}

pub struct PlaceHolder {}
impl Document for PlaceHolder {
    // Since PlaceHolder implements Document
    // Till we provide default implementation, we need to implement all methods
    fn list(&self) -> Vec<Box<dyn Document>> {
        vec![]
    }
    fn get(&self, _name: String) -> Option<Box<dyn Document>> {
        None
    }
    fn delete(&self, _name: String) -> () {}
    fn update(&self, _name: String) -> () {}
    fn create(&self) -> () {}
    fn create_table(&self) -> () {}
}

#[derive(Default, Debug)]
pub struct DocType {
    name: Option<String>,
    field: Option<String>,
}
impl Document for DocType {
    fn list(&self) -> Vec<Box<dyn Document>> {
        let conn = Connection::open(SQLITE_DB_PATH).unwrap();
        let mut stmt = conn.prepare("SELECT name, field FROM DocType").unwrap();
        let mut result = Vec::new();
        let mut rows = stmt.query([]).unwrap();

        while let Some(row) = rows.next().unwrap() {
            result.push(Box::new(DocType {
                name: row.get(0).unwrap(),
                field: row.get(1).unwrap(),
            }) as Box<dyn Document>);
        }
        result
    }
    fn create(&self) -> () {
        let conn = Connection::open(SQLITE_DB_PATH).unwrap();
        let me = DocType {
            name: Some("Some Name".to_string()),
            field: Some("Some Field".to_string()),
        };
        conn.execute(
            "INSERT INTO DocType (name, field) VALUES (?1, ?2)",
            (&me.name.unwrap(), &me.field.unwrap()),
        )
        .unwrap();
    }
    fn get(&self, name: String) -> Option<Box<dyn Document>> {
        let conn = Connection::open(SQLITE_DB_PATH).unwrap();
        let mut stmt = conn
            .prepare("SELECT name, field FROM DocType WHERE name = ?1")
            .unwrap();
        let mut rows = stmt.query([name]).unwrap();
        if let Some(row) = rows.next().unwrap() {
            Some(Box::new(DocType {
                name: row.get(0).unwrap(),
                field: row.get(1).unwrap(),
            }))
        } else {
            None
        }
    }
    fn update(&self, name: String) -> () {
        let conn = Connection::open(SQLITE_DB_PATH).unwrap();
        conn.execute(
            "UPDATE DocType SET field = ?2 WHERE name = ?1",
            (name, "Another Field"),
        )
        .unwrap();
    }
    fn delete(&self, name: String) -> () {
        let conn = Connection::open(SQLITE_DB_PATH).unwrap();
        conn.execute("DELETE FROM DocType WHERE name = ?1", (name,))
            .unwrap();
    }
    fn create_table(&self) -> () {
        let conn = Connection::open(SQLITE_DB_PATH).unwrap();
        conn.execute(
            "CREATE TABLE IF NOT EXISTS DocType (
            name TEXT,
            field TEXT
        )",
            (),
        )
        .unwrap();
    }
}

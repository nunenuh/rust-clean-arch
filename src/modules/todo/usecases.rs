use std::sync::Arc;

use uuid::Uuid;

use super::domain::{ProjectLookup, Todo, TodoError, TodoId, TodoPatch, TodoRepository, TodoTitle};
use crate::shared::domain::{Clock, Ctx, Page, PageRequest};

/// Shared step: load a todo and check the caller may use its project.
/// A todo in a project you can't see is reported as `NotFound`.
async fn load_accessible(
    todos: &dyn TodoRepository,
    projects: &dyn ProjectLookup,
    ctx: &Ctx,
    id: TodoId,
) -> Result<Todo, TodoError> {
    let todo = todos.get(id).await?.ok_or(TodoError::NotFound)?;
    projects.ensure_access(ctx, todo.project_id).await.map_err(|e| match e {
        TodoError::ProjectNotFound => TodoError::NotFound,
        other => other,
    })?;
    Ok(todo)
}

// ---------- create ----------

pub struct CreateTodoInput {
    pub project_id: Uuid,
    pub title: String,
    pub description: Option<String>,
}

pub struct CreateTodo {
    todos: Arc<dyn TodoRepository>,
    projects: Arc<dyn ProjectLookup>,
    clock: Arc<dyn Clock>,
}

impl CreateTodo {
    pub fn new(todos: Arc<dyn TodoRepository>, projects: Arc<dyn ProjectLookup>, clock: Arc<dyn Clock>) -> Self {
        Self { todos, projects, clock }
    }

    #[tracing::instrument(skip(self, input), fields(request_id = %ctx.request_id, actor = %ctx.actor))]
    pub async fn execute(&self, ctx: &Ctx, input: CreateTodoInput) -> Result<Todo, TodoError> {
        // 1. validate
        let title = TodoTitle::parse(&input.title)?;
        // 2. check
        self.projects.ensure_access(ctx, input.project_id).await?;
        // 3. decide
        let todo = Todo::new(input.project_id, title, input.description, self.clock.now());
        // 5. write
        self.todos.insert(&todo).await?;
        Ok(todo)
    }
}

// ---------- get ----------

pub struct GetTodo {
    todos: Arc<dyn TodoRepository>,
    projects: Arc<dyn ProjectLookup>,
}

impl GetTodo {
    pub fn new(todos: Arc<dyn TodoRepository>, projects: Arc<dyn ProjectLookup>) -> Self {
        Self { todos, projects }
    }

    #[tracing::instrument(skip(self), fields(request_id = %ctx.request_id, actor = %ctx.actor))]
    pub async fn execute(&self, ctx: &Ctx, id: TodoId) -> Result<Todo, TodoError> {
        load_accessible(self.todos.as_ref(), self.projects.as_ref(), ctx, id).await
    }
}

// ---------- list ----------

pub struct ListTodos {
    todos: Arc<dyn TodoRepository>,
    projects: Arc<dyn ProjectLookup>,
}

impl ListTodos {
    pub fn new(todos: Arc<dyn TodoRepository>, projects: Arc<dyn ProjectLookup>) -> Self {
        Self { todos, projects }
    }

    #[tracing::instrument(skip(self), fields(request_id = %ctx.request_id, actor = %ctx.actor))]
    pub async fn execute(&self, ctx: &Ctx, project_id: Uuid, page: PageRequest) -> Result<Page<Todo>, TodoError> {
        self.projects.ensure_access(ctx, project_id).await?;
        self.todos.list_by_project(project_id, page).await
    }
}

// ---------- update ----------

pub struct UpdateTodoInput {
    pub id: TodoId,
    pub title: Option<String>,
    pub description: Option<Option<String>>,
}

pub struct UpdateTodo {
    todos: Arc<dyn TodoRepository>,
    projects: Arc<dyn ProjectLookup>,
    clock: Arc<dyn Clock>,
}

impl UpdateTodo {
    pub fn new(todos: Arc<dyn TodoRepository>, projects: Arc<dyn ProjectLookup>, clock: Arc<dyn Clock>) -> Self {
        Self { todos, projects, clock }
    }

    #[tracing::instrument(skip(self, input), fields(request_id = %ctx.request_id, actor = %ctx.actor))]
    pub async fn execute(&self, ctx: &Ctx, input: UpdateTodoInput) -> Result<Todo, TodoError> {
        let patch = TodoPatch {
            title: input.title.as_deref().map(TodoTitle::parse).transpose()?,
            description: input.description,
        };
        let mut todo = load_accessible(self.todos.as_ref(), self.projects.as_ref(), ctx, input.id).await?;
        if !todo.apply(patch, self.clock.now()) {
            return Ok(todo); // nothing to change: no write, no new version
        }
        self.todos.update(&todo).await
    }
}

// ---------- delete ----------

pub struct DeleteTodo {
    todos: Arc<dyn TodoRepository>,
    projects: Arc<dyn ProjectLookup>,
}

impl DeleteTodo {
    pub fn new(todos: Arc<dyn TodoRepository>, projects: Arc<dyn ProjectLookup>) -> Self {
        Self { todos, projects }
    }

    #[tracing::instrument(skip(self), fields(request_id = %ctx.request_id, actor = %ctx.actor))]
    pub async fn execute(&self, ctx: &Ctx, id: TodoId) -> Result<(), TodoError> {
        load_accessible(self.todos.as_ref(), self.projects.as_ref(), ctx, id).await?;
        self.todos.delete(id).await
    }
}

// ---------- mark done ----------

pub struct MarkTodoDone {
    todos: Arc<dyn TodoRepository>,
    projects: Arc<dyn ProjectLookup>,
    clock: Arc<dyn Clock>,
}

impl MarkTodoDone {
    pub fn new(todos: Arc<dyn TodoRepository>, projects: Arc<dyn ProjectLookup>, clock: Arc<dyn Clock>) -> Self {
        Self { todos, projects, clock }
    }

    #[tracing::instrument(skip(self), fields(request_id = %ctx.request_id, actor = %ctx.actor))]
    pub async fn execute(&self, ctx: &Ctx, id: TodoId) -> Result<Todo, TodoError> {
        // 2. load
        let mut todo = load_accessible(self.todos.as_ref(), self.projects.as_ref(), ctx, id).await?;
        // 3. decide (the rule lives on the entity)
        todo.mark_done(self.clock.now())?;
        // 5. write
        self.todos.update(&todo).await
    }
}

// ---------- start timer ----------

pub struct StartTodo {
    todos: Arc<dyn TodoRepository>,
    projects: Arc<dyn ProjectLookup>,
    clock: Arc<dyn Clock>,
}

impl StartTodo {
    pub fn new(todos: Arc<dyn TodoRepository>, projects: Arc<dyn ProjectLookup>, clock: Arc<dyn Clock>) -> Self {
        Self { todos, projects, clock }
    }

    #[tracing::instrument(skip(self), fields(request_id = %ctx.request_id, actor = %ctx.actor))]
    pub async fn execute(&self, ctx: &Ctx, id: TodoId) -> Result<Todo, TodoError> {
        // 2. load
        let mut todo = load_accessible(self.todos.as_ref(), self.projects.as_ref(), ctx, id).await?;
        // 3. decide (the rule lives on the entity)
        todo.start(self.clock.now())?;
        // 5. write
        self.todos.update(&todo).await
    }
}

// ---------- stop timer ----------

pub struct StopTodo {
    todos: Arc<dyn TodoRepository>,
    projects: Arc<dyn ProjectLookup>,
    clock: Arc<dyn Clock>,
}

impl StopTodo {
    pub fn new(todos: Arc<dyn TodoRepository>, projects: Arc<dyn ProjectLookup>, clock: Arc<dyn Clock>) -> Self {
        Self { todos, projects, clock }
    }

    #[tracing::instrument(skip(self), fields(request_id = %ctx.request_id, actor = %ctx.actor))]
    pub async fn execute(&self, ctx: &Ctx, id: TodoId) -> Result<Todo, TodoError> {
        // 2. load
        let mut todo = load_accessible(self.todos.as_ref(), self.projects.as_ref(), ctx, id).await?;
        // 3. decide (the rule lives on the entity)
        todo.stop(self.clock.now())?;
        // 5. write
        self.todos.update(&todo).await
    }
}

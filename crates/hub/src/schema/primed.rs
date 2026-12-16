//! The answers that a list resolver reads ahead for the fields of its page, one table for each
//! request (API-005). The schema's loaders stay the owners of each read: [`warm`] calls a loader
//! once for the whole page, [`store`] keeps what the list already computed, and [`load_one`]
//! answers a field from the table, or through the schema's loader as before for a key that the
//! table does not hold. Only a query fills the table, so a mutation and a subscription always
//! read anew, and no answer outlives its request.

use std::{
    any::{Any, TypeId},
    collections::{HashMap, HashSet},
    hash::{BuildHasher, Hash},
    sync::{Arc, Mutex, PoisonError},
};

use async_graphql::{
    Context, Lookahead, Name, Request, Result, ServerResult, Value,
    dataloader::{DataLoader, Loader},
    extensions::{Extension, ExtensionContext, ExtensionFactory, NextPrepareRequest},
    parser::types::OperationType,
};

use crate::api_errors::schema_dependency;

/// Gives each GraphQL request its own empty table of answers.
pub struct Primed;

impl ExtensionFactory for Primed {
    fn create(&self) -> Arc<dyn Extension> {
        Arc::new(Tables)
    }
}

struct Tables;

#[async_graphql::async_trait::async_trait]
impl Extension for Tables {
    async fn prepare_request(
        &self,
        ctx: &ExtensionContext<'_>,
        request: Request,
        next: NextPrepareRequest<'_>,
    ) -> ServerResult<Request> {
        next.run(ctx, request.data(Answers::default())).await
    }
}

/// The answers of one request: for each loader and key type, the answer of each key read ahead.
#[derive(Default)]
struct Answers(Mutex<HashMap<TypeId, Box<dyn Any + Send>>>);

type Answer<T, K> = Result<Option<<T as Loader<K>>::Value>, <T as Loader<K>>::Error>;
type Table<T, K> = HashMap<K, Answer<T, K>>;

impl Answers {
    fn with_table<T, K, R>(&self, work: impl FnOnce(&mut Table<T, K>) -> R) -> Option<R>
    where
        T: Loader<K>,
        K: Send + Sync + Hash + Eq + Clone + 'static,
    {
        let mut tables = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let table = tables
            .entry(TypeId::of::<(T, K)>())
            .or_insert_with(|| Box::new(Table::<T, K>::new()));
        table.downcast_mut::<Table<T, K>>().map(work)
    }
}

/// The table of a query; none for a mutation, a subscription or a schema without [`Primed`].
fn fillable<'a>(ctx: &Context<'a>) -> Option<&'a Answers> {
    if ctx.query_env.operation.node.ty != OperationType::Query {
        return None;
    }
    ctx.data_opt::<Answers>()
}

/// True when the request can hold answers read ahead, so that a list resolver can skip the work.
#[must_use]
pub fn is_fillable(ctx: &Context<'_>) -> bool {
    fillable(ctx).is_some()
}

/// Keeps the answer of `read` for each of `keys`: none for a key that `read` leaves out, the
/// same error for each key when `read` failed, as the loader would give it.
pub fn store<T, K, S>(
    ctx: &Context<'_>,
    keys: &[K],
    read: Result<HashMap<K, T::Value, S>, T::Error>,
) where
    T: Loader<K>,
    K: Send + Sync + Hash + Eq + Clone + 'static,
    S: BuildHasher,
{
    let Some(answers) = fillable(ctx) else {
        return;
    };
    answers.with_table::<T, K, _>(|table| match read {
        Ok(mut found) => {
            for key in keys {
                table.insert(key.clone(), Ok(found.remove(key)));
            }
        }
        Err(error) => {
            for key in keys {
                table.insert(key.clone(), Err(error.clone()));
            }
        }
    });
}

/// Reads `keys` through the schema's loader of `T` in one call, with no batch window, for a list
/// resolver that needs the values before it [`store`]s them.
///
/// # Errors
/// The outer error when the schema has no loader of `T`; the inner one is the loader's.
pub async fn read<T, K>(
    ctx: &Context<'_>,
    keys: &[K],
) -> Result<Result<HashMap<K, T::Value>, T::Error>>
where
    T: Loader<K>,
    K: Send + Sync + Hash + Eq + Clone + 'static,
{
    Ok(schema_dependency::<DataLoader<T>>(ctx)?
        .loader()
        .load(keys)
        .await)
}

/// [`read`] then [`store`]: each of `keys` once, in one call.
///
/// # Errors
/// When the schema has no loader of `T`.
pub async fn warm<T, K>(ctx: &Context<'_>, keys: impl IntoIterator<Item = K>) -> Result<()>
where
    T: Loader<K>,
    K: Send + Sync + Hash + Eq + Clone + 'static,
{
    if !is_fillable(ctx) {
        return Ok(());
    }
    let keys: Vec<K> = keys
        .into_iter()
        .collect::<HashSet<K>>()
        .into_iter()
        .collect();
    if keys.is_empty() {
        return Ok(());
    }
    let found = read::<T, K>(ctx, &keys).await?;
    store::<T, K, _>(ctx, &keys, found);
    Ok(())
}

/// The answer read ahead for `key`, for each field that asks it (devices of one site share their
/// site); else the answer of the schema's loader of `T`.
///
/// # Errors
/// The outer error when the schema has no loader of `T`; the inner one is the loader's.
pub async fn load_one<T, K>(ctx: &Context<'_>, key: K) -> Result<Answer<T, K>>
where
    T: Loader<K>,
    K: Send + Sync + Hash + Eq + Clone + 'static,
{
    let kept = ctx
        .data_opt::<Answers>()
        .and_then(|answers| answers.with_table::<T, K, _>(|table| table.get(&key).cloned()))
        .flatten();
    if let Some(answer) = kept {
        return Ok(answer);
    }
    Ok(schema_dependency::<DataLoader<T>>(ctx)?.load_one(key).await)
}

/// The value of the argument `name` of the first field that `field` selects, variables applied.
#[must_use]
pub fn argument(field: &Lookahead<'_>, name: &str) -> Option<Value> {
    let selected = field.selection_fields();
    let arguments = selected.first()?.arguments().ok()?;
    arguments
        .into_iter()
        .find(|(each, _)| Name::as_str(each) == name)
        .map(|(_, value)| value)
}

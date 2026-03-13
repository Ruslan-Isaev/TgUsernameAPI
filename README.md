# tg-resolver

Полностью асинхронный REST API на Rust, который резолвит Telegram username → user_id через **MTProto** (не Bot HTTP API).

## Стек

| Crate | Роль |
|---|---|
| `axum` | HTTP-фреймворк |
| `tokio` | Async runtime |
| `grammers-client` | MTProto-клиент (аналог Telethon на Rust) |
| `serde / serde_json` | Сериализация |
| `anyhow / thiserror` | Обработка ошибок |
| `tracing` | Логирование |
| `dotenvy` | Загрузка `.env` |

## Быстрый старт

### 1. Получи учётные данные

| Переменная | Где взять |
|---|---|
| `TG_API_ID` | https://my.telegram.org/apps |
| `TG_API_HASH` | https://my.telegram.org/apps |
| `TG_BOT_TOKEN` | [@BotFather](https://t.me/BotFather) |

### 2. Настрой окружение

```bash
cp .env.example .env
# Заполни .env своими значениями
```

### 3. Запусти

```bash
cargo run --release
```

Сервер стартует на `http://127.0.0.1:8080`.

## API

### `GET /getUserID?username=<username>`

**Параметры:**

| Параметр | Тип | Описание |
|---|---|---|
| `username` | string | Telegram username (с `@` или без) |

**Пример запроса:**
```
GET http://localhost:8080/getUserID?username=durov
```

**Успешный ответ (200):**
```json
{
  "user_id": 1234567,
  "username": "durov"
}
```

**Ошибки:**

| Статус | Причина |
|---|---|
| 400 | Не передан `username` |
| 404 | Пользователь не найден |
| 502 | Ошибка связи с Telegram MTProto |

## Архитектура

```
src/
├── main.rs      — точка входа, запуск Tokio + Axum
├── state.rs     — AppState (Arc<MtprotoClient>), shared между хендлерами
├── mtproto.rs   — обёртка над grammers: connect(), resolve_username()
├── routes.rs    — GET /getUserID хендлер
└── error.rs     — AppError → HTTP-ответы через IntoResponse
```

**Поток запроса:**
```
HTTP GET /getUserID?username=durov
  → routes::get_user_id()
    → MtprotoClient::resolve_username("durov")
      → grammers client.resolve_username()  [MTProto TL-запрос]
    ← (user_id, username)
  ← JSON { "user_id": ..., "username": "durov" }
```

## Важные замечания

- **MTProto vs Bot API**: в отличие от `getChat` Bot API, MTProto позволяет резолвить произвольные username без необходимости, чтобы пользователь писал боту.  
- **Сессия**: хранится в памяти (in-memory). При перезапуске бот авторизуется заново автоматически.  

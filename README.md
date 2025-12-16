# Slowlorust - Multi-Agent HTTP/HTTPS Load Generator

Herramienta avanzada en Rust para **pruebas de carga autorizadas** usando múltiples agentes asíncronos (Tokio) que realizan solicitudes HTTP/HTTPS a servidores, con soporte completo de DNS, IPv6, TLS, keep-alive, métricas avanzadas de latencia y export de datos.

> ⚠️ **Aviso de uso responsable**
>
> Esta herramienta debe usarse **únicamente** sobre sistemas que te pertenecen o para los que tengas **permiso explícito** de hacer pruebas de carga. El uso no autorizado contra terceros, servicios públicos o infraestructura ajena es ilegal y puede tener consecuencias legales graves.

---

## Características

### Core
-  **Async runtime (Tokio)**: Miles de conexiones concurrentes sin overhead de threads
-  **DNS + IPv6**: Resuelve automáticamente `example.com:80` y soporta IPv6
-  **HTTPS/TLS**: Soporte completo con `rustls` y certificados del sistema
-  **Keep-alive**: Reutiliza conexiones para múltiples requests

### Configuración
-  **Múltiples agentes**: Configurable con `--agents`
-  **Intervalos**: Control preciso entre requests (`--interval`)
-  **Timeouts**: Configurables para connect/read/write (`--timeout`)
-  **Límite de requests**: Por agente (`--max-requests`)
-  **Métodos HTTP**: GET, POST, HEAD, PUT (`--method`)
-  **Path configurable**: Cualquier endpoint (`--path`)
-  **User-Agent custom**: Personalizable (`--user-agent`)

### Avanzado
-  **Bodies para POST/PUT**: JSON u otros formatos (`--body`)
-  **Headers custom**: Múltiples headers personalizados (`--headers`)
-  **Métricas avanzadas**: Latencia (p50/p90/p95/p99/min/max), bytes recibidos
-  **Export JSON/CSV**: Exporta métricas completas (`--export-json`, `--export-csv`)
-  **Modo verbose**: Logs detallados por agente (`-v`)
-  **Cierre limpio**: Ctrl+C con estadísticas finales

---

## Requisitos

- **Rust** 1.80+
- **Plataformas**: macOS, Linux, Windows

---

## Instalación

### Desde el código fuente

```bash
# Clonar el repositorio
git clone https://github.com/Lexharden/slowlorust.git
cd slowlorust

# Compilar en modo release
cargo build --release

# El binario estará en:
./target/release/slowlorust
```

### Mover a PATH (opcional)

```bash
# macOS/Linux
sudo cp ./target/release/slowlorust /usr/local/bin/

# Ahora puedes ejecutar desde cualquier lugar
slowlorust --help
```

---

## Uso rápido

### Básico (HTTP)
```bash
slowlorust -t 127.0.0.1:8080
```

### HTTPS
```bash
slowlorust -t example.com:443 --https
```

### Con DNS
```bash
slowlorust -t example.com:80 -a 20 -v
```

### Detener
Presiona **Ctrl+C** para detener y ver estadísticas finales.

---

## Referencia completa de flags

```bash
slowlorust --help
```

### Flags principales

| Flag | Descripción | Default | Ejemplo |
|------|-------------|---------|---------|
| `-t, --target` | Target (IP:PORT o host:port) | **Obligatorio** | `-t example.com:443` |
| `-a, --agents` | Número de agentes concurrentes | `10` | `-a 50` |
| `-i, --interval` | Intervalo entre requests (ms) | `1000` | `-i 250` |
| `-c, --timeout` | Timeout conexión/lectura/escritura (seg) | `5` | `-c 10` |
| `--max-requests` | Requests máximos por agente (0=infinito) | `0` | `--max-requests 100` |
| `-m, --method` | Método HTTP (get\|post\|head\|put) | `get` | `-m post` |
| `-p, --path` | Path del request | `/` | `-p /api/v1/status` |
| `-u, --user-agent` | User-Agent custom | `RustAgent/2.0` | `-u "MyBot/1.0"` |
| `-v, --verbose` | Logs detallados | `false` | `-v` |
| `-k, --keep-alive` | Reutilizar conexiones | `false` | `--keep-alive` |
| `--https` | Habilitar HTTPS/TLS | `false` | `--https` |
| `-b, --body` | Body para POST/PUT | `None` | `-b '{"key":"value"}'` |
| `--headers` | Headers custom (Key:Value,Key2:Value2) | `None` | `--headers "Auth:token"` |
| `--export-json` | Exportar métricas a JSON | `None` | `--export-json metrics.json` |
| `--export-csv` | Exportar métricas a CSV | `None` | `--export-csv metrics.csv` |

---

## Ejemplos de uso

### 1. Prueba básica HTTP (localhost)
```bash
slowlorust -t 127.0.0.1:8080
```

### 2. Más agentes (carga media)
```bash
slowlorust -t 127.0.0.1:8080 -a 50
```

### 3. Intervalo rápido (250ms)
```bash
slowlorust -t 127.0.0.1:8080 -i 250
```

### 4. Modo verbose (ver logs detallados)
```bash
slowlorust -t 127.0.0.1:8080 -v
```

### 5. Keep-alive (reutilizar conexiones)
```bash
slowlorust -t 127.0.0.1:8080 --keep-alive
```

### 6. Carga alta con keep-alive
```bash
slowlorust -t 127.0.0.1:8080 -a 100 -i 100 --keep-alive
```

### 7. Límite de requests (termina automáticamente)
```bash
slowlorust -t 127.0.0.1:8080 -a 10 --max-requests 1000 --keep-alive
```

### 8. Cambiar path (healthcheck)
```bash
slowlorust -t 127.0.0.1:8080 -p /health --keep-alive
```

### 9. Cambiar método HTTP
```bash
# HEAD
slowlorust -t 127.0.0.1:8080 -m head

# POST
slowlorust -t 127.0.0.1:8080 -m post
```

### 10. Timeout más agresivo
```bash
slowlorust -t 127.0.0.1:8080 -c 2
```

### 11. User-Agent custom
```bash
slowlorust -t 127.0.0.1:8080 -u "LoadTest/1.0" --keep-alive
```

### 12. HTTPS con DNS
```bash
slowlorust -t example.com:443 --https -a 20 -v
```

### 13. POST con body JSON
```bash
slowlorust -t 127.0.0.1:8080 -m post -b '{"username":"test","password":"123"}' -v
```

### 14. Headers custom (autenticación)
```bash
slowlorust -t api.example.com:443 --https --headers "Authorization:Bearer token123,X-API-Key:abc" -v
```

### 15. Headers + Body (API completa)
```bash
slowlorust -t 127.0.0.1:8080 -m post \
  -b '{"action":"test"}' \
  --headers "Content-Type:application/json,Authorization:Bearer xyz" \
  --keep-alive -v
```

### 16. Export métricas (JSON + CSV)
```bash
slowlorust -t 127.0.0.1:8080 -a 50 --max-requests 1000 \
  --export-json results.json \
  --export-csv results.csv
```

### 17. Burst corto y medible
```bash
slowlorust -t 127.0.0.1:8080 -a 20 -i 50 --max-requests 200 --keep-alive -v \
  --export-json burst.json
```

### 18. IPv6
```bash
slowlorust -t [::1]:8080 -a 10 -v
```

### 19. DNS con múltiples agentes
```bash
slowlorust -t google.com:80 -a 5 --max-requests 10 -v
```

### 20. Prueba completa (HTTPS + métricas + límite)
```bash
slowlorust -t example.com:443 --https \
  -a 30 -i 200 --max-requests 500 \
  --keep-alive -v \
  --export-json full_test.json \
  --export-csv full_test.csv
```

---

## Salida esperada

### Durante la ejecución
```
Starting 10 agents targeting 127.0.0.1:8080 (resolved to 127.0.0.1:8080)
Method: GET | Path: / | Interval: 1000ms | HTTPS: false
Press Ctrl+C to stop

=== Statistics ===
Requests sent: 245
Requests failed: 0
Connections established: 10
Connections failed: 0
Total bytes received: 123456 bytes

=== Latency (ms) ===
Min: 1.23
P50: 5.67
P90: 12.34
P95: 15.89
P99: 23.45
Max: 45.67
```

### Al presionar Ctrl+C
```
Shutting down gracefully...

=== Statistics ===
[estadísticas finales]

Metrics exported to JSON: metrics.json
Metrics exported to CSV: metrics.csv
```

---

## Arquitectura del código (modular)

```
src/
├── main.rs         # Orquestador: CLI, spawn agentes, Ctrl+C, monitor
├── cli.rs          # Args (clap) y HttpMethod enum
├── agent.rs        # Lógica del agente (loop async, reconexión, keep-alive)
├── connection.rs   # establish_connection + send_request (TCP/TLS + IO)
├── http.rs         # build_request (construye string HTTP/1.1)
├── stats.rs        # Contadores atómicos, histograma latencia, export JSON/CSV
├── resolver.rs     # Resolución DNS (IPv4/IPv6)
└── tls.rs          # Configuración TLS/rustls
```

### Conceptos clave
- **`Arc<Args>`**: Configuración compartida entre tasks sin clonar strings
- **`Arc<Stats>`**: Contadores globales atómicos + histograma de latencia
- **`Arc<AtomicBool>`**: Señal de apagado coordinado entre tasks
- **Tokio runtime**: Async/await para miles de conexiones concurrentes
- **HDR Histogram**: Percentiles precisos de latencia (p50/p90/p95/p99)

---

## Troubleshooting

### Error: "Could not resolve: example.com:80"
- Verifica tu conexión a internet
- Prueba con IP directa: `slowlorust -t 93.184.216.34:80`

### Error: "Connection timeout"
- Sube el timeout: `slowlorust -t 127.0.0.1:8080 -c 10`
- Verifica que el servidor esté corriendo

### No veo tráfico en el servidor
1. Verifica que el servidor esté escuchando:
   ```bash
   curl -v http://127.0.0.1:8080/
   ```
2. Usa modo verbose:
   ```bash
   slowlorust -t 127.0.0.1:8080 -v
   ```

### Demasiados "connection failed"
- **Sube el timeout**: `-c 10`
- **Baja agentes**: `-a 5`
- **Aumenta intervalo**: `-i 2000`
- Verifica límites del sistema:
  ```bash
  # macOS/Linux
  ulimit -n
  ulimit -n 10000  # Aumentar límite de file descriptors
  ```

### Error TLS/HTTPS
- Verifica que el servidor soporte HTTPS
- Prueba sin `--https` primero
- Verifica certificados:
  ```bash
  openssl s_client -connect example.com:443
  ```

### Latencias en 0 o NaN
- Asegúrate de que el servidor responda (no solo acepte conexiones)
- Usa `-v` para ver si se reciben bytes

---

## Métricas exportadas

### JSON (`--export-json`)
```json
{
  "requests_sent": 1000,
  "requests_failed": 5,
  "connections_established": 50,
  "connections_failed": 2,
  "total_bytes_received": 5242880,
  "latency_p50_ms": 12.34,
  "latency_p90_ms": 23.45,
  "latency_p95_ms": 34.56,
  "latency_p99_ms": 56.78,
  "latency_max_ms": 123.45,
  "latency_min_ms": 1.23
}
```

### CSV (`--export-csv`)
```csv
metric,value
requests_sent,1000
requests_failed,5
connections_established,50
connections_failed,2
total_bytes_received,5242880
latency_p50_ms,12.34
latency_p90_ms,23.45
latency_p95_ms,34.56
latency_p99_ms,56.78
latency_max_ms,123.45
latency_min_ms,1.23
```

---

## Casos de uso

### 1. Prueba de carga básica
```bash
slowlorust -t 127.0.0.1:8080 -a 50 --max-requests 10000 --export-json load_test.json
```

### 2. Stress test (máxima carga)
```bash
slowlorust -t 127.0.0.1:8080 -a 500 -i 10 --keep-alive -v
```

### 3. Prueba de latencia
```bash
slowlorust -t api.example.com:443 --https -a 10 -i 1000 --max-requests 100 --export-csv latency.csv
```

### 4. Prueba de API REST
```bash
slowlorust -t 127.0.0.1:3000 -m post -p /api/users \
  -b '{"name":"test"}' \
  --headers "Content-Type:application/json" \
  -a 20 --max-requests 500 --export-json api_test.json
```

### 5. Healthcheck monitoring
```bash
slowlorust -t production.example.com:443 --https -p /health \
  -a 5 -i 5000 --max-requests 100 -v
```

---

## 🛠Desarrollo

### Compilar en debug
```bash
cargo build
./target/debug/slowlorust --help
```

### Ejecutar tests
```bash
cargo test
```

### Linter
```bash
cargo clippy
```

### Formatear código
```bash
cargo fmt
```

---

## Contribuciones

Las contribuciones son bienvenidas. Por favor:
1. Fork el proyecto
2. Crea una rama (`git checkout -b feature/nueva-funcionalidad`)
3. Commit tus cambios (`git commit -am 'Agrega nueva funcionalidad'`)
4. Push a la rama (`git push origin feature/nueva-funcionalidad`)
5. Abre un Pull Request

---

## Disclaimer legal

Esta herramienta está diseñada exclusivamente para:
- Pruebas de carga en **tus propios sistemas**
- Evaluación de rendimiento con **permiso explícito**
- Propósitos educativos en **entornos controlados**

**NO** uses esta herramienta para:
- Ataques DDoS
- Pruebas no autorizadas
- Cualquier actividad ilegal

El autor no se hace responsable del uso indebido de esta herramienta.

---

**Hecho con ❤️ y Rust 🦀**

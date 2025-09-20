# Установка MCPB Claude Extension

## Автоматическая установка (.mcpb файл)

1. **Скачать**: `mcpb-claude-extension.mcpb` (1.8MB)
2. **Открыть Claude Desktop**
3. **Перейти**: Extensions → Install Extension
4. **Выбрать**: `mcpb-claude-extension.mcpb`
5. **Установить**: Следовать инструкциям

## Ручная установка (если .mcpb не работает)

1. **Скопировать binary**:
   ```
   C:\Users\Dev\.claude\mcpb-claude-extension\mcpb-server.exe
   ```

2. **Добавить в Claude Desktop config**:

   Открыть файл конфигурации Claude Desktop и добавить:
   ```json
   {
     "mcpServers": {
       "mcpb-claude-extension": {
         "command": "C:\\Users\\Dev\\.claude\\mcpb-claude-extension\\mcpb-server.exe",
         "args": []
       }
     }
   }
   ```

3. **Перезапустить Claude Desktop**

## Проверка работы

После установки в Claude Desktop появятся инструменты:
- `task-orchestrator-create-task`
- `code-analyzer-analyze-code`
- `security-manager-scan-vulnerabilities`
- `performance-optimizer-analyze-performance`
- `data-processor-process-data`
- И еще 25+ инструментов от всех агентов

## Использование

Пример:
```
Используй task-orchestrator-create-task чтобы создать задачу "Анализ безопасности проекта" с приоритетом high
```

## Устранение проблем

Если не работает:
1. Проверить что файл `mcpb-server.exe` существует
2. Проверить права доступа к файлу
3. Перезапустить Claude Desktop
4. Проверить логи Claude Desktop

## Список всех агентов

1. **task-orchestrator** - Координация задач
2. **code-analyzer** - Анализ кода
3. **security-manager** - Безопасность
4. **performance-optimizer** - Оптимизация
5. **data-processor** - Обработка данных
6. **network-coordinator** - Сеть
7. **resource-manager** - Ресурсы
8. **error-handler** - Ошибки
9. **config-manager** - Конфигурации
10. **log-analyzer** - Логи
11. **deployment-manager** - Развертывание
12. **monitoring-agent** - Мониторинг
13. **backup-agent** - Резервное копирование
14. **ai-coordinator** - ИИ координация
15. **workflow-engine** - Рабочие процессы
16. **integration-manager** - Интеграции
17. **database-manager** - Базы данных
18. **api-gateway** - API шлюз
19. **master-coordinator** - Главный координатор
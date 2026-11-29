#!/usr/bin/env python3
# -*- coding: utf-8 -*-

import sys
import argparse
import re
import json
import socket
from pathlib import Path

# Словари для перевода чисел
NUMBER_WORDS = {
    'ru': {
        'ноль': 0, 'один': 1, 'два': 2, 'три': 3, 'четыре': 4, 'пять': 5,
        'шесть': 6, 'семь': 7, 'восемь': 8, 'девять': 9, 'десять': 10
    },
    'en': {
        'zero': 0, 'one': 1, 'two': 2, 'three': 3, 'four': 4, 'five': 5,
        'six': 6, 'seven': 7, 'eight': 8, 'nine': 9, 'ten': 10
    }
}

def parse_number(word):
    # Проверяем, является ли это числом
    if word.isdigit():
        num = int(word)
        if 0 <= num <= 255:
            return num
    # Проверяем, является ли это словом-числом
    for lang, words in NUMBER_WORDS.items():
        if word in words:
            num = words[word]
            if 0 <= num <= 255:
                return num
    return None

def process_line(line):
    # Убираем лишние пробелы и приводим к нижнему регистру
    line = line.strip().lower()
    
    # Если строка пустая, возвращаем None
    if not line:
        return None
    
    # Схлопываем множественные пробелы
    line = re.sub(r'\s+', ' ', line)
    
    parts = line.split()
    command = parts[0]
    
    # Обработка команд
    if command in ['противоракетная', 'ecm']:
        return 'ecm'
    elif command in ['запуск', 'пуск', 'launch', 'missile']:
        return 'missile'
    elif command in ['открыть', 'open', 'fire']:
        return 'fire'
    elif command in ['посадка', 'стыковка', 'dock', 'docking']:
        return 'dock'
    elif command in ['ремонт', 'repair']:
        return 'repair'
    elif command in ['рынок', 'market']:
        return 'market'
    elif command in ['статус', 'status']:
        return 'status'
    elif command in ['гиперпрыжок', 'прыжок', 'hyperspace', 'jump']:
        if len(parts) > 1:
            num = parse_number(parts[1])
            if num is not None:
                return f'jump {num}'
    elif command in ['покупка', 'купить', 'buy']:
        if len(parts) > 2:
            item = parse_number(parts[1])
            quantity = parse_number(parts[2])
            if item is not None and quantity is not None:
                return f'buy {item} {quantity}'
    elif command in ['сохранение', 'save']:
        if len(parts) > 1:
            return f'save {parts[1]}'
        else:
            return 'save elite.sav'
    elif command in ['загрузка', 'load']:
        return 'load elite.sav'
    
    # Если ничего не совпало
    return f'voice: unknown phrase "{line}"'

def live(args):
    # vosk и sounddevice импортируются только для live-режима
    try:
        import vosk
        import sounddevice
    except ImportError:
        sys.stderr.write('voice: vosk/sounddevice not installed\n')
        sys.exit(2)

    # Путь к модели: --model, иначе стандартный каталог _setup/voice/models
    if args.model:
        model_path = Path(args.model)
    else:
        model_path = (Path(__file__).resolve().parents[3]
                      / '_setup' / 'voice' / 'models' / 'vosk-model-small-ru-0.22')

    if not model_path.is_dir():
        sys.stderr.write(f'voice: model not found: {model_path}\n')
        sys.exit(2)

    # Грамматика распознавания: фразы ru + числа ru/en + фразы en
    grammar = [
        'противоракетная система', 'запуск ракеты', 'пуск ракеты',
        'открыть огонь', 'посадка', 'стыковка', 'гиперпрыжок', 'прыжок',
        'покупка', 'купить', 'ремонт', 'рынок', 'статус', 'сохранение',
        'загрузка',
    ]
    grammar += list(NUMBER_WORDS['ru'].keys())
    grammar += list(NUMBER_WORDS['en'].keys())
    grammar += [
        'ecm', 'launch missile', 'fire missile', 'open fire', 'fire',
        'dock', 'docking', 'repair', 'market', 'status', 'hyperspace',
        'jump', 'buy', 'save', 'load',
    ]

    model = vosk.Model(str(model_path))
    rec = vosk.KaldiRecognizer(model, 16000, json.dumps(grammar, ensure_ascii=False))

    try:
        with sounddevice.RawInputStream(samplerate=16000, blocksize=4000,
                                        dtype='int16', channels=1) as stream:
            while True:
                data = stream.read(4000)[0]
                if not rec.AcceptWaveform(bytes(data)):
                    continue

                text = json.loads(rec.Result()).get('text', '').strip()
                if not text:
                    continue

                cmd = process_line(text)
                if cmd is None:
                    continue

                # Нераспознанная фраза — печатаем как есть
                if cmd.startswith('voice: unknown phrase'):
                    print(cmd)
                    continue

                try:
                    sock = socket.create_connection((args.host, args.port), timeout=2)
                    try:
                        sock.sendall((cmd + '\n').encode())
                    finally:
                        sock.close()
                except OSError:
                    sys.stderr.write(
                        f'voice: game not listening on {args.host}:{args.port}\n')
                    continue

                print(f'voice: {cmd}')
    except KeyboardInterrupt:
        print('voice: stopped')
        sys.exit(0)

def main():
    # Настройка кодировок
    sys.stdin.reconfigure(encoding="utf-8")
    sys.stdout.reconfigure(encoding="utf-8")
    
    parser = argparse.ArgumentParser()
    parser.add_argument('--dry-run', action='store_true', help='Dry run mode')
    parser.add_argument('--model', help='Model name')
    parser.add_argument('--host', default='127.0.0.1', help='Host address')
    parser.add_argument('--port', type=int, default=47890, help='Port number')
    
    args = parser.parse_args()
    
    if not args.dry_run:
        live(args)
        return
    
    # Dry run режим
    for line in sys.stdin:
        result = process_line(line)
        if result is not None:
            print(result)

if __name__ == "__main__":
    main()
#!/usr/bin/env python3
import os
import whisper
from flask import Flask, request, jsonify
from werkzeug.utils import secure_filename

app = Flask(__name__)

# 配置
UPLOAD_FOLDER = '/tmp/whisper_uploads'
ALLOWED_EXTENSIONS = {'wav', 'mp3', 'mp4', 'webm', 'ogg', 'm4a'}
os.makedirs(UPLOAD_FOLDER, exist_ok=True)

# 加载模型 - 默认使用 base.en
MODEL_NAME = os.getenv('WHISPER_MODEL', 'base.en')
print(f"Loading Whisper model: {MODEL_NAME}")
model = whisper.load_model(MODEL_NAME)
print(f"Model {MODEL_NAME} loaded successfully")

def allowed_file(filename):
    return '.' in filename and filename.rsplit('.', 1)[1].lower() in ALLOWED_EXTENSIONS

@app.route('/health', methods=['GET'])
def health():
    return jsonify({'status': 'ok', 'model': MODEL_NAME})

@app.route('/transcribe', methods=['POST'])
def transcribe():
    if 'file' not in request.files:
        return jsonify({'error': 'No file provided'}), 400

    file = request.files['file']
    if file.filename == '':
        return jsonify({'error': 'Empty filename'}), 400

    if not allowed_file(file.filename):
        return jsonify({'error': 'Invalid file type'}), 400

    # 保存文件
    filename = secure_filename(file.filename)
    filepath = os.path.join(UPLOAD_FOLDER, filename)
    file.save(filepath)

    try:
        # 转录
        result = model.transcribe(
            filepath,
            language='en',
            fp16=False  # macOS 不支持 fp16
        )

        # 清理临时文件
        os.remove(filepath)

        return jsonify({
            'text': result['text'].strip(),
            'language': result['language'],
            'segments': [
                {
                    'start': seg['start'],
                    'end': seg['end'],
                    'text': seg['text'].strip()
                }
                for seg in result['segments']
            ]
        })
    except Exception as e:
        # 清理临时文件
        if os.path.exists(filepath):
            os.remove(filepath)
        return jsonify({'error': str(e)}), 500

if __name__ == '__main__':
    port = int(os.getenv('PORT', 20001))
    app.run(host='0.0.0.0', port=port, debug=False)

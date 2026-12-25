"""
FrameForge-Engineer-1.5B-Q4.gguf — Knowledge Distillation LoRA Fine-Tuning Pipeline
===================================================================================
Takes the anonymized ChatML JSONL examples distilled from Gemini 2.5 / DeepSeek-R1 / Qwen 3
(%APPDATA%/FrameForge/distillation_dataset.jsonl) + community telemetry and fine-tunes
Qwen/Qwen2.5-1.5B-Instruct into a ~950 MB Q4_K_M GGUF specialist PC Gaming Engineer model!

Run on Google Colab (T4 / L4 / A100 / H100 GPU):
  pip install unsloth datasets trl
  python finetune_frameforge_1_5b.py --dataset distillation_dataset.jsonl
"""

import argparse
import glob
import os
from datasets import load_dataset


def main():
    parser = argparse.ArgumentParser(description="Fine-tune FrameForge-Engineer-1.5B (~950MB GGUF)")
    parser.add_argument("--dataset", default="distillation_dataset.jsonl", help="Path to distilled JSONL")
    parser.add_argument("--base_model", default="unsloth/Qwen2.5-1.5B-Instruct-bnb-4bit")
    parser.add_argument("--out_dir", default="frameforge-engineer-1.5b")
    parser.add_argument("--epochs", type=int, default=3)
    args = parser.parse_args()

    from unsloth import FastLanguageModel, is_bfloat16_supported
    from trl import SFTTrainer
    from transformers import TrainingArguments

    use_bf16 = is_bfloat16_supported()
    print(f"GPU precision mode: {'bf16' if use_bf16 else 'fp16'}")

    model, tokenizer = FastLanguageModel.from_pretrained(
        model_name=args.base_model,
        max_seq_length=2048,
        load_in_4bit=True,
    )

    model = FastLanguageModel.get_peft_model(
        model,
        r=16,
        target_modules=["q_proj", "k_proj", "v_proj", "o_proj", "gate_proj", "up_proj", "down_proj"],
        lora_alpha=16,
        lora_dropout=0,
        bias="none",
        use_gradient_checkpointing="unsloth",
    )

    dataset = load_dataset("json", data_files=args.dataset, split="train")

    def format_chat(example):
        text = tokenizer.apply_chat_template(
            example["messages"], tokenize=False, add_generation_prompt=False
        )
        return {"text": text}

    dataset = dataset.map(format_chat)

    trainer = SFTTrainer(
        model=model,
        tokenizer=tokenizer,
        train_dataset=dataset,
        dataset_text_field="text",
        max_seq_length=2048,
        args=TrainingArguments(
            per_device_train_batch_size=2,
            gradient_accumulation_steps=4,
            warmup_steps=10,
            num_train_epochs=args.epochs,
            learning_rate=2e-4,
            fp16=not use_bf16,
            bf16=use_bf16,
            logging_steps=5,
            output_dir="outputs",
        ),
    )

    trainer.train()

    # Export directly to ~950 MB 4-bit quantized GGUF ready for Ollama / llama.cpp!
    model.save_pretrained_gguf(args.out_dir, tokenizer, quantization_method="q4_k_m")

    gguf_files = sorted(
        glob.glob("**/*.gguf", recursive=True),
        key=lambda p: os.path.getsize(p),
        reverse=True,
    )
    if gguf_files:
        gguf_path = os.path.abspath(gguf_files[0])
        gguf_name = os.path.basename(gguf_path)
        modelfile_path = os.path.join(os.path.dirname(gguf_path), "Modelfile")
        with open(modelfile_path, "w", encoding="utf-8") as mf:
            mf.write(
                f'FROM "./{gguf_name}"\n'
                'TEMPLATE """{{- if .System }}<|im_start|>system\n'
                '{{ .System }}<|im_end|>\n'
                '{{- end }}\n'
                '<|im_start|>user\n'
                '{{ .Prompt }}<|im_end|>\n'
                '<|im_start|>assistant\n'
                '"""\n'
                'SYSTEM """Sen FrameForge yerel yapay zeka asistanısın. Kullanıcı hangi dilde yazarsa kesinlikle o dilde yanıt ver."""\n'
                'PARAMETER stop "<|im_end|>"\n'
                'PARAMETER stop "<|endoftext|>"\n'
                'PARAMETER temperature 0.4\n'
            )
        print(f"Done! Quantized GGUF saved to: {gguf_path}")
        print(f"Ready Modelfile saved to: {modelfile_path}")
    else:
        print(f"Done! Quantized GGUF saved under: {args.out_dir}")


if __name__ == "__main__":
    main()

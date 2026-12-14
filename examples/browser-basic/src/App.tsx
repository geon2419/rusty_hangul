import { useEffect, useState } from "react";
import "./App.css";
import initHangul, { disassemble, getChoseong } from "../../../wasm/pkg/hangul";

type WasmStatus = "loading" | "ready" | "error";

function App() {
	const [inputText, setInputText] = useState<string>("안녕하세요");
	const [result, setResult] = useState<string>("");
	const [wasmStatus, setWasmStatus] = useState<WasmStatus>("loading");

	useEffect(() => {
		let cancelled = false;

		initHangul()
			.then(() => {
				if (!cancelled) {
					setWasmStatus("ready");
				}
			})
			.catch(() => {
				if (!cancelled) {
					setWasmStatus("error");
				}
			});

		return () => {
			cancelled = true;
		};
	}, []);

	const wasmReady = wasmStatus === "ready";

	return (
		<div className="container">
			<h1>한글 WASM 데모</h1>

			<div className="form-group">
				<label htmlFor="inputText">한글 입력:</label>
				<input
					type="text"
					id="inputText"
					value={inputText}
					onChange={(e) => setInputText(e.target.value)}
				/>
			</div>

			<div className="button-group">
				<button
					type="button"
					disabled={!wasmReady}
					onClick={() => {
						if (inputText) {
							setResult(disassemble(inputText));
						}
					}}
				>
					분해하기
				</button>
				<button
					type="button"
					disabled={!wasmReady}
					onClick={() => {
						if (inputText) {
							setResult(getChoseong(inputText));
						}
					}}
				>
					초성 추출
				</button>
			</div>

			{wasmStatus === "error" && (
				<p role="alert">WASM을 초기화하지 못했습니다.</p>
			)}

			<div className="result">
				<h3>결과:</h3>
				<div>{result}</div>
			</div>
		</div>
	);
}

export default App;

export { assemble } from './assembler';
export { preprocess } from './preprocessor';
export { tokenize, stripComments, parseNumberLiteral, splitTopLevelCommas } from './lexer';
export { evaluateExpression } from './expr';
export { encodeInstruction, parseOperand } from './encoder';
export type { Token, TokenKind } from './lexer';
export type { PreprocessedLine, PreprocessResult, DirectiveMetadata } from './preprocessor';
export type { ExprContext, ExprResult, ExprSymbolInfo } from './expr';
export type { EncodeOutput, EncodeOptions, ParsedOperand, MemOperand } from './encoder';

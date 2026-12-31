import ts from "typescript";

const reserved = new Set("as async await break const continue crate dyn else enum extern false fn for gen if impl in let loop match mod move mut pub ref return self static struct super trait true try type unsafe use where while abstract become box do final macro override priv typeof unsized virtual yield".split(" "));

export function rustName(name) {
  const clean = name
    .replace(/([A-Z]+)([A-Z][a-z])/g, "$1_$2")
    .replace(/([a-z0-9])([A-Z])/g, "$1_$2")
    .replace(/[^a-zA-Z0-9_]+/g, "_")
    .replace(/_+/g, "_")
    .replace(/^_+|_+$/g, "")
    .toLowerCase();
  if (!clean) return "unnamed";
  return /^\d/.test(clean) || reserved.has(clean) ? `ts_${clean}` : clean;
}


export function tsSignature(node, name, source) {
  const generics = node.typeParameters?.length
    ? `<${node.typeParameters.map((param) => param.getText(source)).join(", ")}>`
    : "";
  const parameters = node.parameters.map((param) => param.getText(source)).join(", ");
  return `${name}${generics}(${parameters})${node.type ? `: ${node.type.getText(source)}` : ""}`;
}

export function rustType(node, borrowed, shared) {
  const json = borrowed ? "&serde_json::Value" : "serde_json::Value";
  if (!node) return json;
  switch (node.kind) {
    case ts.SyntaxKind.StringKeyword: return borrowed ? "&str" : "String";
    case ts.SyntaxKind.NumberKeyword: return "f64";
    case ts.SyntaxKind.BooleanKeyword: return "bool";
    case ts.SyntaxKind.VoidKeyword:
    case ts.SyntaxKind.UndefinedKeyword: return "()";
    case ts.SyntaxKind.TypePredicate: return node.assertsModifier ? "()" : "bool";
  }
  if (ts.isParenthesizedTypeNode(node) || ts.isTypeOperatorNode(node)) return rustType(node.type, borrowed, shared);
  if (ts.isLiteralTypeNode(node)) {
    if (ts.isStringLiteral(node.literal)) return borrowed ? "&str" : "String";
    if (ts.isNumericLiteral(node.literal)) return "f64";
    if ([ts.SyntaxKind.TrueKeyword, ts.SyntaxKind.FalseKeyword].includes(node.literal.kind)) return "bool";
  }
  if (ts.isUnionTypeNode(node)) {
    const present = node.types.filter((type) =>
      type.kind !== ts.SyntaxKind.UndefinedKeyword &&
      !(ts.isLiteralTypeNode(type) && type.literal.kind === ts.SyntaxKind.NullKeyword));
    if (present.length === 1 && present.length < node.types.length) return option(rustType(present[0], borrowed, shared));
    const types = present.map((type) => rustType(type, borrowed, shared));
    if (types.length && types.every((type) => type === types[0])) {
      return present.length < node.types.length ? option(types[0]) : types[0];
    }
  }
  if (ts.isArrayTypeNode(node)) return arrayType(node.elementType, borrowed, shared);
  if (ts.isTypeReferenceNode(node)) {
    const name = node.typeName.getText();
    if (name === "Promise" && node.typeArguments?.length === 1) return rustType(node.typeArguments[0], borrowed, shared);
    if (["Array", "ReadonlyArray"].includes(name) && node.typeArguments?.length === 1) {
      return arrayType(node.typeArguments[0], borrowed, shared);
    }
    if (Object.hasOwn(shared, name)) return borrowed ? `&${shared[name]}` : shared[name];
  }
  return json;
}

function arrayType(node, borrowed, shared) {
  const element = rustType(node, false, shared);
  return borrowed ? `&[${element}]` : `Vec<${element}>`;
}

function option(type) {
  return type.startsWith("Option<") ? type : `Option<${type}>`;
}

function functionName(node, source) {
  if (node.name) return node.name.getText(source);
  if (ts.isConstructorDeclaration(node)) return "new";
  const parent = node.parent;
  if (ts.isVariableDeclaration(parent) || ts.isPropertyAssignment(parent) || ts.isPropertyDeclaration(parent)) {
    return parent.name.getText(source);
  }
  const position = source.getLineAndCharacterOfPosition(node.getStart(source));
  return `callback_${position.line + 1}_${position.character + 1}`;
}

export function renderStubs(source, shared) {
  const names = new Map();
  const stubs = [];
  function visit(node, scope) {
    let childScope = scope;
    if (ts.isClassLike(node) || ts.isModuleDeclaration(node)) {
      childScope = [...scope, node.name?.getText(source) ?? "class"];
    }
    if (ts.isFunctionLike(node) && (node.body || ts.isFunctionDeclaration(node) ||
        ts.isMethodDeclaration(node) || ts.isConstructorDeclaration(node))) {
      const name = functionName(node, source);
      childScope = [...scope, name];
      const prefix = rustName(childScope.join("_"));
      const suffix = (names.get(prefix) ?? 0) + 1;
      names.set(prefix, suffix);
      const rust = suffix === 1 ? prefix : `${prefix}_${suffix}`;
      const signature = tsSignature(node, name, source);
      const args = node.parameters.map((param, i) => {
        let type = rustType(param.type, true, shared);
        if (param.questionToken || param.initializer) type = option(type);
        const binding = ts.isIdentifier(param.name) ? rustName(param.name.text) : "binding";
        return `_${binding}_${i + 1}: ${type}`;
      }).join(", ");
      const lint = node.parameters.length > 7 ? '#[allow(clippy::too_many_arguments)]\n' : "";
      stubs.push(`/// \`\`\`typescript\n${signature.split("\n").map((line) => "/// " + line.trimEnd()).join("\n")}\n/// \`\`\`\n${lint}pub fn ${rust}(${args}) -> crate::StubResult<${rustType(node.type, false, shared)}> {\n    crate::stub(SOURCE, ${JSON.stringify(name)})\n}`);
    }
    ts.forEachChild(node, (child) => visit(child, childScope));
  }
  visit(source, []);
  return stubs;
}

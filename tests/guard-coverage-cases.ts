export const releasedGuardCases = [
  {
    path: "example.go",
    positive: 'package x\nimport old "io/ioutil"\nfunc f() { old.ReadAll(r) }',
    negative:
      'package x\nimport old "example.org/io/ioutil"\nfunc f() { old.ReadAll(r); _ = "io/ioutil" }\n// import "io/ioutil"',
    rules: ["go.api.io-ioutil.deprecated"],
    findingCount: 1,
  },
  {
    path: "Demo.java",
    positive:
      "import com.mysql.jdbc.Driver;\nimport org.apache.log4j.Logger;\nimport jdk.nashorn.api.scripting.NashornScriptEngineFactory;",
    negative: [
      "import other.com.mysql.jdbc.Driver;",
      "import other.org.apache.log4j.Logger;",
      "import other.jdk.nashorn.api.scripting.NashornScriptEngineFactory;",
      "// import com.mysql.jdbc.Driver;",
      'class Demo { String s = "import org.apache.log4j.Logger;"; }',
    ].join("\n"),
    rules: [
      "java.maven.mysql.mysql-connector-java.relocated",
      "java.maven.org.slf4j.slf4j-log4j12.relocated",
      "java.api.nashorn.removed",
    ],
    findingCount: 3,
  },
  {
    path: "Demo.cs",
    positive: [
      "using Legacy = Microsoft.WindowsAzure.Storage.CloudStorageAccount;",
      "class Demo { void Run() {",
      "  Legacy.Parse(s);",
      "  new Microsoft.Azure.Documents.Client.DocumentClient(uri, key);",
      "  new Microsoft.Azure.ServiceBus.QueueClient(connection, path);",
      "  new Microsoft.Azure.Storage.Blob.CloudBlockBlob(uri);",
      "  new System.Runtime.Serialization.Formatters.Binary.BinaryFormatter().Serialize(stream, value);",
      "} }",
    ].join("\n"),
    negative: [
      "using Legacy = Other.Storage.CloudStorageAccount;",
      "class Demo { void Run() {",
      "  Legacy.Parse(s);",
      "  new Other.Documents.Client.DocumentClient(uri, key);",
      "  new Other.ServiceBus.QueueClient(connection, path);",
      "  new Other.Storage.Blob.CloudBlockBlob(uri);",
      "  new Other.Formatters.Binary.BinaryFormatter().Serialize(stream, value);",
      '  var text = "new Microsoft.Azure.ServiceBus.QueueClient(connection, path)";',
      "  // new Microsoft.Azure.Documents.Client.DocumentClient(uri, key);",
      "} }",
    ].join("\n"),
    rules: [
      "dotnet.package.windowsazure-storage.deprecated",
      "dotnet.package.microsoft-azure-documentdb.deprecated",
      "dotnet.package.microsoft-azure-servicebus.deprecated",
      "dotnet.package.microsoft-azure-storage-blob.deprecated",
      "dotnet.api.binaryformatter.deprecated",
      "dotnet.api.binaryformatter.removed",
    ],
    findingCount: 7,
  },
];

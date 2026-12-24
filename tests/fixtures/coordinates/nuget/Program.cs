using System;
using Polly;
using StackExchange.Redis;

Policy.Handle<Exception>().Retry().Execute(() => Console.WriteLine(ConfigurationOptions.Parse("localhost:6379").EndPoints.Count));

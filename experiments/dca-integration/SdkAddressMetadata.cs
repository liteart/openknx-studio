// SPDX-License-Identifier: Apache-2.0
// Fixed address compatibility research. Target bytes are never loaded as code.
using System;
using System.IO;
using System.Linq;
using System.Reflection;
using System.Reflection.Emit;
using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using System.Collections.Generic;
using System.Collections.Immutable;
using System.Security.Cryptography;
using System.Text.Json;

namespace Task202
{
    public static class SdkAddressMetadata
    {
        static readonly string[] Files =
        {
            "Knx.Ets.Sdk.dll",
            "Knx.Ets.ObjectModel.dll"
        };
        static readonly int[] Sizes =
        {
            6979024,
            14204880
        };
        static readonly string[] Hashes =
        {
            "7d28a8d549dd25b08fe798b8e0ee072eb5d5916713808f7ceffa1c35eaf7d989",
            "73ffaaa97640a4207819c182101d23d3da73d4c983056f5bca5881c0f02eda8a"
        };
        static readonly string[] AssemblyNames =
        {
            "Knx.Ets.Sdk",
            "Knx.Ets.ObjectModel"
        };
        const string SdkDevice = "Knx.Ets.Sdk.Project.Device", OmDevice = "Knx.Ets.ObjectModel.Project.Device";
        static Exception Fail(string code)
        {
            return new InvalidDataException("DCAADDRESS_" + code);
        }

        static void Need(bool condition, string code)
        {
            if (!condition)
                throw Fail(code);
        }

        static Dictionary<string, object> Obj(params object[] pairs)
        {
            var result = new Dictionary<string, object>();
            for (int i = 0; i < pairs.Length; i += 2)
                result.Add((string)pairs[i], pairs[i + 1]);
            return result;
        }

        static string Hex(int token)
        {
            return token.ToString("X8");
        }

        static string Hash(byte[] data)
        {
            return Convert.ToHexString(SHA256.HashData(data)).ToLowerInvariant();
        }

        static string Text(MetadataReader r, StringHandle h)
        {
            string value = r.GetString(h);
            Need(value.Length <= 1024, "STRING_LIMIT");
            return value;
        }

        static byte[] Pin(string path, string hash, int slot)
        {
            Need(hash == Hashes[slot], "INPUT_HASH_ARGUMENT");
            Need(Path.IsPathFullyQualified(path) && !path.StartsWith("//", StringComparison.Ordinal) && !path.StartsWith("\\\\", StringComparison.Ordinal), "LOCAL_PATH");
            var info = new FileInfo(path);
            Need(info.Exists && info.Length == Sizes[slot] && (info.Attributes & FileAttributes.ReparsePoint) == 0, "INPUT_FILE");
            byte[] data = new byte[Sizes[slot]];
            using (var stream = new FileStream(path, FileMode.Open, FileAccess.Read, FileShare.Read))
            {
                Need(stream.Length == data.Length, "INPUT_SIZE");
                stream.ReadExactly(data);
                Need(stream.ReadByte() == -1, "INPUT_SIZE");
            }

            Need(Hash(data) == hash, "INPUT_HASH");
            return data;
        }

        sealed class Names : ISignatureTypeProvider<string, object>
        {
            readonly MetadataReader r;
            int nodes, specificationDepth;
            readonly HashSet<EntityHandle> activeSpecifications = new HashSet<EntityHandle>();
            internal Names(MetadataReader reader)
            {
                r = reader;
            }

            string Bound(string value)
            {
                Need(++nodes <= 128 && value.Length <= 2048, "SIGNATURE_LIMIT");
                return value;
            }

            internal string Named(EntityHandle h, int depth = 0)
            {
                Need(depth < 8 && ++nodes <= 128, "TYPE_DEPTH");
                if (h.Kind == HandleKind.TypeDefinition)
                {
                    var t = r.GetTypeDefinition((TypeDefinitionHandle)h);
                    var parent = t.GetDeclaringType();
                    return Bound(parent.IsNil ? Text(r, t.Namespace) + "." + Text(r, t.Name) : Named(parent, depth + 1) + "+" + Text(r, t.Name));
                }

                if (h.Kind == HandleKind.TypeReference)
                {
                    var t = r.GetTypeReference((TypeReferenceHandle)h);
                    if (t.ResolutionScope.Kind == HandleKind.TypeReference)
                        return Bound(Named(t.ResolutionScope, depth + 1) + "+" + Text(r, t.Name));
                    Need(t.ResolutionScope.Kind == HandleKind.AssemblyReference, "TYPE_SCOPE");
                    var a = r.GetAssemblyReference((AssemblyReferenceHandle)t.ResolutionScope);
                    return Bound("[" + Text(r, a.Name) + "]" + Text(r, t.Namespace) + "." + Text(r, t.Name));
                }

                if (h.Kind == HandleKind.TypeSpecification)
                {
                    Need(specificationDepth < 8 && activeSpecifications.Add(h), "TYPE_DEPTH");
                    specificationDepth++;
                    try
                    {
                        var t = r.GetTypeSpecification((TypeSpecificationHandle)h);
                        Need(r.GetBlobReader(t.Signature).Length <= 512, "SIGNATURE_LIMIT");
                        var prefix = r.GetBlobReader(t.Signature);
                        int count = 0;
                        TypePrefix(ref prefix, 0, ref count);
                        Need(prefix.RemainingBytes == 0, "SIGNATURE_SHAPE");
                        return Bound(t.DecodeSignature(this, null));
                    }
                    finally
                    {
                        specificationDepth--;
                        activeSpecifications.Remove(h);
                    }
                }

                throw Fail("TYPE_KIND");
            }

            public string GetArrayType(string t, ArrayShape shape)
            {
                Need(shape.Rank <= 8, "SIGNATURE_LIMIT");
                return Bound(t + "[rank=" + shape.Rank + "]");
            }

            public string GetByReferenceType(string t)
            {
                return Bound(t + "&");
            }

            public string GetFunctionPointerType(MethodSignature<string> signature)
            {
                throw Fail("FUNCTION_POINTER");
            }

            public string GetGenericInstantiation(string t, ImmutableArray<string> args)
            {
                Need(args.Length <= 16, "SIGNATURE_LIMIT");
                return Bound(t + "<" + string.Join(",", args) + ">");
            }

            public string GetGenericMethodParameter(object context, int index)
            {
                Need(index <= 32, "SIGNATURE_LIMIT");
                return Bound("!!" + index);
            }

            public string GetGenericTypeParameter(object context, int index)
            {
                Need(index <= 32, "SIGNATURE_LIMIT");
                return Bound("!" + index);
            }

            public string GetModifiedType(string modifier, string t, bool required)
            {
                return Bound((required ? "modreq(" : "modopt(") + modifier + ")" + t);
            }

            public string GetPinnedType(string t)
            {
                return Bound("pinned " + t);
            }

            public string GetPointerType(string t)
            {
                return Bound(t + "*");
            }

            public string GetPrimitiveType(PrimitiveTypeCode code)
            {
                return Bound(code.ToString());
            }

            public string GetSZArrayType(string t)
            {
                return Bound(t + "[]");
            }

            public string GetTypeFromDefinition(MetadataReader reader, TypeDefinitionHandle h, byte raw)
            {
                return Named(h);
            }

            public string GetTypeFromReference(MetadataReader reader, TypeReferenceHandle h, byte raw)
            {
                return Named(h);
            }

            public string GetTypeFromSpecification(MetadataReader reader, object context, TypeSpecificationHandle h, byte raw)
            {
                return Named(h);
            }
        }

        static string FullName(MetadataReader r, TypeDefinitionHandle h)
        {
            return new Names(r).Named(h);
        }

        static void TypePrefix(ref BlobReader b, int depth, ref int nodes, bool allowVoid = false)
        {
            Need(depth <= 8 && ++nodes <= 128 && b.RemainingBytes > 0, "SIGNATURE_LIMIT");
            var kind = b.ReadSignatureTypeCode();
            switch (kind)
            {
                case SignatureTypeCode.TypeHandle:
                    b.ReadTypeHandle();
                    return;
                case SignatureTypeCode.Void:
                    Need(allowVoid, "SIGNATURE_SHAPE");
                    return;
                case SignatureTypeCode.GenericTypeInstance:
                    byte typeKind = b.ReadByte();
                    Need(typeKind == 0x11 || typeKind == 0x12, "SIGNATURE_SHAPE");
                    b.ReadTypeHandle();
                    int count = b.ReadCompressedInteger();
                    Need(count >= 1 && count <= 16, "SIGNATURE_LIMIT");
                    for (int i = 0; i < count; i++)
                        TypePrefix(ref b, depth + 1, ref nodes);
                    return;
                case SignatureTypeCode.GenericMethodParameter:
                case SignatureTypeCode.GenericTypeParameter:
                    int index = b.ReadCompressedInteger();
                    Need(index >= 0 && index <= 32, "SIGNATURE_LIMIT");
                    return;
                case SignatureTypeCode.ByReference:
                case SignatureTypeCode.Pointer:
                case SignatureTypeCode.SZArray:
                    TypePrefix(ref b, depth + 1, ref nodes, kind == SignatureTypeCode.Pointer);
                    return;
                case SignatureTypeCode.RequiredModifier:
                case SignatureTypeCode.OptionalModifier:
                    b.ReadTypeHandle();
                    TypePrefix(ref b, depth + 1, ref nodes, allowVoid);
                    return;
                case SignatureTypeCode.Array:
                    TypePrefix(ref b, depth + 1, ref nodes);
                    int rank = b.ReadCompressedInteger(), sizes = b.ReadCompressedInteger();
                    Need(rank >= 1 && rank <= 8 && sizes >= 0 && sizes <= rank, "SIGNATURE_LIMIT");
                    for (int i = 0; i < sizes; i++)
                        Need(b.ReadCompressedInteger() >= 0, "SIGNATURE_SHAPE");
                    int lowerBounds = b.ReadCompressedInteger();
                    Need(lowerBounds >= 0 && lowerBounds <= rank, "SIGNATURE_LIMIT");
                    for (int i = 0; i < lowerBounds; i++)
                        b.ReadCompressedSignedInteger();
                    return;
                case SignatureTypeCode.Boolean:
                case SignatureTypeCode.Byte:
                case SignatureTypeCode.SByte:
                case SignatureTypeCode.Char:
                case SignatureTypeCode.Int16:
                case SignatureTypeCode.UInt16:
                case SignatureTypeCode.Int32:
                case SignatureTypeCode.UInt32:
                case SignatureTypeCode.Int64:
                case SignatureTypeCode.UInt64:
                case SignatureTypeCode.Single:
                case SignatureTypeCode.Double:
                case SignatureTypeCode.IntPtr:
                case SignatureTypeCode.UIntPtr:
                case SignatureTypeCode.Object:
                case SignatureTypeCode.String:
                    return;
                default:
                    throw Fail("SIGNATURE_SHAPE");
            }
        }

        static MethodSignature<string> Signature(MetadataReader r, BlobHandle blob)
        {
            Need(r.GetBlobReader(blob).Length <= 512, "SIGNATURE_LIMIT");
            var prefix = r.GetBlobReader(blob);
            var header = prefix.ReadSignatureHeader();
            Need(header.Kind == SignatureKind.Method, "SIGNATURE_SHAPE");
            if (header.IsGeneric)
            {
                int genericCount = prefix.ReadCompressedInteger();
                Need(genericCount >= 1 && genericCount <= 16, "SIGNATURE_LIMIT");
            }
            int parameterCount = prefix.ReadCompressedInteger(), nodes = 0;
            Need(parameterCount >= 0 && parameterCount <= 16, "SIGNATURE_LIMIT");
            TypePrefix(ref prefix, 0, ref nodes, true);
            for (int i = 0; i < parameterCount; i++)
                TypePrefix(ref prefix, 0, ref nodes);
            Need(prefix.RemainingBytes == 0, "SIGNATURE_SHAPE");
            var decoder = new SignatureDecoder<string, object>(new Names(r), r, null);
            var b = r.GetBlobReader(blob);
            var sig = decoder.DecodeMethodSignature(ref b);
            Need(b.RemainingBytes == 0 && sig.ParameterTypes.Length <= 16 && sig.GenericParameterCount <= 16, "SIGNATURE_SHAPE");
            return sig;
        }

        static string FieldSignature(MetadataReader r, BlobHandle blob)
        {
            var prefix = r.GetBlobReader(blob);
            Need(prefix.Length <= 512 && prefix.ReadSignatureHeader().Kind == SignatureKind.Field, "SIGNATURE_SHAPE");
            int nodes = 0;
            TypePrefix(ref prefix, 0, ref nodes);
            Need(prefix.RemainingBytes == 0, "SIGNATURE_SHAPE");
            var reader = r.GetBlobReader(blob);
            return new SignatureDecoder<string, object>(new Names(r), r, null).DecodeFieldSignature(ref reader);
        }

        static string Render(MethodSignature<string> sig)
        {
            return (sig.Header.IsInstance ? "instance " : "static ") + sig.ReturnType + "(" + string.Join(",", sig.ParameterTypes) + ")";
        }

        static object Member(MetadataReader r, int token)
        {
            var handle = MetadataTokens.EntityHandle(token);
            string name, owner, signature;
            if (handle.Kind == HandleKind.MethodSpecification)
            {
                var spec = r.GetMethodSpecification((MethodSpecificationHandle)handle);
                return Member(r, MetadataTokens.GetToken(spec.Method));
            }

            if (handle.Kind == HandleKind.MethodDefinition)
            {
                var m = r.GetMethodDefinition((MethodDefinitionHandle)handle);
                name = Text(r, m.Name);
                owner = FullName(r, m.GetDeclaringType());
                signature = Render(Signature(r, m.Signature));
            }
            else if (handle.Kind == HandleKind.FieldDefinition)
            {
                var f = r.GetFieldDefinition((FieldDefinitionHandle)handle);
                name = Text(r, f.Name);
                owner = FullName(r, f.GetDeclaringType());
                signature = FieldSignature(r, f.Signature);
            }
            else if (handle.Kind == HandleKind.MemberReference)
            {
                var m = r.GetMemberReference((MemberReferenceHandle)handle);
                name = Text(r, m.Name);
                owner = new Names(r).Named(m.Parent);
                Need(r.GetBlobReader(m.Signature).Length <= 512, "SIGNATURE_LIMIT");
                signature = m.GetKind() == MemberReferenceKind.Method ? Render(Signature(r, m.Signature)) : FieldSignature(r, m.Signature);
            }
            else
                throw Fail("MEMBER_KIND");
            return Obj("token", Hex(token), "owner", owner, "name", name, "signature", signature);
        }

        static readonly Dictionary<ushort, OpCode> Opcodes = typeof(OpCodes).GetFields(BindingFlags.Public | BindingFlags.Static)
            .Where(f => f.FieldType == typeof(OpCode))
            .Select(f => (OpCode)f.GetValue(null))
            .Where(o => o.OpCodeType != OpCodeType.Nternal)
            .ToDictionary(o => unchecked((ushort)o.Value));
        sealed class BodyFacts
        {
            internal readonly SortedSet<int> Calls = new SortedSet<int>(), Fields = new SortedSet<int>();
            internal readonly SortedSet<string> Constants = new SortedSet<string>(StringComparer.Ordinal);
            internal int Branches, FieldLoads, FieldStores;
        }

        static int I32(byte[] b, ref int p)
        {
            Need(p <= b.Length - 4, "IL_TRUNCATED");
            int value = BitConverter.ToInt32(b, p);
            p += 4;
            return value;
        }

        static BodyFacts Body(byte[] il)
        {
            Need(il.Length <= 32768, "IL_LIMIT");
            var result = new BodyFacts();
            int p = 0, steps = 0;
            while (p < il.Length)
            {
                Need(++steps <= 4096, "INSTRUCTION_LIMIT");
                ushort code = il[p++];
                if (code == 0xfe)
                {
                    Need(p < il.Length, "IL_TRUNCATED");
                    code = (ushort)(0xfe00 | il[p++]);
                }

                OpCode op;
                Need(Opcodes.TryGetValue(code, out op), "OPCODE");
                int n = 0;
                if (op.FlowControl == FlowControl.Cond_Branch)
                    result.Branches++;
                if (op == OpCodes.Ldnull)
                    result.Constants.Add("NULL");
                if (op == OpCodes.Ldc_I4_0)
                    result.Constants.Add("INT32_ZERO");
                if (op == OpCodes.Ldc_I4_1)
                    result.Constants.Add("INT32_ONE");
                switch (op.OperandType)
                {
                    case OperandType.InlineNone:
                        break;
                    case OperandType.ShortInlineBrTarget:
                    case OperandType.ShortInlineI:
                    case OperandType.ShortInlineVar:
                        n = 1;
                        break;
                    case OperandType.InlineVar:
                        n = 2;
                        break;
                    case OperandType.InlineI:
                    case OperandType.ShortInlineR:
                    case OperandType.InlineBrTarget:
                    case OperandType.InlineString:
                    case OperandType.InlineSig:
                    case OperandType.InlineType:
                    case OperandType.InlineTok:
                        n = 4;
                        break;
                    case OperandType.InlineI8:
                    case OperandType.InlineR:
                        n = 8;
                        break;
                    case OperandType.InlineMethod:
                        int method = I32(il, ref p);
                        if (op == OpCodes.Call || op == OpCodes.Callvirt || op == OpCodes.Newobj)
                            result.Calls.Add(method);
                        break;
                    case OperandType.InlineField:
                        if (op == OpCodes.Ldfld) result.FieldLoads++;
                        if (op == OpCodes.Stfld || op == OpCodes.Stsfld) result.FieldStores++;
                        result.Fields.Add(I32(il, ref p));
                        break;
                    case OperandType.InlineSwitch:
                        int count = I32(il, ref p);
                        Need(count >= 0 && count <= 256, "SWITCH_LIMIT");
                        n = count * 4;
                        break;
                    default:
                        throw Fail("OPERAND");
                }

                Need(n <= il.Length - p, "IL_TRUNCATED");
                p += n;
                Need(result.Calls.Count <= 32 && result.Fields.Count <= 32, "RELATIONSHIP_LIMIT");
            }

            return result;
        }

        static object Describe(PEReader pe, MetadataReader r, string assembly, string role, MethodDefinitionHandle handle, bool inspectBody)
        {
            var m = r.GetMethodDefinition(handle);
            var sig = Signature(r, m.Signature);
            var names = new Dictionary<int, string>();
            foreach (var ph in m.GetParameters())
            {
                var p = r.GetParameter(ph);
                Need(names.TryAdd(p.SequenceNumber, Text(r, p.Name)), "PARAMETER_AMBIGUITY");
            }

            var parameters = new List<object>();
            for (int i = 0; i < sig.ParameterTypes.Length; i++)
                parameters.Add(Obj("sequence", i + 1, "name", names.ContainsKey(i + 1) ? names[i + 1] : "", "type", sig.ParameterTypes[i]));
            object body = Obj("disposition", "NOT_SELECTED", "calls", new object[0], "fields", new object[0], "conditional_branches", 0, "constants", new string[0]);
            if (inspectBody && m.RelativeVirtualAddress != 0)
            {
                var block = pe.GetMethodBody(m.RelativeVirtualAddress);
                Need(block.ExceptionRegions.Length <= 32, "EXCEPTION_LIMIT");
                var facts = Body(block.GetILBytes());
                if (role == "hardware_capability")
                {
                    Need(facts.Calls.Count == 0 && facts.Branches == 0 && facts.FieldLoads == 1
                        && facts.FieldStores == 0 && facts.Fields.SetEquals(new[] { 0x0400422d }), "HARDWARE_BACKING");
                    var backing = r.GetFieldDefinition(MetadataTokens.FieldDefinitionHandle(0x422d));
                    Need(FullName(r, backing.GetDeclaringType()) == "Knx.Ets.ObjectModel.Caching.HardwareInfo"
                        && FieldSignature(r, backing.Signature) == "Boolean", "HARDWARE_BACKING");
                }
                body = Obj("disposition", "STATIC_SELECTED_RELATIONSHIPS",
                    "calls", facts.Calls.Select(x => Member(r, x)).ToArray(),
                    "fields", facts.Fields.Select(x => Member(r, x)).ToArray(),
                    "conditional_branches", facts.Branches, "constants", facts.Constants.ToArray());
            }

            return Obj("role", role, "assembly", assembly,
                "token", Hex(MetadataTokens.GetToken(handle)), "owner", FullName(r, m.GetDeclaringType()),
                "name", Text(r, m.Name), "return_type", sig.ReturnType, "parameters", parameters, "body", body);
        }

        static MethodDefinitionHandle Getter(MetadataReader r, int token, string owner, string name)
        {
            var type = r.GetTypeDefinition(MetadataTokens.TypeDefinitionHandle(token & 0xffffff));
            Need(FullName(r, MetadataTokens.TypeDefinitionHandle(token & 0xffffff)) == owner, "TYPE_IDENTITY");
            var matches = type.GetMethods().Where(h => Text(r, r.GetMethodDefinition(h).Name) == name).ToArray();
            Need(matches.Length <= 1, "GETTER_AMBIGUITY");
            return matches.Length == 0 ? default : matches[0];
        }

        static string Identity(MetadataReader r, int slot)
        {
            var a = r.GetAssemblyDefinition();
            Need(Text(r, a.Name) == AssemblyNames[slot] && a.Version == new Version(6, 4, 8718, 0) && a.Culture.IsNil, "INPUT_IDENTITY");
            var key = r.GetBlobBytes(a.PublicKey);
            Need(key.Length > 0 && key.Length <= 16384, "INPUT_IDENTITY");
            var hash = SHA1.HashData(key);
            string token = Convert.ToHexString(hash.Skip(hash.Length - 8).Reverse().ToArray()).ToLowerInvariant();
            Need(token == "61439873ec5e1159", "INPUT_IDENTITY");
            return AssemblyNames[slot] + ", Version=6.4.8718.0, Culture=neutral, PublicKeyToken=" + token;
        }

        static object FixedMethod(PEReader pe, MetadataReader r, int token, string owner, string name, string role, bool body)
        {
            var h = MetadataTokens.MethodDefinitionHandle(token & 0xffffff);
            var method = r.GetMethodDefinition(h);
            Need(FullName(r, method.GetDeclaringType()) == owner && Text(r, method.Name) == name, "METHOD_IDENTITY");
            return Describe(pe, r, "Knx.Ets.ObjectModel", role, h, body);
        }

        public static string Read(string[] paths, string[] hashes)
        {
            Need(paths != null && hashes != null && paths.Length == 2 && hashes.Length == 2, "INPUT_COUNT");
            var data = new[]
            {
                Pin(paths[0], hashes[0], 0),
                Pin(paths[1], hashes[1], 1)
            };
            var inputs = new List<object>();
            var methods = new List<object>();
            var unresolved = new List<string>();
            for (int slot = 0; slot < 2; slot++)
                using (var pe = new PEReader(ImmutableArray.Create(data[slot])))
                {
                    Need(pe.HasMetadata, "MANAGED_IMAGE");
                    var r = pe.GetMetadataReader();
                    foreach (TableIndex table in Enum.GetValues(typeof(TableIndex)))
                        Need(r.GetTableRowCount(table) <= (slot == 1 && table == TableIndex.MethodDef ? 65536 : 32768), "ROW_LIMIT");
                    inputs.Add(Obj("filename", Files[slot], "bytes", Sizes[slot], "sha256", Hashes[slot], "identity", Identity(r, slot)));
                    string owner = slot == 0 ? SdkDevice : OmDevice;
                    int type = slot == 0 ? 0x020001a0 : 0x02000230;
                    var getter = Getter(r, type, owner, "get_HasIndividualAddress");
                    if (getter.IsNil)
                        unresolved.Add(AssemblyNames[slot] + ": declared HasIndividualAddress getter absent. Inherited or external paths are unexamined.");
                    else
                        methods.Add(Describe(pe, r, AssemblyNames[slot], slot == 0 ? "sdk_getter" : "object_model_getter", getter, true));
                    if (slot == 1)
                    {
                        methods.Add(FixedMethod(pe, r, 0x060090b1, "Knx.Ets.ObjectModel.Caching.HardwareInfo",
                            "get_HasIndividualAddress", "hardware_capability", true));
                        methods.Add(FixedMethod(pe, r, 0x0600014f, "Knx.Ets.ObjectModel.Factory", "CreateDevice", "fixture_factory", true));
                        methods.Add(FixedMethod(pe, r, 0x06001a68, OmDevice, ".ctor", "device_constructor", false));
                    }
                }

            string result = JsonSerializer.Serialize(Obj(
                "schema_version", 1, "operation", "static_dca_sdk_address",
                "runtime_execution", "NOT_RUN", "rights", "UNRESOLVED",
                "inputs", inputs, "methods", methods, "unresolved", unresolved,
                "limitations", new[] {
                    "Only selected declarations and direct member relationships are inspected.",
                    "Call order, argument forwarding, address values and runtime results are not established.",
                    "No original execution, device address assignment, UI query or isolation result is established."
                }));
            Need(result.Length <= 32768, "OUTPUT_LIMIT");
            return result;
        }

        public static string SelfTest()
        {
            int passed = 0;
            var facts = Body(new byte[] { 0x14, 0x16, 0x17, 0x28, 1, 0, 0, 6, 0x2a });
            Need(facts.Calls.SetEquals(new[] { 0x06000001 }) && facts.Constants.SetEquals(new[] { "NULL", "INT32_ZERO", "INT32_ONE" }), "SELFTEST");
            passed++;
            var load = Body(new byte[] { 0x02, 0x7b, 1, 0, 0, 4, 0x2a });
            Need(load.FieldLoads == 1 && load.FieldStores == 0 && load.Fields.SetEquals(new[] { 0x04000001 }), "SELFTEST");
            passed++;
            var store = Body(new byte[] { 0x02, 0x16, 0x7d, 1, 0, 0, 4, 0x2a });
            Need(store.FieldLoads == 0 && store.FieldStores == 1, "SELFTEST");
            passed++;
            Action<Action, string> reject = (run, code) =>
            {
                try
                {
                    run();
                }
                catch (InvalidDataException e)
                {
                    if (e.Message == "DCAADDRESS_" + code)
                    {
                        passed++;
                        return;
                    }

                    throw;
                }

                throw Fail("SELFTEST_EXPECTED_" + code);
            };
            reject(() => Body(new byte[] { 0x28, 1 }), "IL_TRUNCATED");
            reject(() => Body(new byte[] { 0xff }), "OPCODE");
            reject(() => Body(new byte[32769]), "IL_LIMIT");
            reject(() => Body(new byte[4097]), "INSTRUCTION_LIMIT");
            reject(() => Read(new string[0], new string[0]), "INPUT_COUNT");
            reject(() => Pin("relative", new string ('0', 64), 0), "INPUT_HASH_ARGUMENT");
            reject(() => Pin("relative", Hashes[0], 0), "LOCAL_PATH");
            for (int profile = 0; profile < 3; profile++)
            {
                var metadata = new MetadataBuilder();
                metadata.AddModule(0, metadata.GetOrAddString("Owned"), metadata.GetOrAddGuid(Guid.Empty), default, default);
                var runtime = metadata.AddAssemblyReference(metadata.GetOrAddString("mscorlib"), new Version(4, 0, 0, 0), default, default, 0, default);
                var nullable = metadata.AddTypeReference(runtime, metadata.GetOrAddString("System"), metadata.GetOrAddString("Nullable`1"));
                metadata.AddTypeDefinition(TypeAttributes.NotPublic,
                    default,
                    metadata.GetOrAddString("<Module>"),
                    default,
                    MetadataTokens.FieldDefinitionHandle(1),
                    MetadataTokens.MethodDefinitionHandle(1));
                metadata.AddTypeDefinition(TypeAttributes.Public,
                    metadata.GetOrAddString("Owned"),
                    metadata.GetOrAddString("Device"),
                    default,
                    MetadataTokens.FieldDefinitionHandle(1),
                    MetadataTokens.MethodDefinitionHandle(1));
                var signature = metadata.GetOrAddBlob(new byte[] { 0x20, 1, 2, 0x15, 0x11, 5, 1, 5 });
                for (int index = 0; index < (profile == 1 ? 2 : 1); index++)
                {
                    var param = metadata.AddParameter(ParameterAttributes.None, metadata.GetOrAddString("address"), 1);
                    metadata.AddMethodDefinition(MethodAttributes.Public,
                        MethodImplAttributes.IL,
                        metadata.GetOrAddString(profile == 2 ? "Other" : "get_HasIndividualAddress"),
                        signature,
                        0,
                        param);
                }

                var trailing = metadata.GetOrAddBlob(new byte[] { 0x20, 0, 2, 0 });
                var excessive = metadata.GetOrAddBlob(new byte[] { 0x20, 127, 2 });
                var cycleReference = metadata.AddTypeReference(MetadataTokens.TypeReferenceHandle(2), default, metadata.GetOrAddString("Cycle"));
                var cyclic = metadata.AddTypeSpecification(metadata.GetOrAddBlob(new byte[] { 0x12, 9 }));
                var image = new BlobBuilder();
                new MetadataRootBuilder(metadata).Serialize(image, 0, 0);
                using (var provider = MetadataReaderProvider.FromMetadataImage(ImmutableArray.Create(image.ToArray())))
                {
                    var r = provider.GetMetadataReader();
                    if (profile == 1)
                    {
                        reject(() => Getter(r, 0x02000002, "Owned.Device", "get_HasIndividualAddress"), "GETTER_AMBIGUITY");
                        continue;
                    }

                    var getter = Getter(r, 0x02000002, "Owned.Device", "get_HasIndividualAddress");
                    Need(getter.IsNil == (profile == 2), "SELFTEST_GETTER");
                    passed++;
                    var sig = Signature(r, signature);
                    Need(sig.ReturnType == "Boolean" && sig.ParameterTypes[0] == "[mscorlib]System.Nullable`1<Byte>", "SELFTEST_SIGNATURE");
                    passed++;
                    reject(() => Signature(r, trailing), "SIGNATURE_SHAPE");
                    reject(() => Signature(r, excessive), "SIGNATURE_LIMIT");
                    Need(Member(r, 0x06000001) != null, "SELFTEST_MEMBER");
                    passed++;
                    reject(() => new Names(r).Named(cyclic), "TYPE_DEPTH");
                }
            }

            return "PASS owned_in_memory_cases=" + passed + " original_input=NOT_READ original_runtime=NOT_RUN";
        }
    }
}

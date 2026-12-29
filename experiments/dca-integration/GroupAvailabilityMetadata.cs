// SPDX-License-Identifier: Apache-2.0
// Reference-specific static compatibility research. Never loads a target assembly or WPF object.
using System;
using System.IO;
using System.Text;
using System.Linq;
using System.Collections.Generic;
using System.Collections.Immutable;
using System.Reflection;
using System.Reflection.Emit;
using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using System.Security.Cryptography;
using System.Text.Json;

namespace Task201
{
    public static class GroupAvailabilityMetadata
    {
        const int InputSize = 452608;
        const string InputHash = "4507e7b0e1eb10fea9556f19dd8d34c5f9fcf3cd8efa79e891b13f2585d7cf8d";
        const string View = "Dali.DcaApp.CommissioningView", Manager = "Dali.DcaApp.ChannelManager";
        const string Resource = "ui/commissioningview.baml", Menu = "groupContextMenu";
        static readonly string[] Commands =
        {
            "CmdSwitchGroup",
            "CmdBroadcast",
            "CmdConverterInhibit"
        };
        static readonly int[] Fields =
        {
            0x0400015b,
            0x04000159,
            0x0400015e
        }, Handlers =
        {
            0x0600035f,
            0x06000361,
            0x06000367
        }, Counts =
        {
            3,
            4,
            1
        };
        static readonly UTF8Encoding Utf8 = new UTF8Encoding(false, true);
        static readonly UnicodeEncoding Utf16 = new UnicodeEncoding(false, false, true);
        static Exception Fail(string code)
        {
            return new InvalidDataException("DCAGROUP_" + code);
        }

        static void Need(bool ok, string code)
        {
            if (!ok)
                throw Fail(code);
        }

        static string Hex(int n)
        {
            return n.ToString("X8");
        }

        static string Hash(byte[] b)
        {
            return Convert.ToHexString(SHA256.HashData(b)).ToLowerInvariant();
        }

        static Dictionary<string, object> Obj(params object[] pairs)
        {
            var o = new Dictionary<string, object>();
            for (int i = 0; i < pairs.Length; i += 2)
                o.Add((string)pairs[i], pairs[i + 1]);
            return o;
        }

        sealed class Cursor
        {
            internal readonly byte[] Data;
            internal int Pos;
            internal readonly int End;
            internal Cursor(byte[] data, int start = 0, int end = -1)
            {
                Data = data;
                Pos = start;
                End = end < 0 ? data.Length : end;
                Need(start >= 0 && End >= start && End <= data.Length, "RANGE");
            }

            internal byte[] Take(int n)
            {
                Need(n >= 0 && n <= End - Pos, "TRUNCATED");
                var b = new byte[n];
                Buffer.BlockCopy(Data, Pos, b, 0, n);
                Pos += n;
                return b;
            }

            internal byte U8()
            {
                Need(Pos < End, "TRUNCATED");
                return Data[Pos++];
            }

            internal ushort U16()
            {
                var b = Take(2);
                return (ushort)(b[0] | b[1] << 8);
            }

            internal int I32()
            {
                var b = Take(4);
                return b[0] | b[1] << 8 | b[2] << 16 | b[3] << 24;
            }

            internal int Seven()
            {
                uint n = 0;
                for (int k = 0; k < 5; k++)
                {
                    byte b = U8();
                    Need(k != 4 || (b & 0xf8) == 0, "INTEGER");
                    n |= (uint)(b & 127) << (7 * k);
                    if (b < 128)
                    {
                        Need(n <= int.MaxValue, "INTEGER");
                        return (int)n;
                    }
                }

                throw Fail("INTEGER");
            }

            internal string Text(bool wide = false)
            {
                int n = Seven();
                Need(n <= 2048 && (!wide || n % 2 == 0), "STRING_LIMIT");
                var b = Take(n);
                return wide ? Utf16.GetString(b) : Utf8.GetString(b);
            }
        }

        sealed class Record
        {
            internal int Offset, Kind;
            internal byte[] Data;
            internal Cursor Open()
            {
                return new Cursor(Data);
            }
        }

        sealed class Attribute
        {
            internal int Owner;
            internal string Name;
        }

        sealed class Node
        {
            internal int Offset, Type, Connection = -1;
            internal string Name;
        }

        sealed class MenuFacts
        {
            internal int Connection;
            internal string ResourceHash;
            internal int ResourceBytes;
        }

        static readonly Dictionary<int, int> FixedRecords = new Dictionary<int, int>
        {
            {
                1,
                6
            },
            {
                2,
                0
            },
            {
                3,
                3
            },
            {
                4,
                0
            },
            {
                7,
                2
            },
            {
                8,
                0
            },
            {
                9,
                2
            },
            {
                10,
                0
            },
            {
                11,
                2
            },
            {
                12,
                0
            },
            {
                13,
                2
            },
            {
                14,
                0
            },
            {
                26,
                0
            },
            {
                33,
                4
            },
            {
                34,
                4
            },
            {
                35,
                6
            },
            {
                37,
                4
            },
            {
                39,
                9
            },
            {
                40,
                9
            },
            {
                41,
                0
            },
            {
                42,
                0
            },
            {
                43,
                0
            },
            {
                44,
                2
            },
            {
                45,
                4
            },
            {
                46,
                2
            },
            {
                48,
                3
            },
            {
                49,
                0
            },
            {
                50,
                2
            },
            {
                51,
                2
            },
            {
                53,
                8
            },
            {
                54,
                4
            },
            {
                55,
                3
            },
            {
                56,
                4
            }
        };
        // The supported variable records are framed only. Values are interpreted below only for the selected facts.
        static readonly HashSet<int> VariableRecords = new HashSet<int>
        {
            5,
            6,
            15,
            16,
            17,
            18,
            19,
            20,
            21,
            22,
            23,
            24,
            25,
            27,
            28,
            29,
            30,
            31,
            32,
            36,
            38,
            47,
            52
        };
        static List<Record> Records(byte[] b)
        {
            Need(b.Length >= 28 && b.Length <= 65536, "BAML_SIZE");
            var c = new Cursor(b);
            Need(c.I32() == 12 && Utf16.GetString(c.Take(12)) == "MSBAML", "BAML_HEADER");
            for (int i = 0; i < 3; i++)
                Need(c.I32() == 0x600000, "BAML_VERSION");
            var result = new List<Record>();
            while (c.Pos < c.End)
            {
                Need(result.Count < 4096, "RECORD_LIMIT");
                int off = c.Pos, k = c.U8(), n;
                if (!FixedRecords.TryGetValue(k, out n))
                {
                    Need(VariableRecords.Contains(k), "UNSUPPORTED_RECORD");
                    int start = c.Pos;
                    n = c.Seven() - (c.Pos - start);
                }

                result.Add(new Record { Offset = off, Kind = k, Data = c.Take(n) });
            }

            Need(result.Count > 1 &&
                result[0].Kind == 1 &&
                result[result.Count - 1].Kind == 2 &&
                result.Count(x => x.Kind == 1) == 1 &&
                result.Count(x => x.Kind == 2) == 1, "DOCUMENT");
            return result;
        }

        static MenuFacts InspectBaml(byte[] b)
        {
            var records = Records(b);
            var types = new Dictionary<int, string>();
            var attrs = new Dictionary<int, Attribute>();
            var strings = new Dictionary<int, string>();
            foreach (var rec in records)
            {
                var c = rec.Open();
                if (rec.Kind == 29)
                {
                    int id = c.U16();
                    c.U16();
                    string name = c.Text();
                    Need(c.Pos == c.End && types.TryAdd(id, name), "TYPE_AMBIGUITY");
                }

                if (rec.Kind == 31)
                {
                    int id = c.U16(), owner = c.U16();
                    c.U8();
                    string name = c.Text();
                    Need(c.Pos == c.End && attrs.TryAdd(id, new Attribute { Owner = owner, Name = name }), "ATTRIBUTE_AMBIGUITY");
                }

                if (rec.Kind == 32)
                {
                    int id = c.U16();
                    string value = c.Text();
                    Need(c.Pos == c.End && strings.TryAdd(id, value), "STRING_AMBIGUITY");
                }
            }

            Need(types.Count <= 128 && attrs.Count <= 256 && strings.Count <= 256, "BAML_TABLE_LIMIT");
            int menuStart = -1, keys = 0;
            bool pending = false;
            int deferredEnd = -1;
            var keyRows = new List<Tuple<int, int>>();
            foreach (var rec in records)
            {
                if (rec.Kind == 37)
                {
                    Need(!pending, "DEFERRED_NESTING");
                    pending = true;
                    deferredEnd = checked(rec.Offset + 5 + rec.Open().I32());
                    Need(deferredEnd <= b.Length, "DEFERRED_RANGE");
                    keyRows.Clear();
                    continue;
                }

                if (pending && rec.Kind == 38)
                {
                    var c = rec.Open();
                    int id = c.U16(), pos = c.I32();
                    Need(c.U8() <= 1 && c.U8() <= 1 && c.Pos == c.End && pos >= 0, "KEY_RECORD");
                    Need(keyRows.All(x => x.Item1 != id && x.Item2 != pos), "KEY_AMBIGUITY");
                    keyRows.Add(Tuple.Create(id, pos));
                    continue;
                }

                if (pending)
                {
                    Need(rec.Kind == 3 && keyRows.Count > 0, "DEFERRED_KEYS");
                    foreach (var key in keyRows)
                    {
                        string name;
                        Need(strings.TryGetValue(key.Item1, out name), "KEY_STRING");
                        if (name == Menu)
                        {
                            keys++;
                            menuStart = checked(rec.Offset + key.Item2);
                            Need(menuStart < deferredEnd, "MENU_RANGE");
                        }
                    }

                    pending = false;
                }
            }

            Need(keys == 1 && menuStart >= 0, "MENU_KEY");
            var fieldAttrs = new Dictionary<int, int>();
            for (int i = 0; i < Commands.Length; i++)
            {
                var found = attrs.Where(x => x.Value.Name == Commands[i] && types.ContainsKey(x.Value.Owner) && types[x.Value.Owner] == View).ToArray();
                Need(found.Length == 1, "COMMAND_ATTRIBUTE");
                fieldAttrs.Add(found[0].Key, i);
            }

            int[] counts = new int[3];
            bool inMenu = false, menuEnded = false;
            int menuDepth = 0, menuRoot = -1;
            var stack = new List<Node>();
            int controls = 0, links = 0;
            Node selectedControl = null;
            foreach (var rec in records)
            {
                var c = rec.Open();
                if (rec.Offset == menuStart)
                {
                    Need(rec.Kind == 3 && !inMenu, "MENU_ELEMENT");
                    inMenu = true;
                    menuDepth = stack.Count;
                    menuRoot = unchecked((short)c.U16());
                    c.Pos = 0;
                }

                if (rec.Kind == 3)
                {
                    stack.Add(new Node { Offset = rec.Offset, Type = unchecked((short)c.U16()) });
                    Need(stack.Count <= 64, "BAML_DEPTH");
                }

                if (rec.Kind == 45)
                {
                    Need(stack.Count > 0, "CONNECTION_CONTEXT");
                    var node = stack[stack.Count - 1];
                    Need(node.Connection < 0, "CONNECTION_AMBIGUITY");
                    node.Connection = c.I32();
                }

                if (rec.Kind == 5 || rec.Kind == 36)
                {
                    int id = c.U16();
                    Attribute attr;
                    if (attrs.TryGetValue(id, out attr) && attr.Name == "Name")
                    {
                        Need(stack.Count > 0, "NAME_CONTEXT");
                        string name = c.Text();
                        var node = stack[stack.Count - 1];
                        Need(node.Name == null, "NAME_AMBIGUITY");
                        node.Name = name;
                        if (name == "treeViewGroups")
                        {
                            controls++;
                            selectedControl = node;
                        }
                    }
                }

                if (rec.Kind == 35)
                {
                    int id = c.U16(), flags = c.U16(), value = c.U16();
                    Attribute attr;
                    if (attrs.TryGetValue(id, out attr))
                    {
                        if (inMenu && attr.Name == "Command")
                        {
                            int index = -1;
                            Need(flags == 0x25a && fieldAttrs.TryGetValue(value, out index), "MENU_COMMAND");
                            counts[index]++;
                        }

                        if (attr.Name == "ContextMenu" && flags == 0x25b && strings.ContainsKey(value) && strings[value] == Menu)
                        {
                            Need(stack.Any(x => x.Name == "treeViewGroups"), "MENU_CONTROL");
                            links++;
                        }
                    }
                }

                if (rec.Kind == 4)
                {
                    Need(stack.Count > 0, "ELEMENT_BALANCE");
                    stack.RemoveAt(stack.Count - 1);
                    if (inMenu && stack.Count == menuDepth)
                    {
                        inMenu = false;
                        menuEnded = true;
                    }
                }
            }

            Need(stack.Count == 0 && menuEnded && !inMenu && menuRoot < 0, "MENU_BALANCE");
            Need(controls == 1 && links == 1 && selectedControl.Connection == 8, "CONTROL_BINDING");
            Need(counts.SequenceEqual(Counts), "COMMAND_COUNTS");
            return new MenuFacts
            {
                Connection = selectedControl.Connection,
                ResourceBytes = b.Length,
                ResourceHash = Hash(b)
            };
        }

        static byte[] ResourceBytes(PEReader pe, MetadataReader r)
        {
            var candidates = r.ManifestResources.Where(h => r.GetString(r.GetManifestResource(h).Name).EndsWith(".g.resources", StringComparison.Ordinal)).ToArray();
            Need(candidates.Length == 1, "RESOURCE_SELECTION");
            var resource = r.GetManifestResource(candidates[0]);
            Need(resource.Implementation.IsNil && resource.Offset <= int.MaxValue, "RESOURCE_EXTERNAL");
            int start = checked(pe.PEHeaders.CorHeader.ResourcesDirectory.RelativeVirtualAddress + (int)resource.Offset);
            var block = pe.GetSectionData(start);
            Need(block.Length >= 4, "RESOURCE_RANGE");
            int size = BitConverter.ToInt32(block.GetContent(0, 4).ToArray(), 0);
            Need(size > 0 && size <= 2 * 1024 * 1024 && size <= block.Length - 4, "RESOURCE_SIZE");
            return ExtractResource(block.GetContent(4, size).ToArray());
        }

        static byte[] ExtractResource(byte[] b)
        {
            var c = new Cursor(b);
            Need(unchecked((uint)c.I32()) == 0xbeefcace && c.I32() == 1, "RESOURCE_HEADER");
            int skip = c.I32();
            Need(skip >= 0 && skip <= 4096, "RESOURCE_HEADER");
            c.Take(skip);
            Need(c.I32() == 2, "RESOURCE_VERSION");
            int count = c.I32(), types = c.I32();
            Need(count > 0 && count <= 128 && types >= 0 && types <= 32, "RESOURCE_COUNT");
            for (int i = 0; i < types; i++)
                c.Text();
            while (c.Pos % 8 != 0)
                c.U8();
            c.Take(checked(count * 4));
            var positions = new int[count];
            for (int i = 0; i < count; i++)
                positions[i] = c.I32();
            int data = c.I32(), names = c.Pos;
            Need(data >= names && data <= b.Length, "RESOURCE_RANGE");
            byte[] selected = null;
            var seen = new HashSet<string>(StringComparer.Ordinal);
            foreach (int pos in positions)
            {
                Need(pos >= 0 && pos < data - names, "RESOURCE_NAME");
                var n = new Cursor(b, names + pos, data);
                string name = n.Text(true);
                Need(seen.Add(name), "RESOURCE_AMBIGUITY");
                int offset = n.I32();
                Need(offset >= 0 && offset < b.Length - data, "RESOURCE_VALUE");
                if (name != Resource)
                    continue;
                var value = new Cursor(b, data + offset);
                int code = value.Seven();
                Need(code == 32 || code == 33, "RESOURCE_TYPE");
                int len = value.I32();
                Need(len > 0 && len <= 65536, "BAML_SIZE");
                selected = value.Take(len);
            }

            Need(selected != null, "RESOURCE_MISSING");
            return selected;
        }

        sealed class Ins
        {
            internal int Offset, Next, Token, Target = -1;
            internal int[] SwitchTargets;
            internal OpCode Op;
        }

        static readonly Dictionary<ushort, OpCode> Opcodes = typeof(OpCodes).GetFields(BindingFlags.Public | BindingFlags.Static)
            .Where(f => f.FieldType == typeof(OpCode))
            .Select(f => (OpCode)f.GetValue(null))
            .Where(o => o.OpCodeType != OpCodeType.Nternal)
            .ToDictionary(o => unchecked((ushort)o.Value));
        static List<Ins> Decode(byte[] b)
        {
            Need(b.Length <= 32768, "IL_LIMIT");
            var c = new Cursor(b);
            var result = new List<Ins>();
            while (c.Pos < c.End)
            {
                Need(result.Count < 4096, "INSTRUCTION_LIMIT");
                int offset = c.Pos;
                ushort code = c.U8();
                if (code == 0xfe)
                    code = (ushort)(0xfe00 | c.U8());
                OpCode op;
                Need(Opcodes.TryGetValue(code, out op), "OPCODE");
                int token = 0, target = -1;
                int[] targets = null;
                switch (op.OperandType)
                {
                    case OperandType.InlineNone:
                        break;
                    case OperandType.ShortInlineBrTarget:
                        target = c.Pos + 1 + unchecked((sbyte)c.U8());
                        break;
                    case OperandType.InlineBrTarget:
                        int jump = c.I32();
                        target = checked(c.Pos + jump);
                        break;
                    case OperandType.ShortInlineI:
                    case OperandType.ShortInlineVar:
                        c.Take(1);
                        break;
                    case OperandType.InlineVar:
                        c.Take(2);
                        break;
                    case OperandType.InlineField:
                    case OperandType.InlineMethod:
                    case OperandType.InlineSig:
                    case OperandType.InlineString:
                    case OperandType.InlineTok:
                    case OperandType.InlineType:
                        token = c.I32();
                        break;
                    case OperandType.InlineI:
                    case OperandType.ShortInlineR:
                        c.Take(4);
                        break;
                    case OperandType.InlineI8:
                    case OperandType.InlineR:
                        c.Take(8);
                        break;
                    case OperandType.InlineSwitch:
                        int n = c.I32();
                        Need(n >= 0 && n <= 256, "SWITCH_LIMIT");
                        targets = new int[n];
                        for (int j = 0; j < n; j++)
                            targets[j] = c.I32();
                        for (int j = 0; j < n; j++)
                            targets[j] = checked(c.Pos + targets[j]);
                        break;
                    default:
                        throw Fail("OPERAND");
                }

                result.Add(new Ins { Offset = offset, Next = c.Pos, Op = op, Token = token, Target = target, SwitchTargets = targets });
            }

            var offsets = new HashSet<int>(result.Select(x => x.Offset));
            foreach (var ins in result)
            {
                if (ins.Target >= 0)
                    Need(offsets.Contains(ins.Target), "BRANCH_TARGET");
                if (ins.SwitchTargets != null)
                    Need(ins.SwitchTargets.All(offsets.Contains), "BRANCH_TARGET");
            }

            return result;
        }

        static string TypeName(MetadataReader r, EntityHandle h)
        {
            if (h.Kind == HandleKind.TypeDefinition)
            {
                var t = r.GetTypeDefinition((TypeDefinitionHandle)h);
                Need(t.GetDeclaringType().IsNil, "NESTED_TYPE");
                return r.GetString(t.Namespace) + "." + r.GetString(t.Name);
            }

            if (h.Kind == HandleKind.TypeReference)
            {
                var t = r.GetTypeReference((TypeReferenceHandle)h);
                Need(t.ResolutionScope.Kind == HandleKind.AssemblyReference, "TYPE_SCOPE");
                return r.GetString(t.Namespace) + "." + r.GetString(t.Name);
            }

            throw Fail("TYPE_KIND");
        }

        static string Member(MetadataReader r, int token)
        {
            var h = MetadataTokens.EntityHandle(token);
            if (h.Kind == HandleKind.MethodDefinition)
            {
                var m = r.GetMethodDefinition((MethodDefinitionHandle)h);
                return TypeName(r, m.GetDeclaringType()) + "." + r.GetString(m.Name);
            }

            if (h.Kind == HandleKind.MethodSpecification)
                return Member(r, MetadataTokens.GetToken(r.GetMethodSpecification((MethodSpecificationHandle)h).Method));
            if (h.Kind == HandleKind.MemberReference)
            {
                var m = r.GetMemberReference((MemberReferenceHandle)h);
                return (m.Parent.Kind == HandleKind.TypeSpecification ? "TYPE_SPEC_NOT_FOLLOWED" : TypeName(r, m.Parent)) + "." + r.GetString(m.Name);
            }

            if (h.Kind == HandleKind.FieldDefinition)
            {
                var f = r.GetFieldDefinition((FieldDefinitionHandle)h);
                return TypeName(r, f.GetDeclaringType()) + "." + r.GetString(f.Name);
            }

            throw Fail("MEMBER_KIND");
        }

        static MethodDefinition Method(MetadataReader r, int token, string name)
        {
            var h = MetadataTokens.MethodDefinitionHandle(token & 0xffffff);
            var m = r.GetMethodDefinition(h);
            Need(Member(r, token) == name, "METHOD_IDENTITY");
            return m;
        }

        static List<Ins> Body(PEReader pe, MetadataReader r, int token, string name)
        {
            var m = Method(r, token, name);
            Need(m.RelativeVirtualAddress > 0, "METHOD_BODY");
            var body = pe.GetMethodBody(m.RelativeVirtualAddress);
            Need(body.ExceptionRegions.Length <= 32, "EXCEPTION_LIMIT");
            return Decode(body.GetILBytes());
        }

        static bool IsCall(Ins i)
        {
            return i.Op == OpCodes.Call || i.Op == OpCodes.Callvirt || i.Op == OpCodes.Newobj;
        }

        static Ins Call(MetadataReader r, List<Ins> body, string name)
        {
            var hits = body.Where(x => IsCall(x) && Member(r, x.Token) == name).ToArray();
            Need(hits.Length == 1, "CALL_RELATIONSHIP");
            return hits[0];
        }

        static void SkipGuard(List<Ins> body, Ins call, OpCode branch, int skippedOffset)
        {
            int index = body.IndexOf(call);
            Need(index >= 0 && index + 1 < body.Count, "GUARD");
            var next = body[index + 1];
            Need(next.Op == branch && next.Target > skippedOffset, "GUARD");
        }

        static void ConnectorLink(List<Ins> connector)
        {
            Need(connector.Count >= 4 &&
                connector[0].Op == OpCodes.Ldarg_1 &&
                connector[1].Op == OpCodes.Ldc_I4_1 &&
                connector[2].Op == OpCodes.Sub &&
                connector[3].Op == OpCodes.Switch, "CONNECTOR_DISPATCH");
            var targets = connector[3].SwitchTargets;
            Need(targets != null && targets.Length >= 8, "CONNECTOR_DISPATCH");
            int start = connector.FindIndex(x => x.Offset == targets[7]);
            Need(start >= 0, "CONNECTOR_DISPATCH");
            var block = connector.Skip(start).TakeWhile(x => x.Op.FlowControl != FlowControl.Branch && x.Op.FlowControl != FlowControl.Return).ToArray();
            Need(block.Count(x => x.Op == OpCodes.Stfld) == 1 &&
                block.Any(x => x.Op == OpCodes.Stfld &&
                x.Token == 0x04000167) &&
                block.Any(x => x.Op == OpCodes.Castclass &&
                x.Token == 0x010000ca), "CONNECTOR_ASSIGNMENT");
        }

        static void ValidateCalls(PEReader pe, MetadataReader r)
        {
            var connector = Body(pe, r, 0x06000376, View + ".System.Windows.Markup.IComponentConnector.Connect");
            ConnectorLink(connector);
            Need(connector.Count(x => x.Op == OpCodes.Stfld && x.Token == 0x04000167) == 1, "CONTROL_FIELD");
            Need(Member(r, 0x04000167) == View + ".treeViewGroups", "FIELD_IDENTITY");
            var control = r.GetFieldDefinition(MetadataTokens.FieldDefinitionHandle(0x167));
            var sig = r.GetBlobReader(control.Signature);
            Need(sig.ReadByte() == 6 &&
                sig.ReadSignatureTypeCode() == SignatureTypeCode.TypeHandle &&
                TypeName(r, sig.ReadTypeHandle()) == "System.Windows.Controls.TreeView" &&
                sig.RemainingBytes == 0, "CONTROL_TYPE");
            for (int i = 0; i < 3; i++)
                Need(Member(r, Fields[i]) == View + "." + Commands[i], "FIELD_IDENTITY");
            var loaded = Body(pe, r, 0x0600033a, View + ".CommissioningView_Loaded");
            Call(r, loaded, "Dali.DcaApp.Command.RegisterBindings");
            var registration = Body(pe, r, 0x060002eb, "Dali.DcaApp.Command.RegisterBindings");
            var literals = registration.Where(x => x.Op == OpCodes.Ldstr).Select(x => r.GetUserString(MetadataTokens.UserStringHandle(x.Token & 0xffffff))).ToArray();
            Need(literals.SequenceEqual(new[] { "_Execute", "_CanExecute" }), "REGISTRATION_SUFFIX");
            Need(registration.Count(x => IsCall(x) && x.Token == 0x060002ea) == 2, "REGISTRATION_DELEGATE");
            Call(r, registration, "System.Windows.Input.CommandBinding..ctor");
            Call(r, registration, "System.Windows.Input.CommandBindingCollection.Add");
            var getDelegate = Body(pe, r, 0x060002ea, "Dali.DcaApp.Command.GetDelegate");
            Call(r, getDelegate, "System.Type.GetMethod");
            Call(r, getDelegate, "System.Delegate.CreateDelegate");
            for (int i = 0; i < 3; i++)
            {
                var handler = Body(pe, r, Handlers[i], View + "." + Commands[i] + "_CanExecute");
                var busy = Call(r, handler, Manager + ".get_IsBusy");
                var availability = Call(r, handler, Manager + ".get_IsConnectionAvailable");
                SkipGuard(handler, busy, OpCodes.Brtrue_S, availability.Offset);
                Need(handler.Count(x => x.Op == OpCodes.Isinst) == 1 &&
                    handler.Any(x => x.Op == OpCodes.Isinst &&
                    TypeName(r, MetadataTokens.EntityHandle(x.Token)) == Manager) &&
                    handler.Any(x => x.Op == OpCodes.Brfalse_S &&
                    x.Offset < busy.Offset &&
                    x.Target > availability.Offset), "CONTEXT_GUARD");
                string[] allowed =
                {
                    "System.Windows.FrameworkElement.get_DataContext",
                    Manager + ".get_IsBusy",
                    Manager + ".get_IsConnectionAvailable",
                    "System.Windows.Input.CanExecuteRoutedEventArgs.set_CanExecute",
                    "System.Windows.RoutedEventArgs.set_Handled"
                };
                Need(handler.Where(IsCall).All(x => allowed.Contains(Member(r, x.Token))) && handler.Count(IsCall) == 5, "HANDLER_CALL_SET");
            }

            var getter = Body(pe, r, 0x06000131, Manager + ".get_IsConnectionAvailable");
            var address = Call(r, getter, "Knx.Ets.Sdk.Project.Device.get_HasIndividualAddress");
            var request = Call(r, getter, "Knx.Ets.Sdk.Root.IsConnectionAvailable");
            SkipGuard(getter, address, OpCodes.Brfalse_S, request.Offset);
            var cache = getter.FirstOrDefault(x => x.Op == OpCodes.Ldfld && Member(r, x.Token) == Manager + ".mIsConnectionAvailable");
            Need(cache != null && cache.Offset < address.Offset, "CACHE_FIELD");
            SkipGuard(getter, cache, OpCodes.Brtrue_S, request.Offset);
            var property = r.GetPropertyDefinition(MetadataTokens.PropertyDefinitionHandle(0x39));
            Need(r.GetString(property.Name) == "IsConnectionAvailable" && MetadataTokens.GetToken(property.GetAccessors().Getter) == 0x06000131, "PROPERTY_GETTER");
        }

        static void Pin(byte[] b, string suppliedHash)
        {
            Need(suppliedHash == InputHash, "INPUT_HASH_ARGUMENT");
            Need(b.Length == InputSize && Hash(b) == InputHash, "INPUT_PIN");
        }

        static void Identity(string name, Version version)
        {
            Need(name == "MDT-DaliDcaPlus" && version == new Version(4, 0, 0, 0), "INPUT_IDENTITY");
        }

        public static string Read(string path, string suppliedHash)
        {
            Need(Path.IsPathFullyQualified(path) && !path.StartsWith("//", StringComparison.Ordinal) && !path.StartsWith("\\\\", StringComparison.Ordinal), "LOCAL_PATH");
            var f = new FileInfo(path);
            Need(f.Exists && f.Length == InputSize && (f.Attributes & FileAttributes.ReparsePoint) == 0, "INPUT_FILE");
            byte[] b;
            using (var stream = new FileStream(path, FileMode.Open, FileAccess.Read, FileShare.Read))
            {
                Need(stream.Length == InputSize, "INPUT_SIZE");
                b = new byte[InputSize];
                stream.ReadExactly(b);
                Need(stream.ReadByte() == -1, "INPUT_SIZE");
            }

            Pin(b, suppliedHash);
            using (var pe = new PEReader(ImmutableArray.Create(b)))
            {
                Need(pe.HasMetadata && pe.PEHeaders.CorHeader != null, "MANAGED_IMAGE");
                var r = pe.GetMetadataReader();
                foreach (TableIndex table in Enum.GetValues(typeof(TableIndex)))
                    Need(r.GetTableRowCount(table) <= 32768, "ROW_LIMIT");
                var a = r.GetAssemblyDefinition();
                string name = r.GetString(a.Name);
                Identity(name, a.Version);
                Need(a.Culture.IsNil, "INPUT_IDENTITY");
                Need(PublicKeyToken(r, a.PublicKey) == "1a3211b0275a5581", "INPUT_IDENTITY");
                ValidateCalls(pe, r);
                var menu = InspectBaml(ResourceBytes(pe, r));
                var refs = new List<object>();
                for (int i = 0; i < 3; i++)
                    refs.Add(Obj("field", Commands[i], "field_token", Hex(Fields[i]), "count", Counts[i], "can_execute_token", Hex(Handlers[i])));
                var observations = Obj(
                    "control", Obj("owner", View, "field", "treeViewGroups",
                        "field_token", "04000167", "control_type", "System.Windows.Controls.TreeView",
                        "connection_id", menu.Connection),
                    "menu", Obj("resource", Resource, "key", Menu,
                        "bytes", menu.ResourceBytes, "sha256", menu.ResourceHash,
                        "command_references", refs),
                    "registration", Obj("loaded_token", "0600033A", "register_bindings_token", "060002EB",
                        "get_delegate_token", "060002EA", "handler_suffix", "_CanExecute"),
                    "availability", Obj("property_token", "17000039", "getter_token", "06000131",
                        "sdk_member", "Knx.Ets.Sdk.Root.IsConnectionAvailable",
                        "preconditions", new[] {
                            "ChannelManager data context", "IsBusy false",
                            "availability cache false", "HasIndividualAddress true"
                        }),
                    "limitations", new[] {
                        "These are static relationships. Original UI routing and timing are NOT RUN.",
                        "Opening a menu may query several commands. The callback count is not established.",
                        "The selected getter skips the SDK request when HasIndividualAddress is false.",
                        "No SDK implementation, host callback, denial, isolation or hardware result is established."
                    });
                string result = JsonSerializer.Serialize(Obj(
                    "schema_version", 1, "operation", "static_dca_group_availability",
                    "runtime_execution", "NOT_RUN", "rights", "UNRESOLVED",
                    "inputs", new[] { Obj("filename", "MDT-DaliDcaPlus.dll",
                        "bytes", InputSize, "sha256", InputHash,
                        "identity", name + ", Version=" + a.Version +
                            ", Culture=neutral, PublicKeyToken=" + PublicKeyToken(r, a.PublicKey)) },
                    "observations", observations));
                Need(Utf8.GetByteCount(result) <= 16384, "OUTPUT_LIMIT");
                return result;
            }
        }

        static string PublicKeyToken(MetadataReader r, BlobHandle handle)
        {
            byte[] key = r.GetBlobBytes(handle);
            Need(key.Length <= 16384, "KEY_LIMIT");
            if (key.Length == 0)
                return "null";
            byte[] digest = SHA1.HashData(key);
            return Convert.ToHexString(digest.Skip(digest.Length - 8).Reverse().ToArray()).ToLowerInvariant();
        }

        // Owned fixtures exercise primitive readers and evidence checks without any original bytes or code execution.
        static byte[] Bytes(Action<BinaryWriter> write)
        {
            using (var s = new MemoryStream())
            {
                using (var w = new BinaryWriter(s, Utf8, true))
                    write(w);
                return s.ToArray();
            }
        }

        static void Seven(BinaryWriter w, int n)
        {
            do
            {
                byte b = (byte)(n & 127);
                n >>= 7;
                w.Write(n == 0 ? b : (byte)(b | 128));
            }
            while (n > 0);
        }

        static void RecordBytes(BinaryWriter w, int kind, byte[] data)
        {
            w.Write((byte)kind);
            if (!FixedRecords.ContainsKey(kind))
            {
                int n = data.Length + 1;
                while (n != data.Length + (n < 128 ? 1 : n < 16384 ? 2 : 3))
                    n = data.Length + (n < 128 ? 1 : n < 16384 ? 2 : 3);
                Seven(w, n);
            }

            w.Write(data);
        }

        static void R(BinaryWriter w, int kind, Action<BinaryWriter> value)
        {
            RecordBytes(w, kind, Bytes(value));
        }

        static void E(BinaryWriter w, int type)
        {
            R(w, 3, x =>
            {
                x.Write((short)type);
                x.Write((byte)0);
            });
        }

        static byte[] OwnedBaml(int profile = 0)
        {
            return Bytes(w =>
            {
                w.Write(12);
                w.Write(Utf16.GetBytes("MSBAML"));
                for (int i = 0; i < 3; i++)
                    w.Write(0x600000);
                R(w, 1, x => x.Write(new byte[6]));
                R(w, 29, x =>
                {
                    x.Write((ushort)6);
                    x.Write((ushort)0);
                    x.Write(View);
                });
                string[] names =
                {
                    "CmdSwitchGroup",
                    "CmdBroadcast",
                    "CmdConverterInhibit",
                    "Command",
                    "Name",
                    "ContextMenu"
                };
                for (int i = 0; i < names.Length; i++)
                {
                    int id = i + 1;
                    R(w, 31, x =>
                    {
                        x.Write((ushort)id);
                        x.Write((ushort)6);
                        x.Write((byte)0);
                        x.Write(names[id - 1]);
                    });
                }

                R(w, 32, x =>
                {
                    x.Write((ushort)0);
                    x.Write(Menu);
                });
                E(w, 6);
                byte[] menu = Bytes(x =>
                {
                    E(x, -1);
                    for (int i = 0; i < 3; i++)
                        for (int j = 0; j < Counts[i] + (profile == 1 && i == 0 ? 1 : 0); j++)
                        {
                            E(x, -2);
                            R(x, 35, y =>
                            {
                                y.Write((ushort)4);
                                y.Write((ushort)0x25a);
                                y.Write((ushort)(profile == 2 ? 90 : i + 1));
                            });
                            R(x, 4, y =>
                            {
                            });
                        }

                    R(x, 4, y =>
                    {
                    });
                });
                byte[] keys = Bytes(x =>
                {
                    R(x, 38, y =>
                    {
                        y.Write((ushort)0);
                        y.Write(0);
                        y.Write((byte)0);
                        y.Write((byte)0);
                    });
                    if (profile == 3)
                        R(x, 38, y =>
                        {
                            y.Write((ushort)0);
                            y.Write(1);
                            y.Write((byte)0);
                            y.Write((byte)0);
                        });
                });
                R(w, 37, x => x.Write(keys.Length + menu.Length));
                w.Write(keys);
                w.Write(menu);
                E(w, -3);
                R(w, 5, x =>
                {
                    x.Write((ushort)5);
                    x.Write(profile == 4 ? "anotherControl" : "treeViewGroups");
                });
                R(w, 45, x => x.Write(profile == 5 ? 9 : 8));
                if (profile == 6)
                    R(w, 5, x =>
                    {
                        x.Write((ushort)5);
                        x.Write("treeViewGroups");
                    });
                R(w, 35, x =>
                {
                    x.Write((ushort)6);
                    x.Write((ushort)0x25b);
                    x.Write((ushort)0);
                });
                R(w, 4, x =>
                {
                });
                R(w, 4, x =>
                {
                });
                if (profile == 7)
                    w.Write((byte)255);
                R(w, 2, x =>
                {
                });
            });
        }

        static byte[] OwnedResources(byte[] value, int profile = 0)
        {
            return Bytes(w =>
            {
                w.Write(0xbeefcaceu);
                w.Write(1);
                w.Write(0);
                w.Write(2);
                w.Write(profile == 1 ? 129 : 1);
                w.Write(0);
                while (w.BaseStream.Position % 8 != 0)
                    w.Write((byte)0);
                w.Write(0);
                w.Write(0);
                byte[] name = Bytes(x =>
                {
                    byte[] n = Utf16.GetBytes(profile == 2 ? "other.baml" : Resource);
                    Seven(x, n.Length);
                    x.Write(n);
                    x.Write(0);
                });
                w.Write(checked((int)w.BaseStream.Position + 4 + name.Length));
                w.Write(name);
                Seven(w, profile == 3 ? 64 : 33);
                w.Write(value.Length);
                w.Write(value);
            });
        }

        static void Reject(Action action, string code)
        {
            try
            {
                action();
            }
            catch (InvalidDataException e)
            {
                if (e.Message == "DCAGROUP_" + code)
                    return;
                throw;
            }

            throw Fail("SELFTEST_EXPECTED_" + code);
        }

        public static string SelfTest()
        {
            int passed = 0;
            byte[] fixture = OwnedBaml();
            var facts = InspectBaml(fixture);
            Need(facts.Connection == 8 && facts.ResourceHash == Hash(fixture), "SELFTEST_SUCCESS");
            passed++;
            Need(ExtractResource(OwnedResources(fixture)).SequenceEqual(fixture), "SELFTEST_RESOURCE");
            passed++;
            var codes = new[]
            {
                "COMMAND_COUNTS",
                "MENU_COMMAND",
                "KEY_AMBIGUITY",
                "MENU_CONTROL",
                "CONTROL_BINDING",
                "NAME_AMBIGUITY",
                "UNSUPPORTED_RECORD"
            };
            for (int i = 0; i < codes.Length; i++)
            {
                int profile = i + 1;
                Reject(() => InspectBaml(OwnedBaml(profile)), codes[i]);
                passed++;
            }

            Reject(() => InspectBaml(fixture.Take(fixture.Length - 1).ToArray()), "DOCUMENT");
            passed++;
            byte[] header = (byte[])fixture.Clone();
            header[0] = 11;
            Reject(() => InspectBaml(header), "BAML_HEADER");
            passed++;
            Reject(() => ExtractResource(OwnedResources(fixture, 1)), "RESOURCE_COUNT");
            passed++;
            Reject(() => ExtractResource(OwnedResources(fixture, 2)), "RESOURCE_MISSING");
            passed++;
            Reject(() => ExtractResource(OwnedResources(fixture, 3)), "RESOURCE_TYPE");
            passed++;
            Reject(() => Pin(new byte[InputSize], InputHash), "INPUT_PIN");
            passed++;
            Reject(() => Pin(new byte[0], new string ('0', 64)), "INPUT_HASH_ARGUMENT");
            passed++;
            Identity("MDT-DaliDcaPlus", new Version(4, 0, 0, 0));
            passed++;
            Reject(() => Identity("Owned.Other", new Version(4, 0, 0, 0)), "INPUT_IDENTITY");
            passed++;
            Reject(() => Identity("MDT-DaliDcaPlus", new Version(5, 0, 0, 0)), "INPUT_IDENTITY");
            passed++;
            // A synthetic call and forward conditional branch model only the selected structural guard check.
            byte[] il =
            {
                0x28,
                1,
                0,
                0,
                6,
                0x2c,
                1,
                0x00,
                0x2a
            };
            var decoded = Decode(il);
            SkipGuard(decoded, decoded[0], OpCodes.Brfalse_S, 7);
            passed++;
            var changed = (byte[])il.Clone();
            changed[6] = 0;
            Reject(() =>
            {
                var rows = Decode(changed);
                SkipGuard(rows, rows[0], OpCodes.Brfalse_S, 7);
            }, "GUARD");
            passed++;
            Reject(() => Decode(new byte[] { 0x2b, 127, 0x2a }), "BRANCH_TARGET");
            passed++;
            Reject(() => Decode(new byte[] { 0xff }), "OPCODE");
            passed++;
            Reject(() => Decode(new byte[] { 0x28, 1 }), "TRUNCATED");
            passed++;
            Reject(() => Decode(new byte[32769]), "IL_LIMIT");
            passed++;
            byte[] connector = Bytes(w =>
            {
                w.Write((byte)0x03);
                w.Write((byte)0x17);
                w.Write((byte)0x59);
                w.Write((byte)0x45);
                w.Write(8);
                for (int i = 0; i < 8; i++)
                    w.Write(0);
                w.Write((byte)0x74);
                w.Write(0x010000ca);
                w.Write((byte)0x7d);
                w.Write(0x04000167);
                w.Write((byte)0x2a);
            });
            ConnectorLink(Decode(connector));
            passed++;
            byte[] wrongField = (byte[])connector.Clone();
            wrongField[wrongField.Length - 5] = 0x68;
            Reject(() => ConnectorLink(Decode(wrongField)), "CONNECTOR_ASSIGNMENT");
            passed++;
            var metadata = new MetadataBuilder();
            metadata.AddModule(0, metadata.GetOrAddString("Owned"), metadata.GetOrAddGuid(Guid.Empty), default, default);
            metadata.AddTypeDefinition(TypeAttributes.NotPublic,
                default,
                metadata.GetOrAddString("<Module>"),
                default,
                MetadataTokens.FieldDefinitionHandle(1),
                MetadataTokens.MethodDefinitionHandle(1));
            metadata.AddTypeDefinition(TypeAttributes.Public,
                metadata.GetOrAddString("Owned"),
                metadata.GetOrAddString("Commands"),
                default,
                MetadataTokens.FieldDefinitionHandle(1),
                MetadataTokens.MethodDefinitionHandle(1));
            foreach (string name in new[]
            {
                "First",
                "Other"
            }

            )
                metadata.AddMethodDefinition(MethodAttributes.Public | MethodAttributes.Static,
                    MethodImplAttributes.IL,
                    metadata.GetOrAddString(name),
                    metadata.GetOrAddBlob(new byte[] { 0,
                    0,
                    1 }),
                    0,
                    MetadataTokens.ParameterHandle(1));
            var image = new BlobBuilder();
            new MetadataRootBuilder(metadata).Serialize(image, 0, 0);
            using (var provider = MetadataReaderProvider.FromMetadataImage(ImmutableArray.Create(image.ToArray())))
            {
                var reader = provider.GetMetadataReader();
                Call(reader, decoded, "Owned.Commands.First");
                passed++;
                Reject(() => Call(reader, decoded, "Owned.Commands.Other"), "CALL_RELATIONSHIP");
                passed++;
                var duplicate = new List<Ins>(decoded);
                duplicate.Add(decoded[0]);
                Reject(() => Call(reader, duplicate, "Owned.Commands.First"), "CALL_RELATIONSHIP");
                passed++;
            }

            Need(InspectBaml(OwnedBaml()).ResourceHash == facts.ResourceHash, "SELFTEST_DETERMINISM");
            passed++;
            return "PASS owned_in_memory_cases=" + passed + " original_runtime=NOT_RUN original_input=NOT_READ";
        }
    }
}

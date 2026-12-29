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

        sealed class QuerySignature
        {
            internal string ReturnType;
            internal string[] Parameters;
            internal bool Instance;
            internal int GenericCount;
            internal string Render()
            {
                return (Instance ? "instance " : "static ") + ReturnType + "("
                    + String.Join(",", Parameters) + ") generic=" + GenericCount;
            }
        }

        static string QueryNamed(MetadataReader r, EntityHandle handle, int depth, ref int nodes)
        {
            Need(depth <= 8 && ++nodes <= 128, "QUERY_SIGNATURE_LIMIT");
            if (handle.Kind == HandleKind.TypeSpecification)
            {
                var blob = r.GetBlobReader(r.GetTypeSpecification((TypeSpecificationHandle)handle).Signature);
                Need(blob.Length <= 256, "QUERY_SIGNATURE_LIMIT");
                string value = QueryType(r, ref blob, depth + 1, ref nodes, false);
                Need(blob.RemainingBytes == 0, "QUERY_SIGNATURE");
                return value;
            }
            string name = TypeName(r, handle);
            Need(name.Length <= 512, "QUERY_STRING_LIMIT");
            if (handle.Kind == HandleKind.TypeReference)
            {
                var type = r.GetTypeReference((TypeReferenceHandle)handle);
                Need(type.ResolutionScope.Kind == HandleKind.AssemblyReference, "QUERY_TYPE_SCOPE");
                var assembly = r.GetAssemblyReference((AssemblyReferenceHandle)type.ResolutionScope);
                string scope = r.GetString(assembly.Name);
                Need(scope.Length <= 128, "QUERY_STRING_LIMIT");
                return scope + "@" + assembly.Version + "::" + name;
            }
            return name;
        }

        static string QueryType(MetadataReader r, ref BlobReader blob, int depth, ref int nodes, bool allowVoid)
        {
            Need(depth <= 8 && ++nodes <= 128 && blob.RemainingBytes > 0, "QUERY_SIGNATURE_LIMIT");
            var code = blob.ReadSignatureTypeCode();
            switch (code)
            {
                case SignatureTypeCode.Void:
                    Need(allowVoid, "QUERY_SIGNATURE");
                    return "Void";
                case SignatureTypeCode.TypeHandle:
                    return QueryNamed(r, blob.ReadTypeHandle(), depth + 1, ref nodes);
                case SignatureTypeCode.ByReference:
                case SignatureTypeCode.Pointer:
                case SignatureTypeCode.SZArray:
                    string suffix = code == SignatureTypeCode.ByReference ? "&"
                        : code == SignatureTypeCode.Pointer ? "*" : "[]";
                    return QueryType(r, ref blob, depth + 1, ref nodes,
                        code == SignatureTypeCode.Pointer) + suffix;
                case SignatureTypeCode.GenericTypeInstance:
                    byte kind = blob.ReadByte();
                    Need(kind == 0x11 || kind == 0x12, "QUERY_SIGNATURE");
                    string owner = QueryNamed(r, blob.ReadTypeHandle(), depth + 1, ref nodes);
                    int count = blob.ReadCompressedInteger();
                    Need(count >= 1 && count <= 16, "QUERY_SIGNATURE_LIMIT");
                    var arguments = new string[count];
                    for (int i = 0; i < count; i++)
                        arguments[i] = QueryType(r, ref blob, depth + 1, ref nodes, false);
                    return owner + "<" + String.Join(",", arguments) + ">";
                case SignatureTypeCode.GenericMethodParameter:
                case SignatureTypeCode.GenericTypeParameter:
                    int index = blob.ReadCompressedInteger();
                    Need(index >= 0 && index <= 32, "QUERY_SIGNATURE_LIMIT");
                    return (code == SignatureTypeCode.GenericMethodParameter ? "!!" : "!") + index;
                case SignatureTypeCode.Boolean:
                case SignatureTypeCode.Char:
                case SignatureTypeCode.SByte:
                case SignatureTypeCode.Byte:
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
                    return code.ToString();
                default:
                    throw Fail("QUERY_SIGNATURE_UNSUPPORTED");
            }
        }

        static QuerySignature QueryMethodSignature(MetadataReader r, BlobHandle signature)
        {
            var blob = r.GetBlobReader(signature);
            Need(blob.Length <= 256, "QUERY_SIGNATURE_LIMIT");
            var header = blob.ReadSignatureHeader();
            Need(header.Kind == SignatureKind.Method
                && header.CallingConvention == SignatureCallingConvention.Default, "QUERY_SIGNATURE");
            int generic = header.IsGeneric ? blob.ReadCompressedInteger() : 0;
            Need(generic >= 0 && generic <= 16 && (!header.IsGeneric || generic != 0), "QUERY_SIGNATURE_LIMIT");
            int count = blob.ReadCompressedInteger(), nodes = 0;
            Need(count >= 0 && count <= 16, "QUERY_SIGNATURE_LIMIT");
            string result = QueryType(r, ref blob, 0, ref nodes, true);
            var parameters = new string[count];
            for (int i = 0; i < count; i++)
                parameters[i] = QueryType(r, ref blob, 0, ref nodes, false);
            Need(blob.RemainingBytes == 0, "QUERY_SIGNATURE");
            return new QuerySignature { ReturnType = result, Parameters = parameters,
                Instance = header.IsInstance, GenericCount = generic };
        }

        static string QueryFieldType(MetadataReader r, BlobHandle signature)
        {
            var blob = r.GetBlobReader(signature);
            Need(blob.Length <= 256 && blob.ReadSignatureHeader().Kind == SignatureKind.Field, "QUERY_SIGNATURE");
            int nodes = 0;
            string result = QueryType(r, ref blob, 0, ref nodes, false);
            Need(blob.RemainingBytes == 0, "QUERY_SIGNATURE");
            return result;
        }

        static Dictionary<string, object> QueryMember(MetadataReader r, int token, bool field,
            SortedSet<string> flags)
        {
            var handle = MetadataTokens.EntityHandle(token);
            if (handle.Kind == HandleKind.MethodSpecification && !field)
            {
                var method = r.GetMethodSpecification((MethodSpecificationHandle)handle).Method;
                Need(method.Kind == HandleKind.MethodDefinition || method.Kind == HandleKind.MemberReference,
                    "QUERY_MEMBER_UNSUPPORTED");
                flags.Add("METHOD_SPECIFICATION_NOT_INSTANTIATED");
                var result = QueryMember(r, MetadataTokens.GetToken(method), false, flags);
                result["token"] = Hex(token);
                return result;
            }
            string owner, name, type;
            int attributes = -1;
            if (handle.Kind == HandleKind.MethodDefinition && !field)
            {
                var method = r.GetMethodDefinition((MethodDefinitionHandle)handle);
                owner = TypeName(r, method.GetDeclaringType());
                name = r.GetString(method.Name);
                type = QueryMethodSignature(r, method.Signature).Render();
                attributes = (int)method.Attributes;
            }
            else if (handle.Kind == HandleKind.FieldDefinition && field)
            {
                var member = r.GetFieldDefinition((FieldDefinitionHandle)handle);
                owner = TypeName(r, member.GetDeclaringType());
                name = r.GetString(member.Name);
                type = QueryFieldType(r, member.Signature);
                attributes = (int)member.Attributes;
            }
            else if (handle.Kind == HandleKind.MemberReference)
            {
                var member = r.GetMemberReference((MemberReferenceHandle)handle);
                Need((member.GetKind() == MemberReferenceKind.Field) == field, "QUERY_MEMBER_KIND");
                int nodes = 0;
                owner = QueryNamed(r, member.Parent, 0, ref nodes);
                name = r.GetString(member.Name);
                type = field ? QueryFieldType(r, member.Signature)
                    : QueryMethodSignature(r, member.Signature).Render();
                if (field) flags.Add("EXTERNAL_FIELD_ATTRIBUTES_UNRESOLVED");
            }
            else
                throw Fail("QUERY_MEMBER_UNSUPPORTED");
            Need(owner.Length <= 1024 && name.Length <= 256 && type.Length <= 2048, "QUERY_STRING_LIMIT");
            return Obj("token", Hex(token), "owner", owner, "name", name,
                "attributes", attributes, field ? "type" : "signature", type);
        }

        static Dictionary<string, object> QueryRegion(string kind, int start, int length,
            int handler, int handlerLength, string catchType, int filter, int selected, int selectedEnd,
            int bodyLength, HashSet<int> boundaries)
        {
            Need(kind == "Catch" || kind == "Filter" || kind == "Finally" || kind == "Fault", "QUERY_REGION_KIND");
            Need(start >= 0 && length > 0 && length <= bodyLength - start
                && handler >= 0 && handlerLength > 0 && handlerLength <= bodyLength - handler,
                "QUERY_REGION_RANGE");
            Need(boundaries.Contains(start) && boundaries.Contains(start + length)
                && boundaries.Contains(handler) && boundaries.Contains(handler + handlerLength),
                "QUERY_REGION_BOUNDARY");
            Need(kind != "Catch" || catchType != null, "QUERY_CATCH_TYPE");
            Need(kind != "Filter" || filter >= 0 && filter < handler && boundaries.Contains(filter),
                "QUERY_FILTER_RANGE");
            bool overlap = selected >= 0 && selected < start + length && selectedEnd > start;
            bool covered = selected >= start && selectedEnd <= start + length && selected >= 0;
            Need(!overlap || covered, "QUERY_REGION_PARTIAL_CALL");
            return Obj("kind", kind, "try_offset", start, "try_length", length,
                "handler_offset", handler, "handler_length", handlerLength,
                "catch_type", catchType, "filter_offset", filter, "covers_selected_call", covered);
        }

        static string QueryFieldAccess(OpCode op)
        {
            if (op == OpCodes.Ldfld || op == OpCodes.Ldsfld) return "read";
            if (op == OpCodes.Stfld || op == OpCodes.Stsfld) return "write";
            if (op == OpCodes.Ldflda || op == OpCodes.Ldsflda) return "address";
            throw Fail("QUERY_FIELD_ACCESS");
        }

        static void QueryPatterns(Ins instruction, SortedSet<string> flags)
        {
            var op = instruction.Op;
            if (op == OpCodes.Calli) flags.Add("INDIRECT_CALL");
            if (op == OpCodes.Jmp) flags.Add("METHOD_JUMP_TRANSFER");
            if (op == OpCodes.Ldftn || op == OpCodes.Ldvirtftn) flags.Add("METHOD_POINTER_LOAD");
            if (op == OpCodes.Ldtoken) flags.Add("METADATA_HANDLE_LOAD");
            if (op == OpCodes.Ldstr) flags.Add("STRING_LITERAL_REFERENCE_NOT_READ");
            string name = op.Name;
            if (name.StartsWith("stind.", StringComparison.Ordinal)
                || name.StartsWith("stelem", StringComparison.Ordinal)
                || op == OpCodes.Stobj || op == OpCodes.Initobj || op == OpCodes.Cpobj
                || op == OpCodes.Cpblk || op == OpCodes.Initblk)
                flags.Add("INDIRECT_OR_OBJECT_MEMORY_WRITE");
        }

        static Dictionary<string, object> QueryMethodInfo(PEReader pe, MetadataReader r,
            int token, string expected, string role, Ins selected, SortedSet<string> flags)
        {
            var method = Method(r, token, expected);
            var block = pe.GetMethodBody(method.RelativeVirtualAddress);
            var bytes = block.GetILBytes();
            var instructions = Decode(bytes);
            Need(block.ExceptionRegions.Length <= 8, "QUERY_REGION_LIMIT");
            var calls = new List<object>();
            var fields = new List<object>();
            foreach (var instruction in instructions)
            {
                QueryPatterns(instruction, flags);
                if (IsCall(instruction) || instruction.Op == OpCodes.Jmp)
                {
                    Need(calls.Count < 16, "QUERY_MEMBER_LIMIT");
                    var member = QueryMember(r, instruction.Token, false, flags);
                    member.Add("offset", instruction.Offset);
                    member.Add("kind", instruction.Op == OpCodes.Jmp ? "jump"
                        : instruction.Op == OpCodes.Newobj ? "constructor"
                        : instruction.Op == OpCodes.Callvirt ? "virtual" : "call");
                    string owner = (string)member["owner"];
                    if (owner.Contains("System.Reflection.") || owner.EndsWith("::System.Type", StringComparison.Ordinal))
                        flags.Add("REFLECTION_API_REFERENCE");
                    if (owner.EndsWith("::System.Delegate", StringComparison.Ordinal)
                        || owner.EndsWith("::System.Activator", StringComparison.Ordinal)
                        || owner.Contains("::System.Linq.Expressions."))
                        flags.Add("DYNAMIC_CODE_API_REFERENCE");
                    calls.Add(member);
                }
                if (instruction.Op.OperandType == OperandType.InlineField)
                {
                    Need(fields.Count < 16, "QUERY_MEMBER_LIMIT");
                    var member = QueryMember(r, instruction.Token, true, flags);
                    member.Add("offset", instruction.Offset);
                    member.Add("access", QueryFieldAccess(instruction.Op));
                    fields.Add(member);
                }
            }
            Need(calls.Count <= 16 && fields.Count <= 16, "QUERY_MEMBER_LIMIT");
            var boundaries = new HashSet<int>(instructions.Select(x => x.Offset));
            boundaries.Add(bytes.Length);
            var regions = new List<object>();
            foreach (var region in block.ExceptionRegions)
            {
                int nodes = 0;
                string catchType = region.Kind == ExceptionRegionKind.Catch
                    ? QueryNamed(r, region.CatchType, 0, ref nodes) : null;
                regions.Add(QueryRegion(region.Kind.ToString(), region.TryOffset, region.TryLength,
                    region.HandlerOffset, region.HandlerLength, catchType,
                    region.Kind == ExceptionRegionKind.Filter ? region.FilterOffset : -1,
                    selected == null ? -1 : selected.Offset, selected == null ? -1 : selected.Next,
                    bytes.Length, boundaries));
            }
            var signature = QueryMethodSignature(r, method.Signature);
            return Obj("role", role, "token", Hex(token), "owner", TypeName(r, method.GetDeclaringType()),
                "name", r.GetString(method.Name), "attributes", (int)method.Attributes,
                "impl_attributes", (int)method.ImplAttributes, "return_type", signature.ReturnType,
                "parameter_types", signature.Parameters, "body_bytes", bytes.Length,
                "selected_call_offset", selected == null ? -1 : selected.Offset,
                "calls", calls, "fields", fields, "exception_regions", regions);
        }

        static int[] QueryCovered(Dictionary<string, object> method)
        {
            var result = new List<int>();
            var regions = (List<object>)method["exception_regions"];
            for (int i = 0; i < regions.Count; i++)
                if ((bool)((Dictionary<string, object>)regions[i])["covers_selected_call"]) result.Add(i);
            return result.ToArray();
        }

        static string QueryExactTypeIdentity(MetadataReader r, EntityHandle handle)
        {
            string name = TypeName(r, handle), assemblyName, culture, token;
            Version version;
            if (handle.Kind == HandleKind.TypeDefinition)
            {
                var assembly = r.GetAssemblyDefinition();
                assemblyName = r.GetString(assembly.Name);
                version = assembly.Version;
                culture = assembly.Culture.IsNil ? "neutral" : r.GetString(assembly.Culture);
                token = PublicKeyToken(r, assembly.PublicKey);
            }
            else
            {
                Need(handle.Kind == HandleKind.TypeReference, "QUERY_COMMAND_BASE_UNSUPPORTED");
                var type = r.GetTypeReference((TypeReferenceHandle)handle);
                Need(type.ResolutionScope.Kind == HandleKind.AssemblyReference, "QUERY_COMMAND_BASE_UNSUPPORTED");
                var assembly = r.GetAssemblyReference((AssemblyReferenceHandle)type.ResolutionScope);
                assemblyName = r.GetString(assembly.Name);
                version = assembly.Version;
                culture = assembly.Culture.IsNil ? "neutral" : r.GetString(assembly.Culture);
                byte[] key = r.GetBlobBytes(assembly.PublicKeyOrToken);
                Need(key.Length <= 16384, "QUERY_SIGNATURE_LIMIT");
                if ((assembly.Flags & AssemblyFlags.PublicKey) != 0 && key.Length != 0)
                {
                    byte[] digest = SHA1.HashData(key);
                    key = digest.Skip(digest.Length - 8).Reverse().ToArray();
                }
                Need(key.Length == 0 || key.Length == 8, "QUERY_COMMAND_ASSEMBLY_TOKEN");
                token = key.Length == 0 ? "null" : Convert.ToHexString(key).ToLowerInvariant();
            }
            Need(assemblyName.Length <= 256 && culture.Length <= 64 && name.Length <= 512,
                "QUERY_STRING_LIMIT");
            return assemblyName + ", Version=" + version + ", Culture=" + culture
                + ", PublicKeyToken=" + token + "::" + name;
        }

        static bool QueryCommandMethodName(string name, string expected)
        {
            Need(name.Length <= 256, "QUERY_STRING_LIMIT");
            int dot = name.LastIndexOf('.');
            return String.Equals(dot < 0 ? name : name.Substring(dot + 1), expected, StringComparison.Ordinal);
        }

        static string QueryImplementationName(MetadataReader r, EntityHandle handle)
        {
            Need(handle.Kind == HandleKind.MethodDefinition || handle.Kind == HandleKind.MemberReference,
                "QUERY_COMMAND_IMPLEMENTATION");
            return handle.Kind == HandleKind.MethodDefinition
                ? r.GetString(r.GetMethodDefinition((MethodDefinitionHandle)handle).Name)
                : r.GetString(r.GetMemberReference((MemberReferenceHandle)handle).Name);
        }

        static Dictionary<string, object> QueryCommandType(MetadataReader r, int fieldToken,
            int registrationToken, SortedSet<string> flags)
        {
            var field = r.GetFieldDefinition(MetadataTokens.FieldDefinitionHandle(fieldToken & 0xffffff));
            var signature = r.GetBlobReader(field.Signature);
            Need(signature.Length <= 256 && signature.ReadSignatureHeader().Kind == SignatureKind.Field
                && signature.ReadByte() == 0x12, "QUERY_COMMAND_FIELD_SHAPE");
            var handle = signature.ReadTypeHandle();
            Need(signature.RemainingBytes == 0 && handle.Kind == HandleKind.TypeDefinition,
                "QUERY_COMMAND_NOT_LOCAL");
            var registration = r.GetMethodDefinition(MetadataTokens.MethodDefinitionHandle(registrationToken & 0xffffff));
            Need(registration.GetDeclaringType() == (TypeDefinitionHandle)handle
                && r.GetString(registration.Name) == "RegisterBindings", "QUERY_COMMAND_OWNER");
            var type = r.GetTypeDefinition((TypeDefinitionHandle)handle);
            var canExecute = new List<object>();
            var execute = new List<object>();
            int methodCount = 0;
            foreach (var methodHandle in type.GetMethods())
            {
                Need(++methodCount <= 64, "QUERY_COMMAND_METHOD_LIMIT");
                string name = r.GetString(r.GetMethodDefinition(methodHandle).Name);
                bool can = QueryCommandMethodName(name, "CanExecute");
                if (can || QueryCommandMethodName(name, "Execute"))
                {
                    Need(canExecute.Count + execute.Count < 8, "QUERY_COMMAND_METHOD_LIMIT");
                    (can ? canExecute : execute).Add(QueryMember(r, MetadataTokens.GetToken(methodHandle), false, flags));
                }
            }
            var implementations = new List<object>();
            int implementationCount = 0, otherImplementations = 0;
            foreach (var implementationHandle in type.GetMethodImplementations())
            {
                Need(++implementationCount <= 16, "QUERY_COMMAND_IMPLEMENTATION_LIMIT");
                var implementation = r.GetMethodImplementation(implementationHandle);
                string bodyName = QueryImplementationName(r, implementation.MethodBody);
                string declarationName = QueryImplementationName(r, implementation.MethodDeclaration);
                if (!QueryCommandMethodName(bodyName, "CanExecute") && !QueryCommandMethodName(bodyName, "Execute")
                    && !QueryCommandMethodName(declarationName, "CanExecute")
                    && !QueryCommandMethodName(declarationName, "Execute"))
                {
                    otherImplementations++;
                    continue;
                }
                var body = QueryMember(r, MetadataTokens.GetToken(implementation.MethodBody), false, flags);
                var declaration = QueryMember(r, MetadataTokens.GetToken(implementation.MethodDeclaration), false, flags);
                if (implementation.MethodBody.Kind != HandleKind.MethodDefinition
                    || r.GetMethodDefinition((MethodDefinitionHandle)implementation.MethodBody).GetDeclaringType()
                        != (TypeDefinitionHandle)handle)
                    flags.Add("COMMAND_METHOD_IMPL_BODY_NOT_LOCAL");
                implementations.Add(Obj("body_token", body["token"], "body_name", bodyName,
                    "body_attributes", body["attributes"], "declaration_token", declaration["token"],
                    "declaration_owner", declaration["owner"], "declaration_name", declarationName,
                    "declaration_signature", declaration["signature"]));
            }
            var interfaces = new List<string>();
            int interfaceCount = 0;
            foreach (var interfaceHandle in type.GetInterfaceImplementations())
            {
                Need(++interfaceCount <= 16, "QUERY_COMMAND_INTERFACE_LIMIT");
                var implemented = r.GetInterfaceImplementation(interfaceHandle).Interface;
                if (implemented.Kind == HandleKind.TypeSpecification)
                {
                    flags.Add("COMMAND_INTERFACE_TYPESPEC_UNRESOLVED");
                    continue;
                }
                if (TypeName(r, implemented) == "System.Windows.Input.ICommand")
                    interfaces.Add(QueryExactTypeIdentity(r, implemented));
            }
            string baseIdentity = null;
            if (type.BaseType.Kind == HandleKind.TypeSpecification)
                flags.Add("COMMAND_BASE_TYPESPEC_UNRESOLVED");
            else if (!type.BaseType.IsNil)
                baseIdentity = QueryExactTypeIdentity(r, type.BaseType);
            return Obj("role", "command", "token", Hex(MetadataTokens.GetToken(handle)),
                "name", TypeName(r, handle), "attributes", (int)type.Attributes, "base", baseIdentity,
                "surface", Obj("declared_can_execute", canExecute, "declared_execute", execute,
                    "method_impls", implementations, "direct_icommand", interfaces.Count != 0,
                    "icommand_references", interfaces, "other_method_impl_count", otherImplementations));
        }

        static object QueryObservations(PEReader pe, MetadataReader r)
        {
            var flags = new SortedSet<string>(StringComparer.Ordinal);
            var handler = Body(pe, r, 0x0600035f, View + ".CmdSwitchGroup_CanExecute");
            var busyCall = Call(r, handler, Manager + ".get_IsBusy");
            var availabilityCall = Call(r, handler, Manager + ".get_IsConnectionAvailable");
            Need((busyCall.Token & unchecked((int)0xff000000)) == 0x06000000,
                "QUERY_BUSY_GETTER_NOT_LOCAL");
            var busy = Body(pe, r, busyCall.Token, Manager + ".get_IsBusy");
            var availability = Body(pe, r, 0x06000131, Manager + ".get_IsConnectionAvailable");
            var query = Call(r, availability, "Knx.Ets.Sdk.Root.IsConnectionAvailable");
            var types = new List<object>();
            int[] typeTokens = { 0x0200003e, 0x0200001a };
            string[] typeNames = { View, Manager };
            for (int i = 0; i < typeTokens.Length; i++)
            {
                var handle = MetadataTokens.TypeDefinitionHandle(typeTokens[i] & 0xffffff);
                var type = r.GetTypeDefinition(handle);
                Need(TypeName(r, handle) == typeNames[i], "QUERY_TYPE_IDENTITY");
                types.Add(Obj("role", i == 0 ? "view" : "manager", "token", Hex(typeTokens[i]),
                    "name", typeNames[i], "attributes", (int)type.Attributes,
                    "base", type.BaseType.IsNil ? null : TypeName(r, type.BaseType)));
            }
            types.Add(QueryCommandType(r, 0x0400015b, 0x060002eb, flags));
            var fields = new List<object>();
            var cacheReads = availability.Where(x => x.Op == OpCodes.Ldfld
                && Member(r, x.Token) == Manager + ".mIsConnectionAvailable")
                .Select(x => x.Token).Distinct().ToArray();
            Need(cacheReads.Length == 1, "QUERY_CACHE_FIELD");
            int cache = cacheReads[0];
            int[] tokens = { 0x0400015b, 0x04000167, cache };
            string[] roles = { "command", "tree", "cache" };
            for (int i = 0; i < tokens.Length; i++)
            {
                var field = QueryMember(r, tokens[i], true, flags);
                field.Add("role", roles[i]);
                fields.Add(field);
            }
            var busyFields = busy.Where(x => x.Op == OpCodes.Ldfld || x.Op == OpCodes.Ldsfld)
                .Select(x => x.Token).Distinct().ToArray();
            if (busyFields.Length == 1)
            {
                var field = QueryMember(r, busyFields[0], true, flags);
                if ((string)field["type"] == "Boolean" && (string)field["owner"] == Manager)
                {
                    field.Add("role", "busy");
                    fields.Add(field);
                }
                else flags.Add("BUSY_BACKING_NOT_UNIQUE_DIRECT_FIELD");
            }
            else flags.Add("BUSY_BACKING_NOT_UNIQUE_DIRECT_FIELD");
            var handlerInfo = QueryMethodInfo(pe, r, 0x0600035f,
                View + ".CmdSwitchGroup_CanExecute", "handler", availabilityCall, flags);
            var busyInfo = QueryMethodInfo(pe, r, busyCall.Token, Manager + ".get_IsBusy", "busy", null, flags);
            var availabilityInfo = QueryMethodInfo(pe, r, 0x06000131,
                Manager + ".get_IsConnectionAvailable", "availability", query, flags);
            return Obj("types", types, "fields", fields,
                "methods", new[] { handlerInfo, busyInfo, availabilityInfo },
                "sdk_query", Obj("method_token", "06000131", "call_token", Hex(query.Token),
                    "offset", query.Offset, "covering_regions", QueryCovered(availabilityInfo),
                    "handler_covering_regions", QueryCovered(handlerInfo)),
                "unsupported_patterns", flags.ToArray(),
                "limitations", new[] {
                    "Only the selected handler and two manager getter bodies are inventoried.",
                    "References and covering exception regions do not establish effects or exception propagation.",
                    "Called methods, WPF dispatch, SDK execution, dynamic targets and runtime values remain unexamined.",
                    "The command surface covers local declarations and direct interfaces. Inherited dispatch is unexamined."
                });
        }

        static void QueryOutputLimit(string result)
        {
            Need(Utf8.GetByteCount(result) < 16384
                && result.Count(x => x == '{' || x == '[') <= 96, "QUERY_OUTPUT_LIMIT");
        }

        static int SelfTestQueryCommand()
        {
            int passed = 0;
            for (int profile = 0; profile < 6; profile++)
            {
                var metadata = new MetadataBuilder();
                metadata.AddModule(0, metadata.GetOrAddString("Owned.CommandSurface"),
                    metadata.GetOrAddGuid(Guid.Empty), default, default);
                var dependency = metadata.AddAssemblyReference(metadata.GetOrAddString("Owned.Contracts"),
                    new Version(1, 2, 3, 4), default,
                    metadata.GetOrAddBlob(new byte[] { 1, 2, 3, 4, 5, 6, 7, 8 }), 0, default);
                var baseType = metadata.AddTypeReference(dependency,
                    metadata.GetOrAddString("Owned"), metadata.GetOrAddString("Base"));
                var contract = metadata.AddTypeReference(dependency,
                    metadata.GetOrAddString("System.Windows.Input"), metadata.GetOrAddString("ICommand"));
                metadata.AddTypeDefinition(TypeAttributes.NotPublic, default,
                    metadata.GetOrAddString("<Module>"), default,
                    MetadataTokens.FieldDefinitionHandle(1), MetadataTokens.MethodDefinitionHandle(1));
                var command = metadata.AddTypeDefinition(TypeAttributes.Public,
                    metadata.GetOrAddString("Owned"), metadata.GetOrAddString("Command"), baseType,
                    MetadataTokens.FieldDefinitionHandle(1), MetadataTokens.MethodDefinitionHandle(1));
                if (profile == 2)
                    metadata.AddTypeDefinition(TypeAttributes.Public,
                        metadata.GetOrAddString("Owned"), metadata.GetOrAddString("Other"), baseType,
                        MetadataTokens.FieldDefinitionHandle(2), MetadataTokens.MethodDefinitionHandle(1));
                metadata.AddFieldDefinition(FieldAttributes.Public | FieldAttributes.Static,
                    metadata.GetOrAddString("Selected"), metadata.GetOrAddBlob(new byte[] { 6, 0x12,
                        (byte)(profile == 3 ? 5 : 8) }));
                var noArgs = metadata.GetOrAddBlob(new byte[] { 0, 0, 1 });
                var canSignature = metadata.GetOrAddBlob(new byte[] { 0x20, 1, 2, 0x1c });
                var executeSignature = metadata.GetOrAddBlob(new byte[] { 0x20, 1, 1, 0x1c });
                metadata.AddMethodDefinition(MethodAttributes.Public | MethodAttributes.Static,
                    MethodImplAttributes.IL, metadata.GetOrAddString("RegisterBindings"), noArgs,
                    0, MetadataTokens.ParameterHandle(1));
                if (profile == 1)
                {
                    var can = metadata.AddMethodDefinition(MethodAttributes.Private | MethodAttributes.Virtual,
                        MethodImplAttributes.IL, metadata.GetOrAddString("System.Windows.Input.ICommand.CanExecute"),
                        canSignature, 0, MetadataTokens.ParameterHandle(1));
                    var execute = metadata.AddMethodDefinition(MethodAttributes.Public,
                        MethodImplAttributes.IL, metadata.GetOrAddString("Execute"),
                        executeSignature, 0, MetadataTokens.ParameterHandle(1));
                    var adapted = metadata.AddMethodDefinition(MethodAttributes.Private,
                        MethodImplAttributes.IL, metadata.GetOrAddString("Adapted"),
                        executeSignature, 0, MetadataTokens.ParameterHandle(1));
                    var canDeclaration = metadata.AddMemberReference(contract,
                        metadata.GetOrAddString("CanExecute"), canSignature);
                    var executeDeclaration = metadata.AddMemberReference(contract,
                        metadata.GetOrAddString("Execute"), executeSignature);
                    metadata.AddMethodImplementation(command, can, canDeclaration);
                    metadata.AddMethodImplementation(command, adapted, executeDeclaration);
                    metadata.AddInterfaceImplementation(command, contract);
                }
                if (profile == 4)
                {
                    var generic = metadata.AddTypeSpecification(metadata.GetOrAddBlob(
                        new byte[] { 0x15, 0x12, 5, 1, 0x1c }));
                    metadata.AddInterfaceImplementation(command, generic);
                }
                if (profile == 5)
                    for (int i = 0; i < 17; i++) metadata.AddInterfaceImplementation(command, contract);
                var image = new BlobBuilder();
                new MetadataRootBuilder(metadata).Serialize(image, 0, 0);
                using (var provider = MetadataReaderProvider.FromMetadataImage(ImmutableArray.Create(image.ToArray())))
                {
                    var reader = provider.GetMetadataReader();
                    var flags = new SortedSet<string>(StringComparer.Ordinal);
                    if (profile == 2)
                        Reject(() => QueryCommandType(reader, 0x04000001, 0x06000001, flags), "QUERY_COMMAND_OWNER");
                    else if (profile == 3)
                        Reject(() => QueryCommandType(reader, 0x04000001, 0x06000001, flags), "QUERY_COMMAND_NOT_LOCAL");
                    else if (profile == 5)
                        Reject(() => QueryCommandType(reader, 0x04000001, 0x06000001, flags), "QUERY_COMMAND_INTERFACE_LIMIT");
                    else
                    {
                        var value = QueryCommandType(reader, 0x04000001, 0x06000001, flags);
                        var surface = (Dictionary<string, object>)value["surface"];
                        RequireQueryCommandTestBase(value);
                        Need((bool)surface["direct_icommand"] == (profile == 1), "QUERY_SELFTEST");
                        Need(((List<object>)surface["declared_can_execute"]).Count == (profile == 1 ? 1 : 0)
                            && ((List<object>)surface["declared_execute"]).Count == (profile == 1 ? 1 : 0)
                            && ((List<object>)surface["method_impls"]).Count == (profile == 1 ? 2 : 0), "QUERY_SELFTEST");
                        Need(flags.Contains("COMMAND_INTERFACE_TYPESPEC_UNRESOLVED") == (profile == 4),
                            "QUERY_SELFTEST");
                    }
                    passed++;
                }
            }
            return passed;
        }

        static void RequireQueryCommandTestBase(Dictionary<string, object> value)
        {
            Need((string)value["name"] == "Owned.Command"
                && (string)value["base"] == "Owned.Contracts, Version=1.2.3.4, Culture=neutral, "
                    + "PublicKeyToken=0102030405060708::Owned.Base", "QUERY_SELFTEST");
        }

        static int SelfTestQueryExceptionSection()
        {
            var metadata = new MetadataBuilder();
            metadata.AddModule(0, metadata.GetOrAddString("Owned.ExceptionSection"),
                metadata.GetOrAddGuid(Guid.Empty), default, default);
            metadata.AddAssembly(metadata.GetOrAddString("Owned.ExceptionSection"),
                new Version(1, 0, 0, 0), default, default, 0, AssemblyHashAlgorithm.None);
            var dependency = metadata.AddAssemblyReference(metadata.GetOrAddString("Owned.Dependency"),
                new Version(1, 0, 0, 0), default, default, 0, default);
            var runtime = metadata.AddAssemblyReference(metadata.GetOrAddString("mscorlib"),
                new Version(4, 0, 0, 0), default, default, 0, default);
            var external = metadata.AddTypeReference(dependency,
                metadata.GetOrAddString("Owned"), metadata.GetOrAddString("External"));
            var exception = metadata.AddTypeReference(runtime,
                metadata.GetOrAddString("System"), metadata.GetOrAddString("Exception"));
            var objectType = metadata.AddTypeReference(runtime,
                metadata.GetOrAddString("System"), metadata.GetOrAddString("Object"));
            var target = metadata.AddMemberReference(external, metadata.GetOrAddString("Check"),
                metadata.GetOrAddBlob(new byte[] { 0, 0, 2 }));
            metadata.AddTypeDefinition(TypeAttributes.NotPublic, default,
                metadata.GetOrAddString("<Module>"), default,
                MetadataTokens.FieldDefinitionHandle(1), MetadataTokens.MethodDefinitionHandle(1));
            metadata.AddTypeDefinition(TypeAttributes.Public, metadata.GetOrAddString("Owned"),
                metadata.GetOrAddString("ExceptionQuery"), objectType,
                MetadataTokens.FieldDefinitionHandle(1), MetadataTokens.MethodDefinitionHandle(1));

            // The first call starts the try range. The second starts the catch handler.
            // The third starts at the handler's exclusive end. None of this owned IL is executed.
            byte[] body = Bytes(w => {
                w.Write((byte)0x28); w.Write(MetadataTokens.GetToken(target)); w.Write((byte)0x26);
                w.Write((byte)0xde); w.Write((byte)9);
                w.Write((byte)0x28); w.Write(MetadataTokens.GetToken(target)); w.Write((byte)0x26);
                w.Write((byte)0x26); w.Write((byte)0xde); w.Write((byte)0);
                w.Write((byte)0x28); w.Write(MetadataTokens.GetToken(target)); w.Write((byte)0x26);
                w.Write((byte)0x2a);
            });
            Need(body.Length == 24, "QUERY_SELFTEST");
            var stream = new BlobBuilder();
            stream.WriteInt32(0);
            // A three-word fat method header carries the MoreSects flag and max stack two.
            stream.WriteUInt16(0x300b);
            stream.WriteUInt16(2);
            stream.WriteInt32(body.Length);
            stream.WriteInt32(0);
            stream.WriteBytes(body);
            // One small exception section: catch [0,8), handler [8,17).
            stream.WriteByte(1);
            stream.WriteByte(16);
            stream.WriteUInt16(0);
            stream.WriteUInt16(0);
            stream.WriteUInt16(0);
            stream.WriteByte(8);
            stream.WriteUInt16(8);
            stream.WriteByte(9);
            stream.WriteInt32(MetadataTokens.GetToken(exception));
            metadata.AddMethodDefinition(MethodAttributes.Public | MethodAttributes.Static,
                MethodImplAttributes.IL, metadata.GetOrAddString("Check"),
                metadata.GetOrAddBlob(new byte[] { 0, 0, 1 }), 4, MetadataTokens.ParameterHandle(1));
            var image = new BlobBuilder();
            new ManagedPEBuilder(new PEHeaderBuilder(), new MetadataRootBuilder(metadata), stream,
                flags: CorFlags.ILOnly).Serialize(image);
            using (var pe = new PEReader(ImmutableArray.Create(image.ToArray())))
            {
                var reader = pe.GetMetadataReader();
                var instructions = Body(pe, reader, 0x06000001, "Owned.ExceptionQuery.Check");
                int passed = 0;
                foreach (int offset in new[] { 0, 8, 17 })
                {
                    var selected = instructions.Single(x => x.Offset == offset && IsCall(x));
                    var flags = new SortedSet<string>(StringComparer.Ordinal);
                    var method = QueryMethodInfo(pe, reader, 0x06000001,
                        "Owned.ExceptionQuery.Check", "owned", selected, flags);
                    var regions = (List<object>)method["exception_regions"];
                    Need(regions.Count == 1 && (int)method["selected_call_offset"] == offset,
                        "QUERY_SELFTEST");
                    var region = (Dictionary<string, object>)regions[0];
                    Need((string)region["kind"] == "Catch"
                        && (int)region["try_offset"] == 0 && (int)region["try_length"] == 8
                        && (int)region["handler_offset"] == 8 && (int)region["handler_length"] == 9
                        && (string)region["catch_type"] == "mscorlib@4.0.0.0::System.Exception"
                        && (bool)region["covers_selected_call"] == (offset == 0), "QUERY_SELFTEST");
                    Need(QueryCovered(method).SequenceEqual(offset == 0 ? new[] { 0 } : new int[0]),
                        "QUERY_SELFTEST");
                    passed++;
                }
                return passed;
            }
        }

        public static string SelfTestQuery()
        {
            int passed = 0;
            var boundaries = new HashSet<int> { 0, 1, 3, 4, 6, 7, 8 };
            var covered = QueryRegion("Catch", 0, 4, 4, 3, "Owned.Error", -1, 1, 3, 8, boundaries);
            Need((bool)covered["covers_selected_call"], "QUERY_SELFTEST");
            passed++;
            var outside = QueryRegion("Finally", 0, 4, 4, 3, null, -1, 6, 7, 8, boundaries);
            Need(!(bool)outside["covers_selected_call"], "QUERY_SELFTEST");
            passed++;
            Reject(() => QueryRegion("Catch", 0, 4, 4, 3, "Owned.Error", -1, 3, 6, 8, boundaries),
                "QUERY_REGION_PARTIAL_CALL");
            passed++;
            Reject(() => QueryRegion("Finally", 0, 2, 4, 3, null, -1, 0, 1, 8, boundaries),
                "QUERY_REGION_BOUNDARY");
            passed++;
            Reject(() => QueryRegion("Filter", 0, 4, 4, 3, null, 6, 1, 3, 8, boundaries),
                "QUERY_FILTER_RANGE");
            passed++;
            Reject(() => QueryRegion("Catch", 0, 4, 4, 3, null, -1, 1, 3, 8, boundaries),
                "QUERY_CATCH_TYPE");
            passed++;
            QueryOutputLimit(new string('x', 16383));
            QueryOutputLimit(new string('[', 96));
            passed++;
            Reject(() => QueryOutputLimit(new string('x', 16384)), "QUERY_OUTPUT_LIMIT");
            Reject(() => QueryOutputLimit(new string('[', 97)), "QUERY_OUTPUT_LIMIT");
            Reject(() => QueryOutputLimit(new string('\u00e9', 8192)), "QUERY_OUTPUT_LIMIT");
            passed += 3;
            var flags = new SortedSet<string>(StringComparer.Ordinal);
            foreach (var op in new[] { OpCodes.Calli, OpCodes.Ldftn, OpCodes.Ldtoken, OpCodes.Stobj,
                OpCodes.Jmp, OpCodes.Cpobj, OpCodes.Stelem_I4 })
                QueryPatterns(new Ins { Op = op }, flags);
            Need(flags.SetEquals(new[] { "INDIRECT_CALL", "METHOD_POINTER_LOAD", "METADATA_HANDLE_LOAD",
                "INDIRECT_OR_OBJECT_MEMORY_WRITE", "METHOD_JUMP_TRANSFER" }), "QUERY_SELFTEST");
            passed++;
            Need(QueryFieldAccess(OpCodes.Ldfld) == "read" && QueryFieldAccess(OpCodes.Stsfld) == "write"
                && QueryFieldAccess(OpCodes.Ldflda) == "address", "QUERY_SELFTEST");
            passed++;
            var metadata = new MetadataBuilder();
            metadata.AddModule(0, metadata.GetOrAddString("Owned.Query"),
                metadata.GetOrAddGuid(Guid.Empty), default, default);
            var dependency = metadata.AddAssemblyReference(metadata.GetOrAddString("Owned.Dependency"),
                new Version(1, 0, 0, 0), default, default, 0, default);
            var external = metadata.AddTypeReference(dependency,
                metadata.GetOrAddString("Owned"), metadata.GetOrAddString("External"));
            var target = metadata.AddMemberReference(external, metadata.GetOrAddString("Check"),
                metadata.GetOrAddBlob(new byte[] { 0, 0, 2 }));
            var fieldSignature = metadata.GetOrAddBlob(new byte[] { 6, 2 });
            var excessive = metadata.GetOrAddBlob(new byte[] { 0, 127, 2 });
            var trailing = metadata.GetOrAddBlob(new byte[] { 6, 2, 0 });
            var deep = metadata.GetOrAddBlob(new byte[] { 6, 0x1d, 0x1d, 0x1d, 0x1d, 0x1d,
                0x1d, 0x1d, 0x1d, 0x1d, 2 });
            metadata.AddTypeDefinition(TypeAttributes.NotPublic, default,
                metadata.GetOrAddString("<Module>"), default,
                MetadataTokens.FieldDefinitionHandle(1), MetadataTokens.MethodDefinitionHandle(1));
            metadata.AddTypeDefinition(TypeAttributes.Public, metadata.GetOrAddString("Owned"),
                metadata.GetOrAddString("Query"), default,
                MetadataTokens.FieldDefinitionHandle(1), MetadataTokens.MethodDefinitionHandle(1));
            metadata.AddFieldDefinition(FieldAttributes.Private, metadata.GetOrAddString("Value"), fieldSignature);
            // Owned IL is parsed as bytes only. No fixture method is loaded or invoked.
            byte[] body = Bytes(w => {
                w.Write((byte)0x02); w.Write((byte)0x7b); w.Write(0x04000001); w.Write((byte)0x26);
                w.Write((byte)0x02); w.Write((byte)0x17); w.Write((byte)0x7d); w.Write(0x04000001);
                w.Write((byte)0x28); w.Write(MetadataTokens.GetToken(target)); w.Write((byte)0x2a);
            });
            var stream = new BlobBuilder();
            stream.WriteInt32(0);
            stream.WriteByte((byte)((body.Length << 2) | 2));
            stream.WriteBytes(body);
            metadata.AddMethodDefinition(MethodAttributes.Public, MethodImplAttributes.IL,
                metadata.GetOrAddString("Check"), metadata.GetOrAddBlob(new byte[] { 0x20, 0, 2 }),
                4, MetadataTokens.ParameterHandle(1));
            var image = new BlobBuilder();
            new ManagedPEBuilder(new PEHeaderBuilder(), new MetadataRootBuilder(metadata), stream,
                flags: CorFlags.ILOnly).Serialize(image);
            using (var pe = new PEReader(ImmutableArray.Create(image.ToArray())))
            {
                var reader = pe.GetMetadataReader();
                flags.Clear();
                var method = QueryMethodInfo(pe, reader, 0x06000001, "Owned.Query.Check", "owned", null, flags);
                var calls = (List<object>)method["calls"];
                var fields = (List<object>)method["fields"];
                Need(calls.Count == 1 && fields.Count == 2 && (string)method["return_type"] == "Boolean"
                    && (string)((Dictionary<string, object>)fields[0])["access"] == "read"
                    && (string)((Dictionary<string, object>)fields[1])["access"] == "write"
                    && ((List<object>)method["exception_regions"]).Count == 0, "QUERY_SELFTEST");
                passed++;
                var field = QueryMember(reader, 0x04000001, true, flags);
                Need((int)field["attributes"] == (int)FieldAttributes.Private
                    && (string)field["type"] == "Boolean", "QUERY_SELFTEST");
                passed++;
                Reject(() => QueryMethodSignature(reader, excessive), "QUERY_SIGNATURE_LIMIT");
                Reject(() => QueryFieldType(reader, trailing), "QUERY_SIGNATURE");
                Reject(() => QueryFieldType(reader, deep), "QUERY_SIGNATURE_LIMIT");
                Reject(() => QueryMember(reader, 0x04000001, false, flags), "QUERY_MEMBER_UNSUPPORTED");
                passed += 4;
                Need(JsonSerializer.Serialize(method) == JsonSerializer.Serialize(QueryMethodInfo(pe, reader,
                    0x06000001, "Owned.Query.Check", "owned", null, flags)), "QUERY_SELFTEST");
                passed++;
            }
            passed += SelfTestQueryCommand();
            passed += SelfTestQueryExceptionSection();
            return "PASS owned_query_cases=" + passed + " original_input=NOT_READ runtime_execution=NOT_RUN";
        }

        static object[] ViewSelectionMethods(PEReader pe, MetadataReader r, int[] tokens,
            string owner, SortedSet<string> flags)
        {
            Need(tokens.Length == 3 && tokens.Distinct().Count() == 3, "VIEW_METHOD_SELECTION");
            var handler = Body(pe, r, tokens[0], owner + ".ToolStripButtonCommissioning_Click");
            var getter = Call(r, handler, owner + ".get_CommissioningView");
            var setter = Call(r, handler, owner + ".set_ContentView");
            Need(getter.Token == tokens[1] && setter.Token == tokens[2]
                && getter.Offset < setter.Offset, "VIEW_ACCESSOR_RELATIONSHIP");
            return new object[] {
                QueryMethodInfo(pe, r, tokens[0], owner + ".ToolStripButtonCommissioning_Click",
                    "toolbar", setter, flags),
                QueryMethodInfo(pe, r, tokens[1], owner + ".get_CommissioningView", "getter", null, flags),
                QueryMethodInfo(pe, r, tokens[2], owner + ".set_ContentView", "setter", null, flags)
            };
        }

        static object ViewSelectionObservations(PEReader pe, MetadataReader r)
        {
            var flags = new SortedSet<string>(StringComparer.Ordinal);
            var types = new List<object>();
            int[] tokens = { 0x02000046, 0x0200003e };
            string[] names = { "Dali.DcaApp.MainDialog", View };
            for (int i = 0; i < tokens.Length; i++)
            {
                var handle = MetadataTokens.TypeDefinitionHandle(tokens[i] & 0xffffff);
                var type = r.GetTypeDefinition(handle);
                Need(TypeName(r, handle) == names[i], "VIEW_TYPE_IDENTITY");
                types.Add(Obj("role", i == 0 ? "main_dialog" : "commissioning_view",
                    "token", Hex(tokens[i]), "name", names[i], "attributes", (int)type.Attributes,
                    "base", type.BaseType.IsNil ? null : QueryExactTypeIdentity(r, type.BaseType)));
            }
            var methods = ViewSelectionMethods(pe, r, new[] { 0x06000447, 0x06000442, 0x06000441 },
                names[0], flags);
            return Obj("types", types, "methods", methods, "unsupported_patterns", flags.ToArray(),
                "limitations", new[] {
                    "Only the toolbar handler and its selected getter and setter bodies are inventoried.",
                    "Call order and metadata references do not establish runtime effects or reachable branches.",
                    "Called constructors and methods are not followed. Static initializers and event effects remain unexamined.",
                    "View display, WPF routing, commissioning actions, bus isolation and runtime values are NOT RUN.",
                    "The reader does not resolve or report string literal values from these three method bodies."
                });
        }

        public static string SelfTestViewSelection()
        {
            int passed = 0;
            foreach (int variant in new[] { 0, 1, 2, 3 })
            {
                var metadata = new MetadataBuilder();
                metadata.AddModule(0, metadata.GetOrAddString("Owned.ViewSelection"),
                    metadata.GetOrAddGuid(Guid.Empty), default, default);
                metadata.AddTypeDefinition(TypeAttributes.NotPublic, default,
                    metadata.GetOrAddString("<Module>"), default,
                    MetadataTokens.FieldDefinitionHandle(1), MetadataTokens.MethodDefinitionHandle(1));
                metadata.AddTypeDefinition(TypeAttributes.Public, metadata.GetOrAddString("Owned"),
                    metadata.GetOrAddString("MainDialog"), default,
                    MetadataTokens.FieldDefinitionHandle(1), MetadataTokens.MethodDefinitionHandle(1));
                byte[] handler = Bytes(w => {
                    w.Write((byte)0x28); w.Write(variant == 2 ? 0x06000003 : 0x06000002);
                    if (variant == 1) { w.Write((byte)0x28); w.Write(0x06000002); }
                    w.Write((byte)0x28); w.Write(variant == 2 ? 0x06000002 : 0x06000003);
                    w.Write((byte)0x2a);
                });
                var stream = new BlobBuilder();
                stream.WriteInt32(0);
                int[] offsets = new int[3];
                for (int i = 0; i < 3; i++)
                {
                    byte[] body = i == 0 ? handler : new byte[] { 0x2a };
                    offsets[i] = stream.Count;
                    stream.WriteByte((byte)((body.Length << 2) | 2));
                    stream.WriteBytes(body);
                }
                string[] names = { "ToolStripButtonCommissioning_Click", "get_CommissioningView",
                    variant == 3 ? "Changed" : "set_ContentView" };
                for (int i = 0; i < 3; i++)
                    metadata.AddMethodDefinition(MethodAttributes.Public | MethodAttributes.Static,
                        MethodImplAttributes.IL, metadata.GetOrAddString(names[i]),
                        metadata.GetOrAddBlob(new byte[] { 0, 0, 1 }), offsets[i], MetadataTokens.ParameterHandle(1));
                var image = new BlobBuilder();
                new ManagedPEBuilder(new PEHeaderBuilder(), new MetadataRootBuilder(metadata), stream,
                    flags: CorFlags.ILOnly).Serialize(image);
                using (var pe = new PEReader(ImmutableArray.Create(image.ToArray())))
                {
                    var reader = pe.GetMetadataReader();
                    var flags = new SortedSet<string>(StringComparer.Ordinal);
                    Action inspect = () => ViewSelectionMethods(pe, reader, new[] { 0x06000001,
                        0x06000002, 0x06000003 }, "Owned.MainDialog", flags);
                    if (variant == 0)
                    {
                        var value = ViewSelectionMethods(pe, reader, new[] { 0x06000001,
                            0x06000002, 0x06000003 }, "Owned.MainDialog", flags);
                        Need(value.Length == 3 && flags.Count == 0
                            && (int)((Dictionary<string, object>)value[0])["selected_call_offset"] == 5,
                            "VIEW_SELFTEST");
                        QueryOutputLimit(JsonSerializer.Serialize(value));
                        Reject(() => ViewSelectionMethods(pe, reader, new[] { 0x06000001,
                            0x06000001, 0x06000003 }, "Owned.MainDialog", flags), "VIEW_METHOD_SELECTION");
                        Reject(() => ViewSelectionMethods(pe, reader, new[] { 0x06000001,
                            0x06000002 }, "Owned.MainDialog", flags), "VIEW_METHOD_SELECTION");
                        Reject(() => ViewSelectionMethods(pe, reader, new[] { 0x06000001,
                            0x06000002, 0x06000003 }, "Owned.Other", flags), "METHOD_IDENTITY");
                        passed += 3;
                    }
                    else Reject(inspect, variant == 2 ? "VIEW_ACCESSOR_RELATIONSHIP" : "CALL_RELATIONSHIP");
                    passed++;
                }
            }
            return "PASS owned_view_selection_cases=" + passed
                + " original_input=NOT_READ runtime_execution=NOT_RUN";
        }

        static void DialogBudget(int methods, int bytes, int instructions, int sites)
        {
            Need(methods >= 0 && methods <= 128 && bytes >= 0 && bytes <= 65536
                && instructions >= 0 && instructions <= 8192 && sites >= 0 && sites <= 64,
                "DIALOG_INSPECTION_LIMIT");
        }

        static string DialogName(MetadataReader r, int token, bool field)
        {
            string name = field
                ? r.GetString(r.GetFieldDefinition(MetadataTokens.FieldDefinitionHandle(token & 0xffffff)).Name)
                : r.GetString(r.GetMethodDefinition(MetadataTokens.MethodDefinitionHandle(token & 0xffffff)).Name);
            Need(name.Length > 0 && name.Length <= 256 && name.All(c => c >= 32), "DIALOG_NAME_LIMIT");
            return name;
        }

        static bool DialogLocalMethod(MetadataReader r, TypeDefinitionHandle owner, int token)
        {
            return (token & unchecked((int)0xff000000)) == 0x06000000
                && r.GetMethodDefinition(MetadataTokens.MethodDefinitionHandle(token & 0xffffff)).GetDeclaringType() == owner;
        }

        static void DialogStartupLimit(int count)
        {
            Need(count >= 0 && count <= 24, "DIALOG_STARTUP_LIMIT");
        }

        static bool DialogBackgroundWorker(MetadataReader r, Ins instruction)
        {
            if ((instruction.Op != OpCodes.Call && instruction.Op != OpCodes.Callvirt
                && instruction.Op != OpCodes.Newobj)
                || (instruction.Token & unchecked((int)0xff000000)) != 0x0a000000) return false;
            var member = r.GetMemberReference(MetadataTokens.MemberReferenceHandle(instruction.Token & 0xffffff));
            if (member.Parent.Kind != HandleKind.TypeReference) return false;
            var type = r.GetTypeReference((TypeReferenceHandle)member.Parent);
            return type.ResolutionScope.Kind == HandleKind.AssemblyReference
                && r.GetString(type.Namespace) == "System.ComponentModel"
                && r.GetString(type.Name) == "BackgroundWorker";
        }

        static void DialogStartupAdd(MetadataReader r, int method, Ins instruction,
            List<Dictionary<string, object>> startup)
        {
            if (startup.Any(x => (string)x["method"] == Hex(method) && (int)x["offset"] == instruction.Offset)) return;
            DialogStartupLimit(startup.Count + 1);
            var target = MetadataTokens.EntityHandle(instruction.Token);
            string owner, name;
            if (target.Kind == HandleKind.MethodDefinition)
            {
                var definition = r.GetMethodDefinition((MethodDefinitionHandle)target);
                owner = TypeName(r, definition.GetDeclaringType());
                name = DialogName(r, instruction.Token, false);
            }
            else
            {
                Need(target.Kind == HandleKind.MemberReference, "DIALOG_STARTUP_TARGET_KIND");
                var member = r.GetMemberReference((MemberReferenceHandle)target);
                Need(member.GetKind() == MemberReferenceKind.Method
                    && (member.Parent.Kind == HandleKind.TypeReference || member.Parent.Kind == HandleKind.TypeDefinition),
                    "DIALOG_STARTUP_TARGET_KIND");
                owner = TypeName(r, member.Parent);
                name = r.GetString(member.Name);
            }
            Need(owner.Length > 0 && owner.Length <= 512 && name.Length > 0 && name.Length <= 256
                && name.All(c => c >= 32), "DIALOG_NAME_LIMIT");
            startup.Add(Obj("method", Hex(method), "name", DialogName(r, method, false),
                "offset", instruction.Offset, "kind", instruction.Op.Name, "target", Hex(instruction.Token),
                "target_owner", owner, "target_name", name));
        }

        static Dictionary<string, object> DialogStartupScan(PEReader pe, MetadataReader r,
            TypeDefinitionHandle owner, int constructor, int getter, int setter, int field, int loaded, int completed)
        {
            var declaration = r.GetTypeDefinition(owner);
            DialogBudget(declaration.GetMethods().Count, 0, 0, 0);
            Need(DialogLocalMethod(r, owner, constructor) && DialogLocalMethod(r, owner, getter)
                && DialogLocalMethod(r, owner, setter) && DialogLocalMethod(r, owner, loaded)
                && DialogLocalMethod(r, owner, completed)
                && new[] { constructor, getter, setter, loaded, completed }.Distinct().Count() == 5
                && (field & unchecked((int)0xff000000)) == 0x04000000
                && r.GetFieldDefinition(MetadataTokens.FieldDefinitionHandle(field & 0xffffff)).GetDeclaringType() == owner,
                "DIALOG_TARGET_OWNER");
            Need(DialogName(r, constructor, false) == ".ctor", "DIALOG_CONSTRUCTOR_IDENTITY");
            var sites = new List<object>();
            var startup = new List<Dictionary<string, object>>();
            int bodies = 0, bytes = 0, instructionCount = 0;
            bool constructorInspected = false;
            foreach (var handle in declaration.GetMethods().OrderBy(h => MetadataTokens.GetToken(h)))
            {
                int token = MetadataTokens.GetToken(handle);
                var method = r.GetMethodDefinition(handle);
                if (method.RelativeVirtualAddress == 0) continue;
                var block = pe.GetMethodBody(method.RelativeVirtualAddress);
                Need(block.ExceptionRegions.Length <= 32, "EXCEPTION_LIMIT");
                byte[] il = block.GetILBytes();
                bytes = checked(bytes + il.Length);
                DialogBudget(declaration.GetMethods().Count, bytes, instructionCount, sites.Count);
                var instructions = Decode(il);
                instructionCount = checked(instructionCount + instructions.Count);
                DialogBudget(declaration.GetMethods().Count, bytes, instructionCount, sites.Count);
                bodies++;
                if (token == constructor) constructorInspected = true;
                for (int i = 0; i < instructions.Count; i++)
                {
                    var current = instructions[i];
                    bool selected = current.Token == getter || current.Token == setter || current.Token == field;
                    bool handlerPoint = current.Token == loaded || current.Token == completed;
                    if (handlerPoint)
                    {
                        Need(current.Op.OperandType == OperandType.InlineMethod
                            || current.Op.OperandType == OperandType.InlineTok, "DIALOG_SELECTED_OPERAND");
                        DialogStartupAdd(r, token, current, startup);
                        if ((current.Op == OpCodes.Ldftn || current.Op == OpCodes.Ldvirtftn)
                            && i + 1 < instructions.Count && instructions[i + 1].Op == OpCodes.Newobj)
                        {
                            DialogStartupAdd(r, token, instructions[i + 1], startup);
                            if (i + 2 < instructions.Count && (instructions[i + 2].Op == OpCodes.Call
                                || instructions[i + 2].Op == OpCodes.Callvirt))
                                DialogStartupAdd(r, token, instructions[i + 2], startup);
                        }
                    }
                    bool loadedMethod = token == loaded && (IsCall(current) || current.Op == OpCodes.Ldftn
                        || current.Op == OpCodes.Ldvirtftn) && DialogLocalMethod(r, owner, current.Token);
                    if (loadedMethod || DialogBackgroundWorker(r, current))
                        DialogStartupAdd(r, token, current, startup);
                    bool constructorMethod = token == constructor
                        && (IsCall(current) || current.Op == OpCodes.Ldftn || current.Op == OpCodes.Ldvirtftn)
                        && DialogLocalMethod(r, owner, current.Token);
                    if (!selected && !constructorMethod) continue;
                    bool isField = current.Token == field;
                    if (selected)
                        Need(current.Op.OperandType == (isField ? OperandType.InlineField : OperandType.InlineMethod)
                            || current.Op.OperandType == OperandType.InlineTok, "DIALOG_SELECTED_OPERAND");
                    Ins previous = i == 0 ? null : instructions[i - 1];
                    bool adjacent = (current.Token == getter || current.Token == setter)
                        && (current.Op == OpCodes.Call || current.Op == OpCodes.Callvirt)
                        && previous != null && (previous.Op == OpCodes.Call || previous.Op == OpCodes.Callvirt)
                        && DialogLocalMethod(r, owner, previous.Token);
                    DialogBudget(declaration.GetMethods().Count, bytes, instructionCount, sites.Count + 1);
                    sites.Add(Obj("method", Hex(token), "name", DialogName(r, token, false), "body_bytes", il.Length,
                        "offset", current.Offset, "kind", current.Op.Name, "target", Hex(current.Token),
                        "target_name", DialogName(r, current.Token, isField),
                        "previous", adjacent ? Hex(previous.Token) : null,
                        "previous_name", adjacent ? DialogName(r, previous.Token, false) : null));
                }
            }
            Need(constructorInspected, "DIALOG_CONSTRUCTOR_BODY");
            return Obj("owner", TypeName(r, owner), "type", Hex(MetadataTokens.GetToken(owner)),
                "constructor", Hex(constructor), "method_count", declaration.GetMethods().Count,
                "body_count", bodies, "sites", sites,
                "startup", startup.OrderBy(x => (string)x["method"], StringComparer.Ordinal)
                    .ThenBy(x => (int)x["offset"]).ToArray(), "limitations", new[] {
                    "Only declared method bodies of the selected main dialog are inspected.",
                    "Sites cover direct references to the selected accessors and field plus constructor calls and method pointers to methods on the same type.",
                    "Previous calls record immediate instruction adjacency only. They do not establish argument flow or a selected view.",
                    "Indirect targets, string literal values, event delivery and branch reachability remain unexamined.",
                    "Original execution, active content, UI navigation, bus mediation and isolation are NOT RUN.",
                    "Startup entries cover direct references to the two selected handlers, contiguous constructor references "
                        + "and following call sites, same-type calls and method pointers in the loaded handler, "
                        + "and simple BackgroundWorker member references. They do not establish event registration, delivery or effects."
                });
        }

        static object DialogStartupObservations(PEReader pe, MetadataReader r)
        {
            var owner = MetadataTokens.TypeDefinitionHandle(0x46);
            Need(TypeName(r, owner) == "Dali.DcaApp.MainDialog"
                && r.GetTypeDefinition(owner).GetDeclaringType().IsNil, "DIALOG_OWNER_IDENTITY");
            Method(r, 0x0600042b, "Dali.DcaApp.MainDialog..ctor");
            Method(r, 0x06000442, "Dali.DcaApp.MainDialog.get_CommissioningView");
            Method(r, 0x06000441, "Dali.DcaApp.MainDialog.set_ContentView");
            Method(r, 0x0600042d, "Dali.DcaApp.MainDialog.MainDialog_Loaded");
            Method(r, 0x06000434, "Dali.DcaApp.MainDialog.BackgroundWorker_LoadDataCompleted");
            return DialogStartupScan(pe, r, owner, 0x0600042b, 0x06000442, 0x06000441, 0x040001a5,
                0x0600042d, 0x06000434);
        }

        public static string SelfTestDialogStartup()
        {
            int passed = 0;
            DialogBudget(128, 65536, 8192, 64); passed++;
            foreach (int axis in new[] { 0, 1, 2, 3 })
            {
                int[] values = { 128, 65536, 8192, 64 }; values[axis]++;
                Reject(() => DialogBudget(values[0], values[1], values[2], values[3]), "DIALOG_INSPECTION_LIMIT");
                passed++;
            }
            DialogStartupLimit(24); passed++;
            Reject(() => DialogStartupLimit(25), "DIALOG_STARTUP_LIMIT"); passed++;
            for (int profile = 0; profile < 8; profile++)
            {
                var metadata = new MetadataBuilder();
                metadata.AddModule(0, metadata.GetOrAddString("Owned.DialogStartup"),
                    metadata.GetOrAddGuid(Guid.Empty), default, default);
                metadata.AddTypeDefinition(TypeAttributes.NotPublic, default, metadata.GetOrAddString("<Module>"),
                    default, MetadataTokens.FieldDefinitionHandle(1), MetadataTokens.MethodDefinitionHandle(1));
                var owner = metadata.AddTypeDefinition(TypeAttributes.Public, metadata.GetOrAddString("Owned"),
                    metadata.GetOrAddString("Dialog"), default, MetadataTokens.FieldDefinitionHandle(1),
                    MetadataTokens.MethodDefinitionHandle(1));
                metadata.AddTypeDefinition(TypeAttributes.Public, metadata.GetOrAddString("Owned"),
                    metadata.GetOrAddString("Other"), default, MetadataTokens.FieldDefinitionHandle(profile == 2 ? 1 : 2),
                    MetadataTokens.MethodDefinitionHandle(7));
                var dependency = metadata.AddAssemblyReference(metadata.GetOrAddString("Owned.External"),
                    new Version(1, 0, 0, 0), default, default, 0, default);
                var background = metadata.AddTypeReference(dependency,
                    metadata.GetOrAddString("System.ComponentModel"), metadata.GetOrAddString("BackgroundWorker"));
                var unrelated = metadata.AddTypeReference(dependency,
                    metadata.GetOrAddString("Owned"), metadata.GetOrAddString("Unrelated"));
                var signature = metadata.GetOrAddBlob(new byte[] { 0x20, 0, 1 });
                var construct = metadata.AddMemberReference(background, metadata.GetOrAddString(".ctor"), signature);
                var run = metadata.AddMemberReference(background, metadata.GetOrAddString("RunWorkerAsync"), signature);
                var ignored = metadata.AddMemberReference(unrelated, default, metadata.GetOrAddBlob(new byte[] { 6, 2 }));
                var opaqueType = metadata.AddTypeSpecification(metadata.GetOrAddBlob(new byte[] { 0xff }));
                var ignoredSpec = metadata.AddMemberReference(opaqueType, default, metadata.GetOrAddBlob(new byte[] { 6, 2 }));
                metadata.AddFieldDefinition(FieldAttributes.Private, metadata.GetOrAddString("OwnedContent"),
                    metadata.GetOrAddBlob(new byte[] { 6, 0x1c }));
                var stream = new BlobBuilder(); stream.WriteInt32(0);
                string[] names = { ".ctor", "get_View", "set_Content", "AlternateView", "Handler", "NoBody", "Other" };
                for (int method = 0; method < names.Length; method++)
                {
                    byte[] body = Bytes(w => {
                        if (method == 0 && profile != 1)
                        {
                            w.Write((byte)0x28); w.Write(0x06000004);
                            w.Write((byte)0x28); w.Write(0x06000003);
                            w.Write((byte)0xfe); w.Write((byte)0x06); w.Write(0x06000005);
                            if (profile == 6) w.Write((byte)0x00);
                            w.Write((byte)0x73); w.Write(0x06000001);
                            if (profile == 7) w.Write((byte)0x00);
                            w.Write((byte)0x28); w.Write(0x06000007);
                            w.Write((byte)0xfe); w.Write((byte)0x06); w.Write(0x06000007);
                        }
                        if (method == 1 || method == 2)
                        {
                            w.Write((byte)(method == 1 ? 0x7b : 0x7d)); w.Write(0x04000001);
                        }
                        if (method == (profile == 5 ? 3 : 4))
                        {
                            if (profile == 5)
                                for (int i = 0; i < 65; i++) { w.Write((byte)0x28); w.Write(0x06000003); }
                            else
                            {
                                w.Write((byte)0x28); w.Write(0x06000002); w.Write((byte)0x00);
                                w.Write((byte)0x28); w.Write(0x06000003);
                                w.Write((byte)(profile == 4 ? 0x72 : 0xd0)); w.Write(0x04000001);
                                w.Write((byte)0x20); w.Write(0x06000003); w.Write((byte)0x26);
                                w.Write((byte)0x28); w.Write(0x06000004);
                                w.Write((byte)0x73); w.Write(MetadataTokens.GetToken(construct));
                                w.Write((byte)0x6f); w.Write(MetadataTokens.GetToken(run));
                                w.Write((byte)0x28); w.Write(MetadataTokens.GetToken(ignored));
                                w.Write((byte)0x28); w.Write(MetadataTokens.GetToken(ignoredSpec));
                            }
                        }
                        w.Write((byte)0x2a);
                    });
                    stream.Align(4);
                    int offset = stream.Count;
                    if (body.Length < 64) stream.WriteByte((byte)((body.Length << 2) | 2));
                    else { stream.WriteUInt16(0x3003); stream.WriteUInt16(8); stream.WriteInt32(body.Length); stream.WriteInt32(0); }
                    stream.WriteBytes(body);
                    metadata.AddMethodDefinition(MethodAttributes.Public, MethodImplAttributes.IL,
                        metadata.GetOrAddString(names[method]), metadata.GetOrAddBlob(new byte[] { 0x20, 0, 1 }),
                        method == 5 || profile == 3 && method == 0 ? -1 : offset, MetadataTokens.ParameterHandle(1));
                }
                var image = new BlobBuilder();
                new ManagedPEBuilder(new PEHeaderBuilder(), new MetadataRootBuilder(metadata), stream,
                    flags: CorFlags.ILOnly).Serialize(image);
                using (var pe = new PEReader(ImmutableArray.Create(image.ToArray())))
                {
                    var reader = pe.GetMetadataReader();
                    Action inspect = () => DialogStartupScan(pe, reader, owner, 0x06000001, 0x06000002, 0x06000003, 0x04000001, 0x06000005, 0x06000004);
                    if (profile >= 2 && profile <= 5)
                    {
                        string[] codes = { "DIALOG_TARGET_OWNER", "DIALOG_CONSTRUCTOR_BODY",
                            "DIALOG_SELECTED_OPERAND", "DIALOG_INSPECTION_LIMIT" };
                        Reject(inspect, codes[profile - 2]); passed++; continue;
                    }
                    var result = DialogStartupScan(pe, reader, owner, 0x06000001, 0x06000002, 0x06000003, 0x04000001, 0x06000005, 0x06000004);
                    var sites = ((List<object>)result["sites"]).Cast<Dictionary<string, object>>().ToArray();
                    Need((int)result["method_count"] == 6 && (int)result["body_count"] == 5
                        && sites.Length == (profile == 1 ? 5 : 9), "DIALOG_SELFTEST"); passed++;
                    if (profile == 0)
                    {
                        Need((string)sites[1]["previous"] == "06000004"
                            && (string)sites[1]["previous_name"] == "AlternateView"
                            && (string)sites[2]["kind"] == "ldftn"
                            && (string)sites[3]["kind"] == "newobj", "DIALOG_SELFTEST"); passed++;
                        Need(sites.Where(x => (string)x["method"] == "06000005").All(x => x["previous"] == null)
                            && (string)sites[8]["kind"] == "ldtoken"
                            && sites.All(x => (string)x["target"] != "06000007"), "DIALOG_SELFTEST"); passed++;
                        Reject(() => DialogStartupScan(pe, reader, owner, 0x06000001, 0x06000007,
                            0x06000003, 0x04000001, 0x06000005, 0x06000004), "DIALOG_TARGET_OWNER"); passed++;
                        Reject(() => DialogStartupScan(pe, reader, owner, 0x06000001, 0x06000002,
                            0x06000002, 0x04000001, 0x06000005, 0x06000004), "DIALOG_TARGET_OWNER"); passed++;
                        Reject(() => DialogStartupScan(pe, reader, owner, 0x06000001, 0x06000002,
                            0x06000003, 0x04000001, 0x06000007, 0x06000004), "DIALOG_TARGET_OWNER"); passed++;
                        var capacity = new List<Dictionary<string, object>>();
                        for (int i = 0; i < 24; i++)
                            DialogStartupAdd(reader, 0x06000001, new Ins { Offset = i, Token = 0x06000002,
                                Op = OpCodes.Call }, capacity);
                        Need(capacity.Count == 24, "DIALOG_SELFTEST"); passed++;
                        DialogStartupAdd(reader, 0x06000001, new Ins { Offset = 0, Token = 0x06000002,
                            Op = OpCodes.Call }, capacity);
                        Need(capacity.Count == 24, "DIALOG_SELFTEST"); passed++;
                        Reject(() => DialogStartupAdd(reader, 0x06000001, new Ins { Offset = 24,
                            Token = 0x06000002, Op = OpCodes.Call }, capacity), "DIALOG_STARTUP_LIMIT"); passed++;
                    }
                    var startup = (Dictionary<string, object>[])result["startup"];
                    Need(startup.Length == (profile == 0 ? 9 : profile == 1 ? 5 : profile == 6 ? 7 : 8)
                        && startup.Count(x => (string)x["target_owner"] == "System.ComponentModel.BackgroundWorker") == 2
                        && startup.All(x => (string)x["target_name"] != String.Empty), "DIALOG_SELFTEST"); passed++;
                    Need(startup.Select(x => (string)x["method"] + ":" + x["offset"]).Distinct().Count() == startup.Length,
                        "DIALOG_SELFTEST"); passed++;
                    QueryOutputLimit(JsonSerializer.Serialize(result)); passed++;
                    Need(JsonSerializer.Serialize(result) == JsonSerializer.Serialize(DialogStartupScan(pe, reader,
                        owner, 0x06000001, 0x06000002, 0x06000003, 0x04000001, 0x06000005, 0x06000004)), "DIALOG_SELFTEST"); passed++;
                }
            }
            return "PASS owned_dialog_startup_cases=" + passed + " original_input=NOT_READ runtime_execution=NOT_RUN";
        }

        public static string Read(string path, string suppliedHash)
        {
            return ReadProfile(path, suppliedHash, 0);
        }

        public static string ReadQuery(string path, string suppliedHash)
        {
            return ReadProfile(path, suppliedHash, 1);
        }

        public static string ReadViewSelection(string path, string suppliedHash)
        {
            return ReadProfile(path, suppliedHash, 2);
        }

        public static string ReadDialogStartup(string path, string suppliedHash)
        {
            return ReadProfile(path, suppliedHash, 3);
        }

        static string ReadProfile(string path, string suppliedHash, int profile)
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
                if (profile == 1)
                    observations.Add("query", QueryObservations(pe, r));
                if (profile == 2)
                    observations = (Dictionary<string, object>)ViewSelectionObservations(pe, r);
                if (profile == 3)
                    observations = (Dictionary<string, object>)DialogStartupObservations(pe, r);
                string result = JsonSerializer.Serialize(Obj(
                    "schema_version", 1, "operation", profile == 3 ? "static_dca_dialog_startup"
                        : profile == 2 ? "static_dca_view_selection"
                        : profile == 1 ? "static_dca_group_query" : "static_dca_group_availability",
                    "runtime_execution", "NOT_RUN", "rights", "UNRESOLVED",
                    "inputs", new[] { Obj("filename", "MDT-DaliDcaPlus.dll",
                        "bytes", InputSize, "sha256", InputHash,
                        "identity", name + ", Version=" + a.Version +
                            ", Culture=neutral, PublicKeyToken=" + PublicKeyToken(r, a.PublicKey)) },
                    "observations", observations));
                if (profile != 0)
                    QueryOutputLimit(result);
                else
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

/*
 * The MIT License
 *
 * Copyright (c) 2015-2026 Richard Greenlees
 * Copyright (c) 2015-2026 JOML
 *
 * Permission is hereby granted, free of charge, to any person obtaining a copy
 * of this software and associated documentation files (the "Software"), to deal
 * in the Software without restriction, including without limitation the rights
 * to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
 * copies of the Software, and to permit persons to whom the Software is
 * furnished to do so, subject to the following conditions:
 *
 * The above copyright notice and this permission notice shall be included in
 * all copies or substantial portions of the Software.
 *
 * THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
 * IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
 * FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
 * AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
 * LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
 * OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN
 * THE SOFTWARE.
 */
// Parte do JOML 1.10.9 (https://github.com/JOML-CI/JOML), só as contas que os mods mais usam, para o
// JRUST traduzir junto com o mod. Saíram os buffers, os números de 64 bits e as opções que vêm desligadas.
package org.joml;

public class Vector3f implements Vector3fc {
    public float x;
    public float y;
    public float z;
    public Vector3f() {
    }
    public Vector3f(float d) {
        this.x = d;
        this.y = d;
        this.z = d;
    }
    public Vector3f(float x, float y, float z) {
        this.x = x;
        this.y = y;
        this.z = z;
    }
    public Vector3f(Vector3fc v) {
        this.x = v.x();
        this.y = v.y();
        this.z = v.z();
    }
    public float x() {
        return this.x;
    }
    public float y() {
        return this.y;
    }
    public float z() {
        return this.z;
    }
    public Vector3f set(Vector3fc v) {
        if (v == this)
            return this;
        this.x = v.x();
        this.y = v.y();
        this.z = v.z();
        return this;
    }
    public Vector3f set(float x, float y, float z) {
        this.x = x;
        this.y = y;
        this.z = z;
        return this;
    }
    public Vector3f setComponent(int component, float value) {
        switch (component) {
            case 0:
                x = value;
                break;
            case 1:
                y = value;
                break;
            case 2:
                z = value;
                break;
            default:
                throw new IllegalArgumentException();
        }
        return this;
    }
    public Vector3f sub(Vector3fc v) {
        return sub(v, this);
    }
    public Vector3f sub(Vector3fc v, Vector3f dest) {
        dest.x = x - v.x();
        dest.y = y - v.y();
        dest.z = z - v.z();
        return dest;
    }
    public Vector3f sub(float x, float y, float z) {
        return sub(x, y, z, this);
    }
    public Vector3f sub(float x, float y, float z, Vector3f dest) {
        dest.x = this.x - x;
        dest.y = this.y - y;
        dest.z = this.z - z;
        return dest;
    }
    public Vector3f add(Vector3fc v) {
        return add(v, this);
    }
    public Vector3f add(Vector3fc v, Vector3f dest) {
        dest.x = this.x + v.x();
        dest.y = this.y + v.y();
        dest.z = this.z + v.z();
        return dest;
    }
    public Vector3f add(float x, float y, float z) {
        return add(x, y, z, this);
    }
    public Vector3f add(float x, float y, float z, Vector3f dest) {
        dest.x = this.x + x;
        dest.y = this.y + y;
        dest.z = this.z + z;
        return dest;
    }
    public Vector3f fma(float a, Vector3fc b) {
        return fma(a, b, this);
    }
    public Vector3f fma(float a, Vector3fc b, Vector3f dest) {
        dest.x = JomlMath.fma(a, b.x(), x);
        dest.y = JomlMath.fma(a, b.y(), y);
        dest.z = JomlMath.fma(a, b.z(), z);
        return dest;
    }
    public Vector3f mul(Vector3fc v) {
        return mul(v, this);
    }
    public Vector3f mul(Vector3fc v, Vector3f dest) {
        dest.x = x * v.x();
        dest.y = y * v.y();
        dest.z = z * v.z();
        return dest;
    }
    public Vector3f div(Vector3fc v) {
        return div(v, this);
    }
    public Vector3f div(Vector3fc v, Vector3f dest) {
        dest.x = x / v.x();
        dest.y = y / v.y();
        dest.z = z / v.z();
        return dest;
    }
    public Vector3f mulProject(Matrix4fc mat) {
        int prop = mat.properties();
        if ((prop & Matrix4fc.PROPERTY_IDENTITY) != 0)
            return this;
        if ((prop & Matrix4fc.PROPERTY_TRANSLATION) != 0)
            return mulProjectTranslation(mat, this);
        if ((prop & Matrix4fc.PROPERTY_AFFINE) != 0)
            return mulProjectAffine(mat, this);
        return mulProjectGeneric(mat, this);
    }
    public Vector3f mulProject(Matrix4fc mat, Vector3f dest) {
        int prop = mat.properties();
        if ((prop & Matrix4fc.PROPERTY_IDENTITY) != 0)
            return dest.set(this);
        if ((prop & Matrix4fc.PROPERTY_TRANSLATION) != 0)
            return mulProjectTranslation(mat, dest);
        if ((prop & Matrix4fc.PROPERTY_AFFINE) != 0)
            return mulProjectAffine(mat, dest);
        return mulProjectGeneric(mat, dest);
    }
    public Vector3f mulProjectTranslation(Matrix4fc mat, Vector3f dest) {
        return mulPositionTranslation(mat, dest);
    }
    public Vector3f mulProjectAffine(Matrix4fc mat, Vector3f dest) {
        float x = this.x, y = this.y, z = this.z;
        dest.x = JomlMath.fma(mat.m00(), x, JomlMath.fma(mat.m10(), y, mat.m20() * z)) + mat.m30();
        dest.y = JomlMath.fma(mat.m01(), x, JomlMath.fma(mat.m11(), y, mat.m21() * z)) + mat.m31();
        dest.z = JomlMath.fma(mat.m02(), x, JomlMath.fma(mat.m12(), y, mat.m22() * z)) + mat.m32();
        return dest;
    }
    public Vector3f mulProjectGeneric(Matrix4fc mat, Vector3f dest) {
        float x = this.x, y = this.y, z = this.z;
        float invW = 1.0f / JomlMath.fma(mat.m03(), x, JomlMath.fma(mat.m13(), y, JomlMath.fma(mat.m23(), z, mat.m33())));
        dest.x = JomlMath.fma(mat.m00(), x, JomlMath.fma(mat.m10(), y, JomlMath.fma(mat.m20(), z, mat.m30()))) * invW;
        dest.y = JomlMath.fma(mat.m01(), x, JomlMath.fma(mat.m11(), y, JomlMath.fma(mat.m21(), z, mat.m31()))) * invW;
        dest.z = JomlMath.fma(mat.m02(), x, JomlMath.fma(mat.m12(), y, JomlMath.fma(mat.m22(), z, mat.m32()))) * invW;
        return dest;
    }
    public Vector3f mul(Matrix3fc mat) {
        return mul(mat, this);
    }
    public Vector3f mul(Matrix3fc mat, Vector3f dest) {
        float lx = x, ly = y, lz = z;
        dest.x = JomlMath.fma(mat.m00(), lx, JomlMath.fma(mat.m10(), ly, mat.m20() * lz));
        dest.y = JomlMath.fma(mat.m01(), lx, JomlMath.fma(mat.m11(), ly, mat.m21() * lz));
        dest.z = JomlMath.fma(mat.m02(), lx, JomlMath.fma(mat.m12(), ly, mat.m22() * lz));
        return dest;
    }
    public Vector3f mulTranspose(Matrix3fc mat) {
        return mulTranspose(mat, this);
    }
    public Vector3f mulTranspose(Matrix3fc mat, Vector3f dest) {
        float x = this.x, y = this.y, z = this.z;
        dest.x = JomlMath.fma(mat.m00(), x, JomlMath.fma(mat.m01(), y, mat.m02() * z));
        dest.y = JomlMath.fma(mat.m10(), x, JomlMath.fma(mat.m11(), y, mat.m12() * z));
        dest.z = JomlMath.fma(mat.m20(), x, JomlMath.fma(mat.m21(), y, mat.m22() * z));
        return dest;
    }
    public Vector3f mulPosition(Matrix4fc mat) {
        int prop = mat.properties();
        if ((prop & Matrix4fc.PROPERTY_IDENTITY) != 0)
            return this;
        if ((prop & Matrix4fc.PROPERTY_TRANSLATION) != 0)
            return mulPositionTranslation(mat, this);
        return mulPositionGeneric(mat, this);
    }
    public Vector3f mulPositionTranslation(Matrix4fc mat, Vector3f dest) {
        dest.x = this.x + mat.m30();
        dest.y = this.y + mat.m31();
        dest.z = this.z + mat.m32();
        return dest;
    }
    public Vector3f mulPositionGeneric(Matrix4fc mat, Vector3f dest) {
        float x = this.x, y = this.y, z = this.z;
        dest.x = JomlMath.fma(mat.m00(), x, JomlMath.fma(mat.m10(), y, JomlMath.fma(mat.m20(), z, mat.m30())));
        dest.y = JomlMath.fma(mat.m01(), x, JomlMath.fma(mat.m11(), y, JomlMath.fma(mat.m21(), z, mat.m31())));
        dest.z = JomlMath.fma(mat.m02(), x, JomlMath.fma(mat.m12(), y, JomlMath.fma(mat.m22(), z, mat.m32())));
        return dest;
    }
    public Vector3f mulDirection(Matrix4fc mat) {
        return mulDirection(mat, this);
    }
    public Vector3f mulDirection(Matrix4fc mat, Vector3f dest) {
        float x = this.x, y = this.y, z = this.z;
        dest.x = JomlMath.fma(mat.m00(), x, JomlMath.fma(mat.m10(), y, mat.m20() * z));
        dest.y = JomlMath.fma(mat.m01(), x, JomlMath.fma(mat.m11(), y, mat.m21() * z));
        dest.z = JomlMath.fma(mat.m02(), x, JomlMath.fma(mat.m12(), y, mat.m22() * z));
        return dest;
    }
    public Vector3f mul(float scalar) {
        return mul(scalar, this);
    }
    public Vector3f mul(float scalar, Vector3f dest) {
        dest.x = this.x * scalar;
        dest.y = this.y * scalar;
        dest.z = this.z * scalar;
        return dest;
    }
    public Vector3f mul(float x, float y, float z) {
        return mul(x, y, z, this);
    }
    public Vector3f mul(float x, float y, float z, Vector3f dest) {
        dest.x = this.x * x;
        dest.y = this.y * y;
        dest.z = this.z * z;
        return dest;
    }
    public Vector3f div(float scalar) {
        return div(scalar, this);
    }
    public Vector3f div(float scalar, Vector3f dest) {
        float inv = 1.0f / scalar;
        dest.x = this.x * inv;
        dest.y = this.y * inv;
        dest.z = this.z * inv;
        return dest;
    }
    public Vector3f rotate(Quaternionfc quat) {
        return quat.transform(this, this);
    }
    public Vector3f rotateX(float angle) {
        return rotateX(angle, this);
    }
    public Vector3f rotateX(float angle, Vector3f dest) {
        float sin = JomlMath.sin(angle), cos = JomlMath.cosFromSin(sin, angle);
        float y = this.y * cos - this.z * sin;
        float z = this.y * sin + this.z * cos;
        dest.x = this.x;
        dest.y = y;
        dest.z = z;
        return dest;
    }
    public Vector3f rotateY(float angle) {
        return rotateY(angle, this);
    }
    public Vector3f rotateY(float angle, Vector3f dest) {
        float sin = JomlMath.sin(angle), cos = JomlMath.cosFromSin(sin, angle);
        float x =  this.x * cos + this.z * sin;
        float z = -this.x * sin + this.z * cos;
        dest.x = x;
        dest.y = this.y;
        dest.z = z;
        return dest;
    }
    public Vector3f rotateZ(float angle) {
        return rotateZ(angle, this);
    }
    public Vector3f rotateZ(float angle, Vector3f dest) {
        float sin = JomlMath.sin(angle), cos = JomlMath.cosFromSin(sin, angle);
        float x = this.x * cos - this.y * sin;
        float y = this.x * sin + this.y * cos;
        dest.x = x;
        dest.y = y;
        dest.z = this.z;
        return dest;
    }
    public float lengthSquared() {
        return JomlMath.fma(x, x, JomlMath.fma(y, y, z * z));
    }
    public float length() {
        return JomlMath.sqrt(JomlMath.fma(x, x, JomlMath.fma(y, y, z * z)));
    }
    public Vector3f normalize() {
        return normalize(this);
    }
    public Vector3f normalize(Vector3f dest) {
        float scalar = JomlMath.invsqrt(JomlMath.fma(x, x, JomlMath.fma(y, y, z * z)));
        dest.x = this.x * scalar;
        dest.y = this.y * scalar;
        dest.z = this.z * scalar;
        return dest;
    }
    public Vector3f normalize(float length) {
        return normalize(length, this);
    }
    public Vector3f normalize(float length, Vector3f dest) {
        float scalar = JomlMath.invsqrt(JomlMath.fma(x, x, JomlMath.fma(y, y, z * z))) * length;
        dest.x = this.x * scalar;
        dest.y = this.y * scalar;
        dest.z = this.z * scalar;
        return dest;
    }
    public Vector3f cross(Vector3fc v) {
        return cross(v, this);
    }
    public Vector3f cross(Vector3fc v, Vector3f dest) {
        float rx = JomlMath.fma(y, v.z(), -z * v.y());
        float ry = JomlMath.fma(z, v.x(), -x * v.z());
        float rz = JomlMath.fma(x, v.y(), -y * v.x());
        dest.x = rx;
        dest.y = ry;
        dest.z = rz;
        return dest;
    }
    public float distance(Vector3fc v) {
        float dx = this.x - v.x();
        float dy = this.y - v.y();
        float dz = this.z - v.z();
        return JomlMath.sqrt(JomlMath.fma(dx, dx, JomlMath.fma(dy, dy, dz * dz)));
    }
    public float distanceSquared(Vector3fc v) {
        float dx = this.x - v.x();
        float dy = this.y - v.y();
        float dz = this.z - v.z();
        return JomlMath.fma(dx, dx, JomlMath.fma(dy, dy, dz * dz));
    }
    public float dot(Vector3fc v) {
        return JomlMath.fma(this.x, v.x(), JomlMath.fma(this.y, v.y(), this.z * v.z()));
    }
    public float angleCos(Vector3fc v) {
        float x = this.x, y = this.y, z = this.z;
        float length1Squared = JomlMath.fma(x, x, JomlMath.fma(y, y, z * z));
        float length2Squared = JomlMath.fma(v.x(), v.x(), JomlMath.fma(v.y(), v.y(), v.z() * v.z()));
        float dot = JomlMath.fma(x, v.x(), JomlMath.fma(y, v.y(), z * v.z()));
        return dot / (float)JomlMath.sqrt(length1Squared * length2Squared);
    }
    public float angle(Vector3fc v) {
        float cos = angleCos(v);
        cos = cos < 1 ? cos : 1;
        cos = cos > -1 ? cos : -1;
        return JomlMath.acos(cos);
    }
    public Vector3f min(Vector3fc v) {
        return min(v, this);
    }
    public Vector3f min(Vector3fc v, Vector3f dest) {
        float x = this.x, y = this.y, z = this.z;
        dest.x = x < v.x() ? x : v.x();
        dest.y = y < v.y() ? y : v.y();
        dest.z = z < v.z() ? z : v.z();
        return dest;
    }
    public Vector3f max(Vector3fc v) {
        return max(v, this);
    }
    public Vector3f max(Vector3fc v, Vector3f dest) {
        float x = this.x, y = this.y, z = this.z;
        dest.x = x > v.x() ? x : v.x();
        dest.y = y > v.y() ? y : v.y();
        dest.z = z > v.z() ? z : v.z();
        return dest;
    }
    public Vector3f zero() {
        this.x = 0;
        this.y = 0;
        this.z = 0;
        return this;
    }
    public Vector3f negate() {
        return negate(this);
    }
    public Vector3f negate(Vector3f dest) {
        dest.x = -x;
        dest.y = -y;
        dest.z = -z;
        return dest;
    }
    public Vector3f absolute() {
        return absolute(this);
    }
    public Vector3f absolute(Vector3f dest) {
        dest.x = JomlMath.abs(this.x);
        dest.y = JomlMath.abs(this.y);
        dest.z = JomlMath.abs(this.z);
        return dest;
    }
    public int hashCode() {
        final int prime = 31;
        int result = 1;
        result = prime * result + Float.floatToIntBits(x);
        result = prime * result + Float.floatToIntBits(y);
        result = prime * result + Float.floatToIntBits(z);
        return result;
    }
    public boolean equals(Object obj) {
        if (this == obj)
            return true;
        if (obj == null)
            return false;
        if (getClass() != obj.getClass())
            return false;
        Vector3f other = (Vector3f) obj;
        if (Float.floatToIntBits(x) != Float.floatToIntBits(other.x))
            return false;
        if (Float.floatToIntBits(y) != Float.floatToIntBits(other.y))
            return false;
        if (Float.floatToIntBits(z) != Float.floatToIntBits(other.z))
            return false;
        return true;
    }
    public Vector3f lerp(Vector3fc other, float t) {
        return lerp(other, t, this);
    }
    public Vector3f lerp(Vector3fc other, float t, Vector3f dest) {
        dest.x = JomlMath.fma(other.x() - x, t, x);
        dest.y = JomlMath.fma(other.y() - y, t, y);
        dest.z = JomlMath.fma(other.z() - z, t, z);
        return dest;
    }
    public float get(int component) {
        switch (component) {
        case 0:
            return x;
        case 1:
            return y;
        case 2:
            return z;
        default:
            throw new IllegalArgumentException();
        }
    }
    public boolean isFinite() {
        return JomlMath.isFinite(x) && JomlMath.isFinite(y) && JomlMath.isFinite(z);
    }
}

public class Vector4f implements Vector4fc {
    public float x;
    public float y;
    public float z;
    public float w;
    public Vector4f() {
        this.w = 1.0f;
    }
    public Vector4f(Vector4fc v) {
        this.x = v.x();
        this.y = v.y();
        this.z = v.z();
        this.w = v.w();
    }
    public Vector4f(float x, float y, float z, float w) {
        this.x = x;
        this.y = y;
        this.z = z;
        this.w = w;
    }
    public float x() {
        return this.x;
    }
    public float y() {
        return this.y;
    }
    public float z() {
        return this.z;
    }
    public float w() {
        return this.w;
    }
    public Vector4f set(Vector4fc v) {
        if (v == this)
            return this;
        this.x = v.x();
        this.y = v.y();
        this.z = v.z();
        this.w = v.w();
        return this;
    }
    public Vector4f set(float x, float y, float z, float w) {
        this.x = x;
        this.y = y;
        this.z = z;
        this.w = w;
        return this;
    }
    public Vector4f add(float x, float y, float z, float w) {
        return add(x, y, z, w, this);
    }
    public Vector4f add(float x, float y, float z, float w, Vector4f dest) {
        dest.x = this.x + x;
        dest.y = this.y + y;
        dest.z = this.z + z;
        dest.w = this.w + w;
        return dest;
    }
    public Vector4f mul(Matrix4fc mat) {
        return mul(mat, this);
    }
    public Vector4f mul(Matrix4fc mat, Vector4f dest) {
        int prop = mat.properties();
        if ((prop & Matrix4fc.PROPERTY_IDENTITY) != 0)
            return dest.set(this);
        if ((prop & Matrix4fc.PROPERTY_TRANSLATION) != 0)
            return mulTranslation(mat, dest);
        if ((prop & Matrix4fc.PROPERTY_AFFINE) != 0)
            return mulAffine(mat, dest);
        return mulGeneric(mat, dest);
    }
    public Vector4f mulAffine(Matrix4fc mat, Vector4f dest) {
        float x = this.x, y = this.y, z = this.z, w = this.w;
        dest.x = JomlMath.fma(mat.m00(), x, JomlMath.fma(mat.m10(), y, JomlMath.fma(mat.m20(), z, mat.m30() * w)));
        dest.y = JomlMath.fma(mat.m01(), x, JomlMath.fma(mat.m11(), y, JomlMath.fma(mat.m21(), z, mat.m31() * w)));
        dest.z = JomlMath.fma(mat.m02(), x, JomlMath.fma(mat.m12(), y, JomlMath.fma(mat.m22(), z, mat.m32() * w)));
        dest.w = w;
        return dest;
    }
    public Vector4f mulTranslation(Matrix4fc mat, Vector4f dest) {
        float x = this.x, y = this.y, z = this.z, w = this.w;
        dest.x = JomlMath.fma(mat.m30(), w, x);
        dest.y = JomlMath.fma(mat.m31(), w, y);
        dest.z = JomlMath.fma(mat.m32(), w, z);
        dest.w = w;
        return dest;
    }
    public Vector4f mulGeneric(Matrix4fc mat, Vector4f dest) {
        float x = this.x, y = this.y, z = this.z, w = this.w;
        dest.x = JomlMath.fma(mat.m00(), x, JomlMath.fma(mat.m10(), y, JomlMath.fma(mat.m20(), z, mat.m30() * w)));
        dest.y = JomlMath.fma(mat.m01(), x, JomlMath.fma(mat.m11(), y, JomlMath.fma(mat.m21(), z, mat.m31() * w)));
        dest.z = JomlMath.fma(mat.m02(), x, JomlMath.fma(mat.m12(), y, JomlMath.fma(mat.m22(), z, mat.m32() * w)));
        dest.w = JomlMath.fma(mat.m03(), x, JomlMath.fma(mat.m13(), y, JomlMath.fma(mat.m23(), z, mat.m33() * w)));
        return dest;
    }
    public Vector4f mul(float scalar) {
        return mul(scalar, this);
    }
    public Vector4f mul(float scalar, Vector4f dest) {
        dest.x = x * scalar;
        dest.y = y * scalar;
        dest.z = z * scalar;
        dest.w = w * scalar;
        return dest;
    }
    public int hashCode() {
        final int prime = 31;
        int result = 1;
        result = prime * result + Float.floatToIntBits(w);
        result = prime * result + Float.floatToIntBits(x);
        result = prime * result + Float.floatToIntBits(y);
        result = prime * result + Float.floatToIntBits(z);
        return result;
    }
    public boolean equals(Object obj) {
        if (this == obj)
            return true;
        if (obj == null)
            return false;
        if (getClass() != obj.getClass())
            return false;
        Vector4f other = (Vector4f) obj;
        if (Float.floatToIntBits(w) != Float.floatToIntBits(other.w))
            return false;
        if (Float.floatToIntBits(x) != Float.floatToIntBits(other.x))
            return false;
        if (Float.floatToIntBits(y) != Float.floatToIntBits(other.y))
            return false;
        if (Float.floatToIntBits(z) != Float.floatToIntBits(other.z))
            return false;
        return true;
    }
}

public class Quaternionf implements Quaternionfc {
    public float w;
    public float x;
    public float y;
    public float z;
    public Quaternionf() {
        this.w = 1.0f;
    }
    public Quaternionf(float x, float y, float z, float w) {
        this.x = x;
        this.y = y;
        this.z = z;
        this.w = w;
    }
    public Quaternionf(Quaternionfc source) {
        set(source);
    }
    public float x() {
        return this.x;
    }
    public float y() {
        return this.y;
    }
    public float z() {
        return this.z;
    }
    public float w() {
        return this.w;
    }
    public Quaternionf normalize() {
        return normalize(this);
    }
    public Quaternionf normalize(Quaternionf dest) {
        float invNorm = JomlMath.invsqrt(JomlMath.fma(x, x, JomlMath.fma(y, y, JomlMath.fma(z, z, w * w))));
        dest.x = x * invNorm;
        dest.y = y * invNorm;
        dest.z = z * invNorm;
        dest.w = w * invNorm;
        return dest;
    }
    public float dot(Quaternionfc otherQuat) {
        return this.x * otherQuat.x() + this.y * otherQuat.y() + this.z * otherQuat.z() + this.w * otherQuat.w();
    }
    public Quaternionf set(float x, float y, float z, float w) {
        this.x = x;
        this.y = y;
        this.z = z;
        this.w = w;
        return this;
    }
    public Quaternionf set(Quaternionfc q) {
        this.x = q.x();
        this.y = q.y();
        this.z = q.z();
        this.w = q.w();
        return this;
    }
    public Quaternionf setAngleAxis(float angle, float x, float y, float z) {
        float s = JomlMath.sin(angle * 0.5f);
        this.x = x * s;
        this.y = y * s;
        this.z = z * s;
        this.w = JomlMath.cosFromSin(s, angle * 0.5f);
        return this;
    }
    public Quaternionf rotationAxis(float angle, float axisX, float axisY, float axisZ) {
        float hangle = angle / 2.0f;
        float sinAngle = JomlMath.sin(hangle);
        float invVLength = JomlMath.invsqrt(axisX * axisX + axisY * axisY + axisZ * axisZ);
        return set(axisX * invVLength * sinAngle,
                   axisY * invVLength * sinAngle,
                   axisZ * invVLength * sinAngle,
                   JomlMath.cosFromSin(sinAngle, hangle));
    }
    public Quaternionf rotationAxis(float angle, Vector3fc axis) {
        return rotationAxis(angle, axis.x(), axis.y(), axis.z());
    }
    public Quaternionf rotationX(float angle) {
        float sin = JomlMath.sin(angle * 0.5f);
        float cos = JomlMath.cosFromSin(sin, angle * 0.5f);
        return set(sin, 0, 0, cos);
    }
    public Quaternionf rotationY(float angle) {
        float sin = JomlMath.sin(angle * 0.5f);
        float cos = JomlMath.cosFromSin(sin, angle * 0.5f);
        return set(0, sin, 0, cos);
    }
    public Quaternionf rotationZ(float angle) {
        float sin = JomlMath.sin(angle * 0.5f);
        float cos = JomlMath.cosFromSin(sin, angle * 0.5f);
        return set(0, 0, sin, cos);
    }
    private void setFromUnnormalized(float m00, float m01, float m02, float m10, float m11, float m12, float m20, float m21, float m22) {
        float nm00 = m00, nm01 = m01, nm02 = m02;
        float nm10 = m10, nm11 = m11, nm12 = m12;
        float nm20 = m20, nm21 = m21, nm22 = m22;
        float lenX = JomlMath.invsqrt(m00 * m00 + m01 * m01 + m02 * m02);
        float lenY = JomlMath.invsqrt(m10 * m10 + m11 * m11 + m12 * m12);
        float lenZ = JomlMath.invsqrt(m20 * m20 + m21 * m21 + m22 * m22);
        nm00 *= lenX; nm01 *= lenX; nm02 *= lenX;
        nm10 *= lenY; nm11 *= lenY; nm12 *= lenY;
        nm20 *= lenZ; nm21 *= lenZ; nm22 *= lenZ;
        setFromNormalized(nm00, nm01, nm02, nm10, nm11, nm12, nm20, nm21, nm22);
    }
    private void setFromNormalized(float m00, float m01, float m02, float m10, float m11, float m12, float m20, float m21, float m22) {
        float t;
        float tr = m00 + m11 + m22;
        if (tr >= 0.0f) {
            t = JomlMath.sqrt(tr + 1.0f);
            w = t * 0.5f;
            t = 0.5f / t;
            x = (m12 - m21) * t;
            y = (m20 - m02) * t;
            z = (m01 - m10) * t;
        } else {
            if (m00 >= m11 && m00 >= m22) {
                t = JomlMath.sqrt(m00 - (m11 + m22) + 1.0f);
                x = t * 0.5f;
                t = 0.5f / t;
                y = (m10 + m01) * t;
                z = (m02 + m20) * t;
                w = (m12 - m21) * t;
            } else if (m11 > m22) {
                t = JomlMath.sqrt(m11 - (m22 + m00) + 1.0f);
                y = t * 0.5f;
                t = 0.5f / t;
                z = (m21 + m12) * t;
                x = (m10 + m01) * t;
                w = (m20 - m02) * t;
            } else {
                t = JomlMath.sqrt(m22 - (m00 + m11) + 1.0f);
                z = t * 0.5f;
                t = 0.5f / t;
                x = (m02 + m20) * t;
                y = (m21 + m12) * t;
                w = (m01 - m10) * t;
            }
        }
    }
    public Quaternionf setFromUnnormalized(Matrix4fc mat) {
        setFromUnnormalized(mat.m00(), mat.m01(), mat.m02(), mat.m10(), mat.m11(), mat.m12(), mat.m20(), mat.m21(), mat.m22());
        return this;
    }
    public Quaternionf setFromNormalized(Matrix4fc mat) {
        setFromNormalized(mat.m00(), mat.m01(), mat.m02(), mat.m10(), mat.m11(), mat.m12(), mat.m20(), mat.m21(), mat.m22());
        return this;
    }
    public Quaternionf fromAxisAngleRad(float axisX, float axisY, float axisZ, float angle) {
        float hangle = angle / 2.0f;
        float sinAngle = JomlMath.sin(hangle);
        float invVLength = 1.0f / JomlMath.sqrt(axisX * axisX + axisY * axisY + axisZ * axisZ);
        float invVLengthTimesSinAngle = invVLength * sinAngle;
        x = axisX * invVLengthTimesSinAngle;
        y = axisY * invVLengthTimesSinAngle;
        z = axisZ * invVLengthTimesSinAngle;
        w = JomlMath.cosFromSin(sinAngle, hangle);
        return this;
    }
    public Quaternionf mul(Quaternionfc q) {
        return mul(q, this);
    }
    public Quaternionf mul(Quaternionfc q, Quaternionf dest) {
        return dest.set(JomlMath.fma(w, q.x(), JomlMath.fma(x, q.w(), JomlMath.fma(y, q.z(), -z * q.y()))),
                        JomlMath.fma(w, q.y(), JomlMath.fma(-x, q.z(), JomlMath.fma(y, q.w(), z * q.x()))),
                        JomlMath.fma(w, q.z(), JomlMath.fma(x, q.y(), JomlMath.fma(-y, q.x(), z * q.w()))),
                        JomlMath.fma(w, q.w(), JomlMath.fma(-x, q.x(), JomlMath.fma(-y, q.y(), -z * q.z()))));
    }
    public Quaternionf mul(float f) {
        return mul(f, this);
    }
    public Quaternionf mul(float f, Quaternionf dest) {
        dest.x = x * f;
        dest.y = y * f;
        dest.z = z * f;
        dest.w = w * f;
        return dest;
    }
    public Quaternionf premul(Quaternionfc q) {
        return premul(q, this);
    }
    public Quaternionf premul(Quaternionfc q, Quaternionf dest) {
        return dest.set(JomlMath.fma(q.w(), x, JomlMath.fma(q.x(), w, JomlMath.fma(q.y(), z, -q.z() * y))),
                        JomlMath.fma(q.w(), y, JomlMath.fma(-q.x(), z, JomlMath.fma(q.y(), w, q.z() * x))),
                        JomlMath.fma(q.w(), z, JomlMath.fma(q.x(), y, JomlMath.fma(-q.y(), x, q.z() * w))),
                        JomlMath.fma(q.w(), w, JomlMath.fma(-q.x(), x, JomlMath.fma(-q.y(), y, -q.z() * z))));
    }
    public Vector3f transform(Vector3f vec){
        return transform(vec.x, vec.y, vec.z, vec);
    }
    public Vector3f transform(Vector3fc vec, Vector3f dest) {
        return transform(vec.x(), vec.y(), vec.z(), dest);
    }
    public Vector3f transform(float x, float y, float z, Vector3f dest) {
        float xx = this.x * this.x, yy = this.y * this.y, zz = this.z * this.z, ww = this.w * this.w;
        float xy = this.x * this.y, xz = this.x * this.z, yz = this.y * this.z, xw = this.x * this.w;
        float zw = this.z * this.w, yw = this.y * this.w, k = 1 / (xx + yy + zz + ww);
        return dest.set(JomlMath.fma((xx - yy - zz + ww) * k, x, JomlMath.fma(2 * (xy - zw) * k, y, (2 * (xz + yw) * k) * z)),
                        JomlMath.fma(2 * (xy + zw) * k, x, JomlMath.fma((yy - xx - zz + ww) * k, y, (2 * (yz - xw) * k) * z)),
                        JomlMath.fma(2 * (xz - yw) * k, x, JomlMath.fma(2 * (yz + xw) * k, y, ((zz - xx - yy + ww) * k) * z)));
    }
    public Quaternionf invert(Quaternionf dest) {
        float invNorm = 1.0f / JomlMath.fma(x, x, JomlMath.fma(y, y, JomlMath.fma(z, z, w * w)));
        dest.x = -x * invNorm;
        dest.y = -y * invNorm;
        dest.z = -z * invNorm;
        dest.w = w * invNorm;
        return dest;
    }
    public Quaternionf invert() {
        return invert(this);
    }
    public Quaternionf conjugate() {
        return conjugate(this);
    }
    public Quaternionf conjugate(Quaternionf dest) {
        dest.x = -x;
        dest.y = -y;
        dest.z = -z;
        dest.w = w;
        return dest;
    }
    public Quaternionf identity() {
        x = 0;
        y = 0;
        z = 0;
        w = 1;
        return this;
    }
    public Vector3f getEulerAnglesXYZ(Vector3f eulerAngles) {
        eulerAngles.x = JomlMath.atan2(x * w - y * z, 0.5f - x * x - y * y);
        eulerAngles.y = JomlMath.safeAsin(2.0f * (x * z + y * w));
        eulerAngles.z = JomlMath.atan2(z * w - x * y, 0.5f - y * y - z * z);
        return eulerAngles;
    }
    public Vector3f getEulerAnglesZYX(Vector3f eulerAngles) {
        eulerAngles.x = JomlMath.atan2(y * z + w * x, 0.5f - x * x - y * y);
        eulerAngles.y = JomlMath.safeAsin(-2.0f * (x * z - w * y));
        eulerAngles.z = JomlMath.atan2(x * y + w * z, 0.5f - y * y - z * z);
        return eulerAngles;
    }
    public float lengthSquared() {
        return JomlMath.fma(x, x, JomlMath.fma(y, y, JomlMath.fma(z, z, w * w)));
    }
    public Quaternionf rotationXYZ(float angleX, float angleY, float angleZ) {
        float sx = JomlMath.sin(angleX * 0.5f);
        float cx = JomlMath.cosFromSin(sx, angleX * 0.5f);
        float sy = JomlMath.sin(angleY * 0.5f);
        float cy = JomlMath.cosFromSin(sy, angleY * 0.5f);
        float sz = JomlMath.sin(angleZ * 0.5f);
        float cz = JomlMath.cosFromSin(sz, angleZ * 0.5f);
        float cycz = cy * cz;
        float sysz = sy * sz;
        float sycz = sy * cz;
        float cysz = cy * sz;
        w = cx*cycz - sx*sysz;
        x = sx*cycz + cx*sysz;
        y = cx*sycz - sx*cysz;
        z = cx*cysz + sx*sycz;
        return this;
    }
    public Quaternionf rotationZYX(float angleZ, float angleY, float angleX) {
        float sx = JomlMath.sin(angleX * 0.5f);
        float cx = JomlMath.cosFromSin(sx, angleX * 0.5f);
        float sy = JomlMath.sin(angleY * 0.5f);
        float cy = JomlMath.cosFromSin(sy, angleY * 0.5f);
        float sz = JomlMath.sin(angleZ * 0.5f);
        float cz = JomlMath.cosFromSin(sz, angleZ * 0.5f);
        float cycz = cy * cz;
        float sysz = sy * sz;
        float sycz = sy * cz;
        float cysz = cy * sz;
        w = cx*cycz + sx*sysz;
        x = sx*cycz - cx*sysz;
        y = cx*sycz + sx*cysz;
        z = cx*cysz - sx*sycz;
        return this;
    }
    public Quaternionf slerp(Quaternionfc target, float alpha) {
        return slerp(target, alpha, this);
    }
    public Quaternionf slerp(Quaternionfc target, float alpha, Quaternionf dest) {
        float cosom = JomlMath.fma(x, target.x(), JomlMath.fma(y, target.y(), JomlMath.fma(z, target.z(), w * target.w())));
        float absCosom = JomlMath.abs(cosom);
        float scale0, scale1;
        if (1.0f - absCosom > 1E-6f) {
            float sinSqr = 1.0f - absCosom * absCosom;
            float sinom = JomlMath.invsqrt(sinSqr);
            float omega = JomlMath.atan2(sinSqr * sinom, absCosom);
            scale0 = JomlMath.sin((1.0f - alpha) * omega) * sinom;
            scale1 = JomlMath.sin(alpha * omega) * sinom;
        } else {
            scale0 = 1.0f - alpha;
            scale1 = alpha;
        }
        scale1 = cosom >= 0.0f ? scale1 : -scale1;
        dest.x = JomlMath.fma(scale0, x, scale1 * target.x());
        dest.y = JomlMath.fma(scale0, y, scale1 * target.y());
        dest.z = JomlMath.fma(scale0, z, scale1 * target.z());
        dest.w = JomlMath.fma(scale0, w, scale1 * target.w());
        return dest;
    }
    public Quaternionf rotationTo(float fromDirX, float fromDirY, float fromDirZ, float toDirX, float toDirY, float toDirZ) {
        float fn = JomlMath.invsqrt(JomlMath.fma(fromDirX, fromDirX, JomlMath.fma(fromDirY, fromDirY, fromDirZ * fromDirZ)));
        float tn = JomlMath.invsqrt(JomlMath.fma(toDirX, toDirX, JomlMath.fma(toDirY, toDirY, toDirZ * toDirZ)));
        float fx = fromDirX * fn, fy = fromDirY * fn, fz = fromDirZ * fn;
        float tx = toDirX * tn, ty = toDirY * tn, tz = toDirZ * tn;
        float dot = fx * tx + fy * ty + fz * tz;
        float x, y, z, w;
        if (dot < -1.0f + 1E-6f) {
            x = fy;
            y = -fx;
            z = 0.0f;
            w = 0.0f;
            if (x * x + y * y == 0.0f) {
                x = 0.0f;
                y = fz;
                z = -fy;
                w = 0.0f;
            }
            float invLen = JomlMath.invsqrt(x * x + y * y + z * z);
            this.x = x * invLen;
            this.y = y * invLen;
            this.z = z * invLen;
            this.w = 0;
        } else {
            float sd2 = JomlMath.sqrt((1.0f + dot) * 2.0f);
            float isd2 = 1.0f / sd2;
            float cx = fy * tz - fz * ty;
            float cy = fz * tx - fx * tz;
            float cz = fx * ty - fy * tx;
            x = cx * isd2;
            y = cy * isd2;
            z = cz * isd2;
            w = sd2 * 0.5f;
            float n2 = JomlMath.invsqrt(JomlMath.fma(x, x, JomlMath.fma(y, y, JomlMath.fma(z, z, w * w))));
            this.x = x * n2;
            this.y = y * n2;
            this.z = z * n2;
            this.w = w * n2;
        }
        return this;
    }
    public Quaternionf rotationTo(Vector3fc fromDir, Vector3fc toDir) {
        return rotationTo(fromDir.x(), fromDir.y(), fromDir.z(), toDir.x(), toDir.y(), toDir.z());
    }
    public Quaternionf rotateX(float angle) {
        return rotateX(angle, this);
    }
    public Quaternionf rotateX(float angle, Quaternionf dest) {
        float sin = JomlMath.sin(angle * 0.5f);
        float cos = JomlMath.cosFromSin(sin, angle * 0.5f);
        return dest.set(w * sin + x * cos,
                        y * cos + z * sin,
                        z * cos - y * sin,
                        w * cos - x * sin);
    }
    public Quaternionf rotateY(float angle) {
        return rotateY(angle, this);
    }
    public Quaternionf rotateY(float angle, Quaternionf dest) {
        float sin = JomlMath.sin(angle * 0.5f);
        float cos = JomlMath.cosFromSin(sin, angle * 0.5f);
        return dest.set(x * cos - z * sin,
                        w * sin + y * cos,
                        x * sin + z * cos,
                        w * cos - y * sin);
    }
    public Quaternionf rotateZ(float angle) {
        return rotateZ(angle, this);
    }
    public Quaternionf rotateZ(float angle, Quaternionf dest) {
        float sin = JomlMath.sin(angle * 0.5f);
        float cos = JomlMath.cosFromSin(sin, angle * 0.5f);
        return dest.set(x * cos + y * sin,
                        y * cos - x * sin,
                        w * sin + z * cos,
                        w * cos - z * sin);
    }
    public Quaternionf rotateAxis(float angle, float axisX, float axisY, float axisZ, Quaternionf dest) {
        float hangle = angle / 2.0f;
        float sinAngle = JomlMath.sin(hangle);
        float invVLength = JomlMath.invsqrt(JomlMath.fma(axisX, axisX, JomlMath.fma(axisY, axisY, axisZ * axisZ)));
        float rx = axisX * invVLength * sinAngle;
        float ry = axisY * invVLength * sinAngle;
        float rz = axisZ * invVLength * sinAngle;
        float rw = JomlMath.cosFromSin(sinAngle, hangle);
        return dest.set(JomlMath.fma(this.w, rx, JomlMath.fma(this.x, rw, JomlMath.fma(this.y, rz, -this.z * ry))),
                        JomlMath.fma(this.w, ry, JomlMath.fma(-this.x, rz, JomlMath.fma(this.y, rw, this.z * rx))),
                        JomlMath.fma(this.w, rz, JomlMath.fma(this.x, ry, JomlMath.fma(-this.y, rx, this.z * rw))),
                        JomlMath.fma(this.w, rw, JomlMath.fma(-this.x, rx, JomlMath.fma(-this.y, ry, -this.z * rz))));
    }
    public Quaternionf rotateAxis(float angle, float axisX, float axisY, float axisZ) {
        return rotateAxis(angle, axisX, axisY, axisZ, this);
    }
    public int hashCode() {
        final int prime = 31;
        int result = 1;
        result = prime * result + Float.floatToIntBits(w);
        result = prime * result + Float.floatToIntBits(x);
        result = prime * result + Float.floatToIntBits(y);
        result = prime * result + Float.floatToIntBits(z);
        return result;
    }
    public boolean equals(Object obj) {
        if (this == obj)
            return true;
        if (obj == null)
            return false;
        if (getClass() != obj.getClass())
            return false;
        Quaternionf other = (Quaternionf) obj;
        if (Float.floatToIntBits(w) != Float.floatToIntBits(other.w))
            return false;
        if (Float.floatToIntBits(x) != Float.floatToIntBits(other.x))
            return false;
        if (Float.floatToIntBits(y) != Float.floatToIntBits(other.y))
            return false;
        if (Float.floatToIntBits(z) != Float.floatToIntBits(other.z))
            return false;
        return true;
    }
}

public class Matrix3f implements Matrix3fc {
    private void identidade() {
        this.m00 = 1.0f; this.m01 = 0.0f; this.m02 = 0.0f;
        this.m10 = 0.0f; this.m11 = 1.0f; this.m12 = 0.0f;
        this.m20 = 0.0f; this.m21 = 0.0f; this.m22 = 1.0f;
    }
    public float m00, m01, m02;
    public float m10, m11, m12;
    public float m20, m21, m22;
    public Matrix3f() {
        m00 = 1.0f;
        m11 = 1.0f;
        m22 = 1.0f;
    }
    public Matrix3f(Matrix3fc mat) {
        set(mat);
    }
    public Matrix3f(Matrix4fc mat) {
        set(mat);
    }
    public float m00() {
        return m00;
    }
    public float m01() {
        return m01;
    }
    public float m02() {
        return m02;
    }
    public float m10() {
        return m10;
    }
    public float m11() {
        return m11;
    }
    public float m12() {
        return m12;
    }
    public float m20() {
        return m20;
    }
    public float m21() {
        return m21;
    }
    public float m22() {
        return m22;
    }
    Matrix3f _m00(float m00) {
        this.m00 = m00;
        return this;
    }
    Matrix3f _m01(float m01) {
        this.m01 = m01;
        return this;
    }
    Matrix3f _m02(float m02) {
        this.m02 = m02;
        return this;
    }
    Matrix3f _m10(float m10) {
        this.m10 = m10;
        return this;
    }
    Matrix3f _m11(float m11) {
        this.m11 = m11;
        return this;
    }
    Matrix3f _m12(float m12) {
        this.m12 = m12;
        return this;
    }
    Matrix3f _m20(float m20) {
        this.m20 = m20;
        return this;
    }
    Matrix3f _m21(float m21) {
        this.m21 = m21;
        return this;
    }
    Matrix3f _m22(float m22) {
        this.m22 = m22;
        return this;
    }
    public Matrix3f set(Matrix3fc m) {
        if (m == this)
            return this;
        return
        _m00(m.m00()).
        _m01(m.m01()).
        _m02(m.m02()).
        _m10(m.m10()).
        _m11(m.m11()).
        _m12(m.m12()).
        _m20(m.m20()).
        _m21(m.m21()).
        _m22(m.m22());
    }
    public Matrix3f set(Matrix4fc mat) {
        m00 = mat.m00();
        m01 = mat.m01();
        m02 = mat.m02();
        m10 = mat.m10();
        m11 = mat.m11();
        m12 = mat.m12();
        m20 = mat.m20();
        m21 = mat.m21();
        m22 = mat.m22();
        return this;
    }
    public Matrix3f set(Quaternionfc q) {
        return rotation(q);
    }
    public Matrix3f mul(Matrix3fc right) {
        return mul(right, this);
    }
    public Matrix3f mul(Matrix3fc right, Matrix3f dest) {
        float nm00 = JomlMath.fma(m00, right.m00(), JomlMath.fma(m10, right.m01(), m20 * right.m02()));
        float nm01 = JomlMath.fma(m01, right.m00(), JomlMath.fma(m11, right.m01(), m21 * right.m02()));
        float nm02 = JomlMath.fma(m02, right.m00(), JomlMath.fma(m12, right.m01(), m22 * right.m02()));
        float nm10 = JomlMath.fma(m00, right.m10(), JomlMath.fma(m10, right.m11(), m20 * right.m12()));
        float nm11 = JomlMath.fma(m01, right.m10(), JomlMath.fma(m11, right.m11(), m21 * right.m12()));
        float nm12 = JomlMath.fma(m02, right.m10(), JomlMath.fma(m12, right.m11(), m22 * right.m12()));
        float nm20 = JomlMath.fma(m00, right.m20(), JomlMath.fma(m10, right.m21(), m20 * right.m22()));
        float nm21 = JomlMath.fma(m01, right.m20(), JomlMath.fma(m11, right.m21(), m21 * right.m22()));
        float nm22 = JomlMath.fma(m02, right.m20(), JomlMath.fma(m12, right.m21(), m22 * right.m22()));
        dest.m00 = nm00;
        dest.m01 = nm01;
        dest.m02 = nm02;
        dest.m10 = nm10;
        dest.m11 = nm11;
        dest.m12 = nm12;
        dest.m20 = nm20;
        dest.m21 = nm21;
        dest.m22 = nm22;
        return dest;
    }
    public Matrix3f set(float m00, float m01, float m02,
                        float m10, float m11, float m12,
                        float m20, float m21, float m22) {
        this.m00 = m00;
        this.m01 = m01;
        this.m02 = m02;
        this.m10 = m10;
        this.m11 = m11;
        this.m12 = m12;
        this.m20 = m20;
        this.m21 = m21;
        this.m22 = m22;
        return this;
    }
    public float determinant() {
        return (m00 * m11 - m01 * m10) * m22
             + (m02 * m10 - m00 * m12) * m21
             + (m01 * m12 - m02 * m11) * m20;
    }
    public Matrix3f invert() {
        return invert(this);
    }
    public Matrix3f invert(Matrix3f dest) {
        float a = JomlMath.fma(m00, m11, -m01 * m10);
        float b = JomlMath.fma(m02, m10, -m00 * m12);
        float c = JomlMath.fma(m01, m12, -m02 * m11);
        float d = JomlMath.fma(a, m22, JomlMath.fma(b, m21, c * m20));
        float s = 1.0f / d;
        float nm00 = JomlMath.fma(m11, m22, -m21 * m12) * s;
        float nm01 = JomlMath.fma(m21, m02, -m01 * m22) * s;
        float nm02 = c * s;
        float nm10 = JomlMath.fma(m20, m12, -m10 * m22) * s;
        float nm11 = JomlMath.fma(m00, m22, -m20 * m02) * s;
        float nm12 = b * s;
        float nm20 = JomlMath.fma(m10, m21, -m20 * m11) * s;
        float nm21 = JomlMath.fma(m20, m01, -m00 * m21) * s;
        float nm22 = a * s;
        dest.m00 = nm00;
        dest.m01 = nm01;
        dest.m02 = nm02;
        dest.m10 = nm10;
        dest.m11 = nm11;
        dest.m12 = nm12;
        dest.m20 = nm20;
        dest.m21 = nm21;
        dest.m22 = nm22;
        return dest;
    }
    public Matrix3f transpose() {
        return transpose(this);
    }
    public Matrix3f transpose(Matrix3f dest) {
        return dest.set(m00, m10, m20,
                        m01, m11, m21,
                        m02, m12, m22);
    }
    public Matrix3f identity() {
        this.identidade();
        return this;
    }
    public Matrix3f scale(float x, float y, float z, Matrix3f dest) {
        dest.m00 = m00 * x;
        dest.m01 = m01 * x;
        dest.m02 = m02 * x;
        dest.m10 = m10 * y;
        dest.m11 = m11 * y;
        dest.m12 = m12 * y;
        dest.m20 = m20 * z;
        dest.m21 = m21 * z;
        dest.m22 = m22 * z;
        return dest;
    }
    public Matrix3f scale(float x, float y, float z) {
        return scale(x, y, z, this);
    }
    public Matrix3f scale(float xyz) {
        return scale(xyz, xyz, xyz);
    }
    public Matrix3f rotationX(float ang) {
        float sin, cos;
        sin = JomlMath.sin(ang);
        cos = JomlMath.cosFromSin(sin, ang);
        m00 = 1.0f;
        m01 = 0.0f;
        m02 = 0.0f;
        m10 = 0.0f;
        m11 = cos;
        m12 = sin;
        m20 = 0.0f;
        m21 = -sin;
        m22 = cos;
        return this;
    }
    public Matrix3f rotation(Quaternionfc quat) {
        float w2 = quat.w() * quat.w();
        float x2 = quat.x() * quat.x();
        float y2 = quat.y() * quat.y();
        float z2 = quat.z() * quat.z();
        float zw = quat.z() * quat.w(), dzw = zw + zw;
        float xy = quat.x() * quat.y(), dxy = xy + xy;
        float xz = quat.x() * quat.z(), dxz = xz + xz;
        float yw = quat.y() * quat.w(), dyw = yw + yw;
        float yz = quat.y() * quat.z(), dyz = yz + yz;
        float xw = quat.x() * quat.w(), dxw = xw + xw;
        m00 = w2 + x2 - z2 - y2;
        m01 = dxy + dzw;
        m02 = dxz - dyw;
        m10 = -dzw + dxy;
        m11 = y2 - z2 + w2 - x2;
        m12 = dyz + dxw;
        m20 = dyw + dxz;
        m21 = dyz - dxw;
        m22 = z2 - y2 - x2 + w2;
        return this;
    }
    public Vector3f transform(Vector3f v) {
        return v.mul(this);
    }
    public Vector3f transformTranspose(Vector3f v) {
        return v.mulTranspose(this);
    }
    public Matrix3f rotateX(float ang, Matrix3f dest) {
        float sin, cos;
        sin = JomlMath.sin(ang);
        cos = JomlMath.cosFromSin(sin, ang);
        float rm11 = cos;
        float rm21 = -sin;
        float rm12 = sin;
        float rm22 = cos;
        float nm10 = m10 * rm11 + m20 * rm12;
        float nm11 = m11 * rm11 + m21 * rm12;
        float nm12 = m12 * rm11 + m22 * rm12;
        dest.m20 = m10 * rm21 + m20 * rm22;
        dest.m21 = m11 * rm21 + m21 * rm22;
        dest.m22 = m12 * rm21 + m22 * rm22;
        dest.m10 = nm10;
        dest.m11 = nm11;
        dest.m12 = nm12;
        dest.m00 = m00;
        dest.m01 = m01;
        dest.m02 = m02;
        return dest;
    }
    public Matrix3f rotateX(float ang) {
        return rotateX(ang, this);
    }
    public Matrix3f rotateY(float ang, Matrix3f dest) {
        float sin, cos;
        sin = JomlMath.sin(ang);
        cos = JomlMath.cosFromSin(sin, ang);
        float rm00 = cos;
        float rm20 = sin;
        float rm02 = -sin;
        float rm22 = cos;
        float nm00 = m00 * rm00 + m20 * rm02;
        float nm01 = m01 * rm00 + m21 * rm02;
        float nm02 = m02 * rm00 + m22 * rm02;
        dest.m20 = m00 * rm20 + m20 * rm22;
        dest.m21 = m01 * rm20 + m21 * rm22;
        dest.m22 = m02 * rm20 + m22 * rm22;
        dest.m00 = nm00;
        dest.m01 = nm01;
        dest.m02 = nm02;
        dest.m10 = m10;
        dest.m11 = m11;
        dest.m12 = m12;
        return dest;
    }
    public Matrix3f rotateY(float ang) {
        return rotateY(ang, this);
    }
    public Matrix3f rotateZ(float ang, Matrix3f dest) {
        float sin, cos;
        sin = JomlMath.sin(ang);
        cos = JomlMath.cosFromSin(sin, ang);
        float rm00 = cos;
        float rm10 = -sin;
        float rm01 = sin;
        float rm11 = cos;
        float nm00 = m00 * rm00 + m10 * rm01;
        float nm01 = m01 * rm00 + m11 * rm01;
        float nm02 = m02 * rm00 + m12 * rm01;
        dest.m10 = m00 * rm10 + m10 * rm11;
        dest.m11 = m01 * rm10 + m11 * rm11;
        dest.m12 = m02 * rm10 + m12 * rm11;
        dest.m00 = nm00;
        dest.m01 = nm01;
        dest.m02 = nm02;
        dest.m20 = m20;
        dest.m21 = m21;
        dest.m22 = m22;
        return dest;
    }
    public Matrix3f rotateZ(float ang) {
        return rotateZ(ang, this);
    }
    public Matrix3f normal() {
        return normal(this);
    }
    public Matrix3f normal(Matrix3f dest) {
        float m00m11 = m00 * m11;
        float m01m10 = m01 * m10;
        float m02m10 = m02 * m10;
        float m00m12 = m00 * m12;
        float m01m12 = m01 * m12;
        float m02m11 = m02 * m11;
        float det = (m00m11 - m01m10) * m22 + (m02m10 - m00m12) * m21 + (m01m12 - m02m11) * m20;
        float s = 1.0f / det;
        float nm00 = (m11 * m22 - m21 * m12) * s;
        float nm01 = (m20 * m12 - m10 * m22) * s;
        float nm02 = (m10 * m21 - m20 * m11) * s;
        float nm10 = (m21 * m02 - m01 * m22) * s;
        float nm11 = (m00 * m22 - m20 * m02) * s;
        float nm12 = (m20 * m01 - m00 * m21) * s;
        float nm20 = (m01m12 - m02m11) * s;
        float nm21 = (m02m10 - m00m12) * s;
        float nm22 = (m00m11 - m01m10) * s;
        dest.m00 = nm00;
        dest.m01 = nm01;
        dest.m02 = nm02;
        dest.m10 = nm10;
        dest.m11 = nm11;
        dest.m12 = nm12;
        dest.m20 = nm20;
        dest.m21 = nm21;
        dest.m22 = nm22;
        return dest;
    }
    public int hashCode() {
        final int prime = 31;
        int result = 1;
        result = prime * result + Float.floatToIntBits(m00);
        result = prime * result + Float.floatToIntBits(m01);
        result = prime * result + Float.floatToIntBits(m02);
        result = prime * result + Float.floatToIntBits(m10);
        result = prime * result + Float.floatToIntBits(m11);
        result = prime * result + Float.floatToIntBits(m12);
        result = prime * result + Float.floatToIntBits(m20);
        result = prime * result + Float.floatToIntBits(m21);
        result = prime * result + Float.floatToIntBits(m22);
        return result;
    }
    public boolean equals(Object obj) {
        if (this == obj)
            return true;
        if (obj == null)
            return false;
        if (!(obj instanceof Matrix3f))
            return false;
        Matrix3f other = (Matrix3f) obj;
        if (Float.floatToIntBits(m00) != Float.floatToIntBits(other.m00))
            return false;
        if (Float.floatToIntBits(m01) != Float.floatToIntBits(other.m01))
            return false;
        if (Float.floatToIntBits(m02) != Float.floatToIntBits(other.m02))
            return false;
        if (Float.floatToIntBits(m10) != Float.floatToIntBits(other.m10))
            return false;
        if (Float.floatToIntBits(m11) != Float.floatToIntBits(other.m11))
            return false;
        if (Float.floatToIntBits(m12) != Float.floatToIntBits(other.m12))
            return false;
        if (Float.floatToIntBits(m20) != Float.floatToIntBits(other.m20))
            return false;
        if (Float.floatToIntBits(m21) != Float.floatToIntBits(other.m21))
            return false;
        if (Float.floatToIntBits(m22) != Float.floatToIntBits(other.m22))
            return false;
        return true;
    }
}

public class Matrix4f implements Matrix4fc {
    private void identidade() {
        this.m00 = 1.0f;
        this.m01 = 0.0f;
        this.m02 = 0.0f;
        this.m03 = 0.0f;
        this.m10 = 0.0f;
        this.m11 = 1.0f;
        this.m12 = 0.0f;
        this.m13 = 0.0f;
        this.m20 = 0.0f;
        this.m21 = 0.0f;
        this.m22 = 1.0f;
        this.m23 = 0.0f;
        this.m30 = 0.0f;
        this.m31 = 0.0f;
        this.m32 = 0.0f;
        this.m33 = 1.0f;
    }
    private void zeros() {
        this.m00 = 0.0f;
        this.m01 = 0.0f;
        this.m02 = 0.0f;
        this.m03 = 0.0f;
        this.m10 = 0.0f;
        this.m11 = 0.0f;
        this.m12 = 0.0f;
        this.m13 = 0.0f;
        this.m20 = 0.0f;
        this.m21 = 0.0f;
        this.m22 = 0.0f;
        this.m23 = 0.0f;
        this.m30 = 0.0f;
        this.m31 = 0.0f;
        this.m32 = 0.0f;
        this.m33 = 0.0f;
    }
    private void copia(float[] arr) {
        arr[0] = this.m00;
        arr[1] = this.m01;
        arr[2] = this.m02;
        arr[3] = this.m03;
        arr[4] = this.m10;
        arr[5] = this.m11;
        arr[6] = this.m12;
        arr[7] = this.m13;
        arr[8] = this.m20;
        arr[9] = this.m21;
        arr[10] = this.m22;
        arr[11] = this.m23;
        arr[12] = this.m30;
        arr[13] = this.m31;
        arr[14] = this.m32;
        arr[15] = this.m33;
    }
    private float valor(int column, int row) {
        switch (column * 4 + row) {
            case 0: return this.m00;
            case 1: return this.m01;
            case 2: return this.m02;
            case 3: return this.m03;
            case 4: return this.m10;
            case 5: return this.m11;
            case 6: return this.m12;
            case 7: return this.m13;
            case 8: return this.m20;
            case 9: return this.m21;
            case 10: return this.m22;
            case 11: return this.m23;
            case 12: return this.m30;
            case 13: return this.m31;
            case 14: return this.m32;
            case 15: return this.m33;
            default: throw new IllegalArgumentException();
        }
    }
    private Matrix4f guarda(int column, int row, float value) {
        switch (column * 4 + row) {
            case 0: this.m00 = value; break;
            case 1: this.m01 = value; break;
            case 2: this.m02 = value; break;
            case 3: this.m03 = value; break;
            case 4: this.m10 = value; break;
            case 5: this.m11 = value; break;
            case 6: this.m12 = value; break;
            case 7: this.m13 = value; break;
            case 8: this.m20 = value; break;
            case 9: this.m21 = value; break;
            case 10: this.m22 = value; break;
            case 11: this.m23 = value; break;
            case 12: this.m30 = value; break;
            case 13: this.m31 = value; break;
            case 14: this.m32 = value; break;
            case 15: this.m33 = value; break;
            default: throw new IllegalArgumentException();
        }
        return this;
    }
    int properties;
    float m00, m01, m02, m03;
    float m10, m11, m12, m13;
    float m20, m21, m22, m23;
    float m30, m31, m32, m33;
    public Matrix4f() {
        this._m00(1.0f)
            ._m11(1.0f)
            ._m22(1.0f)
            ._m33(1.0f)
            ._properties(PROPERTY_IDENTITY | PROPERTY_AFFINE | PROPERTY_TRANSLATION | PROPERTY_ORTHONORMAL);
    }
    public Matrix4f(Matrix4fc mat) {
        set(mat);
    }
    Matrix4f _properties(int properties) {
        this.properties = properties;
        return this;
    }
    public Matrix4f determineProperties() {
        int properties = PROPERTY_UNKNOWN;
        if (m03() == 0.0f && m13() == 0.0f) {
            if (m23() == 0.0f && m33() == 1.0f) {
                properties |= PROPERTY_AFFINE;
                if (m00() == 1.0f && m01() == 0.0f && m02() == 0.0f && m10() == 0.0f && m11() == 1.0f && m12() == 0.0f
                        && m20() == 0.0f && m21() == 0.0f && m22() == 1.0f) {
                    properties |= PROPERTY_TRANSLATION | PROPERTY_ORTHONORMAL;
                    if (m30() == 0.0f && m31() == 0.0f && m32() == 0.0f)
                        properties |= PROPERTY_IDENTITY;
                }
            } else if (m01() == 0.0f && m02() == 0.0f && m10() == 0.0f && m12() == 0.0f && m20() == 0.0f && m21() == 0.0f
                    && m30() == 0.0f && m31() == 0.0f && m33() == 0.0f) {
                properties |= PROPERTY_PERSPECTIVE;
            }
        }
        this.properties = properties;
        return this;
    }
    public int properties() {
        return properties;
    }
    public float m00() {
        return m00;
    }
    public float m01() {
        return m01;
    }
    public float m02() {
        return m02;
    }
    public float m03() {
        return m03;
    }
    public float m10() {
        return m10;
    }
    public float m11() {
        return m11;
    }
    public float m12() {
        return m12;
    }
    public float m13() {
        return m13;
    }
    public float m20() {
        return m20;
    }
    public float m21() {
        return m21;
    }
    public float m22() {
        return m22;
    }
    public float m23() {
        return m23;
    }
    public float m30() {
        return m30;
    }
    public float m31() {
        return m31;
    }
    public float m32() {
        return m32;
    }
    public float m33() {
        return m33;
    }
    public Matrix4f m30(float m30) {
        this.m30 = m30;
        if (m30 != 0.0f)
            properties &= ~(PROPERTY_IDENTITY | PROPERTY_PERSPECTIVE);
        return this;
    }
    public Matrix4f m31(float m31) {
        this.m31 = m31;
        if (m31 != 0.0f)
            properties &= ~(PROPERTY_IDENTITY | PROPERTY_PERSPECTIVE);
        return this;
    }
    public Matrix4f m32(float m32) {
        this.m32 = m32;
        if (m32 != 0.0f)
            properties &= ~(PROPERTY_IDENTITY | PROPERTY_PERSPECTIVE);
        return this;
    }
    Matrix4f _m00(float m00) {
        this.m00 = m00;
        return this;
    }
    Matrix4f _m01(float m01) {
        this.m01 = m01;
        return this;
    }
    Matrix4f _m02(float m02) {
        this.m02 = m02;
        return this;
    }
    Matrix4f _m03(float m03) {
        this.m03 = m03;
        return this;
    }
    Matrix4f _m10(float m10) {
        this.m10 = m10;
        return this;
    }
    Matrix4f _m11(float m11) {
        this.m11 = m11;
        return this;
    }
    Matrix4f _m12(float m12) {
        this.m12 = m12;
        return this;
    }
    Matrix4f _m13(float m13) {
        this.m13 = m13;
        return this;
    }
    Matrix4f _m20(float m20) {
        this.m20 = m20;
        return this;
    }
    Matrix4f _m21(float m21) {
        this.m21 = m21;
        return this;
    }
    Matrix4f _m22(float m22) {
        this.m22 = m22;
        return this;
    }
    Matrix4f _m23(float m23) {
        this.m23 = m23;
        return this;
    }
    Matrix4f _m30(float m30) {
        this.m30 = m30;
        return this;
    }
    Matrix4f _m31(float m31) {
        this.m31 = m31;
        return this;
    }
    Matrix4f _m32(float m32) {
        this.m32 = m32;
        return this;
    }
    Matrix4f _m33(float m33) {
        this.m33 = m33;
        return this;
    }
    public Matrix4f identity() {
        if ((properties & PROPERTY_IDENTITY) != 0)
            return this;
        return
        _m00(1.0f).
        _m01(0.0f).
        _m02(0.0f).
        _m03(0.0f).
        _m10(0.0f).
        _m11(1.0f).
        _m12(0.0f).
        _m13(0.0f).
        _m20(0.0f).
        _m21(0.0f).
        _m22(1.0f).
        _m23(0.0f).
        _m30(0.0f).
        _m31(0.0f).
        _m32(0.0f).
        _m33(1.0f).
        _properties(PROPERTY_IDENTITY | PROPERTY_AFFINE | PROPERTY_TRANSLATION | PROPERTY_ORTHONORMAL);
    }
    public Matrix4f set(Matrix4fc m) {
        if (m == this)
            return this;
        return
        _m00(m.m00()).
        _m01(m.m01()).
        _m02(m.m02()).
        _m03(m.m03()).
        _m10(m.m10()).
        _m11(m.m11()).
        _m12(m.m12()).
        _m13(m.m13()).
        _m20(m.m20()).
        _m21(m.m21()).
        _m22(m.m22()).
        _m23(m.m23()).
        _m30(m.m30()).
        _m31(m.m31()).
        _m32(m.m32()).
        _m33(m.m33()).
        _properties(m.properties());
    }
    public Matrix4f mul(Matrix4fc right) {
       return mul(right, this);
    }
    public Matrix4f mul(Matrix4fc right, Matrix4f dest) {
        if ((properties & PROPERTY_IDENTITY) != 0)
            return dest.set(right);
        else if ((right.properties() & PROPERTY_IDENTITY) != 0)
            return dest.set(this);
        else if ((properties & PROPERTY_TRANSLATION) != 0 && (right.properties() & PROPERTY_AFFINE) != 0)
            return mulTranslationAffine(right, dest);
        else if ((properties & PROPERTY_AFFINE) != 0 && (right.properties() & PROPERTY_AFFINE) != 0)
            return mulAffine(right, dest);
        else if ((properties & PROPERTY_PERSPECTIVE) != 0 && (right.properties() & PROPERTY_AFFINE) != 0)
            return mulPerspectiveAffine(right, dest);
        else if ((right.properties() & PROPERTY_AFFINE) != 0)
            return mulAffineR(right, dest);
        return mul0(right, dest);
    }
    public Matrix4f mul0(Matrix4fc right, Matrix4f dest) {
        float nm00 = JomlMath.fma(m00(), right.m00(), JomlMath.fma(m10(), right.m01(), JomlMath.fma(m20(), right.m02(), m30() * right.m03())));
        float nm01 = JomlMath.fma(m01(), right.m00(), JomlMath.fma(m11(), right.m01(), JomlMath.fma(m21(), right.m02(), m31() * right.m03())));
        float nm02 = JomlMath.fma(m02(), right.m00(), JomlMath.fma(m12(), right.m01(), JomlMath.fma(m22(), right.m02(), m32() * right.m03())));
        float nm03 = JomlMath.fma(m03(), right.m00(), JomlMath.fma(m13(), right.m01(), JomlMath.fma(m23(), right.m02(), m33() * right.m03())));
        float nm10 = JomlMath.fma(m00(), right.m10(), JomlMath.fma(m10(), right.m11(), JomlMath.fma(m20(), right.m12(), m30() * right.m13())));
        float nm11 = JomlMath.fma(m01(), right.m10(), JomlMath.fma(m11(), right.m11(), JomlMath.fma(m21(), right.m12(), m31() * right.m13())));
        float nm12 = JomlMath.fma(m02(), right.m10(), JomlMath.fma(m12(), right.m11(), JomlMath.fma(m22(), right.m12(), m32() * right.m13())));
        float nm13 = JomlMath.fma(m03(), right.m10(), JomlMath.fma(m13(), right.m11(), JomlMath.fma(m23(), right.m12(), m33() * right.m13())));
        float nm20 = JomlMath.fma(m00(), right.m20(), JomlMath.fma(m10(), right.m21(), JomlMath.fma(m20(), right.m22(), m30() * right.m23())));
        float nm21 = JomlMath.fma(m01(), right.m20(), JomlMath.fma(m11(), right.m21(), JomlMath.fma(m21(), right.m22(), m31() * right.m23())));
        float nm22 = JomlMath.fma(m02(), right.m20(), JomlMath.fma(m12(), right.m21(), JomlMath.fma(m22(), right.m22(), m32() * right.m23())));
        float nm23 = JomlMath.fma(m03(), right.m20(), JomlMath.fma(m13(), right.m21(), JomlMath.fma(m23(), right.m22(), m33() * right.m23())));
        float nm30 = JomlMath.fma(m00(), right.m30(), JomlMath.fma(m10(), right.m31(), JomlMath.fma(m20(), right.m32(), m30() * right.m33())));
        float nm31 = JomlMath.fma(m01(), right.m30(), JomlMath.fma(m11(), right.m31(), JomlMath.fma(m21(), right.m32(), m31() * right.m33())));
        float nm32 = JomlMath.fma(m02(), right.m30(), JomlMath.fma(m12(), right.m31(), JomlMath.fma(m22(), right.m32(), m32() * right.m33())));
        float nm33 = JomlMath.fma(m03(), right.m30(), JomlMath.fma(m13(), right.m31(), JomlMath.fma(m23(), right.m32(), m33() * right.m33())));
        return dest
        ._m00(nm00)
        ._m01(nm01)
        ._m02(nm02)
        ._m03(nm03)
        ._m10(nm10)
        ._m11(nm11)
        ._m12(nm12)
        ._m13(nm13)
        ._m20(nm20)
        ._m21(nm21)
        ._m22(nm22)
        ._m23(nm23)
        ._m30(nm30)
        ._m31(nm31)
        ._m32(nm32)
        ._m33(nm33)
        ._properties(PROPERTY_UNKNOWN);
    }
    public Matrix4f mulLocal(Matrix4fc left) {
       return mulLocal(left, this);
    }
    public Matrix4f mulLocal(Matrix4fc left, Matrix4f dest) {
        if ((properties & PROPERTY_IDENTITY) != 0)
            return dest.set(left);
        else if ((left.properties() & PROPERTY_IDENTITY) != 0)
            return dest.set(this);
        else if ((properties & PROPERTY_AFFINE) != 0 && (left.properties() & PROPERTY_AFFINE) != 0)
            return mulLocalAffine(left, dest);
        return mulLocalGeneric(left, dest);
    }
    private Matrix4f mulLocalGeneric(Matrix4fc left, Matrix4f dest) {
        float nm00 = JomlMath.fma(left.m00(), m00(), JomlMath.fma(left.m10(), m01(), JomlMath.fma(left.m20(), m02(), left.m30() * m03())));
        float nm01 = JomlMath.fma(left.m01(), m00(), JomlMath.fma(left.m11(), m01(), JomlMath.fma(left.m21(), m02(), left.m31() * m03())));
        float nm02 = JomlMath.fma(left.m02(), m00(), JomlMath.fma(left.m12(), m01(), JomlMath.fma(left.m22(), m02(), left.m32() * m03())));
        float nm03 = JomlMath.fma(left.m03(), m00(), JomlMath.fma(left.m13(), m01(), JomlMath.fma(left.m23(), m02(), left.m33() * m03())));
        float nm10 = JomlMath.fma(left.m00(), m10(), JomlMath.fma(left.m10(), m11(), JomlMath.fma(left.m20(), m12(), left.m30() * m13())));
        float nm11 = JomlMath.fma(left.m01(), m10(), JomlMath.fma(left.m11(), m11(), JomlMath.fma(left.m21(), m12(), left.m31() * m13())));
        float nm12 = JomlMath.fma(left.m02(), m10(), JomlMath.fma(left.m12(), m11(), JomlMath.fma(left.m22(), m12(), left.m32() * m13())));
        float nm13 = JomlMath.fma(left.m03(), m10(), JomlMath.fma(left.m13(), m11(), JomlMath.fma(left.m23(), m12(), left.m33() * m13())));
        float nm20 = JomlMath.fma(left.m00(), m20(), JomlMath.fma(left.m10(), m21(), JomlMath.fma(left.m20(), m22(), left.m30() * m23())));
        float nm21 = JomlMath.fma(left.m01(), m20(), JomlMath.fma(left.m11(), m21(), JomlMath.fma(left.m21(), m22(), left.m31() * m23())));
        float nm22 = JomlMath.fma(left.m02(), m20(), JomlMath.fma(left.m12(), m21(), JomlMath.fma(left.m22(), m22(), left.m32() * m23())));
        float nm23 = JomlMath.fma(left.m03(), m20(), JomlMath.fma(left.m13(), m21(), JomlMath.fma(left.m23(), m22(), left.m33() * m23())));
        float nm30 = JomlMath.fma(left.m00(), m30(), JomlMath.fma(left.m10(), m31(), JomlMath.fma(left.m20(), m32(), left.m30() * m33())));
        float nm31 = JomlMath.fma(left.m01(), m30(), JomlMath.fma(left.m11(), m31(), JomlMath.fma(left.m21(), m32(), left.m31() * m33())));
        float nm32 = JomlMath.fma(left.m02(), m30(), JomlMath.fma(left.m12(), m31(), JomlMath.fma(left.m22(), m32(), left.m32() * m33())));
        float nm33 = JomlMath.fma(left.m03(), m30(), JomlMath.fma(left.m13(), m31(), JomlMath.fma(left.m23(), m32(), left.m33() * m33())));
        return dest
        ._m00(nm00)
        ._m01(nm01)
        ._m02(nm02)
        ._m03(nm03)
        ._m10(nm10)
        ._m11(nm11)
        ._m12(nm12)
        ._m13(nm13)
        ._m20(nm20)
        ._m21(nm21)
        ._m22(nm22)
        ._m23(nm23)
        ._m30(nm30)
        ._m31(nm31)
        ._m32(nm32)
        ._m33(nm33)
        ._properties(PROPERTY_UNKNOWN);
    }
    public Matrix4f mulLocalAffine(Matrix4fc left, Matrix4f dest) {
        float nm00 = left.m00() * m00() + left.m10() * m01() + left.m20() * m02();
        float nm01 = left.m01() * m00() + left.m11() * m01() + left.m21() * m02();
        float nm02 = left.m02() * m00() + left.m12() * m01() + left.m22() * m02();
        float nm03 = left.m03();
        float nm10 = left.m00() * m10() + left.m10() * m11() + left.m20() * m12();
        float nm11 = left.m01() * m10() + left.m11() * m11() + left.m21() * m12();
        float nm12 = left.m02() * m10() + left.m12() * m11() + left.m22() * m12();
        float nm13 = left.m13();
        float nm20 = left.m00() * m20() + left.m10() * m21() + left.m20() * m22();
        float nm21 = left.m01() * m20() + left.m11() * m21() + left.m21() * m22();
        float nm22 = left.m02() * m20() + left.m12() * m21() + left.m22() * m22();
        float nm23 = left.m23();
        float nm30 = left.m00() * m30() + left.m10() * m31() + left.m20() * m32() + left.m30();
        float nm31 = left.m01() * m30() + left.m11() * m31() + left.m21() * m32() + left.m31();
        float nm32 = left.m02() * m30() + left.m12() * m31() + left.m22() * m32() + left.m32();
        float nm33 = left.m33();
        return dest
        ._m00(nm00)
        ._m01(nm01)
        ._m02(nm02)
        ._m03(nm03)
        ._m10(nm10)
        ._m11(nm11)
        ._m12(nm12)
        ._m13(nm13)
        ._m20(nm20)
        ._m21(nm21)
        ._m22(nm22)
        ._m23(nm23)
        ._m30(nm30)
        ._m31(nm31)
        ._m32(nm32)
        ._m33(nm33)
        ._properties(PROPERTY_AFFINE | (this.properties() & left.properties() & PROPERTY_ORTHONORMAL));
    }
    public Matrix4f mulPerspectiveAffine(Matrix4fc view, Matrix4f dest) {
        float nm00 = m00() * view.m00(), nm01 = m11() * view.m01(), nm02 = m22() * view.m02(), nm03 = m23() * view.m02();
        float nm10 = m00() * view.m10(), nm11 = m11() * view.m11(), nm12 = m22() * view.m12(), nm13 = m23() * view.m12();
        float nm20 = m00() * view.m20(), nm21 = m11() * view.m21(), nm22 = m22() * view.m22(), nm23 = m23() * view.m22();
        float nm30 = m00() * view.m30(), nm31 = m11() * view.m31(), nm32 = m22() * view.m32() + m32(), nm33 = m23() * view.m32();
        return dest
            ._m00(nm00)._m01(nm01)._m02(nm02)._m03(nm03)
            ._m10(nm10)._m11(nm11)._m12(nm12)._m13(nm13)
            ._m20(nm20)._m21(nm21)._m22(nm22)._m23(nm23)
            ._m30(nm30)._m31(nm31)._m32(nm32)._m33(nm33)
            ._properties(PROPERTY_UNKNOWN);
    }
    public Matrix4f mulAffineR(Matrix4fc right, Matrix4f dest) {
        float nm00 = JomlMath.fma(m00(), right.m00(), JomlMath.fma(m10(), right.m01(), m20() * right.m02()));
        float nm01 = JomlMath.fma(m01(), right.m00(), JomlMath.fma(m11(), right.m01(), m21() * right.m02()));
        float nm02 = JomlMath.fma(m02(), right.m00(), JomlMath.fma(m12(), right.m01(), m22() * right.m02()));
        float nm03 = JomlMath.fma(m03(), right.m00(), JomlMath.fma(m13(), right.m01(), m23() * right.m02()));
        float nm10 = JomlMath.fma(m00(), right.m10(), JomlMath.fma(m10(), right.m11(), m20() * right.m12()));
        float nm11 = JomlMath.fma(m01(), right.m10(), JomlMath.fma(m11(), right.m11(), m21() * right.m12()));
        float nm12 = JomlMath.fma(m02(), right.m10(), JomlMath.fma(m12(), right.m11(), m22() * right.m12()));
        float nm13 = JomlMath.fma(m03(), right.m10(), JomlMath.fma(m13(), right.m11(), m23() * right.m12()));
        float nm20 = JomlMath.fma(m00(), right.m20(), JomlMath.fma(m10(), right.m21(), m20() * right.m22()));
        float nm21 = JomlMath.fma(m01(), right.m20(), JomlMath.fma(m11(), right.m21(), m21() * right.m22()));
        float nm22 = JomlMath.fma(m02(), right.m20(), JomlMath.fma(m12(), right.m21(), m22() * right.m22()));
        float nm23 = JomlMath.fma(m03(), right.m20(), JomlMath.fma(m13(), right.m21(), m23() * right.m22()));
        float nm30 = JomlMath.fma(m00(), right.m30(), JomlMath.fma(m10(), right.m31(), JomlMath.fma(m20(), right.m32(), m30())));
        float nm31 = JomlMath.fma(m01(), right.m30(), JomlMath.fma(m11(), right.m31(), JomlMath.fma(m21(), right.m32(), m31())));
        float nm32 = JomlMath.fma(m02(), right.m30(), JomlMath.fma(m12(), right.m31(), JomlMath.fma(m22(), right.m32(), m32())));
        float nm33 = JomlMath.fma(m03(), right.m30(), JomlMath.fma(m13(), right.m31(), JomlMath.fma(m23(), right.m32(), m33())));
        return dest
        ._m00(nm00)
        ._m01(nm01)
        ._m02(nm02)
        ._m03(nm03)
        ._m10(nm10)
        ._m11(nm11)
        ._m12(nm12)
        ._m13(nm13)
        ._m20(nm20)
        ._m21(nm21)
        ._m22(nm22)
        ._m23(nm23)
        ._m30(nm30)
        ._m31(nm31)
        ._m32(nm32)
        ._m33(nm33)
        ._properties(properties & ~(PROPERTY_IDENTITY | PROPERTY_PERSPECTIVE | PROPERTY_TRANSLATION | PROPERTY_ORTHONORMAL));
    }
    public Matrix4f mulAffine(Matrix4fc right, Matrix4f dest) {
        float m00 = this.m00(), m01 = this.m01(), m02 = this.m02();
        float m10 = this.m10(), m11 = this.m11(), m12 = this.m12();
        float m20 = this.m20(), m21 = this.m21(), m22 = this.m22();
        float rm00 = right.m00(), rm01 = right.m01(), rm02 = right.m02();
        float rm10 = right.m10(), rm11 = right.m11(), rm12 = right.m12();
        float rm20 = right.m20(), rm21 = right.m21(), rm22 = right.m22();
        float rm30 = right.m30(), rm31 = right.m31(), rm32 = right.m32();
        return dest
        ._m00(JomlMath.fma(m00, rm00, JomlMath.fma(m10, rm01, m20 * rm02)))
        ._m01(JomlMath.fma(m01, rm00, JomlMath.fma(m11, rm01, m21 * rm02)))
        ._m02(JomlMath.fma(m02, rm00, JomlMath.fma(m12, rm01, m22 * rm02)))
        ._m03(m03())
        ._m10(JomlMath.fma(m00, rm10, JomlMath.fma(m10, rm11, m20 * rm12)))
        ._m11(JomlMath.fma(m01, rm10, JomlMath.fma(m11, rm11, m21 * rm12)))
        ._m12(JomlMath.fma(m02, rm10, JomlMath.fma(m12, rm11, m22 * rm12)))
        ._m13(m13())
        ._m20(JomlMath.fma(m00, rm20, JomlMath.fma(m10, rm21, m20 * rm22)))
        ._m21(JomlMath.fma(m01, rm20, JomlMath.fma(m11, rm21, m21 * rm22)))
        ._m22(JomlMath.fma(m02, rm20, JomlMath.fma(m12, rm21, m22 * rm22)))
        ._m23(m23())
        ._m30(JomlMath.fma(m00, rm30, JomlMath.fma(m10, rm31, JomlMath.fma(m20, rm32, m30()))))
        ._m31(JomlMath.fma(m01, rm30, JomlMath.fma(m11, rm31, JomlMath.fma(m21, rm32, m31()))))
        ._m32(JomlMath.fma(m02, rm30, JomlMath.fma(m12, rm31, JomlMath.fma(m22, rm32, m32()))))
        ._m33(m33())
        ._properties(PROPERTY_AFFINE | (this.properties & right.properties() & PROPERTY_ORTHONORMAL));
    }
    public Matrix4f mulTranslationAffine(Matrix4fc right, Matrix4f dest) {
        return dest
        ._m00(right.m00())
        ._m01(right.m01())
        ._m02(right.m02())
        ._m03(m03())
        ._m10(right.m10())
        ._m11(right.m11())
        ._m12(right.m12())
        ._m13(m13())
        ._m20(right.m20())
        ._m21(right.m21())
        ._m22(right.m22())
        ._m23(m23())
        ._m30(right.m30() + m30())
        ._m31(right.m31() + m31())
        ._m32(right.m32() + m32())
        ._m33(m33())
        ._properties(PROPERTY_AFFINE | (right.properties() & PROPERTY_ORTHONORMAL));
    }
    public Matrix4f set(float m00, float m01, float m02, float m03,
                        float m10, float m11, float m12, float m13,
                        float m20, float m21, float m22, float m23,
                        float m30, float m31, float m32, float m33) {
        return this
        ._m00(m00)
        ._m10(m10)
        ._m20(m20)
        ._m30(m30)
        ._m01(m01)
        ._m11(m11)
        ._m21(m21)
        ._m31(m31)
        ._m02(m02)
        ._m12(m12)
        ._m22(m22)
        ._m32(m32)
        ._m03(m03)
        ._m13(m13)
        ._m23(m23)
        ._m33(m33)
        .determineProperties();
    }
    public float determinant() {
        if ((properties & PROPERTY_AFFINE) != 0)
            return determinantAffine();
        return (m00() * m11() - m01() * m10()) * (m22() * m33() - m23() * m32())
             + (m02() * m10() - m00() * m12()) * (m21() * m33() - m23() * m31())
             + (m00() * m13() - m03() * m10()) * (m21() * m32() - m22() * m31())
             + (m01() * m12() - m02() * m11()) * (m20() * m33() - m23() * m30())
             + (m03() * m11() - m01() * m13()) * (m20() * m32() - m22() * m30())
             + (m02() * m13() - m03() * m12()) * (m20() * m31() - m21() * m30());
    }
    public float determinant3x3() {
        return (m00() * m11() - m01() * m10()) * m22()
             + (m02() * m10() - m00() * m12()) * m21()
             + (m01() * m12() - m02() * m11()) * m20();
    }
    public float determinantAffine() {
        return (m00() * m11() - m01() * m10()) * m22()
             + (m02() * m10() - m00() * m12()) * m21()
             + (m01() * m12() - m02() * m11()) * m20();
    }
    public Matrix4f invert(Matrix4f dest) {
        if ((properties & PROPERTY_IDENTITY) != 0)
            return dest.identity();
        else if ((properties & PROPERTY_TRANSLATION) != 0)
            return invertTranslation(dest);
        else if ((properties & PROPERTY_ORTHONORMAL) != 0)
            return invertOrthonormal(dest);
        else if ((properties & PROPERTY_AFFINE) != 0)
            return invertAffine(dest);
        else if ((properties & PROPERTY_PERSPECTIVE) != 0)
            return invertPerspective(dest);
        return invertGeneric(dest);
    }
    private Matrix4f invertTranslation(Matrix4f dest) {
        if (dest != this)
            dest.set(this);
        return dest._m30(-m30())._m31(-m31())._m32(-m32())._properties(PROPERTY_AFFINE | PROPERTY_TRANSLATION | PROPERTY_ORTHONORMAL);
    }
    private Matrix4f invertOrthonormal(Matrix4f dest) {
        float nm30 = -(m00() * m30() + m01() * m31() + m02() * m32());
        float nm31 = -(m10() * m30() + m11() * m31() + m12() * m32());
        float nm32 = -(m20() * m30() + m21() * m31() + m22() * m32());
        float m01 = this.m01();
        float m02 = this.m02();
        float m12 = this.m12();
        return dest
        ._m00(m00())
        ._m01(m10())
        ._m02(m20())
        ._m03(0.0f)
        ._m10(m01)
        ._m11(m11())
        ._m12(m21())
        ._m13(0.0f)
        ._m20(m02)
        ._m21(m12)
        ._m22(m22())
        ._m23(0.0f)
        ._m30(nm30)
        ._m31(nm31)
        ._m32(nm32)
        ._m33(1.0f)
        ._properties(PROPERTY_AFFINE | PROPERTY_ORTHONORMAL);
    }
    private Matrix4f invertGeneric(Matrix4f dest) {
        if (this != dest)
            return invertGenericNonThis(dest);
        return invertGenericThis(dest);
    }
    private Matrix4f invertGenericNonThis(Matrix4f dest) {
        float a = m00() * m11() - m01() * m10();
        float b = m00() * m12() - m02() * m10();
        float c = m00() * m13() - m03() * m10();
        float d = m01() * m12() - m02() * m11();
        float e = m01() * m13() - m03() * m11();
        float f = m02() * m13() - m03() * m12();
        float g = m20() * m31() - m21() * m30();
        float h = m20() * m32() - m22() * m30();
        float i = m20() * m33() - m23() * m30();
        float j = m21() * m32() - m22() * m31();
        float k = m21() * m33() - m23() * m31();
        float l = m22() * m33() - m23() * m32();
        float det = a * l - b * k + c * j + d * i - e * h + f * g;
        det = 1.0f / det;
        return dest
        ._m00(JomlMath.fma( m11(), l, JomlMath.fma(-m12(), k,  m13() * j)) * det)
        ._m01(JomlMath.fma(-m01(), l, JomlMath.fma( m02(), k, -m03() * j)) * det)
        ._m02(JomlMath.fma( m31(), f, JomlMath.fma(-m32(), e,  m33() * d)) * det)
        ._m03(JomlMath.fma(-m21(), f, JomlMath.fma( m22(), e, -m23() * d)) * det)
        ._m10(JomlMath.fma(-m10(), l, JomlMath.fma( m12(), i, -m13() * h)) * det)
        ._m11(JomlMath.fma( m00(), l, JomlMath.fma(-m02(), i,  m03() * h)) * det)
        ._m12(JomlMath.fma(-m30(), f, JomlMath.fma( m32(), c, -m33() * b)) * det)
        ._m13(JomlMath.fma( m20(), f, JomlMath.fma(-m22(), c,  m23() * b)) * det)
        ._m20(JomlMath.fma( m10(), k, JomlMath.fma(-m11(), i,  m13() * g)) * det)
        ._m21(JomlMath.fma(-m00(), k, JomlMath.fma( m01(), i, -m03() * g)) * det)
        ._m22(JomlMath.fma( m30(), e, JomlMath.fma(-m31(), c,  m33() * a)) * det)
        ._m23(JomlMath.fma(-m20(), e, JomlMath.fma( m21(), c, -m23() * a)) * det)
        ._m30(JomlMath.fma(-m10(), j, JomlMath.fma( m11(), h, -m12() * g)) * det)
        ._m31(JomlMath.fma( m00(), j, JomlMath.fma(-m01(), h,  m02() * g)) * det)
        ._m32(JomlMath.fma(-m30(), d, JomlMath.fma( m31(), b, -m32() * a)) * det)
        ._m33(JomlMath.fma( m20(), d, JomlMath.fma(-m21(), b,  m22() * a)) * det)
        ._properties(PROPERTY_UNKNOWN);
    }
    private Matrix4f invertGenericThis(Matrix4f dest) {
        float a = m00() * m11() - m01() * m10();
        float b = m00() * m12() - m02() * m10();
        float c = m00() * m13() - m03() * m10();
        float d = m01() * m12() - m02() * m11();
        float e = m01() * m13() - m03() * m11();
        float f = m02() * m13() - m03() * m12();
        float g = m20() * m31() - m21() * m30();
        float h = m20() * m32() - m22() * m30();
        float i = m20() * m33() - m23() * m30();
        float j = m21() * m32() - m22() * m31();
        float k = m21() * m33() - m23() * m31();
        float l = m22() * m33() - m23() * m32();
        float det = a * l - b * k + c * j + d * i - e * h + f * g;
        det = 1.0f / det;
        float nm00 = JomlMath.fma( m11(), l, JomlMath.fma(-m12(), k,  m13() * j)) * det;
        float nm01 = JomlMath.fma(-m01(), l, JomlMath.fma( m02(), k, -m03() * j)) * det;
        float nm02 = JomlMath.fma( m31(), f, JomlMath.fma(-m32(), e,  m33() * d)) * det;
        float nm03 = JomlMath.fma(-m21(), f, JomlMath.fma( m22(), e, -m23() * d)) * det;
        float nm10 = JomlMath.fma(-m10(), l, JomlMath.fma( m12(), i, -m13() * h)) * det;
        float nm11 = JomlMath.fma( m00(), l, JomlMath.fma(-m02(), i,  m03() * h)) * det;
        float nm12 = JomlMath.fma(-m30(), f, JomlMath.fma( m32(), c, -m33() * b)) * det;
        float nm13 = JomlMath.fma( m20(), f, JomlMath.fma(-m22(), c,  m23() * b)) * det;
        float nm20 = JomlMath.fma( m10(), k, JomlMath.fma(-m11(), i,  m13() * g)) * det;
        float nm21 = JomlMath.fma(-m00(), k, JomlMath.fma( m01(), i, -m03() * g)) * det;
        float nm22 = JomlMath.fma( m30(), e, JomlMath.fma(-m31(), c,  m33() * a)) * det;
        float nm23 = JomlMath.fma(-m20(), e, JomlMath.fma( m21(), c, -m23() * a)) * det;
        float nm30 = JomlMath.fma(-m10(), j, JomlMath.fma( m11(), h, -m12() * g)) * det;
        float nm31 = JomlMath.fma( m00(), j, JomlMath.fma(-m01(), h,  m02() * g)) * det;
        float nm32 = JomlMath.fma(-m30(), d, JomlMath.fma( m31(), b, -m32() * a)) * det;
        float nm33 = JomlMath.fma( m20(), d, JomlMath.fma(-m21(), b,  m22() * a)) * det;
        return dest
        ._m00(nm00)
        ._m01(nm01)
        ._m02(nm02)
        ._m03(nm03)
        ._m10(nm10)
        ._m11(nm11)
        ._m12(nm12)
        ._m13(nm13)
        ._m20(nm20)
        ._m21(nm21)
        ._m22(nm22)
        ._m23(nm23)
        ._m30(nm30)
        ._m31(nm31)
        ._m32(nm32)
        ._m33(nm33)
        ._properties(PROPERTY_UNKNOWN);
    }
    public Matrix4f invert() {
        return invert(this);
    }
    public Matrix4f invertPerspective(Matrix4f dest) {
        float a =  1.0f / (m00() * m11());
        float l = -1.0f / (m23() * m32());
        return dest
        .set(m11() * a, 0, 0, 0,
                 0, m00() * a, 0, 0,
                 0, 0, 0, -m23() * l,
                 0, 0, -m32() * l, m22() * l)
        ._properties(PROPERTY_UNKNOWN);
    }
    public Matrix4f invertAffine(Matrix4f dest) {
        float m11m00 = m00() * m11(), m10m01 = m01() * m10(), m10m02 = m02() * m10();
        float m12m00 = m00() * m12(), m12m01 = m01() * m12(), m11m02 = m02() * m11();
        float det = (m11m00 - m10m01) * m22() + (m10m02 - m12m00) * m21() + (m12m01 - m11m02) * m20();
        float s = 1.0f / det;
        float m10m22 = m10() * m22(), m10m21 = m10() * m21(), m11m22 = m11() * m22();
        float m11m20 = m11() * m20(), m12m21 = m12() * m21(), m12m20 = m12() * m20();
        float m20m02 = m20() * m02(), m20m01 = m20() * m01(), m21m02 = m21() * m02();
        float m21m00 = m21() * m00(), m22m01 = m22() * m01(), m22m00 = m22() * m00();
        float nm31 = (m20m02 * m31() - m20m01 * m32() + m21m00 * m32() - m21m02 * m30() + m22m01 * m30() - m22m00 * m31()) * s;
        float nm32 = (m11m02 * m30() - m12m01 * m30() + m12m00 * m31() - m10m02 * m31() + m10m01 * m32() - m11m00 * m32()) * s;
        return dest
        ._m00((m11m22 - m12m21) * s)
        ._m01((m21m02 - m22m01) * s)
        ._m02((m12m01 - m11m02) * s)
        ._m03(0.0f)
        ._m10((m12m20 - m10m22) * s)
        ._m11((m22m00 - m20m02) * s)
        ._m12((m10m02 - m12m00) * s)
        ._m13(0.0f)
        ._m20((m10m21 - m11m20) * s)
        ._m21((m20m01 - m21m00) * s)
        ._m22((m11m00 - m10m01) * s)
        ._m23(0.0f)
        ._m30((m10m22 * m31() - m10m21 * m32() + m11m20 * m32() - m11m22 * m30() + m12m21 * m30() - m12m20 * m31()) * s)
        ._m31(nm31)
        ._m32(nm32)
        ._m33(1.0f)
        ._properties(PROPERTY_AFFINE);
    }
    public Matrix4f invertAffine() {
        return invertAffine(this);
    }
    public Matrix4f transpose(Matrix4f dest) {
        if ((properties & PROPERTY_IDENTITY) != 0)
            return dest.identity();
        else if (this != dest)
            return transposeNonThisGeneric(dest);
        return transposeThisGeneric(dest);
    }
    private Matrix4f transposeNonThisGeneric(Matrix4f dest) {
        return dest
        ._m00(m00())
        ._m01(m10())
        ._m02(m20())
        ._m03(m30())
        ._m10(m01())
        ._m11(m11())
        ._m12(m21())
        ._m13(m31())
        ._m20(m02())
        ._m21(m12())
        ._m22(m22())
        ._m23(m32())
        ._m30(m03())
        ._m31(m13())
        ._m32(m23())
        ._m33(m33())
        ._properties(PROPERTY_UNKNOWN);
    }
    private Matrix4f transposeThisGeneric(Matrix4f dest) {
        float nm10 = m01();
        float nm20 = m02();
        float nm21 = m12();
        float nm30 = m03();
        float nm31 = m13();
        float nm32 = m23();
        return dest
        ._m01(m10())
        ._m02(m20())
        ._m03(m30())
        ._m10(nm10)
        ._m12(m21())
        ._m13(m31())
        ._m20(nm20)
        ._m21(nm21)
        ._m23(m32())
        ._m30(nm30)
        ._m31(nm31)
        ._m32(nm32)
        ._properties(PROPERTY_UNKNOWN);
    }
    public Matrix4f transpose() {
        return transpose(this);
    }
    public Matrix4f translation(float x, float y, float z) {
        if ((properties & PROPERTY_IDENTITY) == 0)
            this.identidade();
        return this._m30(x)._m31(y)._m32(z)._properties(PROPERTY_AFFINE | PROPERTY_TRANSLATION | PROPERTY_ORTHONORMAL);
    }
    public Matrix4f translation(Vector3fc offset) {
        return translation(offset.x(), offset.y(), offset.z());
    }
    public Matrix4f setTranslation(float x, float y, float z) {
        return this._m30(x)._m31(y)._m32(z)._properties(properties & ~(PROPERTY_PERSPECTIVE | PROPERTY_IDENTITY));
    }
    public Matrix4f setTranslation(Vector3fc xyz) {
        return setTranslation(xyz.x(), xyz.y(), xyz.z());
    }
    public Vector3f getTranslation(Vector3f dest) {
        dest.x = m30();
        dest.y = m31();
        dest.z = m32();
        return dest;
    }
    public Vector3f getScale(Vector3f dest) {
        dest.x = JomlMath.sqrt(m00() * m00() + m01() * m01() + m02() * m02());
        dest.y = JomlMath.sqrt(m10() * m10() + m11() * m11() + m12() * m12());
        dest.z = JomlMath.sqrt(m20() * m20() + m21() * m21() + m22() * m22());
        return dest;
    }
    public Quaternionf getUnnormalizedRotation(Quaternionf dest) {
        return dest.setFromUnnormalized(this);
    }
    public Quaternionf getNormalizedRotation(Quaternionf dest) {
        return dest.setFromNormalized(this);
    }
    public float[] get(float[] arr) {
        this.copia(arr);
        return arr;
    }
    public Matrix4f scaling(float x, float y, float z) {
        if ((properties & PROPERTY_IDENTITY) == 0)
            this.identidade();
        boolean one = JomlMath.absEqualsOne(x) && JomlMath.absEqualsOne(y) && JomlMath.absEqualsOne(z);
        return this
        ._m00(x)
        ._m11(y)
        ._m22(z)
        ._properties(PROPERTY_AFFINE | (one ? PROPERTY_ORTHONORMAL : 0));
    }
    public Matrix4f rotation(float angle, float x, float y, float z) {
        if (y == 0.0f && z == 0.0f && JomlMath.absEqualsOne(x))
            return rotationX(x * angle);
        else if (x == 0.0f && z == 0.0f && JomlMath.absEqualsOne(y))
            return rotationY(y * angle);
        else if (x == 0.0f && y == 0.0f && JomlMath.absEqualsOne(z))
            return rotationZ(z * angle);
        return rotationInternal(angle, x, y, z);
    }
    private Matrix4f rotationInternal(float angle, float x, float y, float z) {
        float sin = JomlMath.sin(angle), cos = JomlMath.cosFromSin(sin, angle);
        float C = 1.0f - cos, xy = x * y, xz = x * z, yz = y * z;
        if ((properties & PROPERTY_IDENTITY) == 0)
            this.identidade();
        return this
        ._m00(cos + x * x * C)
        ._m10(xy * C - z * sin)
        ._m20(xz * C + y * sin)
        ._m01(xy * C + z * sin)
        ._m11(cos + y * y * C)
        ._m21(yz * C - x * sin)
        ._m02(xz * C - y * sin)
        ._m12(yz * C + x * sin)
        ._m22(cos + z * z * C)
        ._properties(PROPERTY_AFFINE | PROPERTY_ORTHONORMAL);
    }
    public Matrix4f rotationX(float ang) {
        float sin = JomlMath.sin(ang), cos = JomlMath.cosFromSin(sin, ang);
        if ((properties & PROPERTY_IDENTITY) == 0)
            this.identidade();
        this._m11(cos)._m12(sin)._m21(-sin)._m22(cos)._properties(PROPERTY_AFFINE | PROPERTY_ORTHONORMAL);
        return this;
    }
    public Matrix4f rotationY(float ang) {
        float sin = JomlMath.sin(ang), cos = JomlMath.cosFromSin(sin, ang);
        if ((properties & PROPERTY_IDENTITY) == 0)
            this.identidade();
        this._m00(cos)._m02(-sin)._m20(sin)._m22(cos)._properties(PROPERTY_AFFINE | PROPERTY_ORTHONORMAL);
        return this;
    }
    public Matrix4f rotationZ(float ang) {
        float sin = JomlMath.sin(ang), cos = JomlMath.cosFromSin(sin, ang);
        if ((properties & PROPERTY_IDENTITY) == 0)
            this.identidade();
        return this._m00(cos)._m01(sin)._m10(-sin)._m11(cos)._properties(PROPERTY_AFFINE | PROPERTY_ORTHONORMAL);
    }
    public Matrix4f rotationTowardsXY(float dirX, float dirY) {
        if ((properties & PROPERTY_IDENTITY) == 0)
            this.identidade();
        return this._m00(dirY)._m01(dirX)._m10(-dirX)._m11(dirY)._properties(PROPERTY_AFFINE | PROPERTY_ORTHONORMAL);
    }
    public Matrix4f rotationXYZ(float angleX, float angleY, float angleZ) {
        float sinX = JomlMath.sin(angleX);
        float cosX = JomlMath.cosFromSin(sinX, angleX);
        float sinY = JomlMath.sin(angleY);
        float cosY = JomlMath.cosFromSin(sinY, angleY);
        float sinZ = JomlMath.sin(angleZ);
        float cosZ = JomlMath.cosFromSin(sinZ, angleZ);
        if ((properties & PROPERTY_IDENTITY) == 0)
            this.identidade();
        float nm01 = -sinX * -sinY, nm02 = cosX * -sinY;
        return this
        ._m20(sinY)
        ._m21(-sinX * cosY)
        ._m22(cosX * cosY)
        ._m00(cosY * cosZ)
        ._m01(nm01 * cosZ + cosX * sinZ)
        ._m02(nm02 * cosZ + sinX * sinZ)
        ._m10(cosY * -sinZ)
        ._m11(nm01 * -sinZ + cosX * cosZ)
        ._m12(nm02 * -sinZ + sinX * cosZ)
        ._properties(PROPERTY_AFFINE | PROPERTY_ORTHONORMAL);
    }
    public Matrix4f rotationZYX(float angleZ, float angleY, float angleX) {
        float sinX = JomlMath.sin(angleX);
        float cosX = JomlMath.cosFromSin(sinX, angleX);
        float sinY = JomlMath.sin(angleY);
        float cosY = JomlMath.cosFromSin(sinY, angleY);
        float sinZ = JomlMath.sin(angleZ);
        float cosZ = JomlMath.cosFromSin(sinZ, angleZ);
        float nm20 = cosZ * sinY;
        float nm21 = sinZ * sinY;
        return this
        ._m00(cosZ * cosY)
        ._m01(sinZ * cosY)
        ._m02(-sinY)
        ._m03(0.0f)
        ._m10(-sinZ * cosX + nm20 * sinX)
        ._m11(cosZ * cosX + nm21 * sinX)
        ._m12(cosY * sinX)
        ._m13(0.0f)
        ._m20(-sinZ * -sinX + nm20 * cosX)
        ._m21(cosZ * -sinX + nm21 * cosX)
        ._m22(cosY * cosX)
        ._m23(0.0f)
        ._m30(0.0f)
        ._m31(0.0f)
        ._m32(0.0f)
        ._m33(1.0f)
        ._properties(PROPERTY_AFFINE | PROPERTY_ORTHONORMAL);
    }
    public Matrix4f rotation(Quaternionfc quat) {
        float w2 = quat.w() * quat.w();
        float x2 = quat.x() * quat.x();
        float y2 = quat.y() * quat.y();
        float z2 = quat.z() * quat.z();
        float zw = quat.z() * quat.w(), dzw = zw + zw;
        float xy = quat.x() * quat.y(), dxy = xy + xy;
        float xz = quat.x() * quat.z(), dxz = xz + xz;
        float yw = quat.y() * quat.w(), dyw = yw + yw;
        float yz = quat.y() * quat.z(), dyz = yz + yz;
        float xw = quat.x() * quat.w(), dxw = xw + xw;
        if ((properties & PROPERTY_IDENTITY) == 0)
            this.identidade();
        return this
        ._m00(w2 + x2 - z2 - y2)
        ._m01(dxy + dzw)
        ._m02(dxz - dyw)
        ._m10(-dzw + dxy)
        ._m11(y2 - z2 + w2 - x2)
        ._m12(dyz + dxw)
        ._m20(dyw + dxz)
        ._m21(dyz - dxw)
        ._m22(z2 - y2 - x2 + w2)
        ._properties(PROPERTY_AFFINE | PROPERTY_ORTHONORMAL);
    }
    public Matrix4f translationRotateScale(float tx, float ty, float tz,
                                           float qx, float qy, float qz, float qw,
                                           float sx, float sy, float sz) {
        float dqx = qx + qx;
        float dqy = qy + qy;
        float dqz = qz + qz;
        float q00 = dqx * qx;
        float q11 = dqy * qy;
        float q22 = dqz * qz;
        float q01 = dqx * qy;
        float q02 = dqx * qz;
        float q03 = dqx * qw;
        float q12 = dqy * qz;
        float q13 = dqy * qw;
        float q23 = dqz * qw;
        boolean one = JomlMath.absEqualsOne(sx) && JomlMath.absEqualsOne(sy) && JomlMath.absEqualsOne(sz);
        return this
        ._m00(sx - (q11 + q22) * sx)
        ._m01((q01 + q23) * sx)
        ._m02((q02 - q13) * sx)
        ._m03(0.0f)
        ._m10((q01 - q23) * sy)
        ._m11(sy - (q22 + q00) * sy)
        ._m12((q12 + q03) * sy)
        ._m13(0.0f)
        ._m20((q02 + q13) * sz)
        ._m21((q12 - q03) * sz)
        ._m22(sz - (q11 + q00) * sz)
        ._m23(0.0f)
        ._m30(tx)
        ._m31(ty)
        ._m32(tz)
        ._m33(1.0f)
        ._properties(PROPERTY_AFFINE | (one ? PROPERTY_ORTHONORMAL : 0));
    }
    public Matrix4f translationRotateScale(Vector3fc translation,
                                           Quaternionfc quat,
                                           Vector3fc scale) {
        return translationRotateScale(translation.x(), translation.y(), translation.z(), quat.x(), quat.y(), quat.z(), quat.w(), scale.x(), scale.y(), scale.z());
    }
    public Matrix4f translationRotate(float tx, float ty, float tz, float qx, float qy, float qz, float qw) {
        float w2 = qw * qw;
        float x2 = qx * qx;
        float y2 = qy * qy;
        float z2 = qz * qz;
        float zw = qz * qw;
        float xy = qx * qy;
        float xz = qx * qz;
        float yw = qy * qw;
        float yz = qy * qz;
        float xw = qx * qw;
        return this
        ._m00(w2 + x2 - z2 - y2)
        ._m01(xy + zw + zw + xy)
        ._m02(xz - yw + xz - yw)
        ._m10(-zw + xy - zw + xy)
        ._m11(y2 - z2 + w2 - x2)
        ._m12(yz + yz + xw + xw)
        ._m20(yw + xz + xz + yw)
        ._m21(yz + yz - xw - xw)
        ._m22(z2 - y2 - x2 + w2)
        ._m30(tx)
        ._m31(ty)
        ._m32(tz)
        ._m33(1.0f)
        ._properties(PROPERTY_AFFINE | PROPERTY_ORTHONORMAL);
    }
    public Matrix4f translationRotate(Vector3fc translation,
                                      Quaternionfc quat) {
        return translationRotate(translation.x(), translation.y(), translation.z(), quat.x(), quat.y(), quat.z(), quat.w());
    }
    public Vector4f transform(Vector4f v) {
        return v.mul(this);
    }
    public Vector3f transformProject(Vector3fc v, Vector3f dest) {
        return v.mulProject(this, dest);
    }
    public Vector3f transformProject(float x, float y, float z, Vector3f dest) {
        return dest.set(x, y, z).mulProject(this);
    }
    public Vector3f transformPosition(Vector3f v) {
        return v.mulPosition(this);
    }
    public Vector3f transformPosition(float x, float y, float z, Vector3f dest) {
        return dest.set(x, y, z).mulPosition(this);
    }
    public Vector3f transformDirection(Vector3f v) {
        return transformDirection(v.x, v.y, v.z, v);
    }
    public Vector3f transformDirection(float x, float y, float z, Vector3f dest) {
        return dest.set(x, y, z).mulDirection(this);
    }
    public Matrix4f scale(Vector3fc xyz) {
        return scale(xyz.x(), xyz.y(), xyz.z(), this);
    }
    public Matrix4f scale(float xyz) {
        return scale(xyz, xyz, xyz);
    }
    public Matrix4f scale(float x, float y, float z, Matrix4f dest) {
        if ((properties & PROPERTY_IDENTITY) != 0)
            return dest.scaling(x, y, z);
        return scaleGeneric(x, y, z, dest);
    }
    private Matrix4f scaleGeneric(float x, float y, float z, Matrix4f dest) {
        boolean one = JomlMath.absEqualsOne(x) && JomlMath.absEqualsOne(y) && JomlMath.absEqualsOne(z);
        return dest
        ._m00(m00() * x)
        ._m01(m01() * x)
        ._m02(m02() * x)
        ._m03(m03() * x)
        ._m10(m10() * y)
        ._m11(m11() * y)
        ._m12(m12() * y)
        ._m13(m13() * y)
        ._m20(m20() * z)
        ._m21(m21() * z)
        ._m22(m22() * z)
        ._m23(m23() * z)
        ._m30(m30())
        ._m31(m31())
        ._m32(m32())
        ._m33(m33())
        ._properties(properties & ~(PROPERTY_PERSPECTIVE | PROPERTY_IDENTITY | PROPERTY_TRANSLATION
            | (one ? 0 : PROPERTY_ORTHONORMAL)));
    }
    public Matrix4f scale(float x, float y, float z) {
        return scale(x, y, z, this);
    }
    public Matrix4f scaleLocal(float x, float y, float z, Matrix4f dest) {
        if ((properties & PROPERTY_IDENTITY) != 0)
            return dest.scaling(x, y, z);
        return scaleLocalGeneric(x, y, z, dest);
    }
    private Matrix4f scaleLocalGeneric(float x, float y, float z, Matrix4f dest) {
        float nm00 = x * m00();
        float nm01 = y * m01();
        float nm02 = z * m02();
        float nm10 = x * m10();
        float nm11 = y * m11();
        float nm12 = z * m12();
        float nm20 = x * m20();
        float nm21 = y * m21();
        float nm22 = z * m22();
        float nm30 = x * m30();
        float nm31 = y * m31();
        float nm32 = z * m32();
        boolean one = JomlMath.absEqualsOne(x) && JomlMath.absEqualsOne(y) && JomlMath.absEqualsOne(z);
        return dest
        ._m00(nm00)
        ._m01(nm01)
        ._m02(nm02)
        ._m03(m03())
        ._m10(nm10)
        ._m11(nm11)
        ._m12(nm12)
        ._m13(m13())
        ._m20(nm20)
        ._m21(nm21)
        ._m22(nm22)
        ._m23(m23())
        ._m30(nm30)
        ._m31(nm31)
        ._m32(nm32)
        ._m33(m33())
        ._properties(properties & ~(PROPERTY_PERSPECTIVE | PROPERTY_IDENTITY | PROPERTY_TRANSLATION
            | (one ? 0 : PROPERTY_ORTHONORMAL)));
    }
    public Matrix4f scaleLocal(float x, float y, float z) {
        return scaleLocal(x, y, z, this);
    }
    public Matrix4f rotateX(float ang, Matrix4f dest) {
        if ((properties & PROPERTY_IDENTITY) != 0)
            return dest.rotationX(ang);
        else if ((properties & PROPERTY_TRANSLATION) != 0) {
            float x = m30(), y = m31(), z = m32();
            return dest.rotationX(ang).setTranslation(x, y, z);
        }
        return rotateXInternal(ang, dest);
    }
    private Matrix4f rotateXInternal(float ang, Matrix4f dest) {
        float sin = JomlMath.sin(ang), cos = JomlMath.cosFromSin(sin, ang);
        float lm10 = m10(), lm11 = m11(), lm12 = m12(), lm13 = m13(), lm20 = m20(), lm21 = m21(), lm22 = m22(), lm23 = m23();
        return dest
        ._m20(JomlMath.fma(lm10, -sin, lm20 * cos))
        ._m21(JomlMath.fma(lm11, -sin, lm21 * cos))
        ._m22(JomlMath.fma(lm12, -sin, lm22 * cos))
        ._m23(JomlMath.fma(lm13, -sin, lm23 * cos))
        ._m10(JomlMath.fma(lm10, cos, lm20 * sin))
        ._m11(JomlMath.fma(lm11, cos, lm21 * sin))
        ._m12(JomlMath.fma(lm12, cos, lm22 * sin))
        ._m13(JomlMath.fma(lm13, cos, lm23 * sin))
        ._m00(m00())
        ._m01(m01())
        ._m02(m02())
        ._m03(m03())
        ._m30(m30())
        ._m31(m31())
        ._m32(m32())
        ._m33(m33())
        ._properties(properties & ~(PROPERTY_PERSPECTIVE | PROPERTY_IDENTITY | PROPERTY_TRANSLATION));
    }
    public Matrix4f rotateX(float ang) {
        return rotateX(ang, this);
    }
    public Matrix4f rotateY(float ang, Matrix4f dest) {
        if ((properties & PROPERTY_IDENTITY) != 0)
            return dest.rotationY(ang);
        else if ((properties & PROPERTY_TRANSLATION) != 0) {
            float x = m30(), y = m31(), z = m32();
            return dest.rotationY(ang).setTranslation(x, y, z);
        }
        return rotateYInternal(ang, dest);
    }
    private Matrix4f rotateYInternal(float ang, Matrix4f dest) {
        float sin = JomlMath.sin(ang);
        float cos = JomlMath.cosFromSin(sin, ang);
        float nm00 = JomlMath.fma(m00(), cos, m20() * -sin);
        float nm01 = JomlMath.fma(m01(), cos, m21() * -sin);
        float nm02 = JomlMath.fma(m02(), cos, m22() * -sin);
        float nm03 = JomlMath.fma(m03(), cos, m23() * -sin);
        return dest
        ._m20(JomlMath.fma(m00(), sin, m20() * cos))
        ._m21(JomlMath.fma(m01(), sin, m21() * cos))
        ._m22(JomlMath.fma(m02(), sin, m22() * cos))
        ._m23(JomlMath.fma(m03(), sin, m23() * cos))
        ._m00(nm00)
        ._m01(nm01)
        ._m02(nm02)
        ._m03(nm03)
        ._m10(m10())
        ._m11(m11())
        ._m12(m12())
        ._m13(m13())
        ._m30(m30())
        ._m31(m31())
        ._m32(m32())
        ._m33(m33())
        ._properties(properties & ~(PROPERTY_PERSPECTIVE | PROPERTY_IDENTITY | PROPERTY_TRANSLATION));
    }
    public Matrix4f rotateY(float ang) {
        return rotateY(ang, this);
    }
    public Matrix4f rotateZ(float ang, Matrix4f dest) {
        if ((properties & PROPERTY_IDENTITY) != 0)
            return dest.rotationZ(ang);
        else if ((properties & PROPERTY_TRANSLATION) != 0) {
            float x = m30(), y = m31(), z = m32();
            return dest.rotationZ(ang).setTranslation(x, y, z);
        }
        return rotateZInternal(ang, dest);
    }
    private Matrix4f rotateZInternal(float ang, Matrix4f dest) {
        float sin = JomlMath.sin(ang);
        float cos = JomlMath.cosFromSin(sin, ang);
        return rotateTowardsXY(sin, cos, dest);
    }
    public Matrix4f rotateZ(float ang) {
        return rotateZ(ang, this);
    }
    public Matrix4f rotateTowardsXY(float dirX, float dirY, Matrix4f dest) {
        if ((properties & PROPERTY_IDENTITY) != 0)
            return dest.rotationTowardsXY(dirX, dirY);
        float nm00 = JomlMath.fma(m00(), dirY, m10() * dirX);
        float nm01 = JomlMath.fma(m01(), dirY, m11() * dirX);
        float nm02 = JomlMath.fma(m02(), dirY, m12() * dirX);
        float nm03 = JomlMath.fma(m03(), dirY, m13() * dirX);
        return dest
        ._m10(JomlMath.fma(m00(), -dirX, m10() * dirY))
        ._m11(JomlMath.fma(m01(), -dirX, m11() * dirY))
        ._m12(JomlMath.fma(m02(), -dirX, m12() * dirY))
        ._m13(JomlMath.fma(m03(), -dirX, m13() * dirY))
        ._m00(nm00)
        ._m01(nm01)
        ._m02(nm02)
        ._m03(nm03)
        ._m20(m20())
        ._m21(m21())
        ._m22(m22())
        ._m23(m23())
        ._m30(m30())
        ._m31(m31())
        ._m32(m32())
        ._m33(m33())
        ._properties(properties & ~(PROPERTY_PERSPECTIVE | PROPERTY_IDENTITY | PROPERTY_TRANSLATION));
    }
    public Matrix4f rotateXYZ(float angleX, float angleY, float angleZ) {
        return rotateXYZ(angleX, angleY, angleZ, this);
    }
    public Matrix4f rotateXYZ(float angleX, float angleY, float angleZ, Matrix4f dest) {
        if ((properties & PROPERTY_IDENTITY) != 0)
            return dest.rotationXYZ(angleX, angleY, angleZ);
        else if ((properties & PROPERTY_TRANSLATION) != 0) {
            float tx = m30(), ty = m31(), tz = m32();
            return dest.rotationXYZ(angleX, angleY, angleZ).setTranslation(tx, ty, tz);
        } else if ((properties & PROPERTY_AFFINE) != 0)
            return rotateAffineXYZ(angleX, angleY, angleZ, dest);
        return rotateXYZInternal(angleX, angleY, angleZ, dest);
    }
    private Matrix4f rotateXYZInternal(float angleX, float angleY, float angleZ, Matrix4f dest) {
        float sinX = JomlMath.sin(angleX);
        float cosX = JomlMath.cosFromSin(sinX, angleX);
        float sinY = JomlMath.sin(angleY);
        float cosY = JomlMath.cosFromSin(sinY, angleY);
        float sinZ = JomlMath.sin(angleZ);
        float cosZ = JomlMath.cosFromSin(sinZ, angleZ);
        float m_sinX = -sinX;
        float m_sinY = -sinY;
        float m_sinZ = -sinZ;
        float nm10 = JomlMath.fma(m10(), cosX, m20() * sinX);
        float nm11 = JomlMath.fma(m11(), cosX, m21() * sinX);
        float nm12 = JomlMath.fma(m12(), cosX, m22() * sinX);
        float nm13 = JomlMath.fma(m13(), cosX, m23() * sinX);
        float nm20 = JomlMath.fma(m10(), m_sinX, m20() * cosX);
        float nm21 = JomlMath.fma(m11(), m_sinX, m21() * cosX);
        float nm22 = JomlMath.fma(m12(), m_sinX, m22() * cosX);
        float nm23 = JomlMath.fma(m13(), m_sinX, m23() * cosX);
        float nm00 = JomlMath.fma(m00(), cosY, nm20 * m_sinY);
        float nm01 = JomlMath.fma(m01(), cosY, nm21 * m_sinY);
        float nm02 = JomlMath.fma(m02(), cosY, nm22 * m_sinY);
        float nm03 = JomlMath.fma(m03(), cosY, nm23 * m_sinY);
        return dest
        ._m20(JomlMath.fma(m00(), sinY, nm20 * cosY))
        ._m21(JomlMath.fma(m01(), sinY, nm21 * cosY))
        ._m22(JomlMath.fma(m02(), sinY, nm22 * cosY))
        ._m23(JomlMath.fma(m03(), sinY, nm23 * cosY))
        ._m00(JomlMath.fma(nm00, cosZ, nm10 * sinZ))
        ._m01(JomlMath.fma(nm01, cosZ, nm11 * sinZ))
        ._m02(JomlMath.fma(nm02, cosZ, nm12 * sinZ))
        ._m03(JomlMath.fma(nm03, cosZ, nm13 * sinZ))
        ._m10(JomlMath.fma(nm00, m_sinZ, nm10 * cosZ))
        ._m11(JomlMath.fma(nm01, m_sinZ, nm11 * cosZ))
        ._m12(JomlMath.fma(nm02, m_sinZ, nm12 * cosZ))
        ._m13(JomlMath.fma(nm03, m_sinZ, nm13 * cosZ))
        ._m30(m30())
        ._m31(m31())
        ._m32(m32())
        ._m33(m33())
        ._properties(properties & ~(PROPERTY_PERSPECTIVE | PROPERTY_IDENTITY | PROPERTY_TRANSLATION));
    }
    public Matrix4f rotateAffineXYZ(float angleX, float angleY, float angleZ, Matrix4f dest) {
        if ((properties & PROPERTY_IDENTITY) != 0)
            return dest.rotationXYZ(angleX, angleY, angleZ);
        else if ((properties & PROPERTY_TRANSLATION) != 0) {
            float tx = m30(), ty = m31(), tz = m32();
            return dest.rotationXYZ(angleX, angleY, angleZ).setTranslation(tx, ty, tz);
        }
        return rotateAffineXYZInternal(angleX, angleY, angleZ, dest);
    }
    private Matrix4f rotateAffineXYZInternal(float angleX, float angleY, float angleZ, Matrix4f dest) {
        float sinX = JomlMath.sin(angleX);
        float cosX = JomlMath.cosFromSin(sinX, angleX);
        float sinY = JomlMath.sin(angleY);
        float cosY = JomlMath.cosFromSin(sinY, angleY);
        float sinZ = JomlMath.sin(angleZ);
        float cosZ = JomlMath.cosFromSin(sinZ, angleZ);
        float m_sinX = -sinX;
        float m_sinY = -sinY;
        float m_sinZ = -sinZ;
        float nm10 = JomlMath.fma(m10(), cosX, m20() * sinX);
        float nm11 = JomlMath.fma(m11(), cosX, m21() * sinX);
        float nm12 = JomlMath.fma(m12(), cosX, m22() * sinX);
        float nm20 = JomlMath.fma(m10(), m_sinX, m20() * cosX);
        float nm21 = JomlMath.fma(m11(), m_sinX, m21() * cosX);
        float nm22 = JomlMath.fma(m12(), m_sinX, m22() * cosX);
        float nm00 = JomlMath.fma(m00(), cosY, nm20 * m_sinY);
        float nm01 = JomlMath.fma(m01(), cosY, nm21 * m_sinY);
        float nm02 = JomlMath.fma(m02(), cosY, nm22 * m_sinY);
        return dest
        ._m20(JomlMath.fma(m00(), sinY, nm20 * cosY))
        ._m21(JomlMath.fma(m01(), sinY, nm21 * cosY))
        ._m22(JomlMath.fma(m02(), sinY, nm22 * cosY))
        ._m23(0.0f)
        ._m00(JomlMath.fma(nm00, cosZ, nm10 * sinZ))
        ._m01(JomlMath.fma(nm01, cosZ, nm11 * sinZ))
        ._m02(JomlMath.fma(nm02, cosZ, nm12 * sinZ))
        ._m03(0.0f)
        ._m10(JomlMath.fma(nm00, m_sinZ, nm10 * cosZ))
        ._m11(JomlMath.fma(nm01, m_sinZ, nm11 * cosZ))
        ._m12(JomlMath.fma(nm02, m_sinZ, nm12 * cosZ))
        ._m13(0.0f)
        ._m30(m30())
        ._m31(m31())
        ._m32(m32())
        ._m33(m33())
        ._properties(properties & ~(PROPERTY_PERSPECTIVE | PROPERTY_IDENTITY | PROPERTY_TRANSLATION));
    }
    public Matrix4f rotateZYX(float angleZ, float angleY, float angleX) {
        return rotateZYX(angleZ, angleY, angleX, this);
    }
    public Matrix4f rotateZYX(float angleZ, float angleY, float angleX, Matrix4f dest) {
        if ((properties & PROPERTY_IDENTITY) != 0)
            return dest.rotationZYX(angleZ, angleY, angleX);
        else if ((properties & PROPERTY_TRANSLATION) != 0) {
            float tx = m30(), ty = m31(), tz = m32();
            return dest.rotationZYX(angleZ, angleY, angleX).setTranslation(tx, ty, tz);
        } else if ((properties & PROPERTY_AFFINE) != 0)
            return rotateAffineZYX(angleZ, angleY, angleX, dest);
        return rotateZYXInternal(angleZ, angleY, angleX, dest);
    }
    private Matrix4f rotateZYXInternal(float angleZ, float angleY, float angleX, Matrix4f dest) {
        float sinX = JomlMath.sin(angleX);
        float cosX = JomlMath.cosFromSin(sinX, angleX);
        float sinY = JomlMath.sin(angleY);
        float cosY = JomlMath.cosFromSin(sinY, angleY);
        float sinZ = JomlMath.sin(angleZ);
        float cosZ = JomlMath.cosFromSin(sinZ, angleZ);
        float m_sinZ = -sinZ;
        float m_sinY = -sinY;
        float m_sinX = -sinX;
        float nm00 = m00() * cosZ + m10() * sinZ;
        float nm01 = m01() * cosZ + m11() * sinZ;
        float nm02 = m02() * cosZ + m12() * sinZ;
        float nm03 = m03() * cosZ + m13() * sinZ;
        float nm10 = m00() * m_sinZ + m10() * cosZ;
        float nm11 = m01() * m_sinZ + m11() * cosZ;
        float nm12 = m02() * m_sinZ + m12() * cosZ;
        float nm13 = m03() * m_sinZ + m13() * cosZ;
        float nm20 = nm00 * sinY + m20() * cosY;
        float nm21 = nm01 * sinY + m21() * cosY;
        float nm22 = nm02 * sinY + m22() * cosY;
        float nm23 = nm03 * sinY + m23() * cosY;
        return dest
        ._m00(nm00 * cosY + m20() * m_sinY)
        ._m01(nm01 * cosY + m21() * m_sinY)
        ._m02(nm02 * cosY + m22() * m_sinY)
        ._m03(nm03 * cosY + m23() * m_sinY)
        ._m10(nm10 * cosX + nm20 * sinX)
        ._m11(nm11 * cosX + nm21 * sinX)
        ._m12(nm12 * cosX + nm22 * sinX)
        ._m13(nm13 * cosX + nm23 * sinX)
        ._m20(nm10 * m_sinX + nm20 * cosX)
        ._m21(nm11 * m_sinX + nm21 * cosX)
        ._m22(nm12 * m_sinX + nm22 * cosX)
        ._m23(nm13 * m_sinX + nm23 * cosX)
        ._m30(m30())
        ._m31(m31())
        ._m32(m32())
        ._m33(m33())
        ._properties(properties & ~(PROPERTY_PERSPECTIVE | PROPERTY_IDENTITY | PROPERTY_TRANSLATION));
    }
    public Matrix4f rotateAffineZYX(float angleZ, float angleY, float angleX, Matrix4f dest) {
        float sinX = JomlMath.sin(angleX);
        float cosX = JomlMath.cosFromSin(sinX, angleX);
        float sinY = JomlMath.sin(angleY);
        float cosY = JomlMath.cosFromSin(sinY, angleY);
        float sinZ = JomlMath.sin(angleZ);
        float cosZ = JomlMath.cosFromSin(sinZ, angleZ);
        float m_sinZ = -sinZ;
        float m_sinY = -sinY;
        float m_sinX = -sinX;
        float nm00 = m00() * cosZ + m10() * sinZ;
        float nm01 = m01() * cosZ + m11() * sinZ;
        float nm02 = m02() * cosZ + m12() * sinZ;
        float nm10 = m00() * m_sinZ + m10() * cosZ;
        float nm11 = m01() * m_sinZ + m11() * cosZ;
        float nm12 = m02() * m_sinZ + m12() * cosZ;
        float nm20 = nm00 * sinY + m20() * cosY;
        float nm21 = nm01 * sinY + m21() * cosY;
        float nm22 = nm02 * sinY + m22() * cosY;
        return dest
        ._m00(nm00 * cosY + m20() * m_sinY)
        ._m01(nm01 * cosY + m21() * m_sinY)
        ._m02(nm02 * cosY + m22() * m_sinY)
        ._m03(0.0f)
        ._m10(nm10 * cosX + nm20 * sinX)
        ._m11(nm11 * cosX + nm21 * sinX)
        ._m12(nm12 * cosX + nm22 * sinX)
        ._m13(0.0f)
        ._m20(nm10 * m_sinX + nm20 * cosX)
        ._m21(nm11 * m_sinX + nm21 * cosX)
        ._m22(nm12 * m_sinX + nm22 * cosX)
        ._m23(0.0f)
        ._m30(m30())
        ._m31(m31())
        ._m32(m32())
        ._m33(m33())
        ._properties(properties & ~(PROPERTY_PERSPECTIVE | PROPERTY_IDENTITY | PROPERTY_TRANSLATION));
    }
    public Matrix4f rotate(float ang, float x, float y, float z, Matrix4f dest) {
        if ((properties & PROPERTY_IDENTITY) != 0)
            return dest.rotation(ang, x, y, z);
        else if ((properties & PROPERTY_TRANSLATION) != 0)
            return rotateTranslation(ang, x, y, z, dest);
        else if ((properties & PROPERTY_AFFINE) != 0)
            return rotateAffine(ang, x, y, z, dest);
        return rotateGeneric(ang, x, y, z, dest);
    }
    private Matrix4f rotateGeneric(float ang, float x, float y, float z, Matrix4f dest) {
        if (y == 0.0f && z == 0.0f && JomlMath.absEqualsOne(x))
            return rotateX(x * ang, dest);
        else if (x == 0.0f && z == 0.0f && JomlMath.absEqualsOne(y))
            return rotateY(y * ang, dest);
        else if (x == 0.0f && y == 0.0f && JomlMath.absEqualsOne(z))
            return rotateZ(z * ang, dest);
        return rotateGenericInternal(ang, x, y, z, dest);
    }
    private Matrix4f rotateGenericInternal(float ang, float x, float y, float z, Matrix4f dest) {
        float s = JomlMath.sin(ang);
        float c = JomlMath.cosFromSin(s, ang);
        float C = 1.0f - c;
        float xx = x * x, xy = x * y, xz = x * z;
        float yy = y * y, yz = y * z;
        float zz = z * z;
        float rm00 = xx * C + c;
        float rm01 = xy * C + z * s;
        float rm02 = xz * C - y * s;
        float rm10 = xy * C - z * s;
        float rm11 = yy * C + c;
        float rm12 = yz * C + x * s;
        float rm20 = xz * C + y * s;
        float rm21 = yz * C - x * s;
        float rm22 = zz * C + c;
        float nm00 = m00() * rm00 + m10() * rm01 + m20() * rm02;
        float nm01 = m01() * rm00 + m11() * rm01 + m21() * rm02;
        float nm02 = m02() * rm00 + m12() * rm01 + m22() * rm02;
        float nm03 = m03() * rm00 + m13() * rm01 + m23() * rm02;
        float nm10 = m00() * rm10 + m10() * rm11 + m20() * rm12;
        float nm11 = m01() * rm10 + m11() * rm11 + m21() * rm12;
        float nm12 = m02() * rm10 + m12() * rm11 + m22() * rm12;
        float nm13 = m03() * rm10 + m13() * rm11 + m23() * rm12;
        return dest
        ._m20(m00() * rm20 + m10() * rm21 + m20() * rm22)
        ._m21(m01() * rm20 + m11() * rm21 + m21() * rm22)
        ._m22(m02() * rm20 + m12() * rm21 + m22() * rm22)
        ._m23(m03() * rm20 + m13() * rm21 + m23() * rm22)
        ._m00(nm00)
        ._m01(nm01)
        ._m02(nm02)
        ._m03(nm03)
        ._m10(nm10)
        ._m11(nm11)
        ._m12(nm12)
        ._m13(nm13)
        ._m30(m30())
        ._m31(m31())
        ._m32(m32())
        ._m33(m33())
        ._properties(properties & ~(PROPERTY_PERSPECTIVE | PROPERTY_IDENTITY | PROPERTY_TRANSLATION));
    }
    public Matrix4f rotate(float ang, float x, float y, float z) {
        return rotate(ang, x, y, z, this);
    }
    public Matrix4f rotateTranslation(float ang, float x, float y, float z, Matrix4f dest) {
        float tx = m30(), ty = m31(), tz = m32();
        if (y == 0.0f && z == 0.0f && JomlMath.absEqualsOne(x))
            return dest.rotationX(x * ang).setTranslation(tx, ty, tz);
        else if (x == 0.0f && z == 0.0f && JomlMath.absEqualsOne(y))
            return dest.rotationY(y * ang).setTranslation(tx, ty, tz);
        else if (x == 0.0f && y == 0.0f && JomlMath.absEqualsOne(z))
            return dest.rotationZ(z * ang).setTranslation(tx, ty, tz);
        return rotateTranslationInternal(ang, x, y, z, dest);
    }
    private Matrix4f rotateTranslationInternal(float ang, float x, float y, float z, Matrix4f dest) {
        float s = JomlMath.sin(ang);
        float c = JomlMath.cosFromSin(s, ang);
        float C = 1.0f - c;
        float xx = x * x, xy = x * y, xz = x * z;
        float yy = y * y, yz = y * z;
        float zz = z * z;
        float rm00 = xx * C + c;
        float rm01 = xy * C + z * s;
        float rm02 = xz * C - y * s;
        float rm10 = xy * C - z * s;
        float rm11 = yy * C + c;
        float rm12 = yz * C + x * s;
        float rm20 = xz * C + y * s;
        float rm21 = yz * C - x * s;
        float rm22 = zz * C + c;
        return dest
        ._m20(rm20)
        ._m21(rm21)
        ._m22(rm22)
        ._m23(0.0f)
        ._m00(rm00)
        ._m01(rm01)
        ._m02(rm02)
        ._m03(0.0f)
        ._m10(rm10)
        ._m11(rm11)
        ._m12(rm12)
        ._m13(0.0f)
        ._m30(m30())
        ._m31(m31())
        ._m32(m32())
        ._m33(1.0f)
        ._properties(properties & ~(PROPERTY_PERSPECTIVE | PROPERTY_IDENTITY | PROPERTY_TRANSLATION));
    }
    public Matrix4f rotateAffine(float ang, float x, float y, float z, Matrix4f dest) {
        if (y == 0.0f && z == 0.0f && JomlMath.absEqualsOne(x))
            return rotateX(x * ang, dest);
        else if (x == 0.0f && z == 0.0f && JomlMath.absEqualsOne(y))
            return rotateY(y * ang, dest);
        else if (x == 0.0f && y == 0.0f && JomlMath.absEqualsOne(z))
            return rotateZ(z * ang, dest);
        return rotateAffineInternal(ang, x, y, z, dest);
    }
    private Matrix4f rotateAffineInternal(float ang, float x, float y, float z, Matrix4f dest) {
        float s = JomlMath.sin(ang);
        float c = JomlMath.cosFromSin(s, ang);
        float C = 1.0f - c;
        float xx = x * x, xy = x * y, xz = x * z;
        float yy = y * y, yz = y * z;
        float zz = z * z;
        float rm00 = xx * C + c;
        float rm01 = xy * C + z * s;
        float rm02 = xz * C - y * s;
        float rm10 = xy * C - z * s;
        float rm11 = yy * C + c;
        float rm12 = yz * C + x * s;
        float rm20 = xz * C + y * s;
        float rm21 = yz * C - x * s;
        float rm22 = zz * C + c;
        float nm00 = m00() * rm00 + m10() * rm01 + m20() * rm02;
        float nm01 = m01() * rm00 + m11() * rm01 + m21() * rm02;
        float nm02 = m02() * rm00 + m12() * rm01 + m22() * rm02;
        float nm10 = m00() * rm10 + m10() * rm11 + m20() * rm12;
        float nm11 = m01() * rm10 + m11() * rm11 + m21() * rm12;
        float nm12 = m02() * rm10 + m12() * rm11 + m22() * rm12;
        return dest
        ._m20(m00() * rm20 + m10() * rm21 + m20() * rm22)
        ._m21(m01() * rm20 + m11() * rm21 + m21() * rm22)
        ._m22(m02() * rm20 + m12() * rm21 + m22() * rm22)
        ._m23(0.0f)
        ._m00(nm00)
        ._m01(nm01)
        ._m02(nm02)
        ._m03(0.0f)
        ._m10(nm10)
        ._m11(nm11)
        ._m12(nm12)
        ._m13(0.0f)
        ._m30(m30())
        ._m31(m31())
        ._m32(m32())
        ._m33(1.0f)
        ._properties(properties & ~(PROPERTY_PERSPECTIVE | PROPERTY_IDENTITY | PROPERTY_TRANSLATION));
    }
    public Matrix4f rotateLocalX(float ang, Matrix4f dest) {
        float sin = JomlMath.sin(ang);
        float cos = JomlMath.cosFromSin(sin, ang);
        float nm02 = sin * m01() + cos * m02();
        float nm12 = sin * m11() + cos * m12();
        float nm22 = sin * m21() + cos * m22();
        float nm32 = sin * m31() + cos * m32();
        return dest
        ._m00(m00())
        ._m01(cos * m01() - sin * m02())
        ._m02(nm02)
        ._m03(m03())
        ._m10(m10())
        ._m11(cos * m11() - sin * m12())
        ._m12(nm12)
        ._m13(m13())
        ._m20(m20())
        ._m21(cos * m21() - sin * m22())
        ._m22(nm22)
        ._m23(m23())
        ._m30(m30())
        ._m31(cos * m31() - sin * m32())
        ._m32(nm32)
        ._m33(m33())
        ._properties(properties & ~(PROPERTY_PERSPECTIVE | PROPERTY_IDENTITY | PROPERTY_TRANSLATION));
    }
    public Matrix4f rotateLocalX(float ang) {
        return rotateLocalX(ang, this);
    }
    public Matrix4f rotateLocalY(float ang, Matrix4f dest) {
        float sin = JomlMath.sin(ang);
        float cos = JomlMath.cosFromSin(sin, ang);
        float nm02 = -sin * m00() + cos * m02();
        float nm12 = -sin * m10() + cos * m12();
        float nm22 = -sin * m20() + cos * m22();
        float nm32 = -sin * m30() + cos * m32();
        return dest
        ._m00(cos * m00() + sin * m02())
        ._m01(m01())
        ._m02(nm02)
        ._m03(m03())
        ._m10(cos * m10() + sin * m12())
        ._m11(m11())
        ._m12(nm12)
        ._m13(m13())
        ._m20(cos * m20() + sin * m22())
        ._m21(m21())
        ._m22(nm22)
        ._m23(m23())
        ._m30(cos * m30() + sin * m32())
        ._m31(m31())
        ._m32(nm32)
        ._m33(m33())
        ._properties(properties & ~(PROPERTY_PERSPECTIVE | PROPERTY_IDENTITY | PROPERTY_TRANSLATION));
    }
    public Matrix4f rotateLocalY(float ang) {
        return rotateLocalY(ang, this);
    }
    public Matrix4f translate(Vector3fc offset) {
        return translate(offset.x(), offset.y(), offset.z());
    }
    public Matrix4f translate(float x, float y, float z) {
        if ((properties & PROPERTY_IDENTITY) != 0)
            return translation(x, y, z);
        return translateGeneric(x, y, z);
    }
    private Matrix4f translateGeneric(float x, float y, float z) {
        return this
        ._m30(JomlMath.fma(m00(), x, JomlMath.fma(m10(), y, JomlMath.fma(m20(), z, m30()))))
        ._m31(JomlMath.fma(m01(), x, JomlMath.fma(m11(), y, JomlMath.fma(m21(), z, m31()))))
        ._m32(JomlMath.fma(m02(), x, JomlMath.fma(m12(), y, JomlMath.fma(m22(), z, m32()))))
        ._m33(JomlMath.fma(m03(), x, JomlMath.fma(m13(), y, JomlMath.fma(m23(), z, m33()))))
        ._properties(properties & ~(PROPERTY_PERSPECTIVE | PROPERTY_IDENTITY));
    }
    public Matrix4f translateLocal(float x, float y, float z, Matrix4f dest) {
        if ((properties & PROPERTY_IDENTITY) != 0)
            return dest.translation(x, y, z);
        return translateLocalGeneric(x, y, z, dest);
    }
    private Matrix4f translateLocalGeneric(float x, float y, float z, Matrix4f dest) {
        float nm00 = m00() + x * m03();
        float nm01 = m01() + y * m03();
        float nm02 = m02() + z * m03();
        float nm10 = m10() + x * m13();
        float nm11 = m11() + y * m13();
        float nm12 = m12() + z * m13();
        float nm20 = m20() + x * m23();
        float nm21 = m21() + y * m23();
        float nm22 = m22() + z * m23();
        float nm30 = m30() + x * m33();
        float nm31 = m31() + y * m33();
        float nm32 = m32() + z * m33();
        return dest
        ._m00(nm00)
        ._m01(nm01)
        ._m02(nm02)
        ._m03(m03())
        ._m10(nm10)
        ._m11(nm11)
        ._m12(nm12)
        ._m13(m13())
        ._m20(nm20)
        ._m21(nm21)
        ._m22(nm22)
        ._m23(m23())
        ._m30(nm30)
        ._m31(nm31)
        ._m32(nm32)
        ._m33(m33())
        ._properties(properties & ~(PROPERTY_PERSPECTIVE | PROPERTY_IDENTITY));
    }
    public Matrix4f translateLocal(float x, float y, float z) {
        return translateLocal(x, y, z, this);
    }
    public Matrix4f ortho(float left, float right, float bottom, float top, float zNear, float zFar, boolean zZeroToOne, Matrix4f dest) {
        if ((properties & PROPERTY_IDENTITY) != 0)
            return dest.setOrtho(left, right, bottom, top, zNear, zFar, zZeroToOne);
        return orthoGeneric(left, right, bottom, top, zNear, zFar, zZeroToOne, dest);
    }
    private Matrix4f orthoGeneric(float left, float right, float bottom, float top, float zNear, float zFar, boolean zZeroToOne, Matrix4f dest) {
        float rm00 = 2.0f / (right - left);
        float rm11 = 2.0f / (top - bottom);
        float rm22 = (zZeroToOne ? 1.0f : 2.0f) / (zNear - zFar);
        float rm30 = (left + right) / (left - right);
        float rm31 = (top + bottom) / (bottom - top);
        float rm32 = (zZeroToOne ? zNear : (zFar + zNear)) / (zNear - zFar);
        dest._m30(m00() * rm30 + m10() * rm31 + m20() * rm32 + m30())
            ._m31(m01() * rm30 + m11() * rm31 + m21() * rm32 + m31())
            ._m32(m02() * rm30 + m12() * rm31 + m22() * rm32 + m32())
            ._m33(m03() * rm30 + m13() * rm31 + m23() * rm32 + m33())
            ._m00(m00() * rm00)
            ._m01(m01() * rm00)
            ._m02(m02() * rm00)
            ._m03(m03() * rm00)
            ._m10(m10() * rm11)
            ._m11(m11() * rm11)
            ._m12(m12() * rm11)
            ._m13(m13() * rm11)
            ._m20(m20() * rm22)
            ._m21(m21() * rm22)
            ._m22(m22() * rm22)
            ._m23(m23() * rm22)
            ._properties(properties & ~(PROPERTY_PERSPECTIVE | PROPERTY_IDENTITY | PROPERTY_TRANSLATION | PROPERTY_ORTHONORMAL));
        return dest;
    }
    public Matrix4f ortho(float left, float right, float bottom, float top, float zNear, float zFar, boolean zZeroToOne) {
        return ortho(left, right, bottom, top, zNear, zFar, zZeroToOne, this);
    }
    public Matrix4f ortho(float left, float right, float bottom, float top, float zNear, float zFar) {
        return ortho(left, right, bottom, top, zNear, zFar, false);
    }
    public Matrix4f setOrtho(float left, float right, float bottom, float top, float zNear, float zFar, boolean zZeroToOne) {
        if ((properties & PROPERTY_IDENTITY) == 0)
            this.identidade();
        this._m00(2.0f / (right - left))
            ._m11(2.0f / (top - bottom))
            ._m22((zZeroToOne ? 1.0f : 2.0f) / (zNear - zFar))
            ._m30((right + left) / (left - right))
            ._m31((top + bottom) / (bottom - top))
            ._m32((zZeroToOne ? zNear : (zFar + zNear)) / (zNear - zFar))
            ._properties(PROPERTY_AFFINE);
        return this;
    }
    public Matrix4f setLookAt(float eyeX, float eyeY, float eyeZ,
                              float centerX, float centerY, float centerZ,
                              float upX, float upY, float upZ) {
        float dirX, dirY, dirZ;
        dirX = eyeX - centerX;
        dirY = eyeY - centerY;
        dirZ = eyeZ - centerZ;
        float invDirLength = JomlMath.invsqrt(dirX * dirX + dirY * dirY + dirZ * dirZ);
        dirX *= invDirLength;
        dirY *= invDirLength;
        dirZ *= invDirLength;
        float leftX, leftY, leftZ;
        leftX = upY * dirZ - upZ * dirY;
        leftY = upZ * dirX - upX * dirZ;
        leftZ = upX * dirY - upY * dirX;
        float invLeftLength = JomlMath.invsqrt(leftX * leftX + leftY * leftY + leftZ * leftZ);
        leftX *= invLeftLength;
        leftY *= invLeftLength;
        leftZ *= invLeftLength;
        float upnX = dirY * leftZ - dirZ * leftY;
        float upnY = dirZ * leftX - dirX * leftZ;
        float upnZ = dirX * leftY - dirY * leftX;
        return this
        ._m00(leftX)
        ._m01(upnX)
        ._m02(dirX)
        ._m03(0.0f)
        ._m10(leftY)
        ._m11(upnY)
        ._m12(dirY)
        ._m13(0.0f)
        ._m20(leftZ)
        ._m21(upnZ)
        ._m22(dirZ)
        ._m23(0.0f)
        ._m30(-(leftX * eyeX + leftY * eyeY + leftZ * eyeZ))
        ._m31(-(upnX * eyeX + upnY * eyeY + upnZ * eyeZ))
        ._m32(-(dirX * eyeX + dirY * eyeY + dirZ * eyeZ))
        ._m33(1.0f)
        ._properties(PROPERTY_AFFINE | PROPERTY_ORTHONORMAL);
    }
    public Matrix4f lookAt(float eyeX, float eyeY, float eyeZ,
                           float centerX, float centerY, float centerZ,
                           float upX, float upY, float upZ, Matrix4f dest) {
        if ((properties & PROPERTY_IDENTITY) != 0)
            return dest.setLookAt(eyeX, eyeY, eyeZ, centerX, centerY, centerZ, upX, upY, upZ);
        else if ((properties & PROPERTY_PERSPECTIVE) != 0)
            return lookAtPerspective(eyeX, eyeY, eyeZ, centerX, centerY, centerZ, upX, upY, upZ, dest);
        return lookAtGeneric(eyeX, eyeY, eyeZ, centerX, centerY, centerZ, upX, upY, upZ, dest);
    }
    private Matrix4f lookAtGeneric(float eyeX, float eyeY, float eyeZ,
                                   float centerX, float centerY, float centerZ,
                                   float upX, float upY, float upZ, Matrix4f dest) {
        float dirX, dirY, dirZ;
        dirX = eyeX - centerX;
        dirY = eyeY - centerY;
        dirZ = eyeZ - centerZ;
        float invDirLength = JomlMath.invsqrt(dirX * dirX + dirY * dirY + dirZ * dirZ);
        dirX *= invDirLength;
        dirY *= invDirLength;
        dirZ *= invDirLength;
        float leftX, leftY, leftZ;
        leftX = upY * dirZ - upZ * dirY;
        leftY = upZ * dirX - upX * dirZ;
        leftZ = upX * dirY - upY * dirX;
        float invLeftLength = JomlMath.invsqrt(leftX * leftX + leftY * leftY + leftZ * leftZ);
        leftX *= invLeftLength;
        leftY *= invLeftLength;
        leftZ *= invLeftLength;
        float upnX = dirY * leftZ - dirZ * leftY;
        float upnY = dirZ * leftX - dirX * leftZ;
        float upnZ = dirX * leftY - dirY * leftX;
        float rm30 = -(leftX * eyeX + leftY * eyeY + leftZ * eyeZ);
        float rm31 = -(upnX * eyeX + upnY * eyeY + upnZ * eyeZ);
        float rm32 = -(dirX * eyeX + dirY * eyeY + dirZ * eyeZ);
        float nm00 = m00() * leftX + m10() * upnX + m20() * dirX;
        float nm01 = m01() * leftX + m11() * upnX + m21() * dirX;
        float nm02 = m02() * leftX + m12() * upnX + m22() * dirX;
        float nm03 = m03() * leftX + m13() * upnX + m23() * dirX;
        float nm10 = m00() * leftY + m10() * upnY + m20() * dirY;
        float nm11 = m01() * leftY + m11() * upnY + m21() * dirY;
        float nm12 = m02() * leftY + m12() * upnY + m22() * dirY;
        float nm13 = m03() * leftY + m13() * upnY + m23() * dirY;
        return dest
        ._m30(m00() * rm30 + m10() * rm31 + m20() * rm32 + m30())
        ._m31(m01() * rm30 + m11() * rm31 + m21() * rm32 + m31())
        ._m32(m02() * rm30 + m12() * rm31 + m22() * rm32 + m32())
        ._m33(m03() * rm30 + m13() * rm31 + m23() * rm32 + m33())
        ._m20(m00() * leftZ + m10() * upnZ + m20() * dirZ)
        ._m21(m01() * leftZ + m11() * upnZ + m21() * dirZ)
        ._m22(m02() * leftZ + m12() * upnZ + m22() * dirZ)
        ._m23(m03() * leftZ + m13() * upnZ + m23() * dirZ)
        ._m00(nm00)
        ._m01(nm01)
        ._m02(nm02)
        ._m03(nm03)
        ._m10(nm10)
        ._m11(nm11)
        ._m12(nm12)
        ._m13(nm13)
        ._properties(properties & ~(PROPERTY_PERSPECTIVE | PROPERTY_IDENTITY | PROPERTY_TRANSLATION));
    }
    public Matrix4f lookAtPerspective(float eyeX, float eyeY, float eyeZ,
            float centerX, float centerY, float centerZ,
            float upX, float upY, float upZ, Matrix4f dest) {
        float dirX, dirY, dirZ;
        dirX = eyeX - centerX;
        dirY = eyeY - centerY;
        dirZ = eyeZ - centerZ;
        float invDirLength = JomlMath.invsqrt(dirX * dirX + dirY * dirY + dirZ * dirZ);
        dirX *= invDirLength;
        dirY *= invDirLength;
        dirZ *= invDirLength;
        float leftX, leftY, leftZ;
        leftX = upY * dirZ - upZ * dirY;
        leftY = upZ * dirX - upX * dirZ;
        leftZ = upX * dirY - upY * dirX;
        float invLeftLength = JomlMath.invsqrt(leftX * leftX + leftY * leftY + leftZ * leftZ);
        leftX *= invLeftLength;
        leftY *= invLeftLength;
        leftZ *= invLeftLength;
        float upnX = dirY * leftZ - dirZ * leftY;
        float upnY = dirZ * leftX - dirX * leftZ;
        float upnZ = dirX * leftY - dirY * leftX;
        float rm30 = -(leftX * eyeX + leftY * eyeY + leftZ * eyeZ);
        float rm31 = -(upnX * eyeX + upnY * eyeY + upnZ * eyeZ);
        float rm32 = -(dirX * eyeX + dirY * eyeY + dirZ * eyeZ);
        float nm10 = m00() * leftY;
        float nm20 = m00() * leftZ;
        float nm21 = m11() * upnZ;
        float nm30 = m00() * rm30;
        float nm31 = m11() * rm31;
        float nm32 = m22() * rm32 + m32();
        float nm33 = m23() * rm32;
        return dest
        ._m00(m00() * leftX)
        ._m01(m11() * upnX)
        ._m02(m22() * dirX)
        ._m03(m23() * dirX)
        ._m10(nm10)
        ._m11(m11() * upnY)
        ._m12(m22() * dirY)
        ._m13(m23() * dirY)
        ._m20(nm20)
        ._m21(nm21)
        ._m22(m22() * dirZ)
        ._m23(m23() * dirZ)
        ._m30(nm30)
        ._m31(nm31)
        ._m32(nm32)
        ._m33(nm33)
        ._properties(PROPERTY_UNKNOWN);
    }
    public Matrix4f lookAt(float eyeX, float eyeY, float eyeZ,
                           float centerX, float centerY, float centerZ,
                           float upX, float upY, float upZ) {
        return lookAt(eyeX, eyeY, eyeZ, centerX, centerY, centerZ, upX, upY, upZ, this);
    }
    public Matrix4f perspective(float fovy, float aspect, float zNear, float zFar, boolean zZeroToOne, Matrix4f dest) {
        if ((properties & PROPERTY_IDENTITY) != 0)
            return dest.setPerspective(fovy, aspect, zNear, zFar, zZeroToOne);
        return perspectiveGeneric(fovy, aspect, zNear, zFar, zZeroToOne, dest);
    }
    private Matrix4f perspectiveGeneric(float fovy, float aspect, float zNear, float zFar, boolean zZeroToOne, Matrix4f dest) {
        float h = JomlMath.tan(fovy * 0.5f);
        float rm00 = 1.0f / (h * aspect);
        float rm11 = 1.0f / h;
        float rm22;
        float rm32;
        boolean farInf = zFar > 0 && Float.isInfinite(zFar);
        boolean nearInf = zNear > 0 && Float.isInfinite(zNear);
        if (farInf) {
            float e = 1E-6f;
            rm22 = e - 1.0f;
            rm32 = (e - (zZeroToOne ? 1.0f : 2.0f)) * zNear;
        } else if (nearInf) {
            float e = 1E-6f;
            rm22 = (zZeroToOne ? 0.0f : 1.0f) - e;
            rm32 = ((zZeroToOne ? 1.0f : 2.0f) - e) * zFar;
        } else {
            rm22 = (zZeroToOne ? zFar : zFar + zNear) / (zNear - zFar);
            rm32 = (zZeroToOne ? zFar : zFar + zFar) * zNear / (zNear - zFar);
        }
        float nm20 = m20() * rm22 - m30();
        float nm21 = m21() * rm22 - m31();
        float nm22 = m22() * rm22 - m32();
        float nm23 = m23() * rm22 - m33();
        dest._m00(m00() * rm00)
            ._m01(m01() * rm00)
            ._m02(m02() * rm00)
            ._m03(m03() * rm00)
            ._m10(m10() * rm11)
            ._m11(m11() * rm11)
            ._m12(m12() * rm11)
            ._m13(m13() * rm11)
            ._m30(m20() * rm32)
            ._m31(m21() * rm32)
            ._m32(m22() * rm32)
            ._m33(m23() * rm32)
            ._m20(nm20)
            ._m21(nm21)
            ._m22(nm22)
            ._m23(nm23)
            ._properties(properties & ~(PROPERTY_AFFINE | PROPERTY_IDENTITY | PROPERTY_TRANSLATION | PROPERTY_ORTHONORMAL));
        return dest;
    }
    public Matrix4f perspective(float fovy, float aspect, float zNear, float zFar, Matrix4f dest) {
        return perspective(fovy, aspect, zNear, zFar, false, dest);
    }
    public Matrix4f perspective(float fovy, float aspect, float zNear, float zFar) {
        return perspective(fovy, aspect, zNear, zFar, this);
    }
    public Matrix4f setPerspective(float fovy, float aspect, float zNear, float zFar, boolean zZeroToOne) {
        this.zeros();
        float h = JomlMath.tan(fovy * 0.5f);
        this._m00(1.0f / (h * aspect))
            ._m11(1.0f / h);
        boolean farInf = zFar > 0 && Float.isInfinite(zFar);
        boolean nearInf = zNear > 0 && Float.isInfinite(zNear);
        if (farInf) {
            float e = 1E-6f;
            this._m22(e - 1.0f)
                ._m32((e - (zZeroToOne ? 1.0f : 2.0f)) * zNear);
        } else if (nearInf) {
            float e = 1E-6f;
            this._m22((zZeroToOne ? 0.0f : 1.0f) - e)
                ._m32(((zZeroToOne ? 1.0f : 2.0f) - e) * zFar);
        } else {
            this._m22((zZeroToOne ? zFar : zFar + zNear) / (zNear - zFar))
                ._m32((zZeroToOne ? zFar : zFar + zFar) * zNear / (zNear - zFar));
        }
        return this
        ._m23(-1.0f)
        ._properties(PROPERTY_PERSPECTIVE);
    }
    public Matrix4f rotate(Quaternionfc quat, Matrix4f dest) {
        if ((properties & PROPERTY_IDENTITY) != 0)
            return dest.rotation(quat);
        else if ((properties & PROPERTY_TRANSLATION) != 0)
            return rotateTranslation(quat, dest);
        else if ((properties & PROPERTY_AFFINE) != 0)
            return rotateAffine(quat, dest);
        return rotateGeneric(quat, dest);
    }
    private Matrix4f rotateGeneric(Quaternionfc quat, Matrix4f dest) {
        float w2 = quat.w() * quat.w(), x2 = quat.x() * quat.x();
        float y2 = quat.y() * quat.y(), z2 = quat.z() * quat.z();
        float zw = quat.z() * quat.w(), dzw = zw + zw, xy = quat.x() * quat.y(), dxy = xy + xy;
        float xz = quat.x() * quat.z(), dxz = xz + xz, yw = quat.y() * quat.w(), dyw = yw + yw;
        float yz = quat.y() * quat.z(), dyz = yz + yz, xw = quat.x() * quat.w(), dxw = xw + xw;
        float rm00 = w2 + x2 - z2 - y2;
        float rm01 = dxy + dzw;
        float rm02 = dxz - dyw;
        float rm10 = -dzw + dxy;
        float rm11 = y2 - z2 + w2 - x2;
        float rm12 = dyz + dxw;
        float rm20 = dyw + dxz;
        float rm21 = dyz - dxw;
        float rm22 = z2 - y2 - x2 + w2;
        float nm00 = JomlMath.fma(m00(), rm00, JomlMath.fma(m10(), rm01, m20() * rm02));
        float nm01 = JomlMath.fma(m01(), rm00, JomlMath.fma(m11(), rm01, m21() * rm02));
        float nm02 = JomlMath.fma(m02(), rm00, JomlMath.fma(m12(), rm01, m22() * rm02));
        float nm03 = JomlMath.fma(m03(), rm00, JomlMath.fma(m13(), rm01, m23() * rm02));
        float nm10 = JomlMath.fma(m00(), rm10, JomlMath.fma(m10(), rm11, m20() * rm12));
        float nm11 = JomlMath.fma(m01(), rm10, JomlMath.fma(m11(), rm11, m21() * rm12));
        float nm12 = JomlMath.fma(m02(), rm10, JomlMath.fma(m12(), rm11, m22() * rm12));
        float nm13 = JomlMath.fma(m03(), rm10, JomlMath.fma(m13(), rm11, m23() * rm12));
        return dest
        ._m20(JomlMath.fma(m00(), rm20, JomlMath.fma(m10(), rm21, m20() * rm22)))
        ._m21(JomlMath.fma(m01(), rm20, JomlMath.fma(m11(), rm21, m21() * rm22)))
        ._m22(JomlMath.fma(m02(), rm20, JomlMath.fma(m12(), rm21, m22() * rm22)))
        ._m23(JomlMath.fma(m03(), rm20, JomlMath.fma(m13(), rm21, m23() * rm22)))
        ._m00(nm00)
        ._m01(nm01)
        ._m02(nm02)
        ._m03(nm03)
        ._m10(nm10)
        ._m11(nm11)
        ._m12(nm12)
        ._m13(nm13)
        ._m30(m30())
        ._m31(m31())
        ._m32(m32())
        ._m33(m33())
        ._properties(properties & ~(PROPERTY_PERSPECTIVE | PROPERTY_IDENTITY | PROPERTY_TRANSLATION));
    }
    public Matrix4f rotate(Quaternionfc quat) {
        return rotate(quat, this);
    }
    public Matrix4f rotateAffine(Quaternionfc quat, Matrix4f dest) {
        float w2 = quat.w() * quat.w(), x2 = quat.x() * quat.x();
        float y2 = quat.y() * quat.y(), z2 = quat.z() * quat.z();
        float zw = quat.z() * quat.w(), dzw = zw + zw, xy = quat.x() * quat.y(), dxy = xy + xy;
        float xz = quat.x() * quat.z(), dxz = xz + xz, yw = quat.y() * quat.w(), dyw = yw + yw;
        float yz = quat.y() * quat.z(), dyz = yz + yz, xw = quat.x() * quat.w(), dxw = xw + xw;
        float rm00 = w2 + x2 - z2 - y2;
        float rm01 = dxy + dzw;
        float rm02 = dxz - dyw;
        float rm10 = -dzw + dxy;
        float rm11 = y2 - z2 + w2 - x2;
        float rm12 = dyz + dxw;
        float rm20 = dyw + dxz;
        float rm21 = dyz - dxw;
        float rm22 = z2 - y2 - x2 + w2;
        float nm00 = m00() * rm00 + m10() * rm01 + m20() * rm02;
        float nm01 = m01() * rm00 + m11() * rm01 + m21() * rm02;
        float nm02 = m02() * rm00 + m12() * rm01 + m22() * rm02;
        float nm10 = m00() * rm10 + m10() * rm11 + m20() * rm12;
        float nm11 = m01() * rm10 + m11() * rm11 + m21() * rm12;
        float nm12 = m02() * rm10 + m12() * rm11 + m22() * rm12;
        return dest
        ._m20(m00() * rm20 + m10() * rm21 + m20() * rm22)
        ._m21(m01() * rm20 + m11() * rm21 + m21() * rm22)
        ._m22(m02() * rm20 + m12() * rm21 + m22() * rm22)
        ._m23(0.0f)
        ._m00(nm00)
        ._m01(nm01)
        ._m02(nm02)
        ._m03(0.0f)
        ._m10(nm10)
        ._m11(nm11)
        ._m12(nm12)
        ._m13(0.0f)
        ._m30(m30())
        ._m31(m31())
        ._m32(m32())
        ._m33(m33())
        ._properties(properties & ~(PROPERTY_PERSPECTIVE | PROPERTY_IDENTITY | PROPERTY_TRANSLATION));
    }
    public Matrix4f rotateTranslation(Quaternionfc quat, Matrix4f dest) {
        float w2 = quat.w() * quat.w(), x2 = quat.x() * quat.x();
        float y2 = quat.y() * quat.y(), z2 = quat.z() * quat.z();
        float zw = quat.z() * quat.w(), dzw = zw + zw, xy = quat.x() * quat.y(), dxy = xy + xy;
        float xz = quat.x() * quat.z(), dxz = xz + xz, yw = quat.y() * quat.w(), dyw = yw + yw;
        float yz = quat.y() * quat.z(), dyz = yz + yz, xw = quat.x() * quat.w(), dxw = xw + xw;
        float rm00 = w2 + x2 - z2 - y2;
        float rm01 = dxy + dzw;
        float rm02 = dxz - dyw;
        float rm10 = -dzw + dxy;
        float rm11 = y2 - z2 + w2 - x2;
        float rm12 = dyz + dxw;
        float rm20 = dyw + dxz;
        float rm21 = dyz - dxw;
        float rm22 = z2 - y2 - x2 + w2;
        return dest
        ._m20(rm20)
        ._m21(rm21)
        ._m22(rm22)
        ._m23(0.0f)
        ._m00(rm00)
        ._m01(rm01)
        ._m02(rm02)
        ._m03(0.0f)
        ._m10(rm10)
        ._m11(rm11)
        ._m12(rm12)
        ._m13(0.0f)
        ._m30(m30())
        ._m31(m31())
        ._m32(m32())
        ._m33(m33())
        ._properties(properties & ~(PROPERTY_PERSPECTIVE | PROPERTY_IDENTITY | PROPERTY_TRANSLATION));
    }
    public Vector3f getColumn(int column, Vector3f dest) {
        switch (column) {
        case 0:
            return dest.set(m00(), m01(), m02());
        case 1:
            return dest.set(m10(), m11(), m12());
        case 2:
            return dest.set(m20(), m21(), m22());
        case 3:
            return dest.set(m30(), m31(), m32());
        default:
            throw new IndexOutOfBoundsException();
        }
    }
    public float getRowColumn(int row, int column) {
        return this.valor(column, row);
    }
    public Matrix4f setRowColumn(int row, int column, float value) {
        return this.guarda(column, row, value)._properties(PROPERTY_UNKNOWN);
    }
    public Matrix3f normal(Matrix3f dest) {
        if ((properties & PROPERTY_ORTHONORMAL) != 0)
            return normalOrthonormal(dest);
        return normalGeneric(dest);
    }
    private Matrix3f normalOrthonormal(Matrix3f dest) {
        dest.set(this);
        return dest;
    }
    private Matrix3f normalGeneric(Matrix3f dest) {
        float det = (m00() * m11() - (m01() * m10())) * m22()
                  + (m02() * m10() - (m00() * m12())) * m21()
                  + (m01() * m12() - (m02() * m11())) * m20();
        float s = 1.0f / det;
        return dest._m00((m11() * m22() - m21() * m12()) * s)
                   ._m01((m20() * m12() - m10() * m22()) * s)
                   ._m02((m10() * m21() - m20() * m11()) * s)
                   ._m10((m21() * m02() - m01() * m22()) * s)
                   ._m11((m00() * m22() - m20() * m02()) * s)
                   ._m12((m20() * m01() - m00() * m21()) * s)
                   ._m20((m01() * m12() - m02() * m11()) * s)
                   ._m21((m02() * m10() - m00() * m12()) * s)
                   ._m22((m00() * m11() - m01() * m10()) * s);
    }
    public int hashCode() {
        final int prime = 31;
        int result = 1;
        result = prime * result + Float.floatToIntBits(m00());
        result = prime * result + Float.floatToIntBits(m01());
        result = prime * result + Float.floatToIntBits(m02());
        result = prime * result + Float.floatToIntBits(m03());
        result = prime * result + Float.floatToIntBits(m10());
        result = prime * result + Float.floatToIntBits(m11());
        result = prime * result + Float.floatToIntBits(m12());
        result = prime * result + Float.floatToIntBits(m13());
        result = prime * result + Float.floatToIntBits(m20());
        result = prime * result + Float.floatToIntBits(m21());
        result = prime * result + Float.floatToIntBits(m22());
        result = prime * result + Float.floatToIntBits(m23());
        result = prime * result + Float.floatToIntBits(m30());
        result = prime * result + Float.floatToIntBits(m31());
        result = prime * result + Float.floatToIntBits(m32());
        result = prime * result + Float.floatToIntBits(m33());
        return result;
    }
    public boolean equals(Object obj) {
        if (this == obj)
            return true;
        if (obj == null)
            return false;
        if (!(obj instanceof Matrix4f))
            return false;
        Matrix4f other = (Matrix4f) obj;
        if (Float.floatToIntBits(m00()) != Float.floatToIntBits(other.m00()))
            return false;
        if (Float.floatToIntBits(m01()) != Float.floatToIntBits(other.m01()))
            return false;
        if (Float.floatToIntBits(m02()) != Float.floatToIntBits(other.m02()))
            return false;
        if (Float.floatToIntBits(m03()) != Float.floatToIntBits(other.m03()))
            return false;
        if (Float.floatToIntBits(m10()) != Float.floatToIntBits(other.m10()))
            return false;
        if (Float.floatToIntBits(m11()) != Float.floatToIntBits(other.m11()))
            return false;
        if (Float.floatToIntBits(m12()) != Float.floatToIntBits(other.m12()))
            return false;
        if (Float.floatToIntBits(m13()) != Float.floatToIntBits(other.m13()))
            return false;
        if (Float.floatToIntBits(m20()) != Float.floatToIntBits(other.m20()))
            return false;
        if (Float.floatToIntBits(m21()) != Float.floatToIntBits(other.m21()))
            return false;
        if (Float.floatToIntBits(m22()) != Float.floatToIntBits(other.m22()))
            return false;
        if (Float.floatToIntBits(m23()) != Float.floatToIntBits(other.m23()))
            return false;
        if (Float.floatToIntBits(m30()) != Float.floatToIntBits(other.m30()))
            return false;
        if (Float.floatToIntBits(m31()) != Float.floatToIntBits(other.m31()))
            return false;
        if (Float.floatToIntBits(m32()) != Float.floatToIntBits(other.m32()))
            return false;
        if (Float.floatToIntBits(m33()) != Float.floatToIntBits(other.m33()))
            return false;
        return true;
    }
    public Matrix4f lerp(Matrix4fc other, float t) {
        return lerp(other, t, this);
    }
    public Matrix4f lerp(Matrix4fc other, float t, Matrix4f dest) {
        dest._m00(JomlMath.fma(other.m00() - m00(), t, m00()))
            ._m01(JomlMath.fma(other.m01() - m01(), t, m01()))
            ._m02(JomlMath.fma(other.m02() - m02(), t, m02()))
            ._m03(JomlMath.fma(other.m03() - m03(), t, m03()))
            ._m10(JomlMath.fma(other.m10() - m10(), t, m10()))
            ._m11(JomlMath.fma(other.m11() - m11(), t, m11()))
            ._m12(JomlMath.fma(other.m12() - m12(), t, m12()))
            ._m13(JomlMath.fma(other.m13() - m13(), t, m13()))
            ._m20(JomlMath.fma(other.m20() - m20(), t, m20()))
            ._m21(JomlMath.fma(other.m21() - m21(), t, m21()))
            ._m22(JomlMath.fma(other.m22() - m22(), t, m22()))
            ._m23(JomlMath.fma(other.m23() - m23(), t, m23()))
            ._m30(JomlMath.fma(other.m30() - m30(), t, m30()))
            ._m31(JomlMath.fma(other.m31() - m31(), t, m31()))
            ._m32(JomlMath.fma(other.m32() - m32(), t, m32()))
            ._m33(JomlMath.fma(other.m33() - m33(), t, m33()))
            ._properties(properties & other.properties());
        return dest;
    }
    public boolean isFinite() {
        return JomlMath.isFinite(m00()) && JomlMath.isFinite(m01()) && JomlMath.isFinite(m02()) && JomlMath.isFinite(m03()) &&
               JomlMath.isFinite(m10()) && JomlMath.isFinite(m11()) && JomlMath.isFinite(m12()) && JomlMath.isFinite(m13()) &&
               JomlMath.isFinite(m20()) && JomlMath.isFinite(m21()) && JomlMath.isFinite(m22()) && JomlMath.isFinite(m23()) &&
               JomlMath.isFinite(m30()) && JomlMath.isFinite(m31()) && JomlMath.isFinite(m32()) && JomlMath.isFinite(m33());
    }
}

public interface Vector3fc {
    float x();
    float y();
    float z();
    Vector3f sub(Vector3fc v, Vector3f dest);
    Vector3f sub(float x, float y, float z, Vector3f dest);
    Vector3f add(Vector3fc v, Vector3f dest);
    Vector3f add(float x, float y, float z, Vector3f dest);
    Vector3f fma(float a, Vector3fc b, Vector3f dest);
    Vector3f mul(Vector3fc v, Vector3f dest);
    Vector3f div(Vector3fc v, Vector3f dest);
    Vector3f mulProject(Matrix4fc mat, Vector3f dest);
    Vector3f mulProjectTranslation(Matrix4fc mat, Vector3f dest);
    Vector3f mulProjectAffine(Matrix4fc mat, Vector3f dest);
    Vector3f mulProjectGeneric(Matrix4fc mat, Vector3f dest);
    Vector3f mul(Matrix3fc mat, Vector3f dest);
    Vector3f mulTranspose(Matrix3fc mat, Vector3f dest);
    Vector3f mulPositionGeneric(Matrix4fc mat, Vector3f dest);
    Vector3f mulPositionTranslation(Matrix4fc mat, Vector3f dest);
    Vector3f mulDirection(Matrix4fc mat, Vector3f dest);
    Vector3f mul(float scalar, Vector3f dest);
    Vector3f mul(float x, float y, float z, Vector3f dest);
    Vector3f div(float scalar, Vector3f dest);
    Vector3f rotateX(float angle, Vector3f dest);
    Vector3f rotateY(float angle, Vector3f dest);
    Vector3f rotateZ(float angle, Vector3f dest);
    float lengthSquared();
    float length();
    Vector3f normalize(Vector3f dest);
    Vector3f normalize(float length, Vector3f dest);
    Vector3f cross(Vector3fc v, Vector3f dest);
    float distance(Vector3fc v);
    float distanceSquared(Vector3fc v);
    float dot(Vector3fc v);
    float angleCos(Vector3fc v);
    float angle(Vector3fc v);
    Vector3f min(Vector3fc v, Vector3f dest);
    Vector3f max(Vector3fc v, Vector3f dest);
    Vector3f negate(Vector3f dest);
    Vector3f absolute(Vector3f dest);
    Vector3f lerp(Vector3fc other, float t, Vector3f dest);
    float get(int component);
    boolean isFinite();
}

public interface Vector4fc {
    float x();
    float y();
    float z();
    float w();
    Vector4f add(float x, float y, float z, float w, Vector4f dest);
    Vector4f mul(Matrix4fc mat, Vector4f dest);
    Vector4f mulGeneric(Matrix4fc mat, Vector4f dest);
    Vector4f mulTranslation(Matrix4fc mat, Vector4f dest);
    Vector4f mulAffine(Matrix4fc mat, Vector4f dest);
    Vector4f mul(float scalar, Vector4f dest);
}

public interface Quaternionfc {
    float x();
    float y();
    float z();
    float w();
    Quaternionf normalize(Quaternionf dest);
    float dot(Quaternionfc otherQuat);
    Quaternionf mul(Quaternionfc q, Quaternionf dest);
    Quaternionf mul(float f, Quaternionf dest);
    Quaternionf premul(Quaternionfc q, Quaternionf dest);
    Vector3f transform(Vector3f vec);
    Vector3f transform(Vector3fc vec, Vector3f dest);
    Vector3f transform(float x, float y, float z, Vector3f dest);
    Quaternionf invert(Quaternionf dest);
    Quaternionf conjugate(Quaternionf dest);
    Vector3f getEulerAnglesXYZ(Vector3f eulerAngles);
    Vector3f getEulerAnglesZYX(Vector3f eulerAngles);
    float lengthSquared();
    Quaternionf slerp(Quaternionfc target, float alpha, Quaternionf dest);
    Quaternionf rotateX(float angle, Quaternionf dest);
    Quaternionf rotateY(float angle, Quaternionf dest);
    Quaternionf rotateZ(float angle, Quaternionf dest);
    Quaternionf rotateAxis(float angle, float axisX, float axisY, float axisZ, Quaternionf dest);
}

public interface Matrix3fc {
    float m00();
    float m01();
    float m02();
    float m10();
    float m11();
    float m12();
    float m20();
    float m21();
    float m22();
    Matrix3f mul(Matrix3fc right, Matrix3f dest);
    float determinant();
    Matrix3f invert(Matrix3f dest);
    Matrix3f transpose(Matrix3f dest);
    Matrix3f scale(float x, float y, float z, Matrix3f dest);
    Vector3f transform(Vector3f v);
    Vector3f transformTranspose(Vector3f v);
    Matrix3f rotateX(float ang, Matrix3f dest);
    Matrix3f rotateY(float ang, Matrix3f dest);
    Matrix3f rotateZ(float ang, Matrix3f dest);
    Matrix3f normal(Matrix3f dest);
}

public interface Matrix4fc {
    int PLANE_NX = 0;
    int PLANE_PX = 1;
    int PLANE_NY = 2;
    int PLANE_PY = 3;
    int PLANE_NZ = 4;
    int PLANE_PZ = 5;
    int CORNER_NXNYNZ = 0;
    int CORNER_PXNYNZ = 1;
    int CORNER_PXPYNZ = 2;
    int CORNER_NXPYNZ = 3;
    int CORNER_PXNYPZ = 4;
    int CORNER_NXNYPZ = 5;
    int CORNER_NXPYPZ = 6;
    int CORNER_PXPYPZ = 7;
    byte PROPERTY_UNKNOWN = 0;
    byte PROPERTY_PERSPECTIVE = 1<<0;
    byte PROPERTY_AFFINE = 1<<1;
    byte PROPERTY_IDENTITY = 1<<2;
    byte PROPERTY_TRANSLATION = 1<<3;
    byte PROPERTY_ORTHONORMAL = 1<<4;
    int properties();
    float m00();
    float m01();
    float m02();
    float m03();
    float m10();
    float m11();
    float m12();
    float m13();
    float m20();
    float m21();
    float m22();
    float m23();
    float m30();
    float m31();
    float m32();
    float m33();
    Matrix4f mul(Matrix4fc right, Matrix4f dest);
    Matrix4f mul0(Matrix4fc right, Matrix4f dest);
    Matrix4f mulLocal(Matrix4fc left, Matrix4f dest);
    Matrix4f mulLocalAffine(Matrix4fc left, Matrix4f dest);
    Matrix4f mulPerspectiveAffine(Matrix4fc view, Matrix4f dest);
    Matrix4f mulAffineR(Matrix4fc right, Matrix4f dest);
    Matrix4f mulAffine(Matrix4fc right, Matrix4f dest);
    Matrix4f mulTranslationAffine(Matrix4fc right, Matrix4f dest);
    float determinant();
    float determinant3x3();
    float determinantAffine();
    Matrix4f invert(Matrix4f dest);
    Matrix4f invertPerspective(Matrix4f dest);
    Matrix4f invertAffine(Matrix4f dest);
    Matrix4f transpose(Matrix4f dest);
    Vector3f getTranslation(Vector3f dest);
    Vector3f getScale(Vector3f dest);
    Quaternionf getUnnormalizedRotation(Quaternionf dest);
    Quaternionf getNormalizedRotation(Quaternionf dest);
    float[] get(float[] arr);
    Vector4f transform(Vector4f v);
    Vector3f transformProject(Vector3fc v, Vector3f dest);
    Vector3f transformProject(float x, float y, float z, Vector3f dest);
    Vector3f transformPosition(Vector3f v);
    Vector3f transformPosition(float x, float y, float z, Vector3f dest);
    Vector3f transformDirection(Vector3f v);
    Vector3f transformDirection(float x, float y, float z, Vector3f dest);
    Matrix4f scale(float x, float y, float z, Matrix4f dest);
    Matrix4f scaleLocal(float x, float y, float z, Matrix4f dest);
    Matrix4f rotateX(float ang, Matrix4f dest);
    Matrix4f rotateY(float ang, Matrix4f dest);
    Matrix4f rotateZ(float ang, Matrix4f dest);
    Matrix4f rotateTowardsXY(float dirX, float dirY, Matrix4f dest);
    Matrix4f rotateXYZ(float angleX, float angleY, float angleZ, Matrix4f dest);
    Matrix4f rotateAffineXYZ(float angleX, float angleY, float angleZ, Matrix4f dest);
    Matrix4f rotateZYX(float angleZ, float angleY, float angleX, Matrix4f dest);
    Matrix4f rotateAffineZYX(float angleZ, float angleY, float angleX, Matrix4f dest);
    Matrix4f rotate(float ang, float x, float y, float z, Matrix4f dest);
    Matrix4f rotateTranslation(float ang, float x, float y, float z, Matrix4f dest);
    Matrix4f rotateAffine(float ang, float x, float y, float z, Matrix4f dest);
    Matrix4f rotateLocalX(float ang, Matrix4f dest);
    Matrix4f rotateLocalY(float ang, Matrix4f dest);
    Matrix4f translateLocal(float x, float y, float z, Matrix4f dest);
    Matrix4f ortho(float left, float right, float bottom, float top, float zNear, float zFar, boolean zZeroToOne, Matrix4f dest);
    Matrix4f lookAt(float eyeX, float eyeY, float eyeZ, float centerX, float centerY, float centerZ, float upX, float upY, float upZ, Matrix4f dest);
    Matrix4f lookAtPerspective(float eyeX, float eyeY, float eyeZ, float centerX, float centerY, float centerZ, float upX, float upY, float upZ, Matrix4f dest);
    Matrix4f perspective(float fovy, float aspect, float zNear, float zFar, boolean zZeroToOne, Matrix4f dest);
    Matrix4f perspective(float fovy, float aspect, float zNear, float zFar, Matrix4f dest);
    Matrix4f rotate(Quaternionfc quat, Matrix4f dest);
    Matrix4f rotateAffine(Quaternionfc quat, Matrix4f dest);
    Matrix4f rotateTranslation(Quaternionfc quat, Matrix4f dest);
    Vector3f getColumn(int column, Vector3f dest);
    float getRowColumn(int row, int column);
    Matrix3f normal(Matrix3f dest);
    Matrix4f lerp(Matrix4fc other, float t, Matrix4f dest);
    boolean isFinite();
}

class JomlMath {
    static final float PI_f = (float) Math.PI;
    static final float PI_TIMES_2_f = PI_f * 2.0f;
    static final float PI_OVER_2_f = (float) (Math.PI * 0.5);
    static float sin(float rad) {
        return (float) Math.sin(rad);
    }
    static float cosFromSin(float sin, float angle) {
        float cos = sqrt(1.0f - sin * sin);
        float a = angle + PI_OVER_2_f;
        float b = a - (int)(a / PI_TIMES_2_f) * PI_TIMES_2_f;
        if (b < 0.0)
            b = PI_TIMES_2_f + b;
        if (b >= PI_f)
            return -cos;
        return cos;
    }
    static float sqrt(float r) {
        return (float) Math.sqrt(r);
    }
    static float invsqrt(float r) {
        return 1.0f / (float) Math.sqrt(r);
    }
    static float tan(float r) {
        return (float) Math.tan(r);
    }
    static float acos(float r) {
        return (float) Math.acos(r);
    }
    static float asin(float r) {
        return (float) Math.asin(r);
    }
    static float safeAsin(float r) {
        return r <= -1.0f ? -PI_OVER_2_f : r >= 1.0f ? PI_OVER_2_f : asin(r);
    }
    static float atan2(float y, float x) {
        return (float) Math.atan2(y, x);
    }
    static float abs(float r) {
        return Math.abs(r);
    }
    static boolean absEqualsOne(float r) {
        return r == 1.0f || r == -1.0f;
    }
    static boolean isFinite(float f) {
        return abs(f) <= Float.MAX_VALUE;
    }
    static float fma(float a, float b, float c) {
        return a * b + c;
    }
}

package salvo.aws

data class ProfileCredentials(
    val profile: String = "default",
    val path: String = "~/.aws/credentials",
)

object __Codec_ProfileCredentials_ : salvo.WireCodec<ProfileCredentials> {
    override fun enc(v: ProfileCredentials, out: salvo.WireOut) {
        salvo.StrCodec.enc(v.profile, out)
        salvo.StrCodec.enc(v.path, out)
    }
    override fun dec(inp: salvo.WireIn): ProfileCredentials = ProfileCredentials(salvo.StrCodec.dec(inp), salvo.StrCodec.dec(inp))
}

fun ProfileCredentials_to_str(value: ProfileCredentials): String {
    val out: salvo.platform.std.core.string.MutStr = salvo.std.core.string.Str_Mut_new(mutableListOf<String>("ProfileCredentials {"))
    salvo.std.core.string.Str_append_platform_(out, " ")
    salvo.std.core.string.Str_append_platform_(out, "profile: ${value.profile}")
    salvo.std.core.string.Str_append_platform_(out, ", ")
    salvo.std.core.string.Str_append_platform_(out, "path: ${value.path}")
    salvo.std.core.string.Str_append_platform_(out, " }")
    return out.toString()
}

class EnvironmentCredentials

object __Codec_EnvironmentCredentials_ : salvo.WireCodec<EnvironmentCredentials> {
    override fun enc(v: EnvironmentCredentials, out: salvo.WireOut) {
    }
    override fun dec(inp: salvo.WireIn): EnvironmentCredentials = EnvironmentCredentials()
}

class DefaultChain

object __Codec_DefaultChain_ : salvo.WireCodec<DefaultChain> {
    override fun enc(v: DefaultChain, out: salvo.WireOut) {
    }
    override fun dec(inp: salvo.WireIn): DefaultChain = DefaultChain()
}


sealed interface Credentials {
    val value: Any?
    data class ProfileCredentials(override val value: salvo.aws.ProfileCredentials) : Credentials
    data class EnvironmentCredentials(override val value: salvo.aws.EnvironmentCredentials) : Credentials
    data class DefaultChain(override val value: salvo.aws.DefaultChain) : Credentials
}

// Factories for the host: one per arm of the union [platform-factory].
object Credentialss {
    fun profileCredentials(value: ProfileCredentials): Credentials = Credentials.ProfileCredentials(value)
    fun environmentCredentials(value: EnvironmentCredentials): Credentials = Credentials.EnvironmentCredentials(value)
    fun defaultChain(value: DefaultChain): Credentials = Credentials.DefaultChain(value)
}

data class Region(
    val code: String,
)

object __Codec_Region_ : salvo.WireCodec<Region> {
    override fun enc(v: Region, out: salvo.WireOut) {
        salvo.StrCodec.enc(v.code, out)
    }
    override fun dec(inp: salvo.WireIn): Region = Region(salvo.StrCodec.dec(inp))
}

data class AwsConfig(
    val credentials: Credentials = Credentials.DefaultChain(DefaultChain()),
    val region: Region,
    val endpoint: String? = null,
)

object __Codec_AwsConfig_ : salvo.WireCodec<AwsConfig> {
    override fun enc(v: AwsConfig, out: salvo.WireOut) {
        salvo.unions.salvo_aws_CredentialsCodec().enc(v.credentials, out)
        __Codec_Region_.enc(v.region, out)
        salvo.OptCodec(salvo.StrCodec).enc(v.endpoint, out)
    }
    override fun dec(inp: salvo.WireIn): AwsConfig = AwsConfig(salvo.unions.salvo_aws_CredentialsCodec().dec(inp), __Codec_Region_.dec(inp), salvo.OptCodec(salvo.StrCodec).dec(inp))
}

data class AwsError(
    val code: String,
    val message: String,
)

object __Codec_AwsError_ : salvo.WireCodec<AwsError> {
    override fun enc(v: AwsError, out: salvo.WireOut) {
        salvo.StrCodec.enc(v.code, out)
        salvo.StrCodec.enc(v.message, out)
    }
    override fun dec(inp: salvo.WireIn): AwsError = AwsError(salvo.StrCodec.dec(inp), salvo.StrCodec.dec(inp))
}


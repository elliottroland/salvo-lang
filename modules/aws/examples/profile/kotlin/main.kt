package salvo.main

fun main() {
    val __use__1_: salvo.std.core.console.__Platform_StdConsole_ = salvo.std.core.console.__Platform_StdConsole_()
    val __handle__2_: salvo.std.core.console.Console = __use__1_
    val creds: salvo.aws.ProfileCredentials = salvo.aws.ProfileCredentials(profile = "default", path = "~/.aws/credentials")
    salvo.std.core.console.Str_println(__handle__2_, "profile: ${creds.profile}")
    salvo.std.core.console.Str_println(__handle__2_, "path:    ${creds.path}")
    val staging: salvo.aws.ProfileCredentials = salvo.aws.ProfileCredentials(profile = "staging", path = "/etc/aws/credentials")
    salvo.std.core.console.Str_println(__handle__2_, "${salvo.aws.ProfileCredentials_to_str(staging)}")
}


/* anvl-native-launcher/1: no guest code loads into the compiler or launcher. */
#define WIN32_LEAN_AND_MEAN
#define _WIN32_WINNT 0x0A00
#include <winsock2.h>
#include <windows.h>
#include <userenv.h>
#include <aclapi.h>
#include <stdint.h>
#include <stdio.h>
#include <wchar.h>

struct relay { SOCKET socket; HANDLE pipe; int to_parent; volatile LONG failed; };
static SOCKET control = INVALID_SOCKET;
static DWORD phase;
static wchar_t profile_name[64];
static int profile_created;
static int valid_nonce(const wchar_t *s) {
    if (wcslen(s)!=32) return 0;
    for (unsigned i=0;i<32;++i)
        if (!((s[i]>=L'0'&&s[i]<=L'9')||(s[i]>=L'a'&&s[i]<=L'f'))) return 0;
    return 1;
}
static int cleanup_profile(const wchar_t *name) {
    for (unsigned attempt=0;attempt<20;++attempt) {
        HRESULT hr=DeleteAppContainerProfile(name);
        if (SUCCEEDED(hr)||hr==HRESULT_FROM_WIN32(ERROR_FILE_NOT_FOUND)) return 1;
        Sleep(10);
    }
    return 0;
}
static DWORD WINAPI relay(void *argument) {
    struct relay *r = argument;
    char bytes[4096];
    for (;;) {
        DWORD count = 0;
        if (r->to_parent) {
            if (!ReadFile(r->pipe, bytes, sizeof bytes, &count, NULL)) {
                if (GetLastError() != ERROR_BROKEN_PIPE) InterlockedExchange(&r->failed, 1);
                break;
            }
        } else {
            int n = recv(r->socket, bytes, sizeof bytes, 0);
            if (n < 0) { InterlockedExchange(&r->failed, 1); break; }
            count = (DWORD)n;
        }
        if (!count) break;
        DWORD offset = 0;
        while (offset < count) {
            DWORD n = 0;
            if (r->to_parent) {
                int sent = send(r->socket, bytes + offset, (int)(count - offset), 0);
                if (sent <= 0) { InterlockedExchange(&r->failed, 1); return 1; }
                n = (DWORD)sent;
            } else if (!WriteFile(r->pipe, bytes + offset, count - offset, &n, NULL) || !n) {
                if (GetLastError() != ERROR_BROKEN_PIPE) InterlockedExchange(&r->failed, 1);
                return 1;
            }
            offset += n;
        }
    }
    return 0;
}
static int grant_read_execute(wchar_t *path, PSID sid) {
    PACL old_acl = NULL, acl = NULL;
    PSECURITY_DESCRIPTOR descriptor = NULL;
    DWORD status = GetNamedSecurityInfoW(path, SE_FILE_OBJECT, DACL_SECURITY_INFORMATION,
        NULL, NULL, &old_acl, NULL, &descriptor);
    if (status != ERROR_SUCCESS) return 0;
    EXPLICIT_ACCESSW entry;
    ZeroMemory(&entry, sizeof entry);
    entry.grfAccessPermissions = GENERIC_READ | GENERIC_EXECUTE;
    entry.grfAccessMode = GRANT_ACCESS;
    entry.grfInheritance = NO_INHERITANCE;
    entry.Trustee.TrusteeForm = TRUSTEE_IS_SID;
    entry.Trustee.TrusteeType = TRUSTEE_IS_UNKNOWN;
    entry.Trustee.ptstrName = (wchar_t *)sid;
    status = SetEntriesInAclW(1, &entry, old_acl, &acl);
    if (status == ERROR_SUCCESS)
        status = SetNamedSecurityInfoW(path, SE_FILE_OBJECT, DACL_SECURITY_INFORMATION,
            NULL, NULL, acl, NULL);
    if (acl) LocalFree(acl);
    LocalFree(descriptor);
    return status == ERROR_SUCCESS;
}
static HANDLE inherited(HANDLE original) {
    HANDLE copy = NULL;
    if (!DuplicateHandle(GetCurrentProcess(), original, GetCurrentProcess(), &copy,
                         0, TRUE, DUPLICATE_SAME_ACCESS)) return NULL;
    return copy;
}
static int fail(HANDLE job) {
    DWORD error=GetLastError();
    if (control!=INVALID_SOCKET) {
        unsigned char frame[24]={8,0,0,0,1,0,10,0,0,0,0,0,0,0,0,0};
        for (unsigned i=0;i<4;++i) {
            frame[16+i]=(unsigned char)(phase>>(8*i));
            frame[20+i]=(unsigned char)(error>>(8*i));
        }
        size_t offset=0;
        while (offset<sizeof frame) {
            int n=send(control,(const char*)frame+offset,(int)(sizeof frame-offset),0);
            if (n<=0) break;
            offset+=(size_t)n;
        }
        shutdown(control,SD_SEND);
    }
    if (job) CloseHandle(job);
    if (profile_created) cleanup_profile(profile_name);
    return 127;
}
int wmain(int argc, wchar_t **argv) {
    if (argc==3&&!wcscmp(argv[1],L"--cleanup")) {
        if (!valid_nonce(argv[2])||swprintf(profile_name,64,L"ANVL-native-%ls",argv[2])<0) return 127;
        return cleanup_profile(profile_name)?0:127;
    }
    if (argc==5 && !wcscmp(argv[4],L"--await-link")) {
        /* A private pipe must contain exactly one release byte and EOF.
           The worker still receives only NUL as its standard input. */
        HANDLE gate=GetStdHandle(STD_INPUT_HANDLE);
        unsigned char byte;
        DWORD n;
        if (GetFileType(gate)!=FILE_TYPE_PIPE ||
            !ReadFile(gate,&byte,1,&n,NULL) || n!=1 || byte!='G' ||
            ReadFile(gate,&byte,1,&n,NULL) || GetLastError()!=ERROR_BROKEN_PIPE) return 127;
        --argc;
    }
    if (argc != 4 || !valid_nonce(argv[3])) return 127;
    if (wcslen(argv[1])>=7&&!wcsncmp(argv[1],L"\\\\?\\",4) && argv[1][5]==L':') argv[1]+=4;
    unsigned port = 0;
    for (const wchar_t *p=argv[2];*p;++p) {
        if (*p<L'0' || *p>L'9' || port>6553) return 127;
        port=port*10+(unsigned)(*p-L'0');
    }
    if (!port || port>65535) return 127;
    WSADATA data;
    if (WSAStartup(MAKEWORD(2,2),&data)) return 127;
    SOCKET connection=socket(AF_INET,SOCK_STREAM,IPPROTO_TCP);
    if (connection==INVALID_SOCKET) return 127;
    struct sockaddr_in address;
    ZeroMemory(&address,sizeof address);
    address.sin_family=AF_INET;address.sin_port=htons((unsigned short)port);
    address.sin_addr.s_addr=htonl(INADDR_LOOPBACK);
    if (connect(connection,(const struct sockaddr *)&address,sizeof address)) return 127;
    control=connection; phase=1;
    int no_delay=1;
    if (setsockopt(connection,IPPROTO_TCP,TCP_NODELAY,(const char *)&no_delay,sizeof no_delay)) return 127;

    HANDLE job=CreateJobObjectW(NULL,NULL);
    if (!job) return 127;
    JOBOBJECT_EXTENDED_LIMIT_INFORMATION limits;
    ZeroMemory(&limits,sizeof limits);
    limits.BasicLimitInformation.LimitFlags=JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE |
        JOB_OBJECT_LIMIT_ACTIVE_PROCESS | JOB_OBJECT_LIMIT_PROCESS_MEMORY | JOB_OBJECT_LIMIT_PROCESS_TIME;
    limits.BasicLimitInformation.ActiveProcessLimit=1;
    limits.BasicLimitInformation.PerProcessUserTimeLimit.QuadPart=INT64_C(1200000000);
    limits.ProcessMemoryLimit=(SIZE_T)512*1024*1024;
    if (!SetInformationJobObject(job,JobObjectExtendedLimitInformation,&limits,sizeof limits)) return fail(job);
    JOBOBJECT_BASIC_UI_RESTRICTIONS ui;
    ui.UIRestrictionsClass=JOB_OBJECT_UILIMIT_ALL;
    if (!SetInformationJobObject(job,JobObjectBasicUIRestrictions,&ui,sizeof ui)) return fail(job);
    phase=2;
    if (swprintf(profile_name,64,L"ANVL-native-%ls",argv[3])<0) return fail(job);
    PSID sid=NULL;
    HRESULT profile=CreateAppContainerProfile(profile_name,L"ANVL native child",L"Temporary compiler-owned native execution boundary",NULL,0,&sid);
    if (FAILED(profile)) {SetLastError((DWORD)profile);return fail(job);}
    profile_created=1;
    phase=3;
    if (!grant_read_execute(argv[1],sid)) return fail(job);
    wchar_t directory[32768];
    if (wcslen(argv[1])>=32768) return fail(job);
    if (wcscpy_s(directory,32768,argv[1])) return fail(job);
    wchar_t *last=wcsrchr(directory,L'\\');
    wchar_t *slash=wcsrchr(directory,L'/');if (slash && (!last || slash>last)) last=slash;
    if (!last) return fail(job);*last=0;
    if (!grant_read_execute(directory,sid)) return fail(job);
    phase=4;

    SECURITY_ATTRIBUTES security={sizeof security,NULL,TRUE};
    HANDLE child_read=NULL,parent_write=NULL,parent_read=NULL,child_write=NULL;
    if (!CreatePipe(&child_read,&parent_write,&security,65536) ||
        !CreatePipe(&parent_read,&child_write,&security,65536) ||
        !SetHandleInformation(parent_write,HANDLE_FLAG_INHERIT,0) ||
        !SetHandleInformation(parent_read,HANDLE_FLAG_INHERIT,0)) return fail(job);
    HANDLE standard_out=inherited(GetStdHandle(STD_OUTPUT_HANDLE));
    HANDLE standard_error=inherited(GetStdHandle(STD_ERROR_HANDLE));
    HANDLE standard_in=CreateFileW(L"NUL",GENERIC_READ,FILE_SHARE_READ|FILE_SHARE_WRITE,
        &security,OPEN_EXISTING,0,NULL);
    if (!standard_out || !standard_error || standard_in==INVALID_HANDLE_VALUE) return fail(job);
    phase=5;
    HANDLE handles[]={child_read,child_write,standard_in,standard_out,standard_error};
    SIZE_T size=0;
    InitializeProcThreadAttributeList(NULL,2,0,&size);
    LPPROC_THREAD_ATTRIBUTE_LIST attributes=HeapAlloc(GetProcessHeap(),0,size);
    if (!attributes || !InitializeProcThreadAttributeList(attributes,2,0,&size)) return fail(job);
    SECURITY_CAPABILITIES capabilities;
    ZeroMemory(&capabilities,sizeof capabilities);capabilities.AppContainerSid=sid;
    if (!UpdateProcThreadAttribute(attributes,0,PROC_THREAD_ATTRIBUTE_SECURITY_CAPABILITIES,
        &capabilities,sizeof capabilities,NULL,NULL) ||
        !UpdateProcThreadAttribute(attributes,0,PROC_THREAD_ATTRIBUTE_HANDLE_LIST,
        handles,sizeof handles,NULL,NULL)) return fail(job);
    STARTUPINFOEXW startup;
    ZeroMemory(&startup,sizeof startup);
    startup.StartupInfo.cb=sizeof startup;startup.StartupInfo.dwFlags=STARTF_USESTDHANDLES;
    startup.StartupInfo.hStdInput=standard_in;startup.StartupInfo.hStdOutput=standard_out;
    startup.StartupInfo.hStdError=standard_error;startup.lpAttributeList=attributes;
    wchar_t command[32768];
    if (swprintf(command,32768,L"\"%ls\" --pipes %llu %llu %ls",argv[1],
        (unsigned long long)(uintptr_t)child_read,(unsigned long long)(uintptr_t)child_write,argv[3])<0) return fail(job);
    PROCESS_INFORMATION process;
    phase=6;
    ZeroMemory(&process,sizeof process);
    if (!CreateProcessW(argv[1],command,NULL,NULL,TRUE,
        EXTENDED_STARTUPINFO_PRESENT|CREATE_SUSPENDED|CREATE_NO_WINDOW,
        NULL,directory,&startup.StartupInfo,&process)) return fail(job);
    phase=7;
    CloseHandle(child_read);CloseHandle(child_write);CloseHandle(standard_in);
    CloseHandle(standard_out);CloseHandle(standard_error);
    if (!AssignProcessToJobObject(job,process.hProcess) || ResumeThread(process.hThread)==(DWORD)-1) {
        TerminateProcess(process.hProcess,127);return fail(job);
    }
    CloseHandle(process.hThread);
    DeleteProcThreadAttributeList(attributes);HeapFree(GetProcessHeap(),0,attributes);FreeSid(sid);
    struct relay output={connection,parent_read,1,0},input={connection,parent_write,0,0};
    HANDLE to_parent=CreateThread(NULL,0,relay,&output,0,NULL);
    HANDLE to_child=CreateThread(NULL,0,relay,&input,0,NULL);
    if (!to_parent || !to_child) return fail(job);
    DWORD waited=WaitForSingleObject(process.hProcess,120000),status=127;
    if (waited!=WAIT_OBJECT_0) {TerminateJobObject(job,127);WaitForSingleObject(process.hProcess,5000);}
    else GetExitCodeProcess(process.hProcess,&status);
    WaitForSingleObject(to_parent,5000);
    shutdown(connection,SD_BOTH);closesocket(connection);
    WaitForSingleObject(to_child,5000);
    CloseHandle(parent_read);CloseHandle(parent_write);
    CloseHandle(to_parent);CloseHandle(to_child);CloseHandle(process.hProcess);CloseHandle(job);
    if (!cleanup_profile(profile_name)) return 127;
    return output.failed ? 127 : (int)status;
}

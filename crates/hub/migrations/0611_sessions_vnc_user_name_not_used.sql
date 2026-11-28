-- K1 SessionEndReason gets VNC_USER_NAME_NOT_USED (LVS-008, R-NEW-lvs): the VNC server offers no
-- sign-in that uses a user name, and the device record has one.
alter table sessions.sessions
    drop constraint sessions_end_reason_check,
    add constraint sessions_end_reason_check check (end_reason in (
        'operator', 'remote_closed', 'gateway_error', 'auth_failed', 'host_key_mismatch',
        'protocol_error', 'timeout', 'hub_shutdown', 'server_certificate_mismatch',
        'vnc_user_name_not_used'
    ));

# lumoauth_api_client.JitApi

All URIs are relative to *https://app.lumoauth.dev*

Method | HTTP request | Description
------------- | ------------- | -------------
[**approve_request**](JitApi.md#approve_request) | **POST** /orgs/{orgId}/api/v1/jit/approve/{requestId} | HITL: Approve a pending JIT request (requires user auth).
[**complete_task**](JitApi.md#complete_task) | **POST** /orgs/{orgId}/api/v1/jit/task/{taskId}/complete | Complete a task and cleanup resources.
[**create_task**](JitApi.md#create_task) | **POST** /orgs/{orgId}/api/v1/jit/task | Create a new ephemeral task/persona for an agent.
[**deny_request**](JitApi.md#deny_request) | **POST** /orgs/{orgId}/api/v1/jit/deny/{requestId} | HITL: Deny a pending JIT request (requires user auth).
[**evaluate_task**](JitApi.md#evaluate_task) | **POST** /orgs/{orgId}/api/v1/jit/task/{taskId}/evaluate | CAEP: Trigger continuous access evaluation for a task.
[**get_request_status**](JitApi.md#get_request_status) | **GET** /orgs/{orgId}/api/v1/jit/request/{requestId}/status | Get the status of a JIT permission request.
[**get_request_token**](JitApi.md#get_request_token) | **POST** /orgs/{orgId}/api/v1/jit/request/{requestId}/token | Exchange an approved JIT request for a downscoped token.
[**jit_pending_request**](JitApi.md#jit_pending_request) | **GET** /orgs/{orgId}/api/v1/jit/pending/{requestId} | One pending request of the review inbox
[**jit_redeem**](JitApi.md#jit_redeem) | **POST** /orgs/{orgId}/api/v1/jit/redeem | Spend one use of a just-in-time grant, for one exact call.
[**list_pending_requests**](JitApi.md#list_pending_requests) | **GET** /orgs/{orgId}/api/v1/jit/pending | Get pending HITL requests for the tenant.
[**request_permission**](JitApi.md#request_permission) | **POST** /orgs/{orgId}/api/v1/jit/request | Request a JIT permission using RFC 9396 authorization_details.


# **approve_request**
> ApproveRequestResponse approve_request(org_id, request_id, approve_request_request=approve_request_request)

HITL: Approve a pending JIT request (requires user auth).

### Example

* Bearer (JWT) Authentication (BearerAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.approve_request_request import ApproveRequestRequest
from lumoauth_api_client.models.approve_request_response import ApproveRequestResponse
from lumoauth_api_client.rest import ApiException
from pprint import pprint

# Defining the host is optional and defaults to https://app.lumoauth.dev
# See configuration.py for a list of all supported configuration parameters.
configuration = lumoauth_api_client.Configuration(
    host = "https://app.lumoauth.dev"
)

# The client must configure the authentication and authorization parameters
# in accordance with the API server security policy.
# Examples for each auth method are provided below, use the example that
# satisfies your auth use case.

# Configure Bearer authorization (JWT): BearerAuth
configuration = lumoauth_api_client.Configuration(
    access_token = os.environ["BEARER_TOKEN"]
)

# Enter a context with an instance of the API client
with lumoauth_api_client.ApiClient(configuration) as api_client:
    # Create an instance of the API class
    api_instance = lumoauth_api_client.JitApi(api_client)
    org_id = 'org_id_example' # str | 
    request_id = 'request_id_example' # str | 
    approve_request_request = lumoauth_api_client.ApproveRequestRequest() # ApproveRequestRequest |  (optional)

    try:
        # HITL: Approve a pending JIT request (requires user auth).
        api_response = api_instance.approve_request(org_id, request_id, approve_request_request=approve_request_request)
        print("The response of JitApi->approve_request:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling JitApi->approve_request: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **request_id** | **str**|  | 
 **approve_request_request** | [**ApproveRequestRequest**](ApproveRequestRequest.md)|  | [optional] 

### Return type

[**ApproveRequestResponse**](ApproveRequestResponse.md)

### Authorization

[BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Request approved. |  -  |
**400** | Invalid request (e.g. request not in an approvable state). |  -  |
**401** | Authentication required. |  -  |
**403** | The caller belongs to another organization, lacks jit.approve, or may not act on the agent. |  -  |
**404** | Organization or request not found. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **complete_task**
> CompleteTaskResponse complete_task(org_id, task_id)

Complete a task and cleanup resources.

### Example

* Bearer (JWT) Authentication (BearerAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.complete_task_response import CompleteTaskResponse
from lumoauth_api_client.rest import ApiException
from pprint import pprint

# Defining the host is optional and defaults to https://app.lumoauth.dev
# See configuration.py for a list of all supported configuration parameters.
configuration = lumoauth_api_client.Configuration(
    host = "https://app.lumoauth.dev"
)

# The client must configure the authentication and authorization parameters
# in accordance with the API server security policy.
# Examples for each auth method are provided below, use the example that
# satisfies your auth use case.

# Configure Bearer authorization (JWT): BearerAuth
configuration = lumoauth_api_client.Configuration(
    access_token = os.environ["BEARER_TOKEN"]
)

# Enter a context with an instance of the API client
with lumoauth_api_client.ApiClient(configuration) as api_client:
    # Create an instance of the API class
    api_instance = lumoauth_api_client.JitApi(api_client)
    org_id = 'org_id_example' # str | 
    task_id = 'task_id_example' # str | 

    try:
        # Complete a task and cleanup resources.
        api_response = api_instance.complete_task(org_id, task_id)
        print("The response of JitApi->complete_task:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling JitApi->complete_task: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **task_id** | **str**|  | 

### Return type

[**CompleteTaskResponse**](CompleteTaskResponse.md)

### Authorization

[BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Task completed and resources cleaned up. |  -  |
**401** | Invalid or missing agent token. |  -  |
**403** | Task belongs to a different agent, or a JIT token of another task was used. |  -  |
**404** | Organization or task not found. |  -  |
**429** | Rate limit exceeded. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **create_task**
> CreateTaskResponse create_task(org_id, create_task_request=create_task_request)

Create a new ephemeral task/persona for an agent.

Each task gets a unique sub-identity with isolated permissions.
This limits the "blast radius" of any potential compromise.

Request body:
{
  "name": "Research Task #123",           // Optional: human-readable name
  "type": "research",                     // Optional: task type for categorization
  "parent_task_id": "task_abc123",        // Optional: an open task of this organization that the new task is a step of
  "on_behalf_of": "user@example.com"      // Optional: delegation context
}

### Example

* Bearer (JWT) Authentication (BearerAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.create_task_request import CreateTaskRequest
from lumoauth_api_client.models.create_task_response import CreateTaskResponse
from lumoauth_api_client.rest import ApiException
from pprint import pprint

# Defining the host is optional and defaults to https://app.lumoauth.dev
# See configuration.py for a list of all supported configuration parameters.
configuration = lumoauth_api_client.Configuration(
    host = "https://app.lumoauth.dev"
)

# The client must configure the authentication and authorization parameters
# in accordance with the API server security policy.
# Examples for each auth method are provided below, use the example that
# satisfies your auth use case.

# Configure Bearer authorization (JWT): BearerAuth
configuration = lumoauth_api_client.Configuration(
    access_token = os.environ["BEARER_TOKEN"]
)

# Enter a context with an instance of the API client
with lumoauth_api_client.ApiClient(configuration) as api_client:
    # Create an instance of the API class
    api_instance = lumoauth_api_client.JitApi(api_client)
    org_id = 'org_id_example' # str | 
    create_task_request = lumoauth_api_client.CreateTaskRequest() # CreateTaskRequest |  (optional)

    try:
        # Create a new ephemeral task/persona for an agent.
        api_response = api_instance.create_task(org_id, create_task_request=create_task_request)
        print("The response of JitApi->create_task:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling JitApi->create_task: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **create_task_request** | [**CreateTaskRequest**](CreateTaskRequest.md)|  | [optional] 

### Return type

[**CreateTaskResponse**](CreateTaskResponse.md)

### Authorization

[BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**201** | Ephemeral task/persona created. |  -  |
**400** | Delegation user not found or not authorized, or parent_task_id does not name an open task of this organization, or the chain of tasks is already 5 tasks deep. |  -  |
**401** | Invalid or missing agent token. |  -  |
**403** | Agent is not authorized to act on behalf of users. |  -  |
**404** | Organization not found. |  -  |
**429** | Rate limit exceeded. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **deny_request**
> DenyRequestResponse deny_request(org_id, request_id, deny_request_request=deny_request_request)

HITL: Deny a pending JIT request (requires user auth).

### Example

* Bearer (JWT) Authentication (BearerAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.deny_request_request import DenyRequestRequest
from lumoauth_api_client.models.deny_request_response import DenyRequestResponse
from lumoauth_api_client.rest import ApiException
from pprint import pprint

# Defining the host is optional and defaults to https://app.lumoauth.dev
# See configuration.py for a list of all supported configuration parameters.
configuration = lumoauth_api_client.Configuration(
    host = "https://app.lumoauth.dev"
)

# The client must configure the authentication and authorization parameters
# in accordance with the API server security policy.
# Examples for each auth method are provided below, use the example that
# satisfies your auth use case.

# Configure Bearer authorization (JWT): BearerAuth
configuration = lumoauth_api_client.Configuration(
    access_token = os.environ["BEARER_TOKEN"]
)

# Enter a context with an instance of the API client
with lumoauth_api_client.ApiClient(configuration) as api_client:
    # Create an instance of the API class
    api_instance = lumoauth_api_client.JitApi(api_client)
    org_id = 'org_id_example' # str | 
    request_id = 'request_id_example' # str | 
    deny_request_request = lumoauth_api_client.DenyRequestRequest() # DenyRequestRequest |  (optional)

    try:
        # HITL: Deny a pending JIT request (requires user auth).
        api_response = api_instance.deny_request(org_id, request_id, deny_request_request=deny_request_request)
        print("The response of JitApi->deny_request:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling JitApi->deny_request: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **request_id** | **str**|  | 
 **deny_request_request** | [**DenyRequestRequest**](DenyRequestRequest.md)|  | [optional] 

### Return type

[**DenyRequestResponse**](DenyRequestResponse.md)

### Authorization

[BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Request denied. |  -  |
**400** | Invalid request (e.g. request not in a deniable state). |  -  |
**401** | Authentication required. |  -  |
**403** | The caller belongs to another organization, lacks jit.approve, or may not act on the agent. |  -  |
**404** | Organization or request not found. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **evaluate_task**
> object evaluate_task(org_id, task_id)

CAEP: Trigger continuous access evaluation for a task.

### Example

* Bearer (JWT) Authentication (BearerAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.rest import ApiException
from pprint import pprint

# Defining the host is optional and defaults to https://app.lumoauth.dev
# See configuration.py for a list of all supported configuration parameters.
configuration = lumoauth_api_client.Configuration(
    host = "https://app.lumoauth.dev"
)

# The client must configure the authentication and authorization parameters
# in accordance with the API server security policy.
# Examples for each auth method are provided below, use the example that
# satisfies your auth use case.

# Configure Bearer authorization (JWT): BearerAuth
configuration = lumoauth_api_client.Configuration(
    access_token = os.environ["BEARER_TOKEN"]
)

# Enter a context with an instance of the API client
with lumoauth_api_client.ApiClient(configuration) as api_client:
    # Create an instance of the API class
    api_instance = lumoauth_api_client.JitApi(api_client)
    org_id = 'org_id_example' # str | 
    task_id = 'task_id_example' # str | 

    try:
        # CAEP: Trigger continuous access evaluation for a task.
        api_response = api_instance.evaluate_task(org_id, task_id)
        print("The response of JitApi->evaluate_task:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling JitApi->evaluate_task: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **task_id** | **str**|  | 

### Return type

**object**

### Authorization

[BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Continuous access evaluation (CAEP) result for the task. |  -  |
**401** | Authentication required. Agent, JIT and delegated credentials are not accepted. |  -  |
**403** | The caller is not a user of this organization with the &#x60;jit.approve&#x60; permission, or the access token lacks the &#x60;jit:approve&#x60; scope. |  -  |
**404** | Organization or task not found. |  -  |
**415** | A session caller must send Content-Type: application/json or an X-CSRF-Token / X-Requested-With header. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **get_request_status**
> GetRequestStatusResponse get_request_status(org_id, request_id)

Get the status of a JIT permission request.

Agents poll this endpoint while waiting for HITL approval.

### Example

* Bearer (JWT) Authentication (BearerAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.get_request_status_response import GetRequestStatusResponse
from lumoauth_api_client.rest import ApiException
from pprint import pprint

# Defining the host is optional and defaults to https://app.lumoauth.dev
# See configuration.py for a list of all supported configuration parameters.
configuration = lumoauth_api_client.Configuration(
    host = "https://app.lumoauth.dev"
)

# The client must configure the authentication and authorization parameters
# in accordance with the API server security policy.
# Examples for each auth method are provided below, use the example that
# satisfies your auth use case.

# Configure Bearer authorization (JWT): BearerAuth
configuration = lumoauth_api_client.Configuration(
    access_token = os.environ["BEARER_TOKEN"]
)

# Enter a context with an instance of the API client
with lumoauth_api_client.ApiClient(configuration) as api_client:
    # Create an instance of the API class
    api_instance = lumoauth_api_client.JitApi(api_client)
    org_id = 'org_id_example' # str | 
    request_id = 'request_id_example' # str | 

    try:
        # Get the status of a JIT permission request.
        api_response = api_instance.get_request_status(org_id, request_id)
        print("The response of JitApi->get_request_status:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling JitApi->get_request_status: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **request_id** | **str**|  | 

### Return type

[**GetRequestStatusResponse**](GetRequestStatusResponse.md)

### Authorization

[BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Current status of the JIT permission request. |  -  |
**401** | Invalid or missing agent token. |  -  |
**403** | Request belongs to a different agent, or a JIT token of another task was used. |  -  |
**404** | Organization or request not found. |  -  |
**429** | Rate limit exceeded. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **get_request_token**
> GetRequestTokenResponse get_request_token(org_id, request_id)

Exchange an approved JIT request for a downscoped token.

Implements RFC 8693 Token Exchange with RFC 9396 authorization_details.

### Example

* Bearer (JWT) Authentication (BearerAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.get_request_token_response import GetRequestTokenResponse
from lumoauth_api_client.rest import ApiException
from pprint import pprint

# Defining the host is optional and defaults to https://app.lumoauth.dev
# See configuration.py for a list of all supported configuration parameters.
configuration = lumoauth_api_client.Configuration(
    host = "https://app.lumoauth.dev"
)

# The client must configure the authentication and authorization parameters
# in accordance with the API server security policy.
# Examples for each auth method are provided below, use the example that
# satisfies your auth use case.

# Configure Bearer authorization (JWT): BearerAuth
configuration = lumoauth_api_client.Configuration(
    access_token = os.environ["BEARER_TOKEN"]
)

# Enter a context with an instance of the API client
with lumoauth_api_client.ApiClient(configuration) as api_client:
    # Create an instance of the API class
    api_instance = lumoauth_api_client.JitApi(api_client)
    org_id = 'org_id_example' # str | 
    request_id = 'request_id_example' # str | 

    try:
        # Exchange an approved JIT request for a downscoped token.
        api_response = api_instance.get_request_token(org_id, request_id)
        print("The response of JitApi->get_request_token:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling JitApi->get_request_token: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **request_id** | **str**|  | 

### Return type

[**GetRequestTokenResponse**](GetRequestTokenResponse.md)

### Authorization

[BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | A downscoped JIT token (RFC 8693 token exchange). |  -  |
**401** | Invalid or missing agent token. |  -  |
**403** | &#x60;access_denied&#x60;: the request was denied (with &#x60;status&#x60; &#x60;denied&#x60; and the reviewer&#39;s &#x60;agent_message&#x60;), belongs to another agent, or the token acts for another user. &#x60;authorization_pending&#x60;: the request still waits; the only code to poll on. &#x60;request_not_redeemable&#x60;: final (expired, already exchanged, task ended, agent or organization inactive; see &#x60;status&#x60;). &#x60;jit_principal_not_allowed&#x60;: a JIT token was used. |  -  |
**404** | Organization or request not found. |  -  |
**429** | rate_limit_exceeded, or budget_exceeded when the agent budget is spent (Retry-After holds the seconds until the spent window starts again). |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **jit_pending_request**
> JitPendingRequestResponse jit_pending_request(org_id, request_id)

One pending request of the review inbox

Returns one request that waits for a decision, in the shape of a row of GET /jit/pending. For a reviewer (`jit.approve`), and for the user whose own consent the request waits for. `can_decide` says whether the caller's approve or deny would be accepted, and `reason` why not.

### Example

* Bearer (JWT) Authentication (BearerAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.jit_pending_request_response import JitPendingRequestResponse
from lumoauth_api_client.rest import ApiException
from pprint import pprint

# Defining the host is optional and defaults to https://app.lumoauth.dev
# See configuration.py for a list of all supported configuration parameters.
configuration = lumoauth_api_client.Configuration(
    host = "https://app.lumoauth.dev"
)

# The client must configure the authentication and authorization parameters
# in accordance with the API server security policy.
# Examples for each auth method are provided below, use the example that
# satisfies your auth use case.

# Configure Bearer authorization (JWT): BearerAuth
configuration = lumoauth_api_client.Configuration(
    access_token = os.environ["BEARER_TOKEN"]
)

# Enter a context with an instance of the API client
with lumoauth_api_client.ApiClient(configuration) as api_client:
    # Create an instance of the API class
    api_instance = lumoauth_api_client.JitApi(api_client)
    org_id = 'org_id_example' # str | 
    request_id = 'request_id_example' # str | 

    try:
        # One pending request of the review inbox
        api_response = api_instance.jit_pending_request(org_id, request_id)
        print("The response of JitApi->jit_pending_request:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling JitApi->jit_pending_request: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **request_id** | **str**|  | 

### Return type

[**JitPendingRequestResponse**](JitPendingRequestResponse.md)

### Authorization

[BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | The pending request. |  -  |
**401** | Authentication required. |  -  |
**403** | The caller belongs to another organization, lacks jit.approve (and the request does not wait for their consent), or is outside the audience of the agent. |  -  |
**404** | Organization or request not found. |  -  |
**410** | request_not_pending: the request was decided, cancelled or has expired. &#x60;status&#x60; names its state. |  -  |
**429** | Too many review calls. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **jit_redeem**
> JitRedeemResponse jit_redeem(org_id, jit_redeem_request=jit_redeem_request)

Spend one use of a just-in-time grant, for one exact call.

The enforcement point (an MCP server, a proxy, an SDK adapter, your
API) calls this BEFORE it runs the call, and runs the call only when
the answer is 200 with `redeemed: true`.

### Example

* Bearer (JWT) Authentication (BearerAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.jit_redeem_request import JitRedeemRequest
from lumoauth_api_client.models.jit_redeem_response import JitRedeemResponse
from lumoauth_api_client.rest import ApiException
from pprint import pprint

# Defining the host is optional and defaults to https://app.lumoauth.dev
# See configuration.py for a list of all supported configuration parameters.
configuration = lumoauth_api_client.Configuration(
    host = "https://app.lumoauth.dev"
)

# The client must configure the authentication and authorization parameters
# in accordance with the API server security policy.
# Examples for each auth method are provided below, use the example that
# satisfies your auth use case.

# Configure Bearer authorization (JWT): BearerAuth
configuration = lumoauth_api_client.Configuration(
    access_token = os.environ["BEARER_TOKEN"]
)

# Enter a context with an instance of the API client
with lumoauth_api_client.ApiClient(configuration) as api_client:
    # Create an instance of the API class
    api_instance = lumoauth_api_client.JitApi(api_client)
    org_id = 'org_id_example' # str | 
    jit_redeem_request = lumoauth_api_client.JitRedeemRequest() # JitRedeemRequest |  (optional)

    try:
        # Spend one use of a just-in-time grant, for one exact call.
        api_response = api_instance.jit_redeem(org_id, jit_redeem_request=jit_redeem_request)
        print("The response of JitApi->jit_redeem:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling JitApi->jit_redeem: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **jit_redeem_request** | [**JitRedeemRequest**](JitRedeemRequest.md)|  | [optional] 

### Return type

[**JitRedeemResponse**](JitRedeemResponse.md)

### Authorization

[BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | The use is spent. Run the call. |  -  |
**400** | Do not run the call. &#x60;invalid_request&#x60; (malformed JSON or member, see &#x60;field&#x60;), &#x60;call_required&#x60; (the grant is bound to a call and no digest was sent) or &#x60;amount_required&#x60;. The body carries &#x60;redeemed: false&#x60;. |  -  |
**401** | Invalid or missing token. |  -  |
**409** | Do not run the call. &#x60;call_mismatch&#x60; (the digest is not the approved one), &#x60;amount_mismatch&#x60; (above the approved amount or another currency) or &#x60;grant_used&#x60; (every use is spent). The body carries &#x60;redeemed: false&#x60;. |  -  |
**410** | Do not run the call. &#x60;grant_not_active&#x60;: the grant expired, was revoked, or its task has ended. |  -  |
**429** | Do not run the call. &#x60;limit_exceeded&#x60; (a limit rule of the organization, with &#x60;limit&#x60; and &#x60;Retry-After&#x60;) or &#x60;rate_limit_exceeded&#x60;. |  -  |
**503** | Do not run the call. The redemption could not be recorded. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **list_pending_requests**
> ListPendingRequestsResponse list_pending_requests(org_id)

Get pending HITL requests for the tenant.

### Example

* Bearer (JWT) Authentication (BearerAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.list_pending_requests_response import ListPendingRequestsResponse
from lumoauth_api_client.rest import ApiException
from pprint import pprint

# Defining the host is optional and defaults to https://app.lumoauth.dev
# See configuration.py for a list of all supported configuration parameters.
configuration = lumoauth_api_client.Configuration(
    host = "https://app.lumoauth.dev"
)

# The client must configure the authentication and authorization parameters
# in accordance with the API server security policy.
# Examples for each auth method are provided below, use the example that
# satisfies your auth use case.

# Configure Bearer authorization (JWT): BearerAuth
configuration = lumoauth_api_client.Configuration(
    access_token = os.environ["BEARER_TOKEN"]
)

# Enter a context with an instance of the API client
with lumoauth_api_client.ApiClient(configuration) as api_client:
    # Create an instance of the API class
    api_instance = lumoauth_api_client.JitApi(api_client)
    org_id = 'org_id_example' # str | 

    try:
        # Get pending HITL requests for the tenant.
        api_response = api_instance.list_pending_requests(org_id)
        print("The response of JitApi->list_pending_requests:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling JitApi->list_pending_requests: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 

### Return type

[**ListPendingRequestsResponse**](ListPendingRequestsResponse.md)

### Authorization

[BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Pending HITL requests the caller may see. Each row carries &#x60;can_decide&#x60; (whether the caller&#39;s approve or deny would be accepted now) and &#x60;reason&#x60; (why not: &#x60;agent_owner&#x60;, &#x60;on_own_behalf&#x60;, &#x60;outside_agent_audience&#x60;, &#x60;account_inactive&#x60;, &#x60;missing_permission&#x60;; null when &#x60;can_decide&#x60; is true) with &#x60;reason_description&#x60;. |  -  |
**401** | Authentication required. |  -  |
**403** | The caller belongs to another organization or lacks jit.approve. |  -  |
**404** | Organization not found. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **request_permission**
> RequestPermissionResponse request_permission(org_id, request_permission_request)

Request a JIT permission using RFC 9396 authorization_details.

Request body:
{
  "task_id": "task_abc123",                     // Required: task context
  "authorization_details": {                    // Required: RFC 9396 object
    "type": "file_access",
    "actions": ["read"],
    "identifier": "report_2024.pdf"
  },
  "justification": "Need to analyze Q4 data",   // Optional: human-readable
  "requested_ttl": 300,                         // Optional: 5-15 minutes (default 10)
  "callback_url": "https://..."                 // Optional: HITL notification webhook
}

Response:
- For low-risk: Immediate approval + ability to get token
- For high-risk: Returns pending status, triggers HITL workflow

### Example

* Bearer (JWT) Authentication (BearerAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.request_permission_request import RequestPermissionRequest
from lumoauth_api_client.models.request_permission_response import RequestPermissionResponse
from lumoauth_api_client.rest import ApiException
from pprint import pprint

# Defining the host is optional and defaults to https://app.lumoauth.dev
# See configuration.py for a list of all supported configuration parameters.
configuration = lumoauth_api_client.Configuration(
    host = "https://app.lumoauth.dev"
)

# The client must configure the authentication and authorization parameters
# in accordance with the API server security policy.
# Examples for each auth method are provided below, use the example that
# satisfies your auth use case.

# Configure Bearer authorization (JWT): BearerAuth
configuration = lumoauth_api_client.Configuration(
    access_token = os.environ["BEARER_TOKEN"]
)

# Enter a context with an instance of the API client
with lumoauth_api_client.ApiClient(configuration) as api_client:
    # Create an instance of the API class
    api_instance = lumoauth_api_client.JitApi(api_client)
    org_id = 'org_id_example' # str | 
    request_permission_request = lumoauth_api_client.RequestPermissionRequest() # RequestPermissionRequest | 

    try:
        # Request a JIT permission using RFC 9396 authorization_details.
        api_response = api_instance.request_permission(org_id, request_permission_request)
        print("The response of JitApi->request_permission:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling JitApi->request_permission: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **request_permission_request** | [**RequestPermissionRequest**](RequestPermissionRequest.md)|  | 

### Return type

[**RequestPermissionResponse**](RequestPermissionResponse.md)

### Authorization

[BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**201** | Permission request created (auto-approved for low risk, otherwise pending HITL). |  -  |
**400** | Missing/invalid task_id, authorization_details, or the task is not active. |  -  |
**401** | Invalid or missing agent token. |  -  |
**403** | Task belongs to a different agent, or task_suspended: continuous access evaluation suspended the task on this request. |  -  |
**404** | Organization or task not found. |  -  |
**429** | Rate limit exceeded. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


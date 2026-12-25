# AdminMcpServersServerKeyCreateRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**PublicKey** | Pointer to **string** | Optional. The base64url form of the 32 raw bytes of an Ed25519 public key that you created. LumoAuth then returns no private key. | [optional] 

## Methods

### NewAdminMcpServersServerKeyCreateRequest

`func NewAdminMcpServersServerKeyCreateRequest() *AdminMcpServersServerKeyCreateRequest`

NewAdminMcpServersServerKeyCreateRequest instantiates a new AdminMcpServersServerKeyCreateRequest object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewAdminMcpServersServerKeyCreateRequestWithDefaults

`func NewAdminMcpServersServerKeyCreateRequestWithDefaults() *AdminMcpServersServerKeyCreateRequest`

NewAdminMcpServersServerKeyCreateRequestWithDefaults instantiates a new AdminMcpServersServerKeyCreateRequest object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetPublicKey

`func (o *AdminMcpServersServerKeyCreateRequest) GetPublicKey() string`

GetPublicKey returns the PublicKey field if non-nil, zero value otherwise.

### GetPublicKeyOk

`func (o *AdminMcpServersServerKeyCreateRequest) GetPublicKeyOk() (*string, bool)`

GetPublicKeyOk returns a tuple with the PublicKey field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetPublicKey

`func (o *AdminMcpServersServerKeyCreateRequest) SetPublicKey(v string)`

SetPublicKey sets PublicKey field to given value.

### HasPublicKey

`func (o *AdminMcpServersServerKeyCreateRequest) HasPublicKey() bool`

HasPublicKey returns a boolean if a field has been set.


[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


